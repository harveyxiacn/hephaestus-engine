//! The single-writer workspace.
use crate::clock::{Clock, SystemClock, rfc3339};
use crate::evidence::{EvidenceStore, append};
use crate::lease::{CHILDREN, Lease, LeaseTable, Scope, validate_ttl};
use crate::policy::{PolicyGate, Role, claim_type};
use crate::tree::{
    FileEntry, ObjectStore, Tree, TreeFilter, entry_for, normalize_path, scan, tree_hash,
    write_atomic,
};
use crate::{WorkspaceError, io_err};
use heph_format::{
    ConflictKind, Json, PatchOp, PatchOptions, apply_patch, blake3, blake3_tag, entity_target, hex,
    merge3, parse_pointer, pointer, revision_hash, zero_hash,
};
use heph_schema::{
    ErrorCode, Evidence, EvidenceKind, EvidenceResultStatus, HephSpec, Issue, IssueSeverity,
    Policy, ProjectManifest, Revision, RevisionChangedFilesItem, RevisionChangedFilesItemOp,
    RevisionClaimsItem, RevisionClaimsItemStatus, RevisionInverseOpsItem, RevisionKind,
    RevisionMergedFrom, RevisionOpsItem, SceneDoc,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// One requested change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum WriteOp {
    /// RFC 6902 patch of a JSON file; pointers may use UID tokens.
    Patch {
        path: String,
        ops: Vec<PatchOp>,
    },
    /// Whole-file write (JSON files are canonicalized).
    Put {
        path: String,
        content: String,
    },
    /// Base64-encoded binary asset, committed through the normal policy and lease checks.
    PutBinary {
        path: String,
        content: String,
    },
    Delete {
        path: String,
    },
}
impl WriteOp {
    pub fn path(&self) -> &str {
        match self {
            WriteOp::Patch { path, .. }
            | WriteOp::Put { path, .. }
            | WriteOp::PutBinary { path, .. }
            | WriteOp::Delete { path } => path,
        }
    }
}

/// A claim declared by a write (`type` uses the policy selector, e.g. `spec.passes`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaimRequest {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, Value>,
}

/// Command envelope of a write (agent protocol §2).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteRequest {
    pub actor: String,
    pub session: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_op_id: Option<String>,
    /// Expected base revision; `None` = current head, `0` = empty project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_revision: Option<u64>,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub claims: Vec<ClaimRequest>,
    pub ops: Vec<WriteOp>,
}

/// `revert {toSeq, paths?}` → one new `revert` revision restoring that state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevertRequest {
    pub actor: String,
    pub session: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_op_id: Option<String>,
    pub to_seq: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paths: Option<Vec<String>>,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WriteStatus {
    Applied,
    Unchanged,
    DryRun,
}

/// `WriteResult` (agent protocol §3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteResult {
    pub ok: bool,
    pub status: WriteStatus,
    /// New seq for `applied`, otherwise the unchanged head.
    pub revision: u64,
    pub revision_kind: RevisionKind,
    pub tree_hash: String,
    pub changed_files: Vec<RevisionChangedFilesItem>,
    pub merged: bool,
    pub merged_from: Option<RevisionMergedFrom>,
    pub tombstones: Vec<String>,
    pub claims: Vec<RevisionClaimsItem>,
    pub diagnostics: Vec<Issue>,
    pub inverse_ops: Vec<RevisionInverseOpsItem>,
    /// `true` when an idempotent retry returned the stored original result.
    pub replayed: bool,
}

/// Derived status of one claim on a revision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaimState {
    pub claim_id: String,
    pub status: RevisionClaimsItemStatus,
    pub evidence: Option<String>,
    pub inherited_from: Option<u64>,
}

