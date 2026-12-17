#![forbid(unsafe_code)]
//! WASM bridge facade for the deterministic Hephaestus kernel.
//!
//! [`WasmWorld`] is a pure-Rust, JSON-in / JSON-out wrapper around
//! [`heph_sim::World`] + [`heph_spatial`]. It mirrors the `Frame` / `Pose` /
//! `BridgeEvent` payloads of `@heph/api` and `@heph/three-bridge`'s
//! `WasmBridgeAdapter`:
//!
//! * `tick` is always a decimal string so JavaScript `Number` precision cannot
//!   truncate long-running worlds.
//! * `treeHash` is computed exactly like `treeHashOf` in
//!   `packages/@heph/three-bridge/src/local/digest.ts` (Blake3-256 over
//!   `uid>parent|uid>parent...`).
//! * `digest` is the kernel's own tick-chain digest
//!   ([`heph_sim::World::digest`]), lowercase Blake3-256 hex; it is bit-for-bit
//!   reproducible across native and wasm builds for the same inputs.
//!
//! On `wasm32` the type and its methods are exported through `wasm-bindgen`;
//! on native targets the same methods are plain Rust for tests and tooling.
//!
//! ## Project/scene normalization
//!
//! The kernel intentionally rejects features it does not implement and does no
//! asset I/O. To let real project files (including the examples in
//! `examples/`) load through a JSON-only facade, [`WasmWorld::from_json`]
//! normalizes two advisory fields before handing the documents to the kernel:
//!
//! * `sim.physics.ccd = true` (project) and `rigidBody.ccd = true` (entity)
//!   are rewritten to `false` — continuous collision detection is not part of
//!   the deterministic kernel.
//! * `tilemap2d.collision = true` is rewritten to `false` — tile solid cells
//!   are host-resolved in the kernel (`heph_sim::expand_tiles`); the JSON
//!   facade has no filesystem access to the referenced tilemap file. Scenes
//!   are expected to carry explicit static colliders (as the bundled examples
//!   do).
//!
//! Everything else is passed through unchanged; invalid manifests or scenes
//! still fail with an `Err` string.

mod frame;
mod input;
mod snapshot;

use frame::{FrameView, StepView};
use heph_core::InputFrame;
use heph_math::{DF32, Vec3};
use heph_schema::{ProjectManifest, SceneDoc};
use heph_sim::World;
use input::InputTemplate;
use snapshot::SnapshotData;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

/// Deterministic world facade shared by native Rust callers and the browser.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct WasmWorld {
    world: World,
    project: ProjectManifest,
    scene: SceneDoc,
    input_log: Vec<InputFrame>,
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
impl WasmWorld {
    /// Loads a project manifest and scene document (both JSON strings).
    ///
    /// The spatial (XR) system is registered on every world; for scenes
    /// without XR content it is a deterministic no-op.
    pub fn from_json(project_json: &str, scene_json: &str) -> Result<WasmWorld, String> {
        let mut project: ProjectManifest = serde_json::from_str(project_json)
            .map_err(|e| format!("invalid project manifest: {e}"))?;
        let mut scene: SceneDoc =
            serde_json::from_str(scene_json).map_err(|e| format!("invalid scene: {e}"))?;
        normalize_project(&mut project);
        normalize_scene(&mut scene);
        let mut world =
            World::from_project(&project, &scene).map_err(|e| format!("world load failed: {e}"))?;
        heph_spatial::register(&mut world);
        Ok(WasmWorld {
            world,
            project,
            scene,
            input_log: Vec::new(),
        })
    }

    /// Advances exactly one tick using `input_json` and returns
    /// `{ treeHash, tick, digest, poses, events }`.
    ///
    /// `tick` is the committed tick after the step (a decimal string). The
    /// step is atomic: on any error the world is left untouched.
    pub fn step_json(&mut self, input_json: &str) -> Result<String, String> {
        let template = InputTemplate::parse(input_json)?;
        let view = self.apply_steps(1, &template)?;
        serde_json::to_string(&view).map_err(|e| format!("failed to encode step result: {e}"))
    }

    /// Advances `ticks` ticks, applying the same input template each tick.
    ///
    /// Returns the final frame plus every event emitted across the range
    /// (`{ treeHash, tick, digest, poses, events }`). If any tick fails, all
    /// ticks in this call are rolled back. `ticks == 0` returns the current
    /// state with an empty event list.
    pub fn step_n(&mut self, ticks: u32, input_json: &str) -> Result<String, String> {
        let template = InputTemplate::parse(input_json)?;
        let view = self.apply_steps(ticks, &template)?;
        serde_json::to_string(&view).map_err(|e| format!("failed to encode step result: {e}"))
    }

