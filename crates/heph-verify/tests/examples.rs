#![forbid(unsafe_code)]
use heph_schema::{EntityDoc, ErrorCode, EvidenceResultStatus, HephSpec, IssueSeverity, SceneDoc};
use heph_verify::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const KART: &str = "ent_7k3m9q2a";
const START_GATE: &str = "ent_g4t7w2m1";
const PLAYER_2D: &str = "ent_p2a4y7d1";
const COIN_1: &str = "ent_c0n5m3a1";
const CUBE_A: &str = "ent_c2b4e6a8";

fn example_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}
fn project(name: &str) -> LoadedProject {
    LoadedProject::load(example_dir(name)).unwrap()
}
fn spec(v: Value) -> HephSpec {
    serde_json::from_value(v).unwrap()
}
/// The kart world recipe (flat_ground) is not expanded by simContract 1, so
/// tests supply the ground collider explicitly (as the kernel tests do).
fn kart_ground() -> RunOptions {
    let ground: EntityDoc =
        serde_json::from_value(json!({"uid":"ent_00000001","transform":{"pos":[0,-0.5,0]},
        "components":{"collider":{"shape":"box","size":[400,1,400],"layers":["world"]}}}))
        .unwrap();
    RunOptions {
        extra_entities: vec![ground],
        ..Default::default()
    }
}

/// Test double for `behaviours/course_timer.ts` (the QuickJS host is out of scope):
/// start gate → race.started / `race.state = running`, finish gate → race.finished.
#[derive(Default)]
struct CourseTimer {
    gates: BTreeMap<String, String>,
    state: String,
    start: Option<u64>,
    elapsed: f64,
}
impl ScriptHost for CourseTimer {
    fn setup(&mut self, scene: &SceneDoc) {
        self.state = "idle".into();
        for e in &scene.entities {
            if let Some(b) = &e.components.behaviour
                && b.script.as_deref() == Some("behaviour/course_timer")
            {
                let gate = b
                    .params
                    .as_ref()
                    .and_then(|p| p.get("gate"))
                    .and_then(Value::as_str)
                    .unwrap_or("start");
                self.gates.insert(e.uid.clone(), gate.into());
            }
        }
    }
    fn after_tick(&mut self, ctx: &HostTick<'_>) -> Vec<(String, Value)> {
        let mut out = vec![];
        for ev in ctx.events.iter().filter(|e| e.name == "trigger.enter") {
            for side in ["a", "b"] {
                let Some(uid) = ev.payload[side].as_str() else {
                    continue;
                };
                match self.gates.get(uid).map(String::as_str) {
                    Some("start") if self.state == "idle" => {
                        self.state = "running".into();
                        self.start = Some(ctx.tick);
                        out.push((
                            "race.started".into(),
                            json!({"entity": uid, "tick": ctx.tick}),
                        ));
                    }
                    Some("finish") if self.state == "running" => {
                        self.state = "finished".into();
                        self.elapsed =
                            (ctx.tick - self.start.unwrap_or(0)) as f64 / f64::from(ctx.fixed_hz);
                        out.push((
                            "race.finished".into(),
                            json!({"entity": uid, "elapsedS": self.elapsed}),
                        ));
                    }
                    _ => {}
                }
            }
        }
        out
    }
    fn watch(&self, name: &str) -> Option<Val> {
        match name {
            "race.state" => Some(Val::Str(self.state.clone())),
            "race.elapsedS" => Some(Val::Num(self.elapsed)),
            _ => None,
        }
    }
    fn provides_event(&self, name: &str) -> bool {
        name.starts_with("race.")
    }
}

// ------------------------------------------------------------------ static

