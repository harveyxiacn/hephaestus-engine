import { getEffectivenessLabel, getMove, getTypeEffectiveness } from './moves.js';
import { getSpecies } from './pokedex151.js';
import type {
  CaptureResult,
  DamageResult,
  EvolutionRule,
  EvolutionTrigger,
  MoveDef,
  PokemonInstance,
  PokemonMoveSlot,
} from './types.js';

export type RngFn = () => number;

const DEFAULT_DV = 15;
let uidCounter = 1;

export function expForLevel(level: number): number {
  const clamped = Math.max(1, Math.min(100, Math.floor(level)));
  return clamped * clamped * clamped;
}

export function calcMaxHp(baseHp: number, level: number, dv = DEFAULT_DV): number {
  return Math.floor(((2 * baseHp + dv) * level) / 100) + level + 10;
}

export function calcStat(baseStat: number, level: number, dv = DEFAULT_DV): number {
  return Math.floor(((2 * baseStat + dv) * level) / 100) + 5;
}

export interface CreatePokemonOptions {
  readonly uid?: string;
  readonly nickname?: string;
  readonly isShiny?: boolean;
  readonly dv?: number;
}

/**
 * Creates a live Pokemon instance using Gen 1 base-stat formulas and move PP.
 */
export function createPokemonInstance(
  speciesId: number,
  level: number,
  options: CreatePokemonOptions = {},
): PokemonInstance {
  const species = getSpecies(speciesId);
  const clampedLevel = Math.max(1, Math.min(100, Math.floor(level)));
  const dv = options.dv ?? DEFAULT_DV;

  const maxHp = calcMaxHp(species.baseStats.hp, clampedLevel, dv);
  const moves: PokemonMoveSlot[] = species.learnset.slice(0, 4).map((moveId) => {
    const move = getMove(moveId);
    return {
      moveId: move.id,
      currentPp: move.pp,
      maxPp: move.pp,
    };
  });

  const instance: PokemonInstance = {
    uid: options.uid ?? `pkmn-${species.id}-${uidCounter++}`,
    speciesId: species.id,
    level: clampedLevel,
    exp: expForLevel(clampedLevel),
    nextLevelExp: expForLevel(Math.min(100, clampedLevel + 1)),
    maxHp,
    currentHp: maxHp,
    stats: {
      atk: calcStat(species.baseStats.atk, clampedLevel, dv),
      def: calcStat(species.baseStats.def, clampedLevel, dv),
      spAtk: calcStat(species.baseStats.spAtk, clampedLevel, dv),
      spDef: calcStat(species.baseStats.spDef, clampedLevel, dv),
      spd: calcStat(species.baseStats.spd, clampedLevel, dv),
    },
    moves,
    status: 'none',
  };

  if (options.nickname !== undefined) {
    instance.nickname = options.nickname;
  }
  if (options.isShiny !== undefined) {
    instance.isShiny = options.isShiny;
  }

  return instance;
}

/**
 * Calculates Gen 1 inspired battle damage with STAB, type effectiveness, and critical hits.
 */
