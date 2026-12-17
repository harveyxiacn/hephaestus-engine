//! Replay determinism: compare two runs, re-run a recording, compare with a
//! stored baseline, and locate the first divergent tick, system and field.
use crate::project::LoadedProject;
use crate::runner::{SpecReport, TickDigest, sim_inputs};
use heph_format::{hex, unhex};
use heph_schema::SceneDoc;
use heph_sim::{InputFrame, Receipt, World, compare_replays};
use serde::{Deserialize, Serialize};

/// First field that differs between two worlds (raw IEEE-754 bits).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldDiff {
    pub uid: String,
    pub field: String,
    pub left_bits: Vec<u32>,
    pub right_bits: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayVerdict {
    pub identical: bool,
    pub ticks_compared: usize,
    /// First divergent tick (`None` when identical).
    pub tick: Option<u64>,
    /// `initial`, `length`, `tick`, `chain` or a kernel system name (`input`, `physics`, …).
    pub system: Option<String>,
    pub field: Option<FieldDiff>,
}
impl ReplayVerdict {
    fn from(left: [u8; 32], a: &[Receipt], right: [u8; 32], b: &[Receipt]) -> Self {
        let d = compare_replays(left, a, right, b);
        Self {
            identical: d.is_none(),
            ticks_compared: a.len().min(b.len()),
            tick: d.as_ref().map(|d| d.tick),
            system: d.map(|d| d.system.to_string()),
            field: None,
        }
    }
}

/// Compare the full per-tick digest streams of two runs (not just headers).
pub fn compare_runs(a: &SpecReport, b: &SpecReport) -> ReplayVerdict {
    ReplayVerdict::from(a.initial, &a.receipts, b.initial, &b.receipts)
}

