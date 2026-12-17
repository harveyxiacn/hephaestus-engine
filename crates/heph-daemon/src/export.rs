use super::*;
use std::{io::Write, path::Component};

const THREE: &str = include_str!("../vendor/three/three.module.min.js");
const LICENSE: &str = include_str!("../vendor/three/LICENSE");
const RENDER: &str = include_str!("viewer.js");

impl Engine {
    pub fn export(&self, a: &Value, local_cli: bool) -> Result<Value> {
        let targets = json!(self.project.manifest.export);
        let target = if targets["targets"]
            .as_array()
            .is_some_and(|t| t.contains(&json!("threejs")))
        {
            "threejs"
        } else {
            "web"
        };
        self.ws
            .policy()
            .check_export(&self.actor, &self.project.manifest, target, false)?;
        ensure!(
            verify::check_project(&self.project).clean(),
            "export precheck failed"
        );
        let path = self.scene(a, &self.active)?;
        let snap = self.snapshot(&path, self.ws.head_seq())?;
        let scene = serde_json::to_string(&snap["doc"])?;
        let requested = Path::new(a["outDir"].as_str().unwrap_or("dist/web-threejs"));
        let root = self.ws.root();
        let dir = if local_cli {
            requested.to_path_buf()
        } else {
            let relative = if requested.is_absolute() {
                requested
                    .strip_prefix(root)
                    .or_else(|_| {
                        requested.strip_prefix(root.to_string_lossy().trim_start_matches(r"\\?\"))
                    })
                    .context("output outside project")?
            } else {
                requested
            };
            ensure!(
                relative
                    .components()
                    .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
                    && !relative.starts_with(".heph"),
                "output outside project"
            );
            let mut dest = root.to_owned();
            for c in relative.components() {
                dest.push(c);
                if dest.symlink_metadata().is_ok() {
                    ensure!(
                        dest.canonicalize()?.starts_with(root) && !dest.is_symlink(),
                        "output outside project"
                    )
                }
            }
            ensure!(dest != root, "output outside project");
            dest
        };
        // Embed the module as a data URL so even file:// needs no fetch or CORS exception.
        let html = format!(
            r#"<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Hephaestus · Three.js</title><style>body{{margin:0;background:#111822}}canvas{{display:block}}</style></head><body><script type="module">
 import * as T from 'data:text/javascript;base64,{}';
 const doc={};
 {}
 </script></body></html>"#,
            base64::Engine::encode(&base64::engine::general_purpose::STANDARD, THREE),
            scene.replace('<', "\\u003c"),
            RENDER
        );
        let payload = [
            ("scene.json", scene.as_str()),
            ("index.html", html.as_str()),
            ("THREE-LICENSE.txt", LICENSE),
        ];
        let mut files = payload
            .iter()
            .map(|(p, s)| file_info(p, s))
            .collect::<Vec<_>>();
        let manifest = json!({"target":"web-threejs","revision":snap["revision"],"sceneHash":snap["sceneHash"],"threeVersion":"0.170.0","files":files,"contentHash":hex(&blake3(&serde_json::to_vec(&files)?)),"unsupported":["external meshes and textures (collider proxies)","behaviours","simulation","XR device input","audio"]});
        let text = serde_json::to_string_pretty(&manifest)?;
        fs::create_dir_all(&dir)?;
        for (name, body) in payload
            .into_iter()
            .chain([("manifest.json", text.as_str())])
        {
            let path = dir.join(name);
            if path.exists() {
                ensure!(
                    !path.is_symlink() && fs::read(&path)? == body.as_bytes(),
                    "output already exists with different contents: {name}"
                );
                continue;
            }
            fs::File::create_new(path)?.write_all(body.as_bytes())?;
        }
        files.push(file_info("manifest.json", &text));
        Ok(
            json!({"ok":true,"status":"succeeded","jobId":random_id("job"),"result":{"outDir":dir,"files":files,"manifest":manifest}}),
        )
    }
}
fn file_info(path: &str, s: &str) -> Value {
    json!({"path":path,"bytes":s.len(),"sha256":verify::evidence::sha256_hex(s.as_bytes())})
}
