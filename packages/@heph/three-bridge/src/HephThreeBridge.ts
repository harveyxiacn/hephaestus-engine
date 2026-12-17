import {
  AxesHelper,
  Box3,
  Box3Helper,
  BoxGeometry,
  BufferGeometry,
  Color,
  DirectionalLight,
  EdgesGeometry,
  Euler,
  FogExp2,
  Float32BufferAttribute,
  Group,
  HemisphereLight,
  Line,
  LineBasicMaterial,
  LineSegments,
  Material,
  Mesh,
  MOUSE,
  Object3D,
  OrthographicCamera,
  PCFSoftShadowMap,
  PerspectiveCamera,
  PlaneGeometry,
  Quaternion,
  Raycaster,
  Scene,
  ShadowMaterial,
  Vector2,
  Vector3,
  WebGLRenderer,
} from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import type {
  Bridge,
  Frame,
  Pose,
  PresentationMode,
  SceneDoc,
  XRCap,
  XRInputFrame,
  XRMode,
} from '@heph/api';
import type { BridgeAdapter, Unsubscribe } from './adapters/types';
import { lerpPose } from './math';
import { GlbAsset, loadGlbFromArrayBuffer, loadGlbFromUrl, setGroupWireframe, type GlbStats } from './glb';
import { buildNode, ResourceCache, uidOf, type BuiltNode } from './sceneBuilder';
import {
  isXRModeSupported,
  XRRealInput,
  XRSimulator,
  xrSessionInit,
  xrSessionMode,
} from './xr';

export interface HephThreeBridgeOptions {
  /** Element the canvas is mounted into. Sized with ResizeObserver. */
  container: HTMLElement;
  /** Host-owned renderer. When given, the bridge never disposes it. */
  renderer?: WebGLRenderer;
  mode?: PresentationMode;
  /** Free-fly orbit controls (editor viewport). Default true. */
  orbitControls?: boolean;
  /** Draw a faint editor ground grid in 3D modes. Default true. */
  viewportGrid?: boolean;
  /** `free` = editor camera, `scene` = the active camera entity. Default `free`. */
  cameraSource?: 'free' | 'scene';
  maxPixelRatio?: number;
}

export interface BridgeStats {
  fps: number;
  frameMs: number;
  drawCalls: number;
  triangles: number;
  geometries: number;
  textures: number;
  nodes: number;
  cachedResources: number;
  tick: string;
  alpha: number;
}

export type XRSessionState = { active: boolean; mode: XRMode | null; blend?: string };

const SELECT_COLOR = 0xf0a030;
const HOVER_COLOR = 0x6aa8ff;
const HIDDEN_IN_PASSTHROUGH = new Set(['world', 'road']);

/**
 * Hephaestus → Three.js bridge. A read-only projection of committed sim state:
 * it renders, picks (cosmetic) and collects input, but never mutates the world.
 */
export class HephThreeBridge implements Bridge {
  readonly renderer: WebGLRenderer;
  readonly scene = new Scene();
  readonly xrSimulator = new XRSimulator();

  private readonly container: HTMLElement;
  private readonly ownsRenderer: boolean;
  private readonly cache = new ResourceCache();
  private readonly worldRoot = new Group();
  private readonly helpers = new Group();
  private readonly nodes = new Map<string, BuiltNode>();
  private readonly nodeParent = new Map<string, string | null>();

  private readonly persp = new PerspectiveCamera(60, 1, 0.05, 2000);
  private readonly ortho = new OrthographicCamera(-10, 10, 10, -10, -500, 2000);
  private static readonly ORTHO_H = 10;
  private controls: OrbitControls | undefined;
  private readonly useOrbit: boolean;
  private readonly showGrid: boolean;
  private viewportGrid: Object3D | undefined;
  private cameraSource: 'free' | 'scene';
  private mode: PresentationMode;
  private doc: SceneDoc | undefined;
  private sceneId: string | undefined;
  private dimension: '2d' | '3d' = '3d';

  private prev: Frame | undefined;
  private cur: Frame | undefined;
  private prevMap = new Map<string, Pose>();
  private prevMapFor: Frame | undefined;
  private lastFrameAt = 0;
  private tickMs = 1000 / 60;
  private paused = true;

  private adapter: BridgeAdapter | undefined;
  private adapterOffs: Unsubscribe[] = [];

  // picking (cosmetic only)
  private readonly raycaster = new Raycaster();
  private readonly ptr = new Vector2();
  private ptrInside = false;
  private hoverDirty = false;
  private downAt: { x: number; y: number } | undefined;
  private selected: string | null = null;
  private hovered: string | null = null;
  private readonly selBox = new Box3Helper(new Box3(), SELECT_COLOR);
  private readonly hovBox = new Box3Helper(new Box3(), HOVER_COLOR);
  private readonly selAxes = new AxesHelper(0.8);
  private readonly selectCbs = new Set<(uid: string | null) => void>();
  private readonly hoverCbs = new Set<(uid: string | null) => void>();
  private readonly modeCbs = new Set<(mode: PresentationMode) => void>();
  private readonly xrCbs = new Set<(s: XRSessionState) => void>();

  // XR
  private xrSession: XRSession | undefined;
  private xrMode: XRMode | null = null;
  private realInput: XRRealInput | undefined;
  private readonly simGizmo = new Group();
  private simGizmoParts: { head: Group; left: Group; right: Group } | undefined;
  private arFloor: Mesh | undefined;
  private mrOverlay: Group | undefined;
  private readonly xrButtons: Array<() => void> = [];

