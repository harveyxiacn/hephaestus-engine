import type {
  BridgeEvent,
  Frame,
  JsonPatchOp,
  PatchResult,
  SceneDoc,
  XRInputFrame,
} from '@heph/api';

export type AdapterKind = 'local' | 'daemon' | 'wasm';

export interface SceneSnapshot {
  scene: SceneDoc;
  frame: Frame;
  /** Monotonic project revision. */
  revision: number;
}

export interface SceneListing {
  id: string;
  name: string;
  dimension: '2d' | '3d';
  presentation: string;
}

export interface AdapterStatus {
  kind: AdapterKind;
  connected: boolean;
  paused: boolean;
  revision: number;
  tick: string;
  digest: string;
  /** Fixed simulation Hz. */
  hz: number;
  detail?: string;
}

export type Unsubscribe = () => void;

export interface PatchOptions {
  dryRun: boolean;
}

export interface PatchOutcome extends PatchResult {
  /** Scene after the patch (also for dry-run, for diffing). */
  scene?: SceneDoc;
}

/**
 * A source of Hephaestus world state. The bridge never mutates the sim:
 * every mutation (play/step/patch/input) goes through the adapter.
 */
export interface BridgeAdapter {
  readonly kind: AdapterKind;
  readonly label: string;

  connect(): Promise<void>;
  listScenes(): Promise<SceneListing[]>;
  loadScene(sceneId?: string): Promise<SceneSnapshot>;

  onFrame(cb: (frame: Frame) => void): Unsubscribe;
  onEvent(cb: (event: BridgeEvent) => void): Unsubscribe;
  onStatus(cb: (status: AdapterStatus) => void): Unsubscribe;
  /** Fired when the scene document changed (patch applied, reset, hot reload). */
  onSceneChanged(cb: (snap: SceneSnapshot) => void): Unsubscribe;

  status(): AdapterStatus;
  play(): Promise<void>;
  pause(): Promise<void>;
  step(ticks?: number): Promise<Frame>;
  reset(): Promise<Frame>;

  /** Quantized XR input, recorded by the sim. Fire-and-forget. */
  sendXRInput(frame: XRInputFrame): void;
  patch(ops: readonly JsonPatchOp[], opts: PatchOptions): Promise<PatchOutcome>;
  /** Raw HTTP-style escape hatch (daemon only); used by the agent terminal. */
  request?(method: 'GET' | 'POST', path: string, body?: unknown): Promise<unknown>;

  dispose(): void;
}

/** Tiny typed emitter shared by adapters. */
export class Emitter<T> {
  private readonly subs = new Set<(v: T) => void>();
  on(cb: (v: T) => void): Unsubscribe {
    this.subs.add(cb);
    return () => this.subs.delete(cb);
  }
  emit(v: T): void {
    for (const s of [...this.subs]) {
      try {
        s(v);
      } catch (err) {
        console.error('[heph] listener error', err);
      }
    }
  }
  clear(): void {
    this.subs.clear();
  }
}
