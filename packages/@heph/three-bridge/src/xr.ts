import {
  Euler,
  Group,
  Object3D,
  Quaternion,
  Vector3,
  type WebGLRenderer,
} from 'three';
import type { Quat, Vec3, XRCap, XRHandInput, XRInputFrame, XRMode, XRPose } from '@heph/api';
import { quantize } from './math';

/** Quantize a pose to the sim's input grid (1e-4 m, 1e-5 quaternion). */
export function quantizePose(p: XRPose): XRPose {
  const q = (v: number, step: number) => quantize(v, step) * step;
  const pos: Vec3 = [q(p.pos[0], 1e-4), q(p.pos[1], 1e-4), q(p.pos[2], 1e-4)];
  const rot: Quat = [q(p.rot[0], 1e-5), q(p.rot[1], 1e-5), q(p.rot[2], 1e-5), q(p.rot[3], 1e-5)];
  return { pos, rot };
}

const _q = new Quaternion();
const _eul = new Euler();

export type SimDevice = 'head' | 'left' | 'right';

interface DeviceState {
  pos: Vec3;
  yaw: number;
  pitch: number;
}

export interface XRSimulatorState {
  active: SimDevice;
  head: DeviceState;
  left: DeviceState;
  right: DeviceState;
  trigger: Record<'left' | 'right', boolean>;
  squeeze: Record<'left' | 'right', boolean>;
}

const HEAD_HOME: DeviceState = { pos: [0, 1.62, 1.6], yaw: 0, pitch: 0 };
const LEFT_HOME: DeviceState = { pos: [-0.28, 1.05, 0.95], yaw: 0, pitch: 0 };
const RIGHT_HOME: DeviceState = { pos: [0.28, 1.05, 0.95], yaw: 0, pitch: 0 };

function poseOf(d: DeviceState): XRPose {
  // yaw about Y, then pitch about local X
  _q.setFromEuler(_eul.set(d.pitch, d.yaw, 0, 'YXZ'));
  return { pos: [...d.pos], rot: [_q.x, _q.y, _q.z, _q.w] };
}

/**
 * Desktop XR simulator: drives a synthetic head + two controllers from keyboard/UI.
 * Output is the same `XRInputFrame` a real headset would produce, so the sim cannot tell the difference
 * (and the recording replays identically).
 *
 * Keys (viewport focused): 1/2/3 pick head/left/right · WASD move · Q/E down/up ·
 * arrows look · Space trigger · G squeeze · R reset device.
 */
export class XRSimulator {
  readonly state: XRSimulatorState = {
    active: 'right',
    head: clone(HEAD_HOME),
    left: clone(LEFT_HOME),
    right: clone(RIGHT_HOME),
    trigger: { left: false, right: false },
    squeeze: { left: false, right: false },
  };

  private readonly down = new Set<string>();
  private listeners: Array<() => void> = [];
  onChange: (() => void) | undefined;

  attach(el: HTMLElement): void {
    if (!el.hasAttribute('tabindex')) el.tabIndex = 0;
    const kd = (e: KeyboardEvent) => this.key(e, true);
    const ku = (e: KeyboardEvent) => this.key(e, false);
    const blur = () => this.releaseAll();
    el.addEventListener('keydown', kd);
    el.addEventListener('keyup', ku);
    el.addEventListener('blur', blur);
    this.listeners.push(
      () => el.removeEventListener('keydown', kd),
      () => el.removeEventListener('keyup', ku),
      () => el.removeEventListener('blur', blur),
    );
  }

  detach(): void {
    for (const off of this.listeners) off();
    this.listeners = [];
    this.releaseAll();
  }

