#![forbid(unsafe_code)]
//! `heph-workspace`: the single writer of a project directory.
//!
//! * Source tree with a BLAKE3 Merkle `treeHash` (excluding `.heph/`, build
//!   outputs and secrets), content-addressed objects and tree snapshots.
//! * Immutable, hash-chained revisions persisted as `.heph/history/rev-*.json`
//!   with the append-only `.heph/history/changes.jsonl` index as commit point,
//!   and crash recovery on open.
//! * Leases with canonical scopes and `conflict.lease-held`.
//! * Idempotent commits keyed by `(session, clientOpId)`, `dryRun`,
//!   `ifRevision` with automatic three-way merge, and `revert`.
//! * Policy gate (`heph.policy.json`) and the evidence store.
mod clock;
mod evidence;
mod lease;
mod policy;
mod tree;
mod workspace;

pub use clock::{Clock, ManualClock, SystemClock, rfc3339};
pub use evidence::{EvidenceIndexEntry, EvidenceStore};
pub use lease::{
    CHILDREN, DEFAULT_TTL_S, Lease, LeaseConflict, LeaseTable, MAX_TTL_S, Scope, scene_path,
};
pub use policy::{ExportDecision, PolicyGate, Role, claim_type, required_role, valid_actor};
pub use tree::{FileEntry, ObjectStore, Tree, TreeFilter, glob, normalize_path, tree_hash};
pub use workspace::{
    ClaimRequest, ClaimState, CrashPoint, GateReport, OpenOptions, RecoveryReport, RevertRequest,
    Workspace, WriteOp, WriteRequest, WriteResult, WriteStatus,
};

use heph_format::{Conflict, FormatError, code_str};
use heph_schema::{ErrorCode, Issue};
use serde::{Deserialize, Serialize};

/// Structured failure with a stable `HEPH-*` code.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceError {
    pub code: ErrorCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
    /// Three-way summaries for `conflict.*`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<Conflict>,
    /// Holder details for `conflict.lease-held`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease: Option<Box<LeaseConflict>>,
    /// Error-level diagnostics that rejected a write.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<Issue>,
}
impl WorkspaceError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            pointer: None,
            conflicts: vec![],
            lease: None,
            diagnostics: vec![],
        }
    }
    pub fn at(mut self, pointer: impl Into<String>) -> Self {
        self.pointer = Some(pointer.into());
        self
    }
    /// `HEPH-…` code string.
    pub fn code_str(&self) -> String {
        code_str(&self.code)
    }
    /// Protocol rule name (`conflict.lease-held`, `conflict.stale`, …).
    pub fn rule(&self) -> &'static str {
        match self.code {
            ErrorCode::ConflictLeaseHeld => "conflict.lease-held",
            ErrorCode::ConflictStale => "conflict.stale",
            ErrorCode::ConflictValue => "conflict.value",
            ErrorCode::ConflictAmbiguous => "conflict.ambiguous",
            ErrorCode::ContractOpidReuse => "contract.opid-reuse",
            ErrorCode::ContractUidTombstoned => "conflict.uid",
            _ => "error",
        }
    }
}
impl std::fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code_str(), self.message)?;
        if let Some(p) = &self.pointer {
            write!(f, " at {p}")?;
        }
        Ok(())
    }
}
impl std::error::Error for WorkspaceError {}
impl From<FormatError> for WorkspaceError {
    fn from(e: FormatError) -> Self {
        Self {
            code: e.code,
            message: e.message,
            pointer: e.pointer,
            conflicts: vec![],
            lease: None,
            diagnostics: vec![],
        }
    }
}
pub(crate) fn io_err(path: &std::path::Path, e: std::io::Error) -> WorkspaceError {
    let code = match e.kind() {
        std::io::ErrorKind::NotFound => ErrorCode::IoNotFound,
        std::io::ErrorKind::PermissionDenied => ErrorCode::IoPermission,
        std::io::ErrorKind::WouldBlock => ErrorCode::IoLocked,
        _ if e.raw_os_error() == Some(112) || e.raw_os_error() == Some(28) => ErrorCode::IoDiskFull,
        _ => ErrorCode::IoProtocol,
    };
    WorkspaceError::new(code, format!("{}: {e}", path.display()))
}
