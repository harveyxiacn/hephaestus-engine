import { describe, expect, it } from 'vitest';
import { DaemonBridgeAdapter } from '../src';

type Call = { method: string; path: string; body?: unknown; headers: Record<string, string> };

function mock(handler: (c: Call) => Response | undefined): { fetchImpl: typeof fetch; calls: Call[] } {
  const calls: Call[] = [];
  const fetchImpl = (async (url: string, init?: RequestInit) => {
    const u = new URL(String(url));
    const call: Call = {
      method: init?.method ?? 'GET',
      path: u.pathname + u.search,
      headers: (init?.headers ?? {}) as Record<string, string>,
    };
    if (typeof init?.body === 'string') call.body = JSON.parse(init.body);
    calls.push(call);
    return handler(call) ?? new Response(JSON.stringify({ error: { message: 'nf' } }), { status: 404 });
  }) as unknown as typeof fetch;
  return { fetchImpl, calls };
}

const json = (v: unknown, headers: Record<string, string> = {}): Response =>
  new Response(JSON.stringify(v), { status: 200, headers });

describe('DaemonBridgeAdapter (ADR-0008 protocol)', () => {
  it('connect() reads /v1/status with Bearer + Heph-Play and requests a bridge ticket when WebSocket exists', async () => {
    const { fetchImpl, calls } = mock((c) => {
      if (c.path === '/v1/status') return json({ session: { paused: true, tick: '5', hz: 60 }, digest: 'dd', revision: 3 });
      if (c.path === '/v1/bridge/ticket') return json({ ok: true, ticket: 'htk_00', protocol: 'heph.bridge.v1' });
      return undefined;
    });
    const a = new DaemonBridgeAdapter({ baseUrl: 'http://127.0.0.1:47610/', token: 'tok', playId: 'p1', fetchImpl });
    await a.connect();
    await new Promise((r) => setTimeout(r, 10));
    expect(calls[0]?.headers['Authorization']).toBe('Bearer tok');
    expect(calls[0]?.headers['Heph-Play']).toBe('p1');
    expect(a.status()).toMatchObject({ kind: 'daemon', connected: true, tick: '5', revision: 3 });
    if (typeof WebSocket !== 'undefined') {
      const t = calls.find((c) => c.path === '/v1/bridge/ticket');
      expect(t?.method).toBe('POST');
      expect(t?.body).toMatchObject({ mode: 'sync', ttlS: 30 });
    }
    a.dispose();
  });

  it('step() posts /v1/step then reads runtime poses from /v1/entities', async () => {
    const { fetchImpl, calls } = mock((c) => {
      if (c.path === '/v1/status') return json({ session: {} });
      if (c.path === '/v1/step') return json({ tick: '10', digest: 'abc' });
      if (c.path.startsWith('/v1/entities')) return json({ items: [{ uid: 'ent_a', transform: { pos: [1, 2, 3], rot: [0, 0, 0, 1], scale: [1, 1, 1] } }] });
      if (c.path === '/v1/bridge/ticket') return undefined;
      return undefined;
    });
    const a = new DaemonBridgeAdapter({ fetchImpl });
    await a.connect();
    const f = await a.step(10);
    expect(calls.find((c) => c.path === '/v1/step')?.body).toMatchObject({ ticks: 10 });
    expect(f.poses[0]).toMatchObject({ uid: 'ent_a', pos: [1, 2, 3] });
    expect(a.status().tick).toBe('10');
    a.dispose();
  });

  it('loadScene() falls back to /v1/entities?detail=full on 404 with a consistent Heph-Tick', async () => {
    const { fetchImpl, calls } = mock((c) => {
      if (c.path === '/v1/scene/snapshot') return undefined; // 404
      if (c.path === '/v1/time') return json({ ok: true });
      if (c.path.startsWith('/v1/entities')) {
        return json({ items: [{ uid: 'ent_x', name: 'X', pos: [0, 1, 0] }] }, { 'Heph-Tick': '42' });
      }
      return undefined;
    });
    const a = new DaemonBridgeAdapter({ fetchImpl });
    const snap = await a.loadScene();
    expect(calls.some((c) => c.path.startsWith('/v1/entities?') && c.path.includes('detail=full'))).toBe(true);
    expect(snap.scene.entities[0]).toMatchObject({ uid: 'ent_x', name: 'X' });
    expect(snap.frame.tick).toBe('42');
    a.dispose();
  });

  it('sendXRInput() posts a single-frame inject to /v1/xr/pose (throttled)', async () => {
    const { fetchImpl, calls } = mock((c) => {
      if (c.path === '/v1/status') return json({ session: {} });
      if (c.path === '/v1/xr/pose') return json({ ok: true });
      return undefined;
    });
    const a = new DaemonBridgeAdapter({ fetchImpl, xrHz: 30 });
    await a.connect();
    const frame = { head: { pos: [0, 1.6, 0], rot: [0, 0, 0, 1] } } as never;
    a.sendXRInput(frame);
    a.sendXRInput(frame); // dropped by throttle
    await new Promise((r) => setTimeout(r, 10));
    const posts = calls.filter((c) => c.path === '/v1/xr/pose');
    expect(posts).toHaveLength(1);
    expect(posts[0]?.body).toMatchObject({ mode: 'inject' });
    a.dispose();
  });

  it('patch() surfaces daemon failures as ok:false instead of throwing', async () => {
    const { fetchImpl } = mock(() => undefined);
    const a = new DaemonBridgeAdapter({ fetchImpl });
    const r = await a.patch([{ op: 'remove', path: '/entities/0' }], { dryRun: true });
    expect(r.ok).toBe(false);
    a.dispose();
  });
});
