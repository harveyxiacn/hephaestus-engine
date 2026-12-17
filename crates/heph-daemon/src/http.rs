use super::*;
use axum::{
    Json as Body, Router,
    body::Bytes,
    extract::{
        Query, Request, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, Method, StatusCode, Uri},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    net::TcpListener,
    sync::{Mutex, Semaphore},
    time,
};
use tower_http::services::ServeDir;
const PROTOCOL: &str = "heph.bridge.v1";
type Params = BTreeMap<String, String>;
type Shared = Arc<Service>;
struct Ticket {
    expires: Instant,
    origins: Vec<String>,
    topics: Vec<String>,
    id: String,
    bridge: String,
}
struct Service {
    engine: Mutex<Engine>,
    token: String,
    port: u16,
    tickets: Mutex<BTreeMap<[u8; 32], Ticket>>,
    issued: Mutex<Vec<Instant>>,
    clients: Arc<Semaphore>,
    studio: bool,
    forge: Arc<Semaphore>,
    _lock: fs::File,
}
pub struct Server {
    listener: TcpListener,
    service: Shared,
    studio: Option<PathBuf>,
}
impl Server {
    pub async fn bind(
        root: &Path,
        port: u16,
        studio: Option<PathBuf>,
        persist: bool,
    ) -> Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", port)).await?;
        let port = listener.local_addr()?.port();
        let root = root.canonicalize()?;
        ensure!(
            root.join("heph.project.json").is_file(),
            "missing project manifest"
        );
        if let Some(path) = &studio {
            ensure!(
                path.join("index.html").is_file(),
                "missing studio index.html"
            );
            ensure!(
                !root.starts_with(path.canonicalize()?)
                    && !path.canonicalize()?.starts_with(root.join(".heph")),
                "studio cannot expose project files"
            )
        }
        let dir = root.join(".heph");
        fs::create_dir_all(&dir)?;
        ensure!(!dir.is_symlink(), "invalid project metadata directory");
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("daemon.lock"))?;
        lock.try_lock().context("daemon already running")?;
        let engine = Engine::open(root)?;
        let token = hex(&rand::random::<[u8; 32]>());
        let server = Self {
            listener,
            service: Arc::new(Service {
                engine: Mutex::new(engine),
                token,
                port,
                tickets: Mutex::default(),
                issued: Mutex::default(),
                clients: Arc::new(Semaphore::new(4)),
                studio: studio.is_some(),
                forge: Arc::new(Semaphore::new(2)),
                _lock: lock,
            }),
            studio,
        };
        if persist {
            use std::io::Write;
            let mut opts = fs::OpenOptions::new();
            opts.create_new(true).write(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            let tmp = dir.join(random_id("credentials"));
            let mut file = opts.open(&tmp)?;
            file.write_all(&serde_json::to_vec(&server.credentials())?)?;
            drop(file);
            fs::rename(tmp, dir.join("daemon.json"))?;
        }
        Ok(server)
    }
    pub fn credentials(&self) -> Value {
        json!({"host":"127.0.0.1","port":self.service.port,"token":self.service.token,"pid":std::process::id()})
    }
    pub async fn run(self) -> Result<()> {
        let s = self.service;
        let mut app = Router::new()
            .route(
                "/v1/forge/presets",
                get(async || Body(heph_forge::integration::presets())),
            )
            .route("/v1/forge/build", axum::routing::post(forge))
            .route("/v1/forge/glb", axum::routing::post(forge))
            .route("/v1/ws/bridge", get(upgrade))
            .route("/v1/{*path}", get(api).post(api))
            .layer(axum::extract::DefaultBodyLimit::max(17 * 1024 * 1024))
            .layer(middleware::from_fn_with_state(s.clone(), auth))
            .with_state(s.clone());
        if let Some(dir) = self.studio {
            app = app.fallback_service(ServeDir::new(dir))
        }
        let weak = Arc::downgrade(&s);
        tokio::spawn(async move {
            let mut timer = time::interval(Duration::from_millis(8));
            timer.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
            let mut last = Instant::now();
            loop {
                timer.tick().await;
                let Some(s) = weak.upgrade() else { break };
                let mut e = s.engine.lock().await;
                let now = Instant::now();
                let dt = now.duration_since(last).as_secs_f64().min(0.1);
                last = now;
                let hz = e.project.manifest.sim.fixed_hz;
                for p in e.plays.values_mut().filter(|p| !p.paused) {
                    p.credit += dt * f64::from(hz);
                    let n = p.credit as u64;
                    p.credit -= n as f64;
                    if n > 0 && p.advance(&Value::Null, n).is_err() {
                        p.paused = true
                    }
                }
            }
        });
        axum::serve(self.listener, app).await?;
        Ok(())
    }
}
fn fail(status: u16, code: &str, msg: &str) -> Response {
    (
        StatusCode::from_u16(status).unwrap(),
        Body(json!({"ok":false,"error":{"code":code,"message":msg}})),
    )
        .into_response()
}
fn denied() -> Response {
    fail(403, "HEPH-POLICY-ORIGIN-DENIED", "origin denied")
}
fn unauth() -> Response {
    fail(
        401,
        "HEPH-POLICY-UNAUTHENTICATED",
        "authentication required",
    )
}
fn local(origin: &str) -> bool {
    ["http://localhost", "http://127.0.0.1"].iter().any(|host| {
        origin == *host
            || origin
                .strip_prefix(host)
                .and_then(|v| v.strip_prefix(':'))
                .is_some_and(|v| v.parse::<u16>().is_ok())
    })
}
// A hosted Studio may build in memory without receiving project credentials.
// Browsers usually omit Origin on a same-origin GET, but send Fetch Metadata.
fn studio_forge(s: &Service, req: &Request) -> bool {
    let h = req.headers();
    if !s.studio
        || h.contains_key("authorization")
        || !matches!(
            req.uri().path(),
            "/v1/forge/presets" | "/v1/forge/build" | "/v1/forge/glb"
        )
        || h.get("sec-fetch-site")
            .is_some_and(|site| site != "same-origin")
    {
        return false;
    }
    let Some(host) = h.get("host").and_then(|v| v.to_str().ok()) else {
        return false;
    };
    if host != format!("127.0.0.1:{}", s.port) && host != format!("localhost:{}", s.port) {
        return false;
    }
    match h.get("origin") {
        Some(origin) => *origin == format!("http://{host}"),
        None => {
            req.method() == Method::GET
                && h.get("sec-fetch-site")
                    .is_some_and(|site| site == "same-origin")
        }
    }
}

