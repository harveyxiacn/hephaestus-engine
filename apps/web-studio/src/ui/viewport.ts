import type { SimDevice } from '@heph/three-bridge';
import type { Studio } from '../studio';
import { clear, h } from '../dom';

export function mountViewportOverlay(root: HTMLElement, studio: Studio): void {
  const chip = h('div.vp-chip.mono');
  const frameBtn = h('button.btn.sm', { type: 'button', title: 'Frame all content (F)', onClick: () => studio.bridge.frameAll() }, 'Frame all');
  const hud = h('div.xr-hud');
  const notice = h('div.vp-notice');
  root.append(h('div.vp-tools', null, chip, frameBtn), notice, hud);

  const sim = studio.bridge.xrSimulator;

  function renderHud(): void {
    clear(hud);
    const mode = studio.bridge.getMode();
    const isXR = mode === 'vr' || mode === 'ar' || mode === 'mr';
    hud.style.display = isXR && !studio.bridge.getXRState().active ? 'flex' : 'none';
    root.classList.toggle('passthrough', mode === 'ar' || mode === 'mr');
    root.classList.toggle('mode-2d', mode === '2d');
    chip.textContent = `${mode.toUpperCase()} · ${studio.doc?.name ?? ''}`;
    clear(notice);
    if (mode === 'ar') notice.append(h('span', null, 'AR · simulated camera feed · virtual ground hidden'));
    if (mode === 'mr') notice.append(h('span', null, 'MR · passthrough · wireframe = scene-mesh occluder proxies'));
    if (!isXR) return;

    const active = sim.state.active;
    const dev = (d: SimDevice, label: string, key: string) =>
      h('button.seg-btn', { type: 'button', 'aria-pressed': String(active === d), title: `Key ${key}`, onClick: () => { sim.setActive(d); renderHud(); } }, label);
    const hold = (hand: 'left' | 'right', btn: 'trigger' | 'squeeze', label: string, key: string) => {
      const b = h('button.btn.sm', { type: 'button', title: `Hold (${key})` }, label);
      const set = (v: boolean) => { sim.setButton(hand, btn, v); b.classList.toggle('on', v); };
      b.addEventListener('pointerdown', (e) => { e.preventDefault(); set(true); });
      for (const ev of ['pointerup', 'pointerleave', 'pointercancel']) b.addEventListener(ev, () => set(false));
      return b;
    };
    const target: 'left' | 'right' = active === 'left' ? 'left' : 'right';
    hud.append(
      h('div.hud-title', null, 'XR simulator'),
      h('div.seg', null, dev('head', 'Head', '1'), dev('left', 'Left', '2'), dev('right', 'Right', '3')),
      h('div.hud-row', null, hold(target, 'trigger', `${target[0]!.toUpperCase()} Trigger`, 'Space'), hold(target, 'squeeze', `${target[0]!.toUpperCase()} Grip`, 'G'),
        h('button.btn.sm', { type: 'button', onClick: () => sim.resetAll() }, 'Reset pose')),
      h('div.hud-help', null, 'Click viewport, then WASD move · Q/E down/up · arrows look · Space trigger · G grip · R reset device'),
    );
  }

  studio.on('mode', renderHud);
  studio.on('scene', renderHud);
  sim.onChange = () => {
    // keep the active-device highlight in sync with keyboard 1/2/3
    const pressed = hud.querySelector('.seg [aria-pressed="true"]')?.textContent?.toLowerCase();
    if (pressed !== sim.state.active) renderHud();
  };
  studio.bridge.onXRSession(renderHud);
  window.addEventListener('keydown', (e) => {
    const t = e.target as HTMLElement | null;
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT')) return;
    if (e.key === 'f' && !e.ctrlKey && !e.metaKey && document.activeElement?.tagName !== 'CANVAS') studio.bridge.frameAll();
  });
  renderHud();
}
