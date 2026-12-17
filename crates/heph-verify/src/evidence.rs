//! Evidence bundles: construction from check/spec/replay results, BLAKE3
//! content ids, SHA-256 attachments and Ed25519 signatures. Any change to
//! the payload, an attachment or the signature is rejected on verification.
use crate::check::CheckReport;
use crate::replay::ReplayVerdict;
use crate::runner::{AssertStatus, SpecReport, StepStatus};
use ed25519_dalek::{Signature, Signer, Verifier};
pub use ed25519_dalek::{SigningKey, VerifyingKey};
use heph_format::{evidence_digest, evidence_ids, hex, unhex};
use heph_schema::{
    Evidence, EvidenceAttachmentsItem, EvidenceAttachmentsItemBackend, EvidenceAttachmentsItemRole,
    EvidenceEnvironment, EvidenceEnvironmentArch, EvidenceEnvironmentBackend, EvidenceKind,
    EvidenceResult, EvidenceResultAssertsItem, EvidenceResultAssertsItemStatus,
    EvidenceResultStatus, EvidenceResultStepsItem, EvidenceResultStepsItemStatus, EvidenceRevision,
    EvidenceSignature, Issue,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;

pub const VERIFIER_VERSION: &str = concat!("heph-verify/", env!("CARGO_PKG_VERSION"));

/// Raw attachment content before hashing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    /// `att_[A-Za-z0-9_]+`
    pub id: String,
    pub mime: String,
    pub role: EvidenceAttachmentsItemRole,
    pub label: Option<String>,
    pub tick: Option<i64>,
    pub bytes: Vec<u8>,
}

/// Binding of a bundle to a fixed revision and actor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceContext {
    pub seq: Option<u64>,
    pub tree_hash: String,
    pub actor: String,
    pub session: Option<String>,
    /// Host clock (RFC 3339); the verifier never reads the wall clock itself.
    pub created_at: String,
    pub claim_ids: Vec<String>,
    pub scope: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BundleInput {
    pub kind: EvidenceKind,
    pub tool: String,
    pub ctx: EvidenceContext,
    pub config: BTreeMap<String, Value>,
    pub result: EvidenceResult,
    pub metrics: Option<BTreeMap<String, Value>>,
    pub attachments: Vec<Attachment>,
    pub limitations: Vec<String>,
    pub parents: Vec<String>,
    pub pending_farm: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceError {
    /// id/hash do not match the canonical payload.
    Tampered(String),
    BadSignature(String),
    UnknownKey(String),
    Unsigned,
    Attachment(String),
}
impl std::fmt::Display for EvidenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvidenceError::Tampered(m) => write!(f, "evidence tampered: {m}"),
            EvidenceError::BadSignature(m) => write!(f, "bad signature: {m}"),
            EvidenceError::UnknownKey(k) => write!(f, "signature key {k} is not trusted"),
            EvidenceError::Unsigned => write!(f, "evidence is not signed"),
            EvidenceError::Attachment(m) => write!(f, "attachment mismatch: {m}"),
        }
    }
}
impl std::error::Error for EvidenceError {}

