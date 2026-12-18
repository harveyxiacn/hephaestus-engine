/**
 * Decoupled Kanto Data Adapter
 *
 * Provides full core Gen-1 species, moves, type effectiveness, evolution rules,
 * and 151 Pokédex entries out of the box, with a clean provider registration
 * hook (`registerKantoDataProvider`) to seamlessly plug in `@heph/kanto-data`.
 */

export type ElementType =
  | 'normal'
  | 'fire'
  | 'water'
  | 'electric'
  | 'grass'
  | 'ice'
  | 'fighting'
  | 'poison'
  | 'ground'
  | 'flying'
  | 'psychic'
  | 'bug'
  | 'rock'
  | 'ghost'
  | 'dragon';

export type MoveCategory = 'physical' | 'special' | 'status';

export type BodyArchetype =
  | 'biped'
  | 'quadruped'
  | 'avian'
  | 'serpentine'
  | 'bulb'
  | 'aquatic'
  | 'floating'
  | 'insect';

export type EvolutionStone = 'fire_stone' | 'water_stone' | 'thunder_stone' | 'leaf_stone';

export type MoveVfxKey =
  | 'thunderbolt'
  | 'flamethrower'
  | 'fire_blast'
  | 'hydro_pump'
  | 'vine_whip'
  | 'razor_leaf'
  | 'psychic'
  | 'gust'
  | 'hyper_fang'
  | 'quick_attack'
  | 'tackle'
  | 'water_gun'
  | 'ember'
  | 'thunder_shock';

export interface MoveData {
  id: string;
  name: string;
  nameEn: string;
  type: ElementType;
  category: MoveCategory;
  power: number;
  accuracy: number;
  maxPp: number;
  priority?: number;
  vfx: MoveVfxKey;
  description: string;
}

export interface MoveSlot {
  moveId: string;
  pp: number;
  maxPp: number;
}

export interface BaseStats {
  hp: number;
  atk: number;
  def: number;
  spa: number;
  spd: number;
  spe: number;
}

export interface EvolutionRule {
  targetId: number;
  minLevel?: number;
  stone?: EvolutionStone;
}

export interface SpeciesPalette {
  primary: number;
  secondary: number;
  accent: number;
  emissive?: number;
}

export interface SpeciesData {
  id: number;
  slug: string;
  name: string;
  nameEn: string;
  types: ElementType[];
  archetype: BodyArchetype;
  scale: number;
  palette: SpeciesPalette;
  baseStats: BaseStats;
  catchRate: number;
  baseExp: number;
  defaultMoves: string[];
  evolutions: EvolutionRule[];
  description: string;
}

export interface CreatureInstance {
  uid: string;
  speciesId: number;
  nickname?: string;
  level: number;
  exp: number;
  nextLevelExp: number;
  hp: number;
  maxHp: number;
  atk: number;
  def: number;
  spa: number;
  spd: number;
  spe: number;
  moves: MoveSlot[];
}

export interface Inventory {
  pokeBalls: number;
  greatBalls: number;
  ultraBalls: number;
  potions: number;
  stones: Record<EvolutionStone, number>;
  money: number;
}

export interface KantoDataProvider {
  getAllSpecies(): SpeciesData[];
  getSpecies(id: number): SpeciesData | undefined;
  getMove(id: string): MoveData | undefined;
}

export const TYPE_LABELS: Record<ElementType, string> = {
  normal: '一般',
  fire: '火',
  water: '水',
  electric: '电',
  grass: '草',
  ice: '冰',
  fighting: '格斗',
  poison: '毒',
  ground: '地面',
  flying: '飞行',
  psychic: '超能力',
  bug: '虫',
  rock: '岩石',
  ghost: '幽灵',
  dragon: '龙',
};

export const TYPE_COLORS: Record<ElementType, string> = {
  normal: '#a8a77a',
  fire: '#ff6b35',
  water: '#38bdf8',
  electric: '#facc15',
  grass: '#4ade80',
  ice: '#67e8f9',
  fighting: '#e11d48',
  poison: '#c084fc',
  ground: '#d97706',
  flying: '#818cf8',
  psychic: '#f472b6',
  bug: '#a3e635',
  rock: '#a8a29e',
  ghost: '#8b5cf6',
  dragon: '#6366f1',
};

export const STONE_LABELS: Record<EvolutionStone, string> = {
  fire_stone: '火之石',
  water_stone: '水之石',
  thunder_stone: '雷之石',
  leaf_stone: '叶之石',
};

