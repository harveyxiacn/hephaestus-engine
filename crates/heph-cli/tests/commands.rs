use serde_json::Value;
use std::{fs, process::Command};

fn heph(args: &[&str], code: i32) -> Value {
    let result = Command::new(env!("CARGO_BIN_EXE_heph"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}

#[test]
fn commands() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("project");
    let project = root.to_str().unwrap();
    let bundle = temp.path().join("bundle.json");
    let out = temp.path().join("web");
    assert_eq!(heph(&["selftest"], 0)["cases"].as_array().unwrap().len(), 3);
    heph(&["new", project, "--template", "platformer-2d"], 0);
    let checked = heph(
        &[
            "check",
            project,
            "--json",
            "--evidence",
            bundle.to_str().unwrap(),
        ],
        0,
    );
    let signed: Value = serde_json::from_slice(&fs::read(bundle).unwrap()).unwrap();
    assert_eq!(checked["evidenceId"], signed["evidence"]["id"]);
    assert_eq!(signed["verified"], true);
    let replay = heph(&["replay", project, "--verify", "--ticks", "12"], 0);
    assert_eq!(replay["verified"], true);
    assert_eq!(replay["digests"].as_array().unwrap().len(), 12);
    heph(
        &[
            "test",
            project,
            "--spec",
            "tests/missing.hephspec.json",
            "--json",
        ],
        3,
    );
    let export = [
        "export",
        project,
        "--target",
        "web-threejs",
        "--out",
        out.to_str().unwrap(),
    ];
    let a = heph(&export, 0);
    let b = heph(&export, 0);
    assert_eq!(a["result"]["manifest"], b["result"]["manifest"]);
    let html = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(html.contains("data:text/javascript;base64,") && html.contains("new T.WebGLRenderer"));
}

#[test]
fn forge_commands() {
    let temp = tempfile::tempdir().unwrap();
    let out = temp.path().join("gate.glb");
    let presets = heph(&["forge", "presets"], 0);
    let presets = presets.as_array().unwrap();
    assert_eq!(
        presets.len(),
        heph_forge::assets::BUILTIN_RECIPE_NAMES.len()
    );
    assert_eq!(presets[0]["name"], "gate_arch");
    assert!(presets[0]["recipe"]["root"].is_object());

    let output = heph(
        &[
            "forge",
            "build",
            "--preset",
            "gate_arch",
            "--out",
            out.to_str().unwrap(),
            "--lod",
            "1",
        ],
        0,
    );
    assert_eq!(output["name"], "gate_arch");
    assert_eq!(output["lod"], 1);
    assert!(output["contentHash"].as_str().unwrap().len() == 64);
    assert!(output["glbHash"].as_str().unwrap().len() == 64);
    assert!(output["stats"]["lodTriangles"][1].as_u64().unwrap() > 0);
    assert_eq!(&fs::read(out).unwrap()[..4], b"glTF");
}