#[test]
fn static_checks_on_examples() {
    let kart = check_project(&project("kart-demo"));
    assert!(kart.clean(), "{:#?}", kart.issues);
    assert_eq!(kart.exit_code(), 0);
    assert_eq!(
        kart.by_rule("critic.camera").len(),
        1,
        "kart scene has no camera"
    );
    assert_eq!(kart.by_rule("scene.world-not-simulated").len(), 1);

    let p2d = check_project(&project("platformer-2d"));
    assert!(p2d.clean(), "{:#?}", p2d.issues);
    assert_eq!(p2d.by_rule("manifest.ccd-unsupported").len(), 1);
    assert!(
        p2d.by_rule("twod-pixel-camera-non-integer-scale")
            .is_empty()
    );

    let xr = check_project(&project("xr-spatial-lab"));
    assert!(xr.clean(), "{:#?}", xr.issues);
    assert_eq!(xr.by_rule("scene.ccd-unsupported").len(), 3);
    assert!(xr.by_rule("xr-interact-out-of-reach").is_empty());
    assert!(xr.by_rule("xr-reference-space").is_empty());
    assert!(
        xr.by_rule("xr-comfort-vignette").is_empty(),
        "vignette assist declared"
    );
    assert_eq!(
        xr.by_rule("xr-comfort-camera-fov")[0].severity,
        IssueSeverity::Info
    );
    assert!(xr.rules_checked >= 10);
}

fn mutated(name: &str, scene_edit: impl FnOnce(&mut Value)) -> LoadedProject {
    let p = project(name);
    let mut files = p.files.clone();
    let path = "scenes/main.scene.json";
    let mut v: Value = serde_json::from_slice(&files[path]).unwrap();
    scene_edit(&mut v);
    files.insert(path.into(), serde_json::to_vec(&v).unwrap());
    LoadedProject::from_files(files).unwrap()
}
fn entity<'a>(v: &'a mut Value, uid: &str) -> &'a mut Value {
    v["entities"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["uid"] == uid)
        .unwrap()
}

#[test]
fn static_checks_catch_contract_errors() {
    let p = mutated("kart-demo", |v| {
        entity(v, KART)["components"]["camera"] = json!({"near": 5, "far": 1});
        entity(v, KART)["parent"] = json!(START_GATE);
        entity(v, START_GATE)["parent"] = json!(KART);
        entity(v, "ent_f1n2s3h4")["components"]["rigidBody2d"] = json!({});
        entity(v, "ent_f1n2s3h4")["components"]["behaviour"]["script"] = json!("behaviour/missing");
    });
    let r = check_project(&p);
    assert!(!r.clean());
    assert_eq!(r.exit_code(), 3);
    let codes: Vec<&str> = r
        .issues
        .iter()
        .filter(|i| i.severity == IssueSeverity::Error)
        .map(|i| i.code.as_str())
        .collect();
    for want in [
        "HEPH-CONTRACT-RANGE",
        "HEPH-CONTRACT-CYCLE",
        "HEPH-CONTRACT-SCHEMA-INVALID",
        "HEPH-CONTRACT-MISSING-REF",
    ] {
        assert!(codes.contains(&want), "{want} missing from {codes:?}");
    }
    let near = &r.by_rule("scene.camera")[0];
    assert!(
        near.pointer
            .as_deref()
            .unwrap()
            .ends_with(&format!("{KART}/components/camera"))
    );
    assert!(near.hint.is_some());

    // Unknown component is a schema (load) error with its file pointer.
    let p = mutated("kart-demo", |v| {
        entity(v, KART)["components"]["vehcle"] = json!({})
    });
    let r = check_project(&p);
    let bad = r
        .issues
        .iter()
        .find(|i| i.code == "HEPH-CONTRACT-UNKNOWN-FIELD")
        .unwrap();
    assert_eq!(bad.pointer.as_deref(), Some("scenes/main.scene.json"));

    // 2D critic honours the policy severity table.
    let p = mutated("platformer-2d", |v| {
        entity(v, "ent_c2am3r4a")["components"]["camera2d"]["zoom"] = json!(1.5)
    });
    let r = check_project(&p);
    assert_eq!(
        r.by_rule("twod-pixel-camera-non-integer-scale")[0].severity,
        IssueSeverity::Warning
    );

    // XR comfort and reachability.
    let p = mutated("xr-spatial-lab", |v| {
        entity(v, "ent_x2r1g3a5")["components"]["xrRig"]["worldScale"] = json!(4.0);
        entity(v, "ent_x2r1g3a5")["components"]["xrRig"]["space"] = json!("stage");
        entity(v, CUBE_A)["transform"]["pos"] = json!([0, 0.85, -9]);
    });
    let r = check_project(&p);
    assert_eq!(r.by_rule("xr-world-scale").len(), 1);
    // worldScale 4 lifts the head to 6.4 m, so every cube is out of reach; Cube_A is also far away.
    let reach = r.by_rule("xr-interact-out-of-reach");
    assert_eq!(reach.len(), 3);
    assert!(
        reach
            .iter()
            .any(|i| i.pointer.as_deref().unwrap().contains(CUBE_A))
    );
    assert_eq!(
        r.by_rule("xr-reference-space")[0].severity,
        IssueSeverity::Error
    );
}