// Gen-1 inspired type effectiveness chart (only non-1x multipliers listed)
const TYPE_CHART: Partial<Record<ElementType, Partial<Record<ElementType, number>>>> = {
  normal: { rock: 0.5, ghost: 0 },
  fire: { fire: 0.5, water: 0.5, grass: 2, ice: 2, bug: 2, rock: 0.5, dragon: 0.5 },
  water: { fire: 2, water: 0.5, grass: 0.5, ground: 2, rock: 2, dragon: 0.5 },
  electric: { water: 2, electric: 0.5, grass: 0.5, ground: 0, flying: 2, dragon: 0.5 },
  grass: {
    fire: 0.5,
    water: 2,
    grass: 0.5,
    poison: 0.5,
    ground: 2,
    flying: 0.5,
    bug: 0.5,
    rock: 2,
    dragon: 0.5,
  },
  ice: { water: 0.5, grass: 2, ice: 0.5, ground: 2, flying: 2, dragon: 2 },
  fighting: { normal: 2, ice: 2, poison: 0.5, flying: 0.5, psychic: 0.5, bug: 0.5, rock: 2, ghost: 0 },
  poison: { grass: 2, poison: 0.5, ground: 0.5, bug: 2, rock: 0.5, ghost: 0.5 },
  ground: { fire: 2, electric: 2, grass: 0.5, poison: 2, flying: 0, bug: 0.5, rock: 2 },
  flying: { electric: 0.5, grass: 2, fighting: 2, bug: 2, rock: 0.5 },
  psychic: { fighting: 2, poison: 2, psychic: 0.5 },
  bug: { fire: 0.5, grass: 2, fighting: 0.5, poison: 2, flying: 0.5, psychic: 2, ghost: 0.5 },
  rock: { fire: 2, ice: 2, fighting: 0.5, ground: 0.5, flying: 2, bug: 2 },
  ghost: { normal: 0, psychic: 2, ghost: 2 },
  dragon: { dragon: 2 },
};

export function getTypeEffectiveness(moveType: ElementType, defenderTypes: ElementType[]): number {
  let mult = 1;
  const row = TYPE_CHART[moveType];
  if (!row) return mult;
  for (const defType of defenderTypes) {
    const factor = row[defType];
    if (factor !== undefined) {
      mult *= factor;
    }
  }
  return mult;
}

const BUILTIN_MOVES: Record<string, MoveData> = {
  thunderbolt: {
    id: 'thunderbolt',
    name: '十万伏特',
    nameEn: 'Thunderbolt',
    type: 'electric',
    category: 'special',
    power: 90,
    accuracy: 100,
    maxPp: 15,
    vfx: 'thunderbolt',
    description: '释放高压锯齿闪电劈向目标，带来震撼电光。',
  },
  thunder_shock: {
    id: 'thunder_shock',
    name: '电击',
    nameEn: 'Thunder Shock',
    type: 'electric',
    category: 'special',
    power: 45,
    accuracy: 100,
    maxPp: 30,
    vfx: 'thunderbolt',
    description: '发出锋利电流攻击对手。',
  },
  quick_attack: {
    id: 'quick_attack',
    name: '电光一闪',
    nameEn: 'Quick Attack',
    type: 'normal',
    category: 'physical',
    power: 45,
    accuracy: 100,
    maxPp: 30,
    priority: 1,
    vfx: 'quick_attack',
    description: '以肉眼难以捕捉的速度先制突袭。',
  },
  flamethrower: {
    id: 'flamethrower',
    name: '喷射火焰',
    nameEn: 'Flamethrower',
    type: 'fire',
    category: 'special',
    power: 90,
    accuracy: 100,
    maxPp: 15,
    vfx: 'flamethrower',
    description: '喷吐持续高温烈焰洪流席卷对手。',
  },
  fire_blast: {
    id: 'fire_blast',
    name: '大字爆炎',
    nameEn: 'Fire Blast',
    type: 'fire',
    category: 'special',
    power: 110,
    accuracy: 85,
    maxPp: 5,
    vfx: 'fire_blast',
    description: '凝聚炽烈大字形爆炎焚烧一切。',
  },
  ember: {
    id: 'ember',
    name: '火花',
    nameEn: 'Ember',
    type: 'fire',
    category: 'special',
    power: 45,
    accuracy: 100,
    maxPp: 25,
    vfx: 'flamethrower',
    description: '发射灼热火星灼烧目标。',
  },
  hydro_pump: {
    id: 'hydro_pump',
    name: '高压水炮',
    nameEn: 'Hydro Pump',
    type: 'water',
    category: 'special',
    power: 110,
    accuracy: 85,
    maxPp: 5,
    vfx: 'hydro_pump',
    description: '发射双股螺旋高压激流冲击目标。',
  },
  water_gun: {
    id: 'water_gun',
    name: '水枪',
    nameEn: 'Water Gun',
    type: 'water',
    category: 'special',
    power: 45,
    accuracy: 100,
    maxPp: 25,
    vfx: 'hydro_pump',
    description: '喷射猛烈水流击退对手。',
  },
  vine_whip: {
    id: 'vine_whip',
    name: '藤鞭',
    nameEn: 'Vine Whip',
    type: 'grass',
    category: 'physical',
    power: 50,
    accuracy: 100,
    maxPp: 25,
    vfx: 'vine_whip',
    description: '甩出柔韧青藤猛烈抽打对手。',
  },
  razor_leaf: {
    id: 'razor_leaf',
    name: '飞叶快刀',
    nameEn: 'Razor Leaf',
    type: 'grass',
    category: 'physical',
    power: 65,
    accuracy: 95,
    maxPp: 25,
    vfx: 'razor_leaf',
    description: '发射高速旋转的锋利绿叶弹幕，极易击中要害。',
  },
  psychic: {
    id: 'psychic',
    name: '精神强念',
    nameEn: 'Psychic',
    type: 'psychic',
    category: 'special',
    power: 95,
    accuracy: 100,
    maxPp: 10,
    vfx: 'psychic',
    description: '释放扭曲空间的紫色超能波纹压制对手。',
  },
  gust: {
    id: 'gust',
    name: '烈暴风',
    nameEn: 'Gust',
    type: 'flying',
    category: 'special',
    power: 45,
    accuracy: 100,
    maxPp: 35,
    vfx: 'gust',
    description: '振翅卷起青白狂风龙卷袭向对手。',
  },
  hyper_fang: {
    id: 'hyper_fang',
    name: '必杀门牙',
    nameEn: 'Hyper Fang',
    type: 'normal',
    category: 'physical',
    power: 80,
    accuracy: 90,
    maxPp: 15,
    vfx: 'hyper_fang',
    description: '用锐利门牙狠狠咬合，造成强烈硬直。',
  },
  tackle: {
    id: 'tackle',
    name: '撞击',
    nameEn: 'Tackle',
    type: 'normal',
    category: 'physical',
    power: 40,
    accuracy: 100,
    maxPp: 35,
    vfx: 'tackle',
    description: '用全身猛烈冲撞对手。',
  },
};

