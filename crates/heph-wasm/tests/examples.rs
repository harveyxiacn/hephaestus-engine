//! Integration tests against the three real example projects in `examples/`.
//!
//! These exercise the exact JSON files shipped with the repository, the
//! `@heph/api` / `@heph/three-bridge` frame contract, XR interaction and
//! portable snapshot/rollback.

use heph_wasm::WasmWorld;
use serde_json::{Value, json};

const KART_PROJECT: &str = include_str!("../../../examples/kart-demo/heph.project.json");
const KART_SCENE: &str = include_str!("../../../examples/kart-demo/scenes/main.scene.json");
const PLATFORMER_PROJECT: &str = include_str!("../../../examples/platformer-2d/heph.project.json");
const PLATFORMER_SCENE: &str =
    include_str!("../../../examples/platformer-2d/scenes/main.scene.json");
const XR_PROJECT: &str = include_str!("../../../examples/xr-spatial-lab/heph.project.json");
const XR_SCENE: &str = include_str!("../../../examples/xr-spatial-lab/scenes/main.scene.json");

const KART_UID: &str = "ent_7k3m9q2a";
const PLAYER_2D_UID: &str = "ent_p2a4y7d1";
const CUBE_A_UID: &str = "ent_c2b4e6a8";
const TABLE_UID: &str = "ent_t2a4b6e8";
const HEAD_UID: &str = "ent_h2a4d6h8";
const RIGHT_HAND_UID: &str = "ent_e7a4s6t8";

const EXAMPLES: [(&str, &str, &str); 3] = [
    ("kart-demo", KART_PROJECT, KART_SCENE),
    ("platformer-2d", PLATFORMER_PROJECT, PLATFORMER_SCENE),
    ("xr-spatial-lab", XR_PROJECT, XR_SCENE),
];

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("invalid JSON output: {e}\n{text}"))
}

fn pose<'a>(frame: &'a Value, uid: &str) -> &'a Value {
    frame["poses"]
        .as_array()
        .unwrap_or_else(|| panic!("poses must be an array: {frame}"))
        .iter()
        .find(|p| p["uid"] == uid)
        .unwrap_or_else(|| panic!("pose for {uid} missing in {frame}"))
}

