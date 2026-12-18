import './ui/styles.css';
import { initFullKanto151Provider } from './data/kantoBridge';
import { KantoRenderer, type WeatherMode } from './engine/renderer';

initFullKanto151Provider();
import { KantoWorld, type InteractableHint, type KantoZoneId } from './world/kantoWorld';
import { BattleController } from './battle/battleScene';
import { KantoHUD } from './ui/hud';
import {
  createCreatureInstance,
  createInitialInventory,
  getSpecies,
  healCreature,
  type CreatureInstance,
  type EvolutionStone,
} from './data/adapter';

function bootstrap(): void {
  const viewport = document.getElementById('viewport');
  const hudRoot = document.getElementById('hud-root');
  if (!viewport || !hudRoot) {
    throw new Error('Missing #viewport or #hud-root mount elements');
  }

  const renderer = new KantoRenderer(viewport);
  const world = new KantoWorld(renderer);

  const party: CreatureInstance[] = [];
  const inventory = createInitialInventory();
  const caughtSpecies = new Set<number>();
  const seenSpecies = new Set<number>([25, 4, 7, 1, 16, 19]);

  let bannerText = '';
  let bannerColor = '#38bdf8';
  let lastZone: KantoZoneId = world.getCurrentZone();
  let lastInteractId: string | null = null;

  const getFirstHealthyMon = (): CreatureInstance | null => {
    const alive = party.find((m) => m.hp > 0);
    if (alive) return alive;
    if (party[0]) {
      healCreature(party[0]);
      return party[0];
    }
    return null;
  };

  const addStarter = (speciesId: number, level = 12): void => {
    const mon = createCreatureInstance(speciesId, level);
    party.push(mon);
    caughtSpecies.add(speciesId);
    seenSpecies.add(speciesId);
  };

  let hud: KantoHUD;

  const battle = new BattleController(renderer, {
    onBanner: (text, color) => {
      bannerText = text;
      bannerColor = color ?? '#38bdf8';
    },
    onLog: (msg) => {
      hud.pushToast(msg);
    },
    onDamagePopup: (ev) => {
      hud.spawnDamagePopup(ev);
    },
    onStateChanged: () => {
      renderHudNow();
    },
    onScreenTint: (css) => {
      hud.setScreenTint(css);
    },
    onBattleEnded: (result, capturedMon) => {
      world.ashRig.root.visible = true;
      world.followerRig.root.visible = true;
      hud.switchDrawerOpen = false;
      if (result === 'captured' && capturedMon) {
        if (party.length < 6) {
          party.push(capturedMon);
        }
        caughtSpecies.add(capturedMon.speciesId);
      } else if (result === 'defeat') {
        for (const m of party) healCreature(m);
        world.teleport('viridian');
        hud.pushToast('全队已紧急送往常磐市精灵中心恢复满血！');
      }
      if (party[0]) {
        world.setFollowerSpecies(party[0].speciesId);
      }
      renderHudNow();
    },
  });

  const startEncounter = (speciesId?: number, level?: number): void => {
    if (battle.active || hud.activeModal !== 'none') return;
    const lead = getFirstHealthyMon();
    if (!lead) {
      hud.activeModal = 'oak';
      renderHudNow();
      return;
    }
    world.ashRig.root.visible = false;
    world.followerRig.root.visible = false;
    battle.startWildBattle(world.playerPos, lead, speciesId, level);
    if (battle.enemyMon) {
      seenSpecies.add(battle.enemyMon.speciesId);
    }
    renderHudNow();
  };

  const handleInteract = (): void => {
    if (battle.active) return;
    const hint = world.getNearbyInteractable();
    if (!hint) return;
    if (hint.id === 'poke_center') {
      for (const mon of party) healCreature(mon);
      world.triggerHealVfx();
      hud.pushToast('精灵中心：全队 HP 与技能 PP 已恢复至 100%！');
      renderHudNow();
    } else if (hint.id === 'poke_mart') {
      hud.activeModal = 'mart';
      renderHudNow();
    } else if (hint.id === 'oak_lab') {
      hud.activeModal = 'oak';
      renderHudNow();
    } else if (hint.id === 'tall_grass') {
      startEncounter();
    }
  };

  hud = new KantoHUD(hudRoot, {
    onSelectStarter: (speciesId) => {
      party.length = 0;
      addStarter(speciesId, 12);
      world.setFollowerSpecies(speciesId);
      hud.pushToast(`获得了初始伙伴 ${getSpecies(speciesId).name}！北上 1 号道路探索草丛吧！`);
      renderHudNow();
    },
    onSelectAllStarters: () => {
      party.length = 0;
      addStarter(25, 14); // 黄版皮卡丘
      addStarter(4, 15); // 小火龙（升级即可进化火恐龙/喷火龙）
      addStarter(7, 15); // 杰尼龟
      addStarter(1, 15); // 妙蛙种子
      world.setFollowerSpecies(25);
      hud.pushToast('测试模式已激活：皮卡丘、小火龙、杰尼龟、妙蛙种子全部入队！');
      renderHudNow();
    },
    onSetWeather: (mode: WeatherMode) => {
      renderer.setWeather(mode);
      renderHudNow();
    },
    onTeleport: (id) => {
      if (battle.active) return;
      world.teleport(id);
      hud.pushToast(`已传送至 ${id === 'oak_lab' ? '大木研究所' : id === 'route1_grass' ? '1 号道路草丛' : id === 'viridian' ? '常磐市' : '真新镇'}`);
      renderHudNow();
    },
    onInteract: () => handleInteract(),
    onBattleMove: (slotIndex) => {
      void battle.executePlayerMove(slotIndex);
    },
    onThrowBall: () => {
      if (inventory.pokeBalls <= 0 || battle.busy) return;
      inventory.pokeBalls -= 1;
      void battle.throwPokeBall();
      renderHudNow();
    },
    onSwitchMon: (partyIndex) => {
      const target = party[partyIndex];
      if (!target || target.hp <= 0) return;
      battle.switchActiveMon(target);
      renderHudNow();
    },
    onRunAway: () => {
      battle.runAway();
    },
    onSetLead: (partyIndex) => {
      if (partyIndex <= 0 || partyIndex >= party.length) return;
      const chosen = party.splice(partyIndex, 1)[0]!;
      party.unshift(chosen);
      world.setFollowerSpecies(chosen.speciesId);
      hud.pushToast(`${getSpecies(chosen.speciesId).name} 现在成为尾随队长！`);
      renderHudNow();
    },
    onUsePotion: (partyIndex) => {
      const mon = party[partyIndex];
      if (!mon || inventory.potions <= 0 || mon.hp >= mon.maxHp) return;
      inventory.potions -= 1;
      mon.hp = Math.min(mon.maxHp, mon.hp + 30);
      hud.pushToast(`${getSpecies(mon.speciesId).name} 恢复了 30 点 HP！`);
      renderHudNow();
    },
    onEvolveMon: (partyIndex, targetSpeciesId, stone?: EvolutionStone) => {
      const mon = party[partyIndex];
      if (!mon || battle.active) return;
      if (stone) {
        if (inventory.stones[stone] <= 0) return;
        inventory.stones[stone] -= 1;
      }
      world.ashRig.root.visible = false;
      world.followerRig.root.visible = false;
      void battle.playOverworldEvolution(world.playerPos, mon, targetSpeciesId).then(() => {
        caughtSpecies.add(targetSpeciesId);
        seenSpecies.add(targetSpeciesId);
        world.ashRig.root.visible = true;
        world.followerRig.root.visible = true;
        if (party[0]) {
          world.setFollowerSpecies(party[0].speciesId);
        }
        renderHudNow();
      });
    },
    onRestockMart: () => {
      inventory.pokeBalls += 10;
      inventory.potions += 5;
      inventory.stones.fire_stone += 2;
      inventory.stones.water_stone += 2;
      inventory.stones.thunder_stone += 2;
      inventory.stones.leaf_stone += 2;
      hud.pushToast('补给完成：精灵球 +10、伤药 +5、全套进化石各 +2！');
      renderHudNow();
    },
    onTestBattleSpecies: (speciesId) => {
      startEncounter(speciesId, 12);
    },
  });

  const renderHudNow = (interactOverride?: InteractableHint | null): void => {
    const interactable =
      interactOverride !== undefined ? interactOverride : world.getNearbyInteractable();
    hud.render({
      mode: battle.active ? 'battle' : 'explore',
      zone: world.getCurrentZone(),
      weather: renderer.getWeather(),
      interactable,
      party,
      inventory,
      caughtSpecies,
      seenSpecies,
      battleBusy: battle.busy,
      battlePlayerMon: battle.playerMon,
      battleEnemyMon: battle.enemyMon,
      bannerText,
      bannerColor,
      switchDrawerOpen: hud.switchDrawerOpen,
    });
  };

  // Global keyboard shortcuts (Exploration & Battle)
  window.addEventListener('keydown', (e) => {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;

    if (battle.active) {
      if (e.code === 'KeyX') void battle.executePlayerMove(0);
      else if (e.code === 'KeyA') void battle.executePlayerMove(1);
      else if (e.code === 'KeyY') void battle.executePlayerMove(2);
      else if (e.code === 'KeyB') void battle.executePlayerMove(3);
      else if (e.code === 'KeyC') {
        if (inventory.pokeBalls > 0 && !battle.busy) {
          inventory.pokeBalls -= 1;
          void battle.throwPokeBall();
          renderHudNow();
        }
      } else if (e.code === 'KeyR' && !battle.busy) {
        hud.switchDrawerOpen = !hud.switchDrawerOpen;
        renderHudNow();
      } else if (e.code === 'Escape') {
        battle.runAway();
      }
      return;
    }

    // Exploration shortcuts
    if (e.code === 'KeyE') {
      handleInteract();
    } else if (e.code === 'KeyF') {
      if (hud.activeModal === 'none') {
        startEncounter();
      }
    } else if (e.code === 'KeyP') {
      hud.activeModal = hud.activeModal === 'party' ? 'none' : 'party';
      renderHudNow();
    } else if (e.code === 'Escape' && hud.activeModal !== 'none' && party.length > 0) {
      hud.activeModal = 'none';
      renderHudNow();
    }
  });

  renderHudNow();

  // Main Animation Loop
  let lastTime = performance.now();
  const loop = (now: number) => {
    requestAnimationFrame(loop);
    const dt = Math.min(0.05, (now - lastTime) / 1000);
    lastTime = now;

    const exploreActive = !battle.active && hud.activeModal === 'none';
    const wildTriggered = world.update(dt, exploreActive);
    if (wildTriggered && exploreActive) {
      startEncounter();
    }

    battle.update(dt);
    renderer.update(dt, world.playerPos);
    renderer.render();

    if (battle.active) {
      hud.updateEnemyWorldBar(battle.getEnemyBarScreenPos(), battle.enemyMon);
    } else {
      const zone = world.getCurrentZone();
      const interact = world.getNearbyInteractable();
      const interactId = interact?.id ?? null;
      if (zone !== lastZone || interactId !== lastInteractId) {
        lastZone = zone;
        lastInteractId = interactId;
        renderHudNow(interact);
      }
    }
  };
  requestAnimationFrame(loop);
}

bootstrap();