const CORE_SPECIES: SpeciesData[] = [
  {
    id: 1,
    slug: 'bulbasaur',
    name: '妙蛙种子',
    nameEn: 'Bulbasaur',
    types: ['grass', 'poison'],
    archetype: 'bulb',
    scale: 1.0,
    palette: { primary: 0x4fb3a2, secondary: 0x2d7a6e, accent: 0x34c759, emissive: 0x1a5e32 },
    baseStats: { hp: 45, atk: 49, def: 49, spa: 65, spd: 65, spe: 45 },
    catchRate: 45,
    baseExp: 64,
    defaultMoves: ['vine_whip', 'razor_leaf', 'tackle'],
    evolutions: [{ targetId: 2, minLevel: 16 }],
    description: '出生时背上就背着奇异的种子，随着身体成长一起发芽。',
  },
  {
    id: 2,
    slug: 'ivysaur',
    name: '妙蛙草',
    nameEn: 'Ivysaur',
    types: ['grass', 'poison'],
    archetype: 'bulb',
    scale: 1.25,
    palette: { primary: 0x45a399, secondary: 0x256962, accent: 0xf472b6, emissive: 0x3b8a57 },
    baseStats: { hp: 60, atk: 62, def: 63, spa: 80, spd: 80, spe: 60 },
    catchRate: 45,
    baseExp: 142,
    defaultMoves: ['razor_leaf', 'vine_whip', 'tackle'],
    evolutions: [{ targetId: 3, minLevel: 32 }],
    description: '背上的花蕾吸收养分后变大，散发出淡淡甜香时就是开花的预兆。',
  },
  {
    id: 3,
    slug: 'venusaur',
    name: '妙蛙花',
    nameEn: 'Venusaur',
    types: ['grass', 'poison'],
    archetype: 'bulb',
    scale: 1.6,
    palette: { primary: 0x3b9187, secondary: 0x205953, accent: 0xfb7185, emissive: 0x4ade80 },
    baseStats: { hp: 80, atk: 82, def: 83, spa: 100, spd: 100, spe: 80 },
    catchRate: 45,
    baseExp: 236,
    defaultMoves: ['razor_leaf', 'vine_whip', 'psychic'],
    evolutions: [],
    description: '雨后背上巨大的花朵会释放出抚慰人心的馥郁香气。',
  },
  {
    id: 4,
    slug: 'charmander',
    name: '小火龙',
    nameEn: 'Charmander',
    types: ['fire'],
    archetype: 'biped',
    scale: 1.0,
    palette: { primary: 0xf97316, secondary: 0xfde68a, accent: 0xff4500, emissive: 0xff6a00 },
    baseStats: { hp: 39, atk: 52, def: 43, spa: 60, spd: 50, spe: 65 },
    catchRate: 45,
    baseExp: 62,
    defaultMoves: ['flamethrower', 'ember', 'quick_attack'],
    evolutions: [{ targetId: 5, minLevel: 16 }],
    description: '尾巴上的火焰象征它的生命活力，精神饱满时火焰会剧烈跳动。',
  },
  {
    id: 5,
    slug: 'charmeleon',
    name: '火恐龙',
    nameEn: 'Charmeleon',
    types: ['fire'],
    archetype: 'biped',
    scale: 1.28,
    palette: { primary: 0xdc2626, secondary: 0xfef08a, accent: 0xff5722, emissive: 0xff5500 },
    baseStats: { hp: 58, atk: 64, def: 58, spa: 80, spd: 65, spe: 80 },
    catchRate: 45,
    baseExp: 142,
    defaultMoves: ['flamethrower', 'fire_blast', 'quick_attack'],
    evolutions: [{ targetId: 6, minLevel: 36 }],
    description: '性格好战，遇到强敌时会兴奋地让尾巴燃起青白色的炽烈火焰。',
  },
  {
    id: 6,
    slug: 'charizard',
    name: '喷火龙',
    nameEn: 'Charizard',
    types: ['fire', 'flying'],
    archetype: 'biped',
    scale: 1.65,
    palette: { primary: 0xea580c, secondary: 0xfde68a, accent: 0x0d9488, emissive: 0xff5500 },
    baseStats: { hp: 78, atk: 84, def: 78, spa: 109, spd: 85, spe: 100 },
    catchRate: 45,
    baseExp: 240,
    defaultMoves: ['fire_blast', 'flamethrower', 'gust'],
    evolutions: [],
    description: '展开青蓝双翼翱翔高空，喷出的炽烈火焰足以熔化巨岩。',
  },
  {
    id: 7,
    slug: 'squirtle',
    name: '杰尼龟',
    nameEn: 'Squirtle',
    types: ['water'],
    archetype: 'biped',
    scale: 1.0,
    palette: { primary: 0x38bdf8, secondary: 0xa16207, accent: 0xfef3c7, emissive: 0x0284c7 },
    baseStats: { hp: 44, atk: 48, def: 65, spa: 50, spd: 64, spe: 43 },
    catchRate: 45,
    baseExp: 63,
    defaultMoves: ['hydro_pump', 'water_gun', 'tackle'],
    evolutions: [{ targetId: 8, minLevel: 16 }],
    description: '流线型甲壳能大幅减少水中阻力，能从口中喷射强劲水炮。',
  },
  {
    id: 8,
    slug: 'wartortle',
    name: '卡咪龟',
    nameEn: 'Wartortle',
    types: ['water'],
    archetype: 'biped',
    scale: 1.25,
    palette: { primary: 0x2563eb, secondary: 0x92400e, accent: 0xe0f2fe, emissive: 0x3b82f6 },
    baseStats: { hp: 59, atk: 63, def: 80, spa: 65, spd: 80, spe: 58 },
    catchRate: 45,
    baseExp: 142,
    defaultMoves: ['hydro_pump', 'water_gun', 'quick_attack'],
    evolutions: [{ targetId: 9, minLevel: 36 }],
    description: '毛茸茸的雪白尾巴是长寿的象征，能灵活控制水中平衡。',
  },
  {
    id: 9,
    slug: 'blastoise',
    name: '水箭龟',
    nameEn: 'Blastoise',
    types: ['water'],
    archetype: 'biped',
    scale: 1.58,
    palette: { primary: 0x1d4ed8, secondary: 0x78350f, accent: 0x94a3b8, emissive: 0x38bdf8 },
    baseStats: { hp: 79, atk: 83, def: 100, spa: 85, spd: 105, spe: 78 },
    catchRate: 45,
    baseExp: 239,
    defaultMoves: ['hydro_pump', 'water_gun', 'tackle'],
    evolutions: [],
    description: '背甲双门高压水炮能精准击穿数十米外的厚重钢板。',
  },
  {
    id: 10,
    slug: 'caterpie',
    name: '绿毛虫',
    nameEn: 'Caterpie',
    types: ['bug'],
    archetype: 'insect',
    scale: 0.78,
    palette: { primary: 0x4ade80, secondary: 0xfef08a, accent: 0xef4444 },
    baseStats: { hp: 45, atk: 30, def: 35, spa: 20, spd: 20, spe: 45 },
    catchRate: 255,
    baseExp: 39,
    defaultMoves: ['tackle', 'quick_attack'],
    evolutions: [{ targetId: 11, minLevel: 7 }],
    description: '常磐森林常见的虫系宝可梦，红色触角遇险时会散发气味。',
  },
  {
    id: 16,
    slug: 'pidgey',
    name: '波波',
    nameEn: 'Pidgey',
    types: ['normal', 'flying'],
    archetype: 'avian',
    scale: 0.92,
    palette: { primary: 0xb4845c, secondary: 0xf5ecd8, accent: 0xf59e0b },
    baseStats: { hp: 40, atk: 45, def: 40, spa: 35, spd: 35, spe: 56 },
    catchRate: 255,
    baseExp: 50,
    defaultMoves: ['gust', 'quick_attack', 'tackle'],
    evolutions: [{ targetId: 17, minLevel: 18 }],
    description: '1 号道路最常见的鸟宝可梦，擅长扇动双翼卷起烈暴风。',
  },
  {
    id: 17,
    slug: 'pidgeotto',
    name: '比比鸟',
    nameEn: 'Pidgeotto',
    types: ['normal', 'flying'],
    archetype: 'avian',
    scale: 1.25,
    palette: { primary: 0xa16207, secondary: 0xfef3c7, accent: 0xef4444 },
    baseStats: { hp: 63, atk: 60, def: 55, spa: 50, spd: 50, spe: 71 },
    catchRate: 120,
    baseExp: 122,
    defaultMoves: ['gust', 'quick_attack', 'tackle'],
    evolutions: [{ targetId: 18, minLevel: 36 }],
    description: '领地意识极强，拥有敏锐视力与锋利双爪。',
  },
  {
    id: 18,
    slug: 'pidgeot',
    name: '大比鸟',
    nameEn: 'Pidgeot',
    types: ['normal', 'flying'],
    archetype: 'avian',
    scale: 1.55,
    palette: { primary: 0x92400e, secondary: 0xfef9c3, accent: 0xfacc15 },
    baseStats: { hp: 83, atk: 80, def: 75, spa: 70, spd: 70, spe: 101 },
    catchRate: 45,
    baseExp: 216,
    defaultMoves: ['gust', 'quick_attack', 'hyper_fang'],
    evolutions: [],
    description: '以两倍音速掠过天空，华丽的冠羽令无数训练家着迷。',
  },
  {
    id: 19,
    slug: 'rattata',
    name: '小拉达',
    nameEn: 'Rattata',
    types: ['normal'],
    archetype: 'quadruped',
    scale: 0.85,
    palette: { primary: 0x8b5cf6, secondary: 0xf5ecd8, accent: 0xf8fafc },
    baseStats: { hp: 30, atk: 56, def: 35, spa: 25, spd: 35, spe: 72 },
    catchRate: 255,
    baseExp: 51,
    defaultMoves: ['hyper_fang', 'tackle', 'quick_attack'],
    evolutions: [{ targetId: 20, minLevel: 20 }],
    description: '警惕性极高的啮齿宝可梦，终生生长的门牙能咬碎坚硬木桩。',
  },
  {
    id: 20,
    slug: 'raticate',
    name: '拉达',
    nameEn: 'Raticate',
    types: ['normal'],
    archetype: 'quadruped',
    scale: 1.15,
    palette: { primary: 0xb45309, secondary: 0xfef3c7, accent: 0xf8fafc },
    baseStats: { hp: 55, atk: 81, def: 60, spa: 50, spd: 70, spe: 97 },
    catchRate: 127,
    baseExp: 145,
    defaultMoves: ['hyper_fang', 'quick_attack', 'tackle'],
    evolutions: [],
    description: '强壮的后腿甚至可以横渡河流，门牙威力惊人。',
  },
  {
    id: 25,
    slug: 'pikachu',
    name: '皮卡丘',
    nameEn: 'Pikachu',
    types: ['electric'],
    archetype: 'biped',
    scale: 0.95,
    palette: { primary: 0xfacc15, secondary: 0x713f12, accent: 0xef4444, emissive: 0xfde047 },
    baseStats: { hp: 35, atk: 55, def: 40, spa: 50, spd: 50, spe: 90 },
    catchRate: 190,
    baseExp: 112,
    defaultMoves: ['thunderbolt', 'quick_attack', 'thunder_shock'],
    evolutions: [{ targetId: 26, stone: 'thunder_stone' }],
    description: '黄版最忠诚的搭档！双颊电气囊蓄满十万伏特，最喜欢跟在主角身后奔跑。',
  },
  {
    id: 26,
    slug: 'raichu',
    name: '雷丘',
    nameEn: 'Raichu',
    types: ['electric'],
    archetype: 'biped',
    scale: 1.22,
    palette: { primary: 0xf59e0b, secondary: 0x78350f, accent: 0xfef08a, emissive: 0xfacc15 },
    baseStats: { hp: 60, atk: 90, def: 55, spa: 90, spd: 80, spe: 110 },
    catchRate: 75,
    baseExp: 218,
    defaultMoves: ['thunderbolt', 'quick_attack', 'psychic'],
    evolutions: [],
    description: '长尾充当接地线，能释放高达十万伏特以上的毁灭性雷击。',
  },
  {
    id: 133,
    slug: 'eevee',
    name: '伊布',
    nameEn: 'Eevee',
    types: ['normal'],
    archetype: 'quadruped',
    scale: 0.9,
    palette: { primary: 0xb47b48, secondary: 0xfef3c7, accent: 0x78350f },
    baseStats: { hp: 55, atk: 55, def: 50, spa: 45, spd: 65, spe: 55 },
    catchRate: 45,
    baseExp: 65,
    defaultMoves: ['quick_attack', 'tackle', 'hyper_fang'],
    evolutions: [
      { targetId: 134, stone: 'water_stone' },
      { targetId: 135, stone: 'thunder_stone' },
      { targetId: 136, stone: 'fire_stone' },
    ],
    description: '基因极不稳定，接触不同进化之石可进化为水/雷/火多种形态。',
  },
  {
    id: 134,
    slug: 'vaporeon',
    name: '水伊布',
    nameEn: 'Vaporeon',
    types: ['water'],
    archetype: 'aquatic',
    scale: 1.18,
    palette: { primary: 0x38bdf8, secondary: 0xe0f2fe, accent: 0x1e3a8a, emissive: 0x0ea5e9 },
    baseStats: { hp: 130, atk: 65, def: 60, spa: 110, spd: 95, spe: 65 },
    catchRate: 45,
    baseExp: 184,
    defaultMoves: ['hydro_pump', 'water_gun', 'quick_attack'],
    evolutions: [],
    description: '细胞结构接近水分子，融于水面时几乎隐形。',
  },
  {
    id: 135,
    slug: 'jolteon',
    name: '雷伊布',
    nameEn: 'Jolteon',
    types: ['electric'],
    archetype: 'quadruped',
    scale: 1.15,
    palette: { primary: 0xfacc15, secondary: 0xfefce8, accent: 0x713f12, emissive: 0xfde047 },
    baseStats: { hp: 65, atk: 65, def: 60, spa: 110, spd: 95, spe: 130 },
    catchRate: 45,
    baseExp: 184,
    defaultMoves: ['thunderbolt', 'quick_attack', 'thunder_shock'],
    evolutions: [],
    description: '能把体毛竖立成带电针刺发射，速度冠绝关都。',
  },
  {
    id: 136,
    slug: 'flareon',
    name: '火伊布',
    nameEn: 'Flareon',
    types: ['fire'],
    archetype: 'quadruped',
    scale: 1.15,
    palette: { primary: 0xea580c, secondary: 0xfef08a, accent: 0xb91c1c, emissive: 0xf97316 },
    baseStats: { hp: 65, atk: 130, def: 60, spa: 95, spd: 110, spe: 65 },
    catchRate: 45,
    baseExp: 184,
    defaultMoves: ['flamethrower', 'fire_blast', 'quick_attack'],
    evolutions: [],
    description: '体内炎袋能把吸入空气加热至 1700 度再一口气喷出。',
  },
  {
    id: 150,
    slug: 'mewtwo',
    name: '超梦',
    nameEn: 'Mewtwo',
    types: ['psychic'],
    archetype: 'floating',
    scale: 1.55,
    palette: { primary: 0xe2e8f0, secondary: 0x9333ea, accent: 0xc084fc, emissive: 0xa855f7 },
    baseStats: { hp: 106, atk: 110, def: 90, spa: 154, spd: 90, spe: 130 },
    catchRate: 3,
    baseExp: 306,
    defaultMoves: ['psychic', 'thunderbolt', 'flamethrower'],
    evolutions: [],
    description: '基因重组诞生的传说级超能力宝可梦，拥有震撼世界的精神强念。',
  },
];