// ------------------------------------------------------- example spec files

#[test]
fn kart_smoke_spec_file_passes_with_script_host() {
    let p = project("kart-demo");
    // Without a script host the race watches are honestly inconclusive.
    let r = run_spec_file(
        &p,
        "tests/smoke.hephspec.json",
        &mut NullHost,
        &kart_ground(),
    );
    assert_eq!(r.status, EvidenceResultStatus::Inconclusive);
    assert_eq!(r.step("accelerated").unwrap().status, StepStatus::Passed);
    assert_eq!(
        r.step("wait_start").unwrap().status,
        StepStatus::Inconclusive
    );
    assert_eq!(r.step("braked").unwrap().status, StepStatus::Passed);
    assert_eq!(r.exit_code(), 4);
    // With the course_timer host the whole file passes.
    let r = run_spec_file(
        &p,
        "tests/smoke.hephspec.json",
        &mut CourseTimer::default(),
        &kart_ground(),
    );
    assert_eq!(r.status, EvidenceResultStatus::Passed, "{:#?}", r.steps);
    assert_eq!(r.exit_code(), 0);
    let accel = r.vars["speed_after_accel"].as_f64().unwrap();
    let brake = r.vars["speed_after_brake"].as_f64().unwrap();
    assert!(accel > 3. && brake < accel, "{accel} {brake}");
    assert!(r.events.iter().any(
        |e| e.name == "trigger.enter" && e.payload["b"] == START_GATE
            || e.payload["a"] == START_GATE
    ));
    assert!(r.events.iter().any(|e| e.name == "race.started"));
    assert_eq!(r.step("brake_shot").unwrap().status, StepStatus::Skipped);
    assert_eq!(r.digests.len() as u64, r.ticks);
    assert!(r.limitations.iter().any(|l| l.contains("capture")));
    // Without ground the kart free-falls: the same spec fails (speed keeps rising under braking).
    let r = run_spec_file(
        &p,
        "tests/smoke.hephspec.json",
        &mut CourseTimer::default(),
        &RunOptions::default(),
    );
    assert_eq!(r.status, EvidenceResultStatus::Failed);
}

#[test]
fn platformer_spec_file_lands_then_needs_scripts() {
    let p = project("platformer-2d");
    let r = run_spec_file(
        &p,
        "tests/drop_and_collect.hephspec.json",
        &mut NullHost,
        &RunOptions::default(),
    );
    assert_eq!(
        r.status,
        EvidenceResultStatus::Inconclusive,
        "{:#?}",
        r.steps
    );
    let landed = r.step("wait_landed").unwrap();
    assert_eq!(landed.status, StepStatus::Passed);
    assert!(landed.ticks > 10 && landed.ticks < 120, "{}", landed.ticks);
    assert_eq!(r.step("landed").unwrap().status, StepStatus::Passed);
    assert_eq!(
        r.step("wait_coin").unwrap().status,
        StepStatus::Inconclusive
    );
    assert_eq!(
        r.assert("pixel_camera_ready").unwrap().status,
        AssertStatus::Passed
    );
    assert_eq!(
        r.assert("coin_count_sane").unwrap().status,
        AssertStatus::Inconclusive
    );
    assert!(r.limitations.iter().any(|l| l.contains("ccd")));
}