  // loop / stats
  private lastTime = 0;
  private fps = 0;
  private frameMs = 0;
  private alpha = 1;
  private disposed = false;
  private ro: ResizeObserver | undefined;
  private readonly cleanups: Array<() => void> = [];
  private firstFramed = false;

  // GLB preview (Forge asset workshop)
  private glb: GlbAsset | undefined;
  private glbLights: Group | undefined;
  private glbBounds: Box3Helper | undefined;
  private wireframe = false;
  private showBounds = false;
  private glbToken = 0;
  private readonly glbCbs = new Set<(stats: GlbStats | null) => void>();

  constructor(opts: HephThreeBridgeOptions) {
    this.container = opts.container;
    this.mode = opts.mode ?? '3d';
    this.useOrbit = opts.orbitControls ?? true;
    this.showGrid = opts.viewportGrid ?? true;
    this.cameraSource = opts.cameraSource ?? 'free';

    if (opts.renderer) {
      this.renderer = opts.renderer;
      this.ownsRenderer = false;
    } else {
      this.renderer = new WebGLRenderer({ antialias: true, alpha: true, powerPreference: 'high-performance' });
      this.ownsRenderer = true;
    }
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, opts.maxPixelRatio ?? 2));
    this.renderer.shadowMap.enabled = true;
    this.renderer.shadowMap.type = PCFSoftShadowMap;
    // WebXR is always switched on; sessions are opt-in via enterXR()/createXRButton().
    this.renderer.xr.enabled = true;
    const canvas = this.renderer.domElement;
    canvas.style.display = 'block';
    canvas.style.width = '100%';
    canvas.style.height = '100%';
    canvas.style.touchAction = 'none';
    if (canvas.parentElement !== this.container) this.container.appendChild(canvas);

    this.worldRoot.name = 'heph:world';
    this.scene.add(this.worldRoot, this.helpers, this.simGizmo);
    this.helpers.name = 'heph:editor-helpers';
    for (const h of [this.selBox, this.hovBox, this.selAxes]) {
      h.visible = false;
      h.userData['nonPickable'] = true;
      this.helpers.add(h);
    }
    this.persp.position.set(14, 10, 18);
    this.ortho.position.set(0, 50, 0);
    this.buildSimGizmo();
    this.xrSimulator.attach(canvas);

    this.attachDom(canvas);
    this.resize();
    this.ro = new ResizeObserver(() => this.resize());
    this.ro.observe(this.container);

    this.applyMode(true);
    this.renderer.setAnimationLoop((t) => this.loop(t));
  }

  get canvas(): HTMLCanvasElement {
    return this.renderer.domElement;
  }

  // ───────────────────────────── adapters ─────────────────────────────

  /**
   * Connects the bridge to a data source: connect → load scene → follow frames.
   * The adapter stays owned by the caller (the bridge only unsubscribes).
   */
  async useAdapter(adapter: BridgeAdapter, sceneId?: string): Promise<void> {
    this.detachAdapter();
    this.adapter = adapter;
    await adapter.connect();
    const snap = await adapter.loadScene(sceneId);
    await this.load(snap.scene);
    this.sceneId = snap.scene.id;
    this.setTickRate(adapter.status().hz);
    this.pushFrame(snap.frame, true);
    this.paused = adapter.status().paused;
    this.adapterOffs.push(
      adapter.onFrame((f) => this.pushFrame(f)),
      adapter.onStatus((s) => {
        this.paused = s.paused;
        this.setTickRate(s.hz);
      }),
      adapter.onSceneChanged(async (s) => {
        await this.load(s.scene);
        this.pushFrame(s.frame, true);
      }),
    );
  }

  detachAdapter(): void {
    for (const off of this.adapterOffs) off();
    this.adapterOffs = [];
    this.adapter = undefined;
  }

  private setTickRate(hz: number): void {
    if (hz > 0) this.tickMs = 1000 / hz;
  }

  /** Feeds a committed frame. Non-adjacent / different-tree frames snap (no interpolation). */
  pushFrame(frame: Frame, snap = false): void {
    const cur = this.cur;
    let adjacent = false;
    if (cur && !snap && cur.treeHash === frame.treeHash) {
      try {
        adjacent = BigInt(frame.tick) - BigInt(cur.tick) === 1n;
      } catch {
        adjacent = false;
      }
    }
    this.prev = adjacent && cur ? cur : frame;
    this.cur = frame;
    this.lastFrameAt = performance.now();
    if (!adjacent) this.present(frame, frame, 1);
  }

  // ───────────────────────────── Bridge contract ─────────────────────────────

  async load(scene: SceneDoc): Promise<void> {
    this.clearNodes();
    this.doc = scene;
    this.dimension = scene.dimension ?? (scene.entities.some((e) => e.components.sprite2d || e.components.tilemap2d) ? '2d' : '3d');

    const rank = new Map<string, number>();
    [...scene.entities].map((e) => e.uid).sort().forEach((u, i) => rank.set(u, i));
    const sprites = { rank: (uid: string) => rank.get(uid) ?? 0 };

    // 1) build all nodes keyed by UID (parent order independent)
    for (const e of scene.entities) {
      const node = buildNode(e, this.cache, sprites);
      this.applyPose(node, { uid: e.uid, parent: e.parent, pos: e.transform.pos, rot: e.transform.rot, scale: e.transform.scale });
      node.obj.visible = e.active !== false;
      this.nodes.set(e.uid, node);
    }
    // 2) link parents, guarding against missing parents and cycles
    for (const e of scene.entities) this.link(e.uid, e.parent);

    this.prev = undefined;
    this.cur = undefined;
    this.prevMapFor = undefined;
    this.applyEnvironment(scene);
    if (this.selected && !this.nodes.has(this.selected)) this.select(null);
    this.applyMode(!this.firstFramed || this.sceneId !== scene.id);
    this.sceneId = scene.id;
    this.firstFramed = true;
  }

  private link(uid: string, parentUid: string | null): void {
    const node = this.nodes.get(uid);
    if (!node) return;
    let parent = parentUid ? this.nodes.get(parentUid) : undefined;
    // cycle guard
    let p: string | null | undefined = parentUid;
    let hops = 0;
    while (p && hops++ < 10000) {
      if (p === uid) { parent = undefined; break; }
      p = this.nodeParent.get(p) ?? this.nodes.get(p)?.entity.parent;
    }
    (parent ? parent.obj : this.worldRoot).add(node.obj);
    this.nodeParent.set(uid, parent ? parentUid : null);
  }

  present(previous: Frame, current: Frame, alpha: number): void {
    if (this.prevMapFor !== previous) {
      this.prevMap = new Map(previous.poses.map((p) => [p.uid, p]));
      this.prevMapFor = previous;
    }
    const interp = previous !== current && previous.treeHash === current.treeHash && alpha < 1;
    const a = Math.min(1, Math.max(0, alpha));
    for (const pose of current.poses) {
      const node = this.nodes.get(pose.uid);
      if (!node) continue;
      let p = pose;
      if (interp) {
        const pp = this.prevMap.get(pose.uid);
        if (pp && pp.parent === pose.parent) p = lerpPose(pp, pose, a);
      }
      if ((this.nodeParent.get(pose.uid) ?? null) !== pose.parent) this.link(pose.uid, pose.parent);
      this.applyPose(node, p);
    }
  }

  private applyPose(node: BuiltNode, p: Pose): void {
    node.obj.position.set(p.pos[0], p.pos[1], p.pos[2]);
    node.obj.quaternion.set(p.rot[0], p.rot[1], p.rot[2], p.rot[3]);
    node.obj.scale.set(p.scale[0], p.scale[1], p.scale[2]);
  }

  private clearNodes(): void {
    this.clearMrOverlay();
    for (const node of this.nodes.values()) {
      node.obj.removeFromParent();
      for (const k of node.keys) this.cache.release(k);
      for (const o of node.owned) o.dispose();
    }
    this.nodes.clear();
    this.nodeParent.clear();
    this.hovered = null;
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.renderer.setAnimationLoop(null);
    this.detachAdapter();
    void this.exitXR();
    this.realInput?.dispose();
    this.xrSimulator.detach();
    this.ro?.disconnect();
    for (const off of this.cleanups) off();
    for (const off of this.xrButtons) off();
    this.cleanups.length = 0;
    this.controls?.dispose();
    this.clearGlbPreview();
    this.glbCbs.clear();
    this.clearNodes();
    this.cache.disposeAll();
    for (const h of [this.selBox, this.hovBox]) {
      h.geometry.dispose();
      (h.material as Material).dispose();
    }
    this.selAxes.dispose();
    this.disposeGizmo();
    if (this.arFloor) {
      this.arFloor.geometry.dispose();
      (this.arFloor.material as Material).dispose();
    }
    if (this.viewportGrid) this.disposeObject(this.viewportGrid);
    this.scene.clear();
    this.selectCbs.clear();
    this.hoverCbs.clear();
    this.modeCbs.clear();
    this.xrCbs.clear();
    if (this.ownsRenderer) {
      this.renderer.dispose();
      this.renderer.domElement.remove();
    }
  }

  private disposeObject(o: Object3D): void {
    o.traverse((c) => {
      const m = c as Mesh;
      m.geometry?.dispose?.();
      const mat = m.material as Material | Material[] | undefined;
      if (Array.isArray(mat)) mat.forEach((x) => x.dispose());
      else mat?.dispose?.();
    });
    o.removeFromParent();
  }

  // ───────────────────────────── presentation modes ─────────────────────────────

  getMode(): PresentationMode { return this.mode; }
  getSceneDoc(): SceneDoc | undefined { return this.doc; }
  getSceneDimension(): '2d' | '3d' { return this.dimension; }

  setMode(mode: PresentationMode): void {
    if (mode === this.mode) return;
    const wasOrtho = this.mode === '2d';
    this.mode = mode;
    this.applyMode(wasOrtho !== (mode === '2d'));
    for (const cb of this.modeCbs) cb(mode);
  }

  onModeChange(cb: (m: PresentationMode) => void): Unsubscribe {
    this.modeCbs.add(cb);
    return () => this.modeCbs.delete(cb);
  }

  setCameraSource(src: 'free' | 'scene'): void {
    this.cameraSource = src;
    this.rebuildControls();
  }

  getCameraSource(): 'free' | 'scene' { return this.cameraSource; }

  private isPassthrough(): boolean {
    return this.mode === 'ar' || this.mode === 'mr';
  }

  private applyMode(reframe: boolean): void {
    const passthrough = this.isPassthrough();
    // background: opaque for 2D/3D/VR; transparent canvas for AR/MR (page or camera feed shows through)
    const env = this.doc?.environment;
    const bg = env?.background ?? '#1b1e23';
    if (passthrough) {
      this.scene.background = null;
      this.scene.fog = null;
      this.renderer.setClearColor(0x000000, 0);
    } else {
      this.scene.background = new Color(bg);
      this.renderer.setClearColor(new Color(bg), 1);
      this.applyFog();
    }
    // real-world surfaces replace virtual ground in AR/MR
    for (const node of this.nodes.values()) {
      const tags = node.entity.tags ?? [];
      const hide = passthrough && tags.some((t) => HIDDEN_IN_PASSTHROUGH.has(t));
      node.obj.visible = node.entity.active !== false && !hide;
    }
    this.syncArFloor(passthrough);
    this.syncMrOverlay(this.mode === 'mr');
    this.syncViewportGrid();
    this.simGizmo.visible = this.isXRMode() && !this.renderer.xr.isPresenting;
    if (reframe) this.frameAll(); else this.rebuildControls();
    this.resize();
  }

  private isXRMode(): boolean {
    return this.mode === 'vr' || this.mode === 'ar' || this.mode === 'mr';
  }

  private applyEnvironment(scene: SceneDoc): void {
    if (!this.isPassthrough()) {
      const bg = scene.environment?.background ?? '#1b1e23';
      this.scene.background = new Color(bg);
      this.renderer.setClearColor(new Color(bg), 1);
      this.applyFog();
    }
  }

  private applyFog(): void {
    const fog = this.doc?.environment?.fog;
    this.scene.fog = fog ? new FogExp2(new Color(fog.color), fog.density) : null;
  }

  private syncArFloor(on: boolean): void {
    if (on && !this.arFloor) {
      const geo = new PlaneGeometry(60, 60).rotateX(-Math.PI / 2);
      const mat = new ShadowMaterial({ opacity: 0.3 });
      this.arFloor = new Mesh(geo, mat);
      this.arFloor.receiveShadow = true;
      this.arFloor.userData['nonPickable'] = true;
      this.arFloor.name = 'heph:ar-shadow-catcher';
      this.helpers.add(this.arFloor);
    }
    if (this.arFloor) this.arFloor.visible = on && this.dimension === '3d';
  }

  /** MR: show hidden world surfaces as faint wireframe "scene mesh" occluder proxies. */
  private syncMrOverlay(on: boolean): void {
    this.clearMrOverlay();
    if (!on) return;
    const group = new Group();
    group.name = 'heph:mr-scene-mesh';
    const mat = new LineBasicMaterial({ color: 0x5c7fa3, transparent: true, opacity: 0.35 });
    group.userData['mat'] = mat;
    for (const node of this.nodes.values()) {
      const tags = node.entity.tags ?? [];
      if (!tags.some((t) => HIDDEN_IN_PASSTHROUGH.has(t))) continue;
      node.obj.traverse((o) => {
        const m = o as Mesh;
        if (!m.isMesh || o.parent !== node.obj) return;
        const edges = new LineSegments(new EdgesGeometry(m.geometry, 40), mat);
        edges.userData['nonPickable'] = true;
        edges.visible = true;
        node.obj.add(edges);
        (group.userData['edges'] ??= [] as LineSegments[]).push(edges);
      });
      node.obj.visible = true;
      node.obj.traverse((o) => {
        const m = o as Mesh;
        if (m.isMesh) m.visible = false; // hide solid surface, keep wire proxy
      });
    }
    this.mrOverlay = group;
  }

  private clearMrOverlay(): void {
    const g = this.mrOverlay;
    if (!g) return;
    const edges = (g.userData['edges'] ?? []) as LineSegments[];
    for (const e of edges) {
      e.removeFromParent();
      e.geometry.dispose();
    }
    (g.userData['mat'] as Material | undefined)?.dispose();
    // restore hidden solids
    for (const node of this.nodes.values()) node.obj.traverse((o) => { if ((o as Mesh).isMesh) o.visible = true; });
    this.mrOverlay = undefined;
  }

  private syncViewportGrid(): void {
    if (!this.showGrid) return;
    const want = this.dimension === '3d' && this.mode !== 'ar' && this.mode !== 'mr' && !this.hasSceneGrid();
    if (want && !this.viewportGrid) {
      const g = new Group();
      const lines = new LineSegments(
        gridGeometry(100, 50),
        new LineBasicMaterial({ color: 0x3a414b, transparent: true, opacity: 0.45, depthWrite: false }),
      );
      g.add(lines);
      g.userData['nonPickable'] = true;
      lines.userData['nonPickable'] = true;
      g.position.y = -0.02;
      this.helpers.add(g);
      this.viewportGrid = g;
    }
    if (this.viewportGrid) this.viewportGrid.visible = want;
  }

  private hasSceneGrid(): boolean {
    return !!this.doc?.entities.some((e) => e.components.grid);
  }

  // ───────────────────────────── GLB preview ─────────────────────────────

  /**
   * Previews a `.glb` (ArrayBuffer or URL) in place of the scene world. The previous preview is released.
   * Resolves with mesh/vertex/triangle/bounds stats; the newest call wins when calls race.
   */
  async previewGlb(bufferOrUrl: ArrayBuffer | string): Promise<GlbStats> {
    const token = ++this.glbToken;
    const asset = typeof bufferOrUrl === 'string' ? await loadGlbFromUrl(bufferOrUrl) : await loadGlbFromArrayBuffer(bufferOrUrl);
    if (this.disposed || token !== this.glbToken) {
      asset.release();
      throw new Error('GLB preview superseded');
    }
    this.releaseGlb();
    this.glb = asset;
    this.worldRoot.visible = false;
    this.scene.add(asset.group);
    setGroupWireframe(asset.group, this.wireframe);
    this.ensureGlbLights().visible = true;
    this.syncGlbBounds();
    this.syncViewportGrid();
    this.frameAll();
    for (const cb of this.glbCbs) cb(asset.stats);
    return asset.stats;
  }

  /** Removes the GLB preview, frees its resources and restores the scene world. */
  clearGlbPreview(): void {
    this.glbToken++;
    const had = !!this.glb;
    this.releaseGlb();
    this.worldRoot.visible = true;
    if (this.glbLights) this.glbLights.visible = false;
    if (this.disposed) return;
    if (had) {
      this.frameAll();
      for (const cb of this.glbCbs) cb(null);
    }
  }

  getGlbStats(): GlbStats | null { return this.glb?.stats ?? null; }
  hasGlbPreview(): boolean { return !!this.glb; }

  onGlbPreview(cb: (stats: GlbStats | null) => void): Unsubscribe {
    this.glbCbs.add(cb);
    return () => this.glbCbs.delete(cb);
  }

  setWireframe(on: boolean): void {
    this.wireframe = on;
    if (this.glb) setGroupWireframe(this.glb.group, on);
  }

  getWireframe(): boolean { return this.wireframe; }

  setShowBounds(on: boolean): void {
    this.showBounds = on;
    this.syncGlbBounds();
  }

  getShowBounds(): boolean { return this.showBounds; }

  private releaseGlb(): void {
    if (this.glbBounds) {
      this.glbBounds.removeFromParent();
      this.glbBounds.geometry.dispose();
      (this.glbBounds.material as Material).dispose();
      this.glbBounds = undefined;
    }
    const a = this.glb;
    this.glb = undefined;
    a?.release();
  }

  private syncGlbBounds(): void {
    if (this.glbBounds) {
      this.glbBounds.removeFromParent();
      this.glbBounds.geometry.dispose();
      (this.glbBounds.material as Material).dispose();
      this.glbBounds = undefined;
    }
    if (!this.glb || !this.showBounds) return;
    const b = this.glb.stats.bounds;
    const helper = new Box3Helper(new Box3(new Vector3(...b.min), new Vector3(...b.max)), 0x4fd0a0);
    helper.userData['nonPickable'] = true;
    helper.name = 'heph:glb-bounds';
    this.helpers.add(helper);
    this.glbBounds = helper;
  }

  private ensureGlbLights(): Group {
    if (!this.glbLights) {
      const g = new Group();
      g.name = 'heph:glb-lights';
      g.userData['nonPickable'] = true;
      const sun = new DirectionalLight(0xffffff, 2.2);
      sun.position.set(6, 10, 8);
      g.add(new HemisphereLight(0xdfe8f5, 0x3a3f46, 1.4), sun);
      this.scene.add(g);
      this.glbLights = g;
    }
    return this.glbLights;
  }

  // ───────────────────────────── cameras ─────────────────────────────

  private freeCamera(): PerspectiveCamera | OrthographicCamera {
    return this.mode === '2d' ? this.ortho : this.persp;
  }

  private sceneCamera(): { cam: PerspectiveCamera | OrthographicCamera; node: BuiltNode } | undefined {
    const preferOrtho = this.mode === '2d';
    let best: BuiltNode | undefined;
    const score = (n: BuiltNode) => (n.camera?.priority ?? 0) + (preferOrtho === !!n.ortho ? 1e6 : 0);
    for (const n of this.nodes.values()) {
      if (!n.camera?.active) continue;
      if (!best || score(n) > score(best) || (score(n) === score(best) && n.entity.uid < best.entity.uid)) best = n;
    }
    const cam = best?.perspective ?? best?.ortho;
    return best && cam ? { cam, node: best } : undefined;
  }

  private renderCamera(): PerspectiveCamera | OrthographicCamera {
    if (this.cameraSource === 'scene') {
      const sc = this.sceneCamera();
      if (sc) return sc.cam;
    }
    return this.freeCamera();
  }

  private rebuildControls(): void {
    this.controls?.dispose();
    this.controls = undefined;
    if (!this.useOrbit || this.cameraSource === 'scene') return;
    const cam = this.freeCamera();
    const is2dView = this.mode === '2d';
    const c = new OrbitControls(cam, this.renderer.domElement);
    c.enableDamping = true;
    c.dampingFactor = 0.12;
    c.screenSpacePanning = true;
    c.maxPolarAngle = Math.PI * 0.499;
    if (is2dView) {
      c.enableRotate = false;
      c.mouseButtons = { LEFT: MOUSE.PAN, MIDDLE: MOUSE.DOLLY, RIGHT: MOUSE.PAN };
      c.maxPolarAngle = Math.PI;
    }
    c.target.copy(this.focus);
    c.update();
    this.controls = c;
  }

  private readonly focus = new Vector3();

  private worldBounds(): Box3 {
    const box = new Box3();
    const tmp = new Box3();
    this.scene.updateMatrixWorld(true);
    if (this.glb) {
      box.setFromObject(this.glb.group);
      if (!box.isEmpty()) return box;
    }
    for (const node of this.nodes.values()) {
      const tags = node.entity.tags ?? [];
      if (tags.includes('world') || tags.includes('backdrop') || !node.obj.visible) continue;
      node.obj.traverse((o) => {
        const m = o as Mesh;
        if (!m.isMesh || o.userData['nonPickable']) return;
        if (!m.geometry.boundingBox) m.geometry.computeBoundingBox();
        if (!m.geometry.boundingBox) return;
        tmp.copy(m.geometry.boundingBox).applyMatrix4(m.matrixWorld);
        box.union(tmp);
      });
    }
    if (box.isEmpty()) box.set(new Vector3(-10, 0, -10), new Vector3(10, 2, 10));
    return box;
  }

  /** Frame all scene content in the free camera for the current mode. */
  frameAll(): void {
    const box = this.worldBounds();
    const center = box.getCenter(new Vector3());
    const size = box.getSize(new Vector3());
    this.focus.copy(center);
    const aspect = this.aspect();
    if (this.mode === '2d') {
      const cam = this.ortho;
      const H = HephThreeBridge.ORTHO_H;
      if (this.dimension === '2d') {
        cam.up.set(0, 1, 0);
        cam.position.set(center.x, center.y, 50);
        const fit = Math.min((2 * H) / Math.max(size.y, 1), (2 * H * aspect) / Math.max(size.x, 1));
        cam.zoom = fit / 1.08;
      } else {
        cam.up.set(0, 0, -1);
        cam.position.set(center.x, 100, center.z);
        const fit = Math.min((2 * H) / Math.max(size.z, 1), (2 * H * aspect) / Math.max(size.x, 1));
        cam.zoom = fit / 1.12;
      }
      cam.lookAt(center);
      this.updateOrtho(cam, aspect);
    } else {
      const cam = this.persp;
      cam.up.set(0, 1, 0);
      const r = Math.max(size.length() / 2, 1);
      const dist = (r / Math.sin((cam.fov * Math.PI) / 360)) * 0.7;
      const dir = this.dimension === '2d' ? new Vector3(0.18, 0.1, 1) : new Vector3(0.75, 0.55, 0.9);
      cam.position.copy(center).addScaledVector(dir.normalize(), dist);
      cam.near = Math.max(0.02, dist / 2000);
      cam.far = dist * 40;
      cam.lookAt(center);
      cam.updateProjectionMatrix();
    }
    this.rebuildControls();
  }

  private aspect(): number {
    const w = this.container.clientWidth || 1;
    const h = this.container.clientHeight || 1;
    return w / h;
  }

  private updateOrtho(cam: OrthographicCamera, aspect: number): void {
    const H = cam.userData['orthoHeight'] ? (cam.userData['orthoHeight'] as number) / 2 : HephThreeBridge.ORTHO_H;
    cam.left = -H * aspect;
    cam.right = H * aspect;
    cam.top = H;
    cam.bottom = -H;
    cam.updateProjectionMatrix();
  }

  private resize(): void {
    const w = Math.max(1, this.container.clientWidth);
    const h = Math.max(1, this.container.clientHeight);
    if (!this.renderer.xr.isPresenting) this.renderer.setSize(w, h, false);
    const a = w / h;
    this.persp.aspect = a;
    this.persp.updateProjectionMatrix();
    this.updateOrtho(this.ortho, a);
    for (const n of this.nodes.values()) {
      if (n.perspective) {
        n.perspective.aspect = a;
        n.perspective.updateProjectionMatrix();
      }
      if (n.ortho) this.updateOrtho(n.ortho, a);
    }
  }

  // ───────────────────────────── picking (cosmetic) ─────────────────────────────

  onSelect(cb: (uid: string | null) => void): Unsubscribe {
    this.selectCbs.add(cb);
    return () => this.selectCbs.delete(cb);
  }

  onHover(cb: (uid: string | null) => void): Unsubscribe {
    this.hoverCbs.add(cb);
    return () => this.hoverCbs.delete(cb);
  }

  getSelected(): string | null { return this.selected; }

  /** Highlight an entity. Cosmetic: never touches sim state or materials. */
  select(uid: string | null): void {
    const next = uid && this.nodes.has(uid) ? uid : null;
    if (next === this.selected) return;
    this.selected = next;
    for (const cb of this.selectCbs) cb(next);
  }

  getEntityObject(uid: string): Object3D | undefined {
    return this.nodes.get(uid)?.obj;
  }

  private attachDom(canvas: HTMLCanvasElement): void {
    const on = <K extends keyof HTMLElementEventMap>(k: K, fn: (e: HTMLElementEventMap[K]) => void) => {
      canvas.addEventListener(k, fn as EventListener);
      this.cleanups.push(() => canvas.removeEventListener(k, fn as EventListener));
    };
    on('pointerdown', (e) => {
      this.downAt = { x: e.clientX, y: e.clientY };
      canvas.focus({ preventScroll: true });
    });
    on('pointerup', (e) => {
      const d = this.downAt;
      this.downAt = undefined;
      if (!d || e.button !== 0) return;
      if (Math.hypot(e.clientX - d.x, e.clientY - d.y) > 5) return;
      this.setPointer(e);
      this.select(this.pickAt());
    });
    on('pointermove', (e) => {
      this.setPointer(e);
      this.ptrInside = true;
      this.hoverDirty = true;
    });
    on('pointerleave', () => {
      this.ptrInside = false;
      this.setHover(null);
    });
  }

  private setPointer(e: PointerEvent): void {
    const r = this.renderer.domElement.getBoundingClientRect();
    this.ptr.set(((e.clientX - r.left) / r.width) * 2 - 1, -((e.clientY - r.top) / r.height) * 2 + 1);
  }

  private pickAt(): string | null {
    this.raycaster.setFromCamera(this.ptr, this.renderCamera());
    this.raycaster.params.Line = { threshold: 0.05 };
    const hits = this.raycaster.intersectObject(this.worldRoot, true);
    for (const h of hits) {
      if (h.object.userData['nonPickable'] || !isVisibleChain(h.object)) continue;
      const uid = uidOf(h.object);
      if (uid) return uid;
    }
    return null;
  }

  private setHover(uid: string | null): void {
    if (uid === this.hovered) return;
    this.hovered = uid;
    for (const cb of this.hoverCbs) cb(uid);
  }

  private updateHighlights(): void {
    const box = new Box3();
    const mark = (uid: string | null, helper: Box3Helper, axes: AxesHelper | undefined): void => {
      helper.visible = false;
      if (axes) axes.visible = false;
      const node = uid ? this.nodes.get(uid) : undefined;
      if (!node || !node.obj.visible) return;
      node.obj.updateWorldMatrix(true, true);
      box.makeEmpty();
      const tmp = new Box3();
      node.obj.traverse((o) => {
        const m = o as Mesh;
        if (!m.isMesh || o.userData['nonPickable'] || !m.visible) return;
        if (!m.geometry.boundingBox) m.geometry.computeBoundingBox();
        if (!m.geometry.boundingBox) return;
        tmp.copy(m.geometry.boundingBox).applyMatrix4(m.matrixWorld);
        box.union(tmp);
      });
      if (!box.isEmpty()) {
        helper.box.copy(box).expandByScalar(0.03);
        helper.visible = true;
      } else if (axes) {
        node.obj.getWorldPosition(axes.position);
        axes.visible = true;
      }
    };
    mark(this.selected, this.selBox, this.selAxes);
    if (this.hovered !== this.selected) mark(this.hovered, this.hovBox, undefined);
    else this.hovBox.visible = false;
  }

  // ───────────────────────────── XR ─────────────────────────────

  isXRSupported(mode: XRMode): Promise<boolean> {
    return isXRModeSupported(mode);
  }

  getXRState(): XRSessionState {
    const s: XRSessionState = { active: !!this.xrSession, mode: this.xrMode };
    const blend = this.xrSession?.environmentBlendMode;
    if (blend) s.blend = blend;
    return s;
  }

  onXRSession(cb: (s: XRSessionState) => void): Unsubscribe {
    this.xrCbs.add(cb);
    return () => this.xrCbs.delete(cb);
  }

  /** Starts a real WebXR session (requires a user gesture). */
  async enterXR(mode: XRMode): Promise<void> {
    const xr = (navigator as Navigator & { xr?: XRSystem }).xr;
    if (!xr) throw new Error('WebXR is not available in this browser');
    if (this.xrSession) await this.exitXR();
    const session = await xr.requestSession(xrSessionMode(mode), xrSessionInit(mode));
    this.renderer.xr.setReferenceSpaceType('local-floor');
    await this.renderer.xr.setSession(session);
    this.xrSession = session;
    this.xrMode = mode;
    this.realInput = new XRRealInput(this.renderer);
    this.scene.add(this.realInput.root);
    session.addEventListener('end', () => this.onSessionEnd());
    this.setMode(mode);
    this.simGizmo.visible = false;
    this.emitXR();
  }

  async exitXR(): Promise<void> {
    const s = this.xrSession;
    if (!s) return;
    try {
      await s.end();
    } catch {
      /* already ended */
    }
    this.onSessionEnd();
  }

  private onSessionEnd(): void {
    if (!this.xrSession) return;
    this.xrSession = undefined;
    this.xrMode = null;
    this.realInput?.dispose();
    this.realInput = undefined;
    this.simGizmo.visible = this.isXRMode();
    this.resize();
    this.emitXR();
  }

  private emitXR(): void {
    const s = this.getXRState();
    for (const cb of this.xrCbs) cb(s);
  }

  /** A self-contained "Enter VR / AR / MR" button that reflects device support. */
  createXRButton(mode: XRMode): HTMLButtonElement {
    const btn = document.createElement('button');
    btn.type = 'button';
    const name = mode.toUpperCase();
    btn.textContent = `Enter ${name}`;
    btn.disabled = true;
    btn.title = `Checking WebXR ${name} support…`;
    let alive = true;
    void isXRModeSupported(mode).then((ok) => {
      if (!alive) return;
      btn.disabled = !ok;
      btn.title = ok ? `Start an immersive ${name} session` : `${name} not supported here — use the desktop XR simulator`;
      if (!ok) btn.textContent = `${name} unavailable`;
    });
    const click = async () => {
      try {
        if (this.xrSession && this.xrMode === mode) await this.exitXR();
        else await this.enterXR(mode);
      } catch (err) {
        console.warn('[heph] XR session failed', err);
      }
    };
    const refresh = (s: XRSessionState) => {
      if (!btn.disabled || s.active) btn.textContent = s.active && s.mode === mode ? `Exit ${name}` : `Enter ${name}`;
    };
    btn.addEventListener('click', click);
    const off = this.onXRSession(refresh);
    this.xrButtons.push(() => {
      alive = false;
      btn.removeEventListener('click', click);
      off();
    });
    return btn;
  }

  private buildSimGizmo(): void {
    const mkHead = () => {
      const g = new Group();
      const edges = new LineSegments(new EdgesGeometry(new BoxGeometry(0.22, 0.14, 0.18)), new LineBasicMaterial({ color: 0xa7b0bb }));
      const fwd = new Line(lineGeo(0, 0, 0, 0, 0, -0.6), new LineBasicMaterial({ color: 0xa7b0bb }));
      g.add(edges, fwd);
      return g;
    };
    const mkHand = (color: number) => {
      const g = new Group();
      g.add(new AxesHelper(0.1));
      g.add(new Line(lineGeo(0, 0, 0, 0, 0, -2.5), new LineBasicMaterial({ color, transparent: true, opacity: 0.6 })));
      return g;
    };
    const head = mkHead();
    const left = mkHand(0x4f8fd6);
    const right = mkHand(0xe08a3c);
    this.simGizmo.name = 'heph:xr-sim-gizmo';
    this.simGizmo.userData['nonPickable'] = true;
    this.simGizmo.add(head, left, right);
    this.simGizmo.visible = false;
    this.simGizmoParts = { head, left, right };
  }

  private disposeGizmo(): void {
    this.simGizmo.traverse((o) => {
      const l = o as Line;
      l.geometry?.dispose?.();
      const m = l.material as Material | Material[] | undefined;
      if (Array.isArray(m)) m.forEach((x) => x.dispose());
      else m?.dispose?.();
    });
  }

  private updateSimGizmo(): void {
    const parts = this.simGizmoParts;
    if (!parts) return;
    const st = this.xrSimulator.state;
    const eul = new Euler();
    const q = new Quaternion();
    const set = (g: Group, d: { pos: [number, number, number]; yaw: number; pitch: number }) => {
      g.position.set(d.pos[0], d.pos[1], d.pos[2]);
      g.quaternion.copy(q.setFromEuler(eul.set(d.pitch, d.yaw, 0, 'YXZ')));
    };
    set(parts.head, st.head);
    set(parts.left, st.left);
    set(parts.right, st.right);
    const tint = (g: Group, active: boolean, pressed: boolean) => {
      for (const c of g.children) {
        const l = c as Line;
        const m = l.material as LineBasicMaterial | undefined;
        if (m && 'opacity' in m && l.isLine) {
          m.opacity = pressed ? 1 : active ? 0.9 : 0.4;
        }
      }
      g.scale.setScalar(active ? 1.15 : 1);
    };
    tint(parts.head, st.active === 'head', false);
    tint(parts.left, st.active === 'left', st.trigger.left || st.squeeze.left);
    tint(parts.right, st.active === 'right', st.trigger.right || st.squeeze.right);
  }

  /** Quantized XR input for the current tick: live session if presenting, else the desktop simulator. */
  sampleXRInput(): XRInputFrame | undefined {
    const tick = this.cur?.tick ?? '0';
    if (this.renderer.xr.isPresenting && this.realInput && this.xrMode) {
      const caps: XRCap[] = ['6dof', 'controllers'];
      if (this.xrMode !== 'vr') caps.push('passthrough', 'hitTest');
      return this.realInput.sample(tick, this.xrMode, caps);
    }
    if (this.isXRMode()) return this.xrSimulator.sample(tick, this.mode as XRMode);
    return undefined;
  }

  // ───────────────────────────── loop & stats ─────────────────────────────

  getStats(): BridgeStats {
    const info = this.renderer.info;
    return {
      fps: this.fps,
      frameMs: this.frameMs,
      drawCalls: info.render.calls,
      triangles: info.render.triangles,
      geometries: info.memory.geometries,
      textures: info.memory.textures,
      nodes: this.nodes.size,
      cachedResources: this.cache.size,
      tick: this.cur?.tick ?? '0',
      alpha: this.alpha,
    };
  }

  /** Optional full-viewport presentation sharing the editor's renderer and clock. */
  viewportOverride?: (time: number, dt: number) => void;

  private loop(time: number): void {
    if (this.disposed) return;
    const dt = this.lastTime ? Math.min(0.1, (time - this.lastTime) / 1000) : 0.016;
    if (this.lastTime) {
      const inst = 1000 / Math.max(1, time - this.lastTime);
      this.fps = this.fps ? this.fps * 0.9 + inst * 0.1 : inst;
      this.frameMs = time - this.lastTime;
    }
    this.lastTime = time;
    if (this.viewportOverride && !this.renderer.xr.isPresenting) {
      this.viewportOverride(time / 1000, dt);
      return;
    }

    // XR input: recorded as quantized frames, never raw device data.
    if (this.isXRMode() && !this.renderer.xr.isPresenting) {
      this.xrSimulator.update(dt);
      this.updateSimGizmo();
    }
    if (this.adapter && this.isXRMode()) {
      const f = this.sampleXRInput();
      if (f) this.adapter.sendXRInput(f);
    }

    if (this.prev && this.cur) {
      const a = this.paused ? 1 : Math.min(1, (performance.now() - this.lastFrameAt) / this.tickMs);
      this.alpha = a;
      this.present(this.prev, this.cur, a);
    }

    if (this.hoverDirty && this.ptrInside && !this.downAt) {
      this.hoverDirty = false;
      this.setHover(this.pickAt());
    }
    this.updateHighlights();
    if (this.cameraSource === 'scene') this.syncSceneCameraAspect();
    this.controls?.update();
    this.renderer.render(this.scene, this.renderCamera());
  }

  private syncSceneCameraAspect(): void {
    const sc = this.sceneCamera();
    if (!sc) return;
    const a = this.aspect();
    if (sc.cam instanceof PerspectiveCamera) {
      if (sc.cam.aspect !== a) {
        sc.cam.aspect = a;
        sc.cam.updateProjectionMatrix();
      }
    } else {
      this.updateOrtho(sc.cam, a);
    }
  }
}

function lineGeo(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number): BufferGeometry {
  const g = new BufferGeometry();
  g.setAttribute('position', new Float32BufferAttribute([x0, y0, z0, x1, y1, z1], 3));
  return g;
}

function gridGeometry(size: number, divisions: number): BufferGeometry {
  const half = size / 2;
  const step = size / divisions;
  const v: number[] = [];
  for (let i = 0; i <= divisions; i++) {
    const p = -half + i * step;
    v.push(-half, 0, p, half, 0, p, p, 0, -half, p, 0, half);
  }
  const g = new BufferGeometry();
  g.setAttribute('position', new Float32BufferAttribute(v, 3));
  return g;
}

function isVisibleChain(o: Object3D): boolean {
  let c: Object3D | null = o;
  while (c) {
    if (!c.visible) return false;
    c = c.parent;
  }
  return true;
}


