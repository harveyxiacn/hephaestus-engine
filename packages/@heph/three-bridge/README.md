# @heph/three-bridge

Read-only Three.js projection of a Hephaestus world (2D · 3D · VR · AR · MR).

```ts
import { HephThreeBridge, LocalSimAdapter, DaemonBridgeAdapter } from '@heph/three-bridge';

const bridge = new HephThreeBridge({ container, mode: '3d' });          // renderer.xr.enabled = true
await bridge.useAdapter(new LocalSimAdapter({ scene: 'kart' }));        // offline, deterministic
// or: new DaemonBridgeAdapter({ baseUrl: 'http://127.0.0.1:47610', token })  → /v1/scene/snapshot, /v1/step, /v1/ws/bridge
// or: new WasmBridgeAdapter({ init: () => loadHephWasm() })               → heph-wasm Bridge ABI
bridge.setMode('vr');                      // '2d' | '3d' | 'vr' | 'ar' | 'mr'
document.body.append(bridge.createXRButton('vr'));
bridge.onSelect((uid) => console.log(uid)); // cosmetic picking only
bridge.dispose();                           // releases every GPU resource it created
```

`three` is a peer dependency. A host-supplied `renderer` is never disposed by the bridge.
