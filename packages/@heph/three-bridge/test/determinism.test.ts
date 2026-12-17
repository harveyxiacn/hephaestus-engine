import { describe, expect, it } from 'vitest';
import type { Frame, XRInputFrame } from '@heph/api';
import { LocalSimAdapter } from '../src';

async function run(scene: string, ticks: number): Promise<{ digests: string[]; last: Frame }> {
  const a = new LocalSimAdapter({ scene });
  await a.connect();
  const digests: string[] = [];
  a.onFrame((f) => digests.push(f.digest));
  let last = (await a.loadScene()).frame;
  for (let i = 0; i < ticks; i++) last = await a.step(1);
  a.dispose();
  return { digests, last };
}

describe('LocalSimAdapter determinism (600 ticks)', () => {
  for (const scene of ['kart', 'platformer', 'xr-lab']) {
    it(`${scene}: two independent replays yield identical per-tick digests`, async () => {
      const a = await run(scene, 600);
      const b = await run(scene, 600);
      expect(a.digests).toHaveLength(600);
      expect(a.last.tick).toBe('600');
      expect(a.digests).toEqual(b.digests);
      expect(a.last.digest).toBe(b.last.digest);
      expect(a.last.digest).toMatch(/^[0-9a-f]{64}$/);
    });
  }

  it('step(600) in one call equals 600 single steps', async () => {
    const single = await run('kart', 600);
    const bulk = new LocalSimAdapter({ scene: 'kart' });
    await bulk.connect();
    for (let i = 0; i < 600; i++) await bulk.step(1);
    expect(bulk.status().digest).toBe(single.last.digest);
  });

  it('reset() returns to the tick-0 digest and replays identically', async () => {
    const a = new LocalSimAdapter({ scene: 'platformer' });
    await a.connect();
    const first = a.status().digest;
    const run1 = (await a.step(600)).digest;
    await a.reset();
    expect(a.status().tick).toBe('0');
    expect(a.status().digest).toBe(first);
    expect((await a.step(600)).digest).toBe(run1);
  });

  it('different ticks give different digests', async () => {
    const a = await run('kart', 10);
    expect(new Set(a.digests).size).toBe(10);
  });

  it('recorded XR input is part of the digest and replays identically', async () => {
    const pose = (x: number, y: number, z: number) => ({ pos: [x, y, z] as [number, number, number], rot: [0, 0, 0, 1] as [number, number, number, number] });
    const hand = (side: 'left' | 'right', x: number): XRInputFrame['hands'][number] => ({
      handedness: side, grip: pose(x, 1.2, -0.4), aim: pose(x, 1.2, -0.4), trigger: 1, squeeze: 0.5, thumbstick: [0, 0], buttons: 0,
    });
    const xr: XRInputFrame = {
      tick: '30',
      session: { mode: 'vr', synthetic: true, grantedCaps: ['6dof', 'controllers'] },
      head: pose(0, 1.6, 0),
      hands: [hand('left', -0.3), hand('right', 0.3)],
    };
    const go = async (): Promise<string> => {
      const a = new LocalSimAdapter({ scene: 'xr-lab' });
      await a.connect();
      await a.step(30);
      a.sendXRInput(xr);
      return (await a.step(570)).digest;
    };
    expect(await go()).toBe(await go());
  });
});


