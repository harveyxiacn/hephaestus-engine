import type {
  BridgeEvent,
  ComponentSet,
  EntityDoc,
  Pose,
  Quat,
  SceneDoc,
  Vec3,
  XRHandInput,
  XRInputFrame,
} from '@heph/api';
import { QUAT_IDENTITY, quatFromAxisAngle, quatMul, quatRotateVec3 } from '../math';

/**
 * Deterministic offline scenarios for LocalSimAdapter.
 * Every pose is a pure function of (tick, doc, recorded XR input) — no clocks, no randomness.
 */

export interface ScenarioStep {
  poses: Pose[];
  events: BridgeEvent[];
}

export interface Scenario {
  readonly id: string;
  readonly name: string;
  /** Replaceable: patches produce a new doc, scenario keeps using the latest one. */
  doc: SceneDoc;
  step(tick: number, xr: XRInputFrame | undefined): ScenarioStep;
}

export interface ScenarioInfo {
  id: string;
  name: string;
  dimension: '2d' | '3d';
  presentation: SceneDoc['presentation'] & string;
  create(): Scenario;
}

// ───────────────────────────── helpers ─────────────────────────────

const rad = (d: number) => (d * Math.PI) / 180;
const yawQ = (a: number): Quat => quatFromAxisAngle([0, 1, 0], a);
const pitchQ = (a: number): Quat => quatFromAxisAngle([1, 0, 0], a);
const rollQ = (a: number): Quat => quatFromAxisAngle([0, 0, 1], a);

function uidFor(prefix: string, n: number): string {
  // Stable, human-skimmable uids: ent_<prefix><n>
  return `ent_${prefix}${n.toString(36).padStart(2, '0')}`;
}

class DocBuilder {
  readonly entities: EntityDoc[] = [];
  private n = 0;
  constructor(private readonly prefix: string) {}
  add(
    name: string,
    components: ComponentSet,
    t: { pos?: Vec3; rot?: Quat; scale?: Vec3 } = {},
    opts: { parent?: string | null; tags?: string[] } = {},
  ): EntityDoc {
    const e: EntityDoc = {
      uid: uidFor(this.prefix, ++this.n),
      name,
      parent: opts.parent ?? null,
      tags: opts.tags ?? [],
      active: true,
      transform: { pos: t.pos ?? [0, 0, 0], rot: t.rot ?? [...QUAT_IDENTITY], scale: t.scale ?? [1, 1, 1] },
      components,
    };
    this.entities.push(e);
    return e;
  }
}

function basePose(e: EntityDoc): Pose {
  return {
    uid: e.uid,
    parent: e.parent,
    pos: [...e.transform.pos],
    rot: [...e.transform.rot],
    scale: [...e.transform.scale],
  };
}

function indexByName(doc: SceneDoc): Map<string, EntityDoc> {
  const m = new Map<string, EntityDoc>();
  for (const e of doc.entities) m.set(e.name, e);
  return m;
}

/** Collects poses starting from the (possibly user-edited) doc, then lets the scenario override animated ones. */
class PoseSheet {
  private readonly poses = new Map<string, Pose>();
  readonly byName: Map<string, EntityDoc>;
  constructor(private readonly doc: SceneDoc) {
    this.byName = indexByName(doc);
    for (const e of doc.entities) this.poses.set(e.uid, basePose(e));
  }
  set(name: string, patch: { pos?: Vec3; rot?: Quat; scale?: Vec3 }): void {
    const e = this.byName.get(name);
    if (!e) return;
    const p = this.poses.get(e.uid);
    if (!p) return;
    if (patch.pos) p.pos = patch.pos;
    if (patch.rot) p.rot = patch.rot;
    if (patch.scale) p.scale = patch.scale;
  }
  base(name: string): Pose | undefined {
    const e = this.byName.get(name);
    return e ? basePose(e) : undefined;
  }
  list(): Pose[] {
    return this.doc.entities.map((e) => this.poses.get(e.uid) as Pose);
  }
}

// ───────────────────────────── 1. 3D Kart ─────────────────────────────

