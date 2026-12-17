#![forbid(unsafe_code)]
//! `heph-format`: canonical JSON reading/writing, JSON Pointer and UID
//! Pointer addressing, RFC 6902 patches with inverse operations, three-way
//! semantic merge, and the canonical hashing used for revisions and evidence.
mod json;
mod merge;
mod patch;
pub mod pointer;

pub use json::{Json, canonical_number, canonicalize, from_str, is_canonical, to_canonical_string};
pub use merge::{Conflict, ConflictKind, MergeOutcome, merge3};
pub use patch::{Applied, PatchOp, PatchOptions, apply_patch, diff};
pub use pointer::{entity_target, format_pointer, index_pointer, parse_pointer, uid_pointer};

use heph_schema::{ErrorCode, Evidence, Revision};
use serde::{Deserialize, Serialize};

/// Structured error carrying a stable `HEPH-*` code, a pointer and, for
/// patches, the index of the failing operation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatError {
    pub code: ErrorCode,
    pub message: String,
    pub pointer: Option<String>,
    pub op: Option<usize>,
}
impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", code_str(&self.code), self.message)?;
        if let Some(p) = &self.pointer {
            write!(f, " at {p}")?;
        }
        if let Some(i) = self.op {
            write!(f, " (op #{i})")?;
        }
        Ok(())
    }
}
impl std::error::Error for FormatError {}
impl FormatError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            pointer: None,
            op: None,
        }
    }
    pub fn at(mut self, pointer: impl Into<String>) -> Self {
        self.pointer = Some(pointer.into());
        self
    }
    pub fn with_op(mut self, op: usize) -> Self {
        self.op = Some(op);
        self
    }
    /// Map a serde error onto the contract error codes.
    pub fn from_serde(e: &serde_json::Error) -> Self {
        let msg = e.to_string();
        let code = if msg.contains("unknown field") || msg.contains("unknown variant") {
            ErrorCode::ContractUnknownField
        } else if msg.contains("missing field") {
            ErrorCode::ContractMissingField
        } else if msg.contains("invalid type") {
            ErrorCode::ContractTypeMismatch
        } else if msg.contains("invalid entity UID") {
            ErrorCode::ContractBadUid
        } else {
            ErrorCode::ContractSchemaInvalid
        };
        Self::new(code, msg)
    }
    pub fn code_str(&self) -> String {
        code_str(&self.code)
    }
}
/// `ErrorCode` → `"HEPH-…"`.
pub fn code_str(code: &ErrorCode) -> String {
    serde_json::to_value(code)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| format!("{code:?}"))
}

/// Lowercase hex.
pub fn hex(bytes: &[u8]) -> String {
    const D: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(D[(b >> 4) as usize] as char);
        s.push(D[(b & 15) as usize] as char);
    }
    s
}
/// Parse lowercase/uppercase hex of exactly `N` bytes.
pub fn unhex<const N: usize>(s: &str) -> Option<[u8; N]> {
    if s.len() != N * 2 {
        return None;
    }
    let mut out = [0u8; N];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}
/// `"blake3:<hex>"` tag for a digest.
pub fn blake3_tag(digest: &[u8; 32]) -> String {
    format!("blake3:{}", hex(digest))
}
/// Parse a `"blake3:<hex>"` tag.
pub fn parse_blake3_tag(s: &str) -> Option<[u8; 32]> {
    unhex(s.strip_prefix("blake3:")?)
}
/// BLAKE3 of raw bytes.
pub fn blake3(bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(bytes).as_bytes()
}
/// The all-zero parent hash of the first revision.
pub fn zero_hash() -> String {
    blake3_tag(&[0; 32])
}

/// Canonical payload of a typed value with the given top-level members removed.
pub fn canonical_payload<T: Serialize>(value: &T, exclude: &[&str]) -> Result<Json, FormatError> {
    let mut j = Json::from_serialize(value)?;
    for k in exclude {
        j.remove(k);
    }
    Ok(j)
}

/// Evidence digest: BLAKE3 over the canonical payload without `id`, `hash`
/// and `signature`. `id = "ev_" + hex`, `hash = "blake3:" + hex`, and the
/// Ed25519 signature covers the raw 32 digest bytes.
pub fn evidence_digest(ev: &Evidence) -> Result<[u8; 32], FormatError> {
    Ok(canonical_payload(ev, &["id", "hash", "signature"])?.canonical_hash())
}
/// `(id, hash)` derived from the evidence payload.
pub fn evidence_ids(ev: &Evidence) -> Result<(String, String), FormatError> {
    let d = evidence_digest(ev)?;
    Ok((format!("ev_{}", hex(&d)), blake3_tag(&d)))
}
/// Revision hash: canonical record without `revisionHash` and `evidence`.
pub fn revision_hash(rev: &Revision) -> Result<String, FormatError> {
    Ok(blake3_tag(
        &canonical_payload(rev, &["revisionHash", "evidence"])?.canonical_hash(),
    ))
}

#[cfg(test)]
mod tests;
