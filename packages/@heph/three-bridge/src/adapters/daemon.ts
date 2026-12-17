import type {
  BridgeEvent,
  EntityDoc,
  Frame,
  JsonPatchOp,
  Pose,
  SceneDoc,
  XRInputFrame,
} from '@heph/api';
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

export interface DaemonOptions {
  /** `heph serve` base URL. Default `http://127.0.0.1:47610`. */
  baseUrl?: string;
  /** Bearer token from `.heph/daemon.json`. Kept in memory only. */
  token?: string;
  /** `Heph-Play` session id; default = most recent session. */
  playId?: string;
  /** Poll period when the WebSocket is unavailable while playing. */
  pollMs?: number;
  /** Max XR input messages per second sent over WS. */
  xrHz?: number;
  fetchImpl?: typeof fetch;
}

type Json = Record<string, unknown>;

const WS_PROTOCOL = 'heph.bridge.v1';

class DaemonError extends Error {
  constructor(readonly status: number, message: string, readonly body?: unknown) {
    super(message);
  }
}

/**
 * Connects to a running `heph serve` daemon: HTTP Query API (`/v1/scene/snapshot`, `/v1/step`,
 * `/v1/time`, `/v1/scene`) plus the push channel `/v1/ws/bridge`.
 * The bridge only ever reads committed state; all writes go through the daemon.
 */
export class DaemonBridgeAdapter implements BridgeAdapter {
  readonly kind = 'daemon' as const;
  readonly label: string;

  private readonly base: string;
  private readonly token: string | undefined;
  private readonly playId: string | undefined;
  private readonly pollMs: number;
  private readonly xrMinGap: number;
  private readonly doFetch: typeof fetch;

  private ws: WebSocket | undefined;
  private wsOpen = false;
  private poll: ReturnType<typeof setInterval> | undefined;
  private connected = false;
  private paused = true;
  private revision = 0;
  private tick = '0';
  private digest = '';
  private hz = 60;
  private lastXR = 0;
  private disposed = false;

  private readonly frames = new Emitter<Frame>();
  private readonly events = new Emitter<BridgeEvent>();
  private readonly statuses = new Emitter<AdapterStatus>();
  private readonly scenes = new Emitter<SceneSnapshot>();

  constructor(opts: DaemonOptions = {}) {
    this.base = (opts.baseUrl ?? 'http://127.0.0.1:47610').replace(/\/+$/, '');
    this.token = opts.token;
    this.playId = opts.playId;
    this.pollMs = opts.pollMs ?? 66;
    this.xrMinGap = 1000 / (opts.xrHz ?? 30);
    this.doFetch = opts.fetchImpl ?? ((...a) => fetch(...a));
    this.label = `heph daemon @ ${this.base}`;
  }

  // ── http ──

  private headers(json = false): Record<string, string> {
    const h: Record<string, string> = {};
    if (this.token) h['Authorization'] = `Bearer ${this.token}`;
    if (this.playId) h['Heph-Play'] = this.playId;
    if (json) h['Content-Type'] = 'application/json';
    return h;
  }

  private async http(method: 'GET' | 'POST', path: string, body?: unknown): Promise<{ data: Json; headers: Headers }> {
    const init: RequestInit = { method, headers: this.headers(body !== undefined) };
    if (body !== undefined) init.body = JSON.stringify(body);
    const res = await this.doFetch(this.base + path, init);
    const text = await res.text();
    let data: Json = {};
    if (text) {
      try {
        data = JSON.parse(text) as Json;
      } catch {
        data = { raw: text };
      }
    }
    if (!res.ok) {
      const err = (data['error'] ?? {}) as Json;
      throw new DaemonError(res.status, String(err['message'] ?? `HTTP ${res.status} ${path}`), data);
    }
    this.noteHeaders(res.headers);
    return { data, headers: res.headers };
  }

  private noteHeaders(h: Headers): void {
    const t = h.get('Heph-Tick');
    if (t) this.tick = t;
    const d = h.get('Heph-Digest');
    if (d) this.digest = d;
  }

  async request(method: 'GET' | 'POST', path: string, body?: unknown): Promise<unknown> {
    return (await this.http(method, path, body)).data;
  }

  // ── lifecycle ──

