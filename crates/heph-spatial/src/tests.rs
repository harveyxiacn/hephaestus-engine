use super::*;
use heph_core::InputFrame;
use heph_xr::{SimXrBackend, quantize_pose};
use serde_json::json;
fn world() -> World {
    let scene:SceneDoc=serde_json::from_value(json!({"formatVersion":1,"id":"scene/grab","entities":[
{"uid":"ent_00000001","transform":{"pos":[1,0,0]},"components":{"xrRig":{"head":"ent_00000002","leftHand":"ent_00000003"}}},
{"uid":"ent_00000002","transform":{}},
{"uid":"ent_00000003","transform":{}},
{"uid":"ent_00000004","transform":{"pos":[1,0,-2]},"components":{"xrInteractable":{"actions":["grab"]},"collider":{"shape":"sphere","radius":0.3}}},
{"uid":"ent_00000005","transform":{"pos":[0,1,0]},"components":{"xrAnchor":{"space":"head"}}},
{"uid":"ent_00000006","transform":{},"components":{"xrAnchor":{"space":"world"}}}
]})).unwrap();
    let mut w = World::from_scene(&scene, 60).unwrap();
    register(&mut w);
    w
}
fn sample(seq: u32, x: f64) -> XRInputFrame {
    let pose = quantize_pose([x, 0., 0.], [0., 0., 0., 1.]).unwrap();
    let mut f = XRInputFrame {
        seq,
        tracking: 3,
        head: Some(pose),
        ..Default::default()
    };
    for h in &mut f.hands {
        h.grip = Some(pose);
        h.aim = Some(pose);
        h.buttons = GRAB
    }
    f
}
fn input(f: XRInputFrame) -> InputFrame {
    InputFrame {
        tick: f.seq.into(),
        xr: Some(f),
        ..Default::default()
    }
}
#[test]
fn recorded_grab_move_loss_and_rewind() {
    let mut w = world();
    let mut backend = SimXrBackend::new(XrMode::Mr);
    let mut first = sample(0, 0.);
    first.events.push(XrEvent::AnchorUpdate {
        uid: "ent_00000006".into(),
        pose: QPose::default(),
    });
    backend.record(first).unwrap();
    backend.record(sample(1, 0.5)).unwrap();
    let mut lost = sample(2, 0.5);
    lost.tracking = 0;
    backend.record(lost).unwrap();
    let item = w.bodies()[3].id;
    w.step(input(backend.next().unwrap())).unwrap();
    assert_eq!(w.events(), [Event::Grab(0, item)]);
    assert!(w.spatial().holds(item));
    let snap = w.snapshot();
    let moved = input(backend.next().unwrap());
    let r = w.step(moved.clone()).unwrap();
    assert_eq!(w.bodies()[3].pose.position.to_array(), [1.5, 0., -2.]);
    assert_eq!(w.bodies()[4].pose.position.to_array(), [1.5, 1., 0.]);
    assert_eq!(w.bodies()[5].pose.position.to_array(), [1., 0., 0.]);
    assert_eq!(w.bodies()[2].pose.position, w.bodies()[1].pose.position);
    let loss = input(backend.next().unwrap());
    let release = w.step(loss.clone()).unwrap();
    assert_eq!(w.events(), [Event::Release(0, item)]);
    assert!(!w.spatial().holds(item));
    w.restore(&snap).unwrap();
    assert_eq!(w.step(moved).unwrap(), r);
    assert_eq!(w.step(loss).unwrap(), release);
}
#[test]
fn malformed_frame_is_atomic_and_epoch_releases() {
    let mut w = world();
    w.step(input(sample(0, 0.))).unwrap();
    let digest = w.digest();
    let mut f = sample(1, 0.);
    f.head.as_mut().unwrap().q.idx = 4;
    assert_eq!(w.step(input(f)), Err(SimError::Xr));
    assert_eq!(w.digest(), digest);
    assert_eq!(w.tick(), 1);
    let mut reset = sample(1, 0.);
    reset.origin_epoch = 1;
    w.step(input(reset)).unwrap();
    assert!(matches!(w.events(), [Event::Release(0, _)]));
}
#[test]
fn quaternion_sign_and_pinch_hysteresis() {
    let q = [-0.8, 0., 0., 0.6];
    let a = quantize_pose([0.; 3], q).unwrap();
    assert_eq!(a, quantize_pose([0.; 3], q.map(|x| -x)).unwrap());
    let p = decode(a).unwrap();
    assert!((p.rotation.w.to_f32() - 0.6).abs() < 0.0001);
    let mut j = [QJoint::default(); 26];
    j[5].p[0] = 1600;
    assert!(pinch(&j, true));
    assert!(!pinch(&j, false));
}