const KART_LAP_TICKS = 600;
const KART_RADIUS = 30;

function buildKartDoc(): SceneDoc {
  const b = new DocBuilder('k');
  b.add('Sun', { light: { kind: 'directional', color: '#fff4e0', intensity: 2.6, castShadow: true } }, {
    pos: [40, 70, 25],
    rot: quatMul(yawQ(rad(30)), pitchQ(rad(-58))),
  });
  b.add('Sky', { light: { kind: 'hemisphere', color: '#bcd4ee', groundColor: '#3b3f35', intensity: 0.9 } });
  b.add('Ground', {
    primitiveMesh: { kind: 'box', size: [220, 0.2, 220], material: { color: '#3f4a3a', roughness: 1 }, receiveShadow: true },
  }, { pos: [0, -0.1, 0] }, { tags: ['world'] });
  b.add('Asphalt', {
    primitiveMesh: { kind: 'cylinder', size: [37, 0.1, 37], material: { color: '#2c2f33', roughness: 0.95 }, receiveShadow: true },
  }, { pos: [0, 0.05, 0] }, { tags: ['road'] });
  b.add('Infield', {
    primitiveMesh: { kind: 'cylinder', size: [23, 0.12, 23], material: { color: '#566b47', roughness: 1 }, receiveShadow: true },
  }, { pos: [0, 0.06, 0] }, { tags: ['world'] });
  b.add('TrackGrid', { grid: { size: 200, divisions: 40, color: '#3d4650', centerColor: '#5a6572' } }, { pos: [0, 0.01, 0] });

  const kerbs = b.add('Kerbs', {}, { pos: [0, 0, 0] });
  const kerbCount = 36;
  for (let i = 0; i < kerbCount; i++) {
    const a = (i / kerbCount) * Math.PI * 2;
    b.add(`Kerb_${i.toString().padStart(2, '0')}`, {
      primitiveMesh: {
        kind: 'box',
        size: [1.6, 0.14, 2.2],
        material: { color: i % 2 === 0 ? '#b8392e' : '#e6e3da', roughness: 0.8 },
        receiveShadow: true,
      },
    }, {
      pos: [Math.cos(a) * 37.4, 0.1, -Math.sin(a) * 37.4],
      rot: yawQ(a),
    }, { parent: kerbs.uid });
  }

  const gate = b.add('StartGate', { behaviour: { script: 'behaviour/course_timer', params: { gate: 'start' } } }, {
    pos: [KART_RADIUS, 0, 0],
  }, { tags: ['gate', 'checkpoint'] });
  const gateMat = { color: '#d9a31f', roughness: 0.5, metalness: 0.3 };
  b.add('GatePillarL', { primitiveMesh: { kind: 'box', size: [0.6, 5, 0.6], material: gateMat, castShadow: true } }, { pos: [-8, 2.5, 0] }, { parent: gate.uid });
  b.add('GatePillarR', { primitiveMesh: { kind: 'box', size: [0.6, 5, 0.6], material: gateMat, castShadow: true } }, { pos: [8, 2.5, 0] }, { parent: gate.uid });
  b.add('GateBeam', { primitiveMesh: { kind: 'box', size: [16.6, 0.8, 0.8], material: { ...gateMat, color: '#e8e4d8' }, castShadow: true } }, { pos: [0, 5, 0] }, { parent: gate.uid });

  const coneMat = { color: '#e0662a', roughness: 0.7 };
  for (let i = 0; i < 6; i++) {
    const a = rad(40 + i * 55);
    b.add(`Cone_${i}`, { primitiveMesh: { kind: 'cone', size: [0, 1.2, 0.45], material: coneMat, castShadow: true } }, {
      pos: [Math.cos(a) * 28, 0.6, -Math.sin(a) * 28],
    }, { tags: ['prop'] });
  }

  const kart = b.add('PlayerKart', {
    vehicle: { preset: 'kart_drift', assists: { abs: 0.6, traction: 0.5, stability: 0.4, steering: 0.5 } },
    rigidBody: { kind: 'dynamic', mass: 180, gravityScale: 1, angularDamping: 0.05 },
    collider: { shape: 'box', size: [1.1, 0.6, 1.9] },
  }, { pos: [KART_RADIUS, 0.35, 0] }, { tags: ['player', 'vehicle'] });
  b.add('KartBody', {
    primitiveMesh: { kind: 'box', size: [1.2, 0.4, 2.2], material: { color: '#c23b2e', metalness: 0.35, roughness: 0.45 }, castShadow: true },
  }, { pos: [0, 0.15, 0] }, { parent: kart.uid });
  b.add('KartSeat', {
    primitiveMesh: { kind: 'box', size: [0.7, 0.5, 0.7], material: { color: '#23262b', roughness: 0.6 }, castShadow: true },
  }, { pos: [0, 0.55, 0.3] }, { parent: kart.uid });
  b.add('KartNose', {
    primitiveMesh: { kind: 'box', size: [0.9, 0.18, 0.7], material: { color: '#e6e3da', roughness: 0.5 }, castShadow: true },
  }, { pos: [0, 0.1, -1.4] }, { parent: kart.uid });
  const wheelMat = { color: '#16181b', roughness: 0.9 };
  const wheelDefs: Array<[string, Vec3, number]> = [
    ['Wheel_FL', [-0.68, -0.05, -0.65], 0.24],
    ['Wheel_FR', [0.68, -0.05, -0.65], 0.24],
    ['Wheel_RL', [-0.7, -0.03, 0.62], 0.27],
    ['Wheel_RR', [0.7, -0.03, 0.62], 0.27],
  ];
  const tilt = rollQ(rad(90));
  for (const [name, pos, r] of wheelDefs) {
    b.add(name, {
      primitiveMesh: { kind: 'cylinder', size: [r, 0.28, r], material: wheelMat, castShadow: true },
    }, { pos, rot: tilt }, { parent: kart.uid });
  }
  b.add('ChaseCam', { camera: { fovDeg: 62, near: 0.1, far: 600, active: true, priority: 10 } }, {
    pos: [0, 3.2, 7.5],
    rot: pitchQ(rad(-16)),
  }, { parent: kart.uid });

  return {
    formatVersion: 1,
    id: 'scene/kart',
    name: '3D Kart',
    dimension: '3d',
    presentation: '3d',
    entities: b.entities,
    environment: {
      preset: 'clear_noon',
      background: '#9fb8d0',
      sun: { azimuthDeg: 140, elevationDeg: 48, intensity: 3.2 },
      fog: { density: 0.004, color: '#b9c9d8' },
    },
  };
}