  private key(e: KeyboardEvent, isDown: boolean): void {
    const k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    const handled = ['1', '2', '3', 'w', 'a', 's', 'd', 'q', 'e', 'r', 'g', ' ', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'];
    if (!handled.includes(k) || e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    if (isDown) {
      if (!this.down.has(k)) {
        if (k === '1') this.setActive('head');
        else if (k === '2') this.setActive('left');
        else if (k === '3') this.setActive('right');
        else if (k === 'r') this.resetDevice(this.state.active);
      }
      this.down.add(k);
    } else {
      this.down.delete(k);
    }
    this.syncButtons();
  }

  private syncButtons(): void {
    const a = this.state.active;
    if (a !== 'head') {
      this.state.trigger[a] = this.down.has(' ');
      this.state.squeeze[a] = this.down.has('g');
    }
    this.onChange?.();
  }

  private releaseAll(): void {
    this.down.clear();
    this.state.trigger = { left: false, right: false };
    this.state.squeeze = { left: false, right: false };
    this.onChange?.();
  }

  setActive(d: SimDevice): void {
    this.state.active = d;
    this.syncButtons();
  }

  /** UI-driven button hold (for on-screen controls). */
  setButton(hand: 'left' | 'right', button: 'trigger' | 'squeeze', value: boolean): void {
    this.state[button][hand] = value;
    this.onChange?.();
  }

  nudge(device: SimDevice, dx: number, dy: number, dz: number): void {
    const d = this.state[device];
    d.pos = [d.pos[0] + dx, Math.max(0, d.pos[1] + dy), d.pos[2] + dz];
    this.onChange?.();
  }

  resetDevice(d: SimDevice): void {
    this.state[d] = clone(d === 'head' ? HEAD_HOME : d === 'left' ? LEFT_HOME : RIGHT_HOME);
    this.onChange?.();
  }

  resetAll(): void {
    this.resetDevice('head');
    this.resetDevice('left');
    this.resetDevice('right');
  }

  /** Integrate held keys for dt seconds. Cosmetic-side only; the sim sees the sampled result. */
  update(dt: number): void {
    if (this.down.size === 0) return;
    const d = this.state[this.state.active];
    const speed = 1.1 * dt;
    const turn = 1.4 * dt;
    let fx = 0;
    let fz = 0;
    if (this.down.has('w')) fz -= 1;
    if (this.down.has('s')) fz += 1;
    if (this.down.has('a')) fx -= 1;
    if (this.down.has('d')) fx += 1;
    const sin = Math.sin(d.yaw);
    const cos = Math.cos(d.yaw);
    d.pos = [
      d.pos[0] + (fx * cos + fz * sin) * speed,
      Math.max(0, d.pos[1] + ((this.down.has('e') ? 1 : 0) - (this.down.has('q') ? 1 : 0)) * speed),
      d.pos[2] + (-fx * sin + fz * cos) * speed,
    ];
    if (this.down.has('ArrowLeft')) d.yaw += turn;
    if (this.down.has('ArrowRight')) d.yaw -= turn;
    if (this.down.has('ArrowUp')) d.pitch = Math.min(1.4, d.pitch + turn);
    if (this.down.has('ArrowDown')) d.pitch = Math.max(-1.4, d.pitch - turn);
    this.onChange?.();
  }

  /** Quantized frame for the sim. */
  sample(tick: string, mode: XRMode): XRInputFrame {
    const mkHand = (h: 'left' | 'right'): XRHandInput => {
      const pose = quantizePose(poseOf(this.state[h]));
      return {
        handedness: h,
        grip: pose,
        aim: pose,
        trigger: this.state.trigger[h] ? 1 : 0,
        squeeze: this.state.squeeze[h] ? 1 : 0,
        thumbstick: [0, 0],
        buttons: (this.state.trigger[h] ? 1 : 0) | (this.state.squeeze[h] ? 2 : 0),
      };
    };
    const caps: XRCap[] = ['6dof', 'controllers'];
    if (mode !== 'vr') caps.push('passthrough', 'hitTest');
    return {
      tick,
      session: { mode, synthetic: true, grantedCaps: caps },
      head: quantizePose(poseOf(this.state.head)),
      hands: [mkHand('left'), mkHand('right')],
    };
  }
}

function clone(d: DeviceState): DeviceState {
  return { pos: [...d.pos], yaw: d.yaw, pitch: d.pitch };
}

// ───────────────────────────── real WebXR input ─────────────────────────────

/** Samples a live WebXR session into quantized `XRInputFrame`s (cosmetic → sim boundary). */
export class XRRealInput {
  readonly root = new Group();
  private readonly ctrls: Object3D[] = [];
  private readonly flags = [
    { trigger: 0, squeeze: 0, hand: 'left' as 'left' | 'right', gp: undefined as Gamepad | undefined },
    { trigger: 0, squeeze: 0, hand: 'right' as 'left' | 'right', gp: undefined as Gamepad | undefined },
  ];
  private readonly cleanups: Array<() => void> = [];
  private readonly v = new Vector3();
  private readonly q = new Quaternion();
  private readonly s = new Vector3();

  constructor(private readonly renderer: WebGLRenderer) {
    for (let i = 0; i < 2; i++) {
      const c = renderer.xr.getController(i);
      this.root.add(c);
      this.ctrls.push(c);
      const flag = this.flags[i] as (typeof this.flags)[number];
      const on = (name: string, fn: (ev: { data?: XRInputSource }) => void) => {
        const h = fn as (e: unknown) => void;
        c.addEventListener(name as never, h as never);
        this.cleanups.push(() => c.removeEventListener(name as never, h as never));
      };
      on('connected', (ev) => {
        const hand = ev.data?.handedness;
        if (hand === 'left' || hand === 'right') flag.hand = hand;
        flag.gp = ev.data?.gamepad ?? undefined;
      });
      on('selectstart', () => { flag.trigger = 1; });
      on('selectend', () => { flag.trigger = 0; });
      on('squeezestart', () => { flag.squeeze = 1; });
      on('squeezeend', () => { flag.squeeze = 0; });
    }
  }

  private poseOf(o: Object3D): XRPose {
    o.updateWorldMatrix(true, false);
    o.matrixWorld.decompose(this.v, this.q, this.s);
    return quantizePose({ pos: [this.v.x, this.v.y, this.v.z], rot: [this.q.x, this.q.y, this.q.z, this.q.w] });
  }

  sample(tick: string, mode: XRMode, granted: XRCap[]): XRInputFrame {
    const cam = this.renderer.xr.getCamera();
    const head = this.poseOf(cam);
    const hands: XRHandInput[] = [];
    this.ctrls.forEach((c, i) => {
      const f = this.flags[i];
      if (!f) return;
      const pose = this.poseOf(c);
      const axes = f.gp?.axes ?? [];
      hands.push({
        handedness: f.hand,
        grip: pose,
        aim: pose,
        trigger: f.trigger,
        squeeze: f.squeeze,
        thumbstick: [Math.round((axes[2] ?? 0) * 100) / 100, Math.round((axes[3] ?? 0) * 100) / 100],
        buttons: (f.trigger ? 1 : 0) | (f.squeeze ? 2 : 0),
      });
    });
    return { tick, session: { mode, synthetic: false, grantedCaps: granted }, head, hands };
  }

  dispose(): void {
    for (const off of this.cleanups) off();
    this.cleanups.length = 0;
    this.root.removeFromParent();
  }
}

// ───────────────────────────── session helpers ─────────────────────────────

const SESSION: Record<XRMode, XRSessionMode> = {
  vr: 'immersive-vr',
  ar: 'immersive-ar',
  mr: 'immersive-ar', // MR = passthrough AR with virtual occlusion/anchors
};

export async function isXRModeSupported(mode: XRMode): Promise<boolean> {
  const xr = (navigator as Navigator & { xr?: XRSystem }).xr;
  if (!xr) return false;
  try {
    return await xr.isSessionSupported(SESSION[mode]);
  } catch {
    return false;
  }
}

export function xrSessionInit(mode: XRMode): XRSessionInit {
  const optional = ['local-floor', 'bounded-floor', 'hand-tracking'];
  if (mode !== 'vr') optional.push('hit-test', 'anchors', 'plane-detection', 'light-estimation', 'depth-sensing');
  return { optionalFeatures: optional };
}

export function xrSessionMode(mode: XRMode): XRSessionMode {
  return SESSION[mode];
}