#[test]
fn xr_spec_file_reports_unreachable_grab() {
    // The updated example spec uses y=0.8 so the aim ray hits the resting cube (top at 0.85),
    // grabs, carries and releases it; only script-observed phase/anchor remain inconclusive.
    let p = project("xr-spatial-lab");
    let r = run_spec_file(
        &p,
        "tests/grab_and_release.hephspec.json",
        &mut NullHost,
        &RunOptions::default(),
    );
    assert_eq!(r.step("grabbed").unwrap().status, StepStatus::Passed);
    assert_eq!(
        r.status,
        EvidenceResultStatus::Inconclusive,
        "only script-observed phase/anchor remain"
    );
    let names: Vec<&str> = r.events.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["xr.select", "xr.grab.start", "xr.grab.end"]);

    // Raising the reach pose to y=0.9 puts the aim ray above the cube: reports first failing step.
    let mut missed = p.specs["tests/grab_and_release.hephspec.json"].clone();
    if let heph_schema::Step::XrPose {
        right_hand: Some(h),
        ..
    } = &mut missed.steps[0]
    {
        h.insert("pos".into(), json!([0.0, 0.9, -0.55]));
    }
    let r = run_spec(&p, &missed, &mut NullHost, &RunOptions::default());
    assert_eq!(r.status, EvidenceResultStatus::Failed);
    assert_eq!(r.exit_code(), 10);
    let f = r.first_failure().unwrap();
    assert_eq!(f.id, "grabbed");
    assert!(f.message.as_ref().unwrap().contains("xr.grab.start"));
    assert_eq!(
        r.step("move_to_anchor").unwrap().status,
        StepStatus::Skipped
    );
    assert_eq!(r.issues[0].code, "HEPH-PLAY-EXPR");
    assert_eq!(r.issues[0].tick, Some(46));
    assert_eq!(
        r.assert("comfort_budget").unwrap().status,
        AssertStatus::Passed
    );
}

// ----------------------------------------------------------- typed specs

#[test]
fn typed_2d_drop_through_trigger_and_land() {
    let p = project("platformer-2d");
    let s = spec(
        json!({"formatVersion":1,"name":"drop through coin","scene":"scenes/main.scene.json",
        "setup":{"spawn":"player"},
        "steps":[
          {"id":"above_coin","do":"teleport","uid":PLAYER_2D,"to":[2.5,3.5,0]},
          {"id":"fall","do":"waitUntil","expr":"player.grounded","maxTicks":240,"onTimeout":"fail"},
          {"id":"hit_coin","do":"assert","expect":{"event":{"name":"trigger.enter","where":format!("a == '{COIN_1}' || b == '{COIN_1}'")}}},
          {"id":"rest_height","do":"assert","expect":{"expr":"approx(player.y, 0.5, 0.05) && player.z == 0"}},
          {"id":"save","do":"query","expr":"player.pos","save":"rest"},
          {"id":"cp","do":"checkpoint","name":"landed"}
        ],
        "asserts":[{"id":"x_kept","expr":"approx(rest.x, 2.5, 0.01)"}]}),
    );
    let r = run_spec(&p, &s, &mut NullHost, &RunOptions::default());
    assert_eq!(
        r.status,
        EvidenceResultStatus::Passed,
        "{:#?} {:#?}",
        r.steps,
        r.asserts
    );
    assert_eq!(r.checkpoints[0].name, "landed");
    assert_eq!(r.checkpoints[0].digest, r.final_digest);
    // A wrong expectation fails with exit code 10 and keeps the diagnostics.
    let mut bad = s.clone();
    bad.steps[3] = serde_json::from_value(
        json!({"id":"rest_height","do":"assert","expect":{"expr":"player.y > 2"}}),
    )
    .unwrap();
    let r = run_spec(&p, &bad, &mut NullHost, &RunOptions::default());
    assert_eq!(r.status, EvidenceResultStatus::Failed);
    assert_eq!(r.exit_code(), 10);
    assert_eq!(r.first_failure().unwrap().id, "rest_height");
    assert_eq!(r.step("save").unwrap().status, StepStatus::Skipped);
}

