import type { PresentationMode } from '@heph/api';
import type { GlbStats } from '@heph/three-bridge';
import type { Studio } from '../studio';
import { MODES, errMsg } from '../studio';
import { clear, h } from '../dom';

const fmtSize = (n: number): string => (n >= 1048576 ? `${(n / 1048576).toFixed(2)} MB` : `${(n / 1024).toFixed(1)} KB`);

/** Forge asset workshop: drag / pick a `.glb` (e.g. exported by heph-forge) and inspect it in the viewport. */
export function mountForge(root: HTMLElement, studio: Studio): void {
  const bridge = studio.bridge;
  const drawer = h('aside.forge', { 'aria-label': 'Forge asset workshop' });
  const drop = h('div.forge-drop', { tabindex: '0', role: 'button', 'aria-label': 'Drop or choose a .glb file' }, 'Drop a .glb here, or click to choose');
  const file = h('input', { type: 'file', accept: '.glb,model/gltf-binary', hidden: true }) as HTMLInputElement;
  const status = h('div.forge-status', { role: 'status', 'aria-live': 'polite' });
  const statsBox = h('div.forge-stats.mono');
  const optBox = h('div.seg', { role: 'group', 'aria-label': 'Debug overlays' });
  const modeBox = h('div.seg', { role: 'group', 'aria-label': 'Return to presentation mode' });
  let fileName = '';

  async function loadFile(f: File | undefined): Promise<void> {
    if (!f) return;
    if (!/\.glb$/i.test(f.name)) {
      status.textContent = `"${f.name}" is not a .glb file`;
      return;
    }
    status.textContent = `Loading ${f.name}…`;
    try {
      await bridge.previewGlb(await f.arrayBuffer());
      fileName = f.name;
      status.textContent = '';
      studio.addLog('info', 'forge', `Previewing ${f.name} (${fmtSize(f.size)})`);
    } catch (err) {
      status.textContent = `Failed: ${errMsg(err)}`;
      studio.addLog('error', 'forge', `GLB load failed: ${errMsg(err)}`);
    }
    render();
  }

  drop.addEventListener('click', () => file.click());
  drop.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); file.click(); } });
  file.addEventListener('change', () => { void loadFile(file.files?.[0]); file.value = ''; });
  const over = (on: boolean) => drop.classList.toggle('over', on);
  for (const el of [drop, root]) {
    el.addEventListener('dragover', (e) => { e.preventDefault(); if (el === drop) over(true); });
    el.addEventListener('dragleave', () => over(false));
    el.addEventListener('drop', (e) => {
      e.preventDefault();
      over(false);
      void loadFile((e as DragEvent).dataTransfer?.files?.[0]);
    });
  }

  const toggle = (label: string, title: string, get: () => boolean, set: (v: boolean) => void) =>
    h('button.seg-btn', { type: 'button', title, 'aria-pressed': String(get()), onClick: () => { set(!get()); render(); } }, label);

  function statsRows(s: GlbStats): HTMLElement[] {
    const [x, y, z] = s.bounds.size;
    const f = (n: number) => Number(n.toFixed(3)).toString();
    const row = (k: string, v: string) => h('div.forge-row', null, h('span', null, k), h('strong', null, v));
    return [
      row('Meshes', String(s.meshes)),
      row('Vertices', s.vertices.toLocaleString()),
      row('Triangles', s.triangles.toLocaleString()),
      row('Size (W×H×D)', `${f(x)} × ${f(y)} × ${f(z)}`),
    ];
  }

  function render(): void {
    drawer.style.display = studio.forgeOpen ? 'flex' : 'none';
    const stats = bridge.getGlbStats();
    clear(optBox);
    optBox.append(
      toggle('Wireframe', 'Toggle wireframe rendering', () => bridge.getWireframe(), (v) => bridge.setWireframe(v)),
      toggle('Bounds', 'Toggle bounding box', () => bridge.getShowBounds(), (v) => bridge.setShowBounds(v)),
    );
    clear(statsBox);
    if (stats) statsBox.append(h('div.forge-file', null, fileName), ...statsRows(stats));
    else statsBox.append(h('div.hint', null, 'No model loaded.'));
    clear(modeBox);
    const cur = bridge.getMode();
    for (const m of MODES as PresentationMode[]) {
      modeBox.append(h('button.seg-btn', {
        type: 'button',
        'aria-pressed': String(cur === m),
        title: `Back to the ${m.toUpperCase()} scene`,
        onClick: () => { bridge.clearGlbPreview(); studio.setMode(m); render(); },
      }, m.toUpperCase()));
    }
  }

  drawer.append(
    h('div.panel-head', null, h('span', null, 'Forge workshop'), h('button.btn.sm', { type: 'button', 'aria-label': 'Close Forge', onClick: () => studio.toggleForge(false) }, '✕')),
    h('div.forge-body', null,
      drop, file, status, optBox, statsBox,
      h('div.forge-actions', null,
        h('button.btn.sm', { type: 'button', onClick: () => bridge.frameAll() }, 'Frame'),
        h('button.btn.sm.primary', { type: 'button', title: 'Unload the model and return to the scene', onClick: () => { bridge.clearGlbPreview(); render(); } }, 'Back to scene')),
      h('div.forge-lbl', null, 'Scene mode'), modeBox),
  );
  root.append(drawer);
  studio.on('forge', render);
  studio.on('mode', render);
  render();
}