export function calculateDamage(
  attacker: PokemonInstance,
  defender: PokemonInstance,
  moveOrId: MoveDef | string,
  rng: RngFn = Math.random,
): DamageResult {
  const move = typeof moveOrId === 'string' ? getMove(moveOrId) : moveOrId;
  const attackerSpecies = getSpecies(attacker.speciesId);
  const defenderSpecies = getSpecies(defender.speciesId);

  const stab = attackerSpecies.types.includes(move.type);
  const effectiveness = getTypeEffectiveness(move.type, defenderSpecies.types);
  const effectivenessLabel = getEffectivenessLabel(effectiveness);

  // Accuracy check (0 means never-miss)
  if (move.accuracy > 0 && rng() * 100 >= move.accuracy) {
    return {
      hit: false,
      damage: 0,
      critical: false,
      stab,
      effectiveness,
      effectivenessLabel,
    };
  }

  // Status moves deal no direct damage
  if (move.category === 'status' || move.power <= 0) {
    return {
      hit: true,
      damage: 0,
      critical: false,
      stab,
      effectiveness: 1,
      effectivenessLabel: 'neutral',
    };
  }

  // Type immunity
  if (effectiveness === 0) {
    return {
      hit: true,
      damage: 0,
      critical: false,
      stab,
      effectiveness: 0,
      effectivenessLabel: 'immune',
    };
  }

  // Critical hit chance (Gen 1 high-crit moves get 25%, standard 6.25%)
  const critChance = (move.critRateStage ?? 0) > 0 ? 0.25 : 1 / 16;
  const critical = rng() < critChance;
  const critMultiplier = critical ? 1.5 : 1;

  const atkStat = move.category === 'physical' ? attacker.stats.atk : attacker.stats.spAtk;
  const defStat = Math.max(1, move.category === 'physical' ? defender.stats.def : defender.stats.spDef);

  const baseDamage =
    Math.floor(
      (Math.floor((2 * attacker.level) / 5 + 2) * move.power * (atkStat / defStat)) / 50,
    ) + 2;

  const stabMultiplier = stab ? 1.5 : 1;
  const variance = 0.85 + rng() * 0.15;

  const rawDamage = baseDamage * stabMultiplier * effectiveness * critMultiplier * variance;
  const damage = Math.max(1, Math.floor(rawDamage));

  return {
    hit: true,
    damage,
    critical,
    stab,
    effectiveness,
    effectivenessLabel,
  };
}

/**
 * Attempts to capture a wild Pokemon using a Pokeball multiplier.
 * Pokeball: 1.0, Great Ball: 1.5, Ultra Ball: 2.0, Master Ball: 255.
 */
export function attemptCapture(
  wildTarget: PokemonInstance,
  ballMultiplier = 1.0,
  rng: RngFn = Math.random,
): CaptureResult {
  if (ballMultiplier >= 255) {
    return { shakes: 3, caught: true, probability: 1 };
  }

  const species = getSpecies(wildTarget.speciesId);
  const maxHp = Math.max(1, wildTarget.maxHp);
  const currentHp = Math.max(1, Math.min(maxHp, wildTarget.currentHp));

  let statusBonus = 1.0;
  if (wildTarget.status === 'sleep' || wildTarget.status === 'freeze') {
    statusBonus = 1.5;
  } else if (
    wildTarget.status === 'paralysis' ||
    wildTarget.status === 'burn' ||
    wildTarget.status === 'poison'
  ) {
    statusBonus = 1.2;
  }

  const modifiedCatchRate =
    (((3 * maxHp - 2 * currentHp) * species.catchRate * ballMultiplier) / (3 * maxHp)) *
    statusBonus;

  const probability = Math.max(0.02, Math.min(1, modifiedCatchRate / 255));
  const roll = rng();

  if (roll < probability) {
    return { shakes: 3, caught: true, probability };
  }

  // Compute how close the roll was to determine 1, 2, or 3 shakes before breaking free
  const missRatio = (roll - probability) / Math.max(0.0001, 1 - probability);
  const shakes: 1 | 2 | 3 = missRatio < 0.25 ? 3 : missRatio < 0.6 ? 2 : 1;

  return { shakes, caught: false, probability };
}

/**
 * Finds all matching evolution rules for a Pokemon instance given a trigger.
 */
export function getMatchingEvolutions(
  inst: PokemonInstance,
  trigger: EvolutionTrigger,
): readonly EvolutionRule[] {
  const species = getSpecies(inst.speciesId);
  const effectiveLevel = trigger.kind === 'level' ? (trigger.level ?? inst.level) : inst.level;

  return species.evolutions.filter((rule) => {
    if (trigger.kind === 'level') {
      return rule.method === 'level' && effectiveLevel >= rule.level;
    }
    if (trigger.kind === 'stone') {
      if (trigger.item === 'link-cable') {
        return rule.method === 'trade';
      }
      return rule.method === 'stone' && rule.item === trigger.item;
    }
    return rule.method === 'trade';
  });
}

/**
 * Returns true if the Pokemon instance can evolve under the given trigger.
 */
export function canEvolve(inst: PokemonInstance, trigger: EvolutionTrigger): boolean {
  return getMatchingEvolutions(inst, trigger).length > 0;
}