fn kart_gate_spec() -> HephSpec {
    spec(
        json!({"formatVersion":1,"name":"kart crosses start gate","scene":"scenes/main.scene.json",
        "setup":{"spawn":"player"},
        "steps":[
          {"id":"gas","do":"input","hold":{"accelerate":1.0},"ticks":60},
          {"id":"to_gate","do":"waitUntil","expr":"player.z < -20.5","maxTicks":900,"onTimeout":"fail"},
          {"id":"gate_event","do":"assert","expect":{"event":{"name":"trigger.enter","where":format!("b == '{START_GATE}' || a == '{START_GATE}'")}}},
          {"id":"emit","do":"emit","event":"test.marker","payload":{"n":1}},
          {"id":"marker","do":"assert","expect":{"event":{"name":"test.marker","withinTicks":1}}},
          {"id":"brake","do":"input","hold":{"accelerate":0.0,"brake":1.0},"ticks":60},
          {"id":"component","do":"assert","expect":{"component":{"uid":KART,"component":"rigidBody","path":"mass","equals":180}}}
        ],
        "asserts":[{"id":"fast","expr":"player.speed < 40"}],
        "budget":{"maxTicks":2000}}),
    )
}

#[test]
fn typed_kart_spec_and_replay_determinism() {
    let p = project("kart-demo");
    let s = kart_gate_spec();
    let (a, b, verdict) = determinism_check(&p, &s, &kart_ground(), || NullHost);
    assert_eq!(a.status, EvidenceResultStatus::Passed, "{:#?}", a.steps);
    assert!(verdict.identical, "{verdict:?}");
    assert_eq!(verdict.ticks_compared as u64, a.ticks);
    assert_eq!(a.final_digest, b.final_digest);
    // Re-running the recorded inputs reproduces every tick digest.
    let mut scene = p.scenes["scenes/main.scene.json"].clone();
    scene.entities.extend(kart_ground().extra_entities);
    assert!(verify_recording(&p, &scene, &a).unwrap().identical);
    // Baseline round trip and comparison.
    let baseline = Baseline::from_report(&a);
    let text = baseline.to_canonical_string();
    assert!(heph_format::is_canonical(&text));
    let parsed = Baseline::parse(&text).unwrap();
    assert!(compare_baseline(&b, &parsed).identical);
    // Different inputs from tick 60: first divergence is tick 60 in `input`,
    // and the kart body is the first field that differs.
    let mut other = s.clone();
    other.steps[0] = serde_json::from_value(
        json!({"id":"gas","do":"input","hold":{"accelerate":1.0},"ticks":60}),
    )
    .unwrap();
    other.steps[1] = serde_json::from_value(
        json!({"id":"to_gate","do":"input","hold":{"accelerate":0.5},"ticks":30}),
    )
    .unwrap();
    let c = run_spec(&p, &other, &mut NullHost, &kart_ground());
    let v = compare_runs(&a, &c);
    assert_eq!((v.tick, v.system.as_deref()), (Some(60), Some("input")));
    let v = compare_baseline(&c, &parsed);
    assert_eq!(v.tick, Some(60));
    let world = || load_world(&p, &scene).unwrap();
    let located = locate_divergence(world(), &a.inputs, world(), &c.inputs);
    assert_eq!(
        (located.tick, located.system.as_deref()),
        (Some(60), Some("input"))
    );
    let field = located
        .field
        .expect("body state differs after the divergent tick");
    assert_eq!(field.uid, KART);
    assert_ne!(field.left_bits, field.right_bits);
    // Different initial state is reported before any tick.
    let mut heavier = scene.clone();
    heavier.entities[0]
        .components
        .rigid_body
        .as_mut()
        .unwrap()
        .mass = Some(181.);
    let v = locate_divergence(
        world(),
        &a.inputs,
        load_world(&p, &heavier).unwrap(),
        &a.inputs,
    );
    assert_eq!(v.system.as_deref(), Some("initial"));
}

