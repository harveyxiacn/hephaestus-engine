//! `.hephspec` executor driving `heph_sim::World` (and `heph_spatial` for XR).
use crate::expr::{Env, EvalError, Val, evaluate};
use crate::project::{ActionKind, LoadedProject, mk_issue};
use heph_core::XRInputFrame;
use heph_format::{Json, hex};
use heph_math::{DF32, Fix32, Vec3};
use heph_schema::{
    Assert, AssertSeverity, EntityDoc, ErrorCode, EvidenceResultStatus, Expect, HephSpec,
    InputValue, Issue, IssueSeverity, Mode, SceneDoc, Step, XrHandSample, XrSessionState,
    XrSourceKind, XrSpaceKind,
};
use heph_sim::{Event, InputFrame, Pose, Receipt, World, WorldSnapshot};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Event observed during a run (kernel events are named `trigger.enter`,
/// `trigger.exit`, `xr.grab.start`, `xr.grab.end`, `xr.select`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NamedEvent {
    pub tick: u64,
    pub name: String,
    pub payload: Value,
}
pub const KERNEL_EVENTS: [&str; 5] = [
    "trigger.enter",
    "trigger.exit",
    "xr.grab.start",
    "xr.grab.end",
    "xr.select",
];

/// Read-only view handed to a script host after every tick.
pub struct HostTick<'a> {
    pub world: &'a World,
    pub scene: &'a SceneDoc,
    /// Index of the tick that just ran.
    pub tick: u64,
    pub fixed_hz: u32,
    /// Kernel events of this tick.
    pub events: &'a [NamedEvent],
}

/// Extension point for behaviour scripts (the QuickJS host plugs in here).
/// Watches and script events are observations; they do not enter the digest.
pub trait ScriptHost {
    fn setup(&mut self, _scene: &SceneDoc) {}
    /// Returns script events `(name, payload)` emitted during this tick.
    fn after_tick(&mut self, _ctx: &HostTick<'_>) -> Vec<(String, Value)> {
        vec![]
    }
    /// `ctx.debug.watch` values such as `race.state`.
    fn watch(&self, _name: &str) -> Option<Val> {
        None
    }
    /// Whether this host can emit the named script event.
    fn provides_event(&self, _name: &str) -> bool {
        false
    }
    fn on_emit(&mut self, _event: &NamedEvent) {}
}
/// No scripts: script watches and events are reported as inconclusive.
#[derive(Clone, Copy, Debug, Default)]
pub struct NullHost;
impl ScriptHost for NullHost {}

