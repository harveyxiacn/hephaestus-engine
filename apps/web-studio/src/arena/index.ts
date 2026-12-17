import './arena.css';
import { h } from '../dom';
import type { Studio } from '../studio';
import { Battle, costs, forms, maxHp, names, type Actor } from './battle';
import { battlefield } from './scene';

export function openArena(studio: Studio, exit: () => void) {
  const abort = new AbortController();
  const stage = battlefield(studio, abort.signal);
  let battle = new Battle();
  const host = studio.bridge.renderer.domElement.closest('.viewport')!;
  const hud = h('section.arena', { 'aria-label': '雨夜战斗演示' });
  const button = (label: string, fn: () => void, cls = '') =>
    h('button', { type: 'button', class: cls, onClick: fn }, label);
  const phase = h('div.phase'),
    order = h('div.order'),
    banner = h('div.banner', { 'aria-live': 'polite' });
  const status = h('div.vitals');
  const wheel = h('div.wheel', { 'aria-label': '属性切换' });
  const menu = h('div.skills');
  const result = h('div.outcome');
  function toggle() {
    if (battle.ready) wheel.hidden = !wheel.hidden;
  }
  function reset() {
    battle = new Battle();
    wheel.hidden = true;
    hud.querySelectorAll('.damage').forEach((el) => el.remove());
    sync();
  }
  const actions = ([0, 1, 2] as const).map((i) =>
    button(
      '',
      () => {
        if (wheel.hidden) battle.cast(i);
        sync();
      },
      'command',
    ),
  );
  const switcher = button('R　属性切换', toggle, 'switch');
  menu.append(...actions, switcher);
  wheel.hidden = true;
  wheel.append(button('关闭', toggle, 'hub'));
  forms.slice(1).forEach(([title, icon, color], i) => {
    const option = button(
      icon + ' ' + title,
      () => {
        battle.shift(i + 1);
        wheel.hidden = true;
        sync();
      },
      'option',
    );
    option.style.setProperty('--c', color);
    option.style.left = 50 + 39 * Math.sin((i * Math.PI) / 4) + '%';
    option.style.top = 50 - 39 * Math.cos((i * Math.PI) / 4) + '%';
    wheel.append(option);
  });
  function lock(id: 1 | 2) {
    if (battle.ready && battle.hp[id] && wheel.hidden) {
      battle.target = id;
      sync();
    }
  }
  const tags = ([1, 2] as const).map((id) => button('', () => lock(id), 'enemy'));
  const restart = button('↻　重置战斗', reset, 'restart');
  hud.append(phase, order, banner, status, menu, wheel, ...tags, restart, result);
  host.append(hud);
  document.body.classList.add('in-arena');
  function sync() {
    const b = battle,
      m = b.move;
    hud.style.setProperty('--element', b.element[2]);
    phase.replaceChildren(h('b', null, String(b.turn).padStart(2, '0')), m?.from ? '敌方回合' : '我方回合');
    const ids = ([0, 1, 2] as const).filter((i) => b.hp[i]);
    const first = ids.indexOf(m?.from ?? 0);
    order.replaceChildren(
      ...ids
        .slice(first)
        .concat(ids.slice(0, first))
        .map((i) => h('span', { title: names[i] }, h('b', null, i === 1 ? '蛛' : i === 2 ? '犬' : b.element[1]))),
    );
    banner.textContent = m?.label ?? '';
    result.replaceChildren(...(b.result && !m ? [h('strong', null, b.result), button('再战一次', reset)] : []));
    status.innerHTML = `<strong>${b.element[1]}</strong><div><b>${names[0]} · ${b.element[0]}</b>　Lv.32
      <div class="health">HP　${b.hp[0]} / 360　${b.shield ? '◈ ' + b.shield : ''}</div>
      <div class="meter"><i style="width:${b.hp[0]! / 3.6}%"></i></div>
      <div class="ap">AP ${Array.from({ length: 6 }, (_, i) => (i < b.ap ? '<i></i>' : '<i class="spent"></i>')).join('')}</div></div>`;
    tags.forEach((tag, i) => {
      tag.hidden = !b.hp[i + 1];
      tag.setAttribute('aria-pressed', String(b.target === i + 1));
      tag.innerHTML = `${names[i + 1]} <small>Lv.${30 + i}</small><div class="meter"><i style="width:${(100 * b.hp[i + 1]!) / maxHp[i + 1]!}%"></i></div>`;
    });
    actions.forEach((btn, i) => {
      btn.disabled = !b.ready || b.ap < costs[i]!;
      btn.innerHTML = `<kbd>${'XAY'[i]}</kbd>${b.element[i + 3]}<small>${costs[i]} AP</small>`;
    });
    switcher.disabled = !b.ready;
  }
  function float(id: Actor, value: string) {
    const p = stage.project(id);
    const mark = h('div.damage', null, value);
    mark.style.left = p.x + '%';
    mark.style.top = p.y + 10 + '%';
    mark.onanimationend = () => mark.remove();
    hud.append(mark);
  }
  hud.addEventListener('click', (e) => {
    if (e.target !== hud) return;
    if (!wheel.hidden) {
      toggle();
      return;
    }
    const id = stage.pick(e.clientX / hud.clientWidth, e.clientY / hud.clientHeight);
    if (id) lock(id);
  });
  window.addEventListener(
    'keydown',
    (e) => {
      if (e.metaKey || e.ctrlKey || e.altKey || e.repeat) return;
      const key = e.key.toLowerCase();
      if (key === 'escape') wheel.hidden ? exit() : toggle();
      else if (key === 'r') toggle();
      else if (!wheel.hidden && /^[1-8]$/.test(key)) {
        battle.shift(Number(key));
        wheel.hidden = true;
        sync();
      } else if (wheel.hidden && ['x', 'a', 'y'].includes(key)) actions['xay'.indexOf(key)]!.click();
      else return;
      e.preventDefault();
      e.stopImmediatePropagation();
    },
    { capture: true, signal: abort.signal },
  );
  sync();
  studio.bridge.viewportOverride = (t, dt) => {
    const m = battle.move;
    battle.update(dt, (id, value) => {
      float(id, value);
      sync();
    });
    if (m !== battle.move) sync();
    hud.classList.toggle('psychic', battle.move?.label === '精神强念');
    stage.render(t, battle);
    tags.forEach((tag, i) => {
      const p = stage.project(i === 0 ? 1 : 2);
      tag.style.left = p.x + '%';
      tag.style.top = p.y + '%';
    });
  };
  return () => {
    studio.bridge.viewportOverride = undefined;
    abort.abort();
    hud.remove();
    stage.dispose();
    document.body.classList.remove('in-arena');
  };
}