    /// Exports the current committed frame as
    /// `{ treeHash, tick, digest, poses }`.
    pub fn get_frame_json(&self) -> String {
        let poses = frame::poses(&self.world);
        let view = FrameView {
            tree_hash: frame::tree_hash(&poses),
            tick: self.world.tick().to_string(),
            digest: frame::hex(&self.world.digest()),
            poses,
        };
        serde_json::to_string(&view).unwrap_or_else(|_| "{}".to_string())
    }

    /// Encodes a portable snapshot of the current world state.
    pub fn snapshot_bytes(&self) -> Result<Vec<u8>, String> {
        let data = SnapshotData {
            version: snapshot::VERSION,
            project: self.project.clone(),
            scene: self.scene.clone(),
            inputs: self.input_log.clone(),
            tick: self.world.tick(),
            digest: self.world.digest(),
        };
        snapshot::encode(&data)
    }

    /// Restores a snapshot previously produced by [`WasmWorld::snapshot_bytes`].
    ///
    /// The snapshot must belong to the same initial world state as `self`
    /// (same kernel initial digest). The restore is atomic: on any error the
    /// world is left untouched.
    pub fn restore_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        let data = snapshot::decode(bytes)?;
        let mut world = World::from_project(&data.project, &data.scene)
            .map_err(|e| format!("snapshot world rejected: {e}"))?;
        heph_spatial::register(&mut world);
        if world.initial_digest() != self.world.initial_digest() {
            return Err("snapshot belongs to another initial state".to_string());
        }
        for input in &data.inputs {
            world
                .step(input.clone())
                .map_err(|e| format!("snapshot replay failed: {e}"))?;
        }
        if world.tick() != data.tick || world.digest() != data.digest {
            return Err(
                "corrupt snapshot: replayed state does not match recorded digest".to_string(),
            );
        }
        self.world = world;
        self.input_log = data.inputs;
        Ok(())
    }

    /// Casts a ray against the world's colliders (trigger shapes included,
    /// matching [`heph_sim::World::raycast`]).
    ///
    /// Returns `{"hit": true, "tick", "uid", "entityId", "distance", "point"}`
    /// on a hit or `{"hit": false, "tick"}` otherwise. Non-finite arguments
    /// yield `{"hit": false, "error": ...}`.
    #[allow(clippy::too_many_arguments)]
    pub fn raycast_json(
        &self,
        origin_x: f32,
        origin_y: f32,
        origin_z: f32,
        dir_x: f32,
        dir_y: f32,
        dir_z: f32,
        max_dist: f32,
    ) -> String {
        let params = [origin_x, origin_y, origin_z, dir_x, dir_y, dir_z, max_dist];
        if params.iter().any(|v| !v.is_finite()) {
            return serde_json::json!({"hit": false, "error": "non-finite raycast parameter"})
                .to_string();
        }
        let origin = Vec3::new(origin_x, origin_y, origin_z);
        let direction = Vec3::new(dir_x, dir_y, dir_z);
        let tick = self.world.tick().to_string();
        let out = match self.world.raycast(origin, direction, DF32::from(max_dist)) {
            Some(hit) => serde_json::json!({
                "hit": true,
                "tick": tick,
                "uid": self.world.ids().uid(hit.id),
                "entityId": hit.id.0,
                "distance": hit.distance.to_f32(),
                "point": hit.point.to_array(),
            }),
            None => serde_json::json!({"hit": false, "tick": tick}),
        };
        out.to_string()
    }

    /// Lowercase hex of the kernel's current tick-chain digest (32 bytes).
    pub fn digest_hex(&self) -> String {
        frame::hex(&self.world.digest())
    }

    /// Current committed tick as a decimal string.
    pub fn tick_str(&self) -> String {
        self.world.tick().to_string()
    }
}

impl std::fmt::Debug for WasmWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WasmWorld")
            .field("tick", &self.world.tick())
            .field("digest", &self.digest_hex())
            .finish()
    }
}

impl WasmWorld {
    fn apply_steps(&mut self, ticks: u32, template: &InputTemplate) -> Result<StepView, String> {
        let saved_world = self.world.clone();
        let saved_log_len = self.input_log.len();
        let mut events = Vec::new();
        for index in 0..u64::from(ticks) {
            if let Err(error) = self.step_one(template, index, &mut events) {
                self.world = saved_world;
                self.input_log.truncate(saved_log_len);
                return Err(error);
            }
        }
        let poses = frame::poses(&self.world);
        Ok(StepView {
            tree_hash: frame::tree_hash(&poses),
            tick: self.world.tick().to_string(),
            digest: frame::hex(&self.world.digest()),
            poses,
            events,
        })
    }

