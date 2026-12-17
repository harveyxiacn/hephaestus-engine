import { blake3 } from '@noble/hashes/blake3';
import { bytesToHex } from '@noble/hashes/utils';
import type { Frame, Pose } from '@heph/api';
import { quantize } from '../math';

const enc = new TextEncoder();

/** Blake3-256 hex of a string. */
export function blake3Hex(text: string): string {
  return bytesToHex(blake3(enc.encode(text)));
}

/** Hash of the entity tree structure (uid + parent), independent of transforms. */
export function treeHashOf(poses: readonly Pick<Pose, 'uid' | 'parent'>[]): string {
  return blake3Hex(poses.map((p) => `${p.uid}>${p.parent ?? ''}`).join('|'));
}

/** Blake3-256 over the quantized pose list — stable across float noise (1e-4 grid). */
export function digestOf(tick: number, poses: readonly Pose[]): string {
  const buf = new Float64Array(1 + poses.length * 10);
  const view = new Int32Array(buf.buffer);
  let o = 0;
  view[o++] = tick | 0;
  view[o++] = 0;
  for (const p of poses) {
    // uid folded to a 32-bit hash so reordering changes the digest
    let h = 2166136261;
    for (let i = 0; i < p.uid.length; i++) h = Math.imul(h ^ p.uid.charCodeAt(i), 16777619);
    view[o++] = h | 0;
    for (const v of p.pos) view[o++] = quantize(v);
    for (const v of p.rot) view[o++] = quantize(v, 1e-5);
    for (const v of p.scale) view[o++] = quantize(v);
  }
  return bytesToHex(blake3(new Uint8Array(view.buffer, 0, o * 4)));
}

export function makeFrame(tick: number, poses: Pose[]): Frame {
  return { treeHash: treeHashOf(poses), tick: String(tick), digest: digestOf(tick, poses), poses };
}