/**
 * Returns the first matching evolution target species id, or null if none matches.
 */
export function findEvolutionTarget(inst: PokemonInstance, trigger: EvolutionTrigger): number | null {
  const match = getMatchingEvolutions(inst, trigger)[0];
  return match ? match.to : null;
}

/**
 * Evolves a Pokemon instance into a valid target species from its evolution list.
 * Preserves HP delta, level, exp, status, and updates stats and learnset.
 */
export function evolvePokemon(inst: PokemonInstance, targetId: number): PokemonInstance {
  const currentSpecies = getSpecies(inst.speciesId);
  const isValidTarget = currentSpecies.evolutions.some((rule) => rule.to === targetId);
  if (!isValidTarget) {
    throw new Error(
      `Invalid evolution: #${currentSpecies.id} (${currentSpecies.nameZh}) cannot evolve into #${targetId}`,
    );
  }

  const nextSpecies = getSpecies(targetId);
  const newMaxHp = calcMaxHp(nextSpecies.baseStats.hp, inst.level);
  const hpGain = Math.max(0, newMaxHp - inst.maxHp);
  const newCurrentHp =
    inst.currentHp <= 0 ? 0 : Math.min(newMaxHp, inst.currentHp + hpGain);

  // Merge existing moves with signature moves from the evolved species (up to 4)
  const moves: PokemonMoveSlot[] = inst.moves.map((slot) => ({ ...slot }));
  for (const moveId of nextSpecies.learnset) {
    if (moves.length >= 4) break;
    if (!moves.some((m) => m.moveId === moveId)) {
      const move = getMove(moveId);
      moves.push({ moveId: move.id, currentPp: move.pp, maxPp: move.pp });
    }
  }

  return {
    ...inst,
    speciesId: nextSpecies.id,
    maxHp: newMaxHp,
    currentHp: newCurrentHp,
    stats: {
      atk: calcStat(nextSpecies.baseStats.atk, inst.level),
      def: calcStat(nextSpecies.baseStats.def, inst.level),
      spAtk: calcStat(nextSpecies.baseStats.spAtk, inst.level),
      spDef: calcStat(nextSpecies.baseStats.spDef, inst.level),
      spd: calcStat(nextSpecies.baseStats.spd, inst.level),
    },
    moves,
  };
}

/**
 * Grants experience points, handling one or more level-ups and recalculating stats.
 */
export function grantExperience(
  inst: PokemonInstance,
  expGain: number,
): { readonly pokemon: PokemonInstance; readonly levelsGained: number } {
  const species = getSpecies(inst.speciesId);
  let level = inst.level;
  let exp = inst.exp + Math.max(0, Math.floor(expGain));
  let levelsGained = 0;

  while (level < 100 && exp >= expForLevel(level + 1)) {
    level += 1;
    levelsGained += 1;
  }

  if (levelsGained === 0) {
    return {
      pokemon: { ...inst, exp },
      levelsGained: 0,
    };
  }

  const newMaxHp = calcMaxHp(species.baseStats.hp, level);
  const hpGain = Math.max(0, newMaxHp - inst.maxHp);
  const newCurrentHp = inst.currentHp <= 0 ? 0 : Math.min(newMaxHp, inst.currentHp + hpGain);

  return {
    pokemon: {
      ...inst,
      level,
      exp,
      nextLevelExp: expForLevel(Math.min(100, level + 1)),
      maxHp: newMaxHp,
      currentHp: newCurrentHp,
      stats: {
        atk: calcStat(species.baseStats.atk, level),
        def: calcStat(species.baseStats.def, level),
        spAtk: calcStat(species.baseStats.spAtk, level),
        spDef: calcStat(species.baseStats.spDef, level),
        spd: calcStat(species.baseStats.spd, level),
      },
    },
    levelsGained,
  };
}

/**
 * Restores a Pokemon's HP, PP, and status condition (Pokemon Center heal).
 */
export function healPokemon(inst: PokemonInstance): PokemonInstance {
  return {
    ...inst,
    currentHp: inst.maxHp,
    status: 'none',
    moves: inst.moves.map((slot) => ({ ...slot, currentPp: slot.maxPp })),
  };
}
