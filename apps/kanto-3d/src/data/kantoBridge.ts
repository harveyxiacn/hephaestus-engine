import {
  POKEDEX_151,
  MOVES_LIST,
  type SpeciesDef,
  type MoveDef,
  type EvolutionRule as KantoEvoRule,
  type ElementType as KantoElementType,
  type MoveVfxKind,
} from '@heph/kanto-data';
import {
  registerKantoDataProvider,
  type ElementType,
  type EvolutionRule,
  type EvolutionStone,
  type MoveData,
  type MoveVfxKey,
  type SpeciesData,
} from './adapter';

const GEN1_TYPE_SET = new Set<ElementType>([
  'normal',
  'fire',
  'water',
  'electric',
  'grass',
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
]);

function mapType(t: KantoElementType): ElementType {
  if (GEN1_TYPE_SET.has(t as ElementType)) return t as ElementType;
  if (t === 'steel') return 'rock';
  if (t === 'dark') return 'ghost';
  return 'normal';
}

function hexToNumber(hex: string | undefined, fallback: number): number {
  if (!hex) return fallback;
  const cleaned = hex.replace(/^#/, '');
  const parsed = Number.parseInt(cleaned, 16);
  return Number.isFinite(parsed) ? parsed : fallback;
}

function mapVfx(id: string, kind: MoveVfxKind): MoveVfxKey {
  if (id === 'thunderbolt' || id === 'thunder') return 'thunderbolt';
  if (id === 'thunder-shock' || id === 'thunder_shock') return 'thunder_shock';
  if (id === 'flamethrower') return 'flamethrower';
  if (id === 'fire-blast' || id === 'fire_blast') return 'fire_blast';
  if (id === 'ember') return 'ember';
  if (id === 'hydro-pump' || id === 'hydro_pump' || id === 'surf') return 'hydro_pump';
  if (id === 'water-gun' || id === 'water_gun' || id === 'bubble-beam') return 'water_gun';
  if (id === 'vine-whip' || id === 'vine_whip') return 'vine_whip';
  if (id === 'razor-leaf' || id === 'razor_leaf' || id === 'solar-beam') return 'razor_leaf';
  if (id === 'psychic' || id === 'confusion') return 'psychic';
  if (id === 'gust' || id === 'wing-attack' || id === 'fly') return 'gust';
  if (id === 'hyper-fang' || id === 'hyper_fang' || id === 'bite') return 'hyper_fang';
  if (id === 'quick-attack' || id === 'quick_attack') return 'quick_attack';
  switch (kind) {
    case 'bolt':
      return 'thunderbolt';
    case 'flame':
      return 'flamethrower';
    case 'water':
    case 'ice':
      return 'hydro_pump';
    case 'leaf':
      return 'razor_leaf';
    case 'psychic':
    case 'ghost':
    case 'poison':
    case 'dragon':
      return 'psychic';
    case 'wind':
      return 'gust';
    case 'slash':
      return 'hyper_fang';
    case 'beam':
      return 'thunderbolt';
    default:
      return 'tackle';
  }
}

function mapStone(item: string): EvolutionStone | undefined {
  switch (item) {
    case 'fire-stone':
      return 'fire_stone';
    case 'water-stone':
      return 'water_stone';
    case 'thunder-stone':
      return 'thunder_stone';
    case 'leaf-stone':
      return 'leaf_stone';
    case 'moon-stone':
      return 'leaf_stone';
    default:
      return undefined;
  }
}

function mapEvolution(rule: KantoEvoRule): EvolutionRule {
  if (rule.method === 'level') {
    return { targetId: rule.to, minLevel: rule.level };
  }
  if (rule.method === 'stone') {
    const stone = mapStone(rule.item);
    return stone ? { targetId: rule.to, stone } : { targetId: rule.to, minLevel: 20 };
  }
  return { targetId: rule.to, minLevel: 28 };
}

function toMoveData(m: MoveDef): MoveData {
  return {
    id: m.id,
    name: m.nameZh,
    nameEn: m.nameEn,
    type: mapType(m.type),
    category: m.category,
    power: m.power,
    accuracy: m.accuracy,
    maxPp: m.pp,
    priority: m.priority,
    vfx: mapVfx(m.id, m.vfx),
    description: m.descriptionZh,
  };
}

function toSpeciesData(s: SpeciesDef): SpeciesData {
  const slug = s.nameEn.toLowerCase().replace(/[^a-z0-9]+/g, '_');
  return {
    id: s.id,
    slug,
    name: s.nameZh,
    nameEn: s.nameEn,
    types: s.types.map(mapType),
    archetype: s.visual.archetype,
    scale: s.visual.scale,
    palette: {
      primary: hexToNumber(s.visual.primaryColor, 0xd8a86a),
      secondary: hexToNumber(s.visual.secondaryColor, 0xf2e8cf),
      accent: hexToNumber(s.visual.accentColor, 0x3b82f6),
      emissive: s.visual.emissiveColor ? hexToNumber(s.visual.emissiveColor, 0xffaa33) : undefined,
    },
    baseStats: {
      hp: s.baseStats.hp,
      atk: s.baseStats.atk,
      def: s.baseStats.def,
      spa: s.baseStats.spAtk,
      spd: s.baseStats.spDef,
      spe: s.baseStats.spd,
    },
    catchRate: s.catchRate,
    baseExp: s.expYield,
    defaultMoves: [...s.learnset],
    evolutions: s.evolutions.map(mapEvolution),
    description: `#${String(s.id).padStart(3, '0')} ${s.nameZh}（${s.nameEn}）`,
  };
}

export function initFullKanto151Provider(): void {
  const speciesList = POKEDEX_151.map(toSpeciesData);
  const speciesById = new Map<number, SpeciesData>(speciesList.map((s) => [s.id, s]));
  const movesById = new Map<string, MoveData>(MOVES_LIST.map((m) => [m.id, toMoveData(m)]));

  registerKantoDataProvider({
    getAllSpecies: () => speciesList,
    getSpecies: (id) => speciesById.get(id),
    getMove: (id) => movesById.get(id),
  });
}
