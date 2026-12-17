import {
  AmbientLight,
  BoxGeometry,
  BufferGeometry,
  CanvasTexture,
  CapsuleGeometry,
  Color,
  ConeGeometry,
  CylinderGeometry,
  DirectionalLight,
  DoubleSide,
  Float32BufferAttribute,
  GridHelper,
  Group,
  HemisphereLight,
  Line,
  LineBasicMaterial,
  Material,
  Mesh,
  MeshBasicMaterial,
  MeshStandardMaterial,
  NearestFilter,
  Object3D,
  OrthographicCamera,
  PerspectiveCamera,
  PlaneGeometry,
  PointLight,
  SphereGeometry,
  SpotLight,
  SRGBColorSpace,
  TorusGeometry,
} from 'three';
import type { EntityDoc, MaterialDoc, PrimitiveMeshComponent, Sprite2DComponent, Tilemap2DComponent } from '@heph/api';

/**
 * Reference-counted GPU resource cache. Geometry/material/texture are shared between entities
 * by content key; the last user disposes them (blueprint §7: "最后一个使用者回收").
 */
export class ResourceCache {
  private readonly entries = new Map<string, { value: { dispose(): void }; refs: number }>();

  acquire<T extends { dispose(): void }>(key: string, make: () => T): T {
    const hit = this.entries.get(key);
    if (hit) {
      hit.refs++;
      return hit.value as T;
    }
    const value = make();
    this.entries.set(key, { value, refs: 1 });
    return value;
  }

  release(key: string): void {
    const e = this.entries.get(key);
    if (!e) return;
    e.refs--;
    if (e.refs <= 0) {
      e.value.dispose();
      this.entries.delete(key);
    }
  }

  get size(): number {
    return this.entries.size;
  }

  disposeAll(): void {
    for (const e of this.entries.values()) e.value.dispose();
    this.entries.clear();
  }
}

export interface BuiltNode {
  entity: EntityDoc;
  /** The entity's transform node (children entities attach here). */
  obj: Group;
  /** Cache keys this node holds references on. */
  keys: string[];
  /** Objects owning private (non-cached) GPU resources. */
  owned: Array<{ dispose(): void }>;
  perspective?: PerspectiveCamera;
  ortho?: OrthographicCamera;
  camera?: { active: boolean; priority: number };
  isSprite?: boolean;
}

const UID_KEY = 'hephUid';
export function uidOf(o: Object3D): string | undefined {
  let cur: Object3D | null = o;
  while (cur) {
    const u = cur.userData[UID_KEY];
    if (typeof u === 'string') return u;
    cur = cur.parent;
  }
  return undefined;
}

// ───────────────────────────── geometry & material ─────────────────────────────

function geometryFor(c: PrimitiveMeshComponent): { key: string; make: () => BufferGeometry } {
  const s = c.size;
  const key = `g:${c.kind}:${s.join(',')}`;
  const n = (i: number, d: number) => s[i] ?? d;
  const make = (): BufferGeometry => {
    switch (c.kind) {
      case 'box': return new BoxGeometry(n(0, 1), n(1, 1), n(2, 1));
      case 'sphere': return new SphereGeometry(n(0, 0.5), 32, 20);
      case 'cylinder': return new CylinderGeometry(n(0, 0.5), n(2, n(0, 0.5)), n(1, 1), 40);
      case 'cone': return new ConeGeometry(n(2, 0.5), n(1, 1), 32);
      case 'plane': return new PlaneGeometry(n(0, 1), n(1, 1)).rotateX(-Math.PI / 2);
      case 'torus': return new TorusGeometry(n(0, 1), n(1, 0.2), 16, 64);
      case 'capsule': return new CapsuleGeometry(n(0, 0.3), n(1, 1), 8, 16);
    }
  };
  return { key, make };
}

function materialKey(m: MaterialDoc): string {
  return `m:${m.color}:${m.metalness ?? 0}:${m.roughness ?? 0.6}:${m.emissive ?? ''}:${m.emissiveIntensity ?? 0}:${m.opacity ?? 1}:${m.wireframe ? 1 : 0}`;
}

