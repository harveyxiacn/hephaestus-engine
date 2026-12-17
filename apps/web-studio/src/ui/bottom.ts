import type { Studio, LogEntry } from '../studio';
import { clear, h, shortHash } from '../dom';
import { runCommand } from './terminal';

export function mountBottom(root: HTMLElement, studio: Studio): void {
  // ── status strip ──
  const mk = (label: string, cls = '') => {
    const v = h('span.v.mono' + (cls ? '.' + cls : ''));
    return { v, el: h('div.stat', null, h('span.k', null, label), v) };
  };
  const rev = mk('Revision');
  const tick = mk('Tick');
  const digest = mk('Blake3', 'digest');
  const fps = mk('FPS');
  const calls = mk('Draw');
  const nodes = mk('Nodes');
  const mode = mk('Mode');
  const src = mk('Source');
  digest.el.title = 'Click to copy the full digest';
  digest.el.addEventListener('click', () => {
    const d = studio.adapter.status().digest;
    if (d) void navigator.clipboard?.writeText(d);
  });
  const strip = h('div.statusbar', null, rev.el, tick.el, digest.el, fps.el, calls.el, nodes.el, mode.el, src.el);

  function refreshStatus(): void {
    const s = studio.status;
    if (!s) return;
    rev.v.textContent = String(s.revision);
    tick.v.textContent = s.tick;
    digest.v.textContent = shortHash(s.digest);
    digest.el.dataset['full'] = s.digest;
    src.v.textContent = s.kind + (s.detail ? ` · ${s.detail}` : '') + (s.paused ? ' · paused' : '');
  }
  function refreshStats(): void {
    const st = studio.bridge.getStats();
    fps.v.textContent = st.fps.toFixed(0);
    calls.v.textContent = String(st.drawCalls);
    nodes.v.textContent = String(st.nodes);
    mode.v.textContent = studio.bridge.getMode().toUpperCase();
  }

  // ── tabs ──
  const eventsPane = h('div.log.mono', { role: 'log', 'aria-live': 'off' });
  const termOut = h('div.log.mono');
  const termIn = h('input.mono', { type: 'text', spellcheck: false, autocomplete: 'off', placeholder: 'help · step 60 · set PlayerKart components/rigidBody/mass 220 · mode vr', 'aria-label': 'Agent command' });
  const termPane = h('div.term', null, termOut, h('div.prompt', null, h('span.ps1.mono', null, 'heph›'), termIn));
  const tabEvents = h('button.tab', { type: 'button', role: 'tab' }, 'Events');
  const tabTerm = h('button.tab', { type: 'button', role: 'tab' }, 'Agent terminal');
  const evCount = h('span.count');
  tabEvents.append(evCount);

  function showTab(which: 'events' | 'term'): void {
    tabEvents.setAttribute('aria-selected', String(which === 'events'));
    tabTerm.setAttribute('aria-selected', String(which === 'term'));
    eventsPane.style.display = which === 'events' ? 'block' : 'none';
    termPane.style.display = which === 'term' ? 'flex' : 'none';
    if (which === 'term') termIn.focus();
  }
  tabEvents.addEventListener('click', () => showTab('events'));
  tabTerm.addEventListener('click', () => showTab('term'));

  const clearBtn = h('button.btn.sm', { type: 'button', onClick: () => { studio.log.length = 0; studio.bus.emit('log'); } }, 'Clear');
  root.append(
    strip,
    h('div.tabs', { role: 'tablist' }, tabEvents, tabTerm, h('div.spacer'), clearBtn),
    eventsPane,
    termPane,
  );

  // ── events log ──
  let renderedCount = 0;
  function lineFor(l: LogEntry): HTMLElement {
    return h('div.line.' + l.level, null,
      h('span.t', null, `t${l.tick}`),
      h('span.kind', null, l.kind),
      h('span.msg', null, l.message),
    );
  }
  function renderLog(): void {
    const stick = eventsPane.scrollTop + eventsPane.clientHeight >= eventsPane.scrollHeight - 24;
    if (studio.log.length < renderedCount) {
      clear(eventsPane);
      renderedCount = 0;
    }
    const events = studio.log;
    for (let i = renderedCount; i < events.length; i++) {
      const l = events[i];
      if (l) eventsPane.append(lineFor(l));
    }
    renderedCount = events.length;
    while (eventsPane.childElementCount > 500) eventsPane.firstElementChild?.remove();
    evCount.textContent = String(events.length);
    if (stick) eventsPane.scrollTop = eventsPane.scrollHeight;
  }

  // ── terminal ──
  const history: string[] = [];
  let hi = 0;
  const print = (text: string, cls: 'out' | 'err' | 'ok' | 'dim' = 'out') => {
    const pre = h('div.tline.' + cls);
    pre.textContent = text;
    termOut.append(pre);
    termOut.scrollTop = termOut.scrollHeight;
  };
  print('Heph agent terminal — type "help".', 'dim');
  termIn.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      const line = termIn.value;
      if (!line.trim()) return;
      history.push(line);
      hi = history.length;
      termIn.value = '';
      print(`heph› ${line}`, 'dim');
      studio.addLog('info', 'cmd', line);
      void runCommand(studio, line, { print });
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      hi = Math.max(0, hi - 1);
      termIn.value = history[hi] ?? '';
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      hi = Math.min(history.length, hi + 1);
      termIn.value = history[hi] ?? '';
    }
  });

  studio.on('log', renderLog);
  studio.on('status', refreshStatus);
  studio.on('mode', refreshStats);
  setInterval(refreshStats, 500);
  refreshStatus();
  refreshStats();
  renderLog();
  showTab('events');
}