  async connect(): Promise<void> {
    const { data } = await this.http('GET', '/v1/status');
    const session = (data['session'] ?? {}) as Json;
    this.paused = Boolean(session['paused'] ?? true);
    this.tick = String(session['tick'] ?? this.tick);
    this.digest = String(data['digest'] ?? this.digest);
    this.revision = Number(data['revision'] ?? this.revision);
    this.hz = Number((session['hz'] as number | undefined) ?? this.hz);
    this.connected = true;
    void this.openWs();
    this.pushStatus();
  }

  /**
   * ADR-0008 / agent-06 §5.4–5.5: browsers cannot set `Authorization` on a WebSocket, so we
   * exchange the Bearer for a one-time `htk_…` ticket via `POST /v1/bridge/ticket` and connect
   * with `?ticket=` + subprotocol `heph.bridge.v1`. Falls back to HTTP polling when anything fails.
   */
  private async openWs(): Promise<void> {
    if (typeof WebSocket === 'undefined' || this.disposed) return;
    let wsUrl: string;
    try {
      wsUrl = await this.requestTicketUrl();
    } catch {
      this.wsOpen = false;
      if (!this.paused) this.startPoll();
      return;
    }
    if (this.disposed) return;
    try {
      const ws = new WebSocket(wsUrl, WS_PROTOCOL);
      this.ws = ws;
      ws.onopen = () => {
        this.wsOpen = true;
        this.stopPoll();
        this.sendEnv('hello', { clientInfo: { name: '@heph/three-bridge', version: '0.1.0' }, topics: ['scene', 'runtime', 'xr'] });
        this.events.emit({ tick: this.tick, kind: 'bridge.ws', message: 'WebSocket /v1/ws/bridge connected' });
        this.pushStatus();
      };
      ws.onclose = () => {
        this.wsOpen = false;
        if (!this.disposed && !this.paused) this.startPoll();
        this.pushStatus();
      };
      ws.onerror = () => {
        this.wsOpen = false;
      };
      ws.onmessage = (ev) => this.onWsMessage(ev.data);
    } catch {
      this.wsOpen = false;
    }
  }

  /** `POST /v1/bridge/ticket` → `wsUrl` (rewritten to our base so a proxy/port override still works). */
  private async requestTicketUrl(): Promise<string> {
    const { data } = await this.http('POST', '/v1/bridge/ticket', {
      origins: typeof location !== 'undefined' && location.origin ? [location.origin] : [],
      topics: ['scene', 'runtime', 'xr'],
      mode: 'sync',
      ttlS: 30,
    });
    const ticket = typeof data['ticket'] === 'string' ? data['ticket'] : undefined;
    if (!ticket) throw new DaemonError(502, 'ticket response missing `ticket`', data);
    const url = new URL(this.base);
    url.protocol = url.protocol === 'https:' ? 'wss:' : 'ws:';
    url.pathname = '/v1/ws/bridge';
    url.searchParams.set('ticket', ticket);
    return url.toString();
  }

  private sendEnv(type: string, payload: Json): void {
    if (!this.ws || this.ws.readyState !== 1) return;
    try {
      this.ws.send(JSON.stringify({ v: 1, type, payload }));
    } catch {
      /* socket closing */
    }
  }

  private seqs: Record<string, number> = {};
  private ack(topic: string, seq: unknown): void {
    if (typeof seq !== 'number') return;
    this.seqs[topic] = seq;
    this.sendEnv('ack', { topic, seq });
  }

  /** Current runtime pose table, merged from `runtime.keyframe` / `runtime.delta`. */
  private readonly runtimePoses = new Map<string, Pose>();
  private parents = new Map<string, string | null>();