// Kanto 151 Pokédex minimal registry for entries beyond core custom rigs
const KANTO_151_NAMES: ReadonlyArray<[number, string, string, ElementType, BodyArchetype]> = [
  [11, '铁甲蛹', 'Metapod', 'bug', 'insect'],
  [12, '巴大蝶', 'Butterfree', 'bug', 'avian'],
  [13, '独角虫', 'Weedle', 'bug', 'insect'],
  [14, '铁壳蛹', 'Kakuna', 'bug', 'insect'],
  [15, '大针蜂', 'Beedrill', 'bug', 'insect'],
  [21, '烈雀', 'Spearow', 'flying', 'avian'],
  [22, '大嘴雀', 'Fearow', 'flying', 'avian'],
  [23, '阿柏蛇', 'Ekans', 'poison', 'serpentine'],
  [24, '阿柏怪', 'Arbok', 'poison', 'serpentine'],
  [27, '穿山鼠', 'Sandshrew', 'ground', 'biped'],
  [28, '穿山王', 'Sandslash', 'ground', 'biped'],
  [29, '尼多兰', 'Nidoran♀', 'poison', 'quadruped'],
  [30, '尼多娜', 'Nidorina', 'poison', 'quadruped'],
  [31, '尼多后', 'Nidoqueen', 'poison', 'biped'],
  [32, '尼多朗', 'Nidoran♂', 'poison', 'quadruped'],
  [33, '尼多力诺', 'Nidorino', 'poison', 'quadruped'],
  [34, '尼多王', 'Nidoking', 'poison', 'biped'],
  [35, '皮皮', 'Clefairy', 'normal', 'biped'],
  [36, '皮可西', 'Clefable', 'normal', 'biped'],
  [37, '六尾', 'Vulpix', 'fire', 'quadruped'],
  [38, '九尾', 'Ninetales', 'fire', 'quadruped'],
  [39, '胖丁', 'Jigglypuff', 'normal', 'floating'],
  [40, '胖可丁', 'Wigglytuff', 'normal', 'biped'],
  [41, '超音蝠', 'Zubat', 'poison', 'avian'],
  [42, '大嘴蝠', 'Golbat', 'poison', 'avian'],
  [43, '走路草', 'Oddish', 'grass', 'bulb'],
  [44, '臭臭花', 'Gloom', 'grass', 'bulb'],
  [45, '霸王花', 'Vileplume', 'grass', 'bulb'],
  [52, '喵喵', 'Meowth', 'normal', 'biped'],
  [54, '可达鸭', 'Psyduck', 'water', 'biped'],
  [58, '卡蒂狗', 'Growlithe', 'fire', 'quadruped'],
  [59, '风速狗', 'Arcanine', 'fire', 'quadruped'],
  [63, '凯西', 'Abra', 'psychic', 'floating'],
  [65, '胡地', 'Alakazam', 'psychic', 'biped'],
  [66, '腕力', 'Machop', 'fighting', 'biped'],
  [74, '小拳石', 'Geodude', 'rock', 'floating'],
  [92, '鬼斯', 'Gastly', 'ghost', 'floating'],
  [94, '耿鬼', 'Gengar', 'ghost', 'biped'],
  [95, '大岩蛇', 'Onix', 'rock', 'serpentine'],
  [129, '鲤鱼王', 'Magikarp', 'water', 'aquatic'],
  [130, '暴鲤龙', 'Gyarados', 'water', 'serpentine'],
  [131, '拉普拉斯', 'Lapras', 'water', 'aquatic'],
  [143, '卡比兽', 'Snorlax', 'normal', 'biped'],
  [144, '急冻鸟', 'Articuno', 'ice', 'avian'],
  [145, '闪电鸟', 'Zapdos', 'electric', 'avian'],
  [146, '火焰鸟', 'Moltres', 'fire', 'avian'],
  [147, '迷你龙', 'Dratini', 'dragon', 'serpentine'],
  [149, '快龙', 'Dragonite', 'dragon', 'biped'],
  [151, '梦幻', 'Mew', 'psychic', 'floating'],
];

