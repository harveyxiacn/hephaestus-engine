import type {
  CreatureArchetype,
  CreatureVisualGenome,
  ElementType,
  EvolutionRule,
  SpeciesDef,
} from './types.js';

const lv = (to: number, level: number): EvolutionRule => ({ to, method: 'level', level });
const stone = (
  to: number,
  item: 'fire-stone' | 'water-stone' | 'thunder-stone' | 'leaf-stone' | 'moon-stone',
): EvolutionRule => ({ to, method: 'stone', item });
const trade = (to: number): EvolutionRule => ({ to, method: 'trade', item: 'link-cable' });

type StatTuple = readonly [hp: number, atk: number, def: number, spAtk: number, spDef: number, spd: number];
type VisualOpts = Partial<Pick<CreatureVisualGenome, 'hasWings' | 'hasFlameTail' | 'hasShell' | 'hasHorn' | 'emissiveColor'>>;

function sp(
  id: number,
  nameZh: string,
  nameEn: string,
  types: readonly [ElementType] | readonly [ElementType, ElementType],
  s: StatTuple,
  catchRate: number,
  expYield: number,
  evolutions: readonly EvolutionRule[],
  learnset: readonly string[],
  archetype: CreatureArchetype,
  primaryColor: string,
  secondaryColor: string,
  accentColor: string,
  scale: number,
  opts?: VisualOpts,
): SpeciesDef {
  return {
    id,
    nameZh,
    nameEn,
    types,
    baseStats: { hp: s[0], atk: s[1], def: s[2], spAtk: s[3], spDef: s[4], spd: s[5] },
    catchRate,
    expYield,
    evolutions,
    learnset,
    visual: {
      archetype,
      primaryColor,
      secondaryColor,
      accentColor,
      scale,
      ...opts,
    },
  };
}

/**
 * Complete Generation 1 Kanto Pokedex (#001 Bulbasaur through #151 Mew).
 */
