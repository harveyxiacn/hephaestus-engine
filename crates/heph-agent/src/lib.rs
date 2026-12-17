//! MCP gateway. Each connection owns its tool visibility and session identity.
use anyhow::{Context, Result};
use heph_daemon::{Server, VERSION, session_id};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path, time::Duration};
use tokio::io::{self, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

const LIMIT: u64 = 16 * 1024 * 1024;
const RESOURCES: [(&str, &str); 5] = [
    ("project/manifest", "Project manifest"),
    ("scene/main", "Main scene"),
    ("schemas/project", "Project schema"),
    ("schemas/scene", "Scene schema"),
    ("docs/quickstart", "Quickstart"),
];
// Field suffixes encode JSON Schema types. An exclamation mark marks required fields.
const TOOLS: &[(&str, &str, &str, &str)] = &[
    (
        "",
        "project.status",
        "Inspect revision and play sessions",
        "playId",
    ),
    (
        "",
        "scene.read",
        "Read committed scene JSON",
        "scene revision:i playId",
    ),
    (
        "",
        "scene.patch",
        "Apply RFC 6902 operations",
        "ops:a! scene session ifRevision:i clientOpId dryRun:b intent claims:a",
    ),
    (
        "",
        "workspace.lease.acquire",
        "Lock scopes such as scene:main",
        "scopes:a scope session ttlS:i note",
    ),
    (
        "",
        "workspace.lease.release",
        "Release session leases",
        "scopes:a scope session",
    ),
    (
        "",
        "workspace.revert",
        "Restore a revision as a new commit",
        "toSeq:i! paths:a session clientOpId dryRun:b",
    ),
    ("", "check.run", "Validate and sign evidence", ""),
    ("", "test.run", "Execute specs", "spec"),
    ("", "play.start", "Start isolated simulation", "scene mode"),
    (
        "",
        "play.step",
        "Advance fixed ticks",
        "playId ticks:i input:o hold:* xr:o",
    ),
    ("", "play.snapshot", "Save world state", "playId label"),
    (
        "",
        "play.restore",
        "Restore world state",
        "playId snapshotId!",
    ),
    (
        "",
        "play.raycast",
        "Cast rays with from, dir, maxToi",
        "playId rays:a from:a dir:a maxToi:n",
    ),
    ("", "evidence.get", "Read signed evidence", "id evidenceId"),
    (
        "",
        "tools.enable",
        "Enable xr, 2d, web or forge",
        "pack packs:a enable:a",
    ),
    (
        "",
        "explain.get",
        "Read a quickstart or tool schema",
        "topic tool",
    ),
    (
        "xr",
        "xr.pose.inject",
        "Queue quantized XRInputFrame",
        "playId frame:o! mode",
    ),
    ("xr", "xr.comfort.check", "Run XR comfort rules", ""),
    ("2d", "twod.physics.check", "Check planar physics", ""),
    (
        "web",
        "threejs.export",
        "Export offline Web scene",
        "outDir scene",
    ),
    ("web", "bridge.status", "Inspect bridge", "playId"),
    ("forge", "forge.presets", "List built-in Forge recipes", ""),
    (
        "forge",
        "forge.build",
        "Build a Forge recipe into the project assets directory",
        "preset recipe:o lod:i",
    ),
];
fn schema(name: &str, description: &str, fields: &str) -> Value {
    let mut props = json!({});
    let mut required = vec![];
    for field in fields.split_whitespace() {
        let (key, ty) = field
            .trim_end_matches('!')
            .split_once(':')
            .unwrap_or((field.trim_end_matches('!'), "s"));
        if field.ends_with('!') {
            required.push(key)
        }
        let kind = match ty {
            "a" => "array",
            "i" => "integer",
            "b" => "boolean",
            "o" => "object",
            "n" => "number",
            _ => "string",
        };
        props[key] = if ty == "*" {
            json!({"type":["object","boolean"]})
        } else {
            json!({"type":kind})
        };
    }
    json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":props,"required":required,"additionalProperties":false}})
}
fn invalid(schema: &Value, a: &Value) -> Option<Value> {
    let props = &schema["properties"];
    let fail = |code: &str, k: &str| {
        Some(
            json!({"ok":false,"error":{"code":format!("HEPH-CONTRACT-{code}"),"message":format!("Invalid argument /{k}"),"pointer":format!("/{k}"),"hint":"See tools/list for the input schema."}}),
        )
    };
    for k in schema["required"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
    {
        if a.get(k).is_none() {
            return fail("MISSING-FIELD", k);
        }
    }
    for (k, v) in a.as_object()? {
        if props.get(k).is_none() {
            return fail("UNKNOWN-FIELD", k);
        }
        let valid = match props[k]["type"].as_str() {
            Some("string") => v.is_string(),
            Some("integer") => v.is_u64(),
            Some("number") => v.is_number(),
            Some("object") => v.is_object(),
            Some("array") => v.is_array(),
            Some("boolean") => v.is_boolean(),
            _ => v.is_boolean() || v.is_object(),
        };
        if !valid {
            return fail("TYPE-MISMATCH", k);
        }
    }
    None
}
const GUIDE: &str = include_str!("../../../docs/guides/quickstart-ai-agent-and-threejs.md");
fn rpc_error(id: &Value, code: i32, reason: &str) -> Value {
    let message = match code {
        -32700 => "Parse error",
        -32600 => "Invalid Request",
        -32601 => "Method not found",
        -32602 => "Invalid params",
        -32002 => "Resource not found",
        _ => "Internal error",
    };
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message,"data":{"code":reason}}})
}
struct Gateway {
    root: std::path::PathBuf,
    play: Option<String>,
    client: reqwest::Client,
    port: u16,
    token: String,
    session: String,
    actor: String,
    packs: BTreeSet<String>,
    ready: bool,
    changed: bool,
}
impl Gateway {
    async fn connect(root: &Path) -> Result<Self> {
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(120))
            .build()?;
        let mut g = Self {
            root: root.to_owned(),
            play: None,
            client,
            port: 0,
            token: String::new(),
            session: session_id(),
            actor: "agent:unknown".into(),
            packs: BTreeSet::new(),
            ready: false,
            changed: false,
        };
        for attempt in 0..10 {
            if let Ok(bytes) = std::fs::read(root.join(".heph/daemon.json"))
                && let Ok(c) = serde_json::from_slice::<Value>(&bytes)
                && g.credentials(&c).is_ok()
                && matches!(tokio::time::timeout(Duration::from_secs(2),g.request("project.status",&json!({}))).await,Ok(Ok(v)) if v["ok"]==true)
            {
                return Ok(g);
            }
            match Server::bind(root, 0, None, true).await {
                Ok(server) => {
                    g.credentials(&server.credentials())?;
                    tokio::spawn(server.run());
                    return Ok(g);
                }
                Err(e) if attempt < 9 && e.to_string().contains("already running") => {
                    tokio::time::sleep(Duration::from_millis(100)).await
                }
                Err(e) => return Err(e),
            }
        }
        anyhow::bail!("daemon unavailable")
    }
    fn credentials(&mut self, c: &Value) -> Result<()> {
        self.port = u16::try_from(c["port"].as_u64().context("invalid daemon port")?)?;
        self.token = c["token"]
            .as_str()
            .context("invalid daemon credentials")?
            .into();
        Ok(())
    }
    async fn call(&mut self, name: &str, args: &Value) -> Result<Value> {
        let mut a = args.clone();
        let uses_play = matches!(
            name,
            "play.step" | "play.raycast" | "play.snapshot" | "play.restore" | "xr.pose.inject"
        );
        if uses_play
            && a.get("playId").is_none()
            && let Some(id) = &self.play
        {
            a["playId"] = json!(id);
        }
        let response = match self.request(name, &a).await {
            Ok(v) => v,
            Err(e)
                if e.downcast_ref::<reqwest::Error>()
                    .is_some_and(reqwest::Error::is_connect) =>
            {
                // Only reconnect after failure to establish a connection. Never repeat an
                // ambiguous write when the peer may have already committed it.
                let other = Self::connect(&self.root).await?;
                self.port = other.port;
                self.token = other.token;
                self.request(name, &a).await?
            }
            Err(e) => return Err(e),
        };
        if name == "play.start" && response["ok"] == true {
            self.play = response["playId"].as_str().map(String::from);
        }
        Ok(response)
    }
    async fn request(&self, name: &str, a: &Value) -> Result<Value> {
        let url = format!("http://127.0.0.1:{}/v1/agent/call", self.port);
        Ok(self
            .client
            .post(url)
            .bearer_auth(&self.token)
            .json(&json!({"tool":name,"args":a,"session":self.session,"actor":self.actor}))
            .send()
            .await?
            .json()
            .await?)
    }
    fn visible(&self, pack: &str) -> bool {
        pack.is_empty() || self.packs.contains(pack)
    }
    async fn handle(&mut self, msg: Value) -> Option<Value> {
        let id = &msg["id"];
        let p = &msg["params"];
        let bad = || rpc_error(id, -32602, "HEPH-CONTRACT-SCHEMA-INVALID");
        if msg["jsonrpc"] != "2.0"
            || !msg["method"].is_string()
            || !(id.is_null() || id.is_string() || id.is_number())
        {
            return Some(rpc_error(&Value::Null, -32600, "HEPH-IO-PROTOCOL"));
        }
        msg.get("id")?;
        let method = msg["method"].as_str()?;
        if (!self.ready && !matches!(method, "initialize" | "ping"))
            || (self.ready && method == "initialize")
        {
            return Some(rpc_error(id, -32600, "HEPH-IO-PROTOCOL"));
        }
        if !p.is_null() && !p.is_object() {
            return Some(bad());
        }
        let result = match method {
            "initialize" => {
                self.ready = true;
                let name: String = p["clientInfo"]["name"]
                    .as_str()
                    .unwrap_or_default()
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || "._-".contains(*c))
                    .take(64)
                    .collect();
                if !name.is_empty() {
                    self.actor = format!("agent:{name}")
                }
                json!({"protocolVersion":"2024-11-05","capabilities":{"tools":{"listChanged":true},"resources":{"listChanged":false}},"serverInfo":{"name":"heph-agent","version":VERSION},"_meta":{"heph":{"sessionId":self.session,"daemon":{"port":self.port}}}})
            }
            "ping" => json!({}),
            "resources/list" | "tools/list" if !p["cursor"].is_null() => return Some(bad()),
            "tools/list" => {
                json!({"tools":TOOLS.iter().filter(|t|self.visible(t.0)).map(|t|schema(t.1,t.2,t.3)).collect::<Vec<_>>()})
            }
            "tools/call" => {
                let Some(name) = p["name"].as_str() else {
                    return Some(bad());
                };
                let Some(t) = TOOLS.iter().find(|t| t.1 == name && self.visible(t.0)) else {
                    return Some(rpc_error(id, -32602, "HEPH-CONTRACT-UNKNOWN-TOOL"));
                };
                let empty = json!({});
                let a = p.get("arguments").unwrap_or(&empty);
                if !a.is_object() {
                    return Some(bad());
                }
                let mut data = if let Some(v) = invalid(&schema(name, t.2, t.3)["inputSchema"], a) {
                    v
                } else if name == "tools.enable" {
                    let list = a
                        .get("enable")
                        .or_else(|| a.get("packs"))
                        .cloned()
                        .unwrap_or(json!([a["pack"]]));
                    match serde_json::from_value::<Vec<String>>(list) {
                        Ok(names)
                            if !names.is_empty()
                                && names.iter().all(|n| {
                                    matches!(n.as_str(), "xr" | "2d" | "web" | "forge")
                                }) =>
                        {
                            let before = self.packs.len();
                            self.packs.extend(names);
                            self.changed = self.packs.len() != before;
                            json!({"ok":true,"enabled":self.packs})
                        }
                        _ => {
                            json!({"ok":false,"error":{"code":"HEPH-CONTRACT-RANGE","message":"Expected xr, 2d, web or forge"}})
                        }
                    }
                } else if name == "explain.get" {
                    let topic = a["tool"]
                        .as_str()
                        .or_else(|| a["topic"].as_str())
                        .unwrap_or("");
                    if let Some(t) = TOOLS.iter().find(|t| t.1 == topic) {
                        json!({"ok":true,"tool":schema(t.1,t.2,t.3)})
                    } else {
                        json!({"ok":true,"guide":GUIDE})
                    }
                } else if name == "forge.presets" {
                    json!({"ok":true,"presets":heph_forge::integration::presets()})
                } else if name == "forge.build" {
                    self.call(name, a).await.unwrap_or_else(|_| {
                        json!({"ok":false,"error":{"code":"HEPH-IO-DAEMON-DISCONNECTED","message":"Local daemon unavailable"}})
                    })
                } else {
                    self.call(name,a).await.unwrap_or_else(|_|json!({"ok":false,"error":{"code":"HEPH-IO-DAEMON-DISCONNECTED","message":"Local daemon unavailable"}}))
                };
                let failed = data["ok"] == false;
                if failed && data["error"].is_null() {
                    data["error"] =
                        json!({"code":"HEPH-VERIFY-FAILED","message":"See diagnostic report"})
                }
                json!({"isError":failed,"content":[{"type":"text","text":data.to_string()}],"structuredContent":data})
            }
            "resources/list" => {
                json!({"resources":RESOURCES.map(|(path,name)|json!({"uri":format!("heph://{path}"),"name":name,"mimeType":mime(path)}))})
            }
            "resources/templates/list" => json!({"resourceTemplates":[]}),
            "resources/read" => {
                let Some(path) = p["uri"].as_str().and_then(|u| u.strip_prefix("heph://")) else {
                    return Some(bad());
                };
                let text = match path {
                    "schemas/project" => {
                        include_str!("../../../docs/specs/schemas/project.schema.json").into()
                    }
                    "schemas/scene" => {
                        include_str!("../../../docs/specs/schemas/scene.schema.json").into()
                    }
                    "docs/quickstart" => GUIDE.into(),
                    "project/manifest" | "scene/main" => {
                        let scene = path == "scene/main";
                        let Ok(doc) = self
                            .call(
                                if scene { "scene.read" } else { "manifest" },
                                &if scene {
                                    json!({"scene":"main"})
                                } else {
                                    json!({})
                                },
                            )
                            .await
                        else {
                            return Some(rpc_error(id, -32002, "HEPH-IO-NOT-FOUND"));
                        };
                        if doc["ok"] == false {
                            return Some(rpc_error(id, -32002, "HEPH-IO-NOT-FOUND"));
                        }
                        if scene {
                            doc["doc"].to_string()
                        } else {
                            doc.to_string()
                        }
                    }
                    _ => return Some(rpc_error(id, -32002, "HEPH-CONTRACT-UNKNOWN-TOPIC")),
                };
                json!({"contents":[{"uri":p["uri"],"mimeType":mime(path),"text":text}]})
            }
            _ => return Some(rpc_error(id, -32601, "HEPH-CONTRACT-UNKNOWN-COMMAND")),
        };
        Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }
}
fn mime(path: &str) -> &'static str {
    if path.starts_with("docs/") {
        "text/markdown"
    } else {
        "application/json"
    }
}
async fn emit(out: &mut io::Stdout, v: Value) -> io::Result<()> {
    out.write_all(format!("{v}\n").as_bytes()).await?;
    out.flush().await
}
pub async fn run(root: &Path) -> Result<()> {
    let mut gateway = Gateway::connect(root).await?;
    let mut input = BufReader::new(io::stdin());
    let mut out = io::stdout();
    let mut line = vec![];
    loop {
        line.clear();
        let n = (&mut input)
            .take(LIMIT + 2)
            .read_until(b'\n', &mut line)
            .await?;
        if n == 0 {
            break;
        }
        let terminated = line.last() == Some(&b'\n');
        if terminated {
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
        }
        let response = if line.len() as u64 > LIMIT {
            if !terminated {
                loop {
                    line.clear();
                    if (&mut input).take(8192).read_until(b'\n', &mut line).await? == 0
                        || line.last() == Some(&b'\n')
                    {
                        break;
                    }
                }
            }
            Some(rpc_error(&Value::Null, -32600, "HEPH-CONTRACT-RANGE"))
        } else {
            match serde_json::from_slice(&line) {
                Ok(v) => gateway.handle(v).await,
                Err(_) => Some(rpc_error(
                    &Value::Null,
                    -32700,
                    "HEPH-CONTRACT-SCHEMA-INVALID",
                )),
            }
        };
        if let Some(v) = response
            && let Err(e) = emit(&mut out, v).await
        {
            if e.kind() == io::ErrorKind::BrokenPipe {
                break;
            }
            return Err(e.into());
        }
        if std::mem::take(&mut gateway.changed) {
            emit(
                &mut out,
                json!({"jsonrpc":"2.0","method":"notifications/tools/list_changed"}),
            )
            .await?
        }
    }
    let _ = gateway.request("workspace.lease.release", &json!({})).await;
    Ok(())
}
