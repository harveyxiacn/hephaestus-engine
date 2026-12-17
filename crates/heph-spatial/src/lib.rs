#![forbid(unsafe_code)]
use heph_core::Event;
use heph_math::{DF32 as D, Quat, Vec3, Vector};
use heph_schema::*;
use heph_sim::{Pose, SimError, World};
pub const SELECT: u32 = 1;
pub const GRAB: u32 = 2;
pub fn register(world: &mut World) {
    world.register_spatial(update)
}
pub fn decode(pose: QPose) -> Result<Pose, SimError> {
    let idx = pose.q.idx as usize;
    if idx >= 4 {
        return Err(SimError::Xr);
    }
    let mut q = [D::ZERO; 4];
    let mut j = 0;
    let mut sum = D::ZERO;
    for (i, x) in q.iter_mut().enumerate() {
        if i != idx {
            *x = D::from_i64(pose.q.v[j] as i64) / (D::from(32767.) * D::from(2.).sqrt());
            sum = sum + *x * *x;
            j += 1;
        }
    }
    if sum > D::ONE {
        return Err(SimError::Xr);
    }
    q[idx] = (D::ONE - sum).sqrt();
    if q[3] < D::ZERO {
        q = q.map(|x| -x)
    }
    Ok(Pose {
        position: Vector(pose.p.map(|x| D::from_i64(x as i64) / D::from(65536.))),
        rotation: Quat {
            xyz: Vector([q[0], q[1], q[2]]),
            w: q[3],
        }
        .normalized(),
    })
}
pub fn pinch(joints: &[QJoint; 26], previous: bool) -> bool {
    let threshold = if previous { 2294i128 } else { 1311 }; // 35 mm release, 20 mm engage
    (0..3)
        .map(|i| (joints[5].p[i] as i128 - joints[10].p[i] as i128).pow(2))
        .sum::<i128>()
        <= threshold * threshold
}
pub fn update(world: &mut World, frame: Option<&XRInputFrame>) -> Result<(), SimError> {
    let mut state = world.spatial().clone();
    let mut events = vec![];
    let mut poses = vec![];
    let scene = world.scene();
    let rig = scene.entities.iter().enumerate().find_map(|(i, e)| {
        e.components
            .xr_rig
            .as_ref()
            .map(|r| (world.bodies()[i].pose, r))
    });
    let (base, scale, height) = rig.map_or((Pose::default(), D::ONE, D::ZERO), |(pose, r)| {
        (
            pose,
            D::from(r.world_scale.unwrap_or(1.)),
            D::from(r.height_offset.unwrap_or(0.)),
        )
    });
    let transform = |p: QPose| -> Result<Pose, SimError> {
        let mut p = decode(p)?;
        p.position = p.position * scale + Vec3::axis(1) * height;
        Ok(base.compose(p))
    };
    let reset = frame.is_some_and(|f| {
        state.epoch.is_some_and(|e| e != f.origin_epoch) || f.events.contains(&XrEvent::Reset)
    });
    if let Some(f) = frame {
        state.epoch = Some(f.origin_epoch);
        for event in &f.events {
            if let XrEvent::AnchorUpdate { uid, pose } = event {
                let id = world.ids().id(uid).ok_or(SimError::Xr)?;
                if !scene.entities[id.index()]
                    .components
                    .xr_anchor
                    .as_ref()
                    .is_some_and(|a| a.space == XrAnchorSpace::World)
                {
                    return Err(SimError::Xr);
                }
                poses.push((id, transform(*pose)?));
            }
        }
    }
    let tracked = frame.filter(|f| {
        matches!(f.session, XrSessionState::Focused | XrSessionState::Visible)
            && f.tracking & 3 == 3
    });
    let mut targets = [None; 3];
    targets[0] = tracked.and_then(|f| f.head).map(transform).transpose()?;
    for i in 0..2 {
        let hand = tracked.map(|f| &f.hands[i]);
        let grip = hand.and_then(|h| h.grip).map(transform).transpose()?;
        let aim = hand
            .and_then(|h| h.aim)
            .map(transform)
            .transpose()?
            .or(grip);
        targets[i + 1] = grip;
        state.pinched[i] = hand
            .and_then(|h| h.joints.as_ref())
            .is_some_and(|j| pinch(j, state.pinched[i]));
        let grab = !reset
            && grip.is_some()
            && hand.is_some_and(|h| {
                h.buttons & GRAB != 0
                    || h.axes[1] > 16383
                    || state.pinched[i]
                    || h.joints.is_none() && h.gestures & 3 != 0
            });
        let select = hand.is_some_and(|h| h.buttons & SELECT != 0 || h.axes[0] > 16383);
        let hit = aim
            .and_then(|p| {
                world.raycast_filter(
                    p.position,
                    p.rotation.rotate(-Vec3::axis(2)),
                    D::from(32768.),
                    |id, _| {
                        scene.entities[id.index()]
                            .components
                            .xr_interactable
                            .as_ref()
                            .is_some_and(|x| x.enabled != Some(false))
                            && !state.holds(id)
                    },
                )
            })
            .filter(|hit| {
                hit.distance
                    <= D::from(
                        scene.entities[hit.id.index()]
                            .components
                            .xr_interactable
                            .as_ref()
                            .unwrap()
                            .max_distance
                            .unwrap_or(5.),
                    ) * scale
            });
        state.pointed[i] = hit.map(|x| x.id);
        if let Some((id, offset)) = state.held[i] {
            if let Some(p) = grip.filter(|_| grab) {
                poses.push((id, p.compose(offset)))
            } else {
                state.held[i] = None;
                events.push(Event::Release(i as u8, id));
            }
        } else if let Some(hit) = hit {
            let id = hit.id;
            let x = scene.entities[id.index()]
                .components
                .xr_interactable
                .as_ref()
                .unwrap();
            let allows = |action| x.actions.as_ref().is_none_or(|a| a.contains(&action));
            if select && !state.pressed[i] && allows(XrInteractableActionsItem::Select) {
                events.push(Event::Select(i as u8, id))
            }
            if let Some(p) = grip
                && grab
                && allows(XrInteractableActionsItem::Grab)
            {
                state.held[i] = Some((id, p.inverse().compose(world.bodies()[id.index()].pose)));
                events.push(Event::Grab(i as u8, id));
            }
        }
        state.pressed[i] = select;
    }
    if let Some((_, r)) = rig {
        for (uid, p) in [&r.head, &r.left_hand, &r.right_hand]
            .into_iter()
            .zip(targets)
        {
            if let (Some(uid), Some(p)) = (uid, p) {
                poses.push((world.ids().id(uid).ok_or(SimError::Xr)?, p))
            }
        }
    }
    for (i, e) in scene.entities.iter().enumerate() {
        if let Some(a) = &e.components.xr_anchor {
            let target = match a.space {
                XrAnchorSpace::World => continue,
                XrAnchorSpace::Head => targets[0],
                XrAnchorSpace::LeftHand => targets[1],
                XrAnchorSpace::RightHand => targets[2],
            };
            if let Some(p) = target {
                let [x, y, z, w] = e.transform.rot;
                poses.push((
                    world.bodies()[i].id,
                    p.compose(Pose {
                        position: e.transform.pos.into(),
                        rotation: Quat {
                            xyz: [x, y, z].into(),
                            w: D::from(w),
                        },
                    }),
                ))
            }
        }
    }
    world.apply_spatial(state, &poses, &events)
}

#[cfg(test)]
mod tests;
