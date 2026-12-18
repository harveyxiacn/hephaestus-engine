import * as THREE from 'three';
import type { KantoRenderer } from '../engine/renderer';
import { CreatureRig } from '../actors/creatureRig';
import { BattleVfxManager } from './vfx';
import {
  applyExperience,
  createCreatureInstance,
  evolveCreature,
  getMove,
  getSpecies,
  getTypeEffectiveness,
  TYPE_COLORS,
  type CreatureInstance,
  type MoveData,
} from '../data/adapter';

export interface FloatingDamageEvent {
  screenX: number;
  screenY: number;
  text: string;
  isCrit: boolean;
  effectiveness: number;
  color: string;
}

export interface BattleCallbacks {
  onBanner: (text: string, typeColor?: string) => void;
  onLog: (msg: string) => void;
  onDamagePopup: (ev: FloatingDamageEvent) => void;
  onStateChanged: () => void;
  onBattleEnded: (result: 'victory' | 'captured' | 'fled' | 'defeat', capturedMon?: CreatureInstance) => void;
  onScreenTint: (colorCss: string | null) => void;
}

function wait(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export class BattleController {
  public readonly stageGroup = new THREE.Group();
  public readonly vfx: BattleVfxManager;

  public active = false;
  public busy = false;
  public playerMon: CreatureInstance | null = null;
  public enemyMon: CreatureInstance | null = null;

  public playerRig: CreatureRig | null = null;
  public enemyRig: CreatureRig | null = null;
  private trainerRig: CreatureRig | null = null;

  private readonly stageCenter = new THREE.Vector3();
  private readonly playerSpot = new THREE.Vector3();
  private readonly enemySpot = new THREE.Vector3();
  private readonly trainerSpot = new THREE.Vector3();

  // Camera framing
  private readonly camTargetPos = new THREE.Vector3();
  private readonly camTargetLook = new THREE.Vector3();
  private readonly camCurrentLook = new THREE.Vector3();
  private orbitPhase = 0;

  // 70ms Hitstop timer!
  private hitstopTimer = 0;

  // Active Poké Ball capture animation
  private captureBall: THREE.Group | null = null;

  constructor(
    private readonly kantoRenderer: KantoRenderer,
    private readonly callbacks: BattleCallbacks,
  ) {
    this.stageGroup.visible = false;
    this.kantoRenderer.scene.add(this.stageGroup);
    this.vfx = new BattleVfxManager(this.kantoRenderer.scene);
    this.vfx.onScreenTint = callbacks.onScreenTint;
  }

  public startWildBattle(
    anchorPos: THREE.Vector3,
    playerMon: CreatureInstance,
    wildSpeciesId?: number,
    wildLevel?: number,
  ): void {
    this.active = true;
    this.busy = false;
    this.playerMon = playerMon;

    // Pick authentic Route 1 wild Pokémon (Pidgey Lv.10 or Rattata Lv.9) if not specified
    if (wildSpeciesId !== undefined) {
      this.enemyMon = createCreatureInstance(wildSpeciesId, wildLevel ?? 10);
    } else {
      const roll = Math.random();
      if (roll < 0.55) {
        this.enemyMon = createCreatureInstance(16, 10); // 波波 Lv.10
      } else {
        this.enemyMon = createCreatureInstance(19, 9); // 小拉达 Lv.9
      }
    }

    // Position battle stage cleanly at anchor
    this.stageCenter.set(anchorPos.x, 0.04, anchorPos.z);
    this.playerSpot.set(this.stageCenter.x - 2.6, 0, this.stageCenter.z + 2.8);
    this.enemySpot.set(this.stageCenter.x + 2.8, 0, this.stageCenter.z - 2.8);
    this.trainerSpot.set(this.stageCenter.x - 5.2, 0, this.stageCenter.z + 4.4);

    this.rebuildStageRigs();
    this.stageGroup.visible = true;

    this.setDefaultBattleCamera();
    this.camCurrentLook.copy(this.camTargetLook);

    const enemySp = getSpecies(this.enemyMon.speciesId);
    this.callbacks.onBanner(`野生的 ${enemySp.name} Lv.${this.enemyMon.level} 出现了！`, TYPE_COLORS[enemySp.types[0] ?? 'normal']);
    this.callbacks.onLog(`遭遇野生 ${enemySp.name}（Lv.${this.enemyMon.level}）！`);
    this.callbacks.onStateChanged();
  }

  private rebuildStageRigs(): void {
    this.stageGroup.clear();
    if (!this.playerMon || !this.enemyMon) return;

    // Subtle glowing arena ring on ground
    const arenaRing = new THREE.Mesh(
      new THREE.RingGeometry(6.2, 6.48, 48),
      new THREE.MeshBasicMaterial({
        color: 0x38bdf8,
        side: THREE.DoubleSide,
        transparent: true,
        opacity: 0.42,
        blending: THREE.AdditiveBlending,
      }),
    );
    arenaRing.rotation.x = -Math.PI / 2;
    arenaRing.position.copy(this.stageCenter);
    this.stageGroup.add(arenaRing);

    // Trainer Ash rig at side
    this.trainerRig = new CreatureRig('ash');
    this.trainerRig.root.position.copy(this.trainerSpot);
    this.trainerRig.root.lookAt(this.enemySpot.x, 0, this.enemySpot.z);
    this.stageGroup.add(this.trainerRig.root);

    // Player active Pokémon rig
    this.playerRig = new CreatureRig(getSpecies(this.playerMon.speciesId));
    this.playerRig.root.position.copy(this.playerSpot);
    this.playerRig.root.lookAt(this.enemySpot.x, 0, this.enemySpot.z);
    this.stageGroup.add(this.playerRig.root);

    // Wild enemy Pokémon rig
    this.enemyRig = new CreatureRig(getSpecies(this.enemyMon.speciesId));
    this.enemyRig.root.position.copy(this.enemySpot);
    this.enemyRig.root.lookAt(this.playerSpot.x, 0, this.playerSpot.z);
    this.stageGroup.add(this.enemyRig.root);
  }

  public setDefaultBattleCamera(): void {
    this.camTargetPos.set(
      this.stageCenter.x - 6.8,
      3.8,
      this.stageCenter.z + 7.6,
    );
    this.camTargetLook.set(
      this.stageCenter.x + 0.5,
      1.35,
      this.stageCenter.z - 0.5,
    );
  }

  public projectWorldToScreen(worldPos: THREE.Vector3): { x: number; y: number } {
    const v = worldPos.clone().project(this.kantoRenderer.camera);
    const el = this.kantoRenderer.renderer.domElement;
    return {
      x: (v.x * 0.5 + 0.5) * el.clientWidth,
      y: (-v.y * 0.5 + 0.5) * el.clientHeight,
    };
  }

  public getEnemyBarScreenPos(): { x: number; y: number } | null {
    if (!this.active || !this.enemyRig) return null;
    const topPos = this.enemySpot.clone().add(new THREE.Vector3(0, 2.35, 0));
    return this.projectWorldToScreen(topPos);
  }

  public async executePlayerMove(slotIndex: number): Promise<void> {
    if (!this.active || this.busy || !this.playerMon || !this.enemyMon) return;
    const slot = this.playerMon.moves[slotIndex];
    if (!slot || slot.pp <= 0) return;

    this.busy = true;
    slot.pp = Math.max(0, slot.pp - 1);
    const playerMove = getMove(slot.moveId);

    // Pick enemy move
    const enemyMoves = this.enemyMon.moves.filter((m) => m.pp > 0);
    const chosenEnemySlot = enemyMoves[Math.floor(Math.random() * enemyMoves.length)] ?? this.enemyMon.moves[0];
    const enemyMove = chosenEnemySlot ? getMove(chosenEnemySlot.moveId) : getMove('tackle');

    const playerPrio = playerMove.priority ?? 0;
    const enemyPrio = enemyMove.priority ?? 0;
    const playerFirst =
      playerPrio !== enemyPrio ? playerPrio > enemyPrio : this.playerMon.spe >= this.enemyMon.spe;

    if (playerFirst) {
      await this.performAttack(true, playerMove);
      if (this.enemyMon.hp <= 0) {
        await this.handleVictory();
        return;
      }
      await wait(320);
      await this.performAttack(false, enemyMove);
      if (this.playerMon.hp <= 0) {
        await this.handlePlayerFaint();
        return;
      }
    } else {
      await this.performAttack(false, enemyMove);
      if (this.playerMon.hp <= 0) {
        await this.handlePlayerFaint();
        return;
      }
      await wait(320);
      await this.performAttack(true, playerMove);
      if (this.enemyMon.hp <= 0) {
        await this.handleVictory();
        return;
      }
    }

    this.setDefaultBattleCamera();
    this.busy = false;
    this.callbacks.onStateChanged();
  }

  private async performAttack(isPlayerAttacker: boolean, move: MoveData): Promise<void> {
    if (!this.playerMon || !this.enemyMon || !this.playerRig || !this.enemyRig) return;
    const attacker = isPlayerAttacker ? this.playerMon : this.enemyMon;
    const defender = isPlayerAttacker ? this.enemyMon : this.playerMon;
    const attackerRig = isPlayerAttacker ? this.playerRig : this.enemyRig;
    const defenderRig = isPlayerAttacker ? this.enemyRig : this.playerRig;
    const fromSpot = (isPlayerAttacker ? this.playerSpot : this.enemySpot).clone().add(new THREE.Vector3(0, 1.0, 0));
    const toSpot = (isPlayerAttacker ? this.enemySpot : this.playerSpot).clone().add(new THREE.Vector3(0, 1.0, 0));

    const attackerSp = getSpecies(attacker.speciesId);
    const defenderSp = getSpecies(defender.speciesId);
    const typeHexStr = TYPE_COLORS[move.type];

    this.callbacks.onBanner(`${attackerSp.name} 使用了 ${move.name}！`, typeHexStr);
    this.callbacks.onStateChanged();

    // Dramatic close-up camera on attacker windup
    this.camTargetPos.copy(fromSpot).add(new THREE.Vector3(isPlayerAttacker ? -2.8 : 2.8, 1.8, isPlayerAttacker ? 3.2 : -3.2));
    this.camTargetLook.copy(toSpot);

    attackerRig.setAnimState('windup', 0.34);
    await wait(280);

    // Lunge & Spawn signature 3D VFX!
    attackerRig.setAnimState('lunge', 0.32);
    this.vfx.spawnMoveVfx(move.vfx, fromSpot, toSpot);

    // Swing camera toward defender for impact
    this.camTargetPos.copy(toSpot).add(new THREE.Vector3(isPlayerAttacker ? -4.2 : 4.2, 2.2, isPlayerAttacker ? 4.4 : -4.4));
    this.camTargetLook.copy(toSpot);

    await wait(260);

    // Compute damage
    const stab = attackerSp.types.includes(move.type) ? 1.5 : 1.0;
    const eff = getTypeEffectiveness(move.type, defenderSp.types);
    const isCrit = Math.random() < (move.id === 'razor_leaf' ? 0.25 : 0.1);
    const atkStat = move.category === 'physical' ? attacker.atk : attacker.spa;
    const defStat = move.category === 'physical' ? defender.def : defender.spd;
    const baseDmg = (((2 * attacker.level) / 5 + 2) * move.power * (atkStat / Math.max(1, defStat))) / 50 + 2;
    const finalDmg = Math.max(1, Math.round(baseDmg * stab * eff * (isCrit ? 1.5 : 1) * (0.9 + Math.random() * 0.15)));

    // === GAME FEEL IMPACT: 70ms HITSTOP + HIT FLASH + TRAUMA SHAKE + SHOCKWAVE + BURST ===
    this.hitstopTimer = 0.07; // 70ms hitstop!
    defenderRig.triggerHitFlash(0.18);
    defenderRig.setAnimState('hit', 0.36);
    this.kantoRenderer.addTrauma(isCrit || eff > 1 ? 0.85 : 0.55);

    const vfxColor = Number.parseInt(typeHexStr.replace('#', ''), 16);
    this.vfx.spawnShockwave(toSpot, vfxColor, isCrit ? 4.0 : 2.8);
    this.vfx.spawnDirectionalBurst(toSpot, toSpot.clone().sub(fromSpot), vfxColor, isCrit ? 38 : 24);

    defender.hp = Math.max(0, defender.hp - finalDmg);

    // Project floating elastic damage number
    const screen = this.projectWorldToScreen(toSpot.clone().add(new THREE.Vector3(0, 0.9, 0)));
    const effTag = eff > 1 ? ' 效果绝佳!' : eff < 1 ? ' 效果微弱' : '';
    const critTag = isCrit ? '暴击! ' : '';
    this.callbacks.onDamagePopup({
      screenX: screen.x,
      screenY: screen.y,
      text: `${critTag}-${finalDmg}${effTag}`,
      isCrit,
      effectiveness: eff,
      color: isCrit ? '#facc15' : eff > 1 ? '#fb923c' : '#ffffff',
    });

    this.callbacks.onLog(`${attackerSp.name} 的 ${move.name} 造成 ${finalDmg} 点伤害${effTag}`);
    this.callbacks.onStateChanged();

    await wait(440);
  }

  private async handleVictory(): Promise<void> {
    if (!this.playerMon || !this.enemyMon || !this.enemyRig || !this.playerRig) return;
    this.enemyRig.setAnimState('faint');
    this.playerRig.setAnimState('celebrate', 1.2);
    const enemySp = getSpecies(this.enemyMon.speciesId);
    const gainedExp = Math.round((enemySp.baseExp * this.enemyMon.level) / 4.2) + 28;
    const expRes = applyExperience(this.playerMon, gainedExp);

    this.callbacks.onBanner(`胜利！获得 ${gainedExp} 经验值！`, '#4ade80');
    this.callbacks.onLog(`击败了野生 ${enemySp.name}，获得 ${gainedExp} EXP！`);
    this.callbacks.onStateChanged();
    await wait(1150);

    if (expRes.leveledUp) {
      this.callbacks.onBanner(`${getSpecies(this.playerMon.speciesId).name} 升到了 Lv.${expRes.newLevel}！`, '#facc15');
      this.callbacks.onStateChanged();
      await wait(900);
    }

    if (expRes.readyEvolutionTargetId !== null) {
      await this.playEvolutionInBattle(this.playerMon, expRes.readyEvolutionTargetId);
    }

    this.endBattle('victory');
  }

  private async handlePlayerFaint(): Promise<void> {
    if (!this.playerMon || !this.playerRig) return;
    this.playerRig.setAnimState('faint');
    this.callbacks.onBanner(`${getSpecies(this.playerMon.speciesId).name} 失去了战斗能力！`, '#ef4444');
    this.callbacks.onStateChanged();
    await wait(1100);
    this.endBattle('defeat');
  }

  // ==================== 投掷红白精灵球捕捉 (CAPTURE) ====================
  public async throwPokeBall(): Promise<boolean> {
    if (!this.active || this.busy || !this.enemyMon || !this.enemyRig) return false;
    this.busy = true;
    const enemySp = getSpecies(this.enemyMon.speciesId);
    this.callbacks.onBanner(`去吧！精灵球！`, '#ef4444');
    this.callbacks.onStateChanged();

    // Ash throw animation
    this.trainerRig?.setAnimState('throw', 0.45);
    const ball = this.vfx.createPokeBallMesh();
    const startPos = this.trainerSpot.clone().add(new THREE.Vector3(0.4, 1.45, 0));
    const impactPos = this.enemySpot.clone().add(new THREE.Vector3(0, 1.15, 0));
    const groundPos = this.enemySpot.clone().add(new THREE.Vector3(0, 0.25, 0));
    ball.position.copy(startPos);
    this.stageGroup.add(ball);
    this.captureBall = ball;

    // 1. Parabolic throw arc
    const throwDur = 520;
    const t0 = performance.now();
    while (performance.now() - t0 < throwDur) {
      const p = Math.min(1, (performance.now() - t0) / throwDur);
      ball.position.lerpVectors(startPos, impactPos, p);
      ball.position.y += Math.sin(p * Math.PI) * 2.6;
      ball.rotation.x += 0.28;
      await wait(16);
    }

    // 2. Red laser absorption beam & shrink enemy into ball
    this.vfx.spawnShockwave(impactPos, 0xef4444, 2.5);
    this.kantoRenderer.addTrauma(0.35);
    const shrinkDur = 360;
    const t1 = performance.now();
    const origScale = this.enemyRig.root.scale.x;
    while (performance.now() - t1 < shrinkDur) {
      const p = Math.min(1, (performance.now() - t1) / shrinkDur);
      this.enemyRig.root.scale.setScalar(Math.max(0.01, origScale * (1 - p)));
      this.enemyRig.setEvolveGlow(p);
      await wait(16);
    }
    this.enemyRig.root.visible = false;

    // 3. Ball drops to ground with bounce
    const dropDur = 360;
    const t2 = performance.now();
    while (performance.now() - t2 < dropDur) {
      const p = Math.min(1, (performance.now() - t2) / dropDur);
      ball.position.lerpVectors(impactPos, groundPos, p);
      ball.position.y += Math.abs(Math.sin(p * Math.PI * 2)) * (1 - p) * 0.55;
      await wait(16);
    }
    ball.position.copy(groundPos);
    ball.rotation.set(0, 0, 0);

    // Dramatic close-up on the wobbling Poké Ball
    this.camTargetPos.set(groundPos.x - 2.6, 1.5, groundPos.z + 3.0);
    this.camTargetLook.copy(groundPos);

    // 4. Three suspenseful wobbles!
    const hpFactor = (3 * this.enemyMon.maxHp - 2 * this.enemyMon.hp) / (3 * this.enemyMon.maxHp);
    const catchChance = Math.min(0.95, 0.48 + hpFactor * 0.45);
    const caught = Math.random() < catchChance;
    const wobbles = caught ? 3 : 2;

    for (let w = 0; w < wobbles; w++) {
      await wait(320);
      this.vfx.spawnShockwave(groundPos, 0xf8fafc, 1.4);
      const wStart = performance.now();
      while (performance.now() - wStart < 340) {
        const p = (performance.now() - wStart) / 340;
        ball.rotation.z = Math.sin(p * Math.PI * 2) * 0.45;
        await wait(16);
      }
      ball.rotation.z = 0;
    }

    if (caught) {
      // Starlight capture burst!
      this.vfx.spawnShockwave(groundPos, 0xfacc15, 3.6);
      this.vfx.spawnDirectionalBurst(groundPos, new THREE.Vector3(0, 1, 0), 0xfacc15, 42);
      this.callbacks.onBanner(`太好了！成功收服了 ${enemySp.name}！`, '#facc15');
      this.callbacks.onLog(`成功收服 ${enemySp.name}（Lv.${this.enemyMon.level}），已加入队伍！`);
      this.callbacks.onStateChanged();
      await wait(1250);
      const captured = this.enemyMon;
      this.endBattle('captured', captured);
      return true;
    } else {
      // Escaped!
      this.stageGroup.remove(ball);
      this.captureBall = null;
      this.enemyRig.root.visible = true;
      this.enemyRig.root.scale.setScalar(origScale);
      this.enemyRig.setEvolveGlow(0);
      this.vfx.spawnShockwave(impactPos, 0xef4444, 2.2);
      this.callbacks.onBanner(`差一点！${enemySp.name} 挣脱了精灵球！`, '#fb923c');
      this.callbacks.onStateChanged();
      await wait(700);

      // Enemy counter-attacks
      const enemySlot = this.enemyMon.moves[0];
      await this.performAttack(false, enemySlot ? getMove(enemySlot.moveId) : getMove('tackle'));
      if (this.playerMon && this.playerMon.hp <= 0) {
        await this.handlePlayerFaint();
        return false;
      }
      this.setDefaultBattleCamera();
      this.busy = false;
      this.callbacks.onStateChanged();
      return false;
    }
  }

  public switchActiveMon(nextMon: CreatureInstance): void {
    if (!this.active || this.busy) return;
    this.playerMon = nextMon;
    if (this.playerRig) {
      this.stageGroup.remove(this.playerRig.root);
    }
    this.playerRig = new CreatureRig(getSpecies(nextMon.speciesId));
    this.playerRig.root.position.copy(this.playerSpot);
    this.playerRig.root.lookAt(this.enemySpot.x, 0, this.enemySpot.z);
    this.stageGroup.add(this.playerRig.root);
    this.vfx.spawnShockwave(this.playerSpot.clone().add(new THREE.Vector3(0, 0.4, 0)), 0x38bdf8, 2.5);
    this.callbacks.onBanner(`就决定是你了，${getSpecies(nextMon.speciesId).name}！`, '#38bdf8');
    this.callbacks.onStateChanged();
  }

  public runAway(): void {
    if (!this.active || this.busy) return;
    this.callbacks.onBanner('顺利逃离了战斗！', '#94a3b8');
    this.endBattle('fled');
  }

  // ==================== 白光进化演出 (EVOLUTION SPECTACLE) ====================
  public async playEvolutionInBattle(mon: CreatureInstance, targetSpeciesId: number): Promise<void> {
    if (!this.playerRig) return;
    const oldName = getSpecies(mon.speciesId).name;
    const newSp = getSpecies(targetSpeciesId);

    this.callbacks.onBanner(`什么！？${oldName} 的样子正在发生变化……`, '#ffffff');
    this.camTargetPos.copy(this.playerSpot).add(new THREE.Vector3(-3.2, 2.1, 3.8));
    this.camTargetLook.copy(this.playerSpot).add(new THREE.Vector3(0, 1.0, 0));

    this.playerRig.setAnimState('evolve');
    this.vfx.spawnEvolutionSpiral(this.playerSpot, 2.5);

    // Rising white-light pulse
    const t0 = performance.now();
    while (performance.now() - t0 < 1400) {
      const p = (performance.now() - t0) / 1400;
      const pulse = Math.abs(Math.sin(p * Math.PI * 5)) * 0.45 + p * 0.6;
      this.playerRig.setEvolveGlow(Math.min(1, pulse));
      await wait(16);
    }

    // Blinding flash + hot-swap to evolved 3D rig!
    this.callbacks.onScreenTint('rgba(255, 255, 255, 0.82)');
    this.kantoRenderer.addTrauma(0.75);
    evolveCreature(mon, targetSpeciesId);

    this.stageGroup.remove(this.playerRig.root);
    this.playerRig = new CreatureRig(newSp);
    this.playerRig.root.position.copy(this.playerSpot);
    this.playerRig.root.lookAt(this.enemySpot.x, 0, this.enemySpot.z);
    this.playerRig.setEvolveGlow(1);
    this.playerRig.setAnimState('celebrate', 1.4);
    this.stageGroup.add(this.playerRig.root);
    this.vfx.spawnShockwave(this.playerSpot.clone().add(new THREE.Vector3(0, 0.8, 0)), 0xffffff, 4.5);

    await wait(240);
    this.callbacks.onScreenTint(null);
    this.callbacks.onBanner(`恭喜！${oldName} 进化成了 ${newSp.name}！`, TYPE_COLORS[newSp.types[0] ?? 'normal']);
    this.callbacks.onLog(`进化成功：${oldName} → ${newSp.name}！`);
    this.callbacks.onStateChanged();

    const t1 = performance.now();
    while (performance.now() - t1 < 750) {
      const p = (performance.now() - t1) / 750;
      this.playerRig.setEvolveGlow(1 - p);
      await wait(16);
    }
    this.playerRig.setEvolveGlow(0);
    await wait(700);
  }

  /**
   * Standalone evolution spectacle triggered from the Party / Evolution panel during exploration!
   */
  public async playOverworldEvolution(
    anchorPos: THREE.Vector3,
    mon: CreatureInstance,
    targetSpeciesId: number,
  ): Promise<void> {
    if (this.active) return;
    this.active = true;
    this.busy = true;
    this.playerMon = mon;
    this.enemyMon = null;
    this.stageGroup.clear();
    this.stageGroup.visible = true;

    this.playerSpot.set(anchorPos.x, 0, anchorPos.z - 2.4);
    this.enemySpot.set(anchorPos.x, 0, anchorPos.z + 2.0);
    this.playerRig = new CreatureRig(getSpecies(mon.speciesId));
    this.playerRig.root.position.copy(this.playerSpot);
    this.playerRig.root.lookAt(anchorPos.x, 0, anchorPos.z + 3);
    this.stageGroup.add(this.playerRig.root);

    this.camCurrentLook.copy(this.playerSpot).add(new THREE.Vector3(0, 1.0, 0));
    await this.playEvolutionInBattle(mon, targetSpeciesId);

    this.stageGroup.visible = false;
    this.stageGroup.clear();
    this.playerRig = null;
    this.active = false;
    this.busy = false;
    this.callbacks.onStateChanged();
  }

  private endBattle(
    result: 'victory' | 'captured' | 'fled' | 'defeat',
    capturedMon?: CreatureInstance,
  ): void {
    this.active = false;
    this.busy = false;
    this.stageGroup.visible = false;
    this.stageGroup.clear();
    this.vfx.clear();
    this.playerRig = null;
    this.enemyRig = null;
    this.trainerRig = null;
    this.captureBall = null;
    this.callbacks.onBattleEnded(result, capturedMon);
    this.callbacks.onStateChanged();
  }

  public update(dt: number): void {
    this.vfx.update(dt);
    if (!this.active) return;

    // 70ms Hitstop freezes combat rigs while camera shake stays visceral!
    if (this.hitstopTimer > 0) {
      this.hitstopTimer = Math.max(0, this.hitstopTimer - dt);
      return;
    }

    this.playerRig?.update(dt);
    this.enemyRig?.update(dt);
    this.trainerRig?.update(dt);

    // Subtle cinematic breathing orbit on battle camera
    this.orbitPhase += dt * 0.55;
    const cam = this.kantoRenderer.camera;
    const desiredPos = this.camTargetPos.clone();
    desiredPos.x += Math.sin(this.orbitPhase) * 0.45;
    desiredPos.y += Math.cos(this.orbitPhase * 0.8) * 0.18;

    cam.position.lerp(desiredPos, 1 - Math.exp(-dt * 5.2));
    this.camCurrentLook.lerp(this.camTargetLook, 1 - Math.exp(-dt * 6.5));
    cam.lookAt(this.camCurrentLook);
  }
}
