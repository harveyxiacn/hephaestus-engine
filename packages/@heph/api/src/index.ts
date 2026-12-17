/**
 * @heph/api — Hephaestus engine contract types.
 *
 * Mirrors docs/architecture/13-xr-spatial-and-web-threejs.md and
 * docs/delivery/04-mvp-implementation-blueprint.md §7.
 * Types only (plus two identity helpers): zero runtime dependencies.
 */

// ───────────────────────────── primitives ─────────────────────────────

export type Vec2 = [number, number];
export type Vec3 = [number, number, number];
/** Quaternion, [x, y, z, w]. */
export type Quat = [number, number, number, number];
/** Entity id, `ent_…`. */
export type Uid = string;
/** `#rrggbb` */
export type ColorHex = string;

/** The five presentations of one deterministic world. */
export type PresentationMode = '2d' | '3d' | 'vr' | 'ar' | 'mr';
export type XRMode = 'vr' | 'ar' | 'mr';

// ───────────────────────────── project manifest ─────────────────────────────

export interface ProjectManifest {
  formatVersion: 1;
  id: string;
  name: string;
  displayName?: string;
  version: string;
  startScene: string;
  sim: {
    fixedHz: number;
    determinism: 'strict' | 'relaxed';
    simContract: string;
    maxTicksPerFrame?: number;
    physics?: Record<string, unknown>;
  };
  render?: { tier?: string; antiAliasing?: string; tonemap?: string; [k: string]: unknown };
  presentation?: PresentationConfig;
  net?: Record<string, unknown>;
  layers?: Record<string, number>;
  input?: string;
  export?: { targets: string[]; smoke?: { ticks: number; inputs?: string } };
  contentHashAlgorithm?: 'blake3-256';
  [k: string]: unknown;
}

export interface PresentationConfig {
  /** Default presentation when the host does not choose. */
  default: PresentationMode;
  /** Modes the project supports; capability negotiation clamps to this. */
  supported: PresentationMode[];
  xr?: {
    requiredFeatures?: string[];
    optionalFeatures?: string[];
    referenceSpace?: 'local' | 'local-floor' | 'bounded-floor' | 'viewer';
    fallbacks?: Record<string, string>;
  };
}

// ───────────────────────────── scene / entity ─────────────────────────────

export interface TransformDoc {
  pos: Vec3;
  rot: Quat;
  scale: Vec3;
}

export interface EnvironmentDoc {
  preset?: string;
  timeOfDayS?: number;
  background?: ColorHex;
  sun?: { azimuthDeg: number; elevationDeg: number; intensity: number };
  fog?: { density: number; color: ColorHex; heightFalloff?: number };
  wind?: { dirDeg: number; speedMs: number };
  weather?: string;
  exposure?: { mode: 'auto' | 'fixed'; tonemap?: string };
}

export interface SceneDoc {
  formatVersion: 1;
  id: string;
  name: string;
  /** Which space the scene lives in: XZ-ground 3D, or XY-plane 2D. */
  dimension?: '2d' | '3d';
  /** Preferred presentation for this scene. */
  presentation?: PresentationMode;
  entities: EntityDoc[];
  environment?: EnvironmentDoc;
  world?: string;
}

export interface EntityDoc {
  uid: Uid;
  name: string;
  parent: Uid | null;
  tags?: string[];
  active?: boolean;
  transform: TransformDoc;
  components: ComponentSet;
}

// ───────────────────────────── components ─────────────────────────────

export type PrimitiveKind = 'box' | 'sphere' | 'cylinder' | 'cone' | 'plane' | 'torus' | 'capsule';

export interface MaterialDoc {
  color: ColorHex;
  metalness?: number;
  roughness?: number;
  emissive?: ColorHex;
  emissiveIntensity?: number;
  opacity?: number;
  wireframe?: boolean;
}

/** 3D: parametric primitive mesh. `size` meaning depends on `kind`. */
export interface PrimitiveMeshComponent {
  kind: PrimitiveKind;
  /** box: [w,h,d] · sphere: [r] · cylinder/cone: [rTop|r, h, rBottom?] · plane: [w,d] · torus: [R, r] · capsule: [r, len] */
  size: number[];
  material: MaterialDoc;
  castShadow?: boolean;
  receiveShadow?: boolean;
}

export interface LightComponent {
  kind: 'directional' | 'point' | 'spot' | 'ambient' | 'hemisphere';
  color: ColorHex;
  intensity: number;
  range?: number;
  angleDeg?: number;
  castShadow?: boolean;
  groundColor?: ColorHex;
}

export interface CameraComponent {
  fovDeg: number;
  near: number;
  far: number;
  active?: boolean;
  priority?: number;
}

export interface Camera2DComponent {
  /** Visible world height in 2D units. */
  orthoHeight: number;
  near?: number;
  far?: number;
  active?: boolean;
  priority?: number;
  background?: ColorHex;
}

export interface GridComponent {
  size: number;
  divisions: number;
  color?: ColorHex;
  centerColor?: ColorHex;
}

export interface VehicleComponent {
  preset: string;
  assists?: Record<string, number>;
  /** Cosmetic wheel hints (the sim owns the actual dynamics). */
  wheels?: Array<{ pos: Vec3; radius: number; steered?: boolean; driven?: boolean }>;
}

export interface RigidBodyComponent {
  kind: 'static' | 'dynamic' | 'kinematic';
  mass?: number;
  gravityScale?: number;
  angularDamping?: number;
}

export interface Sprite2DComponent {
  /** `procedural:<name>` for built-in generated art, or an asset ref. */
  texture: string;
  size: Vec2;
  color?: ColorHex;
  flipX?: boolean;
  /** Stable draw order (low → back). */
  order: number;
  opacity?: number;
}

