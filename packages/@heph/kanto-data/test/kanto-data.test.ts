import { describe, expect, it } from 'vitest';
import {
  KANTO_ZONES,
  KANTO_ZONES_BY_ID,
  MOVES_BY_ID,
  MOVES_LIST,
  POKEDEX_151,
  POKEDEX_BY_ID,
  STORY_CHAPTERS,
  attemptCapture,
  calculateDamage,
  canEvolve,
  createPokemonInstance,
  evolvePokemon,
  findEvolutionTarget,
  getKantoZone,
  getSpecies,
  getTypeEffectiveness,
  grantExperience,
  healPokemon,
  rollWildEncounter,
} from '../src/index.js';

describe('@heph/kanto-data — Pokedex 151 integrity', () => {
  it('contains all 151 Gen 1 species consecutively from #001 Bulbasaur to #151 Mew', () => {
    expect(POKEDEX_151).toHaveLength(151);

    for (let i = 0; i < 151; i++) {
      const expectedId = i + 1;
      const species = POKEDEX_151[i]!;
      expect(species.id).toBe(expectedId);
      expect(POKEDEX_BY_ID[expectedId]).toBe(species);
      expect(species.nameZh.length).toBeGreaterThan(0);
      expect(species.nameEn.length).toBeGreaterThan(0);
      expect(species.types.length).toBeGreaterThanOrEqual(1);
      expect(species.types.length).toBeLessThanOrEqual(2);
      expect(species.catchRate).toBeGreaterThanOrEqual(3);
      expect(species.catchRate).toBeLessThanOrEqual(255);
      expect(species.expYield).toBeGreaterThan(0);

      const { hp, atk, def, spAtk, spDef, spd } = species.baseStats;
      expect(hp).toBeGreaterThan(0);
      expect(atk).toBeGreaterThan(0);
      expect(def).toBeGreaterThan(0);
      expect(spAtk).toBeGreaterThan(0);
      expect(spDef).toBeGreaterThan(0);
      expect(spd).toBeGreaterThan(0);

      expect(species.visual.scale).toBeGreaterThan(0);
      expect(species.visual.primaryColor).toMatch(/^#[0-9A-Fa-f]{6}$/);
      expect(species.visual.secondaryColor).toMatch(/^#[0-9A-Fa-f]{6}$/);
      expect(species.visual.accentColor).toMatch(/^#[0-9A-Fa-f]{6}$/);
    }

    expect(getSpecies(1).nameZh).toBe('妙蛙种子');
    expect(getSpecies(25).nameZh).toBe('皮卡丘');
    expect(getSpecies(150).nameZh).toBe('超梦');
    expect(getSpecies(151).nameZh).toBe('梦幻');
  });

  it('has valid evolution targets for every species', () => {
    for (const species of POKEDEX_151) {
      for (const evo of species.evolutions) {
        expect(evo.to).toBeGreaterThanOrEqual(1);
        expect(evo.to).toBeLessThanOrEqual(151);
        expect(evo.to).not.toBe(species.id);
        expect(POKEDEX_BY_ID[evo.to]).toBeDefined();
        if (evo.method === 'level') {
          expect(evo.level).toBeGreaterThanOrEqual(2);
          expect(evo.level).toBeLessThanOrEqual(100);
        }
      }
    }
  });

  it('has 48 classic moves and every species learnset references 3-4 valid moves', () => {
    expect(MOVES_LIST).toHaveLength(48);
    expect(Object.keys(MOVES_BY_ID)).toHaveLength(48);

    for (const species of POKEDEX_151) {
      expect(species.learnset.length).toBeGreaterThanOrEqual(3);
      expect(species.learnset.length).toBeLessThanOrEqual(4);
      const uniqueMoves = new Set(species.learnset);
      expect(uniqueMoves.size).toBe(species.learnset.length);

      for (const moveId of species.learnset) {
        expect(MOVES_BY_ID[moveId], `Missing move ${moveId} on #${species.id}`).toBeDefined();
      }
    }
  });
});

describe('@heph/kanto-data — Type effectiveness & battle engine', () => {
  it('computes single, dual, super-effective, resisted, and immune type multipliers', () => {
    expect(getTypeEffectiveness('fire', ['grass'])).toBe(2);
    expect(getTypeEffectiveness('water', ['fire'])).toBe(2);
    expect(getTypeEffectiveness('grass', ['water'])).toBe(2);
    expect(getTypeEffectiveness('electric', ['water', 'flying'])).toBe(4); // e.g. Gyarados
    expect(getTypeEffectiveness('water', ['rock', 'ground'])).toBe(4); // e.g. Onix
    expect(getTypeEffectiveness('fire', ['water', 'rock'])).toBe(0.25); // e.g. Omastar
    expect(getTypeEffectiveness('electric', ['ground'])).toBe(0);
    expect(getTypeEffectiveness('normal', ['ghost'])).toBe(0);
    expect(getTypeEffectiveness('ground', ['flying'])).toBe(0);
  });

  it('creates instances with Gen 1 stat scaling and full PP', () => {
    const pika = createPokemonInstance(25, 10);
    expect(pika.speciesId).toBe(25);
    expect(pika.level).toBe(10);
    expect(pika.maxHp).toBeGreaterThan(20);
    expect(pika.currentHp).toBe(pika.maxHp);
    expect(pika.moves).toHaveLength(4);
    expect(pika.moves[0]!.currentPp).toBe(pika.moves[0]!.maxPp);

    const highLevelPika = createPokemonInstance(25, 50);
    expect(highLevelPika.maxHp).toBeGreaterThan(pika.maxHp);
    expect(highLevelPika.stats.spd).toBeGreaterThan(pika.stats.spd);
  });

  it('calculates STAB, type effectiveness, critical hits, and immunities', () => {
    const charmander = createPokemonInstance(4, 15);
    const bulbasaur = createPokemonInstance(1, 15);
    const squirtle = createPokemonInstance(7, 15);
    const pikachu = createPokemonInstance(25, 15);
    const diglett = createPokemonInstance(50, 15);

    // Deterministic RNG returning 0.5 (hits, no crit, mid variance)
    const midRng = () => 0.5;
    const superHit = calculateDamage(charmander, bulbasaur, 'ember', midRng);
    const resistedHit = calculateDamage(charmander, squirtle, 'ember', midRng);
    expect(superHit.hit).toBe(true);
    expect(superHit.stab).toBe(true);
    expect(superHit.effectiveness).toBe(2);
    expect(superHit.effectivenessLabel).toBe('super-effective');
    expect(resistedHit.effectiveness).toBe(0.5);
    expect(resistedHit.effectivenessLabel).toBe('not-very-effective');
    expect(superHit.damage).toBeGreaterThan(resistedHit.damage * 2);

    // Immunity
    const immuneHit = calculateDamage(pikachu, diglett, 'thunder-shock', midRng);
    expect(immuneHit.hit).toBe(true);
    expect(immuneHit.damage).toBe(0);
    expect(immuneHit.effectiveness).toBe(0);
    expect(immuneHit.effectivenessLabel).toBe('immune');

    // Critical hit (roll 0.01 triggers crit after accuracy check)
    let callIdx = 0;
    const critRng = () => {
      const seq = [0.1, 0.01, 0.5];
      return seq[callIdx++] ?? 0.5;
    };
    const critHit = calculateDamage(charmander, bulbasaur, 'ember', critRng);
    expect(critHit.critical).toBe(true);
    expect(critHit.damage).toBeGreaterThan(superHit.damage);

    // Status move deals 0 damage
    const statusHit = calculateDamage(charmander, bulbasaur, 'growl', midRng);
    expect(statusHit.hit).toBe(true);
    expect(statusHit.damage).toBe(0);
  });

  it('evaluates capture formula with HP, status, and ball multipliers', () => {
    const wildPidgey = createPokemonInstance(16, 4);
    const fullHpRes = attemptCapture(wildPidgey, 1.0, () => 0.99);
    expect([1, 2, 3]).toContain(fullHpRes.shakes);

    // Lower HP increases capture probability
    const lowHpPidgey = { ...wildPidgey, currentHp: 1 };
    const lowHpRes = attemptCapture(lowHpPidgey, 1.0, () => 0.5);
    expect(lowHpRes.probability).toBeGreaterThanOrEqual(fullHpRes.probability);

    // Master ball always succeeds with 3 shakes
    const wildMewtwo = createPokemonInstance(150, 70);
    const masterRes = attemptCapture(wildMewtwo, 255, () => 0.999);
    expect(masterRes.caught).toBe(true);
    expect(masterRes.shakes).toBe(3);

    // Guaranteed catch when roll is 0
    const easyCatch = attemptCapture(wildPidgey, 1.0, () => 0.0);
    expect(easyCatch.caught).toBe(true);
    expect(easyCatch.shakes).toBe(3);
  });
});

describe('@heph/kanto-data — Evolution chains', () => {
  it('supports Charmander -> Charmeleon -> Charizard 3-stage level evolution', () => {
    let mon = createPokemonInstance(4, 15);
    expect(canEvolve(mon, { kind: 'level' })).toBe(false);

    // Level up to 16 -> Charmeleon (#5)
    mon = { ...mon, level: 16 };
    expect(canEvolve(mon, { kind: 'level' })).toBe(true);
    const stage2Id = findEvolutionTarget(mon, { kind: 'level' });
    expect(stage2Id).toBe(5);
    mon = evolvePokemon(mon, stage2Id!);
    expect(mon.speciesId).toBe(5);
    expect(getSpecies(mon.speciesId).nameZh).toBe('火恐龙');

    // Still cannot evolve at 35
    mon = { ...mon, level: 35 };
    expect(canEvolve(mon, { kind: 'level' })).toBe(false);

    // Level up to 36 -> Charizard (#6)
    mon = { ...mon, level: 36 };
    expect(canEvolve(mon, { kind: 'level' })).toBe(true);
    const stage3Id = findEvolutionTarget(mon, { kind: 'level' });
    expect(stage3Id).toBe(6);
    const charizard = evolvePokemon(mon, stage3Id!);
    expect(charizard.speciesId).toBe(6);
    expect(getSpecies(charizard.speciesId).nameZh).toBe('喷火龙');
    expect(getSpecies(charizard.speciesId).types).toEqual(['fire', 'flying']);
    expect(charizard.maxHp).toBeGreaterThan(mon.maxHp);
  });

  it('supports Eevee 3-way stone branching evolution (Vaporeon / Jolteon / Flareon)', () => {
    const eevee = createPokemonInstance(133, 25);

    expect(canEvolve(eevee, { kind: 'stone', item: 'water-stone' })).toBe(true);
    expect(findEvolutionTarget(eevee, { kind: 'stone', item: 'water-stone' })).toBe(134);
    const vaporeon = evolvePokemon(eevee, 134);
    expect(getSpecies(vaporeon.speciesId).nameZh).toBe('水伊布');

    expect(canEvolve(eevee, { kind: 'stone', item: 'thunder-stone' })).toBe(true);
    expect(findEvolutionTarget(eevee, { kind: 'stone', item: 'thunder-stone' })).toBe(135);
    const jolteon = evolvePokemon(eevee, 135);
    expect(getSpecies(jolteon.speciesId).nameZh).toBe('雷伊布');

    expect(canEvolve(eevee, { kind: 'stone', item: 'fire-stone' })).toBe(true);
    expect(findEvolutionTarget(eevee, { kind: 'stone', item: 'fire-stone' })).toBe(136);
    const flareon = evolvePokemon(eevee, 136);
    expect(getSpecies(flareon.speciesId).nameZh).toBe('火伊布');

    // Leaf stone does not evolve Eevee in Gen 1
    expect(canEvolve(eevee, { kind: 'stone', item: 'leaf-stone' })).toBe(false);
    expect(() => evolvePokemon(eevee, 25)).toThrow();
  });

  it('supports stone evolution (Pikachu -> Raichu) and trade/link-cable evolution (Gastly -> Haunter -> Gengar)', () => {
    const pikachu = createPokemonInstance(25, 20);
    expect(canEvolve(pikachu, { kind: 'stone', item: 'thunder-stone' })).toBe(true);
    const raichu = evolvePokemon(pikachu, 26);
    expect(getSpecies(raichu.speciesId).nameZh).toBe('雷丘');

    let gastly = createPokemonInstance(92, 25);
    expect(canEvolve(gastly, { kind: 'level' })).toBe(true);
    const haunter = evolvePokemon(gastly, 93);
    expect(getSpecies(haunter.speciesId).nameZh).toBe('鬼斯通');
    expect(canEvolve(haunter, { kind: 'trade' })).toBe(true);
    expect(canEvolve(haunter, { kind: 'stone', item: 'link-cable' })).toBe(true);
    const gengar = evolvePokemon(haunter, 94);
    expect(getSpecies(gengar.speciesId).nameZh).toBe('耿鬼');
  });

  it('grants experience, levels up, and heals cleanly', () => {
    const squirtle = createPokemonInstance(7, 5);
    const damaged = { ...squirtle, currentHp: 5, status: 'poison' as const };
    const { pokemon: leveled, levelsGained } = grantExperience(damaged, 500);
    expect(levelsGained).toBeGreaterThan(0);
    expect(leveled.level).toBeGreaterThan(5);

    const healed = healPokemon(leveled);
    expect(healed.currentHp).toBe(healed.maxHp);
    expect(healed.status).toBe('none');
  });
});

describe('@heph/kanto-data — Kanto story chapters & zones', () => {
  it('validates all Kanto zones, encounter tables, and story progression from Pallet Town to Indigo Plateau', () => {
    expect(KANTO_ZONES.length).toBeGreaterThanOrEqual(10);
    expect(STORY_CHAPTERS.length).toBeGreaterThanOrEqual(8);

    for (const zone of KANTO_ZONES) {
      for (const connectedId of zone.connectedZones) {
        expect(KANTO_ZONES_BY_ID[connectedId]).toBeDefined();
      }
      for (const enc of zone.encounters) {
        expect(POKEDEX_BY_ID[enc.speciesId]).toBeDefined();
        expect(enc.minLevel).toBeGreaterThanOrEqual(1);
        expect(enc.maxLevel).toBeGreaterThanOrEqual(enc.minLevel);
        expect(enc.weight).toBeGreaterThan(0);
      }
    }

    for (let i = 0; i < STORY_CHAPTERS.length; i++) {
      const ch = STORY_CHAPTERS[i]!;
      expect(ch.chapterNumber).toBe(i + 1);
      expect(KANTO_ZONES_BY_ID[ch.zoneId]).toBeDefined();
      for (const unlockId of ch.unlocksZones) {
        expect(KANTO_ZONES_BY_ID[unlockId]).toBeDefined();
      }
      if (ch.bossTeam) {
        for (const member of ch.bossTeam) {
          expect(POKEDEX_BY_ID[member.speciesId]).toBeDefined();
        }
      }
    }

    // Route 1 wild encounters include Pidgey / Rattata / Caterpie / Spearow
    const route1 = getKantoZone('route-1');
    const route1Species = route1.encounters.map((e) => e.speciesId);
    expect(route1Species).toEqual(expect.arrayContaining([16, 19, 10, 21]));
    const rolled = rollWildEncounter(route1, () => 0.1);
    expect(rolled).not.toBeNull();
    expect(route1Species).toContain(rolled!.speciesId);
  });
});