/// Which policy requirements a revision satisfies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GateReport {
    pub seq: u64,
    pub required: Vec<String>,
    pub satisfied: Vec<(String, String)>,
    pub missing: Vec<String>,
}
impl GateReport {
    pub fn passed(&self) -> bool {
        self.missing.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryReport {
    pub initialized: bool,
    pub head: u64,
    pub truncated_lines: usize,
    pub quarantined: Vec<String>,
    pub rematerialized: Vec<String>,
    pub external_revision: Option<u64>,
    pub external_paths: Vec<String>,
}

/// Fault injection for crash-recovery tests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CrashPoint {
    #[default]
    None,
    /// Revision object published, index line not yet appended.
    BeforeIndex,
    /// Half of the index line written.
    TornIndex,
    /// Index committed, working tree not yet materialized.
    BeforeMaterialize,
}

#[derive(Clone)]
pub struct OpenOptions {
    pub clock: Arc<dyn Clock>,
    /// Actor recorded on `init`/`external` revisions.
    pub system_actor: String,
}
impl Default for OpenOptions {
    fn default() -> Self {
        Self {
            clock: Arc::new(SystemClock),
            system_actor: "system:workspace".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct IndexLine {
    seq: u64,
    hash: String,
    parent_hash: String,
    prev_index_hash: String,
    tree_hash: String,
    kind: RevisionKind,
    summary: String,
}

struct Plan {
    kind: RevisionKind,
    actor: String,
    session: Option<String>,
    client_op_id: Option<String>,
    request_hash: Option<String>,
    base_revision: Option<i64>,
    merged_from: Option<RevisionMergedFrom>,
    reverts_to: Option<i64>,
    intent: Option<String>,
    note: Option<String>,
    ops: Vec<RevisionOpsItem>,
    inverse_ops: Vec<RevisionInverseOpsItem>,
    changes: BTreeMap<String, Option<Vec<u8>>>,
    tombstones: Vec<String>,
    claims: Vec<RevisionClaimsItem>,
    diagnostics: Vec<Issue>,
    dry_run: bool,
}
impl Plan {
    fn system(
        kind: RevisionKind,
        actor: &str,
        changes: BTreeMap<String, Option<Vec<u8>>>,
        intent: &str,
    ) -> Self {
        Plan {
            kind,
            actor: actor.into(),
            session: None,
            client_op_id: None,
            request_hash: None,
            base_revision: None,
            merged_from: None,
            reverts_to: None,
            intent: Some(intent.into()),
            note: None,
            ops: vec![],
            inverse_ops: vec![],
            changes,
            tombstones: vec![],
            claims: vec![],
            diagnostics: vec![],
            dry_run: false,
        }
    }
}

/// The single writer of one project directory.
pub struct Workspace {
    root: PathBuf,
    heph: PathBuf,
    objects: ObjectStore,
    filter: TreeFilter,
    clock: Arc<dyn Clock>,
    system_actor: String,
    _lock: std::fs::File,
    revisions: Vec<Revision>,
    tree: Tree,
    index_hash: String,
    receipts: BTreeMap<(String, String), (String, u64)>,
    tombstones: BTreeSet<String>,
    leases: LeaseTable,
    policy: PolicyGate,
    evidence: EvidenceStore,
    recovery: RecoveryReport,
    crash: CrashPoint,
}

fn op_item(op: &str, args: Value) -> RevisionOpsItem {
    RevisionOpsItem {
        op: op.into(),
        args: Some(args),
        extra: BTreeMap::new(),
    }
}
fn inv_item(op: &str, args: Value) -> RevisionInverseOpsItem {
    RevisionInverseOpsItem {
        op: op.into(),
        args: Some(args),
        extra: BTreeMap::new(),
    }
}
fn issue(
    code: ErrorCode,
    severity: IssueSeverity,
    message: impl Into<String>,
    pointer: Option<String>,
) -> Issue {
    Issue {
        code: heph_format::code_str(&code),
        severity,
        message: message.into(),
        pointer,
        hint: None,
        docs: None,
        tick: None,
        extra: BTreeMap::new(),
    }
}
fn code_of(issue: &Issue) -> ErrorCode {
    serde_json::from_value(Value::String(issue.code.clone()))
        .unwrap_or(ErrorCode::ContractSchemaInvalid)
}
fn valid_session(s: &str) -> bool {
    s.len() == 12
        && s.starts_with("ses_")
        && s[4..]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn valid_op_id(s: &str) -> bool {
    s.strip_prefix("op_").is_some_and(|r| {
        (8..=64).contains(&r.len())
            && r.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    })
}
fn valid_claim_id(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 32
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_' || *c == b'-')
}
fn tree_from_json(j: &Json) -> Option<Tree> {
    j.deserialize().ok()
}

struct Ancestry(BTreeMap<String, BTreeMap<String, String>>);
impl Ancestry {
    fn ancestors(&self, path: &str, uid: &str) -> Vec<String> {
        let mut out = vec![uid.to_string()];
        let Some(parents) = self.0.get(path) else {
            return out;
        };
        let mut cur = uid.to_string();
        while let Some(p) = parents.get(&cur) {
            if out.contains(p) {
                break;
            }
            out.push(p.clone());
            cur = p.clone();
        }
        out
    }
}

/// Entity UIDs in a scene document.
fn scene_uids(doc: &Json) -> Vec<String> {
    doc.get("entities")
        .and_then(Json::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|e| e.uid().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Static rules enforced at write time (typed schema plus scene references).
pub(crate) fn validate_file(path: &str, bytes: &[u8]) -> Vec<Issue> {
    if !path.ends_with(".json") {
        return vec![];
    }
    let ptr = Some(path.to_string());
    let doc = match Json::parse_bytes(bytes) {
        Ok(d) => d,
        Err(e) => return vec![issue(e.code, IssueSeverity::Error, e.message, ptr)],
    };
    let typed = |r: Result<(), heph_format::FormatError>| -> Vec<Issue> {
        match r {
            Ok(()) => vec![],
            Err(e) => vec![issue(e.code, IssueSeverity::Error, e.message, ptr.clone())],
        }
    };
    if path == "heph.project.json" {
        return typed(doc.deserialize::<ProjectManifest>().map(drop));
    }
    if path == "heph.policy.json" {
        return typed(doc.deserialize::<Policy>().map(drop));
    }
    if path.ends_with(".hephspec.json") {
        return typed(doc.deserialize::<HephSpec>().map(drop));
    }
    if !path.ends_with(".scene.json") {
        return vec![];
    }
    let mut out = typed(doc.deserialize::<SceneDoc>().map(drop));
    if !out.is_empty() {
        return out;
    }
    let ents = doc
        .get("entities")
        .and_then(Json::as_array)
        .cloned()
        .unwrap_or_default();
    let mut seen = BTreeSet::new();
    let mut parents = BTreeMap::new();
    for e in &ents {
        let uid = e.uid().unwrap_or_default().to_string();
        if !seen.insert(uid.clone()) {
            out.push(issue(
                ErrorCode::ContractDuplicateUid,
                IssueSeverity::Error,
                format!("duplicate entity uid {uid}"),
                Some(format!("{path}#/entities/{uid}")),
            ));
        }
        if let Some(p) = e.get("parent").and_then(Json::as_str) {
            parents.insert(uid, p.to_string());
        }
    }
    for (uid, p) in &parents {
        if !seen.contains(p) {
            out.push(issue(
                ErrorCode::ContractMissingRef,
                IssueSeverity::Error,
                format!("entity {uid} references missing parent {p}"),
                Some(format!("{path}#/entities/{uid}/parent")),
            ));
            continue;
        }
        let mut cur = p.clone();
        let mut steps = 0;
        while let Some(next) = parents.get(&cur) {
            steps += 1;
            if next == uid || steps > parents.len() {
                out.push(issue(
                    ErrorCode::ContractCycle,
                    IssueSeverity::Error,
                    format!("parent chain of {uid} forms a cycle"),
                    Some(format!("{path}#/entities/{uid}/parent")),
                ));
                break;
            }
            cur = next.clone();
        }
    }
    out
}

impl Workspace {
    /// Open (initializing on first use) with the system clock.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, WorkspaceError> {
        Self::open_with(root, OpenOptions::default())
    }
    /// Open, verify the hash chain, truncate torn index lines, quarantine
    /// unpublished revisions, finish pending materialization and record any
    /// unexpected disk content as an `external` revision.
    pub fn open_with(root: impl AsRef<Path>, opts: OpenOptions) -> Result<Self, WorkspaceError> {
        let root = root.as_ref().to_path_buf();
        if !root.is_dir() {
            return Err(WorkspaceError::new(
                ErrorCode::IoNotFound,
                format!("project root {} is not a directory", root.display()),
            ));
        }
        let heph = root.join(".heph");
        for d in [
            "history",
            "objects",
            "snapshots",
            "work",
            "receipts",
            "evidence",
            "audit",
        ] {
            std::fs::create_dir_all(heph.join(d)).map_err(|e| io_err(&heph.join(d), e))?;
        }
        let lock_path = heph.join("work/writer.lock");
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|e| io_err(&lock_path, e))?;
        lock.try_lock().map_err(|_| {
            WorkspaceError::new(
                ErrorCode::IoLocked,
                "another writer holds .heph/work/writer.lock",
            )
        })?;
        let mut ws = Self {
            objects: ObjectStore::new(heph.join("objects")),
            filter: TreeFilter::load(&root),
            evidence: EvidenceStore::open(heph.join("evidence"))?,
            leases: std::fs::read_to_string(heph.join("leases.json"))
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_default(),
            root,
            heph,
            clock: opts.clock,
            system_actor: opts.system_actor,
            _lock: lock,
            revisions: vec![],
            tree: Tree::new(),
            index_hash: zero_hash(),
            receipts: BTreeMap::new(),
            tombstones: BTreeSet::new(),
            policy: PolicyGate::default(),
            recovery: RecoveryReport::default(),
            crash: CrashPoint::None,
        };
        ws.recover()?;
        Ok(ws)
    }

    fn recover(&mut self) -> Result<(), WorkspaceError> {
        let index_path = self.heph.join("history/changes.jsonl");
        let bytes = std::fs::read(&index_path).unwrap_or_default();
        let mut offset = 0usize;
        let mut prev_index = zero_hash();
        let mut parent_hash = zero_hash();
        let mut revisions: Vec<Revision> = vec![];
        let mut tree = Tree::new();
        while offset < bytes.len() {
            let Some(nl) = bytes[offset..].iter().position(|&b| b == b'\n') else {
                break;
            };
            let line = &bytes[offset..offset + nl];
            let Some((rev, t)) =
                self.check_line(line, revisions.len() as u64 + 1, &prev_index, &parent_hash)
            else {
                break;
            };
            prev_index = blake3_tag(&blake3(line));
            parent_hash = rev.revision_hash.clone().unwrap_or_default();
            revisions.push(rev);
            tree = t;
            offset += nl + 1;
        }
        if offset < bytes.len() {
            let rest = &bytes[offset..];
            self.recovery.truncated_lines = rest
                .split(|&b| b == b'\n')
                .filter(|l| !l.is_empty())
                .count();
            let f = std::fs::OpenOptions::new()
                .write(true)
                .open(&index_path)
                .map_err(|e| io_err(&index_path, e))?;
            f.set_len(offset as u64)
                .map_err(|e| io_err(&index_path, e))?;
            f.sync_all().map_err(|e| io_err(&index_path, e))?;
        }
        // Quarantine revision objects that never reached the index.
        let head = revisions.len() as u64;
        if let Ok(entries) = std::fs::read_dir(self.heph.join("history")) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                let seq = name
                    .strip_prefix("rev-")
                    .and_then(|s| s.strip_suffix(".json"))
                    .and_then(|s| s.parse::<u64>().ok());
                let stray_tmp = name.starts_with("rev-") && name.contains("tmp-");
                if seq.is_some_and(|s| s > head) || stray_tmp {
                    let q = self.heph.join("quarantine");
                    std::fs::create_dir_all(&q).map_err(|err| io_err(&q, err))?;
                    let dest = q.join(format!("{}-{name}", self.clock.now_ms()));
                    std::fs::rename(e.path(), &dest).map_err(|err| io_err(&dest, err))?;
                    self.recovery.quarantined.push(name);
                }
            }
        }
        self.index_hash = prev_index;
        self.tree = tree;
        for rev in &revisions {
            if let (Some(s), Some(op), Some(h)) =
                (&rev.session, &rev.client_op_id, &rev.request_hash)
            {
                self.receipts
                    .insert((s.clone(), op.clone()), (h.clone(), rev.seq));
            }
            self.tombstones
                .extend(rev.tombstones.iter().flatten().cloned());
        }
        self.revisions = revisions;
        self.reload_policy();
        if self.revisions.is_empty() {
            let files = scan(&self.root, &self.filter)?;
            let changes = files.into_iter().map(|(p, b)| (p, Some(b))).collect();
            let plan = Plan::system(
                RevisionKind::Init,
                &self.system_actor.clone(),
                changes,
                "initialize workspace",
            );
            self.finalize(plan, true)?;
            self.recovery.initialized = true;
        } else {
            self.reconcile_disk()?;
        }
        self.recovery.head = self.head_seq();
        Ok(())
    }

    /// Validate one index line and its revision, snapshot and objects.
    fn check_line(
        &self,
        line: &[u8],
        seq: u64,
        prev_index: &str,
        parent_hash: &str,
    ) -> Option<(Revision, Tree)> {
        let entry: IndexLine = serde_json::from_slice(line).ok()?;
        if entry.seq != seq
            || entry.prev_index_hash != prev_index
            || entry.parent_hash != parent_hash
        {
            return None;
        }
        let text = std::fs::read_to_string(self.rev_path(seq)).ok()?;
        let rev: Revision = heph_format::from_str(&text).ok()?;
        let h = revision_hash(&rev).ok()?;
        if rev.seq != seq
            || rev.revision_hash.as_deref() != Some(h.as_str())
            || h != entry.hash
            || rev.parent_hash != parent_hash
            || rev.tree_hash != entry.tree_hash
        {
            return None;
        }
        let tree = self.load_snapshot(&rev.tree_hash).ok()?;
        if tree_hash(&tree) != rev.tree_hash
            || !tree.values().all(|e| self.objects.contains(&e.hash))
        {
            return None;
        }
        Some((rev, tree))
    }

    fn reconcile_disk(&mut self) -> Result<(), WorkspaceError> {
        let disk = scan(&self.root, &self.filter)?;
        let head = self.head().clone();
        let parent_tree = match head.parent {
            Some(p) if p > 0 => self.tree_at(p as u64)?,
            _ => Tree::new(),
        };
        let changed_by_head: BTreeSet<&str> =
            head.changed_files.iter().map(|c| c.path.as_str()).collect();
        let paths: BTreeSet<String> = disk.keys().chain(self.tree.keys()).cloned().collect();
        let mut external = BTreeMap::new();
        for path in paths {
            let d = disk.get(&path).map(|b| entry_for(b).hash);
            let h = self.tree.get(&path).map(|e| e.hash.clone());
            if d == h {
                continue;
            }
            let pending = changed_by_head.contains(path.as_str())
                && d == parent_tree.get(&path).map(|e| e.hash.clone());
            if pending {
                self.materialize_one(&path, h.as_deref())?;
                self.recovery.rematerialized.push(path);
            } else {
                let content = disk.get(&path).cloned();
                external.insert(path, content);
            }
        }
        if !external.is_empty() {
            self.recovery.external_paths = external.keys().cloned().collect();
            let plan = Plan::system(
                RevisionKind::External,
                &self.system_actor.clone(),
                external,
                "record changes made outside the protocol",
            );
            let r = self.finalize(plan, false)?;
            self.recovery.external_revision = Some(r.revision);
        }
        Ok(())
    }

    fn materialize_one(&self, path: &str, hash: Option<&str>) -> Result<(), WorkspaceError> {
        let dest = self.root.join(path);
        match hash {
            Some(h) => write_atomic(&dest, &self.objects.get(h)?, false),
            None => match std::fs::remove_file(&dest) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io_err(&dest, e)),
                _ => Ok(()),
            },
        }
    }