export interface Tilemap2DComponent {
  tileSize: number;
  columns: number;
  rows: number;
  /** Row-major, top row first; 0 = empty. */
  tiles: number[];
  /** tile id → color */
  palette: Record<string, ColorHex>;
  order: number;
}

export interface XRRigComponent {
  referenceSpace: 'local' | 'local-floor' | 'bounded-floor';
  grantedCaps?: string[];
}

export interface XRControllerComponent {
  hand: 'left' | 'right' | 'head';
  /** Show ray + grip gizmo. */
  ray?: boolean;
}

export interface XRInteractableComponent {
  mode: 'grab' | 'poke' | 'gaze';
  /** Grab radius in meters. */
  radius?: number;
}

export interface BehaviourComponent {
  script: string;
  params?: Record<string, unknown>;
}

export interface ColliderComponent {
  shape: 'box' | 'sphere' | 'capsule';
  size: number[];
  isTrigger?: boolean;
  layers?: string[];
  mask?: string[];
}

export interface ComponentSet {
  primitiveMesh?: PrimitiveMeshComponent;
  light?: LightComponent;
  camera?: CameraComponent;
  camera2d?: Camera2DComponent;
  grid?: GridComponent;
  vehicle?: VehicleComponent;
  rigidBody?: RigidBodyComponent;
  collider?: ColliderComponent;
  sprite2d?: Sprite2DComponent;
  tilemap2d?: Tilemap2DComponent;
  xrRig?: XRRigComponent;
  xrController?: XRControllerComponent;
  xrInteractable?: XRInteractableComponent;
  behaviour?: BehaviourComponent;
  [custom: string]: unknown;
}

// ───────────────────────────── frames ─────────────────────────────

/** Committed local transform of one entity at one tick. */
export interface Pose {
  uid: Uid;
  parent: Uid | null;
  pos: Vec3;
  rot: Quat;
  scale: Vec3;
}

/** One committed tick. `tick` is a decimal string to survive JS integer precision. */
export interface Frame {
  treeHash: string;
  tick: string;
  digest: string;
  poses: Pose[];
}

export interface BridgeEvent {
  tick: string;
  kind: string;
  message: string;
  data?: Record<string, unknown>;
}

// ───────────────────────────── XR input ─────────────────────────────

export type XRCap =
  | '6dof' | 'controllers' | 'hands' | 'eyeGaze' | 'passthrough' | 'planes'
  | 'mesh' | 'anchors' | 'hitTest' | 'depth' | 'lightEstimation' | 'domOverlay' | 'haptics';

export interface XRPose {
  pos: Vec3;
  rot: Quat;
}

export interface XRHandInput {
  handedness: 'left' | 'right';
  /** Grip space pose, quantized to 1e-4 m / 1e-5 unit quaternion by the collector. */
  grip: XRPose;
  /** Target-ray (aim) pose. */
  aim: XRPose;
  trigger: number;
  squeeze: number;
  thumbstick: Vec2;
  buttons: number;
  pinch?: number;
}

/** Quantized, recordable XR input for one tick. Sim never sees raw device data. */
export interface XRInputFrame {
  tick: string;
  session: { mode: XRMode | 'none'; synthetic: boolean; grantedCaps: XRCap[] };
  head: XRPose;
  hands: XRHandInput[];
  gaze?: { origin: Vec3; dir: Vec3 };
}

// ───────────────────────────── patch (RFC 6902) ─────────────────────────────

export type JsonPatchOp =
  | { op: 'add'; path: string; value: unknown }
  | { op: 'remove'; path: string }
  | { op: 'replace'; path: string; value: unknown }
  | { op: 'move'; from: string; path: string }
  | { op: 'copy'; from: string; path: string }
  | { op: 'test'; path: string; value: unknown };

export interface PatchResult {
  ok: boolean;
  dryRun: boolean;
  applied: number;
  revision?: number;
  digest?: string;
  error?: string;
}

// ───────────────────────────── bridge contract ─────────────────────────────

/** Unified bridge surface from the blueprint (§7). */
export interface Bridge {
  load(scene: SceneDoc): Promise<void>;
  present(previous: Frame, current: Frame, alpha: number): void;
  dispose(): void;
}

// ───────────────────────────── scripting helpers ─────────────────────────────

export interface BehaviourContext {
  readonly tick: bigint;
  readonly dt: number;
  readonly entity: EntityDoc;
  readonly params: Readonly<Record<string, unknown>>;
  emit(kind: string, data?: Record<string, unknown>): void;
  /** Reads the *recorded* capability grant — replay-safe. */
  readonly xr: { has(cap: XRCap): boolean; input(): XRInputFrame | undefined };
}

export interface BehaviourDef<S = unknown> {
  readonly kind: 'behaviour';
  name: string;
  init?(ctx: BehaviourContext): S;
  update(ctx: BehaviourContext, state: S): S | void;
}

export interface SystemContext {
  readonly tick: bigint;
  readonly dt: number;
  query(component: keyof ComponentSet | string): readonly EntityDoc[];
  emit(kind: string, data?: Record<string, unknown>): void;
}

export interface SystemDef {
  readonly kind: 'system';
  name: string;
  /** Lower runs earlier in the fixed-step schedule. */
  order?: number;
  run(ctx: SystemContext): void;
}

export function defineBehaviour<S = unknown>(def: Omit<BehaviourDef<S>, 'kind'>): BehaviourDef<S> {
  return { kind: 'behaviour', ...def };
}

export function defineSystem(def: Omit<SystemDef, 'kind'>): SystemDef {
  return { kind: 'system', ...def };
}
