import type { BridgeEvent, Frame, JsonPatchOp, SceneDoc, XRInputFrame } from '@heph/api';
import { applyPatch } from '../jsonPatch';
import {
  Emitter,
  type AdapterStatus,
  type BridgeAdapter,
  type PatchOptions,
  type PatchOutcome,
  type SceneListing,
  type SceneSnapshot,
  type Unsubscribe,
} from './types';

/**
 * `heph-wasm` world handle (`WasmWorld`, architecture/13 §7.4). All payloads cross the
 * boundary as JSON strings or raw bytes; `tick` is always a decimal string.
 */
export interface HephWasmWorld {
  /** Advance by `{ticks, xr?}` JSON; returns the committed `Frame` JSON or `{frame, events?}`. */
  step_json(inputJson: string): string;
  /** JSON `Frame` of the last committed tick. */
  get_frame_json(): string;
  /** Opaque, versioned, deterministic world snapshot. */
  snapshot_bytes(): Uint8Array;
  restore_bytes(bytes: Uint8Array): void;
  /** Blake3 world digest (hex) of the last committed tick. */
  digest_hex(): string;
  free?(): void;
}

/** The wasm-bindgen module surface: `WasmWorld.from_json(sceneJson)` is the sole constructor. */
export interface HephWasmModule {
  WasmWorld: { from_json(sceneJson: string): HephWasmWorld };
}

export interface WasmOptions {
  /** Instantiates the module, e.g. `() => import('./heph_wasm.js').then(async m => { await m.default(); return m; })`. */
  init: () => Promise<HephWasmModule>;
  /** Scene document the world is built from (`WasmWorld.from_json`). */
  scene: SceneDoc;
  hz?: number;
  label?: string;
}

interface StepResult {
  frame?: Frame;
  events?: BridgeEvent[];
}

/** Runs the same Rust World in-browser through `heph-wasm`. */
export class WasmBridgeAdapter implements BridgeAdapter {
  readonly kind = 'wasm' as const;
  readonly label: string;

  private mod: HephWasmModule | undefined;
  private world: HephWasmWorld | undefined;
  private scene: SceneDoc;
  private initialBytes: Uint8Array | undefined;
  private readonly hz: number;
  private readonly initFn: WasmOptions['init'];
  private paused = true;
  private connected = false;
  private revision = 1;
  private frame: Frame = { treeHash: '', tick: '0', digest: '', poses: [] };
  private xr: XRInputFrame | undefined;
  private timer: ReturnType<typeof setInterval> | undefined;

  private readonly frames = new Emitter<Frame>();
  private readonly events = new Emitter<BridgeEvent>();
  private readonly statuses = new Emitter<AdapterStatus>();
  private readonly scenes = new Emitter<SceneSnapshot>();

  constructor(opts: WasmOptions) {
    this.initFn = opts.init;
    this.scene = structuredClone(opts.scene);
    this.hz = opts.hz ?? 60;
    this.label = opts.label ?? 'heph-wasm (in-browser World)';
  }

  private w(): HephWasmWorld {
    if (!this.world) throw new Error('WasmBridgeAdapter: connect() first');
    return this.world;
  }

  private build(scene: SceneDoc): void {
    if (!this.mod) throw new Error('WasmBridgeAdapter: module not initialised');
    this.world?.free?.();
    this.world = this.mod.WasmWorld.from_json(JSON.stringify(scene));
    this.frame = JSON.parse(this.world.get_frame_json()) as Frame;
    this.initialBytes = this.world.snapshot_bytes();
  }

  async connect(): Promise<void> {
    this.mod = await this.initFn();
    this.build(this.scene);
    this.connected = true;
    this.pushStatus();
  }

  async listScenes(): Promise<SceneListing[]> {
    return [{
      id: this.scene.id,
      name: this.scene.name,
      dimension: this.scene.dimension ?? '3d',
      presentation: this.scene.presentation ?? '3d',
    }];
  }