    fn rev_path(&self, seq: u64) -> PathBuf {
        self.heph.join(format!("history/rev-{seq:06}.json"))
    }
    fn snapshot_path(&self, tree_hash: &str) -> PathBuf {
        self.heph.join(format!(
            "snapshots/{}.json",
            tree_hash.strip_prefix("blake3:").unwrap_or(tree_hash)
        ))
    }
    fn load_snapshot(&self, tree_hash: &str) -> Result<Tree, WorkspaceError> {
        let p = self.snapshot_path(tree_hash);
        let text = std::fs::read_to_string(&p).map_err(|e| io_err(&p, e))?;
        Json::parse(&text)
            .ok()
            .and_then(|j| tree_from_json(&j))
            .ok_or_else(|| {
                WorkspaceError::new(
                    ErrorCode::InternalInvariant,
                    format!("corrupt snapshot {tree_hash}"),
                )
            })
    }
    fn reload_policy(&mut self) {
        self.policy = self
            .tree
            .get("heph.policy.json")
            .and_then(|e| self.objects.get(&e.hash).ok())
            .and_then(|b| String::from_utf8(b).ok())
            .and_then(|t| PolicyGate::parse(&t).ok())
            .unwrap_or_default();
    }

    // ---------------------------------------------------------------- reads
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn head(&self) -> &Revision {
        self.revisions
            .last()
            .expect("workspace always has an init revision")
    }
    pub fn head_seq(&self) -> u64 {
        self.revisions.len() as u64
    }
    pub fn tree(&self) -> &Tree {
        &self.tree
    }
    pub fn tree_hash(&self) -> String {
        self.head().tree_hash.clone()
    }
    pub fn revisions(&self) -> &[Revision] {
        &self.revisions
    }
    pub fn revision(&self, seq: u64) -> Result<&Revision, WorkspaceError> {
        seq.checked_sub(1)
            .and_then(|i| self.revisions.get(i as usize))
            .ok_or_else(|| WorkspaceError::new(ErrorCode::IoNotFound, format!("no revision {seq}")))
    }
    pub fn tree_at(&self, seq: u64) -> Result<Tree, WorkspaceError> {
        if seq == 0 {
            return Ok(Tree::new());
        }
        if seq == self.head_seq() {
            return Ok(self.tree.clone());
        }
        let h = self.revision(seq)?.tree_hash.clone();
        self.load_snapshot(&h)
    }
    pub fn read_file(&self, path: &str) -> Option<Vec<u8>> {
        self.objects.get(&self.tree.get(path)?.hash).ok()
    }
    pub fn read_file_at(&self, seq: u64, path: &str) -> Result<Option<Vec<u8>>, WorkspaceError> {
        match self.tree_at(seq)?.get(path) {
            Some(e) => self.objects.get(&e.hash).map(Some),
            None => Ok(None),
        }
    }
    pub fn read_json(&self, path: &str) -> Result<Json, WorkspaceError> {
        let bytes = self.read_file(path).ok_or_else(|| {
            WorkspaceError::new(ErrorCode::IoNotFound, format!("{path} not in head tree")).at(path)
        })?;
        Json::parse_bytes(&bytes).map_err(WorkspaceError::from)
    }
    /// Materialize the tree of any revision into `dest` (isolated verifier copy).
    pub fn export_tree(&self, seq: u64, dest: &Path) -> Result<String, WorkspaceError> {
        let tree = self.tree_at(seq)?;
        for (path, e) in &tree {
            write_atomic(&dest.join(path), &self.objects.get(&e.hash)?, false)?;
        }
        Ok(tree_hash(&tree))
    }
    pub fn recovery_report(&self) -> &RecoveryReport {
        &self.recovery
    }
    pub fn policy(&self) -> &PolicyGate {
        &self.policy
    }
    pub fn objects(&self) -> &ObjectStore {
        &self.objects
    }
    pub fn tombstones(&self) -> &BTreeSet<String> {
        &self.tombstones
    }
    pub fn now_ms(&self) -> u64 {
        self.clock.now_ms()
    }
    /// Fault injection used by crash-recovery tests.
    #[doc(hidden)]
    pub fn set_crash_point(&mut self, p: CrashPoint) {
        self.crash = p
    }
    /// Recompute the tree from disk (excluding derived content).
    pub fn scan_disk(&self) -> Result<Tree, WorkspaceError> {
        Ok(scan(&self.root, &self.filter)?
            .iter()
            .map(|(p, b)| (p.clone(), entry_for(b)))
            .collect())
    }

