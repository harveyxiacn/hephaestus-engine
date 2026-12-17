//! JSON views aligned with `@heph/api` (`Frame`, `Pose`, `BridgeEvent`) and
//! `@heph/three-bridge`'s `treeHashOf` helper.

use heph_core::{EntityId, Event};
use heph_sim::World;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct PoseView {
    pub uid: String,
    pub parent: Option<String>,
    pub pos: [f32; 3],
    pub rot: [f32; 4],
    pub scale: [f32; 3],
}

/// `@heph/api` `Frame`: `{ treeHash, tick, digest, poses }`.
#[derive(Debug, Serialize)]
pub(crate) struct FrameView {
    #[serde(rename = "treeHash")]
    pub tree_hash: String,
    pub tick: String,
    pub digest: String,
    pub poses: Vec<PoseView>,
}

/// Result of `step_json` / `step_n`: the committed frame plus the sim events
/// produced during the step(s).
#[derive(Debug, Serialize)]
pub(crate) struct StepView {
    #[serde(rename = "treeHash")]
    pub tree_hash: String,
    pub tick: String,
    pub digest: String,
    pub poses: Vec<PoseView>,
    pub events: Vec<EventView>,
}

/// `@heph/api` `BridgeEvent` (with `tick` as a decimal string).
#[derive(Clone, Debug, Serialize)]
pub(crate) struct EventView {
    pub tick: String,
    pub kind: &'static str,
    pub message: String,
    pub data: serde_json::Value,
}

/// Lower-case hex encoding of bytes.
pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

/// Committed local transforms for every entity, in scene declaration order.
pub(crate) fn poses(world: &World) -> Vec<PoseView> {
    world
        .scene()
        .entities
        .iter()
        .zip(world.bodies())
        .map(|(entity, body)| {
            let pose = &body.pose;
            PoseView {
                uid: entity.uid.clone(),
                parent: entity.parent.clone(),
                pos: pose.position.to_array(),
                rot: [
                    pose.rotation.xyz[0].to_f32(),
                    pose.rotation.xyz[1].to_f32(),
                    pose.rotation.xyz[2].to_f32(),
                    pose.rotation.w.to_f32(),
                ],
                scale: entity.transform.scale,
            }
        })
        .collect()
}

/// Blake3-256 hex over `uid>parent|uid>parent|...`, byte-identical to
/// `treeHashOf` in `@heph/three-bridge/src/local/digest.ts`.
pub(crate) fn tree_hash(poses: &[PoseView]) -> String {
    let mut text = String::new();
    for (index, pose) in poses.iter().enumerate() {
        if index > 0 {
            text.push('|');
        }
        text.push_str(&pose.uid);
        text.push('>');
        if let Some(parent) = &pose.parent {
            text.push_str(parent);
        }
    }
    hex(blake3::hash(text.as_bytes()).as_bytes())
}

fn uid_of(world: &World, id: EntityId) -> String {
    world
        .ids()
        .uid(id)
        .map_or_else(|| format!("ent#{}", id.0), str::to_owned)
}

fn hand_name(hand: u8) -> &'static str {
    match hand {
        0 => "left",
        1 => "right",
        _ => "unknown",
    }
}

/// Maps kernel events to `BridgeEvent`-shaped views stamped with `tick`.
pub(crate) fn events(world: &World, tick: u64) -> Vec<EventView> {
    let tick = tick.to_string();
    world
        .events()
        .iter()
        .map(|event| match *event {
            Event::TriggerEnter(a, b) => {
                let (a_uid, b_uid) = (uid_of(world, a), uid_of(world, b));
                EventView {
                    tick: tick.clone(),
                    kind: "trigger.enter",
                    message: format!("trigger enter: {a_uid} -> {b_uid}"),
                    data: serde_json::json!({"a": a_uid, "b": b_uid}),
                }
            }
            Event::TriggerExit(a, b) => {
                let (a_uid, b_uid) = (uid_of(world, a), uid_of(world, b));
                EventView {
                    tick: tick.clone(),
                    kind: "trigger.exit",
                    message: format!("trigger exit: {a_uid} -> {b_uid}"),
                    data: serde_json::json!({"a": a_uid, "b": b_uid}),
                }
            }
            Event::Grab(hand, id) => {
                let uid = uid_of(world, id);
                let hand = hand_name(hand);
                EventView {
                    tick: tick.clone(),
                    kind: "xr.grab",
                    message: format!("{hand} hand grabbed {uid}"),
                    data: serde_json::json!({"hand": hand, "uid": uid}),
                }
            }
            Event::Release(hand, id) => {
                let uid = uid_of(world, id);
                let hand = hand_name(hand);
                EventView {
                    tick: tick.clone(),
                    kind: "xr.release",
                    message: format!("{hand} hand released {uid}"),
                    data: serde_json::json!({"hand": hand, "uid": uid}),
                }
            }
            Event::Select(hand, id) => {
                let uid = uid_of(world, id);
                let hand = hand_name(hand);
                EventView {
                    tick: tick.clone(),
                    kind: "xr.select",
                    message: format!("{hand} hand selected {uid}"),
                    data: serde_json::json!({"hand": hand, "uid": uid}),
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_hash_matches_three_bridge_algorithm() {
        let poses = vec![
            PoseView {
                uid: "ent_a".into(),
                parent: None,
                pos: [0.0; 3],
                rot: [0.0, 0.0, 0.0, 1.0],
                scale: [1.0; 3],
            },
            PoseView {
                uid: "ent_b".into(),
                parent: Some("ent_a".into()),
                pos: [0.0; 3],
                rot: [0.0, 0.0, 0.0, 1.0],
                scale: [1.0; 3],
            },
        ];
        let expected = hex(blake3::hash(b"ent_a>|ent_b>ent_a").as_bytes());
        assert_eq!(tree_hash(&poses), expected);
    }

    #[test]
    fn hex_is_lowercase_and_fixed_width() {
        assert_eq!(hex(&[0x00, 0x0f, 0xa5, 0xff]), "000fa5ff");
    }
}
