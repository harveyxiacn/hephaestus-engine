# heph-wasm

JSON-in / JSON-out WebAssembly facade over the deterministic Hephaestus kernel
(`heph_sim::World` + `heph_spatial`). The payloads mirror `@heph/api` and
`@heph/three-bridge`'s `WasmBridgeAdapter` (`Frame`, `Pose`, `BridgeEvent`).

On `wasm32-unknown-unknown` the crate builds as a `cdylib` and exports
`WasmWorld` and its methods through `wasm-bindgen`
(`WasmWorld.from_json(projectJson, sceneJson)`); on native targets the same
methods are plain Rust for tests and tooling.

## API

| Method | Returns | Notes |
| --- | --- | --- |
| `WasmWorld::from_json(project_json, scene_json)` | `Result<WasmWorld, String>` | Parses `ProjectManifest` + `SceneDoc`, normalizes advisory fields (see below), registers the spatial/XR system. |
| `step_json(input_json)` | `Result<String, String>` | Advances 1 tick; JSON `{ treeHash, tick, digest, poses, events }`. Atomic on error. |
| `step_n(ticks, input_json)` | `Result<String, String>` | Advances `ticks` ticks with one input template; returns final frame + accumulated events. Atomic: any failing tick rolls back the whole call. `ticks == 0` returns the current state. |
| `get_frame_json()` | `String` | Current `Frame` `{ treeHash, tick, digest, poses }`. |
| `snapshot_bytes()` | `Result<Vec<u8>, String>` | Portable snapshot (`HEPHSNAP` magic + JSON payload: normalized project/scene + input journal + tick/digest). |
| `restore_bytes(bytes)` | `Result<(), String>` | Rebuilds and replays the journal, verifies tick and digest bit-for-bit, rejects snapshots from another initial state. Atomic on error. |
| `raycast_json(ox, oy, oz, dx, dy, dz, max_dist)` | `String` | `{"hit":true,"tick","uid","entityId","distance","point"}` or `{"hit":false,"tick"}`; non-finite args return `{"hit":false,"error"}`. |
| `digest_hex()` | `String` | Lowercase hex of the kernel's 32-byte tick-chain digest. |
| `tick_str()` | `String` | Current tick as a decimal string. |

### Frame contract

* `tick` is always a decimal string (JS `Number` precision safe).
* `treeHash` = Blake3-256 hex of `uid>parent|uid>parent...` over `poses`, byte
  identical to `treeHashOf` in `packages/@heph/three-bridge/src/local/digest.ts`.
* `digest` = kernel tick-chain digest (`World::digest`), hex.
* `poses` has one entry per scene entity in declaration order:
  `{ uid, parent, pos: [x,y,z], rot: [x,y,z,w], scale: [x,y,z] }`.
* `events` (from `step_json` / `step_n`) are `BridgeEvent` objects
  `{ tick, kind, message, data }` with kinds `trigger.enter`, `trigger.exit`,
  `xr.grab`, `xr.release`, `xr.select`.

### `input_json`

Empty string / `null` / `{}` means a default tick input. Otherwise an object:

```json
{
  "tick": "12",
  "actions": ["jump"],
  "axes": [1.0, 0.0, 0.0],
  "xr": { "...": "XRInputFrame JSON (heph-schema)" },
  "hold": { "accelerate": 1.0, "drift": false }
}
```

* `tick`: optional; number or decimal string. Must equal the current world tick
  (for `step_n`, it must equal the first tick and increments by one per step).
* `actions`: `u64` bitmask, array of names, or `{ name: bool | number }`.
* `axes`: array of at most 8 values or `{ axisName: number }`. Normalized values
  are game-space floats converted to Q32.32 `Fix32`; integer values with
  `|v| > 1024` are treated as raw Q32.32 values (serialized `InputFrame`
  round-trip).
* `xr`: `XRInputFrame` object (or a JSON string containing one).
* Shorthand keys (top level or inside `hold`): numeric axis aliases
  (`axis0`..`axis7`, `accelerate`/`throttle`/`move_x` → 0, `brake`/`move_y` → 1,
  `steer`/`turn` → 2, `drift`/`jump` → 3, `reset`/`interact` → 4, `pause` → 5,
  `select` → 6, `squeeze` → 7) and boolean/numeric action names (`accelerate`,
  `brake`, `steer`, `drift`, `reset`, `pause`, `move_x`, `move_y`, `jump`,
  `interact`, `select`, `squeeze`, `teleport`, `turn`, `menu`; unknown names get
  a stable Blake3-derived bit in `32..64`).

## Project/scene normalization

`heph_sim` deliberately rejects features it does not implement and performs no
asset I/O. `from_json` therefore rewrites two advisory flags before loading so
real project files such as `examples/*` load directly:

* `sim.physics.ccd == true` and `rigidBody.ccd == true` → `false` (CCD is not
  part of the deterministic kernel).
* `tilemap2d.collision == true` → `false` (solid cells are host-resolved via
  `heph_sim::expand_tiles`; the JSON facade has no filesystem access). Bundled
  examples carry explicit static colliders for their floors.

All other validation is left to the kernel; invalid documents still return
errors.

## Build and test

```sh
cargo test -p heph-wasm
cargo clippy -p heph-wasm --all-targets -- -D warnings
cargo check -p heph-wasm --target wasm32-unknown-unknown
cargo build -p heph-wasm --release --target wasm32-unknown-unknown   # emits heph_wasm.wasm
```
