import { Box3, BufferGeometry, Group, Material, Mesh, type Object3D, Texture, Vector3 } from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';

export interface GlbStats {
  meshes: number;
  vertices: number;
  triangles: number;
  /** World-space AABB of the loaded model (identity root transform). */
  bounds: { min: [number, number, number]; max: [number, number, number]; size: [number, number, number] };
}

const GLB_MAGIC = 0x46546c67; // "glTF" little-endian
const CHUNK_JSON = 0x4e4f534a;

/**
 * A loaded `.glb`. Reference counted: every holder calls `retain()` / `release()`;
 * GPU resources (geometries, materials, textures) are freed when the count hits 0.
 */
export class GlbAsset {
  readonly group: Group;
  readonly stats: GlbStats;
  private refs = 1;
  private freed = false;

  constructor(group: Group, stats: GlbStats) {
    this.group = group;
    this.stats = stats;
  }

  get refCount(): number { return this.refs; }
  get disposed(): boolean { return this.freed; }

  retain(): this {
    if (this.freed) throw new Error('GlbAsset already disposed');
    this.refs++;
    return this;
  }

  /** Drops one reference; returns true when resources were actually freed. */
  release(): boolean {
    if (this.freed) return false;
    this.refs--;
    if (this.refs > 0) return false;
    this.dispose();
    return true;
  }

  /** Forces cleanup regardless of the reference count. */
  dispose(): void {
    if (this.freed) return;
    this.freed = true;
    this.refs = 0;
    disposeGroup(this.group);
  }
}

export interface GlbHeader {
  version: number;
  /** Declared total length in bytes. */
  length: number;
  jsonLength: number;
}

/** Validates the 12-byte GLB header + first JSON chunk header; throws a descriptive Error when invalid. */
export function validateGlbHeader(buffer: ArrayBuffer): GlbHeader {
  if (buffer.byteLength < 20) throw new Error(`Invalid GLB: file too small (${buffer.byteLength} bytes)`);
  const dv = new DataView(buffer);
  if (dv.getUint32(0, true) !== GLB_MAGIC) throw new Error('Invalid GLB: bad magic (expected "glTF")');
  const version = dv.getUint32(4, true);
  if (version !== 2) throw new Error(`Unsupported GLB version ${version} (glTF 2.0 required)`);
  const length = dv.getUint32(8, true);
  if (length > buffer.byteLength) throw new Error(`Invalid GLB: declared length ${length} exceeds buffer (${buffer.byteLength})`);
  const jsonLength = dv.getUint32(12, true);
  if (dv.getUint32(16, true) !== CHUNK_JSON) throw new Error('Invalid GLB: first chunk is not JSON');
  if (20 + jsonLength > buffer.byteLength) throw new Error('Invalid GLB: JSON chunk overruns buffer');
  return { version, length, jsonLength };
}

export function computeGlbStats(group: Group): GlbStats {
  let meshes = 0;
  let vertices = 0;
  let triangles = 0;
  const box = new Box3();
  const tmp = new Box3();
  group.updateWorldMatrix(true, true);
  group.traverse((o) => {
    const m = o as Mesh;
    if (!m.isMesh) return;
    const g = m.geometry as BufferGeometry;
    meshes++;
    const pos = g.getAttribute('position');
    const vc = pos ? pos.count : 0;
    vertices += vc;
    triangles += Math.floor((g.index ? g.index.count : vc) / 3);
    if (!g.boundingBox) g.computeBoundingBox();
    if (g.boundingBox) box.union(tmp.copy(g.boundingBox).applyMatrix4(m.matrixWorld));
  });
  const min = box.isEmpty() ? new Vector3() : box.min;
  const max = box.isEmpty() ? new Vector3() : box.max;
  const size = new Vector3().subVectors(max, min);
  return {
    meshes,
    vertices,
    triangles,
    bounds: { min: [min.x, min.y, min.z], max: [max.x, max.y, max.z], size: [size.x, size.y, size.z] },
  };
}

/** Frees geometries, materials and textures of every mesh under `root`. */
export function disposeGroup(root: Object3D): void {
  root.traverse((o) => {
    const m = o as Mesh;
    if (!m.isMesh && !(o as { isLine?: boolean }).isLine && !(o as { isPoints?: boolean }).isPoints) return;
    m.geometry?.dispose();
    const mats = Array.isArray(m.material) ? m.material : [m.material];
    for (const mat of mats as Material[]) {
      if (!mat) continue;
      for (const v of Object.values(mat)) if (v && (v as Texture).isTexture) (v as Texture).dispose();
      mat.dispose();
    }
  });
  root.removeFromParent();
  root.clear();
}

/** Parses a binary glTF 2.0 container. Rejects on invalid headers or loader errors. */
export function loadGlbFromArrayBuffer(buffer: ArrayBuffer): Promise<GlbAsset> {
  try {
    validateGlbHeader(buffer);
  } catch (e) {
    return Promise.reject(e);
  }
  return new Promise<GlbAsset>((resolve, reject) => {
    new GLTFLoader().parse(
      buffer,
      '',
      (gltf) => {
        const group = new Group();
        group.name = 'heph:glb';
        group.userData['nonPickable'] = true;
        group.add(gltf.scene);
        resolve(new GlbAsset(group, computeGlbStats(group)));
      },
      (err) => reject(err instanceof Error ? err : new Error(String((err as { message?: string })?.message ?? err))),
    );
  });
}

export async function loadGlbFromUrl(url: string, init?: RequestInit): Promise<GlbAsset> {
  const res = await fetch(url, init);
  if (!res.ok) throw new Error(`GLB fetch failed: HTTP ${res.status} ${url}`);
  return loadGlbFromArrayBuffer(await res.arrayBuffer());
}

/** Applies wireframe to every material of `root`. */
export function setGroupWireframe(root: Group, on: boolean): void {
  root.traverse((o) => {
    const m = o as Mesh;
    if (!m.isMesh) return;
    const mats = Array.isArray(m.material) ? m.material : [m.material];
    for (const mat of mats) {
      const w = mat as Material & { wireframe?: boolean };
      if ('wireframe' in w) {
        w.wireframe = on;
        w.needsUpdate = true;
      }
    }
  });
}