function kartScenario(): Scenario {
  const sc: Scenario = {
    id: 'kart',
    name: '3D Kart',
    doc: buildKartDoc(),
    step(tick) {
      const sheet = new PoseSheet(sc.doc);
      const events: BridgeEvent[] = [];
      const theta = (tick / KART_LAP_TICKS) * Math.PI * 2;
      const lapPhase = tick % KART_LAP_TICKS;
      const bounce = Math.sin(tick * 0.31) * 0.012;
      const baseY = sheet.base('PlayerKart')?.pos[1] ?? 0.35;
      sheet.set('PlayerKart', {
        pos: [Math.cos(theta) * KART_RADIUS, baseY + bounce, -Math.sin(theta) * KART_RADIUS],
        rot: yawQ(theta + Math.sin(tick * 0.05) * 0.04),
      });
      const spin = -tick * 0.42;
      const steer = Math.sin(tick * 0.05) * 0.28;
      const tilt = rollQ(rad(90));
      for (const w of ['FL', 'FR', 'RL', 'RR']) {
        const name = `Wheel_${w}`;
        const base = sheet.base(name);
        if (!base) continue;
        const rolled = quatMul(tilt, yawQ(spin));
        sheet.set(name, { rot: w.startsWith('F') ? quatMul(yawQ(steer), rolled) : rolled });
      }
      if (tick > 0 && lapPhase === 0) {
        events.push({
          tick: String(tick),
          kind: 'gate.pass',
          message: `Lap ${tick / KART_LAP_TICKS} complete — StartGate crossed`,
          data: { lap: tick / KART_LAP_TICKS },
        });
      }
      if (lapPhase === 300) {
        events.push({ tick: String(tick), kind: 'checkpoint', message: 'Checkpoint (back straight) reached' });
      }
      return { poses: sheet.list(), events };
    },
  };
  return sc;
}