/// Stored digest baseline (`heph.baseline/1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Baseline {
    pub format: String,
    pub spec: String,
    pub initial: String,
    pub ticks: Vec<TickDigest>,
}
impl Baseline {
    pub fn from_report(r: &SpecReport) -> Self {
        Self {
            format: "heph.baseline/1".into(),
            spec: r.name.clone(),
            initial: r.initial_digest.clone(),
            ticks: r.digests.clone(),
        }
    }
    pub fn to_canonical_string(&self) -> String {
        heph_format::to_canonical_string(self).unwrap_or_default()
    }
    pub fn parse(text: &str) -> Result<Self, heph_format::FormatError> {
        heph_format::from_str(text)
    }
    fn receipts(&self) -> Option<([u8; 32], Vec<Receipt>)> {
        let initial = unhex::<32>(&self.initial)?;
        let receipts = self
            .ticks
            .iter()
            .map(|t| {
                Some(Receipt {
                    tick: t.tick,
                    digest: unhex::<32>(&t.digest)?,
                    systems: t
                        .systems
                        .iter()
                        .map(|s| unhex::<32>(s))
                        .collect::<Option<Vec<_>>>()?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some((initial, receipts))
    }
}
/// Compare a run with a baseline; a malformed baseline diverges at `initial`.
pub fn compare_baseline(report: &SpecReport, baseline: &Baseline) -> ReplayVerdict {
    match baseline.receipts() {
        Some((initial, receipts)) => {
            ReplayVerdict::from(report.initial, &report.receipts, initial, &receipts)
        }
        None => ReplayVerdict {
            identical: false,
            ticks_compared: 0,
            tick: Some(0),
            system: Some("initial".into()),
            field: None,
        },
    }
}

/// Fresh world for a scene, with the same loading rules as the spec runner.
pub fn load_world(p: &LoadedProject, scene: &SceneDoc) -> Result<World, String> {
    let (manifest, s, _) = sim_inputs(p, scene)?;
    let mut w = World::from_project(&manifest, &s).map_err(|e| e.to_string())?;
    if scene.entities.iter().any(|e| e.components.xr_rig.is_some())
        || p.manifest.dimensions.iter().flatten().any(|m| {
            matches!(
                m,
                heph_schema::Mode::Vr | heph_schema::Mode::Ar | heph_schema::Mode::Mr
            )
        })
    {
        heph_spatial::register(&mut w);
    }
    Ok(w)
}

/// Feed recorded input frames into a fresh world.
pub fn replay_frames(
    world: &mut World,
    frames: &[InputFrame],
) -> Result<Vec<Receipt>, heph_sim::SimError> {
    frames.iter().map(|f| world.step(f.clone())).collect()
}

/// First differing body field between two worlds.
pub fn diff_worlds(a: &World, b: &World) -> Option<FieldDiff> {
    for (x, y) in a.bodies().iter().zip(b.bodies()) {
        let uid = a.ids().uid(x.id).unwrap_or_default().to_string();
        let fields: [(&str, Vec<u32>, Vec<u32>); 3] = [
            (
                "pose.position",
                x.pose.position.0.iter().map(|v| v.to_bits()).collect(),
                y.pose.position.0.iter().map(|v| v.to_bits()).collect(),
            ),
            (
                "pose.rotation",
                x.pose
                    .rotation
                    .xyz
                    .0
                    .iter()
                    .chain([&x.pose.rotation.w])
                    .map(|v| v.to_bits())
                    .collect(),
                y.pose
                    .rotation
                    .xyz
                    .0
                    .iter()
                    .chain([&y.pose.rotation.w])
                    .map(|v| v.to_bits())
                    .collect(),
            ),
            (
                "velocity",
                x.velocity.0.iter().map(|v| v.to_bits()).collect(),
                y.velocity.0.iter().map(|v| v.to_bits()).collect(),
            ),
        ];
        for (field, l, r) in fields {
            if l != r {
                return Some(FieldDiff {
                    uid,
                    field: field.into(),
                    left_bits: l,
                    right_bits: r,
                });
            }
        }
    }
    if a.bodies().len() != b.bodies().len() {
        return Some(FieldDiff {
            uid: String::new(),
            field: "bodies.len".into(),
            left_bits: vec![a.bodies().len() as u32],
            right_bits: vec![b.bodies().len() as u32],
        });
    }
    None
}

/// Re-run two recordings tick by tick on fresh worlds; report the first
/// divergent tick/system and the first differing body field after it.
pub fn locate_divergence(
    mut a: World,
    frames_a: &[InputFrame],
    mut b: World,
    frames_b: &[InputFrame],
) -> ReplayVerdict {
    let (ia, ib) = (a.initial_digest(), b.initial_digest());
    let mut ra = vec![];
    let mut rb = vec![];
    for (fa, fb) in frames_a.iter().zip(frames_b) {
        let (Ok(x), Ok(y)) = (a.step(fa.clone()), b.step(fb.clone())) else {
            break;
        };
        let differs = x != y;
        ra.push(x);
        rb.push(y);
        if differs {
            break;
        }
    }
    let mut v = ReplayVerdict::from(ia, &ra, ib, &rb);
    if !v.identical {
        v.field = diff_worlds(&a, &b);
    }
    if v.identical && frames_a.len() != frames_b.len() {
        v.identical = false;
        v.tick = Some(frames_a.len().min(frames_b.len()) as u64);
        v.system = Some("length".into());
    }
    v
}

/// Re-run a report's recording and verify every tick digest matches.
pub fn verify_recording(
    p: &LoadedProject,
    scene: &SceneDoc,
    report: &SpecReport,
) -> Result<ReplayVerdict, String> {
    let mut w = load_world(p, scene)?;
    let initial = w.initial_digest();
    let receipts = replay_frames(&mut w, &report.inputs).map_err(|e| e.to_string())?;
    Ok(ReplayVerdict::from(
        report.initial,
        &report.receipts,
        initial,
        &receipts,
    ))
}

/// Short header form used by HTTP (`Heph-Digest`): never use it for equality.
pub fn short_digest(d: &[u8; 32]) -> String {
    hex(&d[..8])
}
