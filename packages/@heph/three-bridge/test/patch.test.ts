import { describe, expect, it } from 'vitest';
import type { JsonPatchOp, SceneDoc } from '@heph/api';
import { LocalSimAdapter, applyPatch, getByPointer, invertPatch, previewPatch } from '../src';

const doc = {
  formatVersion: 1,
  id: 'scene/t',
  name: 'T',
  entities: [
    { uid: 'ent_a', name: 'A', parent: null, tags: ['x'], transform: { pos: [0, 0, 0], rot: [0, 0, 0, 1], scale: [1, 1, 1] }, components: {} },
    { uid: 'ent_b', name: 'B', parent: 'ent_a', tags: [], transform: { pos: [1, 2, 3], rot: [0, 0, 0, 1], scale: [1, 1, 1] }, components: { light: { kind: 'point' } } },
  ],
} as unknown as SceneDoc;

const ops: JsonPatchOp[] = [
  { op: 'replace', path: '/entities/0/transform/pos', value: [5, 0, -2] },
  { op: 'add', path: '/entities/-', value: { uid: 'ent_c', name: 'C', parent: null, tags: [], transform: { pos: [0, 0, 0], rot: [0, 0, 0, 1], scale: [1, 1, 1] }, components: {} } },
  { op: 'add', path: '/entities/0/tags/-', value: 'y' },
  { op: 'remove', path: '/entities/1/components/light' },
  { op: 'replace', path: '/name', value: 'Renamed' },
];

describe('RFC 6902 patch', () => {
  it('previewPatch reports before/after without mutating the document', () => {
    const snapshot = JSON.stringify(doc);
    const diff = previewPatch(doc, ops);
    expect(diff).toHaveLength(ops.length);
    expect(diff[0]).toMatchObject({ op: 'replace', path: '/entities/0/transform/pos', before: [0, 0, 0], after: [5, 0, -2] });
    expect(diff[1]?.before).toBeUndefined();
    expect(diff[3]?.before).toEqual({ kind: 'point' });
    expect(JSON.stringify(doc)).toBe(snapshot);
  });

  it('applyPatch is atomic and leaves the input untouched', () => {
    const snapshot = JSON.stringify(doc);
    const next = applyPatch(doc, ops);
    expect(next.entities).toHaveLength(3);
    expect(next.name).toBe('Renamed');
    expect(getByPointer(next, '/entities/0/tags')).toEqual(['x', 'y']);
    expect(JSON.stringify(doc)).toBe(snapshot);
    expect(() => applyPatch(doc, [ops[0] as JsonPatchOp, { op: 'remove', path: '/entities/9/name' }])).toThrow();
  });

  it('invertPatch rolls the document back exactly', () => {
    const next = applyPatch(doc, ops);
    const back = applyPatch(next, invertPatch(doc, ops));
    expect(back).toEqual(doc);
  });

  it('invertPatch handles move/copy/remove of array items', () => {
    const more: JsonPatchOp[] = [
      { op: 'move', from: '/entities/1/tags', path: '/entities/1/oldTags' },
      { op: 'copy', from: '/entities/0/transform', path: '/entities/1/transformCopy' },
      { op: 'remove', path: '/entities/0' },
    ];
    const next = applyPatch(doc, more);
    expect(next.entities).toHaveLength(1);
    expect(applyPatch(next, invertPatch(doc, more))).toEqual(doc);
  });

  it('LocalSimAdapter: dry-run does not change the scene, real patch applies and inverse restores it', async () => {
    const a = new LocalSimAdapter({ scene: 'kart' });
    await a.connect();
    const before = (await a.loadScene()).scene;
    const uid0 = before.entities[0]?.uid;
    const edit: JsonPatchOp[] = [{ op: 'replace', path: '/entities/0/name', value: 'Patched' }];

    const dry = await a.patch(edit, { dryRun: true });
    expect(dry.ok).toBe(true);
    expect(dry.dryRun).toBe(true);
    expect((await a.loadScene()).scene.entities[0]?.name).toBe(before.entities[0]?.name);

    const real = await a.patch(edit, { dryRun: false });
    expect(real.ok).toBe(true);
    const after = (await a.loadScene()).scene;
    expect(after.entities[0]?.name).toBe('Patched');
    expect(after.entities[0]?.uid).toBe(uid0);

    const undo = await a.patch(invertPatch(before, edit), { dryRun: false });
    expect(undo.ok).toBe(true);
    expect((await a.loadScene()).scene).toEqual(before);

    const bad = await a.patch([{ op: 'remove', path: '/entities/9999' }], { dryRun: false });
    expect(bad.ok).toBe(false);
  });
});