    /// Ancestors (inclusive) of `uid` in the head version of `path`.
    pub fn scene_ancestors(&self, path: &str, uid: &str) -> Vec<String> {
        self.ancestry().ancestors(path, uid)
    }
    /// Parent maps of every scene in the head tree.
    fn ancestry(&self) -> Ancestry {
        let mut scenes = BTreeMap::new();
        for path in self
            .tree
            .keys()
            .filter(|p| p.ends_with(".scene.json") || p.ends_with(".prefab.json"))
        {
            let Ok(doc) = self.read_json(path) else {
                continue;
            };
            let parents: BTreeMap<String, String> = doc
                .get("entities")
                .and_then(Json::as_array)
                .into_iter()
                .flatten()
                .filter_map(|e| {
                    Some((e.uid()?.to_string(), e.get("parent")?.as_str()?.to_string()))
                })
                .collect();
            scenes.insert(path.clone(), parents);
        }
        Ancestry(scenes)
    }

    // --------------------------------------------------------------- leases
    pub fn leases(&self) -> Vec<Lease> {
        let now = self.clock.now_ms();
        self.leases.active(now).cloned().collect()
    }
    fn save_leases(&self) -> Result<(), WorkspaceError> {
        let text = serde_json::to_string_pretty(&self.leases).unwrap_or_default();
        write_atomic(&self.heph.join("leases.json"), text.as_bytes(), true)
    }
    /// Acquire a lease (default 300 s, max 3600 s). `force` revokes
    /// intersecting leases of other sessions when the role may override.
    pub fn acquire_lease(
        &mut self,
        actor: &str,
        session: &str,
        scopes: &[&str],
        ttl_s: Option<u64>,
        note: Option<&str>,
        force: bool,
    ) -> Result<Lease, WorkspaceError> {
        let role = self.policy.authorize(actor, "lease.acquire")?;
        if !valid_session(session) {
            return Err(WorkspaceError::new(
                ErrorCode::ContractSchemaInvalid,
                "session must be ses_<8 hex>",
            ));
        }
        let ttl = validate_ttl(ttl_s)?;
        let parsed = scopes
            .iter()
            .map(|s| Scope::parse(s))
            .collect::<Result<Vec<_>, _>>()?;
        if parsed.is_empty() {
            return Err(WorkspaceError::new(
                ErrorCode::ContractMissingField,
                "lease needs at least one scope",
            ));
        }
        if parsed.contains(&Scope::Project) && role < Role::Maintainer {
            return Err(WorkspaceError::new(
                ErrorCode::PolicyRole,
                "the project scope requires maintainer",
            ));
        }
        let now = self.clock.now_ms();
        self.leases.purge(now);
        let ancestry = self.ancestry();
        let anc = |p: &str, u: &str| ancestry.ancestors(p, u);
        if let Some(c) = self.leases.conflict(session, &parsed, now, &anc) {
            if !force {
                let mut e = WorkspaceError::new(
                    ErrorCode::ConflictLeaseHeld,
                    format!(
                        "{} is held by {} ({})",
                        c.requested_scope, c.holder_session, c.held_scope
                    ),
                );
                e.lease = Some(Box::new(c));
                return Err(e);
            }
            self.policy.authorize(actor, "lease.force")?;
            if !self.policy.can_override_lease(role) {
                return Err(WorkspaceError::new(
                    ErrorCode::PolicyRole,
                    "role may not override leases",
                ));
            }
            let mut revoked = vec![];
            let leases = std::mem::take(&mut self.leases.leases);
            let mut kept = vec![];
            for mut l in leases {
                if l.session != session {
                    let before = l.scopes.len();
                    l.scopes
                        .retain(|h| !parsed.iter().any(|w| h.intersects(w, &anc)));
                    if l.scopes.len() != before {
                        revoked.push(l.id.clone());
                    }
                }
                if !l.scopes.is_empty() {
                    kept.push(l);
                }
            }
            self.leases.leases = kept;
            let mut line = json!({"ts": rfc3339(now), "event": "lease.forced", "actor": actor, "session": session,
                "scopes": scopes, "revoked": revoked})
            .to_string();
            line.push('\n');
            append(&self.heph.join("audit/leases.jsonl"), line.as_bytes())?;
        }
        self.leases.counter += 1;
        let lease = Lease {
            id: format!("lease_{:06}", self.leases.counter),
            session: session.into(),
            actor: actor.into(),
            scopes: parsed,
            note: note.map(str::to_string),
            acquired_ms: now,
            expires_ms: now + ttl * 1000,
        };
        self.leases.leases.push(lease.clone());
        self.save_leases()?;
        Ok(lease)
    }
    /// Renew one (or all) of the session's leases.
    pub fn renew_lease(
        &mut self,
        session: &str,
        lease_id: Option<&str>,
        ttl_s: Option<u64>,
    ) -> Result<Vec<Lease>, WorkspaceError> {
        let ttl = validate_ttl(ttl_s)?;
        let now = self.clock.now_ms();
        self.leases.purge(now);
        let mut out = vec![];
        for l in &mut self.leases.leases {
            if l.session == session && lease_id.is_none_or(|id| id == l.id) {
                l.expires_ms = now + ttl * 1000;
                out.push(l.clone());
            }
        }
        if out.is_empty() {
            return Err(WorkspaceError::new(
                ErrorCode::IoNotFound,
                "no matching lease to renew",
            ));
        }
        self.save_leases()?;
        Ok(out)
    }
    /// Release all (or the listed) scopes held by the session. Returns the number released.
    pub fn release_lease(
        &mut self,
        session: &str,
        scopes: Option<&[&str]>,
    ) -> Result<usize, WorkspaceError> {
        let wanted = scopes
            .map(|s| {
                s.iter()
                    .map(|x| Scope::parse(x))
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
        let mut released = 0;
        for l in &mut self.leases.leases {
            if l.session != session {
                continue;
            }
            let before = l.scopes.len();
            match &wanted {
                None => l.scopes.clear(),
                Some(w) => l.scopes.retain(|s| !w.contains(s)),
            }
            released += before - l.scopes.len();
        }
        self.leases.purge(self.clock.now_ms());
        self.save_leases()?;
        Ok(released)
    }
    fn check_leases(&self, session: &str, scopes: &[Scope]) -> Result<(), WorkspaceError> {
        let now = self.clock.now_ms();
        let ancestry = self.ancestry();
        let anc = |p: &str, u: &str| ancestry.ancestors(p, u);
        if let Some(c) = self.leases.conflict(session, scopes, now, &anc) {
            let mut e = WorkspaceError::new(
                ErrorCode::ConflictLeaseHeld,
                format!(
                    "write touches {} held by {} until {}",
                    c.held_scope,
                    c.holder_session,
                    rfc3339(c.expires_ms)
                ),
            );
            e.lease = Some(Box::new(c));
            return Err(e);
        }
        Ok(())
    }

    // -------------------------------------------------------------- commits
    fn request_hash<T: Serialize>(req: &T) -> Result<String, WorkspaceError> {
        let mut j = Json::from_serialize(req)?;
        j.remove("dryRun");
        j.remove("clientOpId");
        Ok(blake3_tag(&j.canonical_hash()))
    }
    fn receipt_path(&self, session: &str, op: &str) -> PathBuf {
        self.heph.join("receipts").join(format!(
            "{}.json",
            hex(&blake3(format!("{session}\0{op}").as_bytes()))
        ))
    }
    /// Idempotency check; `Some` = stored original result.
    fn replay_receipt(
        &self,
        session: &str,
        op: Option<&String>,
        request_hash: &str,
    ) -> Result<Option<WriteResult>, WorkspaceError> {
        let Some(op) = op else { return Ok(None) };
        if !valid_op_id(op) {
            return Err(WorkspaceError::new(
                ErrorCode::ContractSchemaInvalid,
                "clientOpId must match op_[A-Za-z0-9_-]{8,64}",
            ));
        }
        let Some((h, seq)) = self.receipts.get(&(session.to_string(), op.clone())) else {
            return Ok(None);
        };
        if h != request_hash {
            return Err(WorkspaceError::new(
                ErrorCode::ContractOpidReuse,
                format!(
                    "clientOpId {op} was already used with different parameters (revision {seq})"
                ),
            ));
        }
        let mut result = std::fs::read_to_string(self.receipt_path(session, op))
            .ok()
            .and_then(|t| serde_json::from_str::<WriteResult>(&t).ok())
            .unwrap_or_else(|| self.result_from_rev(self.revision(*seq).expect("indexed"), vec![]));
        result.replayed = true;
        Ok(Some(result))
    }
    fn result_from_rev(&self, rev: &Revision, diagnostics: Vec<Issue>) -> WriteResult {
        WriteResult {
            ok: true,
            status: WriteStatus::Applied,
            revision: rev.seq,
            revision_kind: rev.kind,
            tree_hash: rev.tree_hash.clone(),
            changed_files: rev.changed_files.clone(),
            merged: rev.merged_from.is_some(),
            merged_from: rev.merged_from.clone(),
            tombstones: rev.tombstones.clone().unwrap_or_default(),
            claims: rev.claims.clone().unwrap_or_default(),
            diagnostics,
            inverse_ops: rev.inverse_ops.clone().unwrap_or_default(),
            replayed: false,
        }
    }

    fn auth_path(&self, actor: &str, op: &WriteOp) -> Result<String, WorkspaceError> {
        let path = normalize_path(op.path())?;
        if self.filter.excluded(&path) {
            return Err(WorkspaceError::new(
                ErrorCode::IoPermission,
                format!("{path} is derived, ignored or secret content and cannot be written"),
            )
            .at(&path));
        }
        let action = if path == "heph.policy.json" {
            "policy.write"
        } else {
            match op {
                WriteOp::Patch { .. } if path.ends_with(".scene.json") => "scene.patch",
                WriteOp::Patch { .. } => "file.patch",
                WriteOp::Put { .. } | WriteOp::PutBinary { .. } => "file.write",
                WriteOp::Delete { .. } => "file.delete",
            }
        };
        // The current (not candidate) policy authorizes the write: no self-escalation.
        self.policy.authorize(actor, action)?;
        Ok(path)
    }

    /// Lease write set of one patch op, resolved against the pre-patch document.
    fn patch_scopes(path: &str, doc: &Json, op: &PatchOp) -> Vec<Scope> {
        let file = |entity: Option<String>, component: Option<String>| Scope::File {
            path: path.to_string(),
            entity,
            component,
        };
        let mut out = vec![];
        for ptr in std::iter::once(op.path()).chain(op.from_path()) {
            let tokens = parse_pointer(ptr).unwrap_or_default();
            let target = entity_target(doc, ptr).or_else(|| {
                (tokens.first().map(String::as_str) == Some("entities")
                    && tokens.get(1).is_some_and(|t| heph_schema::valid_uid(t)))
                .then(|| (tokens[1].clone(), tokens[2..].to_vec()))
            });
            match target {
                Some((uid, rest)) => {
                    let comp = (rest.first().map(String::as_str) == Some("components"))
                        .then(|| rest.get(1).cloned())
                        .flatten();
                    if rest.first().map(String::as_str) == Some("parent") {
                        let old = pointer::get(doc, &format!("/entities/{uid}/parent"))
                            .and_then(Json::as_str)
                            .map(str::to_string);
                        let new = op.value().and_then(Json::as_str).map(str::to_string);
                        for p in [old, new].into_iter().flatten() {
                            out.push(file(Some(p), Some(CHILDREN.into())));
                        }
                    }
                    out.push(file(Some(uid), comp));
                }
                None if tokens.len() == 2
                    && tokens[0] == "entities"
                    && matches!(op, PatchOp::Add { .. } | PatchOp::Copy { .. }) =>
                {
                    let value = op
                        .value()
                        .cloned()
                        .or_else(|| op.from_path().and_then(|f| pointer::get(doc, f).cloned()));
                    match value.as_ref().and_then(|v| v.uid().map(str::to_string)) {
                        Some(uid) => {
                            if let Some(p) = value
                                .as_ref()
                                .and_then(|v| v.get("parent"))
                                .and_then(Json::as_str)
                            {
                                out.push(file(Some(p.to_string()), Some(CHILDREN.into())));
                            }
                            out.push(file(Some(uid), None));
                        }
                        None => out.push(file(None, None)),
                    }
                }
                None => out.push(file(None, None)),
            }
        }
        out
    }

    /// Validate, merge, check leases and policy, then commit atomically.
    pub fn commit(&mut self, req: &WriteRequest) -> Result<WriteResult, WorkspaceError> {
        if !valid_session(&req.session) {
            return Err(WorkspaceError::new(
                ErrorCode::ContractSchemaInvalid,
                "session must be ses_<8 hex>",
            ));
        }
        if req.ops.is_empty() {
            return Err(WorkspaceError::new(
                ErrorCode::ContractMissingField,
                "write has no ops",
            ));
        }
        let mut paths = vec![];
        for op in &req.ops {
            paths.push(self.auth_path(&req.actor, op)?);
        }
        let request_hash = Self::request_hash(req)?;
        if let Some(r) =
            self.replay_receipt(&req.session, req.client_op_id.as_ref(), &request_hash)?
        {
            return Ok(r);
        }
        let mut claims = vec![];
        for c in &req.claims {
            let ty = claim_type(&c.type_).ok_or_else(|| {
                WorkspaceError::new(
                    ErrorCode::ContractSchemaInvalid,
                    format!("unknown claim type '{}'", c.type_),
                )
            })?;
            if !valid_claim_id(&c.id) {
                return Err(WorkspaceError::new(
                    ErrorCode::ContractSchemaInvalid,
                    format!("bad claim id '{}'", c.id),
                ));
            }
            claims.push(RevisionClaimsItem {
                id: c.id.clone(),
                type_: ty,
                params: (!c.params.is_empty()).then(|| c.params.clone()),
                status: RevisionClaimsItemStatus::Pending,
                evidence: None,
                inherited_from: None,
                waiver: None,
            });
        }
        let head = self.head_seq();
        let base = req.if_revision.unwrap_or(head);
        if base > head {
            return Err(WorkspaceError::new(
                ErrorCode::ConflictStale,
                format!("ifRevision {base} is ahead of head {head}"),
            ));
        }
        let base_tree = self.tree_at(base)?;
        let read = |tree: &Tree, path: &str| -> Result<Option<Vec<u8>>, WorkspaceError> {
            tree.get(path)
                .map(|e| self.objects.get(&e.hash))
                .transpose()
        };
        let mut work: BTreeMap<String, Option<Vec<u8>>> = BTreeMap::new();
        let mut scopes = vec![];
        let mut conflicts = vec![];
        let mut merged = false;
        let mut removed = vec![];
        let mut added = vec![];
        let mut inverse = vec![];
        let mut ops_items = vec![];
        for (op, path) in req.ops.iter().zip(&paths) {
            let first = !work.contains_key(path);
            let head_bytes = match work.get(path) {
                Some(b) => b.clone(),
                None => read(&self.tree, path)?,
            };
            let concurrent = first && base != head && base_tree.get(path) != self.tree.get(path);
            let base_bytes = if concurrent {
                read(&base_tree, path)?
            } else {
                None
            };
            match op {
                WriteOp::Patch { ops, .. } => {
                    ops_items.push(op_item("patch", json!({"path": path, "ops": ops})));
                    let head_doc = match &head_bytes {
                        Some(b) => Json::parse_bytes(b)?,
                        None if concurrent && base_bytes.is_some() => {
                            conflicts.push(heph_format::Conflict {
                                pointer: format!("{path}#"),
                                kind: ConflictKind::Delete,
                                base: None,
                                ours: None,
                                theirs: None,
                            });
                            continue;
                        }
                        None => {
                            return Err(WorkspaceError::new(
                                ErrorCode::IoNotFound,
                                format!("{path} does not exist"),
                            )
                            .at(path));
                        }
                    };
                    let opts = if path.ends_with(".scene.json") || path.ends_with(".prefab.json") {
                        PatchOptions::scene()
                    } else {
                        PatchOptions::default()
                    };
                    for o in ops {
                        scopes.extend(Self::patch_scopes(path, &head_doc, o));
                    }
                    if concurrent {
                        merged = true;
                        match base_bytes.as_deref().map(Json::parse_bytes).transpose()? {
                            None => conflicts.push(heph_format::Conflict {
                                pointer: format!("{path}#"),
                                kind: ConflictKind::Value,
                                base: None,
                                ours: None,
                                theirs: Some(head_doc.clone()),
                            }),
                            Some(base_doc) => {
                                let ours = apply_patch(&base_doc, ops, &opts)?;
                                let m = merge3(&base_doc, &ours.doc, &head_doc);
                                for mut c in m.conflicts {
                                    c.pointer = format!("{path}#{}", c.pointer);
                                    conflicts.push(c);
                                }
                                for o in ops {
                                    if let PatchOp::Add { path: p, value }
                                    | PatchOp::Replace { path: p, value } = o
                                        && value.is_container()
                                    {
                                        let b = pointer::get(&base_doc, p);
                                        let t = pointer::get(&head_doc, p);
                                        if b.is_some() && b != t {
                                            conflicts.push(heph_format::Conflict {
                                                pointer: format!("{path}#{p}"),
                                                kind: ConflictKind::Array,
                                                base: b.cloned(),
                                                ours: Some(value.clone()),
                                                theirs: t.cloned(),
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let applied = match apply_patch(&head_doc, ops, &opts) {
                        Ok(a) => a,
                        Err(e) if concurrent => {
                            conflicts.push(heph_format::Conflict {
                                pointer: format!(
                                    "{path}#{}",
                                    e.pointer.clone().unwrap_or_default()
                                ),
                                kind: ConflictKind::Delete,
                                base: None,
                                ours: None,
                                theirs: None,
                            });
                            continue;
                        }
                        Err(e) => return Err(WorkspaceError::from(e).at(path)),
                    };
                    removed.extend(applied.removed_uids.clone());
                    added.extend(applied.added_uids.clone());
                    inverse.push(inv_item(
                        "patch",
                        json!({"path": path, "ops": applied.inverse}),
                    ));
                    work.insert(path.clone(), Some(applied.doc.to_canonical_bytes()));
                }
                WriteOp::Put { content, .. } | WriteOp::PutBinary { content, .. } => {
                    scopes.push(Scope::File {
                        path: path.clone(),
                        entity: None,
                        component: None,
                    });
                    let bytes = if matches!(op, WriteOp::PutBinary { .. }) {
                        use base64::{Engine as _, engine::general_purpose::STANDARD};
                        if path.ends_with(".json") {
                            return Err(WorkspaceError::new(
                                ErrorCode::ContractSchemaInvalid,
                                "binary write requires a non-JSON path",
                            ));
                        }
                        STANDARD.decode(content).map_err(|_| {
                            WorkspaceError::new(
                                ErrorCode::ContractSchemaInvalid,
                                "invalid base64 asset",
                            )
                        })?
                    } else if path.ends_with(".json") {
                        heph_format::canonicalize(content)?.into_bytes()
                    } else {
                        content.clone().into_bytes()
                    };
                    if concurrent && head_bytes.as_deref() != Some(bytes.as_slice()) {
                        conflicts.push(heph_format::Conflict {
                            pointer: format!("{path}#"),
                            kind: ConflictKind::Value,
                            base: None,
                            ours: None,
                            theirs: None,
                        });
                    }
                    if path.ends_with(".scene.json") {
                        let old = head_bytes
                            .as_deref()
                            .and_then(|b| Json::parse_bytes(b).ok());
                        let new = Json::parse_bytes(&bytes).ok();
                        let old_uids = old.as_ref().map(scene_uids).unwrap_or_default();
                        let new_uids = new.as_ref().map(scene_uids).unwrap_or_default();
                        removed.extend(old_uids.iter().filter(|u| !new_uids.contains(u)).cloned());
                        added.extend(new_uids.iter().filter(|u| !old_uids.contains(u)).cloned());
                    }
                    ops_items.push(op_item(
                        "put",
                        json!({"path": path, "hash": blake3_tag(&blake3(&bytes))}),
                    ));
                    inverse.push(match &head_bytes {
                        Some(old) => inv_item(
                            "restore",
                            json!({"path": path, "hash": blake3_tag(&blake3(old))}),
                        ),
                        None => inv_item("delete", json!({"path": path})),
                    });
                    work.insert(path.clone(), Some(bytes));
                }
                WriteOp::Delete { .. } => {
                    let Some(old) = head_bytes else {
                        return Err(WorkspaceError::new(
                            ErrorCode::IoNotFound,
                            format!("{path} does not exist"),
                        )
                        .at(path));
                    };
                    scopes.push(Scope::File {
                        path: path.clone(),
                        entity: None,
                        component: None,
                    });
                    if concurrent {
                        conflicts.push(heph_format::Conflict {
                            pointer: format!("{path}#"),
                            kind: ConflictKind::Delete,
                            base: None,
                            ours: None,
                            theirs: None,
                        });
                    }
                    if path.ends_with(".scene.json")
                        && let Ok(doc) = Json::parse_bytes(&old)
                    {
                        removed.extend(scene_uids(&doc));
                    }
                    ops_items.push(op_item("delete", json!({"path": path})));
                    inverse.push(inv_item(
                        "restore",
                        json!({"path": path, "hash": blake3_tag(&blake3(&old))}),
                    ));
                    work.insert(path.clone(), None);
                }
            }
        }
        // Leases first: another session's scope wins over any merge outcome.
        self.check_leases(&req.session, &scopes)?;
        if !conflicts.is_empty() {
            let code = if conflicts.iter().all(|c| c.kind == ConflictKind::Value) {
                ErrorCode::ConflictAmbiguous
            } else {
                ErrorCode::ConflictStale
            };
            let mut e = WorkspaceError::new(
                code,
                format!(
                    "ifRevision {base} is behind head {head} and {} target(s) changed on both sides; re-read and retry",
                    conflicts.len()
                ),
            );
            e.conflicts = conflicts;
            return Err(e);
        }
        // Domain validation of every resulting file.
        let mut diagnostics = vec![];
        for (path, bytes) in &work {
            if let Some(b) = bytes {
                diagnostics.extend(validate_file(path, b));
            }
        }
        let live = self.live_uids();
        for uid in &added {
            if self.tombstones.contains(uid) && !live.contains(uid) && !removed.contains(uid) {
                diagnostics.push(issue(
                    ErrorCode::ContractUidTombstoned,
                    IssueSeverity::Error,
                    format!("uid {uid} was deleted earlier and can never be reused"),
                    None,
                ));
            }
        }
        if let Some(first) = diagnostics
            .iter()
            .find(|d| d.severity == IssueSeverity::Error)
        {
            let mut e =
                WorkspaceError::new(code_of(first), format!("write rejected: {}", first.message));
            e.pointer = first.pointer.clone();
            e.diagnostics = diagnostics;
            return Err(e);
        }
        inverse.reverse();
        let tombstones: Vec<String> = removed
            .iter()
            .filter(|u| !added.contains(u))
            .cloned()
            .collect();
        let plan = Plan {
            kind: RevisionKind::Change,
            actor: req.actor.clone(),
            session: Some(req.session.clone()),
            client_op_id: req.client_op_id.clone(),
            request_hash: Some(request_hash),
            base_revision: req.if_revision.map(|b| b as i64),
            merged_from: merged.then_some(RevisionMergedFrom {
                base_revision: Some(base as i64),
                head_at_merge: Some(head as i64),
            }),
            reverts_to: None,
            intent: req.intent.clone(),
            note: req.note.clone(),
            ops: ops_items,
            inverse_ops: inverse,
            changes: work,
            tombstones,
            claims,
            diagnostics,
            dry_run: req.dry_run,
        };
        self.finalize(plan, false)
    }

    fn live_uids(&self) -> BTreeSet<String> {
        self.tree
            .keys()
            .filter(|p| p.ends_with(".scene.json"))
            .filter_map(|p| self.read_json(p).ok())
            .flat_map(|d| scene_uids(&d))
            .collect()
    }

    /// Produce one `revert` revision restoring the tree of `to_seq`
    /// (optionally only `paths`). History is never rewritten.
    pub fn revert(&mut self, req: &RevertRequest) -> Result<WriteResult, WorkspaceError> {
        if !valid_session(&req.session) {
            return Err(WorkspaceError::new(
                ErrorCode::ContractSchemaInvalid,
                "session must be ses_<8 hex>",
            ));
        }
        self.policy.authorize(&req.actor, "revert")?;
        let request_hash = Self::request_hash(req)?;
        if let Some(r) =
            self.replay_receipt(&req.session, req.client_op_id.as_ref(), &request_hash)?
        {
            return Ok(r);
        }
        let head = self.head_seq();
        if req.to_seq == 0 || req.to_seq > head {
            return Err(WorkspaceError::new(
                ErrorCode::ContractRange,
                format!("toSeq must be within 1..={head}"),
            ));
        }
        let only: Option<BTreeSet<String>> = req
            .paths
            .as_ref()
            .map(|ps| {
                ps.iter()
                    .map(|p| normalize_path(p))
                    .collect::<Result<_, _>>()
            })
            .transpose()?;
        let target = self.tree_at(req.to_seq)?;
        let all: BTreeSet<String> = target.keys().chain(self.tree.keys()).cloned().collect();
        let mut changes = BTreeMap::new();
        let mut ops = vec![];
        let mut inverse = vec![];
        let mut scopes = vec![];
        let mut removed = vec![];
        for path in all {
            if only.as_ref().is_some_and(|o| !o.contains(&path)) {
                continue;
            }
            let (t, c) = (target.get(&path), self.tree.get(&path));
            if t == c {
                continue;
            }
            if path == "heph.policy.json" {
                self.policy.authorize(&req.actor, "policy.write")?;
            }
            scopes.push(Scope::File {
                path: path.clone(),
                entity: None,
                component: None,
            });
            let new = t.map(|e| self.objects.get(&e.hash)).transpose()?;
            let old = c.map(|e| self.objects.get(&e.hash)).transpose()?;
            // Semantic patch for audit when both sides are JSON.
            let patch = match (&old, &new) {
                (Some(o), Some(n)) if path.ends_with(".json") => {
                    match (Json::parse_bytes(o), Json::parse_bytes(n)) {
                        (Ok(a), Ok(b)) => Some(heph_format::diff(&a, &b)),
                        _ => None,
                    }
                }
                _ => None,
            };
            if path.ends_with(".scene.json") {
                let uids = |b: &Option<Vec<u8>>| {
                    b.as_deref()
                        .and_then(|b| Json::parse_bytes(b).ok())
                        .map(|d| scene_uids(&d))
                        .unwrap_or_default()
                };
                let (ou, nu) = (uids(&old), uids(&new));
                removed.extend(ou.into_iter().filter(|u| !nu.contains(u)));
            }
            match t {
                Some(e) => ops.push(op_item(
                    "restore",
                    json!({"path": path, "hash": e.hash, "patch": patch}),
                )),
                None => ops.push(op_item("delete", json!({"path": path}))),
            }
            match c {
                Some(e) => inverse.push(inv_item("restore", json!({"path": path, "hash": e.hash}))),
                None => inverse.push(inv_item("delete", json!({"path": path}))),
            }
            changes.insert(path, new);
        }
        self.check_leases(&req.session, &scopes)?;
        let plan = Plan {
            kind: RevisionKind::Revert,
            actor: req.actor.clone(),
            session: Some(req.session.clone()),
            client_op_id: req.client_op_id.clone(),
            request_hash: Some(request_hash),
            base_revision: Some(head as i64),
            merged_from: None,
            reverts_to: Some(req.to_seq as i64),
            intent: req
                .intent
                .clone()
                .or_else(|| Some(format!("revert to revision {}", req.to_seq))),
            note: None,
            ops,
            inverse_ops: inverse,
            changes,
            tombstones: removed,
            claims: vec![],
            diagnostics: vec![],
            dry_run: req.dry_run,
        };
        self.finalize(plan, false)
    }

    /// Persist a planned revision: objects and snapshot, revision file,
    /// index line (commit point), HEAD, then the working tree.
    fn finalize(&mut self, plan: Plan, init: bool) -> Result<WriteResult, WorkspaceError> {
        let mut new_tree = self.tree.clone();
        let mut changed = vec![];
        for (path, content) in &plan.changes {
            let before = self.tree.get(path).cloned();
            let after = content.as_deref().map(entry_for);
            if before == after {
                continue;
            }
            let op = match (&before, &after) {
                (None, Some(_)) => RevisionChangedFilesItemOp::Add,
                (Some(_), None) => RevisionChangedFilesItemOp::Delete,
                _ => RevisionChangedFilesItemOp::Modify,
            };
            changed.push(RevisionChangedFilesItem {
                path: path.clone(),
                op,
                before_hash: before.as_ref().map(|e| e.hash.clone()),
                after_hash: after.as_ref().map(|e| e.hash.clone()),
                bytes_before: before.as_ref().map(|e| e.size),
                bytes_after: after.as_ref().map(|e| e.size),
                summary: None,
            });
            match after {
                Some(e) => new_tree.insert(path.clone(), e),
                None => new_tree.remove(path),
            };
        }
        let th = tree_hash(&new_tree);
        let head_seq = self.head_seq();
        let base_result = |status| WriteResult {
            ok: true,
            status,
            revision: head_seq,
            revision_kind: plan.kind,
            tree_hash: th.clone(),
            changed_files: changed.clone(),
            merged: plan.merged_from.is_some(),
            merged_from: plan.merged_from.clone(),
            tombstones: plan.tombstones.clone(),
            claims: plan.claims.clone(),
            diagnostics: plan.diagnostics.clone(),
            inverse_ops: plan.inverse_ops.clone(),
            replayed: false,
        };
        if changed.is_empty() && !init {
            return Ok(base_result(WriteStatus::Unchanged));
        }
        if plan.dry_run {
            return Ok(base_result(WriteStatus::DryRun));
        }
        // 1. Content objects and the snapshot.
        for content in plan.changes.values().flatten() {
            self.objects.put(content)?;
        }
        let snap = self.snapshot_path(&th);
        if !snap.is_file() {
            let j = Json::from_serialize(&new_tree)?;
            write_atomic(&snap, j.to_canonical_string().as_bytes(), true)?;
        }
        // 2. Immutable revision object.
        let seq = head_seq + 1;
        let parent_hash = self
            .revisions
            .last()
            .and_then(|r| r.revision_hash.clone())
            .unwrap_or_else(zero_hash);
        let mut rev = Revision {
            format_version: 1,
            seq,
            parent: (head_seq > 0).then_some(head_seq as i64),
            parent_hash: parent_hash.clone(),
            ts: rfc3339(self.clock.now_ms()),
            actor: plan.actor.clone(),
            session: plan.session.clone(),
            kind: plan.kind,
            intent: plan.intent.clone(),
            note: plan.note.clone(),
            client_op_id: plan.client_op_id.clone(),
            request_hash: plan.request_hash.clone(),
            base_revision: plan.base_revision,
            merged_from: plan.merged_from.clone(),
            reverts_to: plan.reverts_to,
            inverse_of: None,
            ops: (!plan.ops.is_empty()).then(|| plan.ops.clone()),
            inverse_ops: (!plan.inverse_ops.is_empty()).then(|| plan.inverse_ops.clone()),
            tree_hash: th.clone(),
            changed_files: changed.clone(),
            tombstones: (!plan.tombstones.is_empty()).then(|| plan.tombstones.clone()),
            claims: (!plan.claims.is_empty()).then(|| plan.claims.clone()),
            evidence: None,
            tags: None,
            revision_hash: None,
        };
        let rh = revision_hash(&rev)?;
        rev.revision_hash = Some(rh.clone());
        let rev_text = Json::from_serialize(&rev)?.to_canonical_string();
        if self.rev_path(seq).exists() {
            return Err(WorkspaceError::new(
                ErrorCode::InternalInvariant,
                format!("revision object {seq} already exists"),
            ));
        }
        write_atomic(&self.rev_path(seq), rev_text.as_bytes(), true)?;
        if self.crash == CrashPoint::BeforeIndex {
            return Err(WorkspaceError::new(
                ErrorCode::InternalPanic,
                "simulated crash before index append",
            ));
        }
        // 3. Index line: the commit point.
        let line = IndexLine {
            seq,
            hash: rh.clone(),
            parent_hash,
            prev_index_hash: self.index_hash.clone(),
            tree_hash: th.clone(),
            kind: plan.kind,
            summary: plan
                .intent
                .clone()
                .unwrap_or_default()
                .chars()
                .take(120)
                .collect(),
        };
        let line_text = serde_json::to_string(&line).unwrap_or_default();
        let index_path = self.heph.join("history/changes.jsonl");
        if self.crash == CrashPoint::TornIndex {
            append(&index_path, &line_text.as_bytes()[..line_text.len() / 2])?;
            return Err(WorkspaceError::new(
                ErrorCode::InternalPanic,
                "simulated crash mid index line",
            ));
        }
        append(&index_path, format!("{line_text}\n").as_bytes())?;
        if self.crash == CrashPoint::BeforeMaterialize {
            return Err(WorkspaceError::new(
                ErrorCode::InternalPanic,
                "simulated crash before materialization",
            ));
        }
        // 4. HEAD pointer and working tree.
        write_atomic(
            &self.heph.join("HEAD"),
            format!("{seq}\n").as_bytes(),
            false,
        )?;
        if !init {
            for c in &changed {
                self.materialize_one(&c.path, c.after_hash.as_deref())?;
            }
        }
        // 5. In-memory state.
        self.index_hash = blake3_tag(&blake3(line_text.as_bytes()));
        self.tree = new_tree;
        self.tombstones.extend(plan.tombstones.iter().cloned());
        if changed.iter().any(|c| c.path == "heph.policy.json") {
            self.reload_policy();
        }
        let result = self.result_from_rev(&rev, plan.diagnostics.clone());
        if let (Some(s), Some(op), Some(h)) = (&rev.session, &rev.client_op_id, &rev.request_hash) {
            self.receipts
                .insert((s.clone(), op.clone()), (h.clone(), seq));
            let text = serde_json::to_string_pretty(&result).unwrap_or_default();
            write_atomic(&self.receipt_path(s, op), text.as_bytes(), false)?;
        }
        self.revisions.push(rev);
        Ok(result)
    }

    // ------------------------------------------------------------- evidence
    pub fn evidence(&self) -> &EvidenceStore {
        &self.evidence
    }
    /// Attach a bundle. It must be content-addressed correctly and, when it
    /// names a revision, bind that revision's exact `treeHash`.
    pub fn attach_evidence(&mut self, ev: &Evidence) -> Result<String, WorkspaceError> {
        if let Some(seq) = ev.revision.seq {
            let rev = self.revision(seq)?;
            if rev.tree_hash != ev.revision.tree_hash {
                return Err(WorkspaceError::new(
                    ErrorCode::ConflictStale,
                    format!("evidence treeHash does not match revision {seq}"),
                ));
            }
        }
        self.evidence.put(ev)
    }
    fn scope_unchanged(
        &self,
        from: u64,
        to: u64,
        scope: &[String],
    ) -> Result<bool, WorkspaceError> {
        let (a, b) = (self.tree_at(from)?, self.tree_at(to)?);
        if scope.is_empty() {
            return Ok(tree_hash(&a) == tree_hash(&b));
        }
        Ok(scope.iter().all(|p| {
            let in_dir = |t: &Tree| -> Vec<(String, FileEntry)> {
                t.iter()
                    .filter(|(k, _)| {
                        *k == p || k.starts_with(&format!("{}/", p.trim_end_matches('/')))
                    })
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect()
            };
            in_dir(&a) == in_dir(&b)
        }))
    }
    /// Claim status derived from append-only evidence (never by rewriting revisions).
    pub fn claim_state(&self, seq: u64, claim_id: &str) -> Result<ClaimState, WorkspaceError> {
        let rev = self.revision(seq)?;
        let entries = self.evidence.query(None, None, Some(claim_id));
        let map = |s: EvidenceResultStatus| match s {
            EvidenceResultStatus::Passed => RevisionClaimsItemStatus::Verified,
            EvidenceResultStatus::Failed => RevisionClaimsItemStatus::Refuted,
            _ => RevisionClaimsItemStatus::Pending,
        };
        if let Some(e) = entries.iter().rev().find(|e| e.tree_hash == rev.tree_hash) {
            return Ok(ClaimState {
                claim_id: claim_id.into(),
                status: map(e.status),
                evidence: Some(e.id.clone()),
                inherited_from: None,
            });
        }
        if let Some(e) = entries
            .iter()
            .rev()
            .find(|e| e.seq.is_some_and(|s| s < seq))
        {
            let from = e.seq.unwrap_or_default();
            if self.scope_unchanged(from, seq, &e.scope)? {
                return Ok(ClaimState {
                    claim_id: claim_id.into(),
                    status: map(e.status),
                    evidence: Some(e.id.clone()),
                    inherited_from: Some(from),
                });
            }
            return Ok(ClaimState {
                claim_id: claim_id.into(),
                status: RevisionClaimsItemStatus::Stale,
                evidence: Some(e.id.clone()),
                inherited_from: None,
            });
        }
        Ok(ClaimState {
            claim_id: claim_id.into(),
            status: RevisionClaimsItemStatus::Pending,
            evidence: None,
            inherited_from: None,
        })
    }
    /// Evaluate `verification.require` (plus release requirements) against
    /// passed evidence bound to the revision tree (or inherited by scope).
    pub fn gate(&self, seq: u64, release: bool) -> Result<GateReport, WorkspaceError> {
        let rev = self.revision(seq)?;
        let mut required = self.policy.required_claims();
        if release {
            for r in self.policy.release_claims() {
                if !required.contains(&r) {
                    required.push(r);
                }
            }
        }
        let kinds = |sel: &str| -> Vec<EvidenceKind> {
            match sel {
                "check.clean" => vec![EvidenceKind::CheckRun],
                "spec.passes" | "test.run(all)" => vec![EvidenceKind::SpecRun],
                "digest.stable" | "replay.same" => {
                    vec![EvidenceKind::Determinism, EvidenceKind::Replay]
                }
                "ui.clean" => vec![EvidenceKind::UiCheck],
                "perf.budget" => vec![EvidenceKind::Profile],
                "xr.comfort" | "feel.metric" => vec![EvidenceKind::FeelReport],
                "world.valid" => vec![EvidenceKind::WorldCheck],
                "visual.same" => vec![EvidenceKind::Visual],
                _ => vec![],
            }
        };
        let mut satisfied = vec![];
        let mut missing = vec![];
        for sel in &required {
            let ks = kinds(sel);
            let hit = self.evidence.index().iter().rev().find(|e| {
                ks.contains(&e.kind)
                    && e.status == EvidenceResultStatus::Passed
                    && (e.tree_hash == rev.tree_hash
                        || e.seq.is_some_and(|s| {
                            s < seq && self.scope_unchanged(s, seq, &e.scope).unwrap_or(false)
                        }))
            });
            match hit {
                Some(e) => satisfied.push((sel.clone(), e.id.clone())),
                None => missing.push(sel.clone()),
            }
        }
        Ok(GateReport {
            seq,
            required,
            satisfied,
            missing,
        })
    }
}