#[test]
fn typed_xr_grab_carry_release_in_all_modes() {
    let p = project("xr-spatial-lab");
    let s = spec(
        json!({"formatVersion":1,"name":"grab carry release","scene":"scenes/main.scene.json",
        "setup":{"spawn":"ent_x2r1g3a5"},
        "steps":[
          {"id":"reach","do":"xrPose","rightHand":{"pos":[0.0,0.8,-0.55],"rot":[0,0,0,1]},"ticks":30},
          {"id":"grip","do":"press","actions":["select"]},
          {"id":"tick","do":"wait","ticks":1},
          {"id":"grabbed","do":"assert","expect":{"and":[{"event":{"name":"xr.grab.start","withinTicks":1,"where":format!("uid == '{CUBE_A}' && hand == 'right'")}},{"expr":"Cube_A.held"}]}},
          {"id":"carry","do":"xrPose","rightHand":{"pos":[0.8,1.3,-1.15],"rot":[0,0,0,1]},"ticks":20},
          {"id":"near_anchor","do":"assert","expect":{"expr":"distance(Cube_A.pos, WallAnchor.pos) <= 0.35"}},
          {"id":"let_go","do":"release","actions":["select"]},
          {"id":"drop","do":"wait","ticks":1},
          {"id":"released","do":"assert","expect":{"and":[{"event":{"name":"xr.grab.end","withinTicks":1}},{"expr":"!Cube_A.held"}]}},
          {"id":"no_regrab","do":"wait","ticks":30}
        ],
        "asserts":[
          {"id":"single_release","expr":"true"},
          {"id":"comfort","feel":{"metric":"peakAngularAccelDegS2","op":"<=","value":600}}
        ]}),
    );
    let r = run_spec(&p, &s, &mut NullHost, &RunOptions::default());
    assert_eq!(r.status, EvidenceResultStatus::Passed, "{:#?}", r.steps);
    let releases = r.events.iter().filter(|e| e.name == "xr.grab.end").count();
    assert_eq!(releases, 1, "no duplicate release on replay");
    let (_, _, v) = determinism_check(&p, &s, &RunOptions::default(), || NullHost);
    assert!(v.identical);
    // Tracking loss releases the cube.
    let lost = spec(
        json!({"formatVersion":1,"name":"lose tracking","scene":"scenes/main.scene.json",
        "steps":[
          {"id":"reach","do":"xrPose","rightHand":{"pos":[0.0,0.8,-0.55]},"ticks":30},
          {"id":"grip","do":"press","actions":["squeeze"]},
          {"id":"tick","do":"wait","ticks":2},
          {"id":"held","do":"assert","expect":{"expr":"Cube_A.held"}},
          {"id":"lose","do":"xrPose","rightHand":{"tracked":false},"ticks":1},
          {"id":"dropped","do":"assert","expect":{"and":[{"expr":"!Cube_A.held"},{"event":{"name":"xr.grab.end","withinTicks":1}}]}},
          {"id":"regain","do":"xrPose","rightHand":{"pos":[0.0,0.5,0.5]},"ticks":5},
          {"id":"once","do":"assert","expect":{"noEvent":{"name":"xr.grab.end","withinTicks":5}}}
        ]}),
    );
    let r = run_spec(&p, &lost, &mut NullHost, &RunOptions::default());
    assert_eq!(r.status, EvidenceResultStatus::Passed, "{:#?}", r.steps);
    assert_eq!(
        r.events.iter().filter(|e| e.name == "xr.grab.end").count(),
        1
    );
}

#[test]
fn unsupported_and_budget_paths() {
    let p = project("platformer-2d");
    let s = spec(
        json!({"formatVersion":1,"name":"limits","scene":"scenes/main.scene.json",
        "steps":[
          {"id":"spawn","do":"spawn","prefab":"prefab/coin","at":[0,0,0]},
          {"id":"nav","do":"navigate","to":"ent_d4a6g8e1","maxSeconds":1},
          {"id":"set0","do":"set","uid":PLAYER_2D,"component":"rigidBody2d","path":"gravityScale","value":0.0},
          {"id":"float","do":"wait","ticks":30},
          {"id":"still","do":"assert","expect":{"expr":"approx(player.y, 1.8, 0.001)"}},
          {"id":"late_set","do":"set","uid":PLAYER_2D,"component":"rigidBody2d","path":"gravityScale","value":1.0},
          {"id":"long","do":"wait","ticks":500}
        ],
        "budget":{"maxTicks":100}}),
    );
    let r = run_spec(&p, &s, &mut NullHost, &RunOptions::default());
    assert_eq!(r.step("spawn").unwrap().status, StepStatus::Inconclusive);
    assert_eq!(r.step("nav").unwrap().status, StepStatus::Inconclusive);
    assert_eq!(r.step("set0").unwrap().status, StepStatus::Passed);
    assert_eq!(r.step("still").unwrap().status, StepStatus::Passed);
    assert_eq!(r.step("late_set").unwrap().status, StepStatus::Inconclusive);
    assert_eq!(r.step("long").unwrap().status, StepStatus::Failed);
    assert!(
        r.issues
            .iter()
            .any(|i| i.code == "HEPH-PLAY-EXPR" && i.message.contains("tick budget"))
    );
    assert_eq!(r.ticks, 100);
    // Missing scene is an error (exit 3).
    let r = run_spec(
        &p,
        &spec(json!({"formatVersion":1,"name":"x","scene":"scenes/none.scene.json","steps":[]})),
        &mut NullHost,
        &RunOptions::default(),
    );
    assert_eq!(r.status, EvidenceResultStatus::Error);
    assert_eq!(r.exit_code(), 3);
    assert_eq!(
        r.issues[0].code,
        heph_format::code_str(&ErrorCode::PlaySceneMissing)
    );
}