async fn forge(
    State(s): State<Shared>,
    uri: Uri,
    Body(request): Body<heph_forge::integration::BuildRequest>,
) -> Response {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let Ok(permit) = s.forge.clone().try_acquire_owned() else {
        return fail(429, "HEPH-FORGE-BUSY", "Forge is busy, try again shortly");
    };
    let result = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let output = request.build()?;
        if uri.path() == "/v1/forge/glb" {
            let name: String = output
                .metadata
                .name
                .chars()
                .take(96)
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '-' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            let filename = format!(
                r#"attachment; filename="{name}-lod{}.glb""#,
                output.metadata.lod
            );
            Ok::<_, heph_forge::ForgeError>(
                (
                    [
                        ("content-type", "model/gltf-binary"),
                        ("content-disposition", filename.as_str()),
                    ],
                    output.glb,
                )
                    .into_response(),
            )
        } else {
            let mut json = json!(output.metadata);
            json["glbBase64"] = Value::String(STANDARD.encode(output.glb));
            Ok(Body(json).into_response())
        }
    })
    .await;
    match result {
        Ok(Ok(response)) => response,
        Ok(Err(err)) => fail(422, "HEPH-FORGE-INVALID", &err.to_string()),
        Err(_) => fail(500, "HEPH-FORGE-FAILED", "Forge worker failed"),
    }
}