fn assert_hex_digest(value: &Value, label: &str) {
    let text = value
        .as_str()
        .unwrap_or_else(|| panic!("{label} must be a string"));
    assert_eq!(text.len(), 64, "{label} must be 32 bytes of hex: {text}");
    assert!(
        text.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "{label} must be lowercase hex: {text}"
    );
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn assert_frame_contract(frame: &Value, expected_pose_count: usize) {
    let object = frame.as_object().expect("frame must be a JSON object");
    for key in ["treeHash", "tick", "digest", "poses"] {
        assert!(object.contains_key(key), "frame missing `{key}`: {frame}");
    }
    let tick = frame["tick"]
        .as_str()
        .expect("tick must be a decimal string");
    assert!(tick.parse::<u64>().is_ok(), "tick must be decimal: {tick}");
    assert_hex_digest(&frame["treeHash"], "treeHash");
    assert_hex_digest(&frame["digest"], "digest");
    let poses = frame["poses"].as_array().expect("poses must be an array");
    assert_eq!(poses.len(), expected_pose_count);
    for p in poses {
        assert!(p["uid"].is_string());
        assert!(p["parent"].is_null() || p["parent"].is_string());
        assert_eq!(p["pos"].as_array().map(Vec::len), Some(3));
        assert_eq!(p["rot"].as_array().map(Vec::len), Some(4));
        assert_eq!(p["scale"].as_array().map(Vec::len), Some(3));
    }
    // Recompute `treeHash` independently, byte-identical to three-bridge's `treeHashOf`.
    let joined = poses
        .iter()
        .map(|p| {
            format!(
                "{}>{}",
                p["uid"].as_str().unwrap(),
                p["parent"].as_str().unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join("|");
    assert_eq!(
        frame["treeHash"].as_str().unwrap(),
        hex(blake3::hash(joined.as_bytes()).as_bytes())
    );
}

#[test]
fn all_examples_load_and_export_contract_frames() {
    for (name, project, scene) in EXAMPLES {
        let scene_doc = parse(scene);
        let entities = scene_doc["entities"].as_array().unwrap();
        let mut world = WasmWorld::from_json(project, scene)
            .unwrap_or_else(|e| panic!("{name}: from_json failed: {e}"));
        assert_eq!(world.tick_str(), "0", "{name}");
        let digest = world.digest_hex();
        assert_hex_digest(&Value::String(digest.clone()), "digest_hex");

        let frame = parse(&world.get_frame_json());
        assert_frame_contract(&frame, entities.len());
        assert_eq!(frame["tick"], "0", "{name}");
        assert_eq!(frame["digest"], digest, "{name}");

        // Poses follow scene declaration order and preserve uids/parents/scales.
        for (pose_value, entity) in frame["poses"].as_array().unwrap().iter().zip(entities) {
            assert_eq!(pose_value["uid"], entity["uid"], "{name}");
            match entity["parent"].as_str() {
                Some(parent) => assert_eq!(pose_value["parent"], parent, "{name}"),
                None => assert!(pose_value["parent"].is_null(), "{name}"),
            }
            let scale = entity["transform"]["scale"].as_array().unwrap();
            for (got, expected) in pose_value["scale"].as_array().unwrap().iter().zip(scale) {
                assert!((got.as_f64().unwrap() - expected.as_f64().unwrap()).abs() < 1e-6);
            }
            // Initial rotations are normalized unit quaternions.
            let norm: f64 = pose_value["rot"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap().powi(2))
                .sum::<f64>()
                .sqrt();
            assert!(
                (norm - 1.0).abs() < 1e-4,
                "{name}: rotation not unit ({norm})"
            );
        }

        // One tick + a batch of ticks both produce contract frames.
        let step = parse(&world.step_json("{}").unwrap());
        for key in ["treeHash", "tick", "digest", "poses", "events"] {
            assert!(step.get(key).is_some(), "{name}: step missing `{key}`");
        }
        assert_frame_contract(&step, entities.len());
        assert_eq!(step["tick"], "1", "{name}");
        assert_eq!(step["digest"], world.digest_hex(), "{name}");
        assert!(step["events"].is_array(), "{name}");
        assert_eq!(parse(&world.get_frame_json())["tick"], "1", "{name}");

        let batch = parse(&world.step_n(7, "{}").unwrap());
        assert_frame_contract(&batch, entities.len());
        assert_eq!(batch["tick"], "8", "{name}");
        assert_eq!(world.tick_str(), "8", "{name}");
        assert_eq!(parse(&world.get_frame_json())["digest"], world.digest_hex());
    }
}

#[test]
fn step_n_matches_repeated_single_steps() {
    let mut batched = WasmWorld::from_json(KART_PROJECT, KART_SCENE).unwrap();
    let mut single = WasmWorld::from_json(KART_PROJECT, KART_SCENE).unwrap();
    let input = r#"{"hold": {"accelerate": 1.0, "brake": 0.0, "steer": 0.0, "drift": false}}"#;
    let batch = parse(&batched.step_n(45, input).unwrap());
    let mut last = Value::Null;
    for _ in 0..45 {
        last = parse(&single.step_json(input).unwrap());
    }
    assert_eq!(batch["tick"], "45");
    assert_eq!(last["tick"], "45");
    assert_eq!(batch["digest"], last["digest"]);
    assert_eq!(batch["treeHash"], last["treeHash"]);
    assert_eq!(batch["poses"], last["poses"]);
    assert_eq!(batched.digest_hex(), single.digest_hex());
    assert_eq!(batched.get_frame_json(), single.get_frame_json());

    // step_n(0) is a no-op that still returns the current frame.
    let before = batched.get_frame_json();
    let zero = parse(&batched.step_n(0, "{}").unwrap());
    assert_eq!(zero["tick"], "45");
    assert_eq!(zero["poses"], parse(&before)["poses"]);
    assert_eq!(zero["events"], json!([]));
    assert_eq!(batched.get_frame_json(), before);
}

#[test]
fn kart_digest_and_vehicle_motion_are_deterministic() {
    let mut a = WasmWorld::from_json(KART_PROJECT, KART_SCENE).unwrap();
    let mut b = WasmWorld::from_json(KART_PROJECT, KART_SCENE).unwrap();
    let input = r#"{"axes": [1.0, 0.0, 0.0]}"#;
    let frame_a = parse(&a.step_n(120, input).unwrap());
    let frame_b = parse(&b.step_n(120, input).unwrap());
    assert_eq!(a.digest_hex(), b.digest_hex());
    assert_eq!(frame_a, frame_b);
    assert_eq!(frame_a["tick"], "120");

    // The kart integrates gravity and throttle deterministically.
    let start_y = pose(
        &parse(
            &WasmWorld::from_json(KART_PROJECT, KART_SCENE)
                .unwrap()
                .get_frame_json(),
        ),
        KART_UID,
    )["pos"][1]
        .as_f64()
        .unwrap();
    let end = pose(&frame_a, KART_UID);
    assert!(end["pos"][1].as_f64().unwrap() < start_y + 1.0);
    assert_eq!(a.tick_str(), "120");
}

#[test]
fn platformer_falls_onto_ground_and_settles() {
    let mut world = WasmWorld::from_json(PLATFORMER_PROJECT, PLATFORMER_SCENE).unwrap();
    let start = parse(&world.get_frame_json());
    assert!((pose(&start, PLAYER_2D_UID)["pos"][1].as_f64().unwrap() - 1.8).abs() < 1e-4);

    let frame = parse(
        &world
            .step_n(120, r#"{"move_x": 1.0, "move_y": 0.0}"#)
            .unwrap(),
    );
    let player = pose(&frame, PLAYER_2D_UID);
    let y = player["pos"][1].as_f64().unwrap();
    // Ground top is y = 0, player box half-height 0.5.
    assert!(
        (y - 0.5).abs() < 0.05,
        "player should rest on ground, y={y}"
    );
    // 2D rigid bodies keep z locked.
    assert!((player["pos"][2].as_f64().unwrap()).abs() < 1e-5);
    assert!(frame["events"].is_array());
}

#[test]
fn xr_scene_rests_on_table_and_accepts_quantized_grab() {
    // Plain stepping: cubes fall the short gap onto the table.
    let mut calm = WasmWorld::from_json(XR_PROJECT, XR_SCENE).unwrap();
    let frame = parse(&calm.step_n(60, "{}").unwrap());
    let cube = pose(&frame, CUBE_A_UID);
    let y = cube["pos"][1].as_f64().unwrap();
    assert!((y - 0.8).abs() < 0.05, "Cube_A should rest on table, y={y}");

    // Quantized XR input drives the rig and grabs Cube_A.
    let mut world = WasmWorld::from_json(XR_PROJECT, XR_SCENE).unwrap();
    let head = qpose([0, 104858, 0]);
    let grip = qpose([0, 55706, -39322]);
    let grab_input = json!({
        "xr": xr_frame(0, head.clone(), Some(grip), 2)
    });
    let first = parse(&world.step_json(&grab_input.to_string()).unwrap());
    let head_pose = pose(&first, HEAD_UID);
    assert!((head_pose["pos"][1].as_f64().unwrap() - 1.6).abs() < 1e-3);
    let grab = first["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "xr.grab")
        .unwrap_or_else(|| panic!("expected xr.grab event: {first}"));
    assert_eq!(grab["tick"], "1");
    assert_eq!(grab["data"]["hand"], "right");
    assert_eq!(grab["data"]["uid"], CUBE_A_UID);

    // Move the gripping hand: the held cube follows the grip.
    let moved_grip = qpose([-19661, 65536, -39322]);
    let move_input = json!({"xr": xr_frame(1, head.clone(), Some(moved_grip.clone()), 2)});
    let second = parse(&world.step_json(&move_input.to_string()).unwrap());
    let moved = pose(&second, CUBE_A_UID);
    let moved_pos = [
        moved["pos"][0].as_f64().unwrap(),
        moved["pos"][1].as_f64().unwrap(),
        moved["pos"][2].as_f64().unwrap(),
    ];
    assert!((moved_pos[0] + 0.3).abs() < 0.01, "{moved_pos:?}");
    assert!((moved_pos[1] - 1.0).abs() < 0.01, "{moved_pos:?}");
    assert!((moved_pos[2] + 0.6).abs() < 0.01, "{moved_pos:?}");
    let hand = pose(&second, RIGHT_HAND_UID);
    assert!((hand["pos"][0].as_f64().unwrap() + 0.3).abs() < 0.01);
    assert!((hand["pos"][1].as_f64().unwrap() - 1.0).abs() < 0.01);

    // Release (buttons = 0): Release event, cube no longer pinned to the hand.
    let release_input = json!({"xr": xr_frame(2, Some(head.clone()), Some(moved_grip), 0)});
    let third = parse(&world.step_json(&release_input.to_string()).unwrap());
    let release = third["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "xr.release")
        .unwrap_or_else(|| panic!("expected xr.release event: {third}"));
    assert_eq!(release["data"]["hand"], "right");
    assert_eq!(release["data"]["uid"], CUBE_A_UID);

    // Malformed quantized frame (quaternion index 4) is rejected atomically.
    let before_tick = world.tick_str();
    let before_digest = world.digest_hex();
    let bad = json!({
        "xr": {
            "seq": 3, "session": "focused", "granted_caps": 0, "origin_epoch": 0,
            "space": "localFloor", "head": {"p": [0, 0, 0], "q": {"idx": 4, "v": [0, 0, 0]}},
            "tracking": 3,
            "hands": [hand_sample(None, 0), hand_sample(None, 0)],
            "gaze": null, "pointers": [], "events": []
        }
    });
    assert!(world.step_json(&bad.to_string()).is_err());
    assert_eq!(world.tick_str(), before_tick);
    assert_eq!(world.digest_hex(), before_digest);
}

fn qpose(p: [i32; 3]) -> Value {
    json!({"p": p, "q": {"idx": 3, "v": [0, 0, 0]}})
}

fn hand_sample(grip: Option<Value>, buttons: u32) -> Value {
    json!({
        "source": if grip.is_some() { "controller" } else { "none" },
        "grip": grip,
        "aim": null,
        "buttons": buttons,
        "touches": 0,
        "axes": [0, 0, 0, 0, 0, 0],
        "joints": null,
        "gestures": 0
    })
}

fn xr_frame(seq: u32, head: impl Into<Option<Value>>, grip: Option<Value>, buttons: u32) -> Value {
    json!({
        "seq": seq,
        "session": "focused",
        "granted_caps": 0,
        "origin_epoch": 0,
        "space": "localFloor",
        "head": head.into(),
        "tracking": 3,
        "hands": [hand_sample(None, 0), hand_sample(grip, buttons)],
        "gaze": null,
        "pointers": [],
        "events": []
    })
}

#[test]
fn snapshots_restore_bit_for_bit_for_all_examples() {
    let cases = [
        (
            "kart-demo",
            KART_PROJECT,
            KART_SCENE,
            r#"{"accelerate": 1.0}"#,
            r#"{"brake": 1.0}"#,
            12u32,
            25u32,
        ),
        (
            "platformer-2d",
            PLATFORMER_PROJECT,
            PLATFORMER_SCENE,
            r#"{"move_x": 1.0}"#,
            r#"{"move_x": 0.0}"#,
            9,
            31,
        ),
        ("xr-spatial-lab", XR_PROJECT, XR_SCENE, "{}", "{}", 15, 20),
    ];
    for (name, project, scene, input_a, input_b, warmup, later) in cases {
        let mut world = WasmWorld::from_json(project, scene).unwrap();
        world.step_n(warmup, input_a).unwrap();
        let snapshot = world.snapshot_bytes().unwrap();
        assert!(snapshot.starts_with(b"HEPHSNAP"), "{name}");
        let tick_at_snapshot = world.tick_str();
        let digest_at_snapshot = world.digest_hex();
        let frame_at_snapshot = world.get_frame_json();
        assert_eq!(tick_at_snapshot, warmup.to_string());

        let frame_after = parse(&world.step_n(later, input_b).unwrap());
        let digest_after = world.digest_hex();
        assert_ne!(digest_after, digest_at_snapshot, "{name}");
        assert_eq!(frame_after["tick"], (warmup + later).to_string());
        let frame_after_json = world.get_frame_json();

        world.restore_bytes(&snapshot).unwrap();
        assert_eq!(world.tick_str(), tick_at_snapshot, "{name}");
        assert_eq!(world.digest_hex(), digest_at_snapshot, "{name}");
        assert_eq!(world.get_frame_json(), frame_at_snapshot, "{name}");

        // Re-simulating the same future reproduces the same digest and frame.
        let replayed = parse(&world.step_n(later, input_b).unwrap());
        assert_eq!(replayed, frame_after, "{name}");
        assert_eq!(world.digest_hex(), digest_after, "{name}");
        assert_eq!(world.get_frame_json(), frame_after_json, "{name}");

        // A fresh instance of the same world can restore the portable snapshot.
        let mut fresh = WasmWorld::from_json(project, scene).unwrap();
        fresh.restore_bytes(&snapshot).unwrap();
        assert_eq!(fresh.tick_str(), tick_at_snapshot, "{name}");
        assert_eq!(fresh.digest_hex(), digest_at_snapshot, "{name}");
        assert_eq!(fresh.get_frame_json(), frame_at_snapshot, "{name}");
    }
}

#[test]
fn xr_snapshot_restores_mid_grab_history() {
    let mut world = WasmWorld::from_json(XR_PROJECT, XR_SCENE).unwrap();
    let head = qpose([0, 104858, 0]);
    let grab = json!({"xr": xr_frame(0, head.clone(), Some(qpose([0, 55706, -39322])), 2)});
    world.step_json(&grab.to_string()).unwrap();
    let snapshot = world.snapshot_bytes().unwrap();
    let digest_at_snapshot = world.digest_hex();

    let move_frame = json!({"xr": xr_frame(1, head, Some(qpose([-19661, 65536, -39322])), 2)});
    let moved = parse(&world.step_json(&move_frame.to_string()).unwrap());
    assert_ne!(world.digest_hex(), digest_at_snapshot);
    let digest_after = world.digest_hex();
    let cube_pos = pose(&moved, CUBE_A_UID)["pos"].clone();

    world.restore_bytes(&snapshot).unwrap();
    assert_eq!(world.digest_hex(), digest_at_snapshot);
    assert_eq!(world.tick_str(), "1");

    // Replaying the move after restore re-grabs with the same offset.
    let replayed = parse(&world.step_json(&move_frame.to_string()).unwrap());
    assert_eq!(world.digest_hex(), digest_after);
    assert_eq!(pose(&replayed, CUBE_A_UID)["pos"], cube_pos);
}

#[test]
fn restore_rejects_snapshots_from_another_world_atomically() {
    let mut kart = WasmWorld::from_json(KART_PROJECT, KART_SCENE).unwrap();
    kart.step_n(5, r#"{"accelerate": 1.0}"#).unwrap();
    let kart_snapshot = kart.snapshot_bytes().unwrap();

    let mut platformer = WasmWorld::from_json(PLATFORMER_PROJECT, PLATFORMER_SCENE).unwrap();
    platformer.step_n(3, "{}").unwrap();
    let before_digest = platformer.digest_hex();
    let before_frame = platformer.get_frame_json();

    let error = platformer.restore_bytes(&kart_snapshot).unwrap_err();
    assert!(error.contains("initial state"), "{error}");
    assert_eq!(platformer.digest_hex(), before_digest);
    assert_eq!(platformer.get_frame_json(), before_frame);

    assert!(platformer.restore_bytes(b"").is_err());
    assert!(platformer.restore_bytes(b"HEPHSNAPgarbage").is_err());
    let mut truncated = kart_snapshot.clone();
    truncated.truncate(truncated.len() / 2);
    assert!(platformer.restore_bytes(&truncated).is_err());
    assert_eq!(platformer.digest_hex(), before_digest);
}

#[test]
fn step_errors_are_reported_and_leave_state_untouched() {
    let mut world = WasmWorld::from_json(KART_PROJECT, KART_SCENE).unwrap();
    world.step_json("{}").unwrap();
    let digest = world.digest_hex();
    let frame = world.get_frame_json();

    assert!(world.step_json("{not json").is_err());
    assert!(world.step_json(r#"{"tick": 0}"#).is_err());
    assert!(world.step_json(r#"{"tick": "1"}"#).is_ok());
    let tick_after = world.tick_str();
    let digest_after = world.digest_hex();
    assert_eq!(tick_after, "2");
    assert_ne!(digest_after, digest);

    // step_n tick mismatch fails on its first tick and rolls back.
    let frame_after = world.get_frame_json();
    assert!(world.step_n(4, r#"{"tick": 9}"#).is_err());
    assert_eq!(world.tick_str(), tick_after);
    assert_eq!(world.digest_hex(), digest_after);
    assert_eq!(world.get_frame_json(), frame_after);

    // Invalid XR payload also fails cleanly.
    assert!(world.step_json(r#"{"xr": "not-json"}"#).is_err());
    assert_eq!(world.tick_str(), tick_after);
    assert_ne!(frame, frame_after);
}

#[test]
fn raycast_hits_table_and_reports_misses() {
    let world = WasmWorld::from_json(XR_PROJECT, XR_SCENE).unwrap();
    let hit = parse(&world.raycast_json(0.5, 5.0, -0.6, 0.0, -1.0, 0.0, 10.0));
    assert_eq!(hit["hit"], true, "{hit}");
    assert_eq!(hit["uid"], TABLE_UID, "{hit}");
    assert_eq!(hit["tick"], "0");
    let distance = hit["distance"].as_f64().unwrap();
    assert!((distance - 4.25).abs() < 1e-3, "distance={distance}");
    let point = hit["point"].as_array().unwrap();
    assert!((point[0].as_f64().unwrap() - 0.5).abs() < 1e-3);
    assert!((point[1].as_f64().unwrap() - 0.75).abs() < 1e-3);
    assert!((point[2].as_f64().unwrap() + 0.6).abs() < 1e-3);

    // Cube_A sits above the table at x = 0.
    let cube_hit = parse(&world.raycast_json(0.0, 5.0, -0.6, 0.0, -1.0, 0.0, 10.0));
    assert_eq!(cube_hit["uid"], CUBE_A_UID, "{cube_hit}");
    assert!((cube_hit["distance"].as_f64().unwrap() - 4.1).abs() < 1e-3);

    // Short max distance and wrong direction miss.
    let too_short = parse(&world.raycast_json(0.5, 5.0, -0.6, 0.0, -1.0, 0.0, 1.0));
    assert_eq!(too_short["hit"], false, "{too_short}");
    let upward = parse(&world.raycast_json(0.5, 5.0, -0.6, 0.0, 1.0, 0.0, 10.0));
    assert_eq!(upward["hit"], false, "{upward}");
    let zero_dir = parse(&world.raycast_json(0.5, 5.0, -0.6, 0.0, 0.0, 0.0, 10.0));
    assert_eq!(zero_dir["hit"], false, "{zero_dir}");

    // Non-finite arguments are reported as JSON, never a panic.
    let nan = parse(&world.raycast_json(f32::NAN, 0.0, 0.0, 0.0, -1.0, 0.0, 10.0));
    assert_eq!(nan["hit"], false);
    assert!(nan["error"].is_string());

    // Platformer raycast hits the ground collider (20 x 1 at y = -0.5).
    let platformer = WasmWorld::from_json(PLATFORMER_PROJECT, PLATFORMER_SCENE).unwrap();
    let ground = parse(&platformer.raycast_json(-8.0, 3.0, 0.0, 0.0, -1.0, 0.0, 10.0));
    assert_eq!(ground["hit"], true, "{ground}");
    assert_eq!(ground["uid"], "ent_g2r0n5d7");
    assert!((ground["distance"].as_f64().unwrap() - 3.0).abs() < 1e-3);
}

#[test]
fn invalid_documents_are_rejected() {
    assert!(
        WasmWorld::from_json("{", KART_SCENE)
            .unwrap_err()
            .contains("project")
    );
    assert!(
        WasmWorld::from_json(KART_PROJECT, "[]")
            .unwrap_err()
            .contains("scene")
    );
    let bad_scene = KART_SCENE.replace("ent_7k3m9q2a", "bad-uid");
    assert!(WasmWorld::from_json(KART_PROJECT, &bad_scene).is_err());
    let bad_contract = KART_PROJECT.replace(r#""simContract": "1""#, r#""simContract": "2""#);
    assert!(WasmWorld::from_json(&bad_contract, KART_SCENE).is_err());
    // A dynamic body with a self-parent is rejected by the kernel.
    let self_parent = KART_SCENE.replace(r#""parent": null"#, r#""parent": "ent_7k3m9q2a""#);
    assert!(WasmWorld::from_json(KART_PROJECT, &self_parent).is_err());
}