// --------------------------------------------------------------- evidence

fn ctx(seq: Option<u64>, tree_hash: &str) -> EvidenceContext {
    EvidenceContext {
        seq,
        tree_hash: tree_hash.into(),
        actor: "agent:verifier".into(),
        session: Some("ses_0000000a".into()),
        created_at: "2026-12-17T00:00:00.000Z".into(),
        claim_ids: vec!["c1".into()],
        scope: vec!["scenes/main.scene.json".into()],
    }
}

#[test]
fn evidence_sign_verify_and_tamper_rejection() {
    let p = project("kart-demo");
    let report = run_spec_file(
        &p,
        "tests/smoke.hephspec.json",
        &mut CourseTimer::default(),
        &kart_ground(),
    );
    assert_eq!(report.status, EvidenceResultStatus::Passed);
    let th = format!("blake3:{}", "ab".repeat(32));
    let input = spec_bundle(&report, ctx(Some(2), &th), "tests/smoke.hephspec.json", "1");
    let replay_bytes = input.attachments[0].bytes.clone();
    let mut ev = build_evidence(input).unwrap();
    assert!(ev.id.starts_with("ev_") && ev.id.len() == 67);
    assert_eq!(ev.attachments[0].sha256.len(), 64);
    let key = signing_key_from_seed([7; 32]);
    let id_before = ev.id.clone();
    sign_evidence(&mut ev, &key).unwrap();
    assert_eq!(ev.id, id_before, "signature is outside the content id");
    assert_eq!(
        ev.signature.as_ref().unwrap().sig.as_ref().unwrap().len(),
        128
    );
    let trusted = [key.verifying_key()];
    let atts: BTreeMap<String, Vec<u8>> = [("att_replay".to_string(), replay_bytes.clone())].into();
    let ok = verify_evidence(&ev, &trusted, &atts, true).unwrap();
    assert_eq!(ok.attachments_checked, 1);
    assert_eq!(
        ok.signed_by.as_deref(),
        Some(key_id(&key.verifying_key()).as_str())
    );
    // Canonical JSON round trip keeps it valid.
    let text = heph_format::to_canonical_string(&ev).unwrap();
    let back: heph_schema::Evidence = heph_format::from_str(&text).unwrap();
    assert!(verify_evidence(&back, &trusted, &atts, true).is_ok());

    // Tamper: payload.
    let mut t = ev.clone();
    t.result.status = EvidenceResultStatus::Failed;
    assert!(matches!(
        verify_evidence(&t, &trusted, &atts, true),
        Err(EvidenceError::Tampered(_))
    ));
    // Tamper: payload with recomputed id/hash but the old signature.
    let (id, hash) = heph_format::evidence_ids(&t).unwrap();
    t.id = id;
    t.hash = hash;
    assert!(matches!(
        verify_evidence(&t, &trusted, &atts, true),
        Err(EvidenceError::BadSignature(_))
    ));
    // Tamper: signature bytes.
    let mut t = ev.clone();
    let sig = t.signature.as_mut().unwrap().sig.as_mut().unwrap();
    let flipped = if sig.starts_with('0') { "1" } else { "0" };
    sig.replace_range(0..1, flipped);
    assert!(matches!(
        verify_evidence(&t, &trusted, &atts, true),
        Err(EvidenceError::BadSignature(_))
    ));
    // Tamper: attachment bytes.
    let mut bad = replay_bytes.clone();
    bad[10] ^= 1;
    let bad_atts: BTreeMap<String, Vec<u8>> = [("att_replay".to_string(), bad)].into();
    assert!(matches!(
        verify_evidence(&ev, &trusted, &bad_atts, true),
        Err(EvidenceError::Attachment(_))
    ));
    // Untrusted key and unsigned bundles.
    let other = signing_key_from_seed([8; 32]).verifying_key();
    assert!(matches!(
        verify_evidence(&ev, &[other], &atts, true),
        Err(EvidenceError::UnknownKey(_))
    ));
    let mut unsigned = ev.clone();
    unsigned.signature = None;
    assert_eq!(
        verify_evidence(&unsigned, &trusted, &atts, true),
        Err(EvidenceError::Unsigned)
    );
    assert!(verify_evidence(&unsigned, &trusted, &atts, false).is_ok());
}

