import type { BridgeEvent, Frame, JsonPatchOp, SceneDoc, XRInputFrame } from '@heph/api';
import { applyPatch } from '../jsonPatch';
import { makeFrame } from '../local/digest';
import { SCENARIOS, type Scenario } from '../local/scenarios';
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

export interface LocalSimOptions {
  /** Initial scenario id: `kart` | `platformer` | `xr-lab`. */
  scene?: string;
  /** Fixed simulation rate. */
  hz?: number;
  maxTicksPerFrame?: number;
}

/**
 * Offline deterministic preview sim. Needs no daemon and no WASM: the same
 * (scene, tick, recorded XR input) always yields the same poses and Blake3 digest.
 */
export class LocalSimAdapter implements BridgeAdapter {
  readonly kind = 'local' as const;
  readonly label = 'Offline demo (LocalSim)';

  private readonly hz: number;
  private readonly maxTicks: number;
  private scenario: Scenario;
  private tick = 0;
  private revision = 1;
  private paused = true;
  private connected = false;
  private frame: Frame;
  private xrInput: XRInputFrame | undefined;
  private timer: ReturnType<typeof setInterval> | undefined;
  private lastWall = 0;
  private acc = 0;

  private readonly frames = new Emitter<Frame>();
  private readonly events = new Emitter<BridgeEvent>();
  private readonly statuses = new Emitter<AdapterStatus>();
  private readonly scenes = new Emitter<SceneSnapshot>();

  constructor(opts: LocalSimOptions = {}) {
    this.hz = opts.hz ?? 60;
    this.maxTicks = opts.maxTicksPerFrame ?? 4;
    this.scenario = this.createScenario(opts.scene ?? 'kart');
    this.frame = this.compute(0, false);
  }

  private createScenario(id: string): Scenario {
    const info = SCENARIOS.find((s) => s.id === id) ?? SCENARIOS[0];
    if (!info) throw new Error('no local scenarios registered');
    return info.create();
  }

  private compute(tick: number, emitEvents: boolean): Frame {
    const out = this.scenario.step(tick, this.xrInput);
    if (emitEvents) for (const e of out.events) this.events.emit(e);
    return makeFrame(tick, out.poses);
  }

  async connect(): Promise<void> {
    this.connected = true;
    this.pushStatus();
  }

  async listScenes(): Promise<SceneListing[]> {
    return SCENARIOS.map((s) => ({ id: s.id, name: s.name, dimension: s.dimension, presentation: s.presentation }));
  }

  async loadScene(sceneId?: string): Promise<SceneSnapshot> {
    if (sceneId && sceneId !== this.scenario.id) {
      this.stopTimer();
      this.scenario = this.createScenario(sceneId);
      this.tick = 0;
      this.xrInput = undefined;
      this.revision += 1;
      this.frame = this.compute(0, false);
      this.pushStatus();
      if (!this.paused) this.startTimer();
    }
    return this.snapshot();
  }

  private snapshot(): SceneSnapshot {
    return { scene: structuredClone(this.scenario.doc), frame: this.frame, revision: this.revision };
  }

  onFrame(cb: (f: Frame) => void): Unsubscribe { return this.frames.on(cb); }
  onEvent(cb: (e: BridgeEvent) => void): Unsubscribe { return this.events.on(cb); }
  onStatus(cb: (s: AdapterStatus) => void): Unsubscribe { return this.statuses.on(cb); }
  onSceneChanged(cb: (s: SceneSnapshot) => void): Unsubscribe { return this.scenes.on(cb); }

  status(): AdapterStatus {
    return {
      kind: 'local',
      connected: this.connected,
      paused: this.paused,
      revision: this.revision,
      tick: this.frame.tick,
      digest: this.frame.digest,
      hz: this.hz,
      detail: this.scenario.name,
    };
  }

  private pushStatus(): void {
    this.statuses.emit(this.status());
  }

  private advance(): void {
    this.tick += 1;
    this.frame = this.compute(this.tick, true);
    this.frames.emit(this.frame);
  }

  private startTimer(): void {
    if (this.timer) return;
    this.lastWall = performance.now();
    this.acc = 0;
    const dt = 1000 / this.hz;
    this.timer = setInterval(() => {
      const now = performance.now();
      this.acc += now - this.lastWall;
      this.lastWall = now;
      let n = 0;
      while (this.acc >= dt && n < this.maxTicks) {
        this.advance();
        this.acc -= dt;
        n++;
      }
      if (n === this.maxTicks) this.acc = 0; // drop backlog, like the real runner
      if (n > 0) this.pushStatus();
    }, Math.max(4, Math.floor(dt / 2)));
  }

  private stopTimer(): void {
    if (this.timer) clearInterval(this.timer);
    this.timer = undefined;
  }

  async play(): Promise<void> {
    this.paused = false;
    this.startTimer();
    this.pushStatus();
  }

  async pause(): Promise<void> {
    this.paused = true;
    this.stopTimer();
    this.pushStatus();
  }

  async step(ticks = 1): Promise<Frame> {
    const n = Math.max(1, Math.floor(ticks));
    for (let i = 0; i < n; i++) this.advance();
    this.pushStatus();
    return this.frame;
  }

  async reset(): Promise<Frame> {
    const doc = this.scenario.doc;
    const wasPlaying = !this.paused;
    this.stopTimer();
    this.scenario = this.createScenario(this.scenario.id);
    this.scenario.doc = doc;
    this.tick = 0;
    this.xrInput = undefined;
    this.frame = this.compute(0, false);
    this.frames.emit(this.frame);
    this.events.emit({ tick: '0', kind: 'sim.reset', message: 'Simulation reset to tick 0' });
    if (wasPlaying) this.startTimer();
    this.pushStatus();
    return this.frame;
  }

  sendXRInput(frame: XRInputFrame): void {
    // The sim only sees the quantized input; stamped with the tick it will be applied on.
    this.xrInput = { ...frame, tick: String(this.tick + 1) };
  }

  async patch(ops: readonly JsonPatchOp[], opts: PatchOptions): Promise<PatchOutcome> {
    let next: SceneDoc;
    try {
      next = applyPatch(this.scenario.doc, ops);
    } catch (err) {
      return { ok: false, dryRun: opts.dryRun, applied: 0, error: err instanceof Error ? err.message : String(err) };
    }
    if (opts.dryRun) {
      return { ok: true, dryRun: true, applied: ops.length, revision: this.revision, digest: this.frame.digest, scene: next };
    }
    this.scenario.doc = next;
    this.revision += 1;
    this.frame = this.compute(this.tick, false);
    this.events.emit({ tick: this.frame.tick, kind: 'scene.patch', message: `Patch applied (${ops.length} ops) → rev ${this.revision}` });
    this.scenes.emit(this.snapshot());
    this.frames.emit(this.frame);
    this.pushStatus();
    return { ok: true, dryRun: false, applied: ops.length, revision: this.revision, digest: this.frame.digest, scene: next };
  }

  dispose(): void {
    this.stopTimer();
    this.frames.clear();
    this.events.clear();
    this.statuses.clear();
    this.scenes.clear();
    this.connected = false;
  }
}