    fn step_one(
        &mut self,
        template: &InputTemplate,
        index: u64,
        events: &mut Vec<frame::EventView>,
    ) -> Result<(), String> {
        let tick = self.world.tick();
        let input = template.frame_at(tick, index)?;
        self.world
            .step(input.clone())
            .map_err(|e| format!("tick {tick} failed: {e}"))?;
        self.input_log.push(input);
        events.extend(frame::events(&self.world, self.world.tick()));
        Ok(())
    }
}

fn normalize_project(project: &mut ProjectManifest) {
    if let Some(physics) = project.sim.physics.as_mut()
        && physics.ccd == Some(true)
    {
        physics.ccd = Some(false);
    }
}

fn normalize_scene(scene: &mut SceneDoc) {
    for entity in &mut scene.entities {
        let components = &mut entity.components;
        if let Some(body) = components.rigid_body.as_mut()
            && body.ccd == Some(true)
        {
            body.ccd = Some(false);
        }
        if let Some(tilemap) = components.tilemap2d.as_mut()
            && tilemap.collision == Some(true)
        {
            tilemap.collision = Some(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROJECT: &str = r#"{
        "formatVersion": 1,
        "id": "com.example.test",
        "name": "test",
        "version": "0.1.0",
        "startScene": "scenes/main.scene.json",
        "sim": { "fixedHz": 60, "determinism": "strict", "simContract": "1" }
    }"#;

    const SCENE: &str = r#"{
        "formatVersion": 1,
        "id": "scene/test",
        "entities": [
            { "uid": "ent_00000001", "transform": { "pos": [0, 5, 0] }, "components": {
                "rigidBody": { "kind": "dynamic", "mass": 1 },
                "collider": { "shape": "box", "size": [1, 1, 1] }
            } },
            { "uid": "ent_00000002", "transform": { "pos": [0, -0.5, 0] }, "components": {
                "collider": { "shape": "box", "size": [10, 1, 10] }
            } }
        ]
    }"#;

    #[test]
    fn facade_matches_direct_kernel_digest() {
        let mut facade = WasmWorld::from_json(PROJECT, SCENE).unwrap();
        let project: ProjectManifest = serde_json::from_str(PROJECT).unwrap();
        let scene: SceneDoc = serde_json::from_str(SCENE).unwrap();
        let mut direct = World::from_project(&project, &scene).unwrap();
        heph_spatial::register(&mut direct);
        assert_eq!(facade.world.digest(), direct.digest());
        for tick in 0..30u64 {
            let template = InputTemplate::parse(r#"{"axes": [0.5]}"#).unwrap();
            let input = template.frame_at(tick, 0).unwrap();
            direct.step(input).unwrap();
            facade.step_json(r#"{"axes": [0.5]}"#).unwrap();
            assert_eq!(facade.world.digest(), direct.digest());
            assert_eq!(facade.tick_str(), tick.saturating_add(1).to_string());
        }
    }

    #[test]
    fn normalization_flags_bad_documents_and_atomic_restore() {
        assert!(WasmWorld::from_json("{", SCENE).is_err());
        assert!(WasmWorld::from_json(PROJECT, "{").is_err());
        assert!(
            WasmWorld::from_json(
                r#"{"formatVersion":1,"id":"p","name":"p","version":"0","startScene":"s","sim":{"fixedHz":60,"determinism":"strict","simContract":"2"}}"#,
                SCENE
            )
            .is_err()
        );
        let mut world = WasmWorld::from_json(PROJECT, SCENE).unwrap();
        let snapshot = world.snapshot_bytes().unwrap();
        world.step_n(5, "{}").unwrap();
        let digest = world.digest_hex();
        let frame = world.get_frame_json();
        assert!(world.restore_bytes(b"garbage").is_err());
        assert!(
            world
                .restore_bytes(&snapshot[..snapshot.len() / 2])
                .is_err()
        );
        assert_eq!(world.digest_hex(), digest);
        assert_eq!(world.get_frame_json(), frame);
        world.restore_bytes(&snapshot).unwrap();
        assert_eq!(world.tick_str(), "0");
        assert_eq!(world.restore_bytes(&snapshot), Ok(()));
    }
}