async fn auth(State(s): State<Shared>, req: Request, next: Next) -> Response {
    if req.uri().path() != "/v1/ws/bridge"
        && !studio_forge(&s, &req)
        && req
            .headers()
            .get("authorization")
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            != Some(&s.token)
    {
        return unauth();
    }
    if req
        .headers()
        .get("origin")
        .is_some_and(|o| !o.to_str().is_ok_and(local))
    {
        return denied();
    }
    next.run(req).await
}
async fn api(
    State(s): State<Shared>,
    method: Method,
    uri: Uri,
    h: HeaderMap,
    Query(params): Query<Params>,
    body: Bytes,
) -> Response {
    let path = uri.path().trim_start_matches("/v1/");
    let mut a = if body.is_empty() {
        json!({})
    } else {
        match serde_json::from_slice::<Value>(&body) {
            Ok(v) if v.is_object() => v,
            _ => return fail(400, "HEPH-CONTRACT-SCHEMA-INVALID", "expected JSON object"),
        }
    };
    let name = match (method.as_str(), path) {
        ("GET", "status") => "project.status",
        ("GET", "scene/list") => "scene.list",
        ("GET", "scene" | "scene/snapshot") => "scene.read",
        ("GET", "entities" | "time" | "digests" | "events" | "world/contacts") => path,
        ("GET", "xr/pose") => "xr.pose",
        ("POST", "scene/patch") => "scene.patch",
        ("POST", "scene") => "scene.reset",
        ("POST", "time") => "time",
        ("POST", "play/start") => "play.start",
        ("POST", "step") => "play.step",
        ("POST", "snapshot") => "play.snapshot",
        ("POST", "restore") => "play.restore",
        ("POST", "raycast") => "play.raycast",
        ("POST", "xr/pose") => "xr.pose.inject",
        ("POST", "export/threejs") => "threejs.export",
        ("POST", "bridge/ticket") => "ticket",
        ("POST", "agent/call") => "agent",
        _ => return fail(404, "HEPH-IO-NOT-FOUND", "unknown route"),
    };
    for (key, val) in params {
        a[&key] = if matches!(
            key.as_str(),
            "cursor" | "limit" | "sinceTick" | "untilTick" | "revision"
        ) {
            val.parse::<u64>()
                .map(Value::from)
                .unwrap_or(Value::String(val))
        } else {
            json!(val)
        }
    }
    if let Some(id) = h.get("heph-play") {
        a["playId"] = json!(id.to_str().unwrap_or(""))
    }
    let fields = match name {
        "scene.patch" => "scene session ops ifRevision dryRun clientOpId intent claims note",
        "play.start" => "scene mode",
        "scene.reset" => "action scene",
        "time" if method == Method::POST => "paused",
        "play.step" => "ticks input hold xr digest",
        "play.snapshot" => "label",
        "play.restore" => "snapshotId",
        "play.raycast" => "rays from origin dir maxToi",
        "xr.pose.inject" => "frame mode",
        "ticket" => "bridgeId origins topics mode ttlS",
        "agent" => "tool args actor session",
        "threejs.export" => "scene outDir",
        "scene.read" => "scene revision",
        "entities" => "detail limit cursor tag component",
        "digests" | "events" | "world/contacts" => "limit cursor sinceTick untilTick entity type",
        "scene.list" => "limit cursor",
        _ => "",
    };
    for key in a.as_object().unwrap().keys() {
        if key != "playId" && !fields.split_whitespace().any(|f| f == key) {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Body(error(&anyhow::anyhow!("unknown field /{key}"))),
            )
                .into_response();
        }
    }
    let mut e = s.engine.lock().await;
    if name == "ticket" {
        return issue(&s, &e, &a).await;
    }
    let result = if name == "agent" {
        let tool = a["tool"].as_str().unwrap_or("");
        let mut args = a["args"].clone();
        if !args.is_object() {
            return fail(400, "HEPH-CONTRACT-SCHEMA-INVALID", "expected arguments");
        }
        if args.get("session").is_none() {
            args["session"] = a["session"].clone()
        }
        let actor = e.actor.clone();
        if let Some(id) = a["actor"]
            .as_str()
            .filter(|id| id.starts_with("agent:") && heph_workspace::valid_actor(id))
        {
            e.actor = id.into()
        }
        let mut r = e.call(tool, &args);
        if tool == "bridge.status"
            && let Ok(v) = &mut r
        {
            v["clients"] = json!(4 - s.clients.available_permits());
            v["port"] = json!(s.port);
            v["running"] = json!(true);
        }
        e.actor = actor;
        r
    } else {
        e.call(name, &a)
    };
    let v = match result {
        Ok(v) => v,
        Err(err) => {
            let v = error(&err);
            let code = v["error"]["code"].as_str().unwrap_or("");
            let status = if code.starts_with("HEPH-CONFLICT") || code.contains("NO-SESSION") {
                409
            } else if code.starts_with("HEPH-POLICY") {
                403
            } else if code.contains("NOT-FOUND") {
                404
            } else {
                422
            };
            return (StatusCode::from_u16(status).unwrap(), Body(v)).into_response();
        }
    };
    let etag = v["sceneHash"].as_str().map(|s| format!("\"{s}\""));
    let mut response = if etag
        .as_ref()
        .is_some_and(|t| h.get("if-none-match").is_some_and(|x| x == t))
    {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        Body(&v).into_response()
    };
    let headers = response.headers_mut();
    for (key, value) in [
        ("heph-api", Some("1".into())),
        ("heph-engine", Some(VERSION.into())),
        ("heph-tick", v["tick"].as_u64().map(|x| x.to_string())),
        (
            "heph-digest",
            v["digest"].as_str().map(|s| s.chars().take(16).collect()),
        ),
        (
            "heph-revision",
            Some(
                v["revision"]
                    .as_u64()
                    .unwrap_or(e.ws.head_seq())
                    .to_string(),
            ),
        ),
        ("heph-scene-hash", v["sceneHash"].as_str().map(String::from)),
        ("etag", etag),
        ("heph-total", v["total"].as_u64().map(|x| x.to_string())),
        (
            "heph-next-cursor",
            v["nextCursor"].as_str().map(String::from),
        ),
    ] {
        if let Some(val) = value.and_then(|v| v.parse().ok()) {
            headers.insert(key, val);
        }
    }
    response
}

