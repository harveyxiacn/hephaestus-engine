export const forms = [
  ['普通', '◆', '#ffbf66', '迅捷突袭', '破风爪', '守护'],
  ['水', '◈', '#45dcff', '水之波动', '水炮', '水流环'],
  ['火', '♨', '#ff663e', '火花', '烈焰冲击', '焰衣'],
  ['超能', '◎', '#d79aff', '念力', '精神强念', '光墙'],
  ['雷', 'ϟ', '#ffe346', '电弧', '落雷', '电磁场'],
  ['草', '♧', '#8df282', '飞叶', '荆棘穿刺', '汲取'],
  ['冰', '❄', '#afffff', '冰锥', '极寒风暴', '冰甲'],
  ['暗', '☾', '#988aff', '暗袭', '暗影爆破', '夜幕'],
  ['妖精', '✧', '#ff9ed6', '星尘', '月华闪耀', '祈愿'],
] as const;
export const names = ['元素灵兽', '锈甲蛛', '巡猎机犬'] as const;
export const maxHp = [360, 210, 180] as const;
export const costs = [0, 3, 2] as const;
export type Actor = 0 | 1 | 2;
export type Skill = 0 | 1 | 2;
export interface Move {
  from: Actor;
  to: Actor;
  label: string;
  kind: Skill | 'shift' | 'counter';
  elapsed: number;
  duration: number;
}
export class Battle {
  hp: number[] = [...maxHp];
  turn = 1;
  ap = 6;
  shield = 0;
  target: 1 | 2 = 1;
  form = 0;
  move?: Move;
  get element() {
    return forms[this.form]!;
  }
  get result() {
    return !this.hp[0] ? '战斗失败' : !this.hp[1] && !this.hp[2] ? '战斗胜利' : '';
  }
  get ready() {
    return !this.move && !this.result;
  }
  shift(index: number) {
    if (!this.ready || !forms[index] || index === this.form) return;
    this.form = index;
    this.move = { from: 0, to: 0, label: this.element[0] + '形态', kind: 'shift', elapsed: 0, duration: 0.85 };
  }
  cast(kind: Skill) {
    if (!this.ready || this.ap < costs[kind]) return;
    this.ap -= costs[kind];
    this.move = {
      from: 0,
      to: kind === 2 ? 0 : this.target,
      label: this.element[3 + kind]!,
      kind,
      elapsed: 0,
      duration: 1.65,
    };
  }
  update(dt: number, float: (id: Actor, value: string) => void) {
    const m = this.move;
    if (!m) return;
    const hit = m.duration * 0.52;
    const before = m.elapsed;
    m.elapsed += dt;
    if (before < hit && m.elapsed >= hit && m.kind !== 'shift') {
      if (m.kind === 2) {
        this.shield = 80;
        this.hp[0] = Math.min(maxHp[0], this.hp[0]! + 36);
        float(0, '护盾 +80');
      } else {
        let damage = m.from === 1 ? 34 : m.from === 2 ? 43 : m.kind === 0 ? 55 : 115;
        if (m.from) {
          const blocked = Math.min(this.shield, damage);
          this.shield -= blocked;
          damage -= blocked;
        }
        this.hp[m.to] = Math.max(0, this.hp[m.to]! - damage);
        float(m.to, damage ? '−' + damage : '格挡');
      }
    }
    if (m.elapsed < m.duration) return;
    this.move = undefined;
    if (this.result || m.kind === 'shift') return;
    if (!this.hp[this.target]) this.target = this.target === 1 ? 2 : 1;
    const next = ([1, 2] as const).find((i) => i > m.from && this.hp[i]);
    if (next) {
      this.move = {
        from: next,
        to: 0,
        kind: 'counter',
        label: next === 1 ? '钢爪突刺' : '巡猎扑击',
        duration: 1.18,
        elapsed: 0,
      };
    } else {
      this.turn++;
      this.ap = Math.min(6, this.ap + 1);
    }
  }
}