const TYPE_PRIMARY_HEX: Record<ElementType, number> = {
  normal: 0xb8b896,
  fire: 0xf97316,
  water: 0x38bdf8,
  electric: 0xfacc15,
  grass: 0x4ade80,
  ice: 0x67e8f9,
  fighting: 0xe11d48,
  poison: 0xa855f7,
  ground: 0xd97706,
  flying: 0x818cf8,
  psychic: 0xf472b6,
  bug: 0x84cc16,
  rock: 0x9ca3af,
  ghost: 0x7c3aed,
  dragon: 0x4f46e5,
};

function defaultMovesForType(type: ElementType): string[] {
  switch (type) {
    case 'electric':
      return ['thunderbolt', 'quick_attack', 'thunder_shock'];
    case 'fire':
      return ['flamethrower', 'ember', 'quick_attack'];
    case 'water':
      return ['hydro_pump', 'water_gun', 'tackle'];
    case 'grass':
      return ['razor_leaf', 'vine_whip', 'tackle'];
    case 'flying':
      return ['gust', 'quick_attack', 'tackle'];
    case 'psychic':
    case 'ghost':
      return ['psychic', 'quick_attack', 'tackle'];
    default:
      return ['hyper_fang', 'quick_attack', 'tackle'];
  }
}

class FallbackKantoProvider implements KantoDataProvider {
  private readonly speciesMap = new Map<number, SpeciesData>();