  private onWsMessage(raw: unknown): void {
    if (typeof raw !== 'string') return;
    let msg: Json;
    try {
      msg = JSON.parse(raw) as Json;
    } catch {
      return;
    }
    const type = String(msg['type'] ?? '');
    const payload = (msg['payload'] ?? msg) as Json;
    switch (type) {
      case 'hello.ok': {
        const rt = (payload['runtime'] ?? {}) as Json;
        if (rt['tick'] !== undefined) this.tick = String(rt['tick']);
        const sc = (payload['scene'] ?? {}) as Json;
        if (sc['revision'] !== undefined) this.revision = Number(sc['revision']);
        this.pushStatus();
        break;
      }
      case 'ping':
        this.sendEnv('pong', { nonce: payload['nonce'] });
        break;
      case 'runtime.keyframe': {
        this.runtimePoses.clear();
        this.mergeRuntime(payload['entities'] as Json[] | undefined);
        this.emitRuntime(payload['tick']);
        this.ack('runtime', msg['seq']);
        break;
      }
      case 'runtime.delta': {
        for (const uid of (payload['removed'] as string[] | undefined) ?? []) this.runtimePoses.delete(uid);
        this.mergeRuntime(payload['changed'] as Json[] | undefined);
        this.emitRuntime(payload['tick']);
        this.ack('runtime', msg['seq']);
        break;
      }
      case 'scene.snapshot': {
        try {
          const snap = this.normalizeSnapshot(payload);
          this.scenes.emit(snap);
        } catch {
          /* malformed snapshot: ignore, a resync will follow on the next delta */
        }
        this.ack('scene', msg['seq']);
        break;
      }
      case 'scene.delta': {
        const to = (payload['to'] ?? {}) as Json;
        this.revision = Number(to['revision'] ?? this.revision + 1);
        // deltas are authoritative but we re-read the canonical snapshot: it is cheap (ETag) and loss-free.
        void this.loadScene().then((s) => this.scenes.emit(s)).catch(() => this.sendEnv('resync', { topic: 'scene' }));
        this.ack('scene', msg['seq']);
        break;
      }
      case 'error': {
        this.events.emit({ tick: this.tick, kind: 'bridge.error', message: String(payload['message'] ?? payload['code'] ?? 'bridge error') });
        break;
      }
      // legacy (pre-ADR-0008 draft) frame envelopes
      case 'frame': {
        const f = msg['frame'] as Frame | undefined;
        if (f) this.acceptFrame(f);
        break;
      }
      case 'event': {
        const e = msg['event'] as BridgeEvent | undefined;
        if (e) this.events.emit(e);
        break;
      }
      case 'status': {
        this.paused = Boolean(msg['paused'] ?? this.paused);
        this.revision = Number(msg['revision'] ?? this.revision);
        this.pushStatus();
        break;
      }
      case 'scene': {
        const scene = msg['scene'] as SceneDoc | undefined;
        const frame = msg['frame'] as Frame | undefined;
        if (scene && frame) {
          this.revision = Number(msg['revision'] ?? this.revision + 1);
          this.scenes.emit({ scene, frame, revision: this.revision });
        }
        break;
      }
    }
  }

  private mergeRuntime(items: Json[] | undefined): void {
    for (const it of items ?? []) {
      const uid = String(it['uid']);
      const prev = this.runtimePoses.get(uid);
      this.runtimePoses.set(uid, {
        uid,
        parent: prev?.parent ?? this.parents.get(uid) ?? null,
        pos: (it['pos'] as Pose['pos'] | undefined) ?? prev?.pos ?? [0, 0, 0],
        rot: (it['rot'] as Pose['rot'] | undefined) ?? prev?.rot ?? [0, 0, 0, 1],
        scale: (it['scale'] as Pose['scale'] | undefined) ?? prev?.scale ?? [1, 1, 1],
      });
    }
  }

  private emitRuntime(tick: unknown): void {
    this.acceptFrame({
      treeHash: '',
      tick: tick === undefined ? this.tick : String(tick),
      digest: this.digest,
      poses: [...this.runtimePoses.values()],
    });
  }
  private acceptFrame(f: Frame): void {
    this.tick = f.tick;
    this.digest = f.digest;
    this.frames.emit(f);
    this.pushStatus();
  }

  private startPoll(): void {
    if (this.poll || this.disposed) return;
    this.poll = setInterval(() => {
      void this.fetchFrame().then((f) => this.acceptFrame(f)).catch(() => undefined);
    }, this.pollMs);
  }

  private stopPoll(): void {
    if (this.poll) clearInterval(this.poll);
    this.poll = undefined;
  }

  // ── snapshot ──

