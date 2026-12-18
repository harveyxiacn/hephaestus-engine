/**
 * Core type definitions for the Kanto 151 Pokedex, moves, battle engine,
 * capture/evolution mechanics, procedural 3D visual genomes, and story zones.
 */

export type ElementType =
  | 'normal'
  | 'fire'
  | 'water'
  | 'grass'
  | 'electric'
  | 'ice'
  | 'fighting'
  | 'poison'
  | 'ground'
  | 'flying'
  | 'psychic'
  | 'bug'
  | 'rock'
  | 'ghost'
  | 'dragon'
  | 'dark'
  | 'steel'
  | 'fairy';

export const GEN1_ELEMENT_TYPES: readonly ElementType[] = [
  'normal',
  'fire',
  'water',
  'grass',
  'electric',
  'ice',
  'fighting',
  'poison',
  'ground',
  'flying',
  'psychic',
  'bug',
  'rock',
  'ghost',
  'dragon',
] as const;

export const ALL_ELEMENT_TYPES: readonly ElementType[] = [
  ...GEN1_ELEMENT_TYPES,
  'dark',
  'steel',
  'fairy',
] as const;

export const ELEMENT_TYPE_NAMES_ZH: Readonly<Record<ElementType, string>> = {
  normal: '一般',
  fire: '火',
  water: '水',
  grass: '草',
  electric: '电',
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
  dark: '恶',
  steel: '钢',
  fairy: '妖精',
};

export const ELEMENT_TYPE_COLORS: Readonly<Record<ElementType, string>> = {
  normal: '#A8A77A',
  fire: '#EE8130',
  water: '#6390F0',
  grass: '#7AC74C',
  electric: '#F7D02C',
  ice: '#96D9D6',
  fighting: '#C22E28',
  poison: '#A33EA1',
  ground: '#E2BF65',
  flying: '#A98FF3',
  psychic: '#F95587',
  bug: '#A6B91A',
  rock: '#B6A136',
  ghost: '#735797',
  dragon: '#6F35FC',
  dark: '#705746',
  steel: '#B7B7CE',
  fairy: '#D685AD',
};

export interface BaseStats {
  readonly hp: number;
  readonly atk: number;
  readonly def: number;
  readonly spAtk: number;
  readonly spDef: number;
  readonly spd: number;
}

export type EvolutionItem =
  | 'fire-stone'
  | 'water-stone'
  | 'thunder-stone'
  | 'leaf-stone'
  | 'moon-stone'
  | 'link-cable';

export const EVOLUTION_ITEM_NAMES_ZH: Readonly<Record<EvolutionItem, string>> = {
  'fire-stone': '火之石',
  'water-stone': '水之石',
  'thunder-stone': '雷之石',
  'leaf-stone': '叶之石',
  'moon-stone': '月之石',
  'link-cable': '联系绳',
};

export type EvolutionRule =
  | { readonly to: number; readonly method: 'level'; readonly level: number }
  | { readonly to: number; readonly method: 'stone'; readonly item: Exclude<EvolutionItem, 'link-cable'> }
  | { readonly to: number; readonly method: 'trade'; readonly item?: 'link-cable' };

export type EvolutionTrigger =
  | { readonly kind: 'level'; readonly level?: number }
  | { readonly kind: 'stone'; readonly item: EvolutionItem }
  | { readonly kind: 'trade' };

export type MoveCategory = 'physical' | 'special' | 'status';

export type MoveVfxKind =
  | 'impact'
  | 'slash'
  | 'beam'
  | 'flame'
  | 'water'
  | 'bolt'
  | 'leaf'
  | 'ice'
  | 'psychic'
  | 'poison'
  | 'rock'
  | 'quake'
  | 'wind'
  | 'ghost'
  | 'dragon'
  | 'buff'
  | 'debuff'
  | 'status';

export interface MoveDef {
  readonly id: string;
  readonly nameZh: string;
  readonly nameEn: string;
  readonly type: ElementType;
  readonly category: MoveCategory;
  readonly power: number;
  readonly accuracy: number;
  readonly pp: number;
  readonly priority?: number;
  readonly critRateStage?: number;
  readonly vfx: MoveVfxKind;
  readonly descriptionZh: string;
}

