import type { JsonPatchOp } from '@heph/api';

/** RFC 6901 pointer helpers + a small RFC 6902 applier (add/remove/replace/move/copy/test). */

export function parsePointer(path: string): string[] {
  if (path === '') return [];
  if (!path.startsWith('/')) throw new Error(`invalid JSON pointer: ${path}`);
  return path.slice(1).split('/').map((s) => s.replace(/~1/g, '/').replace(/~0/g, '~'));
}

export function toPointer(tokens: Array<string | number>): string {
  return tokens.map((t) => '/' + String(t).replace(/~/g, '~0').replace(/\//g, '~1')).join('');
}

type Container = Record<string, unknown> | unknown[];

function walk(doc: unknown, tokens: string[]): { parent: Container; key: string } {
  if (tokens.length === 0) throw new Error('root-level operations are not supported');
  let cur: unknown = doc;
  for (let i = 0; i < tokens.length - 1; i++) {
    const t = tokens[i] as string;
    if (cur === null || typeof cur !== 'object') throw new Error(`path not found at /${tokens.slice(0, i + 1).join('/')}`);
    cur = (cur as Record<string, unknown>)[t];
  }
  if (cur === null || typeof cur !== 'object') throw new Error('path not found');
  return { parent: cur as Container, key: tokens[tokens.length - 1] as string };
}

export function getByPointer(doc: unknown, path: string): unknown {
  let cur: unknown = doc;
  for (const t of parsePointer(path)) {
    if (cur === null || typeof cur !== 'object') return undefined;
    cur = (cur as Record<string, unknown>)[t];
  }
  return cur;
}

function deepEqual(a: unknown, b: unknown): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}

function put(parent: Container, key: string, value: unknown, insert: boolean): void {
  if (Array.isArray(parent)) {
    const idx = key === '-' ? parent.length : Number(key);
    if (!Number.isInteger(idx) || idx < 0 || idx > parent.length) throw new Error(`bad array index ${key}`);
    if (insert) parent.splice(idx, 0, value);
    else parent[idx] = value;
  } else {
    parent[key] = value;
  }
}

function take(parent: Container, key: string): unknown {
  if (Array.isArray(parent)) {
    const idx = Number(key);
    if (!Number.isInteger(idx) || idx < 0 || idx >= parent.length) throw new Error(`bad array index ${key}`);
    return parent.splice(idx, 1)[0];
  }
  if (!(key in parent)) throw new Error(`missing key ${key}`);
  const v = parent[key];
  delete parent[key];
  return v;
}

/** Applies ops to a deep clone. Throws on the first failing op (atomic: input untouched). */
export function applyPatch<T>(doc: T, ops: readonly JsonPatchOp[]): T {
  const out = structuredClone(doc) as T;
  for (const op of ops) {
    switch (op.op) {
      case 'add': {
        const { parent, key } = walk(out, parsePointer(op.path));
        put(parent, key, structuredClone(op.value), true);
        break;
      }
      case 'replace': {
        const { parent, key } = walk(out, parsePointer(op.path));
        if (!Array.isArray(parent) && !(key in parent)) throw new Error(`replace target missing: ${op.path}`);
        put(parent, key, structuredClone(op.value), false);
        break;
      }
      case 'remove': {
        const { parent, key } = walk(out, parsePointer(op.path));
        take(parent, key);
        break;
      }
      case 'move': {
        const src = walk(out, parsePointer(op.from));
        const value = take(src.parent, src.key);
        const dst = walk(out, parsePointer(op.path));
        put(dst.parent, dst.key, value, true);
        break;
      }
      case 'copy': {
        const value = structuredClone(getByPointer(out, op.from));
        const dst = walk(out, parsePointer(op.path));
        put(dst.parent, dst.key, value, true);
        break;
      }
      case 'test': {
        if (!deepEqual(getByPointer(out, op.path), op.value)) throw new Error(`test failed at ${op.path}`);
        break;
      }
    }
  }
  return out;
}

export interface PatchDiffLine {
  op: JsonPatchOp['op'];
  path: string;
  before: unknown;
  after: unknown;
}

/** Human-readable before/after list for a patch (used by the dry-run preview). */
export function previewPatch(doc: unknown, ops: readonly JsonPatchOp[]): PatchDiffLine[] {
  return ops.map((op) => ({
    op: op.op,
    path: op.path,
    before: op.op === 'add' ? undefined : getByPointer(doc, op.op === 'move' || op.op === 'copy' ? op.from : op.path),
    after: 'value' in op ? op.value : undefined,
  }));
}

/**
 * Computes the inverse of `ops` against `doc`, so `applyPatch(applyPatch(doc, ops), invertPatch(doc, ops))`
 * deep-equals `doc`. Ops are inverted one by one against the evolving document and returned in reverse order.
 * `test` ops have no inverse. Throws like `applyPatch` when an op cannot apply.
 */
export function invertPatch(doc: unknown, ops: readonly JsonPatchOp[]): JsonPatchOp[] {
  const inverse: JsonPatchOp[] = [];
  let cur = structuredClone(doc);
  for (const op of ops) {
    switch (op.op) {
      case 'add':
      case 'copy': {
        const { parent, key } = walk(cur, parsePointer(op.path));
        if (Array.isArray(parent)) {
          const idx = key === '-' ? parent.length : Number(key);
          inverse.push({ op: 'remove', path: toPointer([...parsePointer(op.path).slice(0, -1), idx]) });
        } else if (key in parent) {
          inverse.push({ op: 'replace', path: op.path, value: structuredClone(parent[key]) });
        } else {
          inverse.push({ op: 'remove', path: op.path });
        }
        break;
      }
      case 'replace':
        inverse.push({ op: 'replace', path: op.path, value: structuredClone(getByPointer(cur, op.path)) });
        break;
      case 'remove':
        inverse.push({ op: 'add', path: op.path, value: structuredClone(getByPointer(cur, op.path)) });
        break;
      case 'move':
        inverse.push({ op: 'move', from: op.path, path: op.from });
        break;
      case 'test':
        break;
    }
    cur = applyPatch(cur, [op]);
  }
  return inverse.reverse();
}
