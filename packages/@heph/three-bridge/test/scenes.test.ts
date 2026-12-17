import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import type { EntityDoc, SceneDoc } from '@heph/api';
import { DaemonBridgeAdapter, WasmBridgeAdapter, applyPatch, invertPatch, type HephWasmWorld } from '../src';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../../..');
const EXAMPLES = ['kart-demo', 'platformer-2d', 'xr-spatial-lab'] as const;

function load(name: string): SceneDoc {
  return JSON.parse(readFileSync(resolve(root, 'examples', name, 'scenes/main.scene.json'), 'utf8')) as SceneDoc;
}

const finite = (a: unknown, n: number): boolean =>
  Array.isArray(a) && a.length === n && a.every((v) => typeof v === 'number' && Number.isFinite(v));

describe.each(EXAMPLES)('examples/%s main.scene.json', (name) => {
  const doc = load(name);

  it('has the SceneDoc header and a non-empty entity list', () => {
    expect(doc.formatVersion).toBe(1);
    expect(typeof doc.id).toBe('string');
    expect(typeof doc.name).toBe('string');
    expect(doc.entities.length).toBeGreaterThan(0);
  });

  it('entities have unique uids, valid parents, finite unit-quaternion transforms', () => {
    const uids = new Set<string>();
    for (const e of doc.entities as EntityDoc[]) {
      expect(e.uid).toMatch(/^ent_[0-9a-z]+$/);
      expect(uids.has(e.uid)).toBe(false);
      uids.add(e.uid);
      expect(typeof e.name).toBe('string');
      expect(finite(e.transform.pos, 3)).toBe(true);
      expect(finite(e.transform.rot, 4)).toBe(true);
      expect(finite(e.transform.scale, 3)).toBe(true);
      expect(Math.hypot(...e.transform.rot)).toBeCloseTo(1, 3);
      expect(typeof e.components).toBe('object');
    }
    for (const e of doc.entities) if (e.parent !== null) expect(uids.has(e.parent)).toBe(true);
  });

  it('daemon /v1/scene/snapshot (canonical `doc`) is accepted and yields one pose per entity', async () => {
    const fetchImpl = (async (url: string) => {
      expect(String(url)).toContain('/v1/scene/snapshot');
      return new Response(JSON.stringify({ ok: true, revision: 7, doc }), { status: 200, headers: { 'Heph-Tick': '0' } });
    }) as unknown as typeof fetch;
    const d = new DaemonBridgeAdapter({ baseUrl: 'http://127.0.0.1:1', fetchImpl });
    const snap = await d.loadScene();
    expect(snap.revision).toBe(7);
    expect(snap.scene.entities).toHaveLength(doc.entities.length);
    expect(snap.frame.poses.map((p) => p.uid)).toEqual(doc.entities.map((e) => e.uid));
    d.dispose();
  });

  it('wasm adapter builds a world from the document via WasmWorld.from_json', async () => {
    let seen: SceneDoc | undefined;
    const world: HephWasmWorld = {
      step_json: () => JSON.stringify({ treeHash: '', tick: '1', digest: 'd1', poses: [] }),
      get_frame_json: () => JSON.stringify({ treeHash: '', tick: '0', digest: 'd0', poses: [] }),
      snapshot_bytes: () => new Uint8Array([1, 2, 3]),
      restore_bytes: () => undefined,
      digest_hex: () => 'd0',
    };
    const a = new WasmBridgeAdapter({
      scene: doc,
      init: async () => ({ WasmWorld: { from_json: (j: string) => { seen = JSON.parse(j) as SceneDoc; return world; } } }),
    });
    await a.connect();
    expect(seen?.id).toBe(doc.id);
    expect(seen?.entities).toHaveLength(doc.entities.length);
    expect(a.digestHex()).toBe('d0');
    expect(Array.from(a.snapshotBytes())).toEqual([1, 2, 3]);
    expect((await a.step(1)).tick).toBe('1');
    a.dispose();
  });

  it('accepts a rename patch and rolls it back', () => {
    const ops = [{ op: 'replace' as const, path: '/entities/0/name', value: 'Renamed' }];
    const next = applyPatch(doc, ops);
    expect(next.entities[0]?.name).toBe('Renamed');
    expect(applyPatch(next, invertPatch(doc, ops))).toEqual(doc);
  });
});
