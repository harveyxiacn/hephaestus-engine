type Child = Node | string | null | undefined | false;
type Attrs = Record<string, string | number | boolean | EventListener | undefined | null>;

/** Minimal hyperscript helper: h('div.panel#id', {attrs}, children…) */
export function h<K extends keyof HTMLElementTagNameMap>(spec: K | `${K}.${string}`, attrs?: Attrs | null, ...children: Child[]): HTMLElementTagNameMap[K];
export function h(spec: string, attrs?: Attrs | null, ...children: Child[]): HTMLElement;
export function h(spec: string, attrs?: Attrs | null, ...children: Child[]): HTMLElement {
  const [tagPart = 'div', ...classes] = spec.split('.');
  const el = document.createElement(tagPart);
  if (classes.length) el.className = classes.join(' ');
  if (attrs) {
    for (const [k, v] of Object.entries(attrs)) {
      if (v === undefined || v === null || v === false) continue;
      if (k.startsWith('on') && typeof v === 'function') {
        el.addEventListener(k.slice(2).toLowerCase(), v as EventListener);
      } else if (k === 'class') {
        el.className += (el.className ? ' ' : '') + String(v);
      } else if (k === 'value' && 'value' in el) {
        (el as unknown as HTMLInputElement).value = String(v);
      } else if (v === true) {
        el.setAttribute(k, '');
      } else {
        el.setAttribute(k, String(v));
      }
    }
  }
  for (const c of children) {
    if (c === null || c === undefined || c === false) continue;
    el.append(typeof c === 'string' ? document.createTextNode(c) : c);
  }
  return el;
}

export function clear(el: Element): void {
  while (el.firstChild) el.removeChild(el.firstChild);
}

export function shortHash(s: string, n = 16): string {
  return s ? s.slice(0, n) : '—';
}

export function fmt(v: number, digits = 3): string {
  if (!Number.isFinite(v)) return '0';
  const r = Number(v.toFixed(digits));
  return Object.is(r, -0) ? '0' : String(r);
}

