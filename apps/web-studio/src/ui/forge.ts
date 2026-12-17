import type { PresentationMode } from '@heph/api';
import type { GlbStats } from '@heph/three-bridge';
import type { ForgePreset, Studio } from '../studio';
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

  const preset = h('select', { 'aria-label': '预设', disabled: true });
  const lod = h('select', { 'aria-label': 'LOD' }, ...[0, 1, 2].map(n => h('option', { value: n }, `LOD ${n}`)));
  const editor = h('textarea.mono', { 'aria-label': 'ForgeRecipe JSON', spellcheck: 'false', wrap: 'off', disabled: true });
  const build = h('button.btn.primary', { type: 'button', disabled: true }, '锻造并预览 (Forge & Preview)');
  const download = h('button.btn', { type: 'button', disabled: true }, '下载 .glb');
  const feedback = h('div.forge-status', { role: 'status' });
  let presets: ForgePreset[] = [];
  let forged: Awaited<ReturnType<Studio['forgeBuild']>> | undefined;
  let loading = false;
  let busy = false;

  function choosePreset(): void {
    editor.value = JSON.stringify(presets[preset.selectedIndex]?.recipe, null, 2);
    editor.scrollTop = 0;
    feedback.textContent = '';
  }
  preset.addEventListener('change', choosePreset);

  async function loadPresets(): Promise<void> {
    if (loading || presets.length || !studio.forgeOpen) return;
    loading = true;
    feedback.textContent = '加载预设…';
    try {
      const list = await studio.forgePresets();
      if (!list.length) throw new Error('没有可用预设');
      presets = list;
      preset.replaceChildren(...list.map(p => h('option', { value: p.name }, p.name)));
      preset.value = list.find(p => p.name === 'kart_chassis')?.name ?? list[0]!.name;
      choosePreset();
      setBusy(busy);
    } catch (err) {
      feedback.textContent = errMsg(err);
    } finally {
      loading = false;
    }
  }

  function setBusy(value: boolean): void {
    busy = value;
    build.disabled = editor.disabled = preset.disabled = busy || !presets.length;
    lod.disabled = busy;
    download.disabled = busy || !forged;
  }

  build.addEventListener('click', async () => {
    setBusy(true);
    feedback.textContent = '正在锻造…';
    status.textContent = '';
    try {
      const result = await studio.forgeBuild(JSON.parse(editor.value), Number(lod.value));
      await bridge.previewGlb(result.buffer);
      forged = result;
      fileName = `${result.name}-lod${result.lod}.glb`;
      feedback.textContent = '';
      studio.addLog('info', 'forge', `${fileName} · ${result.buildMs.toFixed(2)} ms · ${result.contentHash}`);
    } catch (err) {
      feedback.textContent = errMsg(err);
    } finally {
      setBusy(false);
      render();
    }
  });
  download.addEventListener('click', () => {
    if (!forged) return;
    const url = URL.createObjectURL(new Blob([forged.buffer], { type: 'model/gltf-binary' }));
    h('a', { href: url, download: fileName }).click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  });

  async function loadFile(f: File | undefined): Promise<void> {
    if (!f || busy) return;
    if (!/\.glb$/i.test(f.name)) {
      status.textContent = `"${f.name}" is not a .glb file`;
      return;
    }
    setBusy(true);
    status.textContent = `Loading ${f.name}…`;
    try {
      await bridge.previewGlb(await f.arrayBuffer());
      forged = undefined;
      fileName = f.name;
      status.textContent = '';
      studio.addLog('info', 'forge', `Previewing ${f.name} (${fmtSize(f.size)})`);
    } catch (err) {
      status.textContent = `Failed: ${errMsg(err)}`;
      studio.addLog('error', 'forge', `GLB load failed: ${errMsg(err)}`);
    }
    setBusy(false);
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
      e.stopPropagation();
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
      ...(forged ? [
        row('构建耗时', `${forged.buildMs.toFixed(2)} ms`),
        row('凸包 · 顶点 / 三角面', `${forged.stats.hullVertices} / ${forged.stats.hullTriangles}`),
        h('div.forge-hash', null, 'BLAKE3 · Content', h('code', null, forged.contentHash)),
        h('div.forge-hash', null, 'BLAKE3 · GLB', h('code', null, forged.glbHash)),
      ] : []),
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
    else {
      forged = undefined;
      download.disabled = true;
      statsBox.append(h('div.hint', null, 'No model loaded.'));
    }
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
      h('strong.forge-title', null, 'AI 程序化锻造（Rust Forge）'),
      h('div.forge-inputs', null, preset, lod),
      h('label.forge-label', null, 'ForgeRecipe JSON', editor),
      h('div.forge-actions', null, build, download), feedback,
      statsBox, optBox, drop, file, status,
      h('div.forge-actions', null,
        h('button.btn.sm', { type: 'button', onClick: () => bridge.frameAll() }, 'Frame'),
        h('button.btn.sm.primary', { type: 'button', title: 'Unload the model and return to the scene', onClick: () => { bridge.clearGlbPreview(); render(); } }, 'Back to scene')),
      h('div.forge-lbl', null, 'Scene mode'), modeBox),
  );
  root.append(drawer);
  studio.on('forge', () => { render(); void loadPresets(); });
  studio.on('conn', () => void loadPresets());
  studio.on('mode', render);
  render();
}
