use heph_script::{BehaviourScriptHost, Snapshot};
use heph_verify::{
    HostTick, LoadedProject, NamedEvent, NullHost, ScriptHost, Val, load_world, run_spec,
};
use serde_json::{Value, json};
use std::path::Path;

fn project(name: &str) -> LoadedProject {
    LoadedProject::load(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples")
            .join(name),
    )
    .unwrap()
}

fn trigger(
    p: &LoadedProject,
    host: &mut BehaviourScriptHost,
    tick: u64,
    id: &str,
    other: &str,
) -> Vec<(String, Value)> {
    let scene = &p.scenes["scenes/main.scene.json"];
    let world = load_world(p, scene).unwrap();
    let result = host.after_tick(&HostTick {
        world: &world,
        scene,
        tick,
        fixed_hz: 60,
        events: &[NamedEvent {
            name: "trigger.enter".into(),
            tick,
            payload: json!({"a":other,"b":id}),
        }],
    });
    assert_eq!(host.error(), None);
    result
}

#[test]
fn course_timer() {
    let p = project("kart-demo");
    let mut host = BehaviourScriptHost::new(&p);
    host.try_setup(&p.scenes["scenes/main.scene.json"]).unwrap();
    let player = "ent_7k3m9q2a";
    let start = "ent_g4t7w2m1";
    let finish = "ent_f1n2s3h4";
    assert!(trigger(&p, &mut host, 0, finish, player).is_empty());
    assert_eq!(
        trigger(&p, &mut host, 60, start, player),
        [("race.started".into(), json!({"tick":60,"entity":start}))]
    );
    assert_eq!(host.watch("race.state"), Some(Val::Str("running".into())));
    assert!(trigger(&p, &mut host, 90, start, player).is_empty());
    assert_eq!(
        trigger(&p, &mut host, 660, finish, player),
        [(
            "race.finished".into(),
            json!({"elapsedS":10,"entity":finish})
        )]
    );
    assert_eq!(host.watch("race.state"), Some(Val::Str("finished".into())));
}

#[test]
fn coins_and_restore() {
    let p = project("platformer-2d");
    let mut host = BehaviourScriptHost::new(&p);
    let scene = &p.scenes["scenes/main.scene.json"];
    host.try_setup(scene).unwrap();
    let player = "ent_p2a4y7d1";
    assert!(host.provides_event("door.opened"));
    assert!(trigger(&p, &mut host, 0, "ent_c0n5m3a1", "ent_g2r0n5d7").is_empty());
    for i in 1..=2 {
        let id = format!("ent_c0n5m3a{i}");
        let out = trigger(&p, &mut host, i, &id, player);
        assert_eq!(out[0].0, "coin.collected");
        assert!(trigger(&p, &mut host, i, &id, player).is_empty());
    }
    let snapshot: Snapshot =
        serde_json::from_str(&serde_json::to_string(&host.snapshot().unwrap()).unwrap()).unwrap();
    for _ in 0..2 {
        assert_eq!(host.watch("coins.collected"), Some(Val::Num(2.)));
        let out = trigger(&p, &mut host, 3, "ent_c0n5m3a3", player);
        assert_eq!(
            out[1],
            (
                "door.opened".into(),
                json!({"count":3,"requiredCoins":3,"tick":3})
            )
        );
        assert_eq!(host.watch("coins.collected"), Some(Val::Num(3.)));
        assert_eq!(host.watch("door.open"), Some(Val::Bool(true)));
        host.restore(&snapshot).unwrap();
    }
}

#[test]