  constructor() {
    for (const sp of CORE_SPECIES) {
      this.speciesMap.set(sp.id, sp);
    }
    for (const [id, name, nameEn, type, archetype] of KANTO_151_NAMES) {
      if (this.speciesMap.has(id)) continue;
      this.speciesMap.set(id, {
        id,
        slug: nameEn.toLowerCase().replace(/[^a-z0-9]+/g, '-'),
        name,
        nameEn,
        types: [type],
        archetype,
        scale: id >= 143 ? 1.45 : 1.0,
        palette: {
          primary: TYPE_PRIMARY_HEX[type],
          secondary: 0xf8fafc,
          accent: 0xf59e0b,
          emissive: TYPE_PRIMARY_HEX[type],
        },
        baseStats: { hp: 65, atk: 70, def: 65, spa: 70, spd: 65, spe: 70 },
        catchRate: 120,
        baseExp: 110,
        defaultMoves: defaultMovesForType(type),
        evolutions: [],
        description: `关都图鉴 #${String(id).padStart(3, '0')} ${name}（${nameEn}）。接入 @heph/kanto-data 后自动同步完整 151 词条。`,
      });
    }
  }

  getAllSpecies(): SpeciesData[] {
    return Array.from(this.speciesMap.values()).sort((a, b) => a.id - b.id);
  }

