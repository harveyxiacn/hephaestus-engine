import { describe, expect, it } from 'vitest';
import type { Quat } from '@heph/api';
import { quatFromAxisAngle, slerpQuat } from '../src';

const dot = (a: Quat, b: Quat): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
const norm = (q: Quat): number => Math.hypot(...q);
const I: Quat = [0, 0, 0, 1];

describe('slerpQuat', () => {
  it('hits the endpoints', () => {
    const b = quatFromAxisAngle([0, 1, 0], Math.PI / 2);
    expect(slerpQuat(I, b, 0)).toEqual(I);
    const e = slerpQuat(I, b, 1);
    for (let i = 0; i < 4; i++) expect(e[i]).toBeCloseTo(b[i] as number, 9);
  });

  it('halfway between identity and 90° about Y is 45° about Y', () => {
    const q = slerpQuat(I, quatFromAxisAngle([0, 1, 0], Math.PI / 2), 0.5);
    const want = quatFromAxisAngle([0, 1, 0], Math.PI / 4);
    for (let i = 0; i < 4; i++) expect(q[i]).toBeCloseTo(want[i] as number, 9);
  });

  it('takes the shortest arc when dot < 0 (q and -q are the same rotation)', () => {
    const b = quatFromAxisAngle([0, 1, 0], Math.PI / 2);
    const nb: Quat = [-b[0], -b[1], -b[2], -b[3]];
    const q = slerpQuat(I, nb, 0.5);
    const want = quatFromAxisAngle([0, 1, 0], Math.PI / 4);
    // must NOT travel the long way (which would be ~ 135° about Y, w < cos(45°))
    expect(q[3]).toBeGreaterThan(0.9);
    for (let i = 0; i < 4; i++) expect(q[i]).toBeCloseTo(want[i] as number, 9);
  });

  it('long-way inputs (angle > 180°) still interpolate via the short side', () => {
    const a = quatFromAxisAngle([0, 1, 0], 0.1);
    const b = quatFromAxisAngle([0, 1, 0], 2 * Math.PI - 0.1); // ≈ -0.1 rad, expressed the long way
    const m = slerpQuat(a, b, 0.5);
    const rotated = quatFromAxisAngle([0, 1, 0], 0); // midpoint of +0.1 and -0.1
    expect(Math.abs(dot(m, rotated))).toBeGreaterThan(1 - 1e-9);
  });

  it('result is unit length across t, and nearly parallel inputs are stable', () => {
    const a = quatFromAxisAngle([1, 0, 0], 0.3);
    const b = quatFromAxisAngle([1, 0, 0], 0.30001);
    for (let t = 0; t <= 1; t += 0.125) {
      expect(norm(slerpQuat(a, b, t))).toBeCloseTo(1, 12);
      expect(norm(slerpQuat(I, quatFromAxisAngle([0, 0, 1], 3), t))).toBeCloseTo(1, 12);
    }
  });
});