fn platformer_spec() {
    use heph_verify::{AssertStatus, StepStatus};
    let p = project("platformer-2d");
    let spec = &p.specs["tests/drop_and_collect.hephspec.json"];
    let baseline = run_spec(&p, spec, &mut NullHost, &Default::default());
    assert_eq!(baseline.exit_code(), 4);
    assert_eq!(
        baseline.step("wait_coin").unwrap().status,
        StepStatus::Inconclusive
    );
    let mut host = BehaviourScriptHost::new(&p);
    let r = run_spec(&p, spec, &mut host, &Default::default());
    assert_eq!(host.error(), None);
    assert_eq!(r.exit_code(), 10);
    assert_eq!(r.step("wait_coin").unwrap().status, StepStatus::Failed);
    assert_eq!(host.watch("coins.collected"), Some(Val::Num(0.)));
    assert!(!r.events.iter().any(|ev| ev.name == "trigger.enter"));
    let scene = &p.scenes["scenes/main.scene.json"];
    let mut world = load_world(&p, scene).unwrap();
    heph_verify::replay_frames(&mut world, &r.inputs).unwrap();
    assert_eq!(
        world.body("ent_p2a4y7d1").unwrap().pose.position.to_array()[0],
        0.0
    );

    // Positive control: keep the original assertions and use a real physics
    // contact in an in-memory copy. No fabricated event or watch.
    let mut contact = spec.clone();
    contact.steps.insert(
        3,
        heph_schema::Step::Teleport {
            id: Some("touch_coin".into()),
            uid: "ent_p2a4y7d1".into(),
            to: scene
                .entities
                .iter()
                .find(|e| e.uid == "ent_c0n5m3a1")
                .unwrap()
                .transform
                .pos,
        },
    );
    let r = run_spec(&p, &contact, &mut host, &Default::default());
    assert_eq!(host.error(), None);
    assert_eq!(r.exit_code(), 0, "{:?} {:?}", r.steps, r.events);
    assert_eq!(r.step("coin_collected").unwrap().status, StepStatus::Passed);
    assert_eq!(
        r.assert("coin_count_sane").unwrap().status,
        AssertStatus::Passed
    );
    assert!(
        r.events
            .iter()
            .any(|e| e.name == "coin.collected" && e.payload["coinId"] == "coin_1")
    );
}

#[test]
fn xr_spec() {
    let p = project("xr-spatial-lab");
    let spec = &p.specs["tests/grab_and_release.hephspec.json"];
    let baseline = run_spec(&p, spec, &mut NullHost, &Default::default());
    assert_eq!(baseline.exit_code(), 4);
    let mut host = BehaviourScriptHost::new(&p);
    let r = run_spec(&p, spec, &mut host, &Default::default());
    assert_eq!(host.error(), None);
    assert_eq!(r.exit_code(), 0);
    assert_eq!(r.vars["phase"], "release");
    assert_eq!(
        r.assert("phase_is_release").unwrap().status,
        heph_verify::AssertStatus::Passed
    );
    assert!(
        r.events
            .iter()
            .any(|e| e.name == "anchor.placed" && e.payload["anchor"] == "WallAnchor")
    );
}

#[test]
fn script_callbacks_and_errors() {
    let mut p = project("kart-demo");
    let path = "behaviours/course_timer.ts";
    p.files.insert(path.into(),br#"
        export default defineBehaviour({
            name: "probe", state: {n:0},
            setup(ctx) {
                ctx.events.on("add", ev => {ctx.state.n += ev.amount;});
            },
            handlers: {
                onTick(ctx) {
                    ctx.debug.watch("sample", [ctx.time.tick,ctx.time.elapsed,ctx.time.dt,ctx.state.n]);
                    if (ctx.time.tick > 60) Math.random();
                }
            }
        });
    "#.to_vec());
    let scene = &p.scenes["scenes/main.scene.json"];
    let mut host = BehaviourScriptHost::new(&p);
    host.set_shared_scripts([]);
    host.try_setup(scene).unwrap();
    host.on_emit(&NamedEvent {
        tick: 0,
        name: "add".into(),
        payload: json!({"amount":4}),
    });
    let world = load_world(&p, scene).unwrap();
    let mut ctx = HostTick {
        world: &world,
        scene,
        tick: 60,
        fixed_hz: 60,
        events: &[],
    };
    host.after_tick(&ctx);
    assert_eq!(
        host.watch("sample"),
        Some(Val::from_json(&json!([60, 1, 1. / 60., 4])))
    );
    ctx.tick += 1;
    host.after_tick(&ctx);
    assert!(host.error().unwrap().contains("disabled"));
    assert_eq!(host.watch("sample"), None);
    p.files.remove(path);
    assert!(
        BehaviourScriptHost::new(&p)
            .try_setup(scene)
            .unwrap_err()
            .contains(path)
    );
}
