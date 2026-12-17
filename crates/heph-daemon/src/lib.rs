//! Shared project commands for the loopback server, CLI and MCP.
mod export;
mod http;
mod play;
use anyhow::{Context, Result, bail, ensure};
use heph_format::{Json, blake3, hex};
use heph_verify::{self as verify, LoadedProject};
use heph_workspace::{RevertRequest, Workspace, WorkspaceError, WriteOp, WriteRequest, rfc3339};
pub use http::Server;
use play::Play;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn random_id(prefix: &str) -> String {
    format!("{prefix}_{:032x}", rand::random::<u128>())
}
pub fn session_id() -> String {
    format!("ses_{:08x}", rand::random::<u32>())
}
fn required<'a>(a: &'a Value, k: &str) -> Result<&'a str> {
    a[k].as_str()
        .with_context(|| format!("expected string /{k}"))
}
fn number(a: &Value, k: &str, default: u64) -> Result<u64> {
    match a.get(k) {
        None => Ok(default),
        Some(v) => v
            .as_u64()
            .with_context(|| format!("expected unsigned integer /{k}")),
    }
}
pub fn error(e: &anyhow::Error) -> Value {
    let mut err = if let Some(w) = e.downcast_ref::<WorkspaceError>() {
        let mut v = json!(w);
        v["code"] = json!(w.code_str());
        v["rule"] = json!(w.rule());
        v
    } else {
        let msg = e.to_string();
        let code = match msg.as_str() {
            "unknown play" => "HEPH-PLAY-NO-SESSION",
            "missing scene" | "unknown snapshot" => "HEPH-IO-NOT-FOUND",
            "output outside project" => "HEPH-POLICY-DENIED",
            _ if msg.starts_with("unknown action") => "HEPH-CONTRACT-UNKNOWN-ACTION",
            _ if msg.starts_with("unknown field") => "HEPH-CONTRACT-UNKNOWN-FIELD",
            _ if e.is::<std::io::Error>() => "HEPH-IO-ERROR",
            _ => "HEPH-CONTRACT-SCHEMA-INVALID",
        };
        json!({"code":code,"message":msg})
    };
    if let Some(pointer) = e.to_string().strip_prefix("unknown field ") {
        err["pointer"] = json!(pointer)
    }
    json!({"ok":false,"error":err})
}
fn page(mut items: Vec<Value>, a: &Value) -> Result<Value> {
    let from = number(a, "sinceTick", 0)?;
    let to = number(a, "untilTick", u64::MAX)?;
    items.retain(|v| {
        v["tick"].as_u64().is_none_or(|t| (from..=to).contains(&t))
            && a["entity"]
                .as_str()
                .is_none_or(|id| ["source", "target", "a", "b"].iter().any(|k| v[*k] == id))
            && a["type"]
                .as_str()
                .is_none_or(|types| types.split(',').any(|t| v["type"] == t))
            && a["component"].as_str().is_none_or(|c| {
                v["components"].get(c).is_some()
                    || v["components"]
                        .as_array()
                        .is_some_and(|list| list.contains(&json!(c)))
            })
            && a["tag"].as_str().is_none_or(|tag| {
                v["tags"]
                    .as_array()
                    .is_some_and(|t| t.contains(&json!(tag)))
            })
    });
    let limit =
        number(a, "limit", 50)?.clamp(1, if a["detail"] == "full" { 5000 } else { 200 }) as usize;
    let cursor = number(a, "cursor", 0)? as usize;
    let total = items.len();
    ensure!(cursor <= total, "bad cursor");
    let next = cursor + limit;
    Ok(
        json!({"total":total,"items":items.into_iter().skip(cursor).take(limit).collect::<Vec<_>>(),"nextCursor":(next<total).then(||next.to_string())}),
    )
}
pub fn tests(p: &LoadedProject, spec: Option<&str>) -> Result<Value> {
    let paths = match spec {
        Some(s) => vec![s.replace('\\', "/")],
        None => p
            .files
            .keys()
            .filter(|k| k.ends_with(".hephspec.json"))
            .cloned()
            .collect(),
    };
    ensure!(!paths.is_empty(), "no .hephspec.json files");
    let mut code = 0;
    let mut reports = vec![];
    for path in paths {
        let r = verify::run_spec_file(p, &path, &mut verify::NullHost, &Default::default());
        code = code.max(r.exit_code());
        reports.push(json!({"path":path,"report":r}));
    }
    Ok(json!({"ok":code==0,"exitCode":code,"reports":reports}))
}

