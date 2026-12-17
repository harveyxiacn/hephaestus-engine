export { HephThreeBridge } from './HephThreeBridge';
export type { HephThreeBridgeOptions, BridgeStats, XRSessionState } from './HephThreeBridge';

export type {
  AdapterKind,
  AdapterStatus,
  BridgeAdapter,
  PatchOptions,
  PatchOutcome,
  SceneListing,
  SceneSnapshot,
  Unsubscribe,
} from './adapters/types';
export { Emitter } from './adapters/types';
export { LocalSimAdapter } from './adapters/local';
export type { LocalSimOptions } from './adapters/local';
export { DaemonBridgeAdapter } from './adapters/daemon';
export type { DaemonOptions } from './adapters/daemon';
export { WasmBridgeAdapter } from './adapters/wasm';
export type { HephWasmModule, HephWasmWorld, WasmOptions } from './adapters/wasm';

export { XRSimulator, XRRealInput, quantizePose, isXRModeSupported } from './xr';
export type { SimDevice, XRSimulatorState } from './xr';

export { applyPatch, invertPatch, previewPatch, getByPointer, parsePointer, toPointer } from './jsonPatch';
export type { PatchDiffLine } from './jsonPatch';
export { lerp, lerpVec3, slerpQuat, lerpPose, quatFromAxisAngle, quatMul, quatRotateVec3, quantize } from './math';
export { blake3Hex, digestOf, treeHashOf, makeFrame } from './local/digest';
export { SCENARIOS } from './local/scenarios';
export { ResourceCache } from './sceneBuilder';
export {
  GlbAsset,
  loadGlbFromArrayBuffer,
  loadGlbFromUrl,
  validateGlbHeader,
  computeGlbStats,
  setGroupWireframe,
  disposeGroup,
} from './glb';
export type { GlbStats, GlbHeader } from './glb';



