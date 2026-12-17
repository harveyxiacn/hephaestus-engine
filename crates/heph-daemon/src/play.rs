use super::*;
use heph_math::{DF32, Fix32, Vec3};
use heph_schema::XRInputFrame;
use heph_sim::{Event, InputFrame, World};
use heph_verify::{ActionKind, ActionMap};

#[derive(Clone)]
struct State {
    world: World,
    pending: Option<XRInputFrame>,
    latest: Option<XRInputFrame>,
    events: Vec<Value>,
    digests: Vec<Value>,
}
pub(crate) struct Play {
    pub path: String,
    state: State,
    snapshots: BTreeMap<String, State>,
    pub paused: bool,
    actions: ActionMap,
    pub credit: f64,
}

fn pose(v: &Value) -> Result<heph_schema::QPose> {
    Ok(heph_xr::quantize_pose(
        serde_json::from_value(v["pos"].clone())?,
        serde_json::from_value(v["rot"].clone())?,
    )?)
}
// @heph/api sends metres and unit quaternions, while native callers send xrf/1.
fn bridge_frame(v: &Value) -> Result<XRInputFrame> {
    let seq = v["tick"].as_str().map(str::parse).transpose()?.unwrap_or(0);
    let mut frame = XRInputFrame {
        seq,
        tracking: 3,
        head: Some(pose(&v["head"])?),
        ..Default::default()
    };
    let caps = [
        "6dof",
        "controllers",
        "hands",
        "eyeGaze",
        "passthrough",
        "planes",
        "mesh",
        "anchors",
        "hitTest",
        "depth",
        "lightEstimation",
        "domOverlay",
        "haptics",
    ];
    for cap in v["session"]["grantedCaps"].as_array().into_iter().flatten() {
        let bit = caps
            .iter()
            .position(|c| cap == *c)
            .context("unknown capability")?;
        frame.granted_caps |= 1 << bit;
    }
    let quantize = |x: f64| -> Result<i16> {
        ensure!((-1.0..=1.0).contains(&x), "invalid XR axis");
        Ok((x * 32767.).round_ties_even() as i16)
    };
    for h in v["hands"].as_array().context("missing hands")? {
        let hand = match required(h, "handedness")? {
            "left" => 0,
            "right" => 1,
            _ => bail!("unknown handedness"),
        };
        let sample = &mut frame.hands[hand];
        sample.source = heph_schema::XrSourceKind::Controller;
        sample.grip = Some(pose(&h["grip"])?);
        sample.aim = Some(pose(&h["aim"])?);
        sample.buttons = serde_json::from_value(h["buttons"].clone())?;
        for (dst, x) in sample.axes.iter_mut().zip([
            &h["trigger"],
            &h["squeeze"],
            &h["thumbstick"][0],
            &h["thumbstick"][1],
            &h["pinch"],
        ]) {
            *dst = quantize(x.as_f64().unwrap_or(0.))?;
        }
    }
    if let Some(g) = v.get("gaze") {
        let origin = heph_xr::quantize_pose(
            serde_json::from_value(g["origin"].clone())?,
            [0., 0., 0., 1.],
        )?
        .p;
        let [x, y, z]: [f64; 3] = serde_json::from_value(g["dir"].clone())?;
        frame.gaze = Some(heph_schema::QRay {
            origin,
            dir: [quantize(x)?, quantize(y)?, quantize(z)?],
        });
    }
    Ok(frame)
}
fn xr(v: &Value) -> Result<XRInputFrame> {
    ensure!(v.is_object(), "expected XRInputFrame");
    if v["session"].is_object() {
        return bridge_frame(v);
    }
    let mut base = json!(XRInputFrame::default());
    for (key, item) in v.as_object().unwrap() {
        ensure!(base.get(key).is_some(), "unknown XR field {key}");
        base[key] = item.clone();
    }
    if v["head"]["pos"].is_array() {
        base["head"] = json!(heph_xr::quantize_pose(
            serde_json::from_value(v["head"]["pos"].clone())?,
            serde_json::from_value(v["head"]["rot"].clone())?
        )?);
    }
    let f: XRInputFrame = serde_json::from_value(base)?;
    for p in f.head.iter().chain(
        f.hands
            .iter()
            .flat_map(|h| h.grip.iter().chain(h.aim.iter())),
    ) {
        ensure!(p.q.idx < 4, "invalid quaternion index");
    }
    Ok(f)
}
fn axis(v: &Value) -> Result<Fix32> {
    let n = v.as_f64().context("numeric axis expected")?;
    ensure!((-1.0..=1.0).contains(&n), "axis outside [-1,1]");
    Ok(Fix32((n * 4294967296.).round() as i64))
}
fn input(map: &ActionMap, v: &Value, f: &mut InputFrame) -> Result<()> {
    if v.is_null() {
        return Ok(());
    }
    for (name, val) in v.as_object().context("expected input object")? {
        match name.as_str() {
            "actions" if val.is_u64() => f.actions = val.as_u64().unwrap(),
            "actions" if val.is_array() => {
                for id in val.as_array().unwrap() {
                    named(map, id.as_str().context("action name")?, &json!(true), f)?
                }
            }
            "actions" | "hold" | "axes" if val.is_object() => {
                for (k, n) in val.as_object().unwrap() {
                    named(map, k, n, f)?
                }
            }
            "axes" => {
                let axes = val.as_array().context("axes array")?;
                ensure!(axes.len() <= 8, "too many axes");
                for (dst, n) in f.axes.iter_mut().zip(axes) {
                    *dst = axis(n)?
                }
            }
            "xr" => f.xr = Some(xr(val)?),
            "tick" => ensure!(val.as_u64() == Some(f.tick), "wrong input tick"),
            _ => named(map, name, val, f)?,
        }
    }
    Ok(())
}
fn named(map: &ActionMap, k: &str, v: &Value, f: &mut InputFrame) -> Result<()> {
    let (i, kind) = map.slot(k).with_context(|| format!("unknown action {k}"))?;
    let v = v.get("value").unwrap_or(v);
    match kind {
        ActionKind::Axis => *f.axes.get_mut(i).context("axis slot overflow")? = axis(v)?,
        ActionKind::Button => {
            ensure!(i < 64, "button slot overflow");
            if v.as_bool()
                .or_else(|| v.as_f64().map(|x| x != 0.))
                .context("expected button")?
            {
                f.actions |= 1 << i
            } else {
                f.actions &= !(1 << i)
            }
        }
    }
    Ok(())
}
impl Play {
    pub fn new(p: &LoadedProject, path: String) -> Result<Self> {
        let world = heph_verify::load_world(p, p.scenes.get(&path).context("missing scene")?)
            .map_err(anyhow::Error::msg)?;
        Ok(Self {
            path,
            paused: true,
            credit: 0.,
            actions: p.actions.clone(),
            state: State {
                world,
                pending: None,
                latest: None,
                events: vec![],
                digests: vec![],
            },
            snapshots: BTreeMap::new(),
        })
    }
    pub fn tick(&self) -> u64 {
        self.state.world.tick()
    }
    pub fn digest(&self) -> String {
        hex(&self.state.world.digest())
    }
    pub fn entities(&self, full: Option<bool>) -> Vec<Value> {
        let w = &self.state.world;
        w.scene()
            .entities
            .iter()
            .zip(w.bodies())
            .map(|(e, b)| {
                let r = b.pose.rotation;
                let rot = [
                    r.xyz[0].to_f32(),
                    r.xyz[1].to_f32(),
                    r.xyz[2].to_f32(),
                    r.w.to_f32(),
                ];
                let mut item = json!({
                    "uid":e.uid,"parent":e.parent,"pos":b.pose.position.to_array(),
                    "rot":rot,"scale":e.transform.scale
                });
                if let Some(full) = full {
                    let doc = json!(e);
                    item["name"] = doc["name"].clone();
                    item["tags"] = doc.get("tags").cloned().unwrap_or(json!([]));
                    item["active"] = doc.get("active").cloned().unwrap_or(json!(true));
                    item["layer"] = doc["layer"].clone();
                    item["components"] = if full {
                        doc["components"].clone()
                    } else {
                        let names = doc["components"]
                            .as_object()
                            .map(|m| m.keys().collect::<Vec<_>>())
                            .unwrap_or_default();
                        json!(names)
                    };
                }
                item
            })
            .collect()
    }
    fn contacts(&self) -> Vec<Value> {
        let w = &self.state.world;
        w.contacts()
            .iter()
            .map(|c| {
                json!({
                    "a":w.ids().uid(c.a),"b":w.ids().uid(c.b),"normal":c.normal.to_array(),
                    "depth":c.depth.to_f32(),"impulse":c.impulse.to_f32(),"trigger":c.trigger
                })
            })
            .collect()
    }
    pub fn advance(&mut self, a: &Value, n: u64) -> Result<Vec<Value>> {
        ensure!((1..=10000).contains(&n), "ticks must be 1..10000");
        let mut base = InputFrame::new(self.tick());
        input(&self.actions, &a["input"], &mut base)?;
        if a["hold"].is_object() {
            input(&self.actions, &a["hold"], &mut base)?
        }
        if !a["xr"].is_null() {
            base.xr = Some(xr(&a["xr"])?)
        }
        let mut world = self.state.world.clone();
        let mut events = vec![];
        let mut digests = vec![];
        let mut latest = self.state.latest.clone();
        for i in 0..n {
            let mut f = if i > 0 && a["hold"] == false {
                InputFrame::default()
            } else {
                base.clone()
            };
            f.tick = world.tick();
            if i == 0 && self.state.pending.is_some() {
                f.xr = self.state.pending.clone()
            }
            if let Some(frame) = &f.xr {
                latest = Some(frame.clone())
            }
            world.step(f)?;
            let tick = world.tick();
            for (seq, e) in world.events().iter().enumerate() {
                let (kind, src, dst) = match *e {
                    Event::TriggerEnter(x, y) => ("trigger.enter", world.ids().uid(x), y),
                    Event::TriggerExit(x, y) => ("trigger.exit", world.ids().uid(x), y),
                    Event::Grab(_, y) => ("xr.grab.start", None, y),
                    Event::Release(_, y) => ("xr.grab.end", None, y),
                    Event::Select(_, y) => ("xr.select", None, y),
                };
                events.push(json!({"tick":tick,"seq":seq,"type":kind,"source":src,"target":world.ids().uid(dst),"data":e}));
            }
            digests.push(json!({"tick":tick,"digest":hex(&world.digest())}));
        }
        self.state.world = world;
        self.state.pending = None;
        self.state.latest = latest;
        self.state.events.extend(events.iter().cloned());
        self.state.digests.extend(digests);
        for log in [&mut self.state.events, &mut self.state.digests] {
            log.drain(..log.len().saturating_sub(10000));
        }
        Ok(events)
    }
    pub fn run(&mut self, name: &str, a: &Value) -> Result<Value> {
        let mut out = match name {
            "play.step" => {
                let n = number(a, "ticks", 1)?;
                let events = self.advance(a, n)?;
                self.paused = true;
                json!({"stepped":n,"poses":self.entities(None),"contacts":self.contacts(),"events":events})
            }
            "play.snapshot" => {
                ensure!(self.snapshots.len() < 64, "snapshot limit");
                let id = random_id("snap");
                self.snapshots.insert(id.clone(), self.state.clone());
                json!({"snapshotId":id,"label":a["label"]})
            }
            "play.restore" => {
                self.state = self
                    .snapshots
                    .get(required(a, "snapshotId")?)
                    .context("unknown snapshot")?
                    .clone();
                self.paused = true;
                json!({"entities":self.state.world.bodies().len()})
            }
            "play.raycast" => self.raycast(a)?,
            "xr.pose.inject" => {
                ensure!(
                    a.get("mode").is_none_or(|v| v == "inject"),
                    "expected inject"
                );
                let f = xr(&a["frame"])?;
                let seq = f.seq;
                self.state.pending = Some(f);
                json!({"inputSeq":seq,"scheduledFrames":1,"appliedFrames":0})
            }
            "xr.pose" => {
                json!({"active":self.state.latest.is_some(),"items":self.state.latest.iter().collect::<Vec<_>>()})
            }
            "time" => {
                if let Some(v) = a.get("paused") {
                    self.paused = v.as_bool().context("expected boolean")?
                }
                json!({"paused":self.paused,"timeScale":1})
            }
            "entities" => page(self.entities(Some(a["detail"] == "full")), a)?,
            "events" => page(self.state.events.clone(), a)?,
            "digests" => {
                let mut result = page(self.state.digests.clone(), a)?;
                result["current"] = json!({"tick":self.tick(),"digest":self.digest()});
                result
            }
            "world/contacts" => page(self.contacts(), a)?,
            _ => bail!("unknown command {name}"),
        };
        out["tick"] = json!(self.tick());
        out["digest"] = json!(self.digest());
        Ok(out)
    }
    fn raycast(&self, a: &Value) -> Result<Value> {
        let rays = if let Some(r) = a.get("rays") {
            r.as_array().context("rays array")?.as_slice()
        } else {
            std::slice::from_ref(a)
        };
        ensure!(rays.len() <= 256, "too many rays");
        let mut hits = vec![];
        let w = &self.state.world;
        for ray in rays {
            let vector = |v: &Value| -> Result<Vec3> {
                let [x, y, z]: [f32; 3] = serde_json::from_value(v.clone())?;
                ensure!(
                    [x, y, z].iter().all(|x| x.is_finite()),
                    "invalid coordinate"
                );
                Ok(Vec3::new(x, y, z))
            };
            let from = vector(ray.get("from").unwrap_or(&ray["origin"]))?;
            let dir = vector(&ray["dir"])?;
            let max = ray["maxToi"].as_f64().unwrap_or(100.) as f32;
            ensure!(
                dir != Vec3::ZERO && max.is_finite() && max >= 0.,
                "invalid ray"
            );
            let hit = w.raycast(from, dir, DF32::from_f32(max));
            hits.push(hit.into_iter().map(|h|json!({"entity":w.ids().uid(h.id),"toi":h.distance.to_f32(),"point":h.point.to_array()})).collect::<Vec<_>>());
        }
        Ok(json!({"hits":hits}))
    }
}