// ───────────────────────────── 2. 2D Platformer ─────────────────────────────

const LEVEL_COLS = 40;
const LEVEL_ROWS = 14;

function buildLevelTiles(): number[] {
  const rows: number[][] = [];
  for (let r = 0; r < LEVEL_ROWS; r++) rows.push(new Array<number>(LEVEL_COLS).fill(0));
  const set = (r: number, c: number, v: number) => {
    const row = rows[r];
    if (row && c >= 0 && c < LEVEL_COLS) row[c] = v;
  };
  // ground: bottom two rows (row index counted from top)
  for (let c = 0; c < LEVEL_COLS; c++) {
    set(LEVEL_ROWS - 1, c, 2);
    set(LEVEL_ROWS - 2, c, 1);
  }
  const platform = (r: number, c0: number, c1: number) => {
    for (let c = c0; c <= c1; c++) set(r, c, 3);
  };
  platform(LEVEL_ROWS - 6, 7, 11);
  platform(LEVEL_ROWS - 8, 15, 18);
  platform(LEVEL_ROWS - 6, 23, 27);
  platform(LEVEL_ROWS - 9, 31, 34);
  // pillars
  for (const c of [13, 21, 29]) {
    set(LEVEL_ROWS - 3, c, 4);
    set(LEVEL_ROWS - 4, c, 4);
  }
  return rows.flat();
}

const GROUND_TOP = 2; // y of the surface

function buildPlatformerDoc(): SceneDoc {
  const b = new DocBuilder('p');
  b.add('Camera2D', { camera2d: { orthoHeight: LEVEL_ROWS, near: 0.1, far: 100, active: true, priority: 10, background: '#7aa3c4' } }, {
    pos: [LEVEL_COLS / 2, LEVEL_ROWS / 2, 20],
  });
  b.add('Backdrop', {
    sprite2d: { texture: 'procedural:sky', size: [LEVEL_COLS * 1.2, LEVEL_ROWS], color: '#ffffff', order: -20 },
  }, { pos: [LEVEL_COLS / 2, LEVEL_ROWS / 2, 0] }, { tags: ['backdrop'] });
  b.add('Hills', {
    sprite2d: { texture: 'procedural:hills', size: [LEVEL_COLS * 1.2, 6], color: '#ffffff', order: -10, opacity: 0.9 },
  }, { pos: [LEVEL_COLS / 2, GROUND_TOP + 3, 0] }, { tags: ['backdrop'] });
  b.add('Level', {
    tilemap2d: {
      tileSize: 1,
      columns: LEVEL_COLS,
      rows: LEVEL_ROWS,
      tiles: buildLevelTiles(),
      palette: { '1': '#6a8f4a', '2': '#5b4636', '3': '#9b7b4f', '4': '#6d747c' },
      order: 0,
    },
  }, { pos: [0, 0, 0] });
  b.add('Hero', {
    sprite2d: { texture: 'procedural:hero', size: [1, 1.3], order: 10 },
    rigidBody: { kind: 'dynamic', mass: 1, gravityScale: 1 },
    collider: { shape: 'box', size: [0.8, 1.2] },
  }, { pos: [4, GROUND_TOP + 0.65, 0] }, { tags: ['player'] });
  for (let i = 0; i < 2; i++) {
    b.add(`Slime_${i}`, {
      sprite2d: { texture: 'procedural:slime', size: [1.1, 0.8], order: 8 },
      behaviour: { script: 'behaviour/patrol', params: { range: 3 } },
    }, { pos: [14 + i * 14, GROUND_TOP + 0.4, 0] }, { tags: ['enemy'] });
  }
  const coinSpots: Array<[number, number]> = [
    [9, 8.4], [10, 8.4], [16.5, 10.4], [25, 8.4], [26, 8.4], [32.5, 11.4], [19.5, 3.4],
  ];
  coinSpots.forEach(([x, y], i) => {
    b.add(`Coin_${i}`, { sprite2d: { texture: 'procedural:coin', size: [0.7, 0.7], order: 9 } }, { pos: [x, y, 0] }, { tags: ['pickup'] });
  });
  b.add('GoalFlag', { sprite2d: { texture: 'procedural:flag', size: [1.2, 2.6], order: 7 } }, { pos: [LEVEL_COLS - 3, GROUND_TOP + 1.3, 0] }, { tags: ['goal'] });
  return {
    formatVersion: 1,
    id: 'scene/platformer',
    name: '2D Platformer',
    dimension: '2d',
    presentation: '2d',
    entities: b.entities,
    environment: { preset: 'flat', background: '#7aa3c4' },
  };
}

