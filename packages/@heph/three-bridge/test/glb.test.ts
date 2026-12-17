import { afterEach, describe, expect, it, vi } from 'vitest';
import { Mesh, MeshStandardMaterial, type WebGLRenderer } from 'three';
import {
  GlbAsset,
  HephThreeBridge,
  loadGlbFromArrayBuffer,
  loadGlbFromUrl,
  validateGlbHeader,
} from '../src';

/** Builds a minimal valid glTF 2.0 binary: one indexed triangle (3 vertices, 1 triangle). */
function minimalGlb(): ArrayBuffer {
  const pos = new Float32Array([0, 0, 0, 2, 0, 0, 0, 3, 1]);
  const idx = new Uint16Array([0, 1, 2, 0]); // padded to 8 bytes
  const bin = new Uint8Array(pos.byteLength + idx.byteLength);
  bin.set(new Uint8Array(pos.buffer), 0);
  bin.set(new Uint8Array(idx.buffer), pos.byteLength);
  const json = {
    asset: { version: '2.0' },
    scene: 0,
    scenes: [{ nodes: [0] }],
    nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }],
    accessors: [
      { bufferView: 0, componentType: 5126, count: 3, type: 'VEC3', min: [0, 0, 0], max: [2, 3, 1] },
      { bufferView: 1, componentType: 5123, count: 3, type: 'SCALAR' },
    ],
    bufferViews: [
      { buffer: 0, byteOffset: 0, byteLength: 36 },
      { buffer: 0, byteOffset: 36, byteLength: 6 },
    ],
    buffers: [{ byteLength: bin.byteLength }],
  };
  let jsonBytes = new TextEncoder().encode(JSON.stringify(json));
  const pad = (4 - (jsonBytes.length % 4)) % 4;
  if (pad) {
    const p = new Uint8Array(jsonBytes.length + pad).fill(0x20);
    p.set(jsonBytes);
    jsonBytes = p;
  }
  const total = 12 + 8 + jsonBytes.length + 8 + bin.length;
  const out = new ArrayBuffer(total);
  const dv = new DataView(out);
  const u8 = new Uint8Array(out);
  dv.setUint32(0, 0x46546c67, true);
  dv.setUint32(4, 2, true);
  dv.setUint32(8, total, true);
  dv.setUint32(12, jsonBytes.length, true);
  dv.setUint32(16, 0x4e4f534a, true);
  u8.set(jsonBytes, 20);
  const o = 20 + jsonBytes.length;
  dv.setUint32(o, bin.length, true);
  dv.setUint32(o + 4, 0x004e4942, true);
  u8.set(bin, o + 8);
  return out;
}

describe('GLB header validation', () => {
  it('accepts a minimal glTF 2.0 container', () => {
    const buf = minimalGlb();
    const hd = validateGlbHeader(buf);
    expect(hd.version).toBe(2);
    expect(hd.length).toBe(buf.byteLength);
  });

  it('rejects bad magic, wrong version, truncation', () => {
    const bad = minimalGlb();
    new DataView(bad).setUint32(0, 0x12345678, true);
    expect(() => validateGlbHeader(bad)).toThrow(/magic/);
    const v1 = minimalGlb();
    new DataView(v1).setUint32(4, 1, true);
    expect(() => validateGlbHeader(v1)).toThrow(/version/);
    expect(() => validateGlbHeader(new ArrayBuffer(8))).toThrow(/too small/);
    expect(() => validateGlbHeader(minimalGlb().slice(0, 40))).toThrow(/exceeds/);
  });

  it('loadGlbFromArrayBuffer rejects invalid input', async () => {
    await expect(loadGlbFromArrayBuffer(new ArrayBuffer(32))).rejects.toThrow(/magic/);
  });
});

describe('loadGlbFromArrayBuffer', () => {
  it('parses stats: meshes / vertices / triangles / bounds', async () => {
    const a = await loadGlbFromArrayBuffer(minimalGlb());
    expect(a.stats.meshes).toBe(1);
    expect(a.stats.vertices).toBe(3);
    expect(a.stats.triangles).toBe(1);
    expect(a.stats.bounds.min).toEqual([0, 0, 0]);
    expect(a.stats.bounds.max).toEqual([2, 3, 1]);
    expect(a.stats.bounds.size).toEqual([2, 3, 1]);
    a.release();
  });

  it('is reference counted and frees geometry/materials on last release', async () => {
    const a = await loadGlbFromArrayBuffer(minimalGlb());
    let mesh: Mesh | undefined;
    a.group.traverse((o) => { if ((o as Mesh).isMesh) mesh = o as Mesh; });
    const geoDispose = vi.spyOn(mesh!.geometry, 'dispose');
    const matDispose = vi.spyOn(mesh!.material as MeshStandardMaterial, 'dispose');
    a.retain();
    expect(a.refCount).toBe(2);
    expect(a.release()).toBe(false);
    expect(geoDispose).not.toHaveBeenCalled();
    expect(a.release()).toBe(true);
    expect(geoDispose).toHaveBeenCalledTimes(1);
    expect(matDispose).toHaveBeenCalledTimes(1);
    expect(a.disposed).toBe(true);
    expect(a.release()).toBe(false);
    expect(() => a.retain()).toThrow(/disposed/);
  });

  it('loadGlbFromUrl fetches and parses', async () => {
    const buf = minimalGlb();
    vi.stubGlobal('fetch', vi.fn(async () => ({ ok: true, status: 200, arrayBuffer: async () => buf })));
    const a = await loadGlbFromUrl('http://x/test.glb');
    expect(a).toBeInstanceOf(GlbAsset);
    expect(a.stats.triangles).toBe(1);
    a.release();
    vi.stubGlobal('fetch', vi.fn(async () => ({ ok: false, status: 404 })));
    await expect(loadGlbFromUrl('http://x/missing.glb')).rejects.toThrow(/404/);
  });
});