export type CreatureArchetype =
  | 'biped'
  | 'quadruped'
  | 'avian'
  | 'serpentine'
  | 'bulb'
  | 'aquatic'
  | 'floating'
  | 'insect';

export interface CreatureVisualGenome {
  readonly archetype: CreatureArchetype;
  readonly primaryColor: string;
  readonly secondaryColor: string;
  readonly accentColor: string;
  readonly scale: number;
  readonly hasWings?: boolean;
  readonly hasFlameTail?: boolean;
  readonly hasShell?: boolean;
  readonly hasHorn?: boolean;
  readonly emissiveColor?: string;
}

export interface SpeciesDef {
  readonly id: number;
  readonly nameZh: string;
  readonly nameEn: string;
  readonly types: readonly [ElementType] | readonly [ElementType, ElementType];
  readonly baseStats: BaseStats;
  readonly catchRate: number;
  readonly expYield: number;
  readonly evolutions: readonly EvolutionRule[];
  readonly learnset: readonly string[];
  readonly visual: CreatureVisualGenome;
}

export interface PokemonMoveSlot {
  moveId: string;
  currentPp: number;
  maxPp: number;
}

export type StatusCondition = 'none' | 'burn' | 'freeze' | 'paralysis' | 'poison' | 'sleep';

export interface PokemonInstance {
  uid: string;
  speciesId: number;
  nickname?: string;
  level: number;
  exp: number;
  nextLevelExp: number;
  maxHp: number;
  currentHp: number;
  stats: {
    atk: number;
    def: number;
    spAtk: number;
    spDef: number;
    spd: number;
  };
  moves: PokemonMoveSlot[];
  status: StatusCondition;
  isShiny?: boolean;
}

export type EffectivenessLabel = 'immune' | 'not-very-effective' | 'neutral' | 'super-effective';

export interface DamageResult {
  readonly hit: boolean;
  readonly damage: number;
  readonly critical: boolean;
  readonly stab: boolean;
  readonly effectiveness: number;
  readonly effectivenessLabel: EffectivenessLabel;
}

export interface CaptureResult {
  readonly shakes: 1 | 2 | 3;
  readonly caught: boolean;
  readonly probability: number;
}

export interface BattleLogEntry {
  readonly turn: number;
  readonly actor: 'player' | 'enemy' | 'system';
  readonly kind:
    | 'move'
    | 'damage'
    | 'miss'
    | 'crit'
    | 'effectiveness'
    | 'capture'
    | 'faint'
    | 'exp'
    | 'level-up'
    | 'evolve'
    | 'info';
  readonly messageZh: string;
  readonly moveId?: string;
  readonly damage?: number;
  readonly effectiveness?: number;
}

export interface EncounterEntry {
  readonly speciesId: number;
  readonly minLevel: number;
  readonly maxLevel: number;
  readonly weight: number;
}

export interface KantoZone {
  readonly id: string;
  readonly nameZh: string;
  readonly nameEn: string;
  readonly kind: 'town' | 'route' | 'dungeon' | 'gym' | 'league';
  readonly descriptionZh: string;
  readonly hasPokeCenter: boolean;
  readonly hasPokeMart: boolean;
  readonly badgeId?: string;
  readonly gymLeaderZh?: string;
  readonly recommendedLevel: number;
  readonly encounters: readonly EncounterEntry[];
  readonly connectedZones: readonly string[];
}

export interface StoryChapter {
  readonly id: string;
  readonly chapterNumber: number;
  readonly titleZh: string;
  readonly zoneId: string;
  readonly summaryZh: string;
  readonly objectiveZh: string;
  readonly keyNpcsZh: readonly string[];
  readonly rewardBadgeZh?: string;
  readonly unlocksZones: readonly string[];
  readonly bossTeam?: readonly { readonly speciesId: number; readonly level: number }[];
}
