import type { PresentationMode, XRMode } from '@heph/api';
import { MODES, type Studio } from '../studio';
import { clear, h } from '../dom';
import { openArena } from '../arena';

const MODE_LABEL: Record<PresentationMode, string> = { '2d': '2D', '3d': '3D', vr: 'VR', ar: 'AR', mr: 'MR' };
const MODE_HINT: Record<PresentationMode, string> = {
  '2d': 'Orthographic camera · Sprite2D / Tilemap2D',
  '3d': 'Perspective camera · meshes, lights, vehicles',
  vr: 'Opaque background · WebXR immersive-vr (or desktop simulator)',
  ar: 'Transparent canvas over camera feed · virtual ground hidden',
  mr: 'Passthrough + scene-mesh occluder proxies',
};

export function mountTopbar(root: HTMLElement, studio: Studio): void {
  const sceneBox = h('div.seg', { role: 'group', 'aria-label': 'Scene' });
  const modeBox = h('div.seg', { role: 'group', 'aria-label': 'Presentation mode' });
  const camBox = h('div.seg', { role: 'group', 'aria-label': 'Camera source' });
  const xrSlot = h('div.xr-slot');

  const connSel = h('select', { 'aria-label': 'Connection mode', title: 'Data source' },
    h('option', { value: 'local' }, 'Offline demo'),
    h('option', { value: 'daemon' }, 'heph serve daemon'),
  );
  const urlIn = h('input.mono', { type: 'text', value: studio.daemon.url, spellcheck: false, 'aria-label': 'Daemon URL', placeholder: 'http://127.0.0.1:47610' });
  const tokIn = h('input.mono', { type: 'password', value: studio.daemon.token, 'aria-label': 'Bearer token', placeholder: 'token (.heph/daemon.json)', autocomplete: 'off' });
  const connectBtn = h('button.btn', { type: 'button' }, 'Connect');
  const daemonBox = h('div.daemon', null, urlIn, tokIn, connectBtn);
  const connDot = h('span.dot');

  const mkBtn = (label: string, title: string, fn: () => void, cls = ''): HTMLButtonElement => {
    const b = h('button.btn', { type: 'button', title, onClick: fn }, label);
    if (cls) b.classList.add(cls);
    return b;
  };
  const playBtn = mkBtn('Play', 'Run the fixed-step simulation', () => void studio.play(), 'primary');
  const pauseBtn = mkBtn('Pause', 'Pause the simulation', () => void studio.pause());
  const stepBtn = mkBtn('Step', 'Advance exactly 1 tick', () => void studio.step(1));
  const resetBtn = mkBtn('Reset', 'Reset to tick 0', () => void studio.reset());
  let closeArena: (() => void) | undefined;
  const arenaBtn = mkBtn('Arena', '雨夜战斗演示', () => {
    if (closeArena) {
      closeArena();
      closeArena = undefined;
    } else {
      if (studio.bridge.renderer.xr.isPresenting) {
        studio.addLog('warn', 'arena', '请先结束 XR 会话');
        return;
      }
      closeArena = openArena(studio, () => arenaBtn.click());
    }
    arenaBtn.textContent = closeArena ? '‹  Arena · 返回' : 'Arena';
    arenaBtn.setAttribute('aria-pressed', String(!!closeArena));
  }, 'arena-toggle');

  const forgeBtn = h('button.btn', { type: 'button', title: 'Forge asset workshop: inspect .glb models', 'aria-pressed': 'false', onClick: () => studio.toggleForge() }, 'Forge');
  studio.on('forge', () => {
    forgeBtn.classList.toggle('on', studio.forgeOpen || studio.bridge.hasGlbPreview());
    forgeBtn.setAttribute('aria-pressed', String(studio.forgeOpen));
  });

  connSel.addEventListener('change', async () => {
    if (connSel.value === 'local') {
      await studio.connectLocal(studio.sceneId);
      await studio.adapter.play();
    }
    syncConn();
  });
  const doConnect = async () => {
    connectBtn.disabled = true;
    const ok = await studio.connectDaemon({ url: urlIn.value.trim(), token: tokIn.value.trim() });
    connectBtn.disabled = false;
    if (!ok) connSel.value = 'local';
    syncConn();
  };
  connectBtn.addEventListener('click', () => void doConnect());
  urlIn.addEventListener('keydown', (e) => { if (e.key === 'Enter') void doConnect(); });
  tokIn.addEventListener('keydown', (e) => { if (e.key === 'Enter') void doConnect(); });

  function syncConn(): void {
    connSel.value = studio.conn === 'daemon' ? 'daemon' : connSel.value;
    daemonBox.style.display = connSel.value === 'daemon' ? 'flex' : 'none';
    connDot.className = 'dot ' + (studio.busy ? 'warn' : studio.status?.connected ? 'ok' : 'off');
    connDot.title = studio.status?.connected ? studio.adapter.label : 'Disconnected';
  }

  function renderScenes(): void {
    clear(sceneBox);
    for (const s of studio.scenes) {
      sceneBox.append(h('button.seg-btn', {
        type: 'button',
        'aria-pressed': String(studio.sceneId === s.id),
        title: `${s.name} (${s.dimension.toUpperCase()})`,
        onClick: () => void studio.switchScene(s.id),
      }, s.name));
    }
  }

  function renderModes(): void {
    clear(modeBox);
    const cur = studio.bridge.getMode();
    for (const m of MODES) {
      modeBox.append(h('button.seg-btn', {
        type: 'button',
        'aria-pressed': String(cur === m),
        title: MODE_HINT[m],
        onClick: () => studio.setMode(m),
      }, MODE_LABEL[m]));
    }
    clear(camBox);
    const src = studio.bridge.getCameraSource();
    for (const [k, label] of [['free', 'Free cam'], ['scene', 'Scene cam']] as const) {
      camBox.append(h('button.seg-btn', {
        type: 'button',
        'aria-pressed': String(src === k),
        title: k === 'free' ? 'Editor orbit camera' : 'Look through the scene\'s active camera entity',
        onClick: () => { studio.bridge.setCameraSource(k); renderModes(); },
      }, label));
    }
    clear(xrSlot);
    if (cur === 'vr' || cur === 'ar' || cur === 'mr') {
      const b = studio.bridge.createXRButton(cur as XRMode);
      b.className = 'btn';
      xrSlot.append(b);
    }
  }

  function syncTransport(): void {
    const paused = studio.status?.paused ?? true;
    playBtn.disabled = !paused;
    pauseBtn.disabled = paused;
  }

  root.append(
    h('div.brand', null, h('span.brand-mark', { 'aria-hidden': 'true' }, 'H'), h('div', null, h('strong', null, 'Heph Studio'), h('span.sub', null, 'Three.js bridge'))),
    arenaBtn,
    h('div.group', null, h('span.lbl', null, 'Scene'), sceneBox),
    h('div.group', null, h('span.lbl', null, 'Presentation'), modeBox, xrSlot),
    h('div.group', null, camBox),
    h('div.spacer'),
    h('div.group', null, forgeBtn),
    h('div.group', null, h('span.lbl', null, 'Source'), connDot, connSel, daemonBox),
    h('div.group.transport', null, playBtn, pauseBtn, stepBtn, resetBtn),
  );

  studio.on('scenes', renderScenes);
  studio.on('scene', renderScenes);
  studio.on('mode', renderModes);
  studio.on('conn', syncConn);
  studio.on('status', () => { syncTransport(); syncConn(); });
  renderScenes();
  renderModes();
  syncConn();
  syncTransport();
}