  async loadScene(sceneId?: string): Promise<SceneSnapshot> {
    void sceneId; // single scene per world; swap by constructing a new adapter
    return { scene: structuredClone(this.scene), frame: this.frame, revision: this.revision };
  }

  // ── deterministic snapshot / digest (WasmWorld ABI) ──

  snapshotBytes(): Uint8Array { return this.w().snapshot_bytes(); }

  restoreBytes(bytes: Uint8Array): void {
    this.w().restore_bytes(bytes);
    this.frame = JSON.parse(this.w().get_frame_json()) as Frame;
    this.frames.emit(this.frame);
    this.pushStatus();
  }

  digestHex(): string { return this.w().digest_hex(); }

  onFrame(cb: (f: Frame) => void): Unsubscribe { return this.frames.on(cb); }
  onEvent(cb: (e: BridgeEvent) => void): Unsubscribe { return this.events.on(cb); }
  onStatus(cb: (s: AdapterStatus) => void): Unsubscribe { return this.statuses.on(cb); }
  onSceneChanged(cb: (s: SceneSnapshot) => void): Unsubscribe { return this.scenes.on(cb); }

  status(): AdapterStatus {
    return {
      kind: 'wasm', connected: this.connected, paused: this.paused, revision: this.revision,
      tick: this.frame.tick, digest: this.world ? this.world.digest_hex() : this.frame.digest, hz: this.hz,
    };
  }

  private pushStatus(): void { this.statuses.emit(this.status()); }

  private advance(n: number): Frame {
    const raw = JSON.parse(this.w().step_json(JSON.stringify({ ticks: n, xr: this.xr ?? null }))) as StepResult & Frame;
    const frame = raw.frame ?? (raw as Frame);
    this.frame = frame;
    for (const e of raw.events ?? []) this.events.emit(e);
    this.frames.emit(frame);
    return frame;
  }

  async play(): Promise<void> {
    this.paused = false;
    if (!this.timer) this.timer = setInterval(() => { this.advance(1); this.pushStatus(); }, 1000 / this.hz);
    this.pushStatus();
  }

  async pause(): Promise<void> {
    this.paused = true;
    if (this.timer) clearInterval(this.timer);
    this.timer = undefined;
    this.pushStatus();
  }

  async step(ticks = 1): Promise<Frame> {
    const f = this.advance(Math.max(1, Math.floor(ticks)));
    this.pushStatus();
    return f;
  }

  async reset(): Promise<Frame> {
    if (this.initialBytes) this.w().restore_bytes(this.initialBytes);
    else this.build(this.scene);
    this.xr = undefined;
    this.frame = JSON.parse(this.w().get_frame_json()) as Frame;
    this.frames.emit(this.frame);
    this.pushStatus();
    return this.frame;
  }

  sendXRInput(frame: XRInputFrame): void {
    this.xr = frame; // consumed by the next step_json, recorded by the world
  }

  /** The wasm ABI has no patch call: patch the document and rebuild the world via `from_json`. */
  async patch(ops: readonly JsonPatchOp[], opts: PatchOptions): Promise<PatchOutcome> {
    try {
      const next = applyPatch(this.scene, ops);
      if (opts.dryRun) return { ok: true, dryRun: true, applied: ops.length, scene: next };
      this.scene = next;
      this.build(next);
      this.revision += 1;
      this.scenes.emit({ scene: structuredClone(next), frame: this.frame, revision: this.revision });
      this.pushStatus();
      return { ok: true, dryRun: false, applied: ops.length, revision: this.revision, digest: this.world?.digest_hex() ?? '', scene: next };
    } catch (err) {
      return { ok: false, dryRun: opts.dryRun, applied: 0, error: err instanceof Error ? err.message : String(err) };
    }
  }

  dispose(): void {
    if (this.timer) clearInterval(this.timer);
    this.timer = undefined;
    this.world?.free?.();
    this.world = undefined;
    this.mod = undefined;
    this.connected = false;
    this.frames.clear();
    this.events.clear();
    this.statuses.clear();
    this.scenes.clear();
  }
}
