use super::*;
#[derive(Clone, Debug, Serialize)]
pub(super) struct Shape {
    half: Vec3,
    round: bool,
    offset: Vec3,
    trigger: bool,
    layers: Option<Vec<String>>,
    mask: Option<Vec<String>>,
    bounce: D,
    friction: D,
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub struct Contact {
    pub a: EntityId,
    pub b: EntityId,
    pub normal: Vec3,
    pub depth: D,
    pub trigger: bool,
    pub impulse: D,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct RayHit {
    pub id: EntityId,
    pub distance: D,
    pub point: Vec3,
}
impl Shape {
    pub(super) fn load(e: &EntityDoc) -> Result<Option<Self>, SimError> {
        let c = &e.components;
        let bad = || SimError::Invalid(e.uid.clone());
        let (round, size, offset, trigger, layers, mask, material) = if let Some(s) = &c.collider2d
        {
            let (round, size) = match (s.shape, s.size, s.radius) {
                (Collider2DShape::Circle, None, Some(r)) => (true, [r, r, r]),
                (Collider2DShape::Box, Some([x, y]), None) => (false, [x, y, 1.]),
                _ => return Err(bad()),
            };
            let [x, y] = s.offset.unwrap_or_default();
            (
                round,
                size,
                [x, y, 0.],
                s.is_trigger,
                &s.layers,
                &s.mask,
                &s.material,
            )
        } else if let Some(s) = &c.collider {
            let (round, size) = match s.shape.unwrap_or(ColliderShape::Box) {
                ColliderShape::Sphere => (true, [s.radius.ok_or_else(bad)?; 3]),
                ColliderShape::Box => (false, s.size.ok_or_else(bad)?),
                _ => return Err(bad()),
            };
            (
                round,
                size,
                s.offset.unwrap_or_default(),
                s.is_trigger,
                &s.layers,
                &s.mask,
                &s.material,
            )
        } else {
            return Ok(None);
        };
        if size.iter().any(|x| !x.is_finite() || *x <= 0.) {
            return Err(bad());
        }
        let half = heph_math::Vector(std::array::from_fn(|i| {
            d(size[i]) * d(e.transform.scale[i]) * if round { O } else { d(0.5) }
        }));
        Ok(Some(Self {
            half,
            round,
            offset: offset.into(),
            trigger: trigger.unwrap_or(false),
            layers: layers.clone(),
            mask: mask.clone(),
            bounce: d(material.as_ref().and_then(|m| m.restitution).unwrap_or(0.)),
            friction: d(material.as_ref().and_then(|m| m.friction).unwrap_or(0.5)),
        }))
    }
    fn accepts(&self, b: &Self) -> bool {
        self.mask.as_ref().is_none_or(|mask| {
            b.layers.as_ref().map_or_else(
                || mask.iter().any(|x| x == "world"),
                |layers| layers.iter().any(|l| mask.contains(l)),
            )
        })
    }
    fn center(&self, b: &Body) -> Vec3 {
        b.pose.position + b.pose.rotation.rotate(self.offset)
    }
    fn extent(&self, b: &Body, n: Vec3) -> D {
        if self.round {
            return self.half[0];
        }
        let v = b.pose.rotation.conjugate().rotate(n);
        self.half.dot(heph_math::Vector(v.0.map(D::abs)))
    }
    fn ray(&self, b: &Body, origin: Vec3, dir: Vec3, max: D) -> Option<D> {
        let q = b.pose.rotation.conjugate();
        let mut p = q.rotate(origin - self.center(b));
        let mut v = q.rotate(dir);
        if b.planar {
            p[2] = Z;
            v[2] = Z
        }
        if self.round {
            let r = self.half[0];
            let c = p.dot(p) - r * r;
            if c <= Z {
                return Some(Z);
            }
            let a = v.dot(v);
            let t = p.dot(v);
            let det = t * t - a * c;
            if det < Z || a == Z {
                return None;
            }
            let hit = (-t - det.sqrt()) / a;
            return (hit >= Z && hit <= max).then_some(hit);
        }
        let (mut lo, mut hi) = (Z, max);
        for i in 0..if b.planar { 2 } else { 3 } {
            let h = self.half[i];
            if v[i] == Z {
                if p[i].abs() > h {
                    return None;
                }
            } else {
                let a = (-h - p[i]) / v[i];
                let b = (h - p[i]) / v[i];
                lo = lo.max(a.min(b));
                hi = hi.min(a.max(b));
                if lo > hi {
                    return None;
                }
            }
        }
        Some(lo)
    }
}
fn contact(a: &Body, sa: &Shape, b: &Body, sb: &Shape) -> Option<Contact> {
    let mut delta = sb.center(b) - sa.center(a);
    if a.planar {
        delta[2] = Z
    }
    let count = if a.planar { 2 } else { 3 };
    let mut best = d(f32::MAX);
    let mut normal = Vec3::ZERO;
    let mut axis = |v: Vec3| {
        if v.dot(v) < d(1e-10) {
            return true;
        }
        let n = v.normalized();
        let sep = n.dot(delta);
        let overlap = sa.extent(a, n) + sb.extent(b, n) - sep.abs();
        if overlap < Z {
            return false;
        }
        if overlap < best {
            best = overlap;
            normal = if sep < Z { -n } else { n }
        }
        true
    };
    let basis = |body: &Body, i| body.pose.rotation.rotate(Vec3::axis(i));
    if sa.round && sb.round {
        if !axis(if delta == Vec3::ZERO {
            Vec3::axis(0)
        } else {
            delta
        }) {
            return None;
        }
    } else if sa.round || sb.round {
        let (body, s, v) = if sa.round {
            (b, sb, -delta)
        } else {
            (a, sa, delta)
        };
        let mut local = body.pose.rotation.conjugate().rotate(v);
        for i in 0..count {
            if !axis(basis(body, i)) {
                return None;
            }
            local[i] = local[i] - local[i].clamp(-s.half[i], s.half[i]);
        }
        if !axis(body.pose.rotation.rotate(local)) {
            return None;
        }
    } else {
        for i in 0..count {
            if !axis(basis(a, i)) || !axis(basis(b, i)) {
                return None;
            }
            if !a.planar {
                for j in 0..3 {
                    if !axis(basis(a, i).cross(basis(b, j))) {
                        return None;
                    }
                }
            }
        }
    }
    Some(Contact {
        a: a.id,
        b: b.id,
        normal,
        depth: best,
        trigger: sa.trigger || sb.trigger,
        impulse: Z,
    })
}
impl World {
    pub fn raycast(&self, origin: Vec3, dir: Vec3, max: D) -> Option<RayHit> {
        self.raycast_filter(origin, dir, max, |_, _| true)
    }
    pub fn raycast_filter(
        &self,
        origin: Vec3,
        dir: Vec3,
        max: D,
        accept: impl Fn(EntityId, bool) -> bool,
    ) -> Option<RayHit> {
        let dir = dir.normalized();
        if dir == Vec3::ZERO || max < Z {
            return None;
        }
        let mut hit: Option<RayHit> = None;
        for (b, s) in self.bodies.iter().zip(self.shapes.iter()) {
            if let Some(s) = s
                && accept(b.id, s.trigger)
                && let Some(distance) = s.ray(b, origin, dir, max)
                && hit.is_none_or(|h| distance < h.distance)
            {
                hit = Some(RayHit {
                    id: b.id,
                    distance,
                    point: origin + dir * distance,
                })
            }
        }
        hit
    }
    pub(super) fn physics(&mut self) {
        let dt = self.clock.dt;
        let bodies = self.bodies.make_mut();
        let mut masses = Vec::new();
        for b in bodies.iter_mut() {
            let inv = if self.spatial.holds(b.id)
                || self.scene.entities[b.id.index()]
                    .components
                    .xr_anchor
                    .is_some()
            {
                Z
            } else {
                b.inv_mass
            };
            masses.push(heph_math::Vector(
                b.locks.map(|locked| if locked { Z } else { inv }),
            ));
            if inv == Z {
                continue;
            }
            b.velocity[1] = b.velocity[1] - d(9.81) * b.gravity * dt;
            b.velocity = b.velocity * (O / (O + b.damping * dt));
            for i in 0..3 {
                if b.locks[i] {
                    b.velocity[i] = Z
                }
            }
            b.pose.position = b.pose.position + b.velocity * dt;
        }

        let mut bounds = vec![];
        for (i, s) in self.shapes.iter().enumerate() {
            if let Some(s) = s {
                let mut center = s.center(&bodies[i]);
                let mut half = heph_math::Vector(std::array::from_fn(|axis| {
                    s.extent(&bodies[i], Vec3::axis(axis))
                }));
                if bodies[i].planar {
                    center[2] = Z;
                    half[2] = Z
                }
                bounds.push(broadphase::Bounds {
                    lo: center - half,
                    hi: center + half,
                    id: i,
                });
            }
        }
        let mut contacts = vec![];
        let mut triggers = BTreeSet::new();
        for (i, j) in broadphase::pairs(bounds, self.broadphase) {
            let (a, b) = (&bodies[i], &bodies[j]);
            let (sa, sb) = (
                self.shapes[i].as_ref().unwrap(),
                self.shapes[j].as_ref().unwrap(),
            );
            if a.planar != b.planar || !sa.accepts(sb) || !sb.accepts(sa) {
                continue;
            }
            if let Some(c) = contact(a, sa, b, sb) {
                if c.trigger {
                    triggers.insert((a.id, b.id));
                }
                contacts.push(c)
            }
        }
        for &(a, b) in triggers.difference(&self.triggers) {
            self.events.emit(Event::TriggerEnter(a, b))
        }
        for &(a, b) in self.triggers.difference(&triggers) {
            self.events.emit(Event::TriggerExit(a, b))
        }
        self.triggers = Snapshot::new(triggers);
        let [vel, pos] = self.iterations;
        let mut targets = vec![Z; contacts.len()];
        for round in 0..vel + pos {
            for (k, c) in contacts.iter_mut().enumerate() {
                if c.trigger {
                    continue;
                }
                let (i, j) = (c.a.index(), c.b.index());
                let (sa, sb) = (
                    self.shapes[i].as_ref().unwrap(),
                    self.shapes[j].as_ref().unwrap(),
                );
                let (left, right) = bodies.split_at_mut(j);
                let (a, b) = (&mut left[i], &mut right[0]);
                let n = c.normal;
                let weighted =
                    |v: Vec3, m: Vec3| heph_math::Vector(std::array::from_fn(|i| v[i] * m[i]));
                let (ma, mb) = (masses[i], masses[j]);
                let denom = n.dot(weighted(n, ma + mb));
                if denom == Z {
                    continue;
                }
                if round >= vel {
                    if let Some(now) = contact(a, sa, b, sb) {
                        let correction = n * (now.depth * d(0.8) / denom);
                        a.pose.position = a.pose.position - weighted(correction, ma);
                        b.pose.position = b.pose.position + weighted(correction, mb)
                    }
                    continue;
                }
                if round == 0 {
                    targets[k] =
                        (-(b.velocity - a.velocity).dot(n) * sa.bounce.max(sb.bounce)).max(Z);
                    if let Ok(index) = self
                        .contacts
                        .binary_search_by_key(&(c.a, c.b), |v| (v.a, v.b))
                    {
                        let prev = self.contacts[index];
                        if prev.normal.dot(n) > d(0.99) {
                            c.impulse = prev.impulse;
                            a.velocity = a.velocity - weighted(n * c.impulse, ma);
                            b.velocity = b.velocity + weighted(n * c.impulse, mb)
                        }
                    }
                }
                let relative = b.velocity - a.velocity;
                let speed = relative.dot(n);
                let old = c.impulse;
                c.impulse = (old + (targets[k] - speed) / denom).max(Z);
                let tangent = relative - n * speed;
                let friction = (sa.friction * sb.friction).sqrt() * (c.impulse - old).max(Z);
                let impulse = n * (c.impulse - old)
                    - tangent.normalized() * friction.min(tangent.length() / denom);
                a.velocity = a.velocity - weighted(impulse, ma);
                b.velocity = b.velocity + weighted(impulse, mb);
            }
        }
        self.contacts = Snapshot::new(contacts);
    }
}
