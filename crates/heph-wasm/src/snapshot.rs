//! Portable snapshot encoding for [`crate::WasmWorld`].
//!
//! `heph_sim::World::snapshot()` is an in-process `Clone`, not a serializable
//! type. Because the kernel is fully deterministic, a portable snapshot is the
//! normalized `(project, scene)` pair plus the journal of applied
//! [`heph_core::InputFrame`]s. Restoring rebuilds the world from those inputs
//! and verifies that the replayed tick and digest match the recorded values
//! bit-for-bit before committing.
//!
//! The payload is JSON (not bincode): the schema types use
//! `skip_serializing_if`, enums and `serde_json::Value` fields, which bincode's
//! non-self-describing format cannot round-trip. All simulation values are
//! integers, fixed-point `Fix32` integers or `f32`/`f64` serialized with
//! round-trip-exact shortest representations, so JSON is lossless here.

use heph_core::InputFrame;
use heph_schema::{ProjectManifest, SceneDoc};
use serde::{Deserialize, Serialize};

pub(crate) const MAGIC: &[u8; 8] = b"HEPHSNAP";
pub(crate) const VERSION: u32 = 1;
/// Upper bound on accepted snapshot payloads (defensive guard against reading
/// corrupted / hostile blobs via the JSON facade).
pub(crate) const MAX_SNAPSHOT_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SnapshotData {
    pub version: u32,
    pub project: ProjectManifest,
    pub scene: SceneDoc,
    pub inputs: Vec<InputFrame>,
    pub tick: u64,
    pub digest: [u8; 32],
}

pub(crate) fn encode(data: &SnapshotData) -> Result<Vec<u8>, String> {
    let payload =
        serde_json::to_vec(data).map_err(|e| format!("failed to encode snapshot: {e}"))?;
    let mut bytes = Vec::with_capacity(MAGIC.len() + payload.len());
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&payload);
    Ok(bytes)
}

pub(crate) fn decode(bytes: &[u8]) -> Result<SnapshotData, String> {
    if bytes.len() > MAX_SNAPSHOT_BYTES {
        return Err("invalid snapshot: payload too large".to_string());
    }
    let payload = bytes
        .strip_prefix(MAGIC.as_slice())
        .ok_or_else(|| "invalid snapshot: bad magic".to_string())?;
    let data: SnapshotData =
        serde_json::from_slice(payload).map_err(|e| format!("invalid snapshot payload: {e}"))?;
    if data.version != VERSION {
        return Err(format!("unsupported snapshot version {}", data.version));
    }
    if data.inputs.len() as u64 != data.tick {
        return Err("corrupt snapshot: tick does not match input journal".to_string());
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_magic_and_version_are_rejected() {
        assert!(decode(b"not-a-snapshot").is_err());
        let data = SnapshotData {
            version: VERSION + 1,
            project: serde_json::from_str(
                r#"{"formatVersion":1,"id":"p","name":"p","version":"0.1.0","startScene":"s","sim":{"fixedHz":60,"determinism":"strict","simContract":"1"}}"#,
            )
            .unwrap(),
            scene: serde_json::from_str(r#"{"formatVersion":1,"id":"scene/x","entities":[]}"#)
                .unwrap(),
            inputs: vec![],
            tick: 0,
            digest: [0; 32],
        };
        let bytes = encode(&data).unwrap();
        assert!(decode(&bytes).unwrap_err().contains("version"));
    }
}