export const POKEDEX_151: readonly SpeciesDef[] = [
  // #001 - #009 Starters
  sp(1, '妙蛙种子', 'Bulbasaur', ['grass', 'poison'], [45, 49, 49, 65, 65, 45], 45, 64, [lv(2, 16)], ['tackle', 'growl', 'vine-whip', 'razor-leaf'], 'bulb', '#63B89E', '#3D8C52', '#D94B4B', 0.75),
  sp(2, '妙蛙草', 'Ivysaur', ['grass', 'poison'], [60, 62, 63, 80, 80, 60], 45, 141, [lv(3, 32)], ['tackle', 'vine-whip', 'razor-leaf', 'sleep-powder'], 'bulb', '#53A89C', '#347C4A', '#E85D88', 1.0),
  sp(3, '妙蛙花', 'Venusaur', ['grass', 'poison'], [80, 82, 83, 100, 100, 80], 45, 208, [], ['razor-leaf', 'solar-beam', 'sludge', 'sleep-powder'], 'bulb', '#49988E', '#2F7D49', '#E6537E', 1.55),

  sp(4, '小火龙', 'Charmander', ['fire'], [39, 52, 43, 60, 50, 65], 45, 65, [lv(5, 16)], ['scratch', 'growl', 'ember', 'slash'], 'biped', '#F07832', '#F7D286', '#FF4500', 0.72, { hasFlameTail: true, emissiveColor: '#FF6A1A' }),
  sp(5, '火恐龙', 'Charmeleon', ['fire'], [58, 64, 58, 80, 65, 80], 45, 142, [lv(6, 36)], ['scratch', 'ember', 'slash', 'flamethrower'], 'biped', '#D93B2B', '#F4C57A', '#FF5500', 1.05, { hasFlameTail: true, hasHorn: true, emissiveColor: '#FF5500' }),
  sp(6, '喷火龙', 'Charizard', ['fire', 'flying'], [78, 84, 78, 109, 85, 100], 45, 209, [], ['flamethrower', 'fire-blast', 'wing-attack', 'slash'], 'biped', '#EB6A25', '#F6D07C', '#1D7C73', 1.65, { hasWings: true, hasFlameTail: true, hasHorn: true, emissiveColor: '#FF6A00' }),

  sp(7, '杰尼龟', 'Squirtle', ['water'], [44, 48, 65, 50, 64, 43], 45, 66, [lv(8, 16)], ['tackle', 'tail-whip', 'water-gun', 'bubble-beam'], 'biped', '#5CB3E0', '#A85D32', '#F5DFA4', 0.7, { hasShell: true }),
  sp(8, '卡咪龟', 'Wartortle', ['water'], [59, 63, 80, 65, 80, 58], 45, 143, [lv(9, 36)], ['tackle', 'water-gun', 'bubble-beam', 'surf'], 'biped', '#4D8FD6', '#9C522B', '#DCE9F7', 1.02, { hasShell: true }),
  sp(9, '水箭龟', 'Blastoise', ['water'], [79, 83, 100, 85, 105, 78], 45, 210, [], ['bubble-beam', 'surf', 'hydro-pump', 'body-slam'], 'biped', '#3A74B8', '#8B4D29', '#C0C8D4', 1.55, { hasShell: true }),

  // #010 - #024 Early Route Bugs, Birds & Rodents
  sp(10, '绿毛虫', 'Caterpie', ['bug'], [45, 30, 35, 20, 20, 45], 255, 53, [lv(11, 7)], ['tackle', 'string-shot', 'quick-attack'], 'insect', '#68B844', '#E8E3A0', '#E04B4B', 0.45),
  sp(11, '铁甲蛹', 'Metapod', ['bug'], [50, 20, 55, 25, 25, 30], 120, 72, [lv(12, 10)], ['tackle', 'string-shot', 'pound'], 'insect', '#5EA83A', '#3E7A26', '#D4E89E', 0.65, { hasShell: true }),
  sp(12, '巴大蝶', 'Butterfree', ['bug', 'flying'], [60, 45, 50, 90, 80, 70], 45, 160, [], ['gust', 'confusion', 'sleep-powder', 'psychic'], 'insect', '#5D4B8C', '#F2F4F8', '#D94350', 1.0, { hasWings: true }),

  sp(13, '独角虫', 'Weedle', ['bug', 'poison'], [40, 35, 30, 20, 20, 50], 255, 52, [lv(14, 7)], ['poison-sting', 'string-shot', 'tackle'], 'insect', '#C98A42', '#E8B878', '#E06868', 0.45, { hasHorn: true }),
  sp(14, '铁壳蛹', 'Kakuna', ['bug', 'poison'], [45, 25, 50, 25, 25, 35], 120, 71, [lv(15, 10)], ['poison-sting', 'string-shot', 'tackle'], 'insect', '#D9B142', '#9C7B24', '#2C2C2C', 0.65, { hasShell: true }),
  sp(15, '大针蜂', 'Beedrill', ['bug', 'poison'], [65, 90, 40, 45, 80, 75], 45, 159, [], ['poison-sting', 'pin-missile', 'sludge', 'quick-attack'], 'insect', '#E6B830', '#2B2B2B', '#D93B3B', 1.05, { hasWings: true, hasHorn: true }),

  sp(16, '波波', 'Pidgey', ['normal', 'flying'], [40, 45, 40, 35, 35, 56], 255, 55, [lv(17, 18)], ['tackle', 'gust', 'quick-attack', 'wing-attack'], 'avian', '#B5895A', '#F2E5C6', '#D49A6A', 0.5, { hasWings: true }),
  sp(17, '比比鸟', 'Pidgeotto', ['normal', 'flying'], [63, 60, 55, 50, 50, 71], 120, 113, [lv(18, 36)], ['gust', 'quick-attack', 'wing-attack', 'fly'], 'avian', '#A6784C', '#F2E4C2', '#E05A5A', 1.0, { hasWings: true }),
  sp(18, '大比鸟', 'Pidgeot', ['normal', 'flying'], [83, 80, 75, 70, 70, 101], 45, 172, [], ['quick-attack', 'wing-attack', 'fly', 'hyper-beam'], 'avian', '#9E6E42', '#F5E8C8', '#E64B50', 1.4, { hasWings: true }),

  sp(19, '小拉达', 'Rattata', ['normal'], [30, 56, 35, 25, 35, 72], 255, 57, [lv(20, 20)], ['tackle', 'tail-whip', 'quick-attack', 'body-slam'], 'quadruped', '#8D5BA8', '#F2E8D0', '#D44B6A', 0.48),
  sp(20, '拉达', 'Raticate', ['normal'], [55, 81, 60, 50, 70, 97], 127, 116, [], ['quick-attack', 'slash', 'body-slam', 'hyper-beam'], 'quadruped', '#B8844A', '#F0E2C0', '#8C5E2E', 0.85),

  sp(21, '烈雀', 'Spearow', ['normal', 'flying'], [40, 60, 30, 31, 31, 70], 255, 58, [lv(22, 20)], ['tackle', 'growl', 'gust', 'wing-attack'], 'avian', '#9C5E3E', '#D95B5B', '#F0D8B8', 0.5, { hasWings: true }),
  sp(22, '大嘴雀', 'Fearow', ['normal', 'flying'], [65, 90, 65, 61, 61, 100], 90, 162, [], ['quick-attack', 'wing-attack', 'fly', 'slash'], 'avian', '#8C5234', '#E8D6B4', '#D94343', 1.25, { hasWings: true }),

  sp(23, '阿柏蛇', 'Ekans', ['poison'], [35, 60, 44, 40, 54, 55], 255, 62, [lv(24, 22)], ['poison-sting', 'tackle', 'sludge', 'toxic'], 'serpentine', '#8A4E9E', '#E8C84A', '#5E2E70', 0.85),
  sp(24, '阿柏怪', 'Arbok', ['poison'], [60, 95, 69, 65, 79, 80], 90, 147, [], ['poison-sting', 'sludge', 'toxic', 'body-slam'], 'serpentine', '#7B4291', '#E8C244', '#D93B4B', 1.45),

  // #025 - #042 Pikachu, Sandshrew, Nidorans, Clefairy, Vulpix, Jigglypuff, Zubat
  sp(25, '皮卡丘', 'Pikachu', ['electric'], [35, 55, 40, 50, 50, 90], 190, 82, [stone(26, 'thunder-stone')], ['thunder-shock', 'quick-attack', 'thunder-wave', 'thunderbolt'], 'quadruped', '#F5D033', '#8C5828', '#E63B3B', 0.6, { emissiveColor: '#FFE047' }),
  sp(26, '雷丘', 'Raichu', ['electric'], [60, 90, 55, 90, 80, 110], 75, 122, [], ['quick-attack', 'thunder-wave', 'thunderbolt', 'thunder'], 'biped', '#E89B35', '#F7E59E', '#7A461C', 0.9, { emissiveColor: '#FFD633' }),

  sp(27, '穿山鼠', 'Sandshrew', ['ground'], [50, 75, 85, 20, 30, 40], 255, 93, [lv(28, 22)], ['scratch', 'slash', 'dig', 'earthquake'], 'biped', '#DEC268', '#F5EAD0', '#8C6B32', 0.65),
  sp(28, '穿山王', 'Sandslash', ['ground'], [75, 100, 110, 45, 55, 65], 90, 163, [], ['scratch', 'slash', 'dig', 'earthquake'], 'biped', '#D9B652', '#A66A38', '#F2E8D0', 1.0),

  sp(29, '尼多兰', 'Nidoran♀', ['poison'], [55, 47, 52, 40, 40, 41], 235, 59, [lv(30, 16)], ['scratch', 'growl', 'poison-sting', 'sludge'], 'quadruped', '#99B8D9', '#6B8EB8', '#D96B88', 0.55),
  sp(30, '尼多娜', 'Nidorina', ['poison'], [70, 62, 67, 55, 55, 56], 120, 117, [stone(31, 'moon-stone')], ['scratch', 'poison-sting', 'sludge', 'body-slam'], 'quadruped', '#6EA4CC', '#46749E', '#E8D8C0', 0.85),
  sp(31, '尼多后', 'Nidoqueen', ['poison', 'ground'], [90, 92, 87, 75, 85, 76], 45, 194, [], ['sludge', 'body-slam', 'earthquake', 'ice-beam'], 'biped', '#4D8AC2', '#E8D8A8', '#2E5B88', 1.35, { hasHorn: true }),

  sp(32, '尼多朗', 'Nidoran♂', ['poison'], [46, 57, 40, 40, 40, 50], 235, 60, [lv(33, 16)], ['tackle', 'poison-sting', 'quick-attack', 'sludge'], 'quadruped', '#A864B8', '#7B3E8C', '#62B89A', 0.58, { hasHorn: true }),
  sp(33, '尼多力诺', 'Nidorino', ['poison'], [61, 72, 57, 55, 55, 65], 120, 118, [stone(34, 'moon-stone')], ['poison-sting', 'sludge', 'body-slam', 'dig'], 'quadruped', '#9A52AD', '#6C3280', '#D94E6A', 0.9, { hasHorn: true }),
  sp(34, '尼多王', 'Nidoking', ['poison', 'ground'], [81, 102, 77, 85, 75, 85], 45, 195, [], ['sludge', 'earthquake', 'rock-slide', 'thunderbolt'], 'biped', '#8A429E', '#E0D6C8', '#52B090', 1.45, { hasHorn: true }),

  sp(35, '皮皮', 'Clefairy', ['normal'], [70, 45, 48, 60, 65, 35], 150, 68, [stone(36, 'moon-stone')], ['pound', 'sing', 'body-slam', 'psychic'], 'biped', '#F5B8C8', '#E08DA6', '#7A4B3A', 0.65, { hasWings: true }),
  sp(36, '皮可西', 'Clefable', ['normal'], [95, 70, 73, 95, 90, 60], 25, 129, [], ['pound', 'sing', 'body-slam', 'ice-beam'], 'biped', '#F2A8BE', '#D67B98', '#6B3E2E', 1.15, { hasWings: true }),

  sp(37, '六尾', 'Vulpix', ['fire'], [38, 41, 40, 50, 65, 65], 190, 63, [stone(38, 'fire-stone')], ['ember', 'tail-whip', 'quick-attack', 'flamethrower'], 'quadruped', '#C95A38', '#E68B45', '#F2C98A', 0.65),
  sp(38, '九尾', 'Ninetales', ['fire'], [73, 76, 75, 81, 100, 100], 75, 178, [], ['quick-attack', 'flamethrower', 'fire-blast', 'psychic'], 'quadruped', '#F2E3B6', '#E89B45', '#D93B3B', 1.15, { emissiveColor: '#FFAA44' }),

  sp(39, '胖丁', 'Jigglypuff', ['normal'], [115, 45, 20, 45, 25, 20], 170, 76, [stone(40, 'moon-stone')], ['pound', 'sing', 'body-slam', 'hyper-beam'], 'floating', '#F7B5CC', '#FCE2EB', '#4AB8A8', 0.58),
  sp(40, '胖可丁', 'Wigglytuff', ['normal'], [140, 70, 45, 85, 50, 45], 50, 109, [], ['pound', 'sing', 'body-slam', 'hyper-beam'], 'biped', '#F2A4C0', '#FAF0F4', '#4AB8A8', 0.95),

  sp(41, '超音蝠', 'Zubat', ['poison', 'flying'], [40, 45, 35, 30, 40, 55], 255, 54, [lv(42, 22)], ['poison-sting', 'wing-attack', 'gust', 'sludge'], 'avian', '#5278B8', '#9C5EB8', '#3B568A', 0.6, { hasWings: true }),
  sp(42, '大嘴蝠', 'Golbat', ['poison', 'flying'], [75, 80, 70, 65, 75, 90], 90, 171, [], ['wing-attack', 'sludge', 'toxic', 'hyper-beam'], 'avian', '#4A6FB0', '#8E50A8', '#D94B6A', 1.25, { hasWings: true }),

  // #043 - #062 Oddish, Paras, Venonat, Diglett, Meowth, Psyduck, Mankey, Growlithe, Poliwag
  sp(43, '走路草', 'Oddish', ['grass', 'poison'], [45, 50, 55, 75, 65, 30], 255, 78, [lv(44, 21)], ['vine-whip', 'sleep-powder', 'sludge', 'razor-leaf'], 'bulb', '#3E5B8C', '#4EA84A', '#D93B3B', 0.5),
  sp(44, '臭臭花', 'Gloom', ['grass', 'poison'], [60, 65, 70, 85, 75, 40], 120, 132, [stone(45, 'leaf-stone')], ['razor-leaf', 'sleep-powder', 'sludge', 'solar-beam'], 'bulb', '#466494', '#B8523B', '#E8C84A', 0.78),
  sp(45, '霸王花', 'Vileplume', ['grass', 'poison'], [75, 80, 85, 110, 90, 50], 45, 184, [], ['razor-leaf', 'solar-beam', 'sludge', 'sleep-powder'], 'bulb', '#425E8C', '#D93B4B', '#F5E8C0', 1.15),

  sp(46, '派拉斯', 'Paras', ['bug', 'grass'], [35, 70, 55, 45, 55, 25], 190, 70, [lv(47, 24)], ['scratch', 'sleep-powder', 'slash', 'razor-leaf'], 'insect', '#E07838', '#D94332', '#F2D052', 0.5),
  sp(47, '派拉斯特', 'Parasect', ['bug', 'grass'], [60, 95, 80, 60, 80, 30], 75, 128, [], ['slash', 'sleep-powder', 'razor-leaf', 'solar-beam'], 'insect', '#D96A2E', '#CC3628', '#F2D668', 0.95, { hasShell: true }),

  sp(48, '毛球', 'Venonat', ['bug', 'poison'], [60, 55, 50, 40, 55, 45], 190, 75, [lv(49, 31)], ['tackle', 'confusion', 'sleep-powder', 'sludge'], 'insect', '#5E4278', '#D93B4B', '#88A8E0', 0.75),
  sp(49, '摩鲁蛾', 'Venomoth', ['bug', 'poison'], [70, 65, 60, 90, 75, 90], 75, 138, [], ['confusion', 'psychic', 'sleep-powder', 'sludge'], 'insect', '#9E82B8', '#D4C2E8', '#E05268', 1.2, { hasWings: true }),

  sp(50, '地鼠', 'Diglett', ['ground'], [10, 55, 25, 35, 45, 95], 255, 81, [lv(51, 26)], ['scratch', 'growl', 'dig', 'slash'], 'bulb', '#8C5B3A', '#6E462C', '#E8788A', 0.4),
  sp(51, '三地鼠', 'Dugtrio', ['ground'], [35, 100, 50, 50, 70, 120], 50, 153, [], ['scratch', 'slash', 'dig', 'earthquake'], 'bulb', '#855536', '#694128', '#E8788A', 0.78),

  sp(52, '喵喵', 'Meowth', ['normal'], [40, 45, 35, 40, 40, 90], 255, 69, [lv(53, 28)], ['scratch', 'growl', 'quick-attack', 'slash'], 'quadruped', '#F2E5C4', '#8C6842', '#F2C94C', 0.55),
  sp(53, '猫老大', 'Persian', ['normal'], [65, 70, 60, 65, 65, 115], 90, 148, [], ['quick-attack', 'slash', 'body-slam', 'hyper-beam'], 'quadruped', '#F0DFB4', '#D9C28E', '#E03B4B', 1.0),

  sp(54, '可达鸭', 'Psyduck', ['water'], [50, 52, 48, 65, 50, 55], 190, 80, [lv(55, 33)], ['scratch', 'water-gun', 'confusion', 'bubble-beam'], 'biped', '#F2C94C', '#F7E8B2', '#424242', 0.75),
  sp(55, '哥达鸭', 'Golduck', ['water'], [80, 82, 78, 95, 80, 85], 75, 174, [], ['surf', 'hydro-pump', 'psychic', 'ice-beam'], 'biped', '#3E82C2', '#F0E2B4', '#D93B4B', 1.35),

  sp(56, '猴怪', 'Mankey', ['fighting'], [40, 80, 35, 35, 45, 70], 190, 74, [lv(57, 28)], ['scratch', 'karate-chop', 'submission', 'slash'], 'biped', '#E8D8B8', '#8C5E3E', '#E89B9B', 0.6),
  sp(57, '火爆猴', 'Primeape', ['fighting'], [65, 105, 60, 60, 70, 95], 75, 149, [], ['karate-chop', 'submission', 'high-jump-kick', 'rock-slide'], 'biped', '#E6D4B0', '#7D4E32', '#4A4A4A', 1.0),

  sp(58, '卡蒂狗', 'Growlithe', ['fire'], [55, 70, 45, 70, 50, 60], 190, 91, [stone(59, 'fire-stone')], ['ember', 'quick-attack', 'flamethrower', 'body-slam'], 'quadruped', '#E66A2E', '#F5E4B8', '#2E2E2E', 0.72),
  sp(59, '风速狗', 'Arcanine', ['fire'], [90, 110, 80, 100, 80, 95], 75, 213, [], ['quick-attack', 'flamethrower', 'fire-blast', 'body-slam'], 'quadruped', '#E06226', '#F7E8BE', '#262626', 1.55),

  sp(60, '蚊香蝌蚪', 'Poliwag', ['water'], [40, 50, 40, 40, 40, 90], 255, 77, [lv(61, 25)], ['water-gun', 'bubble-beam', 'hypnosis', 'body-slam'], 'aquatic', '#4D82C9', '#F2F4F8', '#E88B9A', 0.55),
  sp(61, '蚊香君', 'Poliwhirl', ['water'], [65, 65, 65, 50, 50, 90], 120, 131, [stone(62, 'water-stone')], ['bubble-beam', 'surf', 'hypnosis', 'body-slam'], 'biped', '#4678C0', '#F5F7FA', '#2C2C2C', 0.95),
  sp(62, '蚊香泳士', 'Poliwrath', ['water', 'fighting'], [90, 95, 95, 70, 90, 70], 45, 185, [], ['surf', 'hydro-pump', 'submission', 'ice-beam'], 'biped', '#3E6EB8', '#F2F5FA', '#262626', 1.25),

  // #063 - #078 Abra, Machop, Bellsprout, Tentacool, Geodude, Ponyta
  sp(63, '凯西', 'Abra', ['psychic'], [25, 20, 15, 105, 55, 90], 200, 73, [lv(64, 16)], ['confusion', 'hypnosis', 'psychic'], 'biped', '#F0C842', '#7A5838', '#D9A826', 0.72, { emissiveColor: '#FFE066' }),
  sp(64, '勇基拉', 'Kadabra', ['psychic'], [40, 35, 30, 120, 70, 105], 100, 145, [trade(65)], ['confusion', 'psychic', 'hypnosis', 'thunder-wave'], 'biped', '#EBBF38', '#755232', '#D93B4B', 1.15, { emissiveColor: '#FFD64D' }),
  sp(65, '胡地', 'Alakazam', ['psychic'], [55, 50, 45, 135, 95, 120], 50, 186, [], ['confusion', 'psychic', 'thunder-wave', 'hyper-beam'], 'biped', '#E8BA30', '#704E2E', '#C8D0DC', 1.35, { emissiveColor: '#FFE066' }),

  sp(66, '腕力', 'Machop', ['fighting'], [70, 80, 50, 35, 35, 35], 180, 88, [lv(67, 28)], ['karate-chop', 'tackle', 'submission', 'rock-throw'], 'biped', '#7E98A8', '#D4C268', '#C94B4B', 0.78),
  sp(67, '豪力', 'Machoke', ['fighting'], [80, 100, 70, 50, 60, 45], 90, 146, [trade(68)], ['karate-chop', 'submission', 'earthquake', 'rock-slide'], 'biped', '#768EB8', '#D9434B', '#F0C842', 1.3),
  sp(68, '怪力', 'Machamp', ['fighting'], [90, 130, 80, 65, 85, 55], 45, 193, [], ['karate-chop', 'submission', 'earthquake', 'rock-slide'], 'biped', '#6D88AD', '#2E2E2E', '#F0C842', 1.5),

  sp(69, '喇叭芽', 'Bellsprout', ['grass', 'poison'], [50, 75, 35, 70, 30, 40], 255, 84, [lv(70, 21)], ['vine-whip', 'sleep-powder', 'razor-leaf', 'sludge'], 'bulb', '#E8D252', '#5EA846', '#D95B6A', 0.65),
  sp(70, '口呆花', 'Weepinbell', ['grass', 'poison'], [65, 90, 50, 85, 45, 55], 120, 151, [stone(71, 'leaf-stone')], ['razor-leaf', 'sleep-powder', 'sludge', 'solar-beam'], 'bulb', '#E2C844', '#529E3C', '#D95262', 0.92),
  sp(71, '大食花', 'Victreebel', ['grass', 'poison'], [80, 105, 65, 100, 70, 70], 45, 191, [], ['razor-leaf', 'solar-beam', 'sludge', 'sleep-powder'], 'bulb', '#DCC03C', '#469434', '#C94456', 1.35),

  sp(72, '玛瑙水母', 'Tentacool', ['water', 'poison'], [40, 40, 35, 50, 100, 70], 190, 105, [lv(73, 30)], ['poison-sting', 'water-gun', 'bubble-beam', 'sludge'], 'aquatic', '#5BA8D9', '#D93B4B', '#8CA0C4', 0.8),
  sp(73, '毒刺水母', 'Tentacruel', ['water', 'poison'], [80, 70, 65, 80, 120, 100], 60, 205, [], ['surf', 'hydro-pump', 'sludge', 'ice-beam'], 'aquatic', '#4D96C9', '#D93646', '#7A8EB8', 1.4),

  sp(74, '小拳石', 'Geodude', ['rock', 'ground'], [40, 80, 100, 30, 30, 20], 255, 86, [lv(75, 25)], ['tackle', 'rock-throw', 'dig', 'earthquake'], 'floating', '#9E9484', '#7A7164', '#524B42', 0.55),
  sp(75, '隆隆石', 'Graveler', ['rock', 'ground'], [55, 95, 115, 45, 45, 35], 120, 134, [trade(76)], ['rock-throw', 'rock-slide', 'dig', 'earthquake'], 'biped', '#948A7A', '#70685A', '#4A443C', 0.95),
  sp(76, '隆隆岩', 'Golem', ['rock', 'ground'], [80, 120, 130, 55, 65, 45], 45, 177, [], ['rock-slide', 'earthquake', 'body-slam', 'hyper-beam'], 'biped', '#8A8070', '#6B6254', '#A68E68', 1.35, { hasShell: true }),

  sp(77, '小火马', 'Ponyta', ['fire'], [50, 85, 55, 65, 65, 90], 190, 152, [lv(78, 40)], ['ember', 'quick-attack', 'flamethrower', 'body-slam'], 'quadruped', '#F5EAD4', '#F06A28', '#FFAA22', 0.95, { hasFlameTail: true, emissiveColor: '#FF6600' }),
  sp(78, '烈焰马', 'Rapidash', ['fire'], [65, 100, 70, 80, 80, 105], 60, 192, [], ['quick-attack', 'flamethrower', 'fire-blast', 'body-slam'], 'quadruped', '#F2E5CA', '#E85D22', '#FF991A', 1.45, { hasFlameTail: true, hasHorn: true, emissiveColor: '#FF5500' }),

  // #079 - #099 Slowpoke, Magnemite, Farfetch'd, Doduo, Seel, Grimer, Shellder, Gastly, Onix, Drowzee, Krabby
  sp(79, '呆呆兽', 'Slowpoke', ['water', 'psychic'], [90, 65, 65, 40, 40, 15], 190, 99, [lv(80, 37)], ['water-gun', 'confusion', 'surf', 'psychic'], 'quadruped', '#EB94A8', '#F2D8C8', '#FAF2F4', 0.95),
  sp(80, '呆壳兽', 'Slowbro', ['water', 'psychic'], [95, 75, 110, 100, 80, 30], 75, 164, [], ['surf', 'psychic', 'ice-beam', 'body-slam'], 'biped', '#E68BA0', '#A89E94', '#F2DCC8', 1.35, { hasShell: true }),

  sp(81, '小磁怪', 'Magnemite', ['electric'], [25, 35, 70, 95, 55, 45], 190, 89, [lv(82, 30)], ['thunder-shock', 'thunder-wave', 'thunderbolt', 'tackle'], 'floating', '#B8C4CC', '#D93B3B', '#3B7AD9', 0.5, { emissiveColor: '#66CCFF' }),
  sp(82, '三合一磁怪', 'Magneton', ['electric'], [50, 60, 95, 120, 70, 70], 60, 161, [], ['thunder-wave', 'thunderbolt', 'thunder', 'hyper-beam'], 'floating', '#AEB8C2', '#D93B3B', '#3B7AD9', 0.95, { emissiveColor: '#66CCFF' }),

  sp(83, '大葱鸭', "Farfetch'd", ['normal', 'flying'], [52, 90, 55, 58, 62, 60], 45, 94, [], ['quick-attack', 'slash', 'wing-attack', 'fly'], 'avian', '#A67A52', '#F2EAD8', '#5EA846', 0.78, { hasWings: true }),

  sp(84, '嘟嘟', 'Doduo', ['normal', 'flying'], [35, 85, 45, 35, 35, 75], 190, 96, [lv(85, 31)], ['quick-attack', 'wing-attack', 'body-slam', 'fly'], 'avian', '#B88454', '#E8D2A8', '#3B322C', 1.05),
  sp(85, '嘟嘟利', 'Dodrio', ['normal', 'flying'], [60, 110, 70, 60, 60, 110], 45, 158, [], ['quick-attack', 'wing-attack', 'fly', 'hyper-beam'], 'avian', '#AD7848', '#2E2622', '#E8C89E', 1.4),

  sp(86, '小海狮', 'Seel', ['water'], [65, 45, 55, 45, 70, 45], 190, 100, [lv(87, 34)], ['water-gun', 'ice-beam', 'surf', 'body-slam'], 'aquatic', '#E8EEF2', '#C2D4E0', '#F0B8B8', 0.9, { hasHorn: true }),
  sp(87, '白海狮', 'Dewgong', ['water', 'ice'], [90, 70, 80, 70, 95, 70], 75, 176, [], ['surf', 'ice-beam', 'blizzard', 'body-slam'], 'aquatic', '#F2F6FA', '#D0E2EE', '#8CC8E8', 1.35, { hasHorn: true }),

  sp(88, '臭泥', 'Grimer', ['poison'], [80, 80, 50, 40, 50, 25], 190, 90, [lv(89, 38)], ['pound', 'sludge', 'toxic', 'body-slam'], 'bulb', '#8A569E', '#623675', '#C298D4', 0.8),
  sp(89, '臭臭泥', 'Muk', ['poison'], [105, 105, 75, 65, 100, 50], 75, 157, [], ['sludge', 'toxic', 'body-slam', 'hyper-beam'], 'bulb', '#7B4891', '#542C66', '#B888CC', 1.25),

  sp(90, '大舌贝', 'Shellder', ['water'], [30, 65, 100, 45, 25, 40], 190, 97, [stone(91, 'water-stone')], ['tackle', 'water-gun', 'ice-beam', 'bubble-beam'], 'aquatic', '#7D5BA6', '#2B2B36', '#E8788A', 0.55, { hasShell: true }),
  sp(91, '刺甲贝', 'Cloyster', ['water', 'ice'], [50, 95, 180, 85, 45, 70], 60, 203, [], ['surf', 'ice-beam', 'blizzard', 'hyper-beam'], 'aquatic', '#6B529E', '#363646', '#D4CBE8', 1.25, { hasShell: true, hasHorn: true }),

  sp(92, '鬼斯', 'Gastly', ['ghost', 'poison'], [30, 35, 30, 100, 35, 80], 190, 95, [lv(93, 25)], ['hypnosis', 'night-shade', 'sludge', 'psychic'], 'floating', '#382C4A', '#7A489E', '#F2F2F2', 0.8, { emissiveColor: '#9955DD' }),
  sp(93, '鬼斯通', 'Haunter', ['ghost', 'poison'], [45, 50, 45, 115, 55, 95], 90, 126, [trade(94)], ['hypnosis', 'night-shade', 'sludge', 'psychic'], 'floating', '#5E4288', '#8C52A8', '#E04B6A', 1.15, { emissiveColor: '#A855EE' }),
  sp(94, '耿鬼', 'Gengar', ['ghost', 'poison'], [60, 65, 60, 130, 75, 110], 45, 190, [], ['hypnosis', 'night-shade', 'psychic', 'thunderbolt'], 'biped', '#4D3B78', '#342654', '#E63B4B', 1.3, { emissiveColor: '#CC3355' }),

  sp(95, '大岩蛇', 'Onix', ['rock', 'ground'], [35, 45, 160, 30, 45, 70], 45, 108, [], ['rock-throw', 'rock-slide', 'dig', 'earthquake'], 'serpentine', '#8E8880', '#6B6660', '#B8B2A8', 2.0, { hasHorn: true }),

  sp(96, '催眠貘', 'Drowzee', ['psychic'], [60, 48, 45, 43, 90, 42], 190, 102, [lv(97, 26)], ['pound', 'hypnosis', 'confusion', 'psychic'], 'biped', '#E8C84A', '#754C2E', '#F2E09E', 0.85),
  sp(97, '引梦貘人', 'Hypno', ['psychic'], [85, 73, 70, 73, 115, 67], 75, 165, [], ['hypnosis', 'confusion', 'psychic', 'body-slam'], 'biped', '#E2BE3C', '#F2F0E8', '#C8C8D0', 1.3),

  sp(98, '大钳蟹', 'Krabby', ['water'], [30, 105, 90, 25, 25, 50], 225, 115, [lv(99, 28)], ['water-gun', 'bubble-beam', 'slash', 'surf'], 'insect', '#E05A38', '#F2E2C4', '#C43E22', 0.58, { hasShell: true }),
  sp(99, '巨钳蟹', 'Kingler', ['water'], [55, 130, 115, 50, 50, 75], 60, 206, [], ['bubble-beam', 'surf', 'slash', 'hyper-beam'], 'insect', '#D94E2C', '#F2DFBC', '#B5341A', 1.15, { hasShell: true }),

  // #100 - #128 Voltorb through Tauros
  sp(100, '霹雳电球', 'Voltorb', ['electric'], [40, 30, 50, 55, 55, 100], 190, 103, [lv(101, 30)], ['tackle', 'thunder-shock', 'thunder-wave', 'thunderbolt'], 'floating', '#E03B3B', '#F5F5F5', '#2E2E2E', 0.55, { emissiveColor: '#FFEE55' }),
  sp(101, '顽皮雷弹', 'Electrode', ['electric'], [60, 50, 70, 80, 80, 150], 60, 150, [], ['thunder-wave', 'thunderbolt', 'thunder', 'hyper-beam'], 'floating', '#F5F5F5', '#E03B3B', '#2E2E2E', 0.95, { emissiveColor: '#FFEE55' }),

  sp(102, '蛋蛋', 'Exeggcute', ['grass', 'psychic'], [60, 40, 80, 60, 45, 40], 90, 98, [stone(103, 'leaf-stone')], ['confusion', 'sleep-powder', 'razor-leaf', 'psychic'], 'bulb', '#F2C2B8', '#E8D882', '#62A84A', 0.65),
  sp(103, '椰蛋树', 'Exeggutor', ['grass', 'psychic'], [95, 95, 85, 125, 75, 55], 45, 212, [], ['solar-beam', 'psychic', 'sleep-powder', 'hyper-beam'], 'bulb', '#C8A878', '#4EA846', '#F2E2B8', 1.6),

  sp(104, '卡拉卡拉', 'Cubone', ['ground'], [50, 50, 95, 40, 50, 35], 190, 87, [lv(105, 28)], ['tackle', 'dig', 'earthquake', 'rock-slide'], 'biped', '#A87C52', '#F2EFE8', '#6B4E34', 0.6),
  sp(105, '嘎啦嘎啦', 'Marowak', ['ground'], [60, 80, 110, 50, 80, 45], 75, 124, [], ['dig', 'earthquake', 'rock-slide', 'body-slam'], 'biped', '#9E7248', '#F2EFE8', '#63462C', 0.95),

  sp(106, '飞腿郎', 'Hitmonlee', ['fighting'], [50, 120, 53, 35, 110, 87], 45, 139, [], ['karate-chop', 'submission', 'high-jump-kick', 'rock-slide'], 'biped', '#B88458', '#E8D8B8', '#4A3A2E', 1.25),
  sp(107, '快拳郎', 'Hitmonchan', ['fighting'], [50, 105, 79, 35, 110, 76], 45, 140, [], ['karate-chop', 'fire-punch', 'submission', 'ice-beam'], 'biped', '#B58A68', '#D4A8C0', '#D93B3B', 1.2),

  sp(108, '大舌头', 'Lickitung', ['normal'], [90, 55, 75, 60, 75, 30], 45, 127, [], ['pound', 'body-slam', 'hyper-beam', 'earthquake'], 'biped', '#EB8BA0', '#F5E4B2', '#D95B7A', 1.1),

  sp(109, '瓦斯弹', 'Koffing', ['poison'], [40, 65, 95, 60, 45, 35], 190, 114, [lv(110, 35)], ['tackle', 'sludge', 'toxic', 'fire-blast'], 'floating', '#8A62A8', '#D8C87A', '#5E3E78', 0.72),
  sp(110, '双弹瓦斯', 'Weezing', ['poison'], [65, 90, 120, 85, 70, 60], 60, 173, [], ['sludge', 'toxic', 'fire-blast', 'thunderbolt'], 'floating', '#7E569C', '#D8C87A', '#52346B', 1.15),

  sp(111, '独角犀牛', 'Rhyhorn', ['ground', 'rock'], [80, 85, 95, 30, 30, 25], 120, 135, [lv(112, 42)], ['rock-throw', 'dig', 'earthquake', 'body-slam'], 'quadruped', '#888E96', '#666B72', '#C8CDD4', 1.05, { hasHorn: true }),
  sp(112, '钻角犀兽', 'Rhydon', ['ground', 'rock'], [105, 130, 120, 45, 45, 40], 60, 204, [], ['rock-slide', 'earthquake', 'body-slam', 'hyper-beam'], 'biped', '#7E848C', '#5C6168', '#E8E4D8', 1.6, { hasHorn: true }),

  sp(113, '吉利蛋', 'Chansey', ['normal'], [250, 5, 5, 35, 105, 50], 30, 255, [], ['pound', 'sing', 'ice-beam', 'thunderbolt'], 'biped', '#F5B5C4', '#FAF0F2', '#E88DA2', 1.0),
  sp(114, '蔓藤怪', 'Tangela', ['grass'], [65, 55, 115, 100, 40, 60], 45, 166, [], ['vine-whip', 'razor-leaf', 'sleep-powder', 'solar-beam'], 'bulb', '#3E6BB0', '#2A2A36', '#D9434B', 0.9),
  sp(115, '袋兽', 'Kangaskhan', ['normal'], [105, 95, 80, 40, 80, 90], 45, 175, [], ['body-slam', 'earthquake', 'rock-slide', 'hyper-beam'], 'biped', '#A68464', '#E8D8B4', '#7D6044', 1.65),

  sp(116, '墨海马', 'Horsea', ['water'], [30, 40, 70, 70, 25, 60], 225, 83, [lv(117, 32)], ['water-gun', 'bubble-beam', 'surf', 'ice-beam'], 'aquatic', '#6EB8E0', '#F0E4B8', '#4A8EB8', 0.52),
  sp(117, '海刺龙', 'Seadra', ['water'], [55, 65, 95, 95, 45, 85], 75, 155, [], ['bubble-beam', 'surf', 'hydro-pump', 'ice-beam'], 'aquatic', '#5AA4D4', '#EDE0B0', '#3B7AA6', 1.05),

  sp(118, '角金鱼', 'Goldeen', ['water'], [45, 67, 60, 35, 50, 63], 225, 111, [lv(119, 33)], ['water-gun', 'quick-attack', 'surf', 'ice-beam'], 'aquatic', '#F2F4F8', '#E85A38', '#F0B842', 0.65, { hasHorn: true }),
  sp(119, '金鱼王', 'Seaking', ['water'], [80, 92, 65, 65, 80, 68], 60, 170, [], ['surf', 'hydro-pump', 'ice-beam', 'body-slam'], 'aquatic', '#E65232', '#F2F4F8', '#2C2C2C', 1.15, { hasHorn: true }),

  sp(120, '海星星', 'Staryu', ['water'], [30, 45, 55, 70, 55, 85], 225, 106, [stone(121, 'water-stone')], ['water-gun', 'bubble-beam', 'surf', 'thunderbolt'], 'aquatic', '#B88452', '#E8C84A', '#E03B4B', 0.72, { emissiveColor: '#FF3355' }),
  sp(121, '宝石海星', 'Starmie', ['water', 'psychic'], [60, 75, 85, 100, 85, 115], 60, 207, [], ['surf', 'psychic', 'ice-beam', 'thunderbolt'], 'aquatic', '#7D52A8', '#E8C84A', '#E03B52', 1.05, { emissiveColor: '#FF4477' }),

  sp(122, '魔墙人偶', 'Mr. Mime', ['psychic'], [40, 45, 65, 100, 120, 90], 45, 136, [], ['confusion', 'psychic', 'thunderbolt', 'thunder-wave'], 'biped', '#F2B8C8', '#4D7AC2', '#D93B5A', 1.15),
  sp(123, '飞天螳螂', 'Scyther', ['bug', 'flying'], [70, 110, 80, 55, 80, 105], 45, 187, [], ['quick-attack', 'slash', 'wing-attack', 'hyper-beam'], 'insect', '#5EA846', '#E8E4C8', '#3B782A', 1.35, { hasWings: true }),
  sp(124, '迷唇姐', 'Jynx', ['ice', 'psychic'], [65, 50, 35, 115, 95, 95], 45, 137, [], ['ice-beam', 'blizzard', 'psychic', 'body-slam'], 'biped', '#D93B52', '#F2D868', '#7B429E', 1.25),
  sp(125, '电击兽', 'Electabuzz', ['electric'], [65, 83, 57, 95, 85, 105], 45, 156, [], ['thunder-wave', 'thunderbolt', 'thunder', 'psychic'], 'biped', '#F2C838', '#262626', '#FFE866', 1.15, { emissiveColor: '#FFD933' }),
  sp(126, '鸭嘴火兽', 'Magmar', ['fire'], [65, 95, 57, 100, 85, 93], 45, 167, [], ['fire-punch', 'flamethrower', 'fire-blast', 'psychic'], 'biped', '#E0422C', '#F2C438', '#FF6A1A', 1.2, { hasFlameTail: true, emissiveColor: '#FF5511' }),
  sp(127, '凯罗斯', 'Pinsir', ['bug'], [65, 125, 100, 55, 70, 85], 45, 200, [], ['slash', 'submission', 'earthquake', 'hyper-beam'], 'insect', '#A8825C', '#F0ECE0', '#70543A', 1.3, { hasHorn: true }),
  sp(128, '肯泰罗', 'Tauros', ['normal'], [75, 100, 95, 40, 70, 110], 45, 211, [], ['body-slam', 'earthquake', 'blizzard', 'hyper-beam'], 'quadruped', '#B88454', '#7A5432', '#E8E4D8', 1.35, { hasHorn: true }),

  // #129 - #143 Magikarp, Gyarados, Lapras, Ditto, Eevee & Eeveelutions, Porygon, Fossils, Snorlax
  sp(129, '鲤鱼王', 'Magikarp', ['water'], [20, 10, 55, 15, 20, 80], 255, 20, [lv(130, 20)], ['tackle', 'water-gun', 'pound'], 'aquatic', '#E85A34', '#F2C842', '#F5F5F5', 0.65),
  sp(130, '暴鲤龙', 'Gyarados', ['water', 'flying'], [95, 125, 79, 60, 100, 81], 45, 214, [], ['surf', 'hydro-pump', 'dragon-rage', 'hyper-beam'], 'serpentine', '#3E82C9', '#F0E4B8', '#D9433B', 2.1, { hasHorn: true }),

  sp(131, '拉普拉斯', 'Lapras', ['water', 'ice'], [130, 85, 80, 85, 95, 60], 45, 219, [], ['surf', 'ice-beam', 'blizzard', 'thunderbolt'], 'aquatic', '#5AA8D9', '#E8E0C0', '#8C8E96', 1.75, { hasShell: true, hasHorn: true }),
  sp(132, '百变怪', 'Ditto', ['normal'], [48, 48, 48, 48, 48, 48], 35, 61, [], ['tackle', 'pound', 'quick-attack'], 'bulb', '#C282D4', '#A662B8', '#2C2C2C', 0.5),

  sp(133, '伊布', 'Eevee', ['normal'], [55, 55, 50, 45, 65, 55], 45, 92, [stone(134, 'water-stone'), stone(135, 'thunder-stone'), stone(136, 'fire-stone')], ['tackle', 'tail-whip', 'quick-attack', 'body-slam'], 'quadruped', '#B8824A', '#F2E4C2', '#6E4624', 0.55),
  sp(134, '水伊布', 'Vaporeon', ['water'], [130, 65, 60, 110, 95, 65], 45, 196, [], ['water-gun', 'surf', 'hydro-pump', 'ice-beam'], 'quadruped', '#5EB8E0', '#E8F2F8', '#3B6E9C', 0.95),
  sp(135, '雷伊布', 'Jolteon', ['electric'], [65, 65, 60, 110, 95, 130], 45, 197, [], ['quick-attack', 'thunder-wave', 'thunderbolt', 'thunder'], 'quadruped', '#F5D63D', '#F7F7F2', '#524632', 0.9, { emissiveColor: '#FFE84D' }),
  sp(136, '火伊布', 'Flareon', ['fire'], [65, 130, 60, 95, 110, 65], 45, 198, [], ['quick-attack', 'flamethrower', 'fire-blast', 'body-slam'], 'quadruped', '#E86A2E', '#F5DC8A', '#7A3418', 0.92, { emissiveColor: '#FF6A22' }),

  sp(137, '多边兽', 'Porygon', ['normal'], [65, 60, 70, 85, 75, 40], 45, 130, [], ['tackle', 'psychic', 'ice-beam', 'thunderbolt'], 'floating', '#E86A7A', '#5AAED9', '#F5F5F5', 0.8, { emissiveColor: '#66CCFF' }),

  sp(138, '菊石兽', 'Omanyte', ['rock', 'water'], [35, 40, 100, 90, 55, 35], 45, 120, [lv(139, 40)], ['water-gun', 'bubble-beam', 'rock-throw', 'surf'], 'aquatic', '#5AA8D9', '#E8D8B2', '#B8A27A', 0.55, { hasShell: true }),
  sp(139, '多刺菊石兽', 'Omastar', ['rock', 'water'], [70, 60, 125, 115, 70, 55], 45, 199, [], ['surf', 'hydro-pump', 'rock-slide', 'ice-beam'], 'aquatic', '#4D96C9', '#E0CE9E', '#A89068', 0.95, { hasShell: true, hasHorn: true }),

  sp(140, '化石盔', 'Kabuto', ['rock', 'water'], [30, 80, 90, 55, 45, 55], 45, 119, [lv(141, 40)], ['scratch', 'water-gun', 'rock-throw', 'slash'], 'insect', '#A87442', '#3B322C', '#E04B4B', 0.55, { hasShell: true }),
  sp(141, '镰刀盔', 'Kabutops', ['rock', 'water'], [60, 115, 105, 65, 70, 80], 45, 201, [], ['slash', 'surf', 'rock-slide', 'hyper-beam'], 'biped', '#9C6A3A', '#F0ECE0', '#4A3A2E', 1.25, { hasShell: true }),

  sp(142, '化石翼龙', 'Aerodactyl', ['rock', 'flying'], [80, 105, 65, 60, 75, 130], 45, 202, [], ['wing-attack', 'rock-slide', 'fly', 'hyper-beam'], 'avian', '#9E96A8', '#7D5B9E', '#D4CEDC', 1.65, { hasWings: true, hasHorn: true }),
  sp(143, '卡比兽', 'Snorlax', ['normal'], [160, 110, 65, 65, 110, 30], 25, 154, [], ['body-slam', 'earthquake', 'ice-beam', 'hyper-beam'], 'biped', '#3A6B78', '#F2E5C6', '#284C56', 1.9),

  // #144 - #151 Legendary Birds, Dragonite Line, Mewtwo & Mew
  sp(144, '急冻鸟', 'Articuno', ['ice', 'flying'], [90, 85, 100, 95, 125, 85], 3, 215, [], ['ice-beam', 'blizzard', 'fly', 'hyper-beam'], 'avian', '#5AB2E6', '#A8E0FA', '#2E6AA6', 1.65, { hasWings: true, emissiveColor: '#77DDFF' }),
  sp(145, '闪电鸟', 'Zapdos', ['electric', 'flying'], [90, 90, 85, 125, 90, 100], 3, 216, [], ['thunder-wave', 'thunderbolt', 'thunder', 'fly'], 'avian', '#F5D033', '#2B2B2B', '#E88A2E', 1.65, { hasWings: true, emissiveColor: '#FFE44D' }),
  sp(146, '火焰鸟', 'Moltres', ['fire', 'flying'], [90, 100, 90, 125, 85, 90], 3, 217, [], ['flamethrower', 'fire-blast', 'fly', 'hyper-beam'], 'avian', '#F29832', '#E84222', '#FFD64D', 1.75, { hasWings: true, hasFlameTail: true, emissiveColor: '#FF6611' }),

  sp(147, '迷你龙', 'Dratini', ['dragon'], [41, 64, 45, 50, 50, 50], 45, 67, [lv(148, 30)], ['tackle', 'dragon-rage', 'thunder-wave', 'surf'], 'serpentine', '#689CE0', '#F2F4F8', '#3B6CB0', 0.95),
  sp(148, '哈克龙', 'Dragonair', ['dragon'], [61, 84, 65, 70, 70, 70], 45, 144, [lv(149, 55)], ['dragon-rage', 'thunder-wave', 'ice-beam', 'surf'], 'serpentine', '#528AD6', '#F5F7FA', '#3BC2E8', 1.65, { hasHorn: true, emissiveColor: '#66CCFF' }),
  sp(149, '快龙', 'Dragonite', ['dragon', 'flying'], [91, 134, 95, 100, 100, 80], 45, 218, [], ['dragon-rage', 'wing-attack', 'thunderbolt', 'hyper-beam'], 'biped', '#E8A84A', '#F5E4B2', '#3A8278', 1.85, { hasWings: true, hasHorn: true }),

  sp(150, '超梦', 'Mewtwo', ['psychic'], [106, 110, 90, 154, 90, 130], 3, 220, [], ['psychic', 'ice-beam', 'thunderbolt', 'hyper-beam'], 'biped', '#D8D2E0', '#8A56A8', '#B8A8CC', 1.75, { emissiveColor: '#B866FF' }),
  sp(151, '梦幻', 'Mew', ['psychic'], [100, 100, 100, 100, 100, 100], 45, 64, [], ['psychic', 'flamethrower', 'ice-beam', 'thunderbolt'], 'floating', '#F5B8CC', '#FCE2EC', '#5AA8E6', 0.55, { emissiveColor: '#FF99CC' }),
] as const;

export const POKEDEX_BY_ID: Readonly<Record<number, SpeciesDef>> = Object.fromEntries(
  POKEDEX_151.map((s) => [s.id, s]),
);

export function getSpecies(id: number): SpeciesDef {
  const species = POKEDEX_BY_ID[id];
  if (!species) {
    throw new Error(`Unknown Kanto species id: #${id}`);
  }
  return species;
}

export function findSpeciesByName(query: string): SpeciesDef | undefined {
  const q = query.trim().toLowerCase();
  return POKEDEX_151.find(
    (s) => s.nameZh.toLowerCase() === q || s.nameEn.toLowerCase() === q,
  );
}
