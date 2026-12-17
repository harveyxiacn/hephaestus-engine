import './style.css';
import { h } from './dom';
import { Studio } from './studio';
import { mountTopbar } from './ui/topbar';
import { mountTree } from './ui/tree';
import { mountInspector } from './ui/inspector';
import { mountBottom } from './ui/bottom';
import { mountViewportOverlay } from './ui/viewport';
import { mountForge } from './ui/forge';

async function boot(): Promise<void> {
  const app = document.getElementById('app');
  if (!app) throw new Error('#app missing');

  const topbar = h('header.topbar');
  const left = h('aside.panel.left', { 'aria-label': 'Entity tree' });
  const canvasHost = h('div.vp-canvas');
  const center = h('main.viewport', { 'aria-label': 'Viewport' }, canvasHost);
  const right = h('aside.panel.right', { 'aria-label': 'Inspector' });
  const bottom = h('footer.bottom', { 'aria-label': 'Status and agent terminal' });
  app.append(topbar, left, center, right, bottom);

  const studio = new Studio(canvasHost);
  await studio.start();

  mountTopbar(topbar, studio);
  mountTree(left, studio);
  mountInspector(right, studio);
  mountBottom(bottom, studio);
  mountViewportOverlay(center, studio);
  mountForge(center, studio);

  studio.addLog('info', 'boot', 'Offline demo ready — deterministic LocalSim, no daemon required.');
  studio.addLog('info', 'boot', 'Tip: pick VR / AR / MR to use the desktop XR simulator; open the Agent terminal for commands.');

  // test / debug hook
  (window as unknown as { heph: Studio }).heph = studio;
  window.addEventListener('beforeunload', () => studio.dispose());
}

boot().catch((err: unknown) => {
  console.error(err);
  const app = document.getElementById('app');
  if (app) app.textContent = `Heph Studio failed to start: ${err instanceof Error ? err.message : String(err)}`;
});