function makeMaterial(m: MaterialDoc): MeshStandardMaterial {
  const mat = new MeshStandardMaterial({
    color: new Color(m.color),
    metalness: m.metalness ?? 0,
    roughness: m.roughness ?? 0.6,
    wireframe: m.wireframe ?? false,
  });
  if (m.emissive) {
    mat.emissive = new Color(m.emissive);
    mat.emissiveIntensity = m.emissiveIntensity ?? 1;
  }
  if (m.opacity !== undefined && m.opacity < 1) {
    mat.transparent = true;
    mat.opacity = m.opacity;
  }
  return mat;
}

// ───────────────────────────── procedural textures ─────────────────────────────

function canvasTexture(w: number, h: number, draw: (g: CanvasRenderingContext2D) => void, pixel = true): CanvasTexture {
  const canvas = document.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  const g = canvas.getContext('2d');
  if (g) draw(g);
  const tex = new CanvasTexture(canvas);
  tex.colorSpace = SRGBColorSpace;
  if (pixel) {
    tex.magFilter = NearestFilter;
    tex.minFilter = NearestFilter;
    tex.generateMipmaps = false;
  }
  return tex;
}

function proceduralTexture(name: string): CanvasTexture {
  switch (name) {
    case 'hero':
      return canvasTexture(32, 40, (g) => {
        g.fillStyle = '#2c3138'; g.fillRect(6, 14, 20, 22);       // body
        g.fillStyle = '#d9a31f'; g.fillRect(6, 24, 20, 4);        // belt
        g.fillStyle = '#e7c9a3'; g.fillRect(8, 2, 16, 14);        // head
        g.fillStyle = '#b8392e'; g.fillRect(6, 0, 20, 5);         // cap
        g.fillStyle = '#16181b'; g.fillRect(19, 7, 3, 3);         // eye
        g.fillStyle = '#16181b'; g.fillRect(6, 36, 8, 4); g.fillRect(18, 36, 8, 4);
      });
    case 'slime':
      return canvasTexture(32, 24, (g) => {
        g.fillStyle = '#4a9a6a';
        g.beginPath(); g.moveTo(2, 24); g.quadraticCurveTo(2, 2, 16, 2); g.quadraticCurveTo(30, 2, 30, 24); g.closePath(); g.fill();
        g.fillStyle = '#e6e3da'; g.fillRect(9, 10, 5, 5); g.fillRect(19, 10, 5, 5);
        g.fillStyle = '#16181b'; g.fillRect(11, 12, 2, 3); g.fillRect(21, 12, 2, 3);
      });
    case 'coin':
      return canvasTexture(24, 24, (g) => {
        g.fillStyle = '#d9a31f'; g.beginPath(); g.arc(12, 12, 10, 0, Math.PI * 2); g.fill();
        g.fillStyle = '#f0cf6a'; g.beginPath(); g.arc(12, 12, 6, 0, Math.PI * 2); g.fill();
        g.fillStyle = '#d9a31f'; g.fillRect(11, 7, 2, 10);
      });
    case 'flag':
      return canvasTexture(24, 48, (g) => {
        g.fillStyle = '#8c9199'; g.fillRect(3, 0, 3, 48);
        g.fillStyle = '#b8392e'; g.beginPath(); g.moveTo(6, 2); g.lineTo(22, 8); g.lineTo(6, 16); g.closePath(); g.fill();
      });
    case 'sky':
      return canvasTexture(4, 64, (g) => {
        const grad = g.createLinearGradient(0, 0, 0, 64);
        grad.addColorStop(0, '#5f8db5'); grad.addColorStop(1, '#b5cfe0');
        g.fillStyle = grad; g.fillRect(0, 0, 4, 64);
      }, false);
    case 'hills':
      return canvasTexture(256, 64, (g) => {
        g.fillStyle = '#6f8f86';
        g.beginPath(); g.moveTo(0, 64);
        for (let x = 0; x <= 256; x += 8) g.lineTo(x, 34 + Math.sin(x * 0.035) * 14 + Math.sin(x * 0.011) * 10);
        g.lineTo(256, 64); g.closePath(); g.fill();
      }, false);
    default:
      return canvasTexture(16, 16, (g) => {
        g.fillStyle = '#7b8490'; g.fillRect(0, 0, 16, 16);
        g.fillStyle = '#4b535d'; g.fillRect(0, 0, 8, 8); g.fillRect(8, 8, 8, 8);
      });
  }
}

