#![forbid(unsafe_code)]
use heph_math::{DF32, Fix32, Vec3};
use heph_schema::*;
use heph_sim::*;
use serde_json::json;
const KART: &str = "ent_7k3m9q2a";
fn kart() -> (ProjectManifest, SceneDoc) {
    let p = serde_json::from_str(include_str!(
        "../../../examples/kart-demo/heph.project.json"
    ))
    .unwrap();
    let mut s: SceneDoc = serde_json::from_str(include_str!(
        "../../../examples/kart-demo/scenes/main.scene.json"
    ))
    .unwrap();
    s.entities.push(serde_json::from_value(json!({"uid":"ent_00000001","transform":{"pos":[0,-0.5,0]},"components":{"collider":{"shape":"box","size":[400,1,400],"layers":["world"]}}})).unwrap());
    (p, s)
}
#[test]
fn kart_contract() {
    let (p, s) = kart();
    assert_eq!(p.sim.fixed_hz, 60);
    assert_eq!(p.start_scene, "scenes/main.scene.json");
    assert_eq!(
        s.entities[0]
            .components
            .wheel
            .as_ref()
            .unwrap()
            .rear_left
            .radius,
        0.24
    );
    assert_eq!(
        serde_json::from_slice::<ProjectManifest>(&serde_json::to_vec(&p).unwrap()).unwrap(),
        p
    );
    assert_eq!(
        serde_json::from_slice::<SceneDoc>(&serde_json::to_vec(&s).unwrap()).unwrap(),
        s
    );
}
fn drive(w: &mut World, axis: usize, n: u64) -> Vec<Receipt> {
    (0..n)
        .map(|_| {
            let mut f = InputFrame::new(w.tick());
            f.axes[axis] = Fix32::ONE;
            w.step(f).unwrap()
        })
        .collect()
}
#[test]
fn accelerate_brake_restore() {
    let (p, s) = kart();
    let mut w = World::from_project(&p, &s).unwrap();
    let snapshot = w.snapshot();
    let receipts = drive(&mut w, 0, 180);
    let speed = -w.body(KART).unwrap().velocity[2].to_f32();
    assert!(speed > 5., "{speed}");
    let braking = w.snapshot();
    let b = drive(&mut w, 1, 90);
    let after = w.body(KART).unwrap().velocity[2].to_f32().abs();
    assert!(after < speed * 0.6, "{speed} -> {after}");
    w.restore(&braking).unwrap();
    assert_eq!(drive(&mut w, 1, 90), b);
    w.restore(&snapshot).unwrap();
    assert_eq!(drive(&mut w, 0, 180), receipts);
    w.restore(&braking).unwrap();
    assert_eq!(
        first_divergence(&b, &drive(&mut w, 0, 90)),
        Some(Divergence {
            tick: 180,
            system: "input"
        })
    );
}
fn scene(entities: serde_json::Value) -> SceneDoc {
    serde_json::from_value(json!({"formatVersion":1,"id":"scene/main","entities":entities}))
        .unwrap()
}
#[test]
fn fall_through_xy_trigger_and_land() {
    let s = scene(json!([
    {"uid":"ent_00000001","transform":{"pos":[0,2,9]},"components":{"rigidBody2d":{"kind":"dynamic"},"collider2d":{"shape":"circle","radius":0.2}}},
    {"uid":"ent_00000002","transform":{},"components":{"collider2d":{"shape":"box","size":[2,0.2],"isTrigger":true}}},
    {"uid":"ent_00000003","transform":{"pos":[0,-2,0]},"components":{"tilemap2d":{"file":"tiles/floor.tilemap.json","collision":true,"tileSize":[2,1]}}}
    ]));
    let tiles = TileCollisions::from([(
        "tiles/floor.tilemap.json".into(),
        [(0, 0, 0), (0, 0, 1)].into(),
    )]);
    let s = expand_tiles(&s, &tiles).unwrap();
    let mut w = World::from_scene(&s, 60).unwrap();
    let (a, b) = (w.bodies()[0].id, w.bodies()[1].id);
    let mut log = vec![];
    for i in 0..120 {
        w.step(InputFrame::new(i)).unwrap();
        log.extend_from_slice(w.events())
    }
    assert_eq!(log, [Event::TriggerEnter(a, b), Event::TriggerExit(a, b)]);
    let p = w.bodies()[0].pose.position.to_array();
    assert_eq!(p[2], 9.);
    assert!((p[1] + 1.3).abs() < 0.001);
}
#[test]
fn ray_tie_trigger_3d_and_failed_tick() {
    let s = scene(json!([
    {"uid":"ent_00000001","transform":{},"components":{"collider":{"shape":"sphere","radius":1,"isTrigger":true}}},
    {"uid":"ent_00000002","transform":{},"components":{"rigidBody":{},"collider":{"shape":"box","size":[2,2,2]}}}
    ]));
    let mut w = World::from_scene(&s, 60).unwrap();
    let hash = w.digest();
    let hit = w
        .raycast(Vec3::new(0., 0., 3.), -Vec3::axis(2), DF32::from(5.))
        .unwrap();
    assert_eq!(hit.id, w.bodies()[0].id);
    assert_eq!(hit.distance, DF32::from(2.));
    assert!(w.step(InputFrame::new(1)).is_err());
    assert_eq!(hash, w.digest());
    w.step(InputFrame::default()).unwrap();
    assert!(matches!(w.events(), [Event::TriggerEnter(..)]));
    let mut exit = false;
    for i in 1..90 {
        w.step(InputFrame::new(i)).unwrap();
        exit |= matches!(w.events(), [Event::TriggerExit(..)])
    }
    assert!(exit);
}
#[test]
fn four_assists_affect_telemetry() {
    fn run(index: usize, value: f32) -> Vec<[u32; 4]> {
        let (p, mut s) = kart();
        let a = s.entities[0]
            .components
            .vehicle
            .as_mut()
            .unwrap()
            .assists
            .as_mut()
            .unwrap();
        *[
            &mut a.abs,
            &mut a.traction,
            &mut a.stability,
            &mut a.steering,
        ][index] = Some(value);
        let mut w = World::from_project(&p, &s).unwrap();
        (0..180)
            .map(|t| {
                let mut f = InputFrame::new(t);
                f.axes[usize::from(t >= 120)] = Fix32::ONE;
                if (80..110).contains(&t) {
                    f.axes[2] = Fix32::ONE
                }
                w.step(f).unwrap();
                let v = w.vehicle(KART).unwrap();
                [
                    v.wheel_speed[0].0,
                    v.wheel_speed[2].0,
                    v.yaw_rate.0,
                    v.steering.0,
                ]
            })
            .collect()
    }
    for i in 0..4 {
        let l = run(i, 0.);
        let r = run(i, 1.);
        assert!(l.iter().zip(r).any(|(a, b)| a[i] != b[i]), "assist {i}")
    }
}

