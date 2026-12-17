#![forbid(unsafe_code)]
mod broadphase;
mod physics;
mod tiles;
pub use tiles::{TileCollisions, expand_tiles};
mod vehicle;
use heph_core::{Clock, Encoder, EventBus, Snapshot, UidMap};
pub use heph_core::{Digest, EntityId, Event, InputFrame, TickReceipt as Receipt};
use heph_math::{DF32 as D, Quat, Vec3};
use heph_schema::*;
use physics::Shape;
pub use physics::{Contact, RayHit};
use serde::Serialize;
use std::{collections::BTreeSet, sync::Arc};
pub use vehicle::VehicleState;
const Z: D = D::ZERO;
const O: D = D::ONE;
fn d(x: f32) -> D {
    D::from(x)
}
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SimError {
    #[error("invalid scene: {0}")]
    Invalid(String),
    #[error("expected tick {expected}, received {actual}")]
    Tick { expected: u64, actual: u64 },
    #[error("non-finite simulation state")]
    NonFinite,
    #[error("snapshot belongs to another initial state")]
    Incompatible,
    #[error("XR system missing or invalid frame")]
    Xr,
}
#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq)]
pub struct Pose {
    pub position: Vec3,
    pub rotation: Quat,
}
impl Pose {
    pub fn compose(self, p: Self) -> Self {
        Self {
            position: self.position + self.rotation.rotate(p.position),
            rotation: (self.rotation * p.rotation).normalized(),
        }
    }
    pub fn inverse(self) -> Self {
        let rotation = self.rotation.conjugate();
        Self {
            position: rotation.rotate(-self.position),
            rotation,
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Body {
    pub id: EntityId,
    pub pose: Pose,
    pub velocity: Vec3,
    pub planar: bool,
    inv_mass: D,
    gravity: D,
    damping: D,
    locks: [bool; 3],
}
#[derive(Clone, Default, Debug, Serialize)]
pub struct SpatialState {
    pub epoch: Option<u16>,
    pub held: [Option<(EntityId, Pose)>; 2],
    pub pointed: [Option<EntityId>; 2],
    pub pressed: [bool; 2],
    pub pinched: [bool; 2],
}
impl SpatialState {
    pub fn holds(&self, id: EntityId) -> bool {
        self.held.iter().flatten().any(|x| x.0 == id)
    }
}
/// Registered by heph-spatial. All mutable interaction state lives in the snapshot.
pub type SpatialSystem = fn(&mut World, Option<&XRInputFrame>) -> Result<(), SimError>;
#[derive(Clone)]
pub struct World {
    scene: Arc<SceneDoc>,
    ids: Arc<UidMap>,
    shapes: Arc<Vec<Option<Shape>>>,
    clock: Clock,
    bodies: Snapshot<Vec<Body>>,
    vehicles: Snapshot<Vec<Option<VehicleState>>>,
    contacts: Snapshot<Vec<Contact>>,
    triggers: Snapshot<BTreeSet<(EntityId, EntityId)>>,
    events: EventBus,
    spatial: SpatialState,
    system: Option<SpatialSystem>,
    initial: Digest,
    digest: Digest,
    broadphase: SimConfigPhysicsBroadphase,
    iterations: [u32; 2],
}
#[derive(Clone)]
pub struct WorldSnapshot(World);
pub const SYSTEMS: [&str; 8] = [
    "input",
    "spatial",
    "vehicle",
    "physics",
    "animation",
    "water",
    "post",
    "commit",
];
impl World {
    pub fn from_project(project: &ProjectManifest, scene: &SceneDoc) -> Result<Self, SimError> {
        if project.format_version != 1 || project.sim.sim_contract != "1" {
            return Err(SimError::Invalid("simContract".into()));
        }
        let p = project.sim.physics.as_ref();
        let it = [
            p.and_then(|x| x.velocity_iterations).unwrap_or(8),
            p.and_then(|x| x.position_iterations).unwrap_or(4),
        ];
        if it.iter().any(|x| !(1..=256).contains(x)) || p.is_some_and(|x| x.ccd == Some(true)) {
            return Err(SimError::Invalid("physics settings".into()));
        }
        Self::load(
            scene,
            project.sim.fixed_hz,
            it.map(|x| x as u32),
            p.and_then(|x| x.broadphase)
                .unwrap_or(SimConfigPhysicsBroadphase::Bvh),
        )
    }
    pub fn from_scene(scene: &SceneDoc, hz: u32) -> Result<Self, SimError> {
        Self::load(scene, hz, [8, 4], SimConfigPhysicsBroadphase::Bvh)
    }
    fn load(
        scene: &SceneDoc,
        hz: u32,
        iterations: [u32; 2],
        broadphase: SimConfigPhysicsBroadphase,
    ) -> Result<Self, SimError> {
        let clock = Clock::new(hz).ok_or_else(|| SimError::Invalid("fixedHz".into()))?;
        if scene.format_version != 1 {
            return Err(SimError::Invalid("formatVersion".into()));
        }
        let mut ids = UidMap::default();
        for e in &scene.entities {
            if !valid_uid(&e.uid) || ids.insert(&e.uid).is_none() {
                return Err(SimError::Invalid(e.uid.clone()));
            }
        }
        let mut bodies = vec![];
        let mut shapes = vec![];
        let mut vehicles = vec![];
        for e in &scene.entities {
            let bad = || SimError::Invalid(e.uid.clone());
            let mut parent = e.parent.as_ref();
            let mut seen = BTreeSet::new();
            while let Some(u) = parent {
                if !seen.insert(u) {
                    return Err(bad());
                }
                parent = scene.entities[ids.id(u).ok_or_else(bad)?.index()]
                    .parent
                    .as_ref()
            }
            let c = &e.components;
            if let Some(r) = &c.xr_rig {
                for uid in [&r.head, &r.left_hand, &r.right_hand].into_iter().flatten() {
                    ids.id(uid).ok_or_else(bad)?;
                }
            }
            if c.tilemap2d
                .as_ref()
                .is_some_and(|t| t.collision == Some(true))
            {
                return Err(SimError::Invalid(format!(
                    "{}: expand tile collision into static boxes before loading",
                    e.uid
                )));
            }
            if c.camera
                .as_ref()
                .is_some_and(|x| x.near.unwrap_or(0.01) >= x.far.unwrap_or(1000.))
                || c.buoyancy.is_some()
                || c.character_controller.is_some()
                || c.nav_agent.is_some()
                || c.animator.is_some()
                || c.npc.is_some()
            {
                return Err(bad());
            }
            let planar = c.rigid_body2d.is_some() || c.collider2d.is_some();
            if planar && (c.rigid_body.is_some() || c.collider.is_some() || c.vehicle.is_some()) {
                return Err(bad());
            }
            let (dynamic, mass, gravity, damping, mut locks) = if let Some(r) = &c.rigid_body2d {
                (
                    r.kind.unwrap_or(RigidBody2DKind::Dynamic) == RigidBody2DKind::Dynamic,
                    r.mass,
                    r.gravity_scale,
                    r.linear_damping,
                    [false, false, true],
                )
            } else if let Some(r) = &c.rigid_body {
                if r.ccd == Some(true) {
                    return Err(bad());
                }
                let [x, y, z, ..] = r.lock_axes.unwrap_or_default();
                (
                    r.kind.unwrap_or(RigidBodyKind::Dynamic) == RigidBodyKind::Dynamic,
                    r.mass,
                    r.gravity_scale,
                    r.linear_damping,
                    [
                        x,
                        y || r.planar == Some(RigidBodyPlanar::Xz),
                        z || r.planar == Some(RigidBodyPlanar::Xy),
                    ],
                )
            } else {
                (false, None, None, None, [false; 3])
            };
            locks[2] |= planar;
            let mass = d(mass.unwrap_or(1.));
            let t = &e.transform;
            if !mass.is_finite()
                || !(O / mass).is_finite()
                || damping.is_some_and(|v| !v.is_finite() || v < 0.)
                || gravity.is_some_and(|v| !v.is_finite())
                || t.rot == [0.; 4]
                || mass <= Z
                || t.scale.iter().any(|x| !x.is_finite() || *x <= 0.)
                || t.pos.iter().chain(&t.rot).any(|x| !x.is_finite())
            {
                return Err(bad());
            }
            let [x, y, z, w] = t.rot;
            let rotation = Quat {
                xyz: [x, y, z].into(),
                w: d(w),
            }
            .normalized();
            if planar && (x != 0. || y != 0.) {
                return Err(bad());
            }
            if c.vehicle.is_some() {
                if !dynamic || c.wheel.is_none() {
                    return Err(bad());
                }
                let wheels = vehicle::wheels(c);
                if wheels
                    .iter()
                    .any(|w| w.radius <= 0. || !w.radius.is_finite())
                {
                    return Err(bad());
                }
            }
            vehicles.push(c.vehicle.as_ref().map(|_| VehicleState::default()));
            bodies.push(Body {
                id: ids.id(&e.uid).unwrap(),
                pose: Pose {
                    position: t.pos.into(),
                    rotation,
                },
                velocity: Vec3::ZERO,
                planar,
                inv_mass: if dynamic { O / mass } else { Z },
                gravity: d(gravity.unwrap_or(1.)),
                damping: d(damping.unwrap_or(0.)),
                locks,
            });
            shapes.push(Shape::load(e)?);
        }
        // Presentation metadata must not alter the replay chain.
        let mut configs = Vec::new();
        for e in &scene.entities {
            let c = &e.components;
            configs.push(
                serde_json::to_vec(&(
                    &e.parent,
                    &c.vehicle,
                    &c.wheel,
                    &c.xr_rig,
                    &c.xr_interactable,
                    &c.xr_anchor,
                ))
                .map_err(|_| SimError::Invalid(e.uid.clone()))?,
            )
        }
        let initial =
            Encoder::hash(&("heph/1", clock, iterations, &ids, &bodies, &shapes, configs));
        Ok(Self {
            scene: Arc::new(scene.clone()),
            ids: Arc::new(ids),
            shapes: Arc::new(shapes),
            clock,
            bodies: Snapshot::new(bodies),
            vehicles: Snapshot::new(vehicles),
            contacts: Snapshot::new(vec![]),
            triggers: Snapshot::new(BTreeSet::new()),
            events: EventBus::default(),
            spatial: SpatialState::default(),
            system: None,
            initial,
            digest: initial,
            iterations,
            broadphase,
        })
    }
    pub fn tick(&self) -> u64 {
        self.clock.tick
    }
    pub fn digest(&self) -> Digest {
        self.digest
    }
    pub fn initial_digest(&self) -> Digest {
        self.initial
    }
    pub fn scene(&self) -> &SceneDoc {
        &self.scene
    }
    pub fn ids(&self) -> &UidMap {
        &self.ids
    }
    pub fn bodies(&self) -> &[Body] {
        &self.bodies
    }
    pub fn body(&self, uid: &str) -> Option<&Body> {
        self.bodies.get(self.ids.id(uid)?.index())
    }
    pub fn vehicle(&self, uid: &str) -> Option<&VehicleState> {
        self.vehicles[self.ids.id(uid)?.index()].as_ref()
    }
    pub fn contacts(&self) -> &[Contact] {
        &self.contacts
    }
    pub fn events(&self) -> &[Event] {
        self.events.events()
    }
    pub fn spatial(&self) -> &SpatialState {
        &self.spatial
    }
    pub fn register_spatial(&mut self, system: SpatialSystem) {
        self.system = Some(system)
    }
    pub fn apply_spatial(
        &mut self,
        state: SpatialState,
        poses: &[(EntityId, Pose)],
        events: &[Event],
    ) -> Result<(), SimError> {
        if poses.iter().any(|(id, _)| self.ids.uid(*id).is_none()) {
            return Err(SimError::Xr);
        }
        for &(id, p) in poses {
            let b = &mut self.bodies.make_mut()[id.index()];
            b.pose = p;
            b.velocity = Vec3::ZERO;
        }
        self.spatial = state;
        for &event in events {
            self.events.emit(event)
        }
        Ok(())
    }
    pub fn snapshot(&self) -> WorldSnapshot {
        WorldSnapshot(self.clone())
    }
    pub fn restore(&mut self, s: &WorldSnapshot) -> Result<(), SimError> {
        if s.0.initial != self.initial {
            return Err(SimError::Incompatible);
        }
        *self = s.0.clone();
        Ok(())
    }
    pub fn step(&mut self, frame: InputFrame) -> Result<Receipt, SimError> {
        if frame.tick != self.tick() {
            return Err(SimError::Tick {
                expected: self.tick(),
                actual: frame.tick,
            });
        }
        let mut next = self.clone();
        let receipt = next.advance(&frame)?;
        *self = next;
        Ok(receipt)
    }
    fn advance(&mut self, f: &InputFrame) -> Result<Receipt, SimError> {
        self.events.clear();
        if let Some(system) = self.system {
            system(self, f.xr.as_ref())?
        } else if f.xr.is_some() {
            return Err(SimError::Xr);
        }
        let spatial = Encoder::hash(&(&self.spatial, &self.bodies, &self.events));
        self.drive(f);
        if self.vehicles.iter().any(Option::is_some) {
            for v in self.vehicles.make_mut().iter_mut().flatten() {
                for x in v
                    .wheel_speed
                    .iter_mut()
                    .chain(&mut v.load)
                    .chain(&mut v.compression)
                    .chain(&mut v.slip)
                    .chain([&mut v.steering, &mut v.yaw_rate])
                {
                    if !x.is_finite() {
                        return Err(SimError::NonFinite);
                    }
                    *x = x.canonical();
                }
            }
        }
        let vehicle = Encoder::hash(&(&self.vehicles, &self.bodies));
        self.physics();
        for b in self.bodies.make_mut() {
            for v in b
                .pose
                .position
                .0
                .iter_mut()
                .chain(&mut b.velocity.0)
                .chain(&mut b.pose.rotation.xyz.0)
                .chain([&mut b.pose.rotation.w])
            {
                if !v.is_finite() {
                    return Err(SimError::NonFinite);
                }
                *v = v.canonical()
            }
        }
        let physics = Encoder::hash(&(&self.bodies, &self.contacts, &self.triggers));
        let empty = Encoder::hash(&());
        let hashes = [
            Encoder::hash(f),
            spatial,
            vehicle,
            physics,
            empty,
            empty,
            Encoder::hash(&self.events),
            Encoder::hash(&self.clock),
        ];
        let receipt = Receipt::chain(
            self.digest,
            f.tick,
            &std::array::from_fn::<_, 8, _>(|i| (SYSTEMS[i], hashes[i])),
        );
        self.clock.tick = self
            .clock
            .tick
            .checked_add(1)
            .ok_or(SimError::Invalid("tick overflow".into()))?;
        self.digest = receipt.digest;
        Ok(receipt)
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Divergence {
    pub tick: u64,
    pub system: &'static str,
}
pub fn first_divergence(a: &[Receipt], b: &[Receipt]) -> Option<Divergence> {
    for (l, r) in a.iter().zip(b) {
        if l != r {
            let system = if l.tick != r.tick {
                "tick"
            } else {
                SYSTEMS
                    .iter()
                    .enumerate()
                    .find(|(i, _)| l.systems.get(*i) != r.systems.get(*i))
                    .map_or("chain", |(_, s)| *s)
            };
            return Some(Divergence {
                tick: l.tick.min(r.tick),
                system,
            });
        }
    }
    let i = a.len().min(b.len());
    a.get(i).or_else(|| b.get(i)).map(|x| Divergence {
        tick: x.tick,
        system: "length",
    })
}

/// Compare initial state before searching the ordered tick receipts.
pub fn compare_replays(
    left: Digest,
    a: &[Receipt],
    right: Digest,
    b: &[Receipt],
) -> Option<Divergence> {
    if left != right {
        return Some(Divergence {
            tick: 0,
            system: "initial",
        });
    }
    first_divergence(a, b)
}