  async listScenes(): Promise<SceneListing[]> {
    try {
      const { data } = await this.http('GET', '/v1/scene/list');
      const items = (data['items'] ?? data['scenes'] ?? []) as Array<Json>;
      return items.map((s) => ({
        id: String(s['id']),
        name: String(s['name'] ?? s['id']),
        dimension: s['dimension'] === '2d' ? '2d' : '3d',
        presentation: String(s['presentation'] ?? '3d'),
      }));
    } catch {
      return [{ id: 'active', name: 'Active play scene', dimension: '3d', presentation: '3d' }];
    }
  }

  async loadScene(sceneId?: string): Promise<SceneSnapshot> {
    if (sceneId && sceneId !== 'active') {
      await this.http('POST', '/v1/scene', { action: 'load', scene: sceneId });
    }
    try {
      const { data } = await this.http('GET', '/v1/scene/snapshot');
      return this.normalizeSnapshot(data);
    } catch (err) {
      if (err instanceof DaemonError && (err.status === 404 || err.status === 405)) {
        return this.snapshotViaEntities();
      }
      throw err;
    }
  }

  private normalizeSnapshot(data: Json): SceneSnapshot {
    const scene = (data['doc'] ?? data['scene'] ?? data) as SceneDoc;
    this.parents = new Map((scene.entities ?? []).map((e) => [e.uid, e.parent]));
    const frame = (data['frame'] ?? this.frameFromScene(scene)) as Frame;
    this.revision = Number(data['revision'] ?? this.revision);
    this.tick = frame.tick;
    this.digest = frame.digest;
    return { scene, frame, revision: this.revision };
  }

  private frameFromScene(scene: SceneDoc): Frame {
    const poses: Pose[] = scene.entities.map((e) => ({
      uid: e.uid, parent: e.parent, pos: e.transform.pos, rot: e.transform.rot, scale: e.transform.scale,
    }));
    return { treeHash: '', tick: this.tick, digest: this.digest, poses };
  }

  /** Latest committed runtime poses via `GET /v1/entities?detail=full` (runtime state is not part of scene/snapshot). */
  private async fetchFrame(): Promise<Frame> {
    const { data } = await this.http('GET', '/v1/entities?detail=full&limit=5000');
    const items = (data['items'] ?? []) as Json[];
    this.runtimePoses.clear();
    this.mergeRuntime(
      items.map((it) => {
        const tf = (it['transform'] ?? it) as Json;
        return { uid: it['uid'], pos: tf['pos'], rot: tf['rot'], scale: tf['scale'] };
      }),
    );
    return { treeHash: '', tick: this.tick, digest: this.digest, poses: [...this.runtimePoses.values()] };
  }
  /**
   * Blueprint §7 fallback: pause, page `entities?detail=full`, require a constant
   * `Heph-Tick` across pages — otherwise discard and re-read.
   */
  private async snapshotViaEntities(): Promise<SceneSnapshot> {
    await this.http('POST', '/v1/time', { paused: true });
    this.paused = true;
    for (let attempt = 0; attempt < 5; attempt++) {
      const items: Json[] = [];
      let cursor: string | undefined;
      let tickSeen: string | null = null;
      let consistent = true;
      do {
        const q = new URLSearchParams({ detail: 'full', limit: '200' });
        if (cursor) q.set('cursor', cursor);
        const { data, headers } = await this.http('GET', `/v1/entities?${q.toString()}`);
        const t = headers.get('Heph-Tick');
        if (tickSeen !== null && t !== tickSeen) {
          consistent = false;
          break;
        }
        tickSeen = t;
        items.push(...((data['items'] ?? []) as Json[]));
        cursor = (headers.get('Heph-Next-Cursor') ?? (data['nextCursor'] as string | null | undefined) ?? undefined) || undefined;
      } while (cursor);
      if (!consistent) continue;

      const entities: EntityDoc[] = items.map((it) => ({
        uid: String(it['uid']),
        name: String(it['name'] ?? it['uid']),
        parent: (it['parent'] as string | null | undefined) ?? null,
        tags: (it['tags'] as string[] | undefined) ?? [],
        transform: (it['transform'] as EntityDoc['transform'] | undefined) ?? {
          pos: (it['pos'] as [number, number, number]) ?? [0, 0, 0],
          rot: (it['rot'] as [number, number, number, number]) ?? [0, 0, 0, 1],
          scale: (it['scale'] as [number, number, number]) ?? [1, 1, 1],
        },
        components: (it['components'] as EntityDoc['components'] | undefined) ?? {},
      }));
      const scene: SceneDoc = { formatVersion: 1, id: 'daemon/active', name: 'Active play scene', entities };
      const frame = this.frameFromScene(scene);
      frame.tick = tickSeen ?? this.tick;
      return { scene, frame, revision: this.revision };
    }
    throw new DaemonError(409, 'entity pages kept changing tick; could not read a consistent snapshot');
  }