function tilemapTexture(c: Tilemap2DComponent): CanvasTexture {
  const px = 16;
  return canvasTexture(c.columns * px, c.rows * px, (g) => {
    g.clearRect(0, 0, c.columns * px, c.rows * px);
    for (let r = 0; r < c.rows; r++) {
      for (let col = 0; col < c.columns; col++) {
        const id = c.tiles[r * c.columns + col] ?? 0;
        if (!id) continue;
        const color = c.palette[String(id)] ?? '#ff00ff';
        g.fillStyle = color;
        g.fillRect(col * px, r * px, px, px);
        g.fillStyle = 'rgba(255,255,255,0.14)';
        g.fillRect(col * px, r * px, px, 2);
        g.fillStyle = 'rgba(0,0,0,0.22)';
        g.fillRect(col * px, r * px + px - 2, px, 2);
        g.fillRect(col * px + px - 1, r * px, 1, px);
      }
    }
  });
}

// ───────────────────────────── builder ─────────────────────────────

export function buildNode(e: EntityDoc, cache: ResourceCache, sprites: { rank(uid: string): number }): BuiltNode {
  const obj = new Group();
  obj.name = e.name;
  obj.userData[UID_KEY] = e.uid;
  const node: BuiltNode = { entity: e, obj, keys: [], owned: [] };
  const c = e.components;

  if (c.primitiveMesh) {
    const g = geometryFor(c.primitiveMesh);
    const mk = materialKey(c.primitiveMesh.material);
    const geo = cache.acquire(g.key, g.make);
    const mat = cache.acquire(mk, () => makeMaterial(c.primitiveMesh!.material));
    node.keys.push(g.key, mk);
    const mesh = new Mesh(geo, mat as Material);
    mesh.castShadow = c.primitiveMesh.castShadow ?? false;
    mesh.receiveShadow = c.primitiveMesh.receiveShadow ?? false;
    mesh.name = `${e.name}:mesh`;
    obj.add(mesh);
  }

  if (c.light) {
    const l = c.light;
    const color = new Color(l.color);
    switch (l.kind) {
      case 'directional': {
        const d = new DirectionalLight(color, l.intensity);
        d.castShadow = l.castShadow ?? false;
        d.shadow.mapSize.set(2048, 2048);
        const sc = d.shadow.camera;
        sc.left = -60; sc.right = 60; sc.top = 60; sc.bottom = -60; sc.near = 1; sc.far = 200;
        d.target.position.set(0, 0, -20);
        d.add(d.target); // aims along the entity's local -Z
        obj.add(d);
        node.owned.push({ dispose: () => d.shadow.dispose() });
        break;
      }
      case 'point': {
        const p = new PointLight(color, l.intensity, l.range ?? 0);
        p.castShadow = l.castShadow ?? false;
        obj.add(p);
        node.owned.push({ dispose: () => p.shadow.dispose() });
        break;
      }
      case 'spot': {
        const s = new SpotLight(color, l.intensity, l.range ?? 0, ((l.angleDeg ?? 40) * Math.PI) / 180, 0.3);
        s.castShadow = l.castShadow ?? false;
        s.target.position.set(0, 0, -1);
        s.add(s.target);
        obj.add(s);
        node.owned.push({ dispose: () => s.shadow.dispose() });
        break;
      }
      case 'ambient':
        obj.add(new AmbientLight(color, l.intensity));
        break;
      case 'hemisphere':
        obj.add(new HemisphereLight(color, new Color(l.groundColor ?? '#444444'), l.intensity));
        break;
    }
  }

  if (c.camera) {
    const cam = new PerspectiveCamera(c.camera.fovDeg, 1, c.camera.near, c.camera.far);
    cam.name = `${e.name}:camera`;
    obj.add(cam);
    node.perspective = cam;
    node.camera = { active: c.camera.active ?? false, priority: c.camera.priority ?? 0 };
  }

  if (c.camera2d) {
    const cam = new OrthographicCamera(-1, 1, 1, -1, c.camera2d.near ?? 0.1, c.camera2d.far ?? 100);
    cam.userData['orthoHeight'] = c.camera2d.orthoHeight;
    cam.name = `${e.name}:camera2d`;
    obj.add(cam);
    node.ortho = cam;
    node.camera = { active: c.camera2d.active ?? false, priority: c.camera2d.priority ?? 0 };
  }

  if (c.grid) {
    const grid = new GridHelper(c.grid.size, c.grid.divisions, new Color(c.grid.centerColor ?? '#666666'), new Color(c.grid.color ?? '#444444'));
    const mats = Array.isArray(grid.material) ? grid.material : [grid.material];
    for (const m of mats) { m.transparent = true; m.opacity = 0.6; m.depthWrite = false; }
    grid.userData['nonPickable'] = true;
    obj.add(grid);
    node.owned.push({ dispose: () => { grid.geometry.dispose(); for (const m of mats) m.dispose(); } });
  }

  if (c.sprite2d) {
    buildSprite(node, c.sprite2d, cache, sprites.rank(e.uid));
  }

  if (c.tilemap2d) {
    const t = c.tilemap2d;
    const texture = tilemapTexture(t);
    const w = t.columns * t.tileSize;
    const h = t.rows * t.tileSize;
    const geo = new PlaneGeometry(w, h);
    const mat = new MeshBasicMaterial({ map: texture, transparent: true, alphaTest: 0.02, side: DoubleSide });
    const mesh = new Mesh(geo, mat);
    mesh.position.set(w / 2, h / 2, t.order * 0.01);
    mesh.renderOrder = t.order;
    mesh.name = `${e.name}:tilemap`;
    obj.add(mesh);
    node.owned.push(geo, mat, texture);
    node.isSprite = true;
  }

  if (c.xrController?.ray) {
    const geo = new BufferGeometry();
    geo.setAttribute('position', new Float32BufferAttribute([0, 0, 0, 0, 0, -3], 3));
    const mat = new LineBasicMaterial({ color: c.xrController.hand === 'left' ? 0x4f8fd6 : 0xe08a3c, transparent: true, opacity: 0.85 });
    const line = new Line(geo, mat);
    line.userData['nonPickable'] = true;
    line.name = `${e.name}:ray`;
    obj.add(line);
    node.owned.push(geo, mat);
  }

  return node;
}

function buildSprite(node: BuiltNode, s: Sprite2DComponent, cache: ResourceCache, rank: number): void {
  const name = s.texture.startsWith('procedural:') ? s.texture.slice('procedural:'.length) : s.texture;
  const texKey = `t:${name}`;
  const tex = cache.acquire(texKey, () => proceduralTexture(name));
  const geoKey = 'g:sprite-quad';
  const geo = cache.acquire(geoKey, () => new PlaneGeometry(1, 1));
  node.keys.push(texKey, geoKey);
  const mat = new MeshBasicMaterial({
    map: tex,
    color: new Color(s.color ?? '#ffffff'),
    transparent: true,
    alphaTest: 0.02,
    opacity: s.opacity ?? 1,
    side: DoubleSide,
  });
  const mesh = new Mesh(geo, mat);
  mesh.scale.set(s.size[0], s.size[1], 1);
  // Stable order: `order` first, uid rank breaks ties; z-layering keeps it correct in 3D views too.
  mesh.position.z = s.order * 0.01 + rank * 0.00001;
  mesh.renderOrder = s.order * 1000 + rank;
  mesh.name = `${node.entity.name}:sprite`;
  node.obj.add(mesh);
  node.owned.push(mat);
  node.isSprite = true;
}

