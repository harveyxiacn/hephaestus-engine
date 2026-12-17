import type { BridgeEvent, EntityDoc, JsonPatchOp, PresentationMode, SceneDoc } from '@heph/api';
import {
  DaemonBridgeAdapter,
  Emitter,
  HephThreeBridge,
  LocalSimAdapter,
  previewPatch,
  type AdapterStatus,
  type BridgeAdapter,
  type PatchDiffLine,
  type PatchOutcome,
  type SceneListing,
  type Unsubscribe,
} from '@heph/three-bridge';

export type ConnMode = 'local' | 'daemon';

export interface LogEntry {
  t: number;
  tick: string;
  level: 'info' | 'warn' | 'error' | 'event' | 'cmd';
  kind: string;
  message: string;
}

export interface DaemonSettings {
  url: string;
  token: string;
}

export interface ForgePreset {
  name: string;
  recipe: Record<string, unknown>;
}

interface ForgeResult {
  name: string;
  lod: number;
  contentHash: string;
  glbHash: string;
  buildMs: number;
  stats: { hullVertices: number; hullTriangles: number };
  glbBase64: string;
}

export const MODES: PresentationMode[] = ['2d', '3d', 'vr', 'ar', 'mr'];

type Topic = 'scene' | 'selection' | 'hover' | 'status' | 'log' | 'patch' | 'mode' | 'conn' | 'scenes' | 'camera' | 'forge';

/** Studio controller: owns bridge + adapter, mirrors state for the UI panels. */
export class Studio {
  readonly bus = new Emitter<Topic>();
  bridge!: HephThreeBridge;
  adapter!: BridgeAdapter;
  doc: SceneDoc | undefined;
  scenes: SceneListing[] = [];
  sceneId = 'kart';
  conn: ConnMode = 'local';
  status: AdapterStatus | undefined;
  selection: string | null = null;
  hover: string | null = null;
  pending: JsonPatchOp[] = [];
  lastDry: PatchOutcome | undefined;
  readonly log: LogEntry[] = [];
  daemon: DaemonSettings = { url: 'http://127.0.0.1:47610', token: '' };
  busy = false;
  forgeOpen = false;

  private offs: Unsubscribe[] = [];
  private local: LocalSimAdapter | undefined;

  constructor(private readonly viewport: HTMLElement) {}

  on(topic: Topic, cb: () => void): Unsubscribe {
    return this.bus.on((t) => {
      if (t === topic) cb();
    });
  }

  private emit(t: Topic): void {
    this.bus.emit(t);
  }

  // ── lifecycle ──

  async start(): Promise<void> {
    this.bridge = new HephThreeBridge({ container: this.viewport, mode: '3d' });
    this.bridge.onSelect((uid) => {
      this.selection = uid;
      this.emit('selection');
    });
    this.bridge.onHover((uid) => {
      this.hover = uid;
      this.emit('hover');
    });
    this.bridge.onModeChange(() => this.emit('mode'));
    this.bridge.onGlbPreview(() => this.emit('forge'));
    await this.connectLocal('kart');
    await this.adapter.play();
  }

  dispose(): void {
    for (const off of this.offs) off();
    this.offs = [];
    this.bridge?.dispose();
    this.adapter?.dispose();
  }

  private wire(adapter: BridgeAdapter): void {
    for (const off of this.offs) off();
    this.offs = [
      adapter.onStatus((s) => {
        this.status = s;
        this.emit('status');
      }),
      adapter.onEvent((e) => this.addEvent(e)),
      adapter.onSceneChanged((snap) => {
        this.doc = snap.scene;
        this.emit('scene');
      }),
    ];
  }

  // ── connection ──

  async connectLocal(sceneId: string): Promise<void> {
    if (this.adapter && this.adapter !== this.local) this.adapter.dispose();
    this.local ??= new LocalSimAdapter({ scene: sceneId });
    this.adapter = this.local;
    this.conn = 'local';
    this.wire(this.adapter);
    await this.attach(sceneId);
    this.emit('conn');
  }

  async connectDaemon(settings: DaemonSettings): Promise<boolean> {
    this.daemon = settings;
    this.busy = true;
    this.emit('conn');
    const d = new DaemonBridgeAdapter({ baseUrl: settings.url, ...(settings.token ? { token: settings.token } : {}) });
    try {
      await this.local?.pause();
      this.wire(d);
      this.adapter = d;
      await this.attach(undefined);
      this.conn = 'daemon';
      this.addLog('info', 'conn', `Connected to ${d.label}`);
      this.busy = false;
      this.emit('conn');
      return true;
    } catch (err) {
      d.dispose();
      this.addLog('error', 'conn', `Daemon connection failed: ${errMsg(err)} — staying in offline demo`);
      this.busy = false;
      await this.connectLocal(this.sceneId);
      await this.local?.play();
      return false;
    }
  }