const PLATFORM_PERIOD = 900;

function platformerScenario(): Scenario {
  let collected = new Set<string>();
  let lastTick = -1;
  const sc: Scenario = {
    id: 'platformer',
    name: '2D Platformer',
    doc: buildPlatformerDoc(),
    step(tick) {
      if (tick < lastTick) collected = new Set();
      lastTick = tick;
      const sheet = new PoseSheet(sc.doc);
      const events: BridgeEvent[] = [];
      const phase = (tick % PLATFORM_PERIOD) / PLATFORM_PERIOD;
      // Hero sweeps the level left→right→left, jumping rhythmically.
      const x = 4 + (LEVEL_COLS - 10) * (0.5 - 0.5 * Math.cos(phase * Math.PI * 2));
      const dir = Math.sin(phase * Math.PI * 2) >= 0 ? 1 : -1;
      const jt = (tick % 80) / 80;
      const jump = 2.6 * Math.sin(jt * Math.PI) ** 1;
      const baseY = sheet.base('Hero')?.pos[1] ?? GROUND_TOP + 0.65;
      const heroPos: Vec3 = [x, baseY + jump, 0];
      sheet.set('Hero', { pos: heroPos, scale: [dir, 1, 1] });
      if (tick > 0 && tick % 80 === 0) {
        events.push({ tick: String(tick), kind: 'hero.land', message: 'Hero landed' });
      }
      for (let i = 0; i < 2; i++) {
        const s = sheet.base(`Slime_${i}`);
        if (!s) continue;
        const off = Math.sin((tick + i * 90) * 0.035) * 3;
        const squash = 1 + Math.sin((tick + i * 17) * 0.2) * 0.08;
        sheet.set(`Slime_${i}`, {
          pos: [s.pos[0] + off, s.pos[1], 0],
          scale: [Math.cos((tick + i * 90) * 0.035) >= 0 ? 1 : -1, squash, 1],
        });
      }
      for (let i = 0; i < 7; i++) {
        const name = `Coin_${i}`;
        const c = sheet.base(name);
        if (!c) continue;
        if (collected.has(name)) {
          sheet.set(name, { scale: [0, 0, 1] });
          continue;
        }
        const bob = Math.sin(tick * 0.08 + i) * 0.15;
        sheet.set(name, { pos: [c.pos[0], c.pos[1] + bob, 0], scale: [Math.cos(tick * 0.1 + i), 1, 1] });
        if (Math.hypot(heroPos[0] - c.pos[0], heroPos[1] - c.pos[1]) < 1.0) {
          collected.add(name);
          events.push({
            tick: String(tick),
            kind: 'coin.collect',
            message: `Coin ${i} collected (${collected.size}/7)`,
            data: { coin: name, total: collected.size },
          });
        }
      }
      const cam = sheet.base('Camera2D');
      if (cam) {
        const cx = Math.min(LEVEL_COLS - 12, Math.max(12, x));
        sheet.set('Camera2D', { pos: [cx, cam.pos[1], cam.pos[2]] });
      }
      return { poses: sheet.list(), events };
    },
  };
  return sc;
}

