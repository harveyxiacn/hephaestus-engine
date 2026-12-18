use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdout, Command, Stdio},
};
struct Client {
    child: Child,
    reader: BufReader<ChildStdout>,
    seq: u32,
}
impl Client {
    fn new(root: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_heph-agent"))
            .arg("--project")
            .arg(root)
            .stdout(Stdio::piped())
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let reader = BufReader::new(child.stdout.take().unwrap());
        let mut c = Self {
            child,
            reader,
            seq: 0,
        };
        assert_eq!(
            c.rpc("initialize", json!({"protocolVersion":"2024-11-05"}))["result"]["protocolVersion"],
            "2024-11-05"
        );
        c
    }
    fn rpc(&mut self, method: &str, params: Value) -> Value {
        self.seq += 1;
        writeln!(
            self.child.stdin.as_mut().unwrap(),
            "{}",
            json!({"jsonrpc":"2.0","id":self.seq,"method":method,"params":params})
        )
        .unwrap();
        loop {
            let mut line = String::new();
            assert!(
                self.reader.read_line(&mut line).unwrap() > 0,
                "unexpected EOF"
            );
            let v: Value = serde_json::from_str(&line).unwrap();
            if v["method"] == "notifications/tools/list_changed" {
                continue;
            }
            assert_eq!(v["id"], self.seq);
            return v;
        }
    }
    fn call(&mut self, name: &str, a: Value) -> Value {
        let r = self.rpc("tools/call", json!({"name":name,"arguments":a}));
        assert_eq!(r["result"]["isError"], false, "{name}: {r}");
        r["result"]["structuredContent"].clone()
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }
}
fn copy(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in src.read_dir().unwrap() {
        let e = entry.unwrap();
        if e.file_name() == ".heph" {
            continue;
        }
        let path = dst.join(e.file_name());
        if e.path().is_dir() {
            copy(&e.path(), &path)
        } else {
            fs::copy(e.path(), path).unwrap();
        }
    }
}
#[test]
fn shared_workspace() {
    let temp = tempfile::tempdir().unwrap();
    copy(Path::new("../../examples/xr-spatial-lab"), temp.path());
    let mut a = Client::new(temp.path());
    let list = a.rpc("tools/list", json!({}));
    assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 16);
    assert!(list.to_string().len() < 7200);
    assert_eq!(
        a.rpc("tools/call", json!({"name":"xr.pose.inject"}))["error"]["code"],
        -32602
    );
    let mut b = Client::new(temp.path());
    let rev = a.call("project.status", json!({}))["revision"].clone();
    a.call("workspace.lease.acquire", json!({"scopes":["scene:main"]}));
    let conflict = b.rpc(
        "tools/call",
        json!({"name":"workspace.lease.acquire","arguments":{"scope":"scene:main"}}),
    );
    assert_eq!(conflict["result"]["isError"], true, "{conflict}");
    assert!(
        conflict["result"]["structuredContent"]["error"]["code"]
            .as_str()
            .unwrap()
            .contains("LEASE")
    );
    a.call("workspace.lease.release", json!({}));
    let mut patch = json!({"ops":[{"op":"replace","path":"/name","value":"Lab"}],"ifRevision":rev,"dryRun":true});
    assert_eq!(a.call("scene.patch", patch.clone())["revision"], rev);
    patch["dryRun"] = json!(false);
    patch["clientOpId"] = json!("op_11223344");
    a.call("scene.patch", patch.clone());
    assert_eq!(a.call("scene.patch", patch)["replayed"], true);
    let merged=b.call("scene.patch",json!({"ifRevision":rev,"ops":[{"op":"replace","path":"/entities/0/name","value":"First"}]}));
    assert_eq!(merged["merged"], true);
    let r = a.call("check.run", json!({}));
    a.call("evidence.get", json!({"id":r["evidenceId"]}));
    let play = a.call("play.start", json!({}));
    assert_eq!(
        a.call("play.step", json!({"playId":play["playId"],"ticks":3}))["tick"],
        3
    );
    a.call("tools.enable", json!({"pack":"xr"}));
    assert_eq!(
        a.rpc("tools/list", json!({}))["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        18
    );
    a.call(
        "xr.pose.inject",
        json!({"frame":{"tracking":1,"head":{"p":[0,1600,0],"q":{"idx":3,"v":[0,0,0]}}}}),
    );
    a.call("play.step", json!({}));
    a.call("tools.enable", json!({"pack":"forge"}));
    let presets = a.call("forge.presets", json!({}));
    assert_eq!(
        presets["presets"].as_array().unwrap().len(),
        heph_forge::assets::BUILTIN_RECIPE_NAMES.len()
    );
    assert_eq!(presets["presets"][0]["recipe"]["name"], "gate_arch");
    let forged = a.call(
        "forge.build",
        json!({"lod":1,"recipe":{"name":"agent_box","root":{"kind":"box","size":[1.0,1.0,1.0]}}}),
    );
    assert_eq!(forged["lod"], 1);
    assert_eq!(forged["stats"]["lodTriangles"].as_array().unwrap().len(), 3);
    let asset = temp.path().join(forged["assetPath"].as_str().unwrap());
    assert_eq!(&fs::read(asset).unwrap()[..4], b"glTF");
    for uri in [
        "scene/main",
        "project/manifest",
        "schemas/scene",
        "schemas/project",
        "docs/quickstart",
    ] {
        let r = a.rpc("resources/read", json!({"uri":format!("heph://{uri}")}));
        let text = r["result"]["contents"][0]["text"].as_str().unwrap();
        if uri == "scene/main" {
            let doc: Value = serde_json::from_str(text).unwrap();
            assert_eq!(doc["name"], "Lab");
            assert_eq!(doc["entities"][0]["name"], "First");
        }
    }

    let b_play = b.call("play.start", json!({}));
    assert_ne!(b_play["playId"], play["playId"]);
    assert_eq!(a.call("play.step", json!({}))["tick"], 5);
    assert_eq!(b.call("play.step", json!({}))["tick"], 1);
    b.call("tools.enable", json!({"enable":["2d","web"]}));
    b.call("twod.physics.check", json!({}));
    b.call("bridge.status", json!({}));
    b.call("threejs.export", json!({"outDir":"dist/offline"}));
    let result = b.rpc(
        "tools/call",
        json!({"name":"scene.patch","arguments":{"bogus":true}}),
    );
    assert_eq!(result["result"]["isError"], true);
    drop(a);
    // The original process hosted the daemon. B can reopen the persisted head.
    assert_eq!(
        b.call("project.status", json!({}))["revision"],
        forged["revision"]
    );
    b.call("workspace.revert", json!({"toSeq":rev}));
    assert_ne!(b.call("scene.read", json!({}))["doc"]["name"], "Lab");
}