  // ── events ──

  onFrame(cb: (f: Frame) => void): Unsubscribe { return this.frames.on(cb); }
  onEvent(cb: (e: BridgeEvent) => void): Unsubscribe { return this.events.on(cb); }
  onStatus(cb: (s: AdapterStatus) => void): Unsubscribe { return this.statuses.on(cb); }
  onSceneChanged(cb: (s: SceneSnapshot) => void): Unsubscribe { return this.scenes.on(cb); }

  status(): AdapterStatus {
    return {
      kind: 'daemon',
      connected: this.connected,
      paused: this.paused,
      revision: this.revision,
      tick: this.tick,
      digest: this.digest,
      hz: this.hz,
      detail: this.wsOpen ? 'ws' : this.poll ? 'poll' : 'http',
    };
  }

  private pushStatus(): void {
    this.statuses.emit(this.status());
  }

  // ── control ──

  async play(): Promise<void> {
    await this.http('POST', '/v1/time', { paused: false });
    this.paused = false;
    if (!this.wsOpen) this.startPoll();
    this.pushStatus();
  }

  async pause(): Promise<void> {
    await this.http('POST', '/v1/time', { paused: true });
    this.paused = true;
    this.stopPoll();
    this.pushStatus();
  }

  async step(ticks = 1): Promise<Frame> {
    const { data } = await this.http('POST', '/v1/step', { ticks: Math.max(1, Math.floor(ticks)), digest: true });
    this.tick = String(data['tick'] ?? this.tick);
    this.digest = String(data['digest'] ?? this.digest);
    const frame = await this.fetchFrame();
    this.acceptFrame(frame);
    return frame;
  }

  async reset(): Promise<Frame> {
    await this.http('POST', '/v1/scene', { action: 'reset' });
    const frame = await this.fetchFrame();
    this.acceptFrame(frame);
    return frame;
  }

  /** Throttled `POST /v1/xr/pose` (single-frame inject, agent-06 §5.6). Fire-and-forget; 409/422 are ignored. */
  sendXRInput(frame: XRInputFrame): void {
    if (!this.connected) return;
    const now = performance.now();
    if (now - this.lastXR < this.xrMinGap) return;
    this.lastXR = now;
    void this.http('POST', '/v1/xr/pose', { mode: 'inject', frame }).catch(() => undefined);
  }
  async patch(ops: readonly JsonPatchOp[], opts: PatchOptions): Promise<PatchOutcome> {
    try {
      const { data } = await this.http('POST', '/v1/scene/patch', { ops, dryRun: opts.dryRun });
      const out: PatchOutcome = {
        ok: data['ok'] !== false,
        dryRun: opts.dryRun,
        applied: Number(data['applied'] ?? ops.length),
        revision: Number(data['revision'] ?? this.revision),
        digest: String(data['digest'] ?? this.digest),
      };
      const scene = data['scene'] as SceneDoc | undefined;
      if (scene) out.scene = scene;
      if (!opts.dryRun && out.ok) {
        this.revision = out.revision ?? this.revision;
        const snap = await this.loadScene();
        this.scenes.emit(snap);
      }
      return out;
    } catch (err) {
      return { ok: false, dryRun: opts.dryRun, applied: 0, error: err instanceof Error ? err.message : String(err) };
    }
  }

  dispose(): void {
    this.disposed = true;
    this.stopPoll();
    if (this.ws) {
      this.ws.onclose = null;
      this.ws.onmessage = null;
      this.ws.close();
    }
    this.ws = undefined;
    this.connected = false;
    this.frames.clear();
    this.events.clear();
    this.statuses.clear();
    this.scenes.clear();
  }
}