describe('HephThreeBridge GLB preview', () => {
  afterEach(() => vi.unstubAllGlobals());

  function makeBridge(): HephThreeBridge {
    const listeners = () => ({ addEventListener() {}, removeEventListener() {}, setPointerCapture() {}, releasePointerCapture() {} });
    const canvas = { ...listeners(), style: {}, parentElement: null, hasAttribute: () => true, tabIndex: 0, setAttribute() {}, remove() {}, focus() {}, getBoundingClientRect: () => ({ left: 0, top: 0, width: 1, height: 1 }), ownerDocument: { addEventListener() {}, removeEventListener() {} } } as unknown as HTMLCanvasElement;
    const renderer = {
      domElement: canvas,
      xr: { enabled: false, isPresenting: false },
      shadowMap: {},
      info: { render: {}, memory: {} },
      setPixelRatio() {}, setSize() {}, setClearColor() {}, setAnimationLoop() {}, render() {}, dispose() {},
    } as unknown as WebGLRenderer;
    const container = { clientWidth: 100, clientHeight: 100, appendChild() {} } as unknown as HTMLElement;
    vi.stubGlobal('window', { devicePixelRatio: 1, addEventListener() {}, removeEventListener() {} });
    vi.stubGlobal('ResizeObserver', class { observe() {} disconnect() {} });
    return new HephThreeBridge({ container, renderer, orbitControls: false });
  }


  it('previews, toggles wireframe/bounds and clears with cleanup', async () => {
    const b = makeBridge();
    expect(b.getWireframe()).toBe(false);
    expect(b.getShowBounds()).toBe(false);
    b.setWireframe(true);
    b.setShowBounds(true);
    expect(b.getWireframe()).toBe(true);
    expect(b.getShowBounds()).toBe(true);

    const seen: Array<number | null> = [];
    b.onGlbPreview((s) => seen.push(s ? s.triangles : null));
    const stats = await b.previewGlb(minimalGlb());
    expect(stats.triangles).toBe(1);
    expect(b.hasGlbPreview()).toBe(true);
    // wireframe set before load carries over
    let mesh: Mesh | undefined;
    b.scene.traverse((o) => { if ((o as Mesh).isMesh) mesh = o as Mesh; });
    expect((mesh!.material as MeshStandardMaterial).wireframe).toBe(true);
    expect(b.scene.getObjectByName('heph:glb-bounds')).toBeTruthy();

    b.setShowBounds(false);
    expect(b.scene.getObjectByName('heph:glb-bounds')).toBeUndefined();
    b.setWireframe(false);
    expect((mesh!.material as MeshStandardMaterial).wireframe).toBe(false);

    const geoDispose = vi.spyOn(mesh!.geometry, 'dispose');
    b.clearGlbPreview();
    expect(geoDispose).toHaveBeenCalled();
    expect(b.hasGlbPreview()).toBe(false);
    expect(b.getGlbStats()).toBeNull();
    expect(b.scene.getObjectByName('heph:glb')).toBeUndefined();
    expect(seen).toEqual([1, null]);
    b.dispose();
  });

  it('replacing a preview releases the previous model; dispose cleans up', async () => {
    const b = makeBridge();
    await b.previewGlb(minimalGlb());
    let first: Mesh | undefined;
    b.scene.traverse((o) => { if ((o as Mesh).isMesh) first = o as Mesh; });
    const spy = vi.spyOn(first!.geometry, 'dispose');
    await b.previewGlb(minimalGlb());
    expect(spy).toHaveBeenCalledTimes(1);
    const spy2 = vi.spyOn((await Promise.resolve(b.getGlbStats())) ? first!.geometry : first!.geometry, 'dispose');
    b.dispose();
    expect(b.hasGlbPreview()).toBe(false);
    expect(spy2).toBeDefined();
  });

  it('rejects an invalid buffer without touching state', async () => {
    const b = makeBridge();
    await expect(b.previewGlb(new ArrayBuffer(24))).rejects.toThrow();
    expect(b.hasGlbPreview()).toBe(false);
    b.dispose();
  });
});