async fn issue(s: &Service, e: &Engine, a: &Value) -> Response {
    let Ok(origins) =
        serde_json::from_value::<Vec<String>>(a.get("origins").cloned().unwrap_or(json!([])))
    else {
        return denied();
    };
    if !origins.iter().all(|o| local(o)) {
        return denied();
    }
    let id = a["playId"].as_str().unwrap_or(&e.active).to_owned();
    if !e.plays.contains_key(&id) {
        return fail(409, "HEPH-PLAY-NO-SESSION", "unknown play");
    }
    let ttl = a["ttlS"].as_u64().unwrap_or(30);
    let Ok(topics) = serde_json::from_value::<Vec<String>>(
        a.get("topics")
            .cloned()
            .unwrap_or(json!(["scene", "runtime"])),
    ) else {
        return fail(422, "HEPH-CONTRACT-SCHEMA-INVALID", "invalid topics");
    };
    if !(1..=120).contains(&ttl) {
        return fail(422, "HEPH-CONTRACT-RANGE", "ttlS must be 1..120");
    }
    let mut issued = s.issued.lock().await;
    issued.retain(|t| t.elapsed().as_secs() < 10);
    if issued.len() >= 20 {
        return fail(429, "HEPH-POLICY-DENIED", "ticket rate exceeded");
    }
    issued.push(Instant::now());
    let ticket = random_id("htk");
    let bridge = a["bridgeId"].as_str().unwrap_or("local");
    let mut map = s.tickets.lock().await;
    map.retain(|_, t| t.expires > Instant::now());
    map.insert(
        blake3(ticket.as_bytes()),
        Ticket {
            origins,
            topics: topics.clone(),
            id,
            expires: Instant::now() + Duration::from_secs(ttl),
            bridge: bridge.into(),
        },
    );
    Body(json!({"ok":true,"ticket":ticket,"protocol":PROTOCOL,"singleUse":true,"topics":topics,"bridgeId":bridge,"expiresAt":rfc3339(e.ws.now_ms()+ttl*1000),"wsUrl":format!("ws://127.0.0.1:{}/v1/ws/bridge?ticket={ticket}",s.port)})).into_response()
}
async fn upgrade(
    State(s): State<Shared>,
    Query(q): Query<Params>,
    h: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    if !h
        .get("sec-websocket-protocol")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|p| p.trim() == PROTOCOL))
    {
        return unauth();
    }
    let Some(key) = q.get("ticket") else {
        return unauth();
    };
    let Some(t) = s.tickets.lock().await.remove(&blake3(key.as_bytes())) else {
        return unauth();
    };
    if t.expires <= Instant::now() {
        return unauth();
    }
    if h.get("origin")
        .is_some_and(|o| !t.origins.is_empty() && !t.origins.iter().any(|v| o == v))
    {
        return denied();
    }
    let Ok(permit) = s.clients.clone().try_acquire_owned() else {
        return fail(409, "HEPH-POLICY-DENIED", "bridge full");
    };
    ws.protocols([PROTOCOL])
        .max_message_size(1048576)
        .on_upgrade(move |socket| async move {
            let _permit = permit;
            let _ = stream(socket, s, t).await;
        })
}
async fn send(ws: &mut WebSocket, kind: &str, seq: u64, payload: Value) -> Result<()> {
    let msg = json!({"v":1,"type":kind,"seq":seq,"payload":payload});
    time::timeout(
        Duration::from_secs(5),
        ws.send(Message::Text(msg.to_string().into())),
    )
    .await??;
    Ok(())
}
async fn stream(mut ws: WebSocket, s: Shared, t: Ticket) -> Result<()> {
    let Some(Ok(Message::Text(msg))) = time::timeout(Duration::from_secs(10), ws.recv()).await?
    else {
        return Ok(());
    };
    let hello: Value = serde_json::from_str(&msg)?;
    ensure!(
        hello["type"] == "hello" && hello["v"] == 1,
        "hello required"
    );
    let mut topics = t.topics;
    if let Some(list) = hello["payload"]["topics"].as_array() {
        topics.retain(|x| list.contains(&json!(x)))
    }
    let (scene, tick) = {
        let e = s.engine.lock().await;
        let p = &e.plays[&t.id];
        (e.snapshot(&p.path, e.ws.head_seq())?, p.tick())
    };
    let hello = json!({
        "clientId":random_id("wc"),"protocol":PROTOCOL,"bridgeId":t.bridge,
        "mode":"sync","topics":topics,
        "scene":{"revision":scene["revision"],"sceneHash":scene["sceneHash"],"seq":0},
        "runtime":{"active":true,"playId":t.id,"tick":tick,"seq":0},"heartbeatMs":15000
    });
    send(&mut ws, "hello.ok", 0, hello).await?;
    let mut timer = time::interval(Duration::from_millis(34));
    timer.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
    let mut heartbeat = Instant::now();
    let mut previous = None;
    let mut revision = None;
    let (mut scene_seq, mut runtime_seq) = (0, 0);
    loop {
        let incoming = tokio::select! {
            msg=ws.recv()=>Some(msg),
            _=timer.tick()=>None,
        };
        if let Some(message) = incoming {
            match message {
                Some(Ok(Message::Text(text))) => {
                    let msg: Value = serde_json::from_str(&text)?;
                    match msg["type"].as_str() {
                        Some("ping") => send(&mut ws, "pong", 0, msg["payload"].clone()).await?,
                        Some("resync") => {
                            let topic = &msg["payload"]["topic"];
                            if topic != "scene" {
                                previous = None
                            }
                            if topic != "runtime" {
                                revision = None
                            }
                        }
                        _ => {}
                    }
                }
                None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                _ => {}
            }
            continue;
        }
        if heartbeat.elapsed().as_secs() >= 15 {
            send(&mut ws, "ping", 0, json!({"nonce":random_id("ping")})).await?;
            heartbeat = Instant::now();
        }
        // Release the project lock before waiting for a slow network peer.
        let (sc, rt) = {
            let e = s.engine.lock().await;
            let p = &e.plays[&t.id];
            let current = (e.ws.head_seq(), p.path.clone());
            let sc = if revision.as_ref() != Some(&current) && topics.iter().any(|v| v == "scene") {
                scene_seq += 1;
                Some(e.snapshot(&p.path, current.0)?)
            } else {
                None
            };
            let stamp = (p.tick(), p.digest(), current.clone());
            revision = Some(current);
            let rt = if previous.as_ref() != Some(&stamp) && topics.iter().any(|v| v == "runtime") {
                runtime_seq += 1;
                Some(json!({
                    "seq":runtime_seq,"full":true,"tick":p.tick(),"digest":stamp.1,
                    "playId":t.id,"entities":p.entities(None)
                }))
            } else {
                None
            };
            previous = Some(stamp);
            (sc, rt)
        };
        if let Some(v) = sc {
            send(&mut ws, "scene.snapshot", scene_seq, v).await?
        }
        if let Some(v) = rt {
            send(&mut ws, "runtime.keyframe", runtime_seq, v).await?
        }
    }
    Ok(())
}