  private async attach(sceneId: string | undefined): Promise<void> {
    await this.bridge.useAdapter(this.adapter, sceneId);
    const snap = this.bridge.getSceneDoc();
    this.doc = snap;
    this.sceneId = snap?.id.replace(/^scene\//, '') ?? this.sceneId;
    this.status = this.adapter.status();
    this.scenes = await this.adapter.listScenes();
    this.pending = [];
    this.lastDry = undefined;
    this.bridge.select(null);
    this.selection = null;
    this.emit('scenes');
    this.emit('scene');
    this.emit('selection');
    this.emit('patch');
    this.emit('status');
  }

  async switchScene(id: string): Promise<void> {
    if (!this.adapter) return;
    this.busy = true;
    const wasPlaying = this.status ? !this.status.paused : true;
    if (this.conn === 'local') {
      await this.attach(id);
      const info = this.scenes.find((s) => s.id === id);
      if (info) this.setMode(info.presentation as PresentationMode);
      if (wasPlaying) await this.adapter.play();
    } else {
      await this.attach(id);
    }
    this.busy = false;
    this.bridge.frameAll();
    this.addLog('info', 'scene', `Scene → ${this.doc?.name ?? id}`);
  }

  private async forgeRequest<T>(path: string, body?: unknown, signal?: AbortSignal): Promise<T> {
    const headers = new Headers();
    const remote = this.conn === 'daemon';
    if (remote && this.daemon.token) headers.set('Authorization', `Bearer ${this.daemon.token}`);
    if (body) headers.set('Content-Type', 'application/json');
    const url = new URL(`/v1/forge/${path}`, remote ? this.daemon.url : location.origin);
    const res = await fetch(url, { headers, signal, ...(body ? { method: 'POST', body: JSON.stringify(body) } : {}) });
    if (!res.headers.get('content-type')?.includes('application/json')) {
      throw new Error(res.ok || res.status === 404 ? '请用 heph serve --studio 打开锻造功能' : (await res.text()).slice(0, 320));
    }
    const data = await res.json();
    if (!res.ok) throw new Error(data.error?.message ?? res.statusText);
    return data;
  }

  forgePresets(signal?: AbortSignal): Promise<ForgePreset[]> {
    return this.forgeRequest('presets', undefined, signal);
  }

  async forgeBuild(recipe: unknown, lod: number, signal?: AbortSignal) {
    const { glbBase64, ...metadata } = await this.forgeRequest<ForgeResult>('build', { recipe, lod }, signal);
    const bytes = Uint8Array.from(atob(glbBase64), c => c.charCodeAt(0));
    return { ...metadata, buffer: bytes.buffer };
  }

  toggleForge(open = !this.forgeOpen): void {
    this.forgeOpen = open;
    this.emit('forge');
  }

  setMode(mode: PresentationMode): void {
    this.bridge.setMode(mode);
    this.emit('mode');
  }

  // ── transport ──

  async play(): Promise<void> { await this.guard(() => this.adapter.play()); }
  async pause(): Promise<void> { await this.guard(() => this.adapter.pause()); }
  async step(n = 1): Promise<void> {
    await this.guard(async () => {
      if (!this.status?.paused) await this.adapter.pause();
      await this.adapter.step(n);
    });
  }
  async reset(): Promise<void> { await this.guard(() => this.adapter.reset().then(() => undefined)); }

  private async guard(fn: () => Promise<unknown>): Promise<void> {
    try {
      await fn();
    } catch (err) {
      this.addLog('error', 'adapter', errMsg(err));
    }
  }

  // ── selection ──

  select(uid: string | null): void {
    this.bridge.select(uid);
  }

  entity(uid: string | null): EntityDoc | undefined {
    return uid ? this.doc?.entities.find((e) => e.uid === uid) : undefined;
  }

  findEntity(key: string): EntityDoc | undefined {
    return this.doc?.entities.find((e) => e.uid === key || e.name === key) ??
      this.doc?.entities.find((e) => e.name.toLowerCase() === key.toLowerCase());
  }

  entityIndex(uid: string): number {
    return this.doc?.entities.findIndex((e) => e.uid === uid) ?? -1;
  }

  // ── patches ──

  /** Stage a replace op; later edits of the same path overwrite the staged value. */
  stage(op: JsonPatchOp): void {
    const i = this.pending.findIndex((p) => p.op === op.op && p.path === op.path);
    if (i >= 0) this.pending[i] = op;
    else this.pending.push(op);
    this.lastDry = undefined;
    this.emit('patch');
  }

  discard(): void {
    this.pending = [];
    this.lastDry = undefined;
    this.emit('patch');
  }

  preview(): PatchDiffLine[] {
    return this.doc ? previewPatch(this.doc, this.pending) : [];
  }

  async dryRun(): Promise<PatchOutcome | undefined> {
    if (!this.pending.length) return undefined;
    const r = await this.adapter.patch(this.pending, { dryRun: true });
    this.lastDry = r;
    this.addLog(r.ok ? 'info' : 'error', 'patch.dry', r.ok ? `Dry-run OK (${r.applied} ops)` : `Dry-run failed: ${r.error ?? 'unknown'}`);
    this.emit('patch');
    return r;
  }

  async apply(): Promise<PatchOutcome | undefined> {
    if (!this.pending.length) return undefined;
    const ops = this.pending;
    const r = await this.adapter.patch(ops, { dryRun: false });
    if (r.ok) {
      this.pending = [];
      this.lastDry = undefined;
      this.addLog('info', 'patch.apply', `Applied ${r.applied} ops → revision ${r.revision ?? '?'}`);
    } else {
      this.addLog('error', 'patch.apply', `Patch rejected: ${r.error ?? 'unknown'}`);
    }
    this.emit('patch');
    return r;
  }

  // ── log ──

  addEvent(e: BridgeEvent): void {
    this.pushLog({ t: Date.now(), tick: e.tick, level: 'event', kind: e.kind, message: e.message });
  }

  addLog(level: LogEntry['level'], kind: string, message: string): void {
    this.pushLog({ t: Date.now(), tick: this.status?.tick ?? '0', level, kind, message });
  }

  private pushLog(l: LogEntry): void {
    this.log.push(l);
    if (this.log.length > 600) this.log.splice(0, this.log.length - 600);
    this.emit('log');
  }
}

export function errMsg(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}