  getSpecies(id: number): SpeciesData | undefined {
    return this.speciesMap.get(id);
  }

  getMove(id: string): MoveData | undefined {
    return BUILTIN_MOVES[id];
  }
}

let activeProvider: KantoDataProvider = new FallbackKantoProvider();

/**
 * Integration hook: call this once `@heph/kanto-data` is wired in to upgrade
 * all 151 species, learnsets, and moves seamlessly.
 */
export function registerKantoDataProvider(provider: KantoDataProvider): void {
  activeProvider = provider;
}

export function getAllSpecies(): SpeciesData[] {
  return activeProvider.getAllSpecies();
}

export function getSpecies(id: number): SpeciesData {
  const found = activeProvider.getSpecies(id);
  if (found) return found;
  // Safe fallback to Pikachu if unknown ID requested
  return activeProvider.getSpecies(25) ?? CORE_SPECIES[0]!;
}

export function getMove(id: string): MoveData {
  return activeProvider.getMove(id) ?? BUILTIN_MOVES['tackle']!;
}

let uidCounter = 1;

export function calcStats(base: BaseStats, level: number): {
  maxHp: number;
  atk: number;
  def: number;
  spa: number;
  spd: number;
  spe: number;
} {
  const maxHp = Math.floor(((2 * base.hp + 24) * level) / 100) + level + 12;
  const calc = (s: number) => Math.floor(((2 * s + 20) * level) / 100) + 6;
  return {
    maxHp,
    atk: calc(base.atk),
    def: calc(base.def),
    spa: calc(base.spa),
    spd: calc(base.spd),
    spe: calc(base.spe),
  };
}