// ───────────────────────────── 3. XR Spatial Lab ─────────────────────────────

const TABLE_TOP = 0.78;
const CUBE_HALF = 0.07;
const GRAVITY_PER_TICK2 = 9.8 / 3600;

export const XR_DEFAULT_INPUT = (tick: string): XRInputFrame => ({
  tick,
  session: { mode: 'none', synthetic: true, grantedCaps: ['6dof', 'controllers'] },
  head: { pos: [0, 1.62, 1.6], rot: [...QUAT_IDENTITY] },
  hands: [
    handDefault('left', [-0.28, 1.05, 0.95]),
    handDefault('right', [0.28, 1.05, 0.95]),
  ],
});

function handDefault(h: 'left' | 'right', pos: Vec3): XRHandInput {
  return {
    handedness: h,
    grip: { pos, rot: [...QUAT_IDENTITY] },
    aim: { pos, rot: [...QUAT_IDENTITY] },
    trigger: 0,
    squeeze: 0,
    thumbstick: [0, 0],
    buttons: 0,
  };
}

function buildXRDoc(): SceneDoc {
  const b = new DocBuilder('x');
  b.add('Key', { light: { kind: 'directional', color: '#ffffff', intensity: 2.0, castShadow: true } }, {
    pos: [3, 6, 4],
    rot: quatMul(yawQ(rad(35)), pitchQ(rad(-52))),
  });
  b.add('Fill', { light: { kind: 'hemisphere', color: '#cfd8e3', groundColor: '#444a52', intensity: 0.8 } });
  b.add('Floor', {
    primitiveMesh: { kind: 'box', size: [12, 0.1, 12], material: { color: '#363b42', roughness: 0.9 }, receiveShadow: true },
  }, { pos: [0, -0.05, 0] }, { tags: ['world'] });
  b.add('FloorGrid', { grid: { size: 12, divisions: 24, color: '#4b535d', centerColor: '#6b7684' } }, { pos: [0, 0.002, 0] });

  const table = b.add('Table', {
    primitiveMesh: { kind: 'box', size: [1.6, 0.06, 0.8], material: { color: '#8a6f4d', roughness: 0.7 }, castShadow: true, receiveShadow: true },
  }, { pos: [0, TABLE_TOP - 0.03, -0.3] }, { tags: ['furniture'] });
  const legMat = { color: '#5b4a35', roughness: 0.8 };
  const legH = TABLE_TOP - 0.06;
  [[-0.72, -0.34], [0.72, -0.34], [-0.72, 0.34], [0.72, 0.34]].forEach(([lx, lz], i) => {
    b.add(`TableLeg_${i}`, {
      primitiveMesh: { kind: 'box', size: [0.06, legH, 0.06], material: legMat, castShadow: true },
    }, { pos: [lx as number, -legH / 2 - 0.03, lz as number] }, { parent: table.uid });
  });

  b.add('DropZone', {
    primitiveMesh: { kind: 'cylinder', size: [0.22, 0.01, 0.22], material: { color: '#2f8f6b', emissive: '#2f8f6b', emissiveIntensity: 0.35, opacity: 0.8 } },
  }, { pos: [0.5, TABLE_TOP + 0.006, -0.3] }, { tags: ['zone'] });

  const cubeCols = ['#c23b2e', '#2f6fb5', '#d9a31f'];
  cubeCols.forEach((color, i) => {
    b.add(`Cube_${i}`, {
      primitiveMesh: { kind: 'box', size: [CUBE_HALF * 2, CUBE_HALF * 2, CUBE_HALF * 2], material: { color, roughness: 0.5, metalness: 0.1 }, castShadow: true },
      xrInteractable: { mode: 'grab', radius: 0.18 },
    }, { pos: [-0.45 + i * 0.3, TABLE_TOP + CUBE_HALF, -0.3] }, { tags: ['grabbable'] });
  });
  b.add('Orb', {
    primitiveMesh: { kind: 'sphere', size: [0.09], material: { color: '#e6e3da', metalness: 0.7, roughness: 0.2 }, castShadow: true },
    xrInteractable: { mode: 'grab', radius: 0.18 },
  }, { pos: [-0.6, TABLE_TOP + 0.09, -0.1] }, { tags: ['grabbable'] });

  const rig = b.add('XRRig', { xrRig: { referenceSpace: 'local-floor', grantedCaps: ['6dof', 'controllers'] } }, {});
  const head = b.add('Head', { xrController: { hand: 'head' } }, { pos: [0, 1.62, 1.6] }, { parent: rig.uid });
  b.add('HeadVisor', {
    primitiveMesh: { kind: 'box', size: [0.2, 0.1, 0.12], material: { color: '#3a4048', roughness: 0.4, metalness: 0.5 }, castShadow: true },
  }, {}, { parent: head.uid });
  b.add('HandL', {
    xrController: { hand: 'left', ray: true },
    primitiveMesh: { kind: 'box', size: [0.06, 0.05, 0.14], material: { color: '#4f8fd6', roughness: 0.5 } },
  }, { pos: [-0.28, 1.05, 0.95] }, { parent: rig.uid });
  b.add('HandR', {
    xrController: { hand: 'right', ray: true },
    primitiveMesh: { kind: 'box', size: [0.06, 0.05, 0.14], material: { color: '#e08a3c', roughness: 0.5 } },
  }, { pos: [0.28, 1.05, 0.95] }, { parent: rig.uid });
  b.add('XRCamera', { camera: { fovDeg: 75, near: 0.05, far: 100, active: true, priority: 10 } }, { pos: [0, 0, 0] }, { parent: head.uid });

  return {
    formatVersion: 1,
    id: 'scene/xr-lab',
    name: 'XR Spatial Lab',
    dimension: '3d',
    presentation: 'vr',
    entities: b.entities,
    environment: { preset: 'studio', background: '#20242a' },
  };
}