pub fn signed_check(
    ws: &mut Workspace,
    report: &verify::CheckReport,
    actor: &str,
    session: &str,
) -> Result<Value> {
    let ctx = verify::EvidenceContext {
        seq: Some(ws.head_seq()),
        tree_hash: ws.tree_hash(),
        actor: actor.into(),
        session: Some(session.into()),
        created_at: rfc3339(ws.now_ms()),
        claim_ids: vec![],
        scope: vec![],
    };
    let bundle = verify::check_bundle(report, ctx, "default");
    let files: BTreeMap<_, _> = bundle
        .attachments
        .iter()
        .map(|a| (a.id.clone(), a.bytes.clone()))
        .collect();
    let key = verify::signing_key_from_seed(rand::random());
    let mut ev = verify::build_evidence(bundle)?;
    verify::sign_evidence(&mut ev, &key)?;
    verify::verify_evidence(&ev, &[key.verifying_key()], &files, true)?;
    ws.attach_evidence(&ev)?;
    Ok(
        json!({"evidence":ev,"publicKey":hex(key.verifying_key().as_bytes()),"attachments":files,"verified":true}),
    )
}

pub struct Engine {
    ws: Workspace,
    project: LoadedProject,
    plays: BTreeMap<String, Play>,
    active: String,
    pub session: String,
    pub actor: String,
}
impl Engine {
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().canonicalize()?;
        LoadedProject::load(&root)?;
        let ws = Workspace::open(root)?;
        let project = load_head(&ws)?;
        let play = Play::new(&project, project.start_scene().into())?;
        let active = random_id("preview");
        Ok(Self {
            ws,
            project,
            plays: BTreeMap::from([(active.clone(), play)]),
            active,
            session: session_id(),
            actor: "agent:heph".into(),
        })
    }
    fn scene(&self, a: &Value, id: &str) -> Result<String> {
        let play = self.plays.get(id).context("unknown play")?;
        self.project
            .scene_path(a["scene"].as_str().unwrap_or(&play.path))
            .context("missing scene")
    }
    fn snapshot(&self, path: &str, seq: u64) -> Result<Value> {
        let rev = self.ws.revision(seq)?;
        let doc = Json::parse_bytes(&self.ws.read_file_at(seq, path)?.context("missing scene")?)?
            .to_value();
        let coord =
            json!({"unit":"m","up":"Y","handedness":"right","forward":"-Z","quaternion":"xyzw"});
        let hash = hex(&blake3(
            Json::from_value(&json!([coord, doc, []]))
                .to_canonical_string()
                .as_bytes(),
        ));
        Ok(
            json!({"ok":true,"schemaVersion":1,"snapshotId":format!("scene_{hash}"),"scene":doc["id"],"revision":seq,"treeHash":rev.tree_hash,"sceneHash":hash,"coord":coord,"doc":doc,"assets":[],"meta":{"entityCount":doc["entities"].as_array().map(Vec::len),"truncated":false,"nextCursor":null}}),
        )
    }
    fn refresh(&mut self) -> Result<()> {
        self.project = load_head(&self.ws)?;
        // Refresh the editor preview only. Explicit play sessions keep their starting world.
        let id = self
            .plays
            .keys()
            .find(|id| id.starts_with("preview_"))
            .cloned();
        if let Some(id) = id {
            let path = self.plays[&id].path.clone();
            self.plays.insert(id, Play::new(&self.project, path)?);
        }
        Ok(())
    }
    fn status(&self, id: &str, session: &str) -> Value {
        let p = &self.plays[id];
        let m = &self.project.manifest;
        let mode = json!(m).get("mode").cloned().unwrap_or(json!("3d"));
        json!({
            "engine":VERSION,"version":VERSION,"project":m.id,
            "revision":self.ws.head_seq(),"treeHash":self.ws.tree_hash(),
            "playIds":self.plays.keys().collect::<Vec<_>>(),"sessionId":session,
            "mode":mode,"capabilities":["scene","simulation","xr","threejs","bridge","forge"],
            "session":{"playId":id,"scene":p.path,"tick":p.tick(),"hz":m.sim.fixed_hz,
                "paused":p.paused,"timeScale":1,"engine":VERSION,
                "simContract":m.sim.sim_contract,"determinism":m.sim.determinism}
        })
    }
    fn patch(&mut self, a: &Value, id: &str, session: &str) -> Result<Value> {
        let path = self.scene(a, id)?;
        let before = self.ws.read_json(&path)?;
        let ops: Vec<heph_format::PatchOp> = serde_json::from_value(a["ops"].clone())?;
        let mut envelope = a.clone();
        envelope["actor"] = json!(self.actor);
        envelope["session"] = json!(session);
        envelope["ops"] = json!([]);
        let mut req: WriteRequest = serde_json::from_value(envelope)?;
        let count = ops.len();
        let seq = self.ws.head_seq();
        req.ops.push(WriteOp::Patch {
            path: path.clone(),
            ops: ops.clone(),
        });
        let result = self.ws.commit(&req)?;
        let (base, after) = if req.dry_run {
            let base = if let Some(rev) = req.if_revision {
                Json::parse_bytes(&self.ws.read_file_at(rev, &path)?.context("missing scene")?)?
            } else {
                before.clone()
            };
            let preview =
                heph_format::apply_patch(&base, &ops, &heph_format::PatchOptions::scene())?.doc;
            let merged = heph_format::merge3(&base, &preview, &before);
            (before, merged.merged)
        } else if result.replayed && result.revision > 1 {
            let read = |seq| -> Result<Json> {
                Ok(Json::parse_bytes(
                    &self.ws.read_file_at(seq, &path)?.context("missing scene")?,
                )?)
            };
            (read(result.revision - 1)?, read(result.revision)?)
        } else {
            if result.revision != seq {
                self.refresh()?
            }
            (before, self.ws.read_json(&path)?)
        };
        let mut v = json!(result);
        v["diff"] = json!(heph_format::diff(&base, &after));
        v["applied"] = json!(count);
        v["dryRun"] = json!(req.dry_run);
        v["scene"] = after.to_value();
        Ok(v)
    }
    pub fn call(&mut self, name: &str, a: &Value) -> Result<Value> {
        let id = a["playId"].as_str().unwrap_or(&self.active).to_owned();
        let session = a["session"].as_str().unwrap_or(&self.session).to_owned();
        let actor = self.actor.clone();
        let seq = self.ws.head_seq();
        ensure!(self.plays.contains_key(&id), "unknown play");
        let action = match name {
            "manifest" | "scene.list" | "scene.read" => "scene.read",
            "time" if a.get("paused").is_some() => "play.step",
            "entities" | "events" | "world/contacts" | "time" | "digests" | "xr.pose" => {
                "play.query"
            }
            "scene.reset" => "play.start",
            "xr.pose.inject" => "play.step",
            "xr.comfort.check" | "twod.physics.check" => "check.run",
            _ => name,
        };
        if !name.starts_with("workspace.") && name != "threejs.export" {
            self.ws.policy().authorize(&actor, action)?;
        }
        let mut result = match name {
            "project.status" => self.status(&id, &session),
            "manifest" => self.ws.read_json("heph.project.json")?.to_value(),
            "scene.list" => {
                let list=self.project.scenes.values().map(|s|{
                    let v=json!(s);
                    json!({"id":s.id,"name":s.name,"dimension":v["dimension"],"presentation":v["presentation"]})
                }).collect();
                page(list, a)?
            }
            "scene.read" => self.snapshot(&self.scene(a, &id)?, number(a, "revision", seq)?)?,
            "scene.reset" | "play.start" => {
                let path = self.scene(a, &id)?;
                let play = Play::new(&self.project, path.clone())?;
                let key = if name == "play.start" {
                    ensure!(self.plays.len() < 64, "play limit");
                    random_id("play")
                } else {
                    id.clone()
                };
                self.plays.insert(key.clone(), play);
                self.active = key.clone();
                json!({"playId":key,"scene":path,"revision":seq})
            }
            "forge.build" => {
                use base64::{Engine as _, engine::general_purpose::STANDARD};
                let mut args = a.clone();
                let fields = args.as_object_mut().context("expected Forge arguments")?;
                fields.remove("session");
                fields.remove("playId");
                let output = serde_json::from_value::<heph_forge::integration::BuildRequest>(args)?
                    .build()?;
                let path = format!("assets/forge/{}.glb", output.metadata.glb_hash);
                if let Some(existing) = self.ws.read_file_at(seq, &path)? {
                    ensure!(
                        existing == output.glb,
                        "Forge asset path occupied by different content"
                    );
                }
                let result = self.ws.commit(&WriteRequest {
                    actor: actor.clone(),
                    session: session.clone(),
                    ops: vec![WriteOp::PutBinary {
                        path: path.clone(),
                        content: STANDARD.encode(output.glb),
                    }],
                    ..Default::default()
                })?;
                if result.revision != seq {
                    self.refresh()?;
                }
                let mut v = json!(output.metadata);
                v["assetPath"] = json!(path);
                v["revision"] = json!(result.revision);
                v
            }
            "scene.patch" => self.patch(a, &id, &session)?,
            "workspace.lease.acquire" | "workspace.lease.release" => {
                let scopes: Vec<String> = if let Some(s) = a.get("scopes") {
                    serde_json::from_value(s.clone())?
                } else {
                    a["scope"].as_str().map(String::from).into_iter().collect()
                };
                let refs = scopes.iter().map(String::as_str).collect::<Vec<_>>();
                if name.ends_with("acquire") {
                    ensure!(!refs.is_empty(), "missing scopes");
                    json!({"lease":self.ws.acquire_lease(&actor,&session,&refs,a["ttlS"].as_u64(),a["note"].as_str(),false)?})
                } else {
                    json!({"released":self.ws.release_lease(&session,(!refs.is_empty()).then_some(refs.as_slice()))?})
                }
            }
            "workspace.revert" => {
                let mut v = a.clone();
                v["actor"] = json!(actor);
                v["session"] = json!(session);
                let req: RevertRequest = serde_json::from_value(v)?;
                let r = self.ws.revert(&req)?;
                if !req.dry_run {
                    self.refresh()?
                }
                json!(r)
            }
            "check.run" | "xr.comfort.check" | "twod.physics.check" => {
                let r = verify::check_project(&self.project);
                let mut v = json!(r);
                if name == "check.run" {
                    v["ok"] = json!(r.clean());
                    let bundle = signed_check(&mut self.ws, &r, &actor, &session)?;
                    v["evidenceId"] = bundle["evidence"]["id"].clone();
                    v["publicKey"] = bundle["publicKey"].clone()
                } else {
                    let prefix = if name.starts_with("xr") {
                        "xr-"
                    } else {
                        "twod-"
                    };
                    let issues = r
                        .issues
                        .iter()
                        .filter(|i| {
                            i.extra
                                .get("rule")
                                .and_then(Value::as_str)
                                .is_some_and(|s| s.starts_with(prefix))
                        })
                        .collect::<Vec<_>>();
                    let errors = issues
                        .iter()
                        .filter(|i| json!(i.severity) == "error")
                        .count();
                    v = json!({"ok":errors==0,"errors":errors,"issues":issues});
                }
                v
            }
            "test.run" => tests(&self.project, a["spec"].as_str())?,
            "evidence.get" => {
                json!({"evidence":self.ws.evidence().get(a["id"].as_str().or_else(||a["evidenceId"].as_str()).context("expected evidenceId")?)?})
            }
            "threejs.export" => self.export(a, false)?,
            "bridge.status" => json!({"protocol":"heph.bridge.v1","revision":seq,"playId":id}),
            _ => self
                .plays
                .get_mut(&id)
                .context("unknown play")?
                .run(name, a)?,
        };
        if name == "manifest" {
            return Ok(result);
        }
        let key = result["playId"].as_str().unwrap_or(&id);
        let p = self.plays.get(key).context("unknown play")?;
        if result["ok"].is_null() {
            result["ok"] = json!(true)
        }
        result["tick"] = json!(p.tick());
        result["digest"] = json!(p.digest());
        Ok(result)
    }
}
fn load_head(ws: &Workspace) -> Result<LoadedProject> {
    let files = ws
        .tree()
        .iter()
        .map(|(k, v)| Ok((k.clone(), ws.objects().get(&v.hash)?)))
        .collect::<Result<_>>()?;
    Ok(LoadedProject::from_files(files)?)
}