// ----------------------------------------------- workspace end-to-end

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

#[test]
fn workspace_commit_verify_attach_gate() {
    use heph_workspace::*;
    let root = std::env::temp_dir().join(format!("heph-verify-e2e-{}", std::process::id()));
    let iso = std::env::temp_dir().join(format!("heph-verify-e2e-iso-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&iso);
    copy_dir(&example_dir("kart-demo"), &root);
    let mut ws = Workspace::open_with(
        &root,
        OpenOptions {
            clock: std::sync::Arc::new(ManualClock::new(1_797_465_600_000)),
            ..Default::default()
        },
    )
    .unwrap();
    let r = ws
        .commit(&WriteRequest {
            actor: "agent:a".into(),
            session: "ses_0000000a".into(),
            client_op_id: Some("op_e2e00001".into()),
            intent: Some("heavier kart".into()),
            claims: vec![ClaimRequest { id: "c1".into(), type_: "spec.passes".into(), params: Default::default() }],
            ops: vec![WriteOp::Patch {
                path: "scenes/main.scene.json".into(),
                ops: serde_json::from_value(json!([{"op":"replace","path":format!("/entities/{KART}/components/rigidBody/mass"),"value":200}])).unwrap(),
            }],
            ..Default::default()
        })
        .unwrap();
    // Verify an isolated copy pinned to the committed treeHash.
    let th = ws.export_tree(r.revision, &iso).unwrap();
    assert_eq!(th, r.tree_hash);
    let p = LoadedProject::load(&iso).unwrap();
    let check = check_project(&p);
    assert!(check.clean());
    let spec_report = run_spec_file(
        &p,
        "tests/smoke.hephspec.json",
        &mut CourseTimer::default(),
        &kart_ground(),
    );
    assert_eq!(spec_report.status, EvidenceResultStatus::Passed);
    let key = signing_key_from_seed([1; 32]);
    let mut c_ev =
        build_evidence(check_bundle(&check, ctx(Some(r.revision), &th), "fast")).unwrap();
    let mut s_ev = build_evidence(spec_bundle(
        &spec_report,
        ctx(Some(r.revision), &th),
        "tests/smoke.hephspec.json",
        "1",
    ))
    .unwrap();
    sign_evidence(&mut c_ev, &key).unwrap();
    sign_evidence(&mut s_ev, &key).unwrap();
    // The workspace re-derives ids: a tampered bundle is refused.
    let mut forged = s_ev.clone();
    forged.result.status = EvidenceResultStatus::Passed;
    forged.metrics = None;
    assert!(ws.attach_evidence(&forged).is_err());
    ws.attach_evidence(&c_ev).unwrap();
    ws.attach_evidence(&s_ev).unwrap();
    assert_eq!(
        ws.claim_state(r.revision, "c1").unwrap().status,
        heph_schema::RevisionClaimsItemStatus::Verified
    );
    let gate = ws.gate(r.revision, false).unwrap();
    assert!(gate.passed(), "{gate:?}");
    let stored = ws.evidence().get(&s_ev.id).unwrap();
    assert!(verify_evidence(&stored, &[key.verifying_key()], &BTreeMap::new(), true).is_ok());
    // Release gate still needs human approval and other evidence.
    assert!(
        ws.gate(r.revision, true)
            .unwrap()
            .missing
            .contains(&"manual.approval".to_string())
    );
}
