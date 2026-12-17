import type { EntityDoc } from '@heph/api';
import type { Studio } from '../studio';
import { clear, h } from '../dom';

function badges(e: EntityDoc): string[] {
  const c = e.components;
  const out: string[] = [];
  if (c.primitiveMesh) out.push('MESH');
  if (c.light) out.push('LIGHT');
  if (c.camera || c.camera2d) out.push('CAM');
  if (c.vehicle) out.push('VEH');
  if (c.sprite2d) out.push('SPR');
  if (c.tilemap2d) out.push('TILE');
  if (c.grid) out.push('GRID');
  if (c.xrRig || c.xrController) out.push('XR');
  if (c.xrInteractable) out.push('GRAB');
  if (c.behaviour) out.push('SCRIPT');
  return out.slice(0, 2);
}

export function mountTree(root: HTMLElement, studio: Studio): void {
  const filter = h('input', { type: 'search', placeholder: 'Filter entities…', 'aria-label': 'Filter entities', spellcheck: false });
  const count = h('span.count');
  const list = h('div.tree', { role: 'tree', 'aria-label': 'Entities' });
  const collapsed = new Set<string>();
  const seen = new Set<string>();
  const rows = new Map<string, HTMLElement>();

  root.append(
    h('div.panel-head', null, h('span', null, 'Entities'), count),
    h('div.panel-tools', null, filter),
    list,
  );

  function render(): void {
    clear(list);
    rows.clear();
    const doc = studio.doc;
    if (!doc) return;
    count.textContent = String(doc.entities.length);
    const q = filter.value.trim().toLowerCase();
    const kids = new Map<string | null, EntityDoc[]>();
    for (const e of doc.entities) {
      const key = e.parent && doc.entities.some((x) => x.uid === e.parent) ? e.parent : null;
      (kids.get(key) ?? kids.set(key, []).get(key)!).push(e);
    }
    for (const e of doc.entities) {
      if (!seen.has(e.uid)) {
        seen.add(e.uid);
        if ((kids.get(e.uid)?.length ?? 0) > 8) collapsed.add(e.uid);
      }
    }
    const matches = (e: EntityDoc): boolean => {
      if (!q) return true;
      if (e.name.toLowerCase().includes(q) || e.uid.toLowerCase().includes(q) || (e.tags ?? []).some((t) => t.toLowerCase().includes(q))) return true;
      return (kids.get(e.uid) ?? []).some(matches);
    };
    const walk = (parent: string | null, depth: number): void => {
      for (const e of kids.get(parent) ?? []) {
        if (!matches(e)) continue;
        const children = kids.get(e.uid) ?? [];
        const isCollapsed = collapsed.has(e.uid) && !q;
        const twisty = children.length
          ? h('button.twisty', {
              type: 'button',
              'aria-label': isCollapsed ? 'Expand' : 'Collapse',
              onClick: (ev: Event) => {
                ev.stopPropagation();
                if (collapsed.has(e.uid)) collapsed.delete(e.uid); else collapsed.add(e.uid);
                render();
              },
            }, isCollapsed ? '▸' : '▾')
          : h('span.twisty.empty');
        const row = h('div.row', {
          role: 'treeitem',
          tabindex: 0,
          'aria-selected': String(studio.selection === e.uid),
          'data-uid': e.uid,
          style: `padding-left:${6 + depth * 14}px`,
          onClick: () => studio.select(studio.selection === e.uid ? null : e.uid),
          onKeydown: (ev: Event) => {
            const k = (ev as KeyboardEvent).key;
            if (k === 'Enter' || k === ' ') { ev.preventDefault(); studio.select(e.uid); }
          },
        },
          twisty,
          h('span.name', { title: `${e.name}\n${e.uid}` }, e.name),
          children.length ? h('span.kids', null, String(children.length)) : null,
          ...badges(e).map((b) => h('span.chip', null, b)),
        );
        if (studio.selection === e.uid) row.classList.add('selected');
        if (studio.hover === e.uid && studio.selection !== e.uid) row.classList.add('hover');
        if (e.active === false) row.classList.add('dim');
        rows.set(e.uid, row);
        list.append(row);
        if (!isCollapsed) walk(e.uid, depth + 1);
      }
    };
    walk(null, 0);
  }

  function updateMarks(): void {
    for (const [uid, row] of rows) {
      row.classList.toggle('selected', studio.selection === uid);
      row.classList.toggle('hover', studio.hover === uid && studio.selection !== uid);
      row.setAttribute('aria-selected', String(studio.selection === uid));
    }
  }

  filter.addEventListener('input', render);
  studio.on('scene', render);
  studio.on('selection', () => {
    // expand ancestors of the selection so it's visible
    const doc = studio.doc;
    let uid = studio.selection;
    let changed = false;
    while (doc && uid) {
      const parent = doc.entities.find((e) => e.uid === uid)?.parent ?? null;
      if (parent && collapsed.delete(parent)) changed = true;
      uid = parent;
    }
    if (changed) render(); else updateMarks();
    rows.get(studio.selection ?? '')?.scrollIntoView({ block: 'nearest' });
  });
  studio.on('hover', updateMarks);
  render();
}