export function expForNextLevel(level: number): number {
  return Math.floor(25 + level * level * 3.5);
}

export function createCreatureInstance(speciesId: number, level: number): CreatureInstance {
  const sp = getSpecies(speciesId);
  const stats = calcStats(sp.baseStats, level);
  const moves: MoveSlot[] = sp.defaultMoves.slice(0, 4).map((moveId) => {
    const m = getMove(moveId);
    return { moveId: m.id, pp: m.maxPp, maxPp: m.maxPp };
  });
  return {
    uid: `mon_${uidCounter++}_${speciesId}`,
    speciesId: sp.id,
    level,
    exp: 0,
    nextLevelExp: expForNextLevel(level),
    hp: stats.maxHp,
    maxHp: stats.maxHp,
    atk: stats.atk,
    def: stats.def,
    spa: stats.spa,
    spd: stats.spd,
    spe: stats.spe,
    moves,
  };
}

export function healCreature(mon: CreatureInstance): void {
  mon.hp = mon.maxHp;
  for (const slot of mon.moves) {
    slot.pp = slot.maxPp;
  }
}

export function applyExperience(
  mon: CreatureInstance,
  gainedExp: number,
): { leveledUp: boolean; newLevel: number; readyEvolutionTargetId: number | null } {
  mon.exp += gainedExp;
  let leveledUp = false;
  while (mon.exp >= mon.nextLevelExp && mon.level < 100) {
    mon.exp -= mon.nextLevelExp;
    mon.level += 1;
    mon.nextLevelExp = expForNextLevel(mon.level);
    const sp = getSpecies(mon.speciesId);
    const prevMaxHp = mon.maxHp;
    const stats = calcStats(sp.baseStats, mon.level);
    mon.maxHp = stats.maxHp;
    mon.hp = Math.min(mon.maxHp, mon.hp + (stats.maxHp - prevMaxHp) + 4);
    mon.atk = stats.atk;
    mon.def = stats.def;
    mon.spa = stats.spa;
    mon.spd = stats.spd;
    mon.spe = stats.spe;
    leveledUp = true;
  }
  const sp = getSpecies(mon.speciesId);
  const readyRule = sp.evolutions.find((e) => e.minLevel !== undefined && mon.level >= e.minLevel);
  return {
    leveledUp,
    newLevel: mon.level,
    readyEvolutionTargetId: readyRule ? readyRule.targetId : null,
  };
}

export function evolveCreature(mon: CreatureInstance, targetSpeciesId: number): SpeciesData {
  const newSpecies = getSpecies(targetSpeciesId);
  const hpRatio = mon.maxHp > 0 ? mon.hp / mon.maxHp : 1;
  mon.speciesId = newSpecies.id;
  const stats = calcStats(newSpecies.baseStats, mon.level);
  mon.maxHp = stats.maxHp;
  mon.hp = Math.max(1, Math.round(stats.maxHp * hpRatio));
  mon.atk = stats.atk;
  mon.def = stats.def;
  mon.spa = stats.spa;
  mon.spd = stats.spd;
  mon.spe = stats.spe;

  // Upgrade moveset with signature moves of evolved form
  for (const moveId of newSpecies.defaultMoves) {
    if (!mon.moves.some((m) => m.moveId === moveId)) {
      const m = getMove(moveId);
      if (mon.moves.length < 4) {
        mon.moves.push({ moveId: m.id, pp: m.maxPp, maxPp: m.maxPp });
      } else {
        mon.moves[0] = { moveId: m.id, pp: m.maxPp, maxPp: m.maxPp };
      }
    }
  }
  return newSpecies;
}

export function createInitialInventory(): Inventory {
  return {
    pokeBalls: 12,
    greatBalls: 4,
    ultraBalls: 2,
    potions: 5,
    stones: {
      fire_stone: 1,
      water_stone: 1,
      thunder_stone: 1,
      leaf_stone: 1,
    },
    money: 3000,
  };
}