interface Held {
  hand: 'left' | 'right';
  offset: Vec3;
}

function xrScenario(): Scenario {
  const held = new Map<string, Held>();
  const vel = new Map<string, number>();
  const cubePos = new Map<string, Vec3>();
  const prevTrigger = { left: 0, right: 0 };
  let lastTick = -1;
  let seeded = false;

  const sc: Scenario = {
    id: 'xr-lab',
    name: 'XR Spatial Lab',
    doc: buildXRDoc(),
    step(tick, xrIn) {
      if (tick < lastTick || !seeded) {
        held.clear(); vel.clear(); cubePos.clear();
        prevTrigger.left = 0; prevTrigger.right = 0;
        seeded = true;
      }
      lastTick = tick;
      const sheet = new PoseSheet(sc.doc);
      const events: BridgeEvent[] = [];
      const input = xrIn ?? XR_DEFAULT_INPUT(String(tick));
      const grabbables = sc.doc.entities.filter((e) => e.components.xrInteractable?.mode === 'grab');
      for (const g of grabbables) {
        if (!cubePos.has(g.name)) cubePos.set(g.name, [...g.transform.pos]);
      }

      // head + hands follow recorded input
      sheet.set('Head', { pos: input.head.pos, rot: input.head.rot });
      for (const h of input.hands) {
        const name = h.handedness === 'left' ? 'HandL' : 'HandR';
        sheet.set(name, { pos: h.grip.pos, rot: h.grip.rot });

        const key = h.handedness;
        // select ray (rising edge of trigger)
        if (h.trigger > 0.5 && prevTrigger[key] <= 0.5) {
          const fwd = quatRotateVec3(h.aim.rot, [0, 0, -1]);
          let best: { name: string; t: number } | undefined;
          for (const g of grabbables) {
            const p = cubePos.get(g.name) as Vec3;
            const rel: Vec3 = [p[0] - h.aim.pos[0], p[1] - h.aim.pos[1], p[2] - h.aim.pos[2]];
            const t = rel[0] * fwd[0] + rel[1] * fwd[1] + rel[2] * fwd[2];
            if (t < 0) continue;
            const cx = rel[0] - fwd[0] * t, cy = rel[1] - fwd[1] * t, cz = rel[2] - fwd[2] * t;
            if (Math.hypot(cx, cy, cz) < 0.12 && (!best || t < best.t)) best = { name: g.name, t };
          }
          events.push({
            tick: String(tick),
            kind: 'xr.select',
            message: best ? `${key} ray selected ${best.name}` : `${key} ray select (no hit)`,
            data: { hand: key, target: best?.name ?? null },
          });
        }
        prevTrigger[key] = h.trigger;

        // grab / release
        const holding = [...held.entries()].find(([, v]) => v.hand === key);
        if (h.squeeze > 0.5 && !holding) {
          let best: { name: string; d: number } | undefined;
          for (const g of grabbables) {
            if (held.has(g.name)) continue;
            const p = cubePos.get(g.name) as Vec3;
            const d = Math.hypot(p[0] - h.grip.pos[0], p[1] - h.grip.pos[1], p[2] - h.grip.pos[2]);
            const radius = g.components.xrInteractable?.radius ?? 0.15;
            if (d <= radius && (!best || d < best.d)) best = { name: g.name, d };
          }
          if (best) {
            const p = cubePos.get(best.name) as Vec3;
            held.set(best.name, { hand: key, offset: [p[0] - h.grip.pos[0], p[1] - h.grip.pos[1], p[2] - h.grip.pos[2]] });
            vel.set(best.name, 0);
            events.push({ tick: String(tick), kind: 'xr.grab', message: `${key} grabbed ${best.name}`, data: { hand: key, target: best.name } });
          }
        } else if (h.squeeze <= 0.5 && holding) {
          const [name] = holding;
          held.delete(name);
          const p = cubePos.get(name) as Vec3;
          const inZone = Math.hypot(p[0] - 0.5, p[2] + 0.3) < 0.22;
          events.push({
            tick: String(tick),
            kind: inZone ? 'xr.drop_zone' : 'xr.release',
            message: inZone ? `${name} dropped in DropZone` : `${key} released ${name}`,
            data: { hand: key, target: name, inZone },
          });
        }
      }

      // integrate held objects and free fall
      for (const g of grabbables) {
        const p = cubePos.get(g.name) as Vec3;
        const half = g.components.primitiveMesh?.kind === 'sphere' ? (g.components.primitiveMesh.size[0] ?? 0.09) : CUBE_HALF;
        const hold = held.get(g.name);
        if (hold) {
          const hand = input.hands.find((x) => x.handedness === hold.hand);
          if (hand) {
            p[0] = hand.grip.pos[0] + hold.offset[0];
            p[1] = hand.grip.pos[1] + hold.offset[1];
            p[2] = hand.grip.pos[2] + hold.offset[2];
          }
        } else {
          const onTable = Math.abs(p[0]) < 0.8 && Math.abs(p[2] + 0.3) < 0.4;
          const floorY = (onTable && p[1] >= TABLE_TOP ? TABLE_TOP : 0) + half;
          let v = (vel.get(g.name) ?? 0) - GRAVITY_PER_TICK2;
          let ny = p[1] + v;
          if (ny <= floorY) {
            ny = floorY;
            v = 0;
          }
          p[1] = ny;
          vel.set(g.name, v);
        }
        sheet.set(g.name, { pos: [p[0], p[1], p[2]] });
      }
      return { poses: sheet.list(), events };
    },
  };
  return sc;
}

// ───────────────────────────── registry ─────────────────────────────

export const SCENARIOS: ScenarioInfo[] = [
  { id: 'kart', name: '3D Kart', dimension: '3d', presentation: '3d', create: kartScenario },
  { id: 'platformer', name: '2D Platformer', dimension: '2d', presentation: '2d', create: platformerScenario },
  { id: 'xr-lab', name: 'XR Spatial Lab', dimension: '3d', presentation: 'vr', create: xrScenario },
];

