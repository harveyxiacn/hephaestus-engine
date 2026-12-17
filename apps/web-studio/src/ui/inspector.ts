import { Euler, MathUtils, Quaternion } from 'three';
import type { EntityDoc, JsonPatchOp } from '@heph/api';
import { toPointer } from '@heph/three-bridge';
import type { Studio } from '../studio';
import { clear, fmt, h } from '../dom';

const HEX = /^#[0-9a-fA-F]{6}$/;

type Path = Array<string | number>;

export function mountInspector(root: HTMLElement, studio: Studio): void {
  const body = h('div.insp-body');
  const patchBox = h('div.patch');
  const live = h('div.live.mono');
  root.append(h('div.panel-head', null, h('span', null, 'Inspector')), body, patchBox);

  let renderedFor: string | null = null;
  let pendingWas = 0;

  function stagePath(uidIdx: number, path: Path, value: unknown): void {
    const op: JsonPatchOp = { op: 'replace', path: toPointer(['entities', uidIdx, ...path]), value };
    studio.stage(op);
  }

  // ── field builders ──

  function numInput(value: number, onChange: (v: number) => void, label: string, step = 0.1): HTMLInputElement {
    const el = h('input.num.mono', { type: 'number', step, value: fmt(value, 4), 'aria-label': label });
    el.addEventListener('change', () => {
      const v = Number(el.value);
      if (Number.isFinite(v)) onChange(v);
      else el.value = fmt(value, 4);
    });
    return el;
  }

  function vecRow(label: string, vals: number[], axes: string[], onChange: (i: number, v: number) => void, step = 0.1): HTMLElement {
    return h('div.field', null,
      h('label', null, label),
      h('div.vec', null, ...vals.map((v, i) =>
        h('div.cell', null, h('span.axis', null, axes[i] ?? String(i)), numInput(v, (nv) => onChange(i, nv), `${label} ${axes[i] ?? i}`, step)))),
    );
  }

  function leaf(label: string, value: unknown, uidIdx: number, path: Path): HTMLElement | null {
    if (typeof value === 'number') {
      return h('div.field', null, h('label', null, label), numInput(value, (v) => stagePath(uidIdx, path, v), label, Math.abs(value) >= 10 ? 1 : 0.05));
    }
    if (typeof value === 'boolean') {
      const cb = h('input', { type: 'checkbox', 'aria-label': label });
      cb.checked = value;
      cb.addEventListener('change', () => stagePath(uidIdx, path, cb.checked));
      return h('div.field', null, h('label', null, label), cb);
    }
    if (typeof value === 'string') {
      if (HEX.test(value)) {
        const col = h('input.color', { type: 'color', value, 'aria-label': label });
        const txt = h('input.mono', { type: 'text', value, spellcheck: false, 'aria-label': `${label} hex` });
        col.addEventListener('change', () => { txt.value = col.value; stagePath(uidIdx, path, col.value); });
        txt.addEventListener('change', () => {
          if (HEX.test(txt.value)) { col.value = txt.value; stagePath(uidIdx, path, txt.value); } else txt.value = col.value;
        });
        return h('div.field', null, h('label', null, label), h('div.colorrow', null, col, txt));
      }
      const t = h('input.mono', { type: 'text', value, spellcheck: false, 'aria-label': label });
      t.addEventListener('change', () => stagePath(uidIdx, path, t.value));
      return h('div.field', null, h('label', null, label), t);
    }
    if (Array.isArray(value)) {
      if (value.length > 0 && value.length <= 4 && value.every((x) => typeof x === 'number')) {
        const arr = value as number[];
        return vecRow(label, arr, ['x', 'y', 'z', 'w'], (i, v) => stagePath(uidIdx, [...path, i], v));
      }
      if (value.every((x) => typeof x === 'string') && value.length <= 8) {
        const t = h('input.mono', { type: 'text', value: (value as string[]).join(', '), spellcheck: false, 'aria-label': label });
        t.addEventListener('change', () => stagePath(uidIdx, path, t.value.split(',').map((s) => s.trim()).filter(Boolean)));
        return h('div.field', null, h('label', null, label), t);
      }
      return h('div.field', null, h('label', null, label), h('span.ro.mono', null, `[${value.length} items]`));
    }
    return null;
  }

  function object(obj: Record<string, unknown>, uidIdx: number, path: Path): HTMLElement[] {
    const out: HTMLElement[] = [];
    for (const [k, v] of Object.entries(obj)) {
      if (v !== null && typeof v === 'object' && !Array.isArray(v)) {
        out.push(h('div.sub', null, h('div.subhead', null, k), ...object(v as Record<string, unknown>, uidIdx, [...path, k])));
      } else {
        const f = leaf(k, v, uidIdx, [...path, k]);
        if (f) out.push(f);
      }
    }
    return out;
  }

  function transformSection(e: EntityDoc, idx: number): HTMLElement {
    const t = e.transform;
    const q = new Quaternion(t.rot[0], t.rot[1], t.rot[2], t.rot[3]);
    const eul = new Euler().setFromQuaternion(q, 'XYZ');
    const deg = [eul.x, eul.y, eul.z].map((r) => MathUtils.radToDeg(r));
    return h('section.sec', null,
      h('div.sec-head', null, 'Transform (local)'),
      vecRow('Position', t.pos, ['x', 'y', 'z'], (i, v) => stagePath(idx, ['transform', 'pos', i], v)),
      vecRow('Rotation °', deg, ['x', 'y', 'z'], (i, v) => {
        const d = [...deg];
        d[i] = v;
        const nq = new Quaternion().setFromEuler(new Euler(MathUtils.degToRad(d[0] ?? 0), MathUtils.degToRad(d[1] ?? 0), MathUtils.degToRad(d[2] ?? 0), 'XYZ'));
        stagePath(idx, ['transform', 'rot'], [round5(nq.x), round5(nq.y), round5(nq.z), round5(nq.w)]);
      }, 1),
      vecRow('Scale', t.scale, ['x', 'y', 'z'], (i, v) => stagePath(idx, ['transform', 'scale', i], v)),
      live,
    );
  }

  function render(): void {
    clear(body);
    renderedFor = studio.selection;
    const e = studio.entity(studio.selection);
    if (!e) {
      body.append(h('div.empty', null,
        h('strong', null, 'Nothing selected'),
        h('p', null, 'Click an object in the viewport or an entry in the entity tree. Selection is cosmetic — it never changes simulation state.'),
        h('p.dim', null, studio.doc ? `${studio.doc.entities.length} entities · ${studio.doc.dimension?.toUpperCase() ?? '3D'} scene` : ''),
      ));
      return;
    }
    const idx = studio.entityIndex(e.uid);
    body.append(
      h('div.ent-head', null,
        h('div.ent-name', null, e.name),
        h('div.ent-uid.mono', { title: 'Click to copy UID', onClick: () => void navigator.clipboard?.writeText(e.uid) }, e.uid),
        h('div.tags', null, ...(e.tags ?? []).map((t) => h('span.chip', null, t))),
      ),
      transformSection(e, idx),
    );
    for (const [name, comp] of Object.entries(e.components)) {
      if (comp === null || typeof comp !== 'object') continue;
      body.append(h('details.sec', { open: true },
        h('summary.sec-head', null, name),
        h('div.sec-body', null, ...object(comp as Record<string, unknown>, idx, ['components', name])),
      ));
    }
    body.append(h('p.hint', null, 'Entities driven by the sim are re-posed every tick; transform edits on those are previews of the authored value.'));
  }

  function renderPatch(): void {
    clear(patchBox);
    const n = studio.pending.length;
    patchBox.append(h('div.panel-head.sm', null, h('span', null, 'RFC 6902 patch'), h('span.count', null, String(n))));
    if (n === 0) {
      patchBox.append(h('p.dim.pad', null, 'Edit a field to stage a patch. Dry-run shows the diff; Apply sends it through the active source.'));
    } else {
      const diff = studio.preview();
      patchBox.append(h('div.diff.mono', null, ...diff.map((d) =>
        h('div.diff-line', null,
          h('span.op', null, d.op),
          h('span.path', { title: d.path }, d.path.replace('/entities/', '#')),
          h('span.del', null, short(d.before)),
          h('span.arrow', null, '→'),
          h('span.add', null, short(d.after)),
        ))));
      patchBox.append(h('details.raw', null, h('summary', null, 'JSON'), h('pre.mono', null, JSON.stringify(studio.pending, null, 2))));
      const r = studio.lastDry;
      if (r) {
        patchBox.append(h('div.result' + (r.ok ? '.ok' : '.err'), null, r.ok
          ? `Dry-run OK · ${r.applied} ops · rev ${r.revision ?? '?'}`
          : `Rejected: ${r.error ?? 'unknown error'}`));
      }
      patchBox.append(h('div.actions', null,
        h('button.btn', { type: 'button', onClick: () => void studio.dryRun() }, 'Dry-run'),
        h('button.btn.primary', { type: 'button', onClick: () => void studio.apply() }, studio.conn === 'daemon' ? 'Send to daemon' : 'Apply'),
        h('button.btn', { type: 'button', onClick: () => studio.discard() }, 'Discard'),
      ));
    }
  }

  function updateLive(): void {
    const uid = studio.selection;
    if (!uid) return;
    const o = studio.bridge.getEntityObject(uid);
    if (!o) return;
    const p = o.position;
    live.textContent = `committed pose  ${fmt(p.x, 2)}, ${fmt(p.y, 2)}, ${fmt(p.z, 2)}`;
  }

  studio.on('selection', render);
  studio.on('scene', render);
  studio.on('patch', () => {
    renderPatch();
    if (pendingWas > 0 && studio.pending.length === 0) render();
    pendingWas = studio.pending.length;
  });
  setInterval(updateLive, 120);
  void renderedFor;
  render();
  renderPatch();
}

function round5(n: number): number {
  return Math.round(n * 1e5) / 1e5;
}

function short(v: unknown): string {
  if (v === undefined) return '∅';
  const s = typeof v === 'string' ? v : JSON.stringify(v);
  return s.length > 28 ? s.slice(0, 27) + '…' : s;
}
