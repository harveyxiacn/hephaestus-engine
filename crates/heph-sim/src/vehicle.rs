use super::*;
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct VehicleState {
    pub wheel_speed: [D; 4],
    pub compression: [D; 4],
    pub load: [D; 4],
    pub slip: [D; 4],
    pub gear: u8,
    pub steering: D,
    pub yaw_rate: D,
    pub airborne_ticks: u64,
}
pub(super) fn wheels(c: &Components) -> [&WheelSpec; 4] {
    let w = c.wheel.as_ref().unwrap();
    [&w.front_left, &w.front_right, &w.rear_left, &w.rear_right]
}
fn sign(v: D) -> D {
    if v < Z {
        -O
    } else if v > Z {
        O
    } else {
        Z
    }
}
impl World {
    /// Axes 0..2 are throttle, brake and steering. Forward is local -Z.
    pub(super) fn drive(&mut self, f: &InputFrame) {
        let dt = self.clock.dt;
        let [throttle, brake, turn, ..] = f.axes.map(|x| x.to_df32().clamp(-O, O));
        for i in 0..self.vehicles.len() {
            let Some(mut state) = self.vehicles[i].clone() else {
                continue;
            };
            let c = &self.scene.entities[i].components;
            let cfg = c.vehicle.as_ref().unwrap();
            let a = cfg.assists.clone().unwrap_or_default();
            let b = &self.bodies[i];
            if self.spatial.holds(b.id) {
                continue;
            }
            let rot = b.pose.rotation;
            let up = rot.rotate(Vec3::axis(1));
            let front = rot.rotate(-Vec3::axis(2));
            let speed = b.velocity.dot(front);
            let steering = d(a.steering.unwrap_or(0.));
            let stability = d(a.stability.unwrap_or(0.));
            let target = turn * d(0.55) / (O + steering * speed.abs() * d(0.06));
            state.steering = state.steering
                + (target - state.steering) * ((d(5.) + steering * d(10.)) * dt).min(O);
            state.gear = if speed.abs() > d(19.) {
                3
            } else if speed.abs() > d(9.) {
                2
            } else {
                1
            };
            let ratio = [d(4.), d(2.6), d(1.7)][state.gear as usize - 1];
            let mut force = Vec3::ZERO;
            let mut moment = Z;
            for (j, w) in wheels(c).iter().enumerate() {
                let arm = rot.rotate(w.pos.into());
                let origin = b.pose.position + arm;
                let r = d(w.radius);
                let travel = d(w.suspension_travel.unwrap_or(0.18));
                let rest = r + travel;
                let ground = self.raycast_filter(origin, -up, rest, |id, trigger| {
                    !trigger && id != b.id && !self.bodies[id.index()].planar
                });
                let compression = ground.map_or(Z, |hit| (rest - hit.distance).clamp(Z, travel));
                let rate = (compression - state.compression[j]) / dt;
                state.compression[j] = compression;
                let load = if ground.is_none() {
                    Z
                } else {
                    (d(10500.) * compression + d(700.) * rate).clamp(Z, d(3.) / b.inv_mass)
                };
                state.load[j] = load;
                let forward = if w.steered {
                    Quat::yaw(-state.steering).rotate(front)
                } else {
                    front
                };
                let side = forward.cross(up);
                let velocity = b.velocity + up.cross(arm) * state.yaw_rate;
                let longitudinal = velocity.dot(forward);
                let omega = state.wheel_speed[j];
                let slip = omega * r - longitudinal;
                state.slip[j] = slip;
                let traction =
                    O - d(a.traction.unwrap_or(0.)) * (slip * sign(throttle) * d(0.25)).clamp(Z, O);
                let abs =
                    O - d(a.abs.unwrap_or(0.)) * (-slip * sign(longitudinal) * d(0.5)).clamp(Z, O);
                let torque = if w.driven {
                    throttle
                        * d(65.)
                        * ratio
                        * traction
                        * (O - (omega.abs() * ratio / d(650.)).min(O))
                } else {
                    Z
                };
                let mut wheel = omega + torque * dt / d(0.7);
                let braking =
                    brake.max(Z) * d(w.brake_bias.unwrap_or(0.5)) * d(700.) * abs * dt / d(0.7);
                wheel = sign(wheel) * (wheel.abs() - braking).max(Z);
                let long = (wheel * r - longitudinal) * d(260.);
                let lateral = -velocity.dot(side) * d(450.);
                let limit = load * d(1.25);
                let factor =
                    (limit / (long * long + lateral * lateral).sqrt().max(d(0.0001))).min(O);
                let tyre = (forward * long + side * lateral) * factor;
                state.wheel_speed[j] = wheel - long * factor * r * dt / d(0.7);
                force = force + up * load + tyre;
                moment = moment + arm.cross(tyre).dot(up);
            }
            state.airborne_ticks = if state.load == [Z; 4] {
                state.airborne_ticks.saturating_add(1)
            } else {
                0
            };
            state.yaw_rate = (state.yaw_rate + moment * b.inv_mass * dt)
                / (O + (d(0.4) + stability * d(4.)) * dt);
            let body = &mut self.bodies.make_mut()[i];
            if let Some(recovery) = &cfg.recovery
                && recovery.to == Some(VehicleRecoveryTo::Spawn)
                && state.airborne_ticks > 0
                && D::from_i64(state.airborne_ticks as i64) * dt
                    >= d(recovery.after_s.unwrap_or(3.))
            {
                let spawn = &self.scene.entities[i].transform;
                let [x, y, z, w] = spawn.rot;
                body.pose = Pose {
                    position: spawn.pos.into(),
                    rotation: Quat {
                        xyz: [x, y, z].into(),
                        w: d(w),
                    }
                    .normalized(),
                };
                body.velocity = Vec3::ZERO;
                self.vehicles.make_mut()[i] = Some(VehicleState::default());
                continue;
            }
            body.velocity = body.velocity + force * (body.inv_mass * dt);
            body.pose.rotation = (rot * Quat::yaw(state.yaw_rate * dt)).normalized();
            self.vehicles.make_mut()[i] = Some(state);
        }
    }
}