#[derive(Clone, Debug, Default)]
pub struct RunOptions {
    /// Appended to the scene before loading (e.g. ground from an unexpanded world recipe).
    pub extra_entities: Vec<EntityDoc>,
    /// Overrides `budget.maxTicks`.
    pub max_ticks: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StepStatus {
    Passed,
    Failed,
    Skipped,
    Inconclusive,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssertStatus {
    Passed,
    Failed,
    Warning,
    Inconclusive,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StepReport {
    pub id: String,
    pub action: String,
    pub status: StepStatus,
    pub start_tick: u64,
    pub ticks: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssertReport {
    pub id: String,
    pub status: AssertStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actual: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TickDigest {
    pub tick: u64,
    pub digest: String,
    pub systems: Vec<String>,
}
impl From<&Receipt> for TickDigest {
    fn from(r: &Receipt) -> Self {
        Self {
            tick: r.tick,
            digest: hex(&r.digest),
            systems: r.systems.iter().map(|s| hex(s)).collect(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Checkpoint {
    pub name: String,
    pub tick: u64,
    pub digest: String,
}

/// Outcome of one spec run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecReport {
    pub name: String,
    pub scene: String,
    pub status: EvidenceResultStatus,
    pub steps: Vec<StepReport>,
    pub asserts: Vec<AssertReport>,
    pub issues: Vec<Issue>,
    pub initial_digest: String,
    pub final_digest: String,
    pub ticks: u64,
    pub digests: Vec<TickDigest>,
    pub events: Vec<NamedEvent>,
    pub vars: BTreeMap<String, Value>,
    pub checkpoints: Vec<Checkpoint>,
    pub metrics: BTreeMap<String, f64>,
    pub limitations: Vec<String>,
    /// Exact per-tick receipts (for replay comparison).
    #[serde(skip)]
    pub receipts: Vec<Receipt>,
    /// Exact input frames fed to the kernel (the replay recording).
    #[serde(skip)]
    pub inputs: Vec<InputFrame>,
    #[serde(skip)]
    pub initial: [u8; 32],
}
impl SpecReport {
    /// CLI contract: 0 passed, 10 spec failure, 3 load/contract error, 4 inconclusive.
    pub fn exit_code(&self) -> i32 {
        match self.status {
            EvidenceResultStatus::Passed => 0,
            EvidenceResultStatus::Failed => 10,
            EvidenceResultStatus::Error => 3,
            EvidenceResultStatus::Inconclusive => 4,
        }
    }
    pub fn step(&self, id: &str) -> Option<&StepReport> {
        self.steps.iter().find(|s| s.id == id)
    }
    pub fn assert(&self, id: &str) -> Option<&AssertReport> {
        self.asserts.iter().find(|s| s.id == id)
    }
    pub fn first_failure(&self) -> Option<&StepReport> {
        self.steps.iter().find(|s| s.status == StepStatus::Failed)
    }
}

enum Outcome {
    Pass(Option<Value>),
    Fail {
        msg: String,
        expected: Option<Value>,
        actual: Option<Value>,
    },
    Inconclusive(String),
}
impl Outcome {
    fn and(self, other: Outcome) -> Outcome {
        match (self, other) {
            (f @ Outcome::Fail { .. }, _) | (_, f @ Outcome::Fail { .. }) => f,
            (i @ Outcome::Inconclusive(_), _) | (_, i @ Outcome::Inconclusive(_)) => i,
            (Outcome::Pass(a), Outcome::Pass(b)) => Outcome::Pass(b.or(a)),
        }
    }
}

/// Load the simulation view of a scene: CCD disabled (recorded as a
/// limitation), tile collision expanded host-side, extra entities appended.
pub fn sim_inputs(
    p: &LoadedProject,
    scene: &SceneDoc,
) -> Result<(heph_schema::ProjectManifest, SceneDoc, Vec<String>), String> {
    let mut limitations = vec![];
    let mut manifest = p.manifest.clone();
    if let Some(ph) = manifest.sim.physics.as_mut()
        && ph.ccd == Some(true)
    {
        ph.ccd = Some(false);
        limitations
            .push("sim.physics.ccd requested; simContract 1 runs discrete collision".to_string());
    }
    let mut s = scene.clone();
    for e in &mut s.entities {
        if let Some(rb) = e.components.rigid_body.as_mut()
            && rb.ccd == Some(true)
        {
            rb.ccd = None;
            limitations.push(format!(
                "{}: rigidBody.ccd ignored (discrete collision)",
                e.uid
            ));
        }
    }
    let (tiles, problems) = p.tile_collisions(&s);
    if !problems.is_empty() {
        return Err(problems.join("; "));
    }
    let s = heph_sim::expand_tiles(&s, &tiles).map_err(|e| e.to_string())?;
    Ok((manifest, s, limitations))
}

fn is_xr(p: &LoadedProject, scene: &SceneDoc) -> bool {
    p.manifest
        .dimensions
        .iter()
        .flatten()
        .chain(p.manifest.mode.iter())
        .any(|m| matches!(m, Mode::Vr | Mode::Ar | Mode::Mr))
        || scene.entities.iter().any(|e| e.components.xr_rig.is_some())
}

#[derive(Clone)]
struct XrState {
    head: ([f64; 3], [f64; 4]),
    hands: [([f64; 3], [f64; 4]); 2],
    /// head, left, right
    tracked: [bool; 3],
    buttons: u32,
    seq: u32,
}

struct Run<'a> {
    p: &'a LoadedProject,
    host: &'a mut dyn ScriptHost,
    authored: SceneDoc,
    scene_json: Value,
    world: World,
    hz: u32,
    xr: Option<XrState>,
    axes: [Fix32; 8],
    buttons: u64,
    press_once: u64,
    receipts: Vec<Receipt>,
    inputs: Vec<InputFrame>,
    events: Vec<NamedEvent>,
    emitted_names: Vec<String>,
    vars: BTreeMap<String, Val>,
    checkpoints: Vec<Checkpoint>,
    snapshots: BTreeMap<String, WorldSnapshot>,
    metrics: BTreeMap<String, f64>,
    head_prev: Option<(Vec3, heph_math::Quat, f64, f64)>,
    issues: Vec<Issue>,
    limitations: Vec<String>,
    player: Option<String>,
    max_ticks: u64,
}

fn fix(x: f32) -> Fix32 {
    Fix32((f64::from(x.clamp(-1., 1.)) * 4_294_967_296.).round() as i64)
}
fn input_value(v: &InputValue) -> f32 {
    match v {
        InputValue::Button(b) => f32::from(u8::from(*b)),
        InputValue::Axis(x) => *x,
    }
}
fn arr<const N: usize>(v: Option<&Value>) -> Option<[f64; N]> {
    let a = v?.as_array()?;
    if a.len() != N {
        return None;
    }
    let mut out = [0.; N];
    for (o, x) in out.iter_mut().zip(a) {
        *o = x.as_f64()?;
    }
    Some(out)
}
fn local_pose(e: Option<&EntityDoc>, default: [f64; 3]) -> ([f64; 3], [f64; 4]) {
    e.map_or((default, [0., 0., 0., 1.]), |e| {
        (
            e.transform.pos.map(f64::from),
            e.transform.rot.map(f64::from),
        )
    })
}
fn quat_angle(a: heph_math::Quat, b: heph_math::Quat) -> f64 {
    let dot = f64::from((a.xyz.dot(b.xyz) + a.w * b.w).to_f32())
        .abs()
        .min(1.);
    2. * dot.acos()
}

impl<'a> Run<'a> {
    fn load_world(
        p: &LoadedProject,
        scene: &SceneDoc,
    ) -> Result<(World, Vec<String>, bool), String> {
        let (manifest, sim_scene, limitations) = sim_inputs(p, scene)?;
        let mut world = World::from_project(&manifest, &sim_scene).map_err(|e| e.to_string())?;
        let xr = is_xr(p, scene);
        if xr {
            heph_spatial::register(&mut world);
        }
        Ok((world, limitations, xr))
    }
    fn scene_to_json(scene: &SceneDoc) -> Value {
        Json::from_serialize(scene)
            .map(|j| j.to_value())
            .unwrap_or(Value::Null)
    }
    fn uid_of(&self, id: heph_core::EntityId) -> String {
        self.world.ids().uid(id).unwrap_or_default().to_string()
    }
    fn entity_doc(&self, uid: &str) -> Option<&EntityDoc> {
        self.authored.entities.iter().find(|e| e.uid == uid)
    }
    fn find_entity(&self, key: &str) -> Option<String> {
        let ents = &self.authored.entities;
        ents.iter()
            .find(|e| e.uid == key)
            .or_else(|| ents.iter().find(|e| e.name.as_deref() == Some(key)))
            .or_else(|| {
                ents.iter()
                    .find(|e| e.tags.iter().flatten().any(|t| t == key))
            })
            .map(|e| e.uid.clone())
            .filter(|u| self.world.body(u).is_some())
    }
    fn xr_frame(&mut self) -> Option<XRInputFrame> {
        let x = self.xr.as_mut()?;
        let q = |(p, r): ([f64; 3], [f64; 4])| heph_xr::quantize_pose(p, r).ok();
        let mut f = XRInputFrame {
            seq: x.seq,
            session: XrSessionState::Focused,
            tracking: 3,
            space: XrSpaceKind::LocalFloor,
            head: if x.tracked[0] { q(x.head) } else { None },
            ..Default::default()
        };
        for (i, h) in f.hands.iter_mut().enumerate() {
            let pose = if x.tracked[i + 1] {
                q(x.hands[i])
            } else {
                None
            };
            *h = XrHandSample {
                source: XrSourceKind::Controller,
                grip: pose,
                aim: pose,
                buttons: x.buttons,
                ..Default::default()
            };
        }
        x.seq = x.seq.wrapping_add(1);
        Some(f)
    }
    fn name_event(&self, tick: u64, e: &Event) -> NamedEvent {
        let hand = |h: u8| if h == 0 { "left" } else { "right" };
        let (name, payload) = match *e {
            Event::TriggerEnter(a, b) => (
                "trigger.enter",
                json!({"a": self.uid_of(a), "b": self.uid_of(b)}),
            ),
            Event::TriggerExit(a, b) => (
                "trigger.exit",
                json!({"a": self.uid_of(a), "b": self.uid_of(b)}),
            ),
            Event::Grab(h, id) => (
                "xr.grab.start",
                json!({"hand": hand(h), "uid": self.uid_of(id)}),
            ),
            Event::Release(h, id) => (
                "xr.grab.end",
                json!({"hand": hand(h), "uid": self.uid_of(id)}),
            ),
            Event::Select(h, id) => (
                "xr.select",
                json!({"hand": hand(h), "uid": self.uid_of(id)}),
            ),
        };
        NamedEvent {
            tick,
            name: name.into(),
            payload,
        }
    }
    /// Advance exactly one tick with the current input state.
    fn tick(&mut self) -> Result<(), Box<Issue>> {
        if self.world.tick() >= self.max_ticks {
            return Err(Box::new(mk_issue(
                ErrorCode::PlayTickLimit,
                IssueSeverity::Error,
                "play.tick-limit",
                format!("tick budget of {} exhausted", self.max_ticks),
                None,
            )));
        }
        let frame = InputFrame {
            tick: self.world.tick(),
            actions: self.buttons | self.press_once,
            axes: self.axes,
            xr: self.xr_frame(),
        };
        self.press_once = 0;
        let receipt = self.world.step(frame.clone()).map_err(|e| {
            Box::new(mk_issue(
                ErrorCode::PlayLoadFailed,
                IssueSeverity::Error,
                "play.step",
                format!("kernel rejected tick {}: {e}", frame.tick),
                None,
            ))
        })?;
        let t = frame.tick;
        self.inputs.push(frame);
        self.receipts.push(receipt);
        let kernel: Vec<NamedEvent> = self
            .world
            .events()
            .iter()
            .map(|e| self.name_event(t, e))
            .collect();
        let scripted = self.host.after_tick(&HostTick {
            world: &self.world,
            scene: &self.authored,
            tick: t,
            fixed_hz: self.hz,
            events: &kernel,
        });
        self.events.extend(kernel);
        for (name, payload) in scripted {
            self.events.push(NamedEvent {
                tick: t,
                name,
                payload,
            });
        }
        self.update_metrics();
        Ok(())
    }
    fn update_metrics(&mut self) {
        let hz = f64::from(self.hz);
        if let Some(uid) = &self.player
            && let Some(b) = self.world.body(uid)
        {
            let v = f64::from(b.velocity.length().to_f32());
            let m = self.metrics.entry("peakSpeedMS".into()).or_insert(0.);
            *m = m.max(v);
        }
        let head = self
            .authored
            .entities
            .iter()
            .find_map(|e| e.components.xr_rig.as_ref()?.head.clone())
            .and_then(|u| self.world.body(&u).map(|b| b.pose));
        if let Some(pose) = head {
            if let Some((pp, pq, pw, pv)) = self.head_prev {
                let w = quat_angle(pq, pose.rotation).to_degrees() * hz;
                let v = f64::from((pose.position - pp).length().to_f32()) * hz;
                if self.world.tick() > 2 {
                    let aa = ((w - pw) * hz).abs();
                    let la = ((v - pv) * hz).abs();
                    let m = self
                        .metrics
                        .entry("peakAngularAccelDegS2".into())
                        .or_insert(0.);
                    *m = m.max(aa);
                    let m = self
                        .metrics
                        .entry("peakLinearAccelMS2".into())
                        .or_insert(0.);
                    *m = m.max(la);
                }
                self.head_prev = Some((pose.position, pose.rotation, w, v));
            } else {
                self.head_prev = Some((pose.position, pose.rotation, 0., 0.));
                self.metrics
                    .entry("peakAngularAccelDegS2".into())
                    .or_insert(0.);
                self.metrics
                    .entry("peakLinearAccelMS2".into())
                    .or_insert(0.);
            }
        }
        self.metrics
            .insert("ticks".into(), self.world.tick() as f64);
        self.metrics
            .insert("elapsedS".into(), self.world.tick() as f64 / hz);
    }
    fn run_ticks(&mut self, n: u64) -> Result<(), Box<Issue>> {
        for _ in 0..n {
            self.tick()?;
        }
        Ok(())
    }
    /// Map an action name onto the input frame; returns false if unknown.
    fn apply_action(&mut self, name: &str, value: f32, latch: bool) -> bool {
        let mut known = false;
        if let Some(x) = self.xr.as_mut() {
            let bits = match name {
                "select" | "trigger" => heph_spatial::SELECT | heph_spatial::GRAB,
                "squeeze" | "grab" | "grip" => heph_spatial::GRAB,
                _ => 0,
            };
            if bits != 0 {
                known = true;
                if value > 0.5 {
                    x.buttons |= bits
                } else {
                    x.buttons &= !bits
                }
            }
        }
        if let Some((i, kind)) = self.p.actions.slot(name) {
            known = true;
            match kind {
                ActionKind::Axis if i < 8 => self.axes[i] = fix(value),
                ActionKind::Button if i < 64 => {
                    let bit = 1u64 << i;
                    if !latch {
                        if value > 0.5 {
                            self.press_once |= bit
                        }
                    } else if value > 0.5 {
                        self.buttons |= bit
                    } else {
                        self.buttons &= !bit
                    }
                }
                _ => known = false,
            }
        }
        known
    }
    fn axis_slot(&self, names: &[&str], fallback: usize) -> usize {
        names
            .iter()
            .find_map(|n| {
                self.p
                    .actions
                    .slot(n)
                    .filter(|(i, k)| *k == ActionKind::Axis && *i < 8)
                    .map(|(i, _)| i)
            })
            .unwrap_or(fallback)
    }

    // ------------------------------------------------------- observation
    fn grounded(&self, uid: &str) -> bool {
        let (Some(id), Some(body)) = (self.world.ids().id(uid), self.world.body(uid)) else {
            return false;
        };
        for c in self.world.contacts() {
            if c.trigger {
                continue;
            }
            if (c.a == id && c.normal[1] < DF32::from(-0.5))
                || (c.b == id && c.normal[1] > DF32::from(0.5))
            {
                return true;
            }
        }
        let half = self.entity_doc(uid).map_or(0.5, |e| {
            let c = &e.components;
            c.collider2d
                .as_ref()
                .map(|k| k.size.map_or(k.radius.unwrap_or(0.5), |s| s[1] / 2.))
                .or_else(|| {
                    c.collider
                        .as_ref()
                        .map(|k| k.size.map_or(k.radius.unwrap_or(0.5), |s| s[1] / 2.))
                })
                .unwrap_or(0.5)
                * e.transform.scale[1]
        });
        let hit = self.world.raycast_filter(
            body.pose.position,
            -Vec3::axis(1),
            DF32::from(half + 0.05),
            |e, trigger| !trigger && e != id,
        );
        hit.is_some() && body.velocity[1].abs() < DF32::from(0.5)
    }
    fn component_json(&self, uid: &str, component: &str) -> Option<Value> {
        if component == "transform" {
            let b = self.world.body(uid)?;
            let scale = self.entity_doc(uid).map_or([1.; 3], |e| e.transform.scale);
            let r = b.pose.rotation;
            return Some(
                json!({"pos": b.pose.position.to_array(), "rot": [r.xyz[0].to_f32(), r.xyz[1].to_f32(), r.xyz[2].to_f32(), r.w.to_f32()], "scale": scale}),
            );
        }
        let ents = self.scene_json.get("entities")?.as_array()?;
        ents.iter()
            .find(|e| e.get("uid").and_then(Value::as_str) == Some(uid))?
            .get("components")?
            .get(component)
            .cloned()
    }
    fn entity_val(&self, uid: &str, rest: &[String]) -> Result<Val, EvalError> {
        let unresolved = || EvalError::Unresolved(format!("{uid}.{}", rest.join(".")));
        let Some(b) = self.world.body(uid) else {
            return if rest.first().map(String::as_str) == Some("exists") {
                Ok(Val::Bool(false))
            } else {
                Err(unresolved())
            };
        };
        let doc = self.entity_doc(uid);
        let base = match rest.first().map(String::as_str) {
            None => Val::Map(
                [
                    ("uid".to_string(), Val::Str(uid.into())),
                    ("pos".to_string(), Val::vec3(b.pose.position.to_array())),
                    ("vel".to_string(), Val::vec3(b.velocity.to_array())),
                ]
                .into(),
            ),
            Some("pos" | "position") => Val::vec3(b.pose.position.to_array()),
            Some(axis @ ("x" | "y" | "z")) => {
                let i = (axis.as_bytes()[0] - b'x') as usize;
                Val::Num(f64::from(b.pose.position[i].to_f32()))
            }
            Some("rot" | "rotation") => {
                let r = b.pose.rotation;
                Val::List(
                    [r.xyz[0], r.xyz[1], r.xyz[2], r.w]
                        .iter()
                        .map(|x| Val::Num(f64::from(x.to_f32())))
                        .collect(),
                )
            }
            Some("vel" | "velocity") => Val::vec3(b.velocity.to_array()),
            Some("speed") => Val::Num(f64::from(b.velocity.length().to_f32())),
            Some("grounded") => Val::Bool(self.grounded(uid)),
            Some("held") => Val::Bool(self.world.spatial().holds(b.id)),
            Some("exists") => Val::Bool(true),
            Some("uid") => Val::Str(uid.into()),
            Some("name") => doc.and_then(|d| d.name.clone()).map_or(Val::Null, Val::Str),
            Some("tags") => Val::List(
                doc.iter()
                    .flat_map(|d| d.tags.iter().flatten())
                    .map(|t| Val::Str(t.clone()))
                    .collect(),
            ),
            Some(component) => match self.component_json(uid, component) {
                Some(v) => Val::from_json(&v),
                None => return Err(unresolved()),
            },
        };
        let mut v = base;
        for m in rest.iter().skip(1) {
            v = v.member(m).ok_or_else(unresolved)?;
        }
        Ok(v)
    }
    fn events_matching(&self, name: &str, within: Option<u64>) -> Vec<&NamedEvent> {
        let now = self.world.tick();
        self.events
            .iter()
            .filter(|e| e.name == name && within.is_none_or(|w| e.tick + w >= now))
            .collect()
    }
    fn event_known(&self, name: &str) -> bool {
        KERNEL_EVENTS.contains(&name)
            || self.host.provides_event(name)
            || self.emitted_names.iter().any(|n| n == name)
    }

    fn check_expr(&self, src: &str, env: &dyn Env) -> Outcome {
        match evaluate(src, env) {
            Ok(v) if v.truthy() => Outcome::Pass(Some(v.to_json())),
            Ok(v) => Outcome::Fail {
                msg: format!(
                    "'{src}' evaluated to {}",
                    serde_json::to_string(&v).unwrap_or_default()
                ),
                expected: Some(json!(true)),
                actual: Some(v.to_json()),
            },
            Err(EvalError::Unresolved(n)) => Outcome::Inconclusive(format!(
                "'{src}': name '{n}' is not observable without a script host (ctx.debug.watch) or is unknown"
            )),
            Err(e) => Outcome::Fail {
                msg: format!("HEPH-PLAY-EXPR in '{src}': {e}"),
                expected: None,
                actual: None,
            },
        }
    }
    fn check_expect(&self, e: &Expect) -> Outcome {
        let mut out = Outcome::Pass(None);
        if let Some(src) = &e.expr {
            out = out.and(self.check_expr(src, self));
        }
        for sub in e.and.iter().flatten() {
            out = out.and(self.check_expect(sub));
        }
        if let Some(ev) = &e.event {
            let hits = self.events_matching(&ev.name, ev.within_ticks);
            let hits: Vec<_> = match &ev.where_ {
                None => hits,
                Some(w) => hits
                    .into_iter()
                    .filter(|h| {
                        let mut env: BTreeMap<String, Val> = BTreeMap::new();
                        let payload = Val::from_json(&h.payload);
                        if let Val::Map(m) = &payload {
                            env.extend(m.clone());
                        }
                        env.insert("payload".into(), payload.clone());
                        env.insert("event".into(), payload);
                        evaluate(w, &env).is_ok_and(|v| v.truthy())
                    })
                    .collect(),
            };
            out = out.and(if !hits.is_empty() {
                Outcome::Pass(Some(
                    json!({"event": ev.name, "tick": hits[hits.len() - 1].tick}),
                ))
            } else if !self.event_known(&ev.name) {
                Outcome::Inconclusive(format!(
                    "event '{}' is emitted by a behaviour script; no script host attached",
                    ev.name
                ))
            } else {
                Outcome::Fail {
                    msg: format!(
                        "event '{}' not observed{}",
                        ev.name,
                        ev.within_ticks
                            .map(|w| format!(" within {w} tick(s)"))
                            .unwrap_or_default()
                    ),
                    expected: Some(json!(ev.name)),
                    actual: Some(json!(
                        self.events
                            .iter()
                            .rev()
                            .take(5)
                            .map(|e| &e.name)
                            .collect::<Vec<_>>()
                    )),
                }
            });
        }
        if let Some(ne) = &e.no_event {
            let hits = self.events_matching(&ne.name, ne.within_ticks);
            out = out.and(if hits.is_empty() {
                if self.event_known(&ne.name) {
                    Outcome::Pass(None)
                } else {
                    Outcome::Inconclusive(format!(
                        "absence of script event '{}' cannot be shown without a script host",
                        ne.name
                    ))
                }
            } else {
                Outcome::Fail {
                    msg: format!("unexpected event '{}' at tick {}", ne.name, hits[0].tick),
                    expected: None,
                    actual: Some(json!(ne.name)),
                }
            });
        }
        if let Some(en) = &e.entity {
            let exists = self.world.ids().id(&en.uid).is_some();
            out = out.and(if exists == en.exists {
                Outcome::Pass(None)
            } else {
                Outcome::Fail {
                    msg: format!("entity {} exists={exists}", en.uid),
                    expected: Some(json!(en.exists)),
                    actual: Some(json!(exists)),
                }
            });
        }
        if let Some(c) = &e.component {
            let actual = self.component_json(&c.uid, &c.component).and_then(|v| {
                let tokens: Vec<&str> = c
                    .path
                    .trim_start_matches('/')
                    .split(['.', '/'])
                    .filter(|t| !t.is_empty())
                    .collect();
                tokens.iter().try_fold(v, |acc, t| match acc {
                    Value::Object(mut m) => m.remove(*t),
                    Value::Array(a) => t.parse::<usize>().ok().and_then(|i| a.get(i).cloned()),
                    _ => None,
                })
            });
            let expected = c.equals.clone().or_else(|| c.value.clone());
            let ok = match (&actual, &expected, c.approx) {
                (Some(a), Some(x), Some(eps)) => match (a.as_f64(), x.as_f64()) {
                    (Some(a), Some(x)) => (a - x).abs() <= f64::from(eps),
                    _ => false,
                },
                (Some(a), Some(x), None) => {
                    crate::expr::Val::from_json(a) == crate::expr::Val::from_json(x)
                }
                (Some(_), None, _) => true,
                (None, _, _) => false,
            };
            out = out.and(if ok {
                Outcome::Pass(actual.clone())
            } else {
                Outcome::Fail {
                    msg: format!("{}.{}.{} mismatch", c.uid, c.component, c.path),
                    expected,
                    actual,
                }
            });
        }
        if let Some(d) = &e.digest {
            let actual = self.receipts.get(d.tick as usize).map(|r| hex(&r.digest));
            let ok = actual.as_ref().is_some_and(|a| {
                d.equals.len() >= 8 && a.starts_with(&d.equals.to_ascii_lowercase())
            });
            out = out.and(if ok {
                Outcome::Pass(actual.map(Value::String))
            } else {
                Outcome::Fail {
                    msg: format!("digest at tick {} differs", d.tick),
                    expected: Some(json!(d.equals)),
                    actual: actual.map(Value::String),
                }
            });
        }
        if let Some(con) = &e.console {
            // The headless kernel has no script console: zero entries at every level.
            let n = 0;
            out = out.and(match con.count {
                Some(want) if want != n => Outcome::Fail {
                    msg: "console count mismatch".into(),
                    expected: Some(json!(want)),
                    actual: Some(json!(n)),
                },
                _ => Outcome::Pass(Some(json!(n))),
            });
        }
        if e.screenshot.is_some() {
            out = out.and(Outcome::Inconclusive(
                "screenshot comparison needs a renderer (headless run)".into(),
            ));
        }
        if e.audio.is_some() {
            out = out.and(Outcome::Inconclusive(
                "audio expectations need an audio backend (null device)".into(),
            ));
        }
        if e.nav_reachable.is_some() {
            out = out.and(Outcome::Inconclusive(
                "navReachable needs a baked navmesh".into(),
            ));
        }
        out
    }
}

impl Env for Run<'_> {
    fn resolve(&self, path: &[String]) -> Result<Val, EvalError> {
        let unresolved = || EvalError::Unresolved(path.join("."));
        let walk = |v: Val, rest: &[String]| -> Result<Val, EvalError> {
            rest.iter()
                .try_fold(v, |acc, m| acc.member(m).ok_or_else(unresolved))
        };
        if let Some(v) = self.vars.get(&path[0]) {
            return walk(v.clone(), &path[1..]);
        }
        for n in (1..=path.len()).rev() {
            if let Some(v) = self.host.watch(&path[..n].join(".")) {
                return walk(v, &path[n..]);
            }
        }
        match path[0].as_str() {
            "tick" => return walk(Val::Num(self.world.tick() as f64), &path[1..]),
            "time" => {
                return walk(
                    Val::Num(self.world.tick() as f64 / f64::from(self.hz)),
                    &path[1..],
                );
            }
            "player" => {
                if let Some(uid) = &self.player {
                    return self.entity_val(uid, &path[1..]);
                }
                return Err(unresolved());
            }
            _ => {}
        }
        if let Some(uid) = self.find_entity(&path[0]) {
            return self.entity_val(&uid, &path[1..]);
        }
        // `<component>.<field>`: first entity carrying that component.
        for e in self
            .scene_json
            .get("entities")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(c) = e.get("components").and_then(|c| c.get(&path[0])) {
                return walk(Val::from_json(c), &path[1..]);
            }
        }
        Err(unresolved())
    }
}

fn step_meta(step: &Step) -> (Option<&String>, &'static str) {
    match step {
        Step::Input { id, .. } => (id.as_ref(), "input"),
        Step::Press { id, .. } => (id.as_ref(), "press"),
        Step::Release { id, .. } => (id.as_ref(), "release"),
        Step::Wait { id, .. } => (id.as_ref(), "wait"),
        Step::WaitUntil { id, .. } => (id.as_ref(), "waitUntil"),
        Step::Assert { id, .. } => (id.as_ref(), "assert"),
        Step::Set { id, .. } => (id.as_ref(), "set"),
        Step::Spawn { id, .. } => (id.as_ref(), "spawn"),
        Step::Despawn { id, .. } => (id.as_ref(), "despawn"),
        Step::Teleport { id, .. } => (id.as_ref(), "teleport"),
        Step::Emit { id, .. } => (id.as_ref(), "emit"),
        Step::Drive { id, .. } => (id.as_ref(), "drive"),
        Step::Navigate { id, .. } => (id.as_ref(), "navigate"),
        Step::Query { id, .. } => (id.as_ref(), "query"),
        Step::Capture { id, .. } => (id.as_ref(), "capture"),
        Step::Checkpoint { id, .. } => (id.as_ref(), "checkpoint"),
        Step::XrPose { id, .. } => (id.as_ref(), "xrPose"),
    }
}

/// Run a spec file of the project.
pub fn run_spec_file(
    p: &LoadedProject,
    spec_path: &str,
    host: &mut dyn ScriptHost,
    opts: &RunOptions,
) -> SpecReport {
    match p.specs.get(spec_path) {
        Some(spec) => run_spec(p, spec, host, opts),
        None => {
            let issue = p
                .load_issues
                .iter()
                .find(|i| i.pointer.as_deref() == Some(spec_path))
                .cloned()
                .unwrap_or_else(|| {
                    mk_issue(
                        ErrorCode::IoNotFound,
                        IssueSeverity::Error,
                        "spec.missing",
                        format!("{spec_path} not found"),
                        Some(spec_path.into()),
                    )
                });
            error_report(spec_path, "", vec![issue])
        }
    }
}

fn error_report(name: &str, scene: &str, issues: Vec<Issue>) -> SpecReport {
    SpecReport {
        name: name.into(),
        scene: scene.into(),
        status: EvidenceResultStatus::Error,
        steps: vec![],
        asserts: vec![],
        issues,
        initial_digest: String::new(),
        final_digest: String::new(),
        ticks: 0,
        digests: vec![],
        events: vec![],
        vars: BTreeMap::new(),
        checkpoints: vec![],
        metrics: BTreeMap::new(),
        limitations: vec![],
        receipts: vec![],
        inputs: vec![],
        initial: [0; 32],
    }
}

/// Execute a typed spec (constructed in code or parsed from a file).
pub fn run_spec(
    p: &LoadedProject,
    spec: &HephSpec,
    host: &mut dyn ScriptHost,
    opts: &RunOptions,
) -> SpecReport {
    let Some(scene_path) = p.scene_path(&spec.scene) else {
        let i = mk_issue(
            ErrorCode::PlaySceneMissing,
            IssueSeverity::Error,
            "spec.scene",
            format!("scene '{}' not found", spec.scene),
            None,
        );
        return error_report(&spec.name, &spec.scene, vec![i]);
    };
    let mut authored = p.scenes[&scene_path].clone();
    authored
        .entities
        .extend(opts.extra_entities.iter().cloned());
    let setup = spec.setup.clone().unwrap_or_default();
    let mut limitations = vec![];
    if setup.seed.is_some() {
        limitations
            .push("setup.seed recorded; simContract 1 systems draw no random streams".into());
    }
    if setup.patches.as_ref().is_some_and(|p| !p.is_empty()) {
        for patch in setup.patches.iter().flatten() {
            if let Err(e) = apply_component_set(
                &mut authored,
                &patch.uid,
                &patch.component,
                &patch.path,
                &patch.value,
            ) {
                let i = mk_issue(
                    ErrorCode::ContractPatchFailed,
                    IssueSeverity::Error,
                    "spec.setup",
                    e,
                    None,
                );
                return error_report(&spec.name, &scene_path, vec![i]);
            }
        }
    }
    let (world, lim, xr) = match Run::load_world(p, &authored) {
        Ok(x) => x,
        Err(e) => {
            let i = mk_issue(
                ErrorCode::PlayLoadFailed,
                IssueSeverity::Error,
                "play.load",
                format!("world failed to load: {e}"),
                Some(scene_path.clone()),
            );
            return error_report(&spec.name, &scene_path, vec![i]);
        }
    };
    limitations.extend(lim);
    if setup.start_tick.is_some_and(|t| t > 0) {
        limitations.push("setup.startTick ignored: worlds always start at tick 0".into());
    }
    let xr_state = xr.then(|| {
        let by_uid = |u: &Option<String>| {
            u.as_ref()
                .and_then(|u| authored.entities.iter().find(|e| &e.uid == u))
        };
        let rig = authored
            .entities
            .iter()
            .find_map(|e| e.components.xr_rig.clone())
            .unwrap_or_default();
        XrState {
            head: local_pose(by_uid(&rig.head), [0., 1.6, 0.]),
            hands: [
                local_pose(by_uid(&rig.left_hand), [-0.25, 1.1, -0.4]),
                local_pose(by_uid(&rig.right_hand), [0.25, 1.1, -0.4]),
            ],
            tracked: [true; 3],
            buttons: 0,
            seq: 0,
        }
    });
    host.setup(&authored);
    let initial = world.initial_digest();
    let hz = p.manifest.sim.fixed_hz;
    let mut run = Run {
        p,
        host,
        scene_json: Run::scene_to_json(&authored),
        authored,
        world,
        hz,
        xr: xr_state,
        axes: [Fix32::ZERO; 8],
        buttons: 0,
        press_once: 0,
        receipts: vec![],
        inputs: vec![],
        events: vec![],
        emitted_names: vec![],
        vars: BTreeMap::new(),
        checkpoints: vec![],
        snapshots: BTreeMap::new(),
        metrics: BTreeMap::new(),
        head_prev: None,
        issues: vec![],
        limitations,
        player: None,
        max_ticks: opts
            .max_ticks
            .or(spec.budget.as_ref().and_then(|b| b.max_ticks))
            .unwrap_or(100_000),
    };
    run.player = setup
        .spawn
        .as_deref()
        .and_then(|s| run.find_entity(s))
        .or_else(|| run.find_entity("player"));
    let mut steps = vec![];
    let mut aborted = false;
    for (i, step) in spec.steps.iter().enumerate() {
        let (id, action) = step_meta(step);
        let id = id.cloned().unwrap_or_else(|| format!("step{i}"));
        let start = run.world.tick();
        if aborted {
            steps.push(StepReport {
                id,
                action: action.into(),
                status: StepStatus::Skipped,
                start_tick: start,
                ticks: 0,
                message: Some("skipped after an earlier failure".into()),
                detail: None,
            });
            continue;
        }
        let (status, message, detail) = exec_step(&mut run, step);
        if status == StepStatus::Failed {
            aborted = true;
            let mut issue = mk_issue(
                ErrorCode::PlayExpr,
                IssueSeverity::Error,
                "spec.step-failed",
                format!(
                    "step '{id}' ({action}) failed: {}",
                    message.clone().unwrap_or_default()
                ),
                Some(format!("#/steps/{i}")),
            );
            issue.tick = Some(run.world.tick() as i64);
            run.issues.push(issue);
        }
        steps.push(StepReport {
            id,
            action: action.into(),
            status,
            start_tick: start,
            ticks: run.world.tick() - start,
            message,
            detail,
        });
    }
    let mut asserts = vec![];
    for a in spec.asserts.iter().flatten() {
        asserts.push(final_assert(&run, a));
    }
    let failed = steps.iter().any(|s| s.status == StepStatus::Failed)
        || asserts.iter().any(|a| a.status == AssertStatus::Failed);
    let load_error = run.issues.iter().any(|i| i.code == "HEPH-PLAY-LOAD-FAILED");
    let inconclusive = steps.iter().any(|s| s.status == StepStatus::Inconclusive)
        || asserts
            .iter()
            .any(|a| a.status == AssertStatus::Inconclusive);
    let status = if load_error {
        EvidenceResultStatus::Error
    } else if failed {
        EvidenceResultStatus::Failed
    } else if inconclusive {
        EvidenceResultStatus::Inconclusive
    } else {
        EvidenceResultStatus::Passed
    };
    SpecReport {
        name: spec.name.clone(),
        scene: scene_path,
        status,
        steps,
        asserts,
        issues: run.issues,
        initial_digest: hex(&initial),
        final_digest: hex(&run.world.digest()),
        ticks: run.world.tick(),
        digests: run.receipts.iter().map(TickDigest::from).collect(),
        events: run.events,
        vars: run
            .vars
            .iter()
            .map(|(k, v)| (k.clone(), v.to_json()))
            .collect(),
        checkpoints: run.checkpoints,
        metrics: run.metrics,
        limitations: run.limitations,
        receipts: run.receipts,
        inputs: run.inputs,
        initial,
    }
}

/// `set`/setup patch on an authored component (dotted or pointer path).
fn apply_component_set(
    scene: &mut SceneDoc,
    uid: &str,
    component: &str,
    path: &str,
    value: &Value,
) -> Result<(), String> {
    let idx = scene
        .entities
        .iter()
        .position(|e| e.uid == uid)
        .ok_or_else(|| format!("unknown entity {uid}"))?;
    let mut doc = Json::from_serialize(&scene.entities[idx]).map_err(|e| e.to_string())?;
    let tokens: Vec<String> = path
        .trim_start_matches('/')
        .split(['.', '/'])
        .filter(|t| !t.is_empty())
        .map(heph_format::pointer::escape_token)
        .collect();
    let root = if component == "transform" {
        "/transform".to_string()
    } else {
        format!("/components/{component}")
    };
    if heph_format::pointer::get(&doc, &root).is_none() {
        return Err(format!("{uid} has no component '{component}'"));
    }
    let ptr = format!("{root}/{}", tokens.join("/"));
    let op = heph_format::PatchOp::Add {
        path: ptr,
        value: Json::from_value(value),
    };
    doc = heph_format::apply_patch(&doc, &[op], &heph_format::PatchOptions::scene())
        .map_err(|e| e.to_string())?
        .doc;
    scene.entities[idx] = doc.deserialize().map_err(|e| e.to_string())?;
    Ok(())
}

fn pose_of(map: &BTreeMap<String, Value>) -> Option<([f64; 3], [f64; 4])> {
    let pos = arr::<3>(map.get("pos").or_else(|| map.get("position")))?;
    let rot = arr::<4>(map.get("rot").or_else(|| map.get("rotation"))).unwrap_or([0., 0., 0., 1.]);
    Some((pos, rot))
}

fn exec_step(run: &mut Run, step: &Step) -> (StepStatus, Option<String>, Option<Value>) {
    use StepStatus::*;
    let fail_issue = |i: Box<Issue>| (Failed, Some(i.message.clone()), None);
    match step {
        Step::Input {
            hold,
            press,
            key,
            mouse,
            touch,
            ticks,
            ..
        } => {
            let mut unknown = vec![];
            for (name, v) in hold.iter().flatten() {
                if !run.apply_action(name, input_value(v), true) {
                    unknown.push(name.clone());
                }
            }
            for (name, v) in press.iter().flatten() {
                let on = v
                    .as_bool()
                    .unwrap_or_else(|| v.as_f64().is_some_and(|x| x > 0.5));
                if !run.apply_action(name, f32::from(u8::from(on)), false) {
                    unknown.push(name.clone());
                }
            }
            if key.is_some() || mouse.is_some() || touch.is_some() {
                run.limitations.push("raw key/mouse/touch input is resolved by the host binding layer; ignored by the headless runner".into());
            }
            if let Err(i) = run.run_ticks(*ticks) {
                return fail_issue(i);
            }
            if unknown.is_empty() {
                (Passed, None, None)
            } else {
                let msg = format!("unknown action(s) {unknown:?} have no input slot");
                run.issues.push(mk_issue(
                    ErrorCode::ContractUnknownAction,
                    IssueSeverity::Warning,
                    "spec.actions",
                    msg.clone(),
                    None,
                ));
                (Passed, Some(msg), None)
            }
        }
        Step::Press { actions, .. } | Step::Release { actions, .. } => {
            let on = matches!(step, Step::Press { .. });
            let unknown: Vec<_> = actions
                .iter()
                .flatten()
                .filter(|a| !run.apply_action(a, f32::from(u8::from(on)), true))
                .cloned()
                .collect();
            if unknown.is_empty() {
                (Passed, None, None)
            } else {
                (Passed, Some(format!("unknown action(s) {unknown:?}")), None)
            }
        }
        Step::Wait { ticks, .. } => match run.run_ticks(*ticks) {
            Ok(()) => (Passed, None, None),
            Err(i) => fail_issue(i),
        },
        Step::WaitUntil {
            expr,
            max_ticks,
            on_timeout,
            ..
        } => {
            let mut waited = 0;
            loop {
                match evaluate(expr, &*run) {
                    Ok(v) if v.truthy() => {
                        return (Passed, None, Some(json!({"waitedTicks": waited})));
                    }
                    Ok(_) => {}
                    Err(EvalError::Unresolved(n)) => {
                        return (
                            Inconclusive,
                            Some(format!(
                                "'{expr}': '{n}' is not observable without a script host"
                            )),
                            None,
                        );
                    }
                    Err(e) => return (Failed, Some(format!("HEPH-PLAY-EXPR: {e}")), None),
                }
                if waited >= *max_ticks {
                    let msg = format!("'{expr}' still false after {max_ticks} ticks");
                    return if matches!(on_timeout, Some(heph_schema::StepOnTimeout::Continue)) {
                        (
                            Passed,
                            Some(format!("timeout ignored (onTimeout=continue): {msg}")),
                            None,
                        )
                    } else {
                        (Failed, Some(msg), None)
                    };
                }
                if let Err(i) = run.tick() {
                    return fail_issue(i);
                }
                waited += 1;
            }
        }
        Step::Assert { expect, .. } => match run.check_expect(expect) {
            Outcome::Pass(actual) => (Passed, None, actual),
            Outcome::Fail {
                msg,
                expected,
                actual,
            } => (
                Failed,
                Some(msg),
                Some(json!({"expected": expected, "actual": actual})),
            ),
            Outcome::Inconclusive(m) => (Inconclusive, Some(m), None),
        },
        Step::Set {
            uid,
            component,
            path,
            value,
            ..
        } => {
            if run.world.tick() != 0 {
                return (
                    Inconclusive,
                    Some(
                        "set after tick 0 needs kernel structural commands (not in simContract 1)"
                            .into(),
                    ),
                    None,
                );
            }
            if let Err(e) = apply_component_set(&mut run.authored, uid, component, path, value) {
                return (Failed, Some(e), None);
            }
            match Run::load_world(run.p, &run.authored) {
                Ok((w, _, _)) => {
                    run.world = w;
                    run.scene_json = Run::scene_to_json(&run.authored);
                    (
                        Passed,
                        Some("applied before the first tick; world reloaded".into()),
                        None,
                    )
                }
                Err(e) => (
                    Failed,
                    Some(format!("world rejected the change: {e}")),
                    None,
                ),
            }
        }
        Step::Teleport { uid, to, .. } => {
            let Some(b) = run.world.body(uid) else {
                return (Failed, Some(format!("unknown entity {uid}")), None);
            };
            let pose = Pose {
                position: (*to).into(),
                rotation: b.pose.rotation,
            };
            let id = b.id;
            let state = run.world.spatial().clone();
            match run.world.apply_spatial(state, &[(id, pose)], &[]) {
                Ok(()) => (Passed, None, None),
                Err(e) => (Failed, Some(e.to_string()), None),
            }
        }
        Step::Emit {
            event,
            payload,
            target,
            ..
        } => {
            let mut p = serde_json::Map::new();
            for (k, v) in payload.iter().flatten() {
                p.insert(k.clone(), v.clone());
            }
            if let Some(t) = target {
                p.insert("target".into(), json!(t));
            }
            let e = NamedEvent {
                tick: run.world.tick(),
                name: event.clone(),
                payload: Value::Object(p),
            };
            run.host.on_emit(&e);
            run.emitted_names.push(event.clone());
            run.events.push(e);
            (Passed, None, None)
        }
        Step::Drive {
            to,
            max_seconds,
            throttle,
            bot,
            ..
        } => drive(run, to, *max_seconds, *throttle, *bot),
        Step::Navigate { .. } => (
            Inconclusive,
            Some("navigate needs a baked navmesh (not in the MVP kernel)".into()),
            None,
        ),
        Step::Query { expr, save, .. } => match evaluate(expr, &*run) {
            Ok(v) => {
                let j = v.to_json();
                run.vars.insert(save.clone(), v);
                (Passed, None, Some(j))
            }
            Err(EvalError::Unresolved(n)) => (
                Inconclusive,
                Some(format!(
                    "'{expr}': '{n}' is not observable without a script host"
                )),
                None,
            ),
            Err(e) => (Failed, Some(format!("HEPH-PLAY-EXPR: {e}")), None),
        },
        Step::Capture { label, .. } => {
            run.limitations.push(format!(
                "capture '{label}': headless run records metadata only (no renderer)"
            ));
            (
                Skipped,
                Some("headless: no renderer".into()),
                Some(
                    json!({"label": label, "tick": run.world.tick(), "digest": hex(&run.world.digest())}),
                ),
            )
        }
        Step::Checkpoint { name, .. } => {
            run.snapshots.insert(name.clone(), run.world.snapshot());
            let cp = Checkpoint {
                name: name.clone(),
                tick: run.world.tick(),
                digest: hex(&run.world.digest()),
            };
            let d = serde_json::to_value(&cp).ok();
            run.checkpoints.push(cp);
            (Passed, None, d)
        }
        Step::XrPose {
            head,
            left_hand,
            right_hand,
            ticks,
            ..
        } => {
            let Some(x) = run.xr.as_mut() else {
                return (
                    Failed,
                    Some("xrPose in a project without XR (no xrRig / vr|ar|mr)".into()),
                    None,
                );
            };
            for (slot, value) in [(0usize, head), (1, left_hand), (2, right_hand)] {
                let Some(map) = value else { continue };
                // `tracked: false` drops the pose (tracking loss releases grabs).
                if map.get("tracked").and_then(Value::as_bool) == Some(false) {
                    x.tracked[slot] = false;
                    continue;
                }
                x.tracked[slot] = true;
                let Some(pose) = pose_of(map) else {
                    return (
                        Failed,
                        Some("xrPose entries need pos:[x,y,z] and optional rot:[x,y,z,w]".into()),
                        None,
                    );
                };
                if heph_xr::quantize_pose(pose.0, pose.1).is_err() {
                    return (
                        Failed,
                        Some("xrPose out of quantization range".into()),
                        None,
                    );
                }
                match slot {
                    0 => x.head = pose,
                    n => x.hands[n - 1] = pose,
                }
            }
            match run.run_ticks(ticks.unwrap_or(0)) {
                Ok(()) => (Passed, None, None),
                Err(i) => fail_issue(i),
            }
        }
        Step::Spawn { .. } | Step::Despawn { .. } => (
            Inconclusive,
            Some("spawn/despawn need kernel structural commands (not in simContract 1)".into()),
            None,
        ),
    }
}

/// Simple pursuit bot: steer toward the target entity until it is reached
/// (within 2.5 m or a trigger contact) or the time budget runs out.
fn drive(
    run: &mut Run,
    to: &str,
    max_seconds: f32,
    throttle: Option<f32>,
    _bot: Option<heph_schema::StepBot>,
) -> (StepStatus, Option<String>, Option<Value>) {
    use StepStatus::*;
    let Some(player) = run.player.clone() else {
        return (
            Failed,
            Some("drive needs a player (setup.spawn)".into()),
            None,
        );
    };
    let Some(target) = run.find_entity(to) else {
        return (Failed, Some(format!("drive target '{to}' not found")), None);
    };
    let (acc, brk, steer) = (
        run.axis_slot(&["accelerate", "throttle"], 0),
        run.axis_slot(&["brake"], 1),
        run.axis_slot(&["steer", "steering"], 2),
    );
    let saved = run.axes;
    let budget = (f64::from(max_seconds.max(0.)) * f64::from(run.hz)).ceil() as u64;
    let start_events = run.events.len();
    let mut result = (
        Failed,
        Some(format!("did not reach {to} within {max_seconds} s")),
        None,
    );
    for n in 0..=budget {
        let (Some(pb), Some(tb)) = (run.world.body(&player), run.world.body(&target)) else {
            break;
        };
        let delta = tb.pose.position - pb.pose.position;
        let flat = Vec3::new(delta[0].to_f32(), 0., delta[2].to_f32());
        let dist = flat.length().to_f32();
        let touched = run.events[start_events..].iter().any(|e| {
            e.name == "trigger.enter"
                && [&e.payload["a"], &e.payload["b"]]
                    .iter()
                    .any(|v| v.as_str() == Some(target.as_str()))
        });
        if dist <= 2.5 || touched {
            result = (Passed, None, Some(json!({"ticks": n, "distance": dist})));
            break;
        }
        if n == budget {
            break;
        }
        let dir = flat.normalized();
        let right = pb.pose.rotation.rotate(Vec3::axis(0));
        let fwd = pb.pose.rotation.rotate(-Vec3::axis(2));
        let side = dir.dot(right).to_f32();
        let mut s = (side * 2.).clamp(-1., 1.);
        if dir.dot(fwd).to_f32() < 0. {
            s = if side >= 0. { 1. } else { -1. };
        }
        run.axes[acc] = fix(throttle.unwrap_or(1.));
        run.axes[brk] = Fix32::ZERO;
        run.axes[steer] = fix(s);
        if let Err(i) = run.tick() {
            result = (Failed, Some(i.message.clone()), None);
            break;
        }
    }
    run.axes = saved;
    result
}

fn final_assert(run: &Run, a: &Assert) -> AssertReport {
    let mut out = Outcome::Pass(None);
    if let Some(src) = &a.expr {
        out = out.and(run.check_expr(src, run));
    }
    if let Some(c) = &a.console {
        let n = 0u64;
        let bad = c.count.is_some_and(|x| x != n) || c.max.is_some_and(|m| n > m);
        out = out.and(if bad {
            Outcome::Fail {
                msg: "console count mismatch".into(),
                expected: c.count.map(|x| json!(x)),
                actual: Some(json!(n)),
            }
        } else {
            Outcome::Pass(Some(json!(n)))
        });
    }
    if a.audio.is_some() {
        out = out.and(Outcome::Inconclusive(
            "audio assertions need an audio backend".into(),
        ));
    }
    if let Some(f) = &a.feel {
        out = out.and(match run.metrics.get(&f.metric) {
            None => {
                Outcome::Inconclusive(format!("metric '{}' not measured in this run", f.metric))
            }
            Some(&v) => {
                let t = f64::from(f.value);
                let tol = f64::from(f.tolerance.unwrap_or(0.));
                use heph_schema::AssertFeelOp::*;
                let ok = match f.op {
                    Lt => v < t,
                    Le => v <= t + tol,
                    Gt => v > t,
                    Ge => v + tol >= t,
                    Eq => (v - t).abs() <= tol,
                    Ne => (v - t).abs() > tol,
                    Approx => (v - t).abs() <= tol.max(t.abs() * 0.05),
                };
                if ok {
                    Outcome::Pass(Some(json!(v)))
                } else {
                    Outcome::Fail {
                        msg: format!("{} = {v:.3} violates {:?} {t}", f.metric, f.op),
                        expected: Some(json!(t)),
                        actual: Some(json!(v)),
                    }
                }
            }
        });
    }
    let warning = a.severity == Some(AssertSeverity::Warning);
    let (status, expected, actual, message) = match out {
        Outcome::Pass(actual) => (AssertStatus::Passed, None, actual, a.message.clone()),
        Outcome::Fail {
            msg,
            expected,
            actual,
        } => (
            if warning {
                AssertStatus::Warning
            } else {
                AssertStatus::Failed
            },
            expected,
            actual,
            Some(
                a.message
                    .clone()
                    .map_or(msg.clone(), |m| format!("{m}: {msg}")),
            ),
        ),
        Outcome::Inconclusive(m) => (AssertStatus::Inconclusive, None, None, Some(m)),
    };
    AssertReport {
        id: a.id.clone(),
        status,
        expected,
        actual,
        message,
    }
}
