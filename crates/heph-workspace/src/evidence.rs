//! Evidence store: `.heph/evidence/ev_<hex>.json` (write-once, content
//! derived ids) plus an append-only index keyed by (seq, treeHash, claimId).
use crate::tree::write_atomic;
use crate::{WorkspaceError, io_err};
use heph_format::{Json, evidence_ids};
use heph_schema::{ErrorCode, Evidence, EvidenceKind, EvidenceResultStatus};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceIndexEntry {
    pub id: String,
    pub seq: Option<u64>,
    pub tree_hash: String,
    pub claim_ids: Vec<String>,
    pub kind: EvidenceKind,
    pub status: EvidenceResultStatus,
    pub scope: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct EvidenceStore {
    dir: PathBuf,
    index: Vec<EvidenceIndexEntry>,
}
impl EvidenceStore {
    pub fn open(dir: PathBuf) -> Result<Self, WorkspaceError> {
        std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
        let mut index = vec![];
        let path = dir.join("index.jsonl");
        if let Ok(text) = std::fs::read_to_string(&path) {
            for line in text.lines() {
                // A torn final line from a crash is ignored; the evidence file is authoritative.
                if let Ok(e) = serde_json::from_str::<EvidenceIndexEntry>(line) {
                    index.push(e);
                }
            }
        }
        Ok(Self { dir, index })
    }
    /// Verify that `id` and `hash` are derived from the payload.
    pub fn check_ids(ev: &Evidence) -> Result<(), WorkspaceError> {
        let (id, hash) = evidence_ids(ev).map_err(WorkspaceError::from)?;
        if ev.id != id || ev.hash != hash {
            return Err(WorkspaceError::new(
                ErrorCode::ContractSchemaInvalid,
                format!(
                    "evidence id/hash do not match its payload (expected {id}); bundle rejected as tampered"
                ),
            ));
        }
        Ok(())
    }
    /// Store a bundle. Content-derived ids make stores idempotent.
    pub fn put(&mut self, ev: &Evidence) -> Result<String, WorkspaceError> {
        Self::check_ids(ev)?;
        let path = self.dir.join(format!("{}.json", ev.id));
        let text = Json::from_serialize(ev)
            .map_err(WorkspaceError::from)?
            .to_canonical_string();
        if path.is_file() {
            return Ok(ev.id.clone());
        }
        write_atomic(&path, text.as_bytes(), true)?;
        let entry = EvidenceIndexEntry {
            id: ev.id.clone(),
            seq: ev.revision.seq,
            tree_hash: ev.revision.tree_hash.clone(),
            claim_ids: ev.claim_ids.clone(),
            kind: ev.kind,
            status: ev.result.status,
            scope: ev.scope.clone(),
        };
        let mut line = serde_json::to_string(&entry).unwrap_or_default();
        line.push('\n');
        append(&self.dir.join("index.jsonl"), line.as_bytes())?;
        self.index.push(entry);
        Ok(ev.id.clone())
    }
    /// Load and re-verify a bundle (on-disk tampering is detected here).
    pub fn get(&self, id: &str) -> Result<Evidence, WorkspaceError> {
        if !(id.len() == 67
            && id.starts_with("ev_")
            && id[3..].bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err(WorkspaceError::new(
                ErrorCode::IoNotFound,
                format!("bad evidence id {id}"),
            ));
        }
        let path = self.dir.join(format!("{id}.json"));
        let text = std::fs::read_to_string(&path).map_err(|e| io_err(&path, e))?;
        let ev: Evidence = heph_format::from_str(&text).map_err(WorkspaceError::from)?;
        if ev.id != id {
            return Err(WorkspaceError::new(
                ErrorCode::InternalInvariant,
                "evidence file name/id mismatch",
            ));
        }
        Self::check_ids(&ev)?;
        Ok(ev)
    }
    pub fn index(&self) -> &[EvidenceIndexEntry] {
        &self.index
    }
    /// Filter by any combination of keys.
    pub fn query(
        &self,
        seq: Option<u64>,
        tree_hash: Option<&str>,
        claim_id: Option<&str>,
    ) -> Vec<&EvidenceIndexEntry> {
        self.index
            .iter()
            .filter(|e| seq.is_none_or(|s| e.seq == Some(s)))
            .filter(|e| tree_hash.is_none_or(|t| e.tree_hash == t))
            .filter(|e| claim_id.is_none_or(|c| e.claim_ids.iter().any(|x| x == c)))
            .collect()
    }
}

pub(crate) fn append(path: &std::path::Path, bytes: &[u8]) -> Result<(), WorkspaceError> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| io_err(path, e))?;
    f.write_all(bytes).map_err(|e| io_err(path, e))?;
    f.sync_all().map_err(|e| io_err(path, e))
}