#[test]
fn long_replay_matches_across_broadphases_and_crosses_gate() {
    let (mut p, s) = kart();
    let mut a = World::from_project(&p, &s).unwrap();
    p.sim.physics.as_mut().unwrap().broadphase = Some(SimConfigPhysicsBroadphase::SweepPrune);
    let mut b = World::from_project(&p, &s).unwrap();
    let gate = a.bodies()[1].id;
    let mut entered = false;
    let mut exited = false;
    for tick in 0..600 {
        let mut f = InputFrame::new(tick);
        f.axes[0] = Fix32::ONE;
        assert_eq!(a.step(f.clone()).unwrap(), b.step(f).unwrap());
        assert_eq!(a.events(), b.events());
        for e in a.events() {
            match *e {
                Event::TriggerEnter(_, id) if id == gate => entered = true,
                Event::TriggerExit(_, id) if id == gate => exited = true,
                _ => {}
            }
        }
    }
    // Shared native debug/release golden for the 600-tick fixture.
    assert_eq!(
        a.digest(),
        [
            198, 253, 106, 47, 237, 255, 68, 63, 215, 81, 250, 52, 175, 239, 32, 4, 35, 167, 10,
            65, 155, 186, 124, 62, 242, 252, 59, 72, 234, 16, 139, 171
        ]
    );
    assert!(entered && exited)
}
#[test]
fn invalid_references_and_mixed_dimensions_are_rejected() {
    let (_, mut s) = kart();
    s.entities[0].parent = Some(KART.into());
    assert!(World::from_scene(&s, 60).is_err());
    s.entities[0].parent = None;
    s.entities[0].components.rigid_body2d = Some(Default::default());
    assert!(World::from_scene(&s, 60).is_err());
}

#[test]
fn airborne_spawn_recovery_and_initial_divergence() {
    let (p, mut s) = kart();
    s.entities.pop();
    let mut empty = World::from_project(&p, &s).unwrap();
    let original = empty.initial_digest();
    drive(&mut empty, 0, 10);
    assert_eq!(empty.vehicle(KART).unwrap().load, [DF32::ZERO; 4]);
    s.entities[0].components.vehicle.as_mut().unwrap().recovery = Some(VehicleRecovery {
        to: Some(VehicleRecoveryTo::Spawn),
        after_s: Some(0.1),
    });
    let mut w = World::from_project(&p, &s).unwrap();
    assert_eq!(
        compare_replays(original, &[], w.initial_digest(), &[])
            .unwrap()
            .system,
        "initial"
    );
    drive(&mut w, 0, 6);
    assert_eq!(w.vehicle(KART).unwrap().airborne_ticks, 0);
    assert!(w.body(KART).unwrap().pose.position[1] > DF32::from(0.34));
}