/// Headless host environment (`backend: none`; concrete details go to `config`).
pub fn environment() -> EvidenceEnvironment {
    let arch = match std::env::consts::ARCH {
        "aarch64" => EvidenceEnvironmentArch::Aarch64,
        "wasm32" => EvidenceEnvironmentArch::Wasm32,
        _ => EvidenceEnvironmentArch::X8664,
    };
    EvidenceEnvironment {
        os: std::env::consts::OS.into(),
        os_version: None,
        arch,
        cpu: None,
        cpu_cores: None,
        gpu: None,
        gpu_driver: None,
        backend: EvidenceEnvironmentBackend::None,
        networked: Some(false),
        extra: BTreeMap::new(),
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// Assemble a bundle with derived `id`/`hash` (unsigned).
pub fn build_evidence(input: BundleInput) -> Result<Evidence, heph_format::FormatError> {
    let attachments = input
        .attachments
        .iter()
        .map(|a| EvidenceAttachmentsItem {
            id: a.id.clone(),
            type_: a.mime.clone(),
            sha256: sha256_hex(&a.bytes),
            size: a.bytes.len() as u64,
            role: a.role,
            label: a.label.clone(),
            tick: a.tick,
            backend: Some(EvidenceAttachmentsItemBackend::None),
        })
        .collect();
    let mut ev = Evidence {
        id: String::new(),
        kind: input.kind,
        revision: EvidenceRevision {
            seq: input.ctx.seq,
            tree_hash: input.ctx.tree_hash,
        },
        scope: input.ctx.scope,
        claim_ids: input.ctx.claim_ids,
        tool: input.tool,
        session: input.ctx.session,
        actor: input.ctx.actor,
        created_at: input.ctx.created_at,
        config: input.config,
        environment: environment(),
        result: input.result,
        metrics: input.metrics,
        attachments,
        limitations: (!input.limitations.is_empty()).then_some(input.limitations),
        parents: (!input.parents.is_empty()).then_some(input.parents),
        pending_farm: input.pending_farm.then_some(true),
        verifier_version: VERIFIER_VERSION.into(),
        signature: None,
        hash: String::new(),
    };
    let (id, hash) = evidence_ids(&ev)?;
    ev.id = id;
    ev.hash = hash;
    Ok(ev)
}

/// `ed25519:<first 16 hex of the public key>`.
pub fn key_id(key: &VerifyingKey) -> String {
    format!("ed25519:{}", &hex(key.as_bytes())[..16])
}
/// Deterministic key from a 32-byte seed (the host owns real key material).
pub fn signing_key_from_seed(seed: [u8; 32]) -> SigningKey {
    SigningKey::from_bytes(&seed)
}

/// Sign the raw 32-byte digest. The signature is outside the hashed payload,
/// so signing never changes `id`/`hash`.
pub fn sign_evidence(ev: &mut Evidence, key: &SigningKey) -> Result<(), heph_format::FormatError> {
    let d = evidence_digest(ev)?;
    let sig = key.sign(&d);
    ev.signature = Some(EvidenceSignature {
        alg: Some("ed25519".into()),
        key_id: Some(key_id(&key.verifying_key())),
        sig: Some(hex(&sig.to_bytes())),
    });
    Ok(())
}

/// Verification summary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Verified {
    pub id: String,
    pub signed_by: Option<String>,
    pub attachments_checked: usize,
}

/// Verify content addressing, the signature (against trusted keys) and any
/// supplied attachment bytes. `require_signature` rejects unsigned bundles.
pub fn verify_evidence(
    ev: &Evidence,
    trusted: &[VerifyingKey],
    attachments: &BTreeMap<String, Vec<u8>>,
    require_signature: bool,
) -> Result<Verified, EvidenceError> {
    let d = evidence_digest(ev).map_err(|e| EvidenceError::Tampered(e.to_string()))?;
    let (id, hash) = (format!("ev_{}", hex(&d)), heph_format::blake3_tag(&d));
    if ev.id != id {
        return Err(EvidenceError::Tampered(format!(
            "id {} != payload digest {id}",
            ev.id
        )));
    }
    if ev.hash != hash {
        return Err(EvidenceError::Tampered(format!(
            "hash {} != {hash}",
            ev.hash
        )));
    }
    let signed_by = match &ev.signature {
        None if require_signature => return Err(EvidenceError::Unsigned),
        None => None,
        Some(s) => {
            if s.alg.as_deref() != Some("ed25519") {
                return Err(EvidenceError::BadSignature(format!(
                    "unsupported alg {:?}",
                    s.alg
                )));
            }
            let kid = s.key_id.clone().unwrap_or_default();
            let key = trusted
                .iter()
                .find(|k| key_id(k) == kid)
                .ok_or_else(|| EvidenceError::UnknownKey(kid.clone()))?;
            let bytes =
                s.sig.as_deref().and_then(unhex::<64>).ok_or_else(|| {
                    EvidenceError::BadSignature("sig must be 128 hex chars".into())
                })?;
            key.verify(&d, &Signature::from_bytes(&bytes))
                .map_err(|e| EvidenceError::BadSignature(e.to_string()))?;
            Some(kid)
        }
    };
    let mut checked = 0;
    for a in &ev.attachments {
        if let Some(bytes) = attachments.get(&a.id) {
            if bytes.len() as u64 != a.size || sha256_hex(bytes) != a.sha256 {
                return Err(EvidenceError::Attachment(format!(
                    "{} does not match its sha256/size",
                    a.id
                )));
            }
            checked += 1;
        }
    }
    Ok(Verified {
        id: ev.id.clone(),
        signed_by,
        attachments_checked: checked,
    })
}

fn issues_json(issues: &[Issue]) -> Option<Vec<Issue>> {
    (!issues.is_empty()).then(|| issues.to_vec())
}

/// `check.run` → bundle input.
pub fn check_bundle(report: &CheckReport, ctx: EvidenceContext, profile: &str) -> BundleInput {
    let status = if report.clean() {
        EvidenceResultStatus::Passed
    } else {
        EvidenceResultStatus::Failed
    };
    let log = serde_json::to_vec_pretty(report).unwrap_or_default();
    BundleInput {
        kind: EvidenceKind::CheckRun,
        tool: "check.run".into(),
        ctx,
        config: [
            ("profile".to_string(), json!(profile)),
            ("render".to_string(), json!("headless")),
        ]
        .into(),
        result: EvidenceResult {
            status,
            steps: None,
            asserts: None,
            issues: issues_json(&report.issues),
            extra: BTreeMap::new(),
        },
        metrics: Some(
            [
                ("errors".to_string(), json!(report.errors)),
                ("warnings".to_string(), json!(report.warnings)),
                ("rulesChecked".to_string(), json!(report.rules_checked)),
            ]
            .into(),
        ),
        attachments: vec![Attachment {
            id: "att_check_report".into(),
            mime: "application/json".into(),
            role: EvidenceAttachmentsItemRole::Log,
            label: Some("check report".into()),
            tick: None,
            bytes: log,
        }],
        limitations: vec![],
        parents: vec![],
        pending_farm: false,
    }
}

/// `test.run` → bundle input with the replay recording attached.
pub fn spec_bundle(
    report: &SpecReport,
    ctx: EvidenceContext,
    spec_path: &str,
    sim_contract: &str,
) -> BundleInput {
    let steps = report
        .steps
        .iter()
        .map(|s| EvidenceResultStepsItem {
            id: s.id.clone(),
            status: match s.status {
                StepStatus::Passed => EvidenceResultStepsItemStatus::Passed,
                StepStatus::Failed => EvidenceResultStepsItemStatus::Failed,
                StepStatus::Skipped | StepStatus::Inconclusive => {
                    EvidenceResultStepsItemStatus::Skipped
                }
            },
            ticks: Some(s.ticks as i64),
            detail: s.message.clone().map(Value::String),
            extra: [("action".to_string(), json!(s.action))].into(),
        })
        .collect();
    let asserts = report
        .asserts
        .iter()
        .map(|a| EvidenceResultAssertsItem {
            id: a.id.clone(),
            status: match a.status {
                AssertStatus::Passed => EvidenceResultAssertsItemStatus::Passed,
                AssertStatus::Failed => EvidenceResultAssertsItemStatus::Failed,
                AssertStatus::Warning | AssertStatus::Inconclusive => {
                    EvidenceResultAssertsItemStatus::Warning
                }
            },
            expected: a.expected.clone(),
            actual: a.actual.clone(),
            message: a.message.clone(),
            extra: BTreeMap::new(),
        })
        .collect();
    let replay = json!({
        "format": "heph.replay/1",
        "initial": report.initial_digest,
        "inputs": report.inputs,
        "digests": report.digests,
    });
    BundleInput {
        kind: EvidenceKind::SpecRun,
        tool: "test.run".into(),
        ctx,
        config: [
            ("spec".to_string(), json!(spec_path)),
            ("scene".to_string(), json!(report.scene)),
            ("simContract".to_string(), json!(sim_contract)),
            ("render".to_string(), json!("headless")),
            ("audio".to_string(), json!("null")),
            ("determinism".to_string(), json!("strict")),
        ]
        .into(),
        result: EvidenceResult {
            status: report.status,
            steps: Some(steps),
            asserts: Some(asserts),
            issues: issues_json(&report.issues),
            extra: BTreeMap::new(),
        },
        metrics: Some(
            [
                ("ticks".to_string(), json!(report.ticks)),
                ("finalDigest".to_string(), json!(report.final_digest)),
                ("initialDigest".to_string(), json!(report.initial_digest)),
            ]
            .into_iter()
            .chain(report.metrics.iter().map(|(k, v)| (k.clone(), json!(v))))
            .collect(),
        ),
        attachments: vec![Attachment {
            id: "att_replay".into(),
            mime: "application/x-heph-replay".into(),
            role: EvidenceAttachmentsItemRole::Replay,
            label: Some("inputs and per-tick digests".into()),
            tick: Some(report.ticks as i64),
            bytes: serde_json::to_vec(&replay).unwrap_or_default(),
        }],
        limitations: report.limitations.clone(),
        parents: vec![],
        pending_farm: false,
    }
}

/// Determinism verdict → bundle input.
pub fn determinism_bundle(
    verdict: &ReplayVerdict,
    ctx: EvidenceContext,
    spec_path: &str,
) -> BundleInput {
    BundleInput {
        kind: EvidenceKind::Determinism,
        tool: "replay.verify".into(),
        ctx,
        config: [
            ("spec".to_string(), json!(spec_path)),
            ("runs".to_string(), json!(2)),
        ]
        .into(),
        result: EvidenceResult {
            status: if verdict.identical {
                EvidenceResultStatus::Passed
            } else {
                EvidenceResultStatus::Failed
            },
            steps: None,
            asserts: None,
            issues: None,
            extra: [(
                "verdict".to_string(),
                serde_json::to_value(verdict).unwrap_or_default(),
            )]
            .into(),
        },
        metrics: Some([("ticksCompared".to_string(), json!(verdict.ticks_compared))].into()),
        attachments: vec![],
        limitations: vec![
            "same host and architecture only; cross-platform agreement stays pendingFarm".into(),
        ],
        parents: vec![],
        pending_farm: true,
    }
}
