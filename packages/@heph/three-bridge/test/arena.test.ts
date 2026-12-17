import { describe, expect, it } from 'vitest';
import { Battle, forms } from '../../../../apps/web-studio/src/arena/battle';

function finish(b: Battle) {
  const events: string[] = [];
  for (let n = 0; n < 100 && b.move; n++) b.update(0.1, (id, text) => events.push(id + text));
  expect(b.move).toBeUndefined();
  return events;
}

describe('Arena turn order', () => {
  it('changes form without consuming a turn or accepting overlapping moves', () => {
    const b = new Battle();
    for (let index = 1; index < forms.length; index++) {
      b.shift(index);
      b.cast(1);
      expect(b.move?.kind).toBe('shift');
      expect(finish(b)).toEqual([]);
      expect(b.element).toBe(forms[index]);
    }
    expect([b.turn, b.ap]).toEqual([1, 6]);
  });
  it('applies each hit once, skips defeated enemies and ends on victory', () => {
    const b = new Battle();
    b.target = 2;
    b.cast(1);
    expect(finish(b)).toEqual(['2−115', '0−34', '0−43']);
    b.cast(1);
    expect(finish(b)).toEqual(['2−115', '0−34']);
    expect([b.ap, b.target, b.turn]).toEqual([2, 1, 3]);
    b.cast(1);
    expect(b.move).toBeUndefined();
    b.cast(0);
    finish(b);
    b.cast(1);
    finish(b);
    b.cast(0);
    expect(finish(b)).toEqual(['1−55']);
    expect(b.result).toBe('战斗胜利');
    expect(b.ready).toBe(false);
  });
  it('limits healing and depletes shields before HP', () => {
    const b = new Battle();
    b.cast(2);
    finish(b);
    expect([b.shield, b.hp[0], b.ap]).toEqual([3, 360, 5]);
    b.cast(0);
    finish(b);
    expect([b.shield, b.hp[0]]).toEqual([0, 286]);
  });
  it('stops the counter sequence on defeat', () => {
    const b = new Battle();
    b.hp[0] = 20;
    b.cast(0);
    expect(finish(b)).toEqual(['1−55', '0−34']);
    expect(b.result).toBe('战斗失败');
    b.shift(1);
    expect(b.form).toBe(0);
  });
});
