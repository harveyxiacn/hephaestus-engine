import * as THREE from 'three';
import { Reflector } from 'three/examples/jsm/objects/Reflector.js';
import type { KantoRenderer } from '../engine/renderer';
import { CreatureRig } from '../actors/creatureRig';
import { getSpecies } from '../data/adapter';

export type KantoZoneId = 'pallet' | 'route1' | 'viridian';
export type TeleportId = 'pallet' | 'oak_lab' | 'route1_grass' | 'viridian';

export interface InteractableHint {
  id: 'oak_lab' | 'poke_center' | 'poke_mart' | 'tall_grass';
  label: string;
  key: string;
  position: THREE.Vector3;
}

interface BoxCollider {
  minX: number;
  maxX: number;
  minZ: number;
  maxZ: number;
}

interface OneWayLedge {
  minX: number;
  maxX: number;
  z: number;
}

interface GrassPatch {
  minX: number;
  maxX: number;
  minZ: number;
  maxZ: number;
  blades: THREE.Mesh[];
}

export const ZONE_META: Record<KantoZoneId, { name: string; subtitle: string }> = {
  pallet: { name: '真新镇 · Pallet Town', subtitle: '纯白起始之镇 · 前往大木研究所或北上 1 号道路' },
  route1: { name: '1 号道路 · Route 1', subtitle: '野生波波与小拉达栖息的高草丛 · 按 F 立即遇怪' },
  viridian: { name: '常磐市 · Viridian City', subtitle: '常青之城 · 精灵中心免费恢复 · 友好商店补给进化石' },
};

export const TELEPORT_POINTS: Record<TeleportId, { label: string; pos: THREE.Vector3; yaw: number }> = {
  pallet: { label: '真新镇', pos: new THREE.Vector3(0, 0, 20), yaw: Math.PI },
  oak_lab: { label: '大木研究所', pos: new THREE.Vector3(0, 0, 29), yaw: 0 },
  route1_grass: { label: '1 号道路草丛', pos: new THREE.Vector3(-4.5, 0, -14), yaw: Math.PI },
  viridian: { label: '常磐市', pos: new THREE.Vector3(0, 0, -64), yaw: Math.PI },
};

function makeMat(
  color: number,
  roughness = 0.72,
  metalness = 0.05,
  emissive = 0x000000,
  emissiveIntensity = 0,
): THREE.MeshStandardMaterial {
  return new THREE.MeshStandardMaterial({
    color,
    roughness,
    metalness,
    emissive,
    emissiveIntensity,
  });
}

export class KantoWorld {
  public readonly group = new THREE.Group();
  public readonly ashRig: CreatureRig;
  public followerRig: CreatureRig;

  public readonly playerPos = new THREE.Vector3(0, 0, 21);
  public playerYaw = Math.PI; // Facing north initially
  private readonly followerPos = new THREE.Vector3(1.5, 0, 22.8);

  // Camera orbit state
  public camYaw = 0;
  public camPitch = 0.44;
  public camDistance = 12.5;
  private isDragging = false;
  private lastMouseX = 0;
  private lastMouseY = 0;

  // Input state
  private readonly keys = new Set<string>();

  // Jump arc for Route 1 one-way ledges
  private ledgeJumpTime = -1;
  private readonly ledgeStart = new THREE.Vector3();
  private readonly ledgeEnd = new THREE.Vector3();

  // Colliders, ledges, grass patches, animated props
  private readonly colliders: BoxCollider[] = [];
  private readonly ledges: OneWayLedge[] = [];
  private readonly grassPatches: GrassPatch[] = [];
  private readonly flowerHeads: THREE.Mesh[] = [];
  private windmillHub: THREE.Group | null = null;
  private satelliteDish: THREE.Group | null = null;
  private fountainDrops: THREE.Points | null = null;
  private fountainDropPos: Float32Array | null = null;

  // Healing aura VFX
  private healPillar: THREE.Mesh | null = null;
  private healTimer = 0;

  // Encounter accumulator in tall grass
  private grassStepAccum = 0;
  private encounterCooldown = 2.0;

  // Interactable anchors
  private readonly oakLabAnchor = new THREE.Vector3(0, 0, 29.5);
  private readonly pokeCenterAnchor = new THREE.Vector3(-12, 0, -66.5);
  private readonly pokeMartAnchor = new THREE.Vector3(12, 0, -66.5);

  private worldTime = 0;

  constructor(private readonly kantoRenderer: KantoRenderer) {
    this.kantoRenderer.scene.add(this.group);

    this.buildTerrainAndPaths();
    this.buildPalletTown();
    this.buildRoute1();
    this.buildViridianCity();
    this.buildForestPerimeter();
    this.buildHealVfx();

    // Third-person Ash
    this.ashRig = new CreatureRig('ash');
    this.ashRig.root.position.copy(this.playerPos);
    this.ashRig.root.rotation.y = this.playerYaw;
    this.group.add(this.ashRig.root);

    // Yellow-version following Pikachu
    this.followerRig = new CreatureRig(getSpecies(25));
    this.followerRig.root.position.copy(this.followerPos);
    this.group.add(this.followerRig.root);

    this.bindInput();
  }

  public setFollowerSpecies(speciesId: number): void {
    const pos = this.followerRig.root.position.clone();
    const rotY = this.followerRig.root.rotation.y;
    this.group.remove(this.followerRig.root);
    this.followerRig = new CreatureRig(getSpecies(speciesId));
    this.followerRig.root.position.copy(pos);
    this.followerRig.root.rotation.y = rotY;
    this.group.add(this.followerRig.root);
  }

  public teleport(id: TeleportId): void {
    const pt = TELEPORT_POINTS[id];
    this.playerPos.copy(pt.pos);
    this.playerYaw = pt.yaw;
    this.followerPos.set(pt.pos.x + 1.5, 0, pt.pos.z + 1.5);
    this.ashRig.root.position.copy(this.playerPos);
    this.followerRig.root.position.copy(this.followerPos);
    this.grassStepAccum = 0;
    this.encounterCooldown = 1.6;
  }

  public triggerHealVfx(): void {
    if (!this.healPillar) return;
    this.healPillar.position.set(this.playerPos.x, 0.05, this.playerPos.z);
    this.healPillar.visible = true;
    this.healTimer = 1.4;
  }

  public getCurrentZone(): KantoZoneId {
    if (this.playerPos.z > 8) return 'pallet';
    if (this.playerPos.z > -46) return 'route1';
    return 'viridian';
  }

  public isInTallGrass(): boolean {
    return this.grassPatches.some(
      (g) =>
        this.playerPos.x >= g.minX &&
        this.playerPos.x <= g.maxX &&
        this.playerPos.z >= g.minZ &&
        this.playerPos.z <= g.maxZ,
    );
  }

  public getNearbyInteractable(): InteractableHint | null {
    if (this.playerPos.distanceTo(this.pokeCenterAnchor) < 5.5) {
      return {
        id: 'poke_center',
        label: '精灵中心 · 一键全队满血满 PP 恢复',
        key: 'E',
        position: this.pokeCenterAnchor,
      };
    }
    if (this.playerPos.distanceTo(this.pokeMartAnchor) < 5.5) {
      return {
        id: 'poke_mart',
        label: '友好商店 · 补给精灵球与进化石',
        key: 'E',
        position: this.pokeMartAnchor,
      };
    }
    if (this.playerPos.distanceTo(this.oakLabAnchor) < 5.5) {
      return {
        id: 'oak_lab',
        label: '大木博士研究所 · 领取初始伙伴 / 交流',
        key: 'E',
        position: this.oakLabAnchor,
      };
    }
    if (this.isInTallGrass() || this.getCurrentZone() === 'route1') {
      return {
        id: 'tall_grass',
        label: '1 号道路高草丛 · 立即触发野生宝可梦遭遇战',
        key: 'F',
        position: this.playerPos.clone(),
      };
    }
    return null;
  }

  private addCollider(cx: number, cz: number, w: number, d: number): void {
    this.colliders.push({
      minX: cx - w * 0.5,
      maxX: cx + w * 0.5,
      minZ: cz - d * 0.5,
      maxZ: cz + d * 0.5,
    });
  }

  private makeWindowMat(): THREE.MeshStandardMaterial {
    const mat = new THREE.MeshStandardMaterial({
      color: 0xbae6fd,
      roughness: 0.15,
      metalness: 0.2,
      emissive: 0xffd27d,
      emissiveIntensity: 0.15,
    });
    this.kantoRenderer.registerWindowMaterial(mat);
    return mat;
  }

  private buildTerrainAndPaths(): void {
    // Rich grassy ground plane spanning Pallet Town -> Route 1 -> Viridian City
    const ground = new THREE.Mesh(
      new THREE.PlaneGeometry(160, 220),
      makeMat(0x5ea349, 0.92, 0.0),
    );
    ground.rotation.x = -Math.PI / 2;
    ground.position.set(0, 0, -35);
    ground.receiveShadow = true;
    this.group.add(ground);

    // Gravel road connecting Pallet Town -> Route 1 -> Viridian City
    const roadMat = makeMat(0xd6c7a1, 0.88);
    const mainRoad = new THREE.Mesh(new THREE.PlaneGeometry(5.2, 118), roadMat);
    mainRoad.rotation.x = -Math.PI / 2;
    mainRoad.position.set(0, 0.02, -26);
    mainRoad.receiveShadow = true;
    this.group.add(mainRoad);

    // Pallet Town plaza cross-paths
    const palletCross = new THREE.Mesh(new THREE.PlaneGeometry(24, 3.6), roadMat);
    palletCross.rotation.x = -Math.PI / 2;
    palletCross.position.set(0, 0.02, 20.5);
    palletCross.receiveShadow = true;
    this.group.add(palletCross);

    // Viridian City paved stone plaza
    const plazaMat = makeMat(0xcbd5e1, 0.78);
    const viridianPlaza = new THREE.Mesh(new THREE.PlaneGeometry(36, 44), plazaMat);
    viridianPlaza.rotation.x = -Math.PI / 2;
    viridianPlaza.position.set(0, 0.025, -75);
    viridianPlaza.receiveShadow = true;
    this.group.add(viridianPlaza);
  }

  // ==================== PALLET TOWN (真新镇) ====================
  private buildPalletTown(): void {
    // Northwest: Ash's House (红瓦白墙主角家)
    this.buildHouse(-11, 14, 0xdc2626, 0xdc2626);
    // Northeast: Rival's House (劲敌家)
    this.buildHouse(11, 14, 0x2563eb, 0x2563eb);
    // South-center: Professor Oak's Lab (大木博士研究所)
    this.buildOakLab(0, 34);

    // White wooden picket fences
    this.buildFenceRow(-15, 25, 6);
    this.buildFenceRow(7, 25, 6);
    this.buildFenceRow(-15, 7.5, 5);
    this.buildFenceRow(6, 7.5, 5);

    // Swaying wildflower beds
    this.buildFlowerBed(-10, 26.8, 12);
    this.buildFlowerBed(10, 26.8, 12);
    this.buildFlowerBed(-6, 10.2, 8);

    // Town signpost
    this.buildSignpost(-4.2, 19.5);

    // South Ocean Waterfront with real-time Reflector!
    const waterGeo = new THREE.PlaneGeometry(70, 26);
    const reflector = new Reflector(waterGeo, {
      clipBias: 0.003,
      textureWidth: 512,
      textureHeight: 512,
      color: 0x3b82f6,
    });
    reflector.rotation.x = -Math.PI / 2;
    reflector.position.set(0, -0.08, 52);
    this.group.add(reflector);

    const waterOverlay = new THREE.Mesh(
      new THREE.PlaneGeometry(70, 26),
      new THREE.MeshStandardMaterial({
        color: 0x0ea5e9,
        transparent: true,
        opacity: 0.42,
        roughness: 0.12,
        metalness: 0.2,
      }),
    );
    waterOverlay.rotation.x = -Math.PI / 2;
    waterOverlay.position.set(0, -0.03, 52);
    this.group.add(waterOverlay);

    // Waterfront barrier collider
    this.addCollider(0, 41.5, 60, 2.5);
  }

  private buildHouse(x: number, z: number, roofColor: number, mailboxColor: number): void {
    const house = new THREE.Group();
    house.position.set(x, 0, z);
    const winMat = this.makeWindowMat();

    // White stucco body
    const walls = new THREE.Mesh(new THREE.BoxGeometry(7.2, 4.4, 5.8), makeMat(0xf8fafc, 0.72));
    walls.position.y = 2.2;
    walls.castShadow = true;
    walls.receiveShadow = true;
    house.add(walls);

    // Pitched tiled roof
    const roof = new THREE.Mesh(new THREE.ConeGeometry(5.6, 2.8, 4), makeMat(roofColor, 0.55));
    roof.rotation.y = Math.PI / 4;
    roof.position.y = 5.8;
    roof.castShadow = true;
    house.add(roof);

    // Chimney
    const chimney = new THREE.Mesh(new THREE.BoxGeometry(0.9, 2.2, 0.9), makeMat(0x9a3412, 0.8));
    chimney.position.set(2.1, 5.8, -1.2);
    chimney.castShadow = true;
    house.add(chimney);

    // Door
    const door = new THREE.Mesh(new THREE.BoxGeometry(1.3, 2.3, 0.16), makeMat(0x78350f, 0.65));
    door.position.set(-1.3, 1.15, 2.92);
    house.add(door);

    // Windows
    for (const [wx, wy] of [
      [1.4, 1.8],
      [-1.3, 3.3],
      [1.4, 3.3],
    ]) {
      const frame = new THREE.Mesh(new THREE.BoxGeometry(1.45, 1.15, 0.14), makeMat(0x475569, 0.6));
      frame.position.set(wx!, wy!, 2.9);
      house.add(frame);
      const glass = new THREE.Mesh(new THREE.BoxGeometry(1.22, 0.92, 0.18), winMat);
      glass.position.set(wx!, wy!, 2.91);
      house.add(glass);
    }

    // Mailbox
    const post = new THREE.Mesh(new THREE.CylinderGeometry(0.08, 0.08, 1.2, 8), makeMat(0x78350f));
    post.position.set(-4.3, 0.6, 2.8);
    house.add(post);
    const box = new THREE.Mesh(new THREE.BoxGeometry(0.45, 0.34, 0.56), makeMat(mailboxColor, 0.45));
    box.position.set(-4.3, 1.25, 2.8);
    box.castShadow = true;
    house.add(box);

    this.group.add(house);
    this.addCollider(x, z, 7.6, 6.2);
  }

  private buildOakLab(x: number, z: number): void {
    const lab = new THREE.Group();
    lab.position.set(x, 0, z);
    const winMat = this.makeWindowMat();

    // Main lab building
    const main = new THREE.Mesh(new THREE.BoxGeometry(12.5, 5.0, 7.4), makeMat(0xe2e8f0, 0.6));
    main.position.y = 2.5;
    main.castShadow = true;
    main.receiveShadow = true;
    lab.add(main);

    // Curved lab roof accent
    const roof = new THREE.Mesh(new THREE.BoxGeometry(13.2, 0.7, 8.0), makeMat(0x64748b, 0.45, 0.25));
    roof.position.y = 5.35;
    roof.castShadow = true;
    lab.add(roof);

    // Panoramic laboratory glass windows (facing north toward Pallet plaza)
    for (const wx of [-3.6, 3.6]) {
      const glass = new THREE.Mesh(new THREE.BoxGeometry(3.4, 2.2, 0.18), winMat);
      glass.position.set(wx, 2.7, -3.72);
      lab.add(glass);
    }

    // Entrance doors
    const door = new THREE.Mesh(new THREE.BoxGeometry(2.2, 2.7, 0.2), makeMat(0x0ea5e9, 0.2, 0.3, 0x0ea5e9, 0.3));
    door.position.set(0, 1.35, -3.72);
    lab.add(door);

    // Rooftop spinning wind turbine (iconic Oak's Lab feature!)
    const tower = new THREE.Mesh(new THREE.CylinderGeometry(0.24, 0.36, 4.6, 10), makeMat(0xf1f5f9, 0.4, 0.3));
    tower.position.set(4.6, 7.8, 0.6);
    tower.castShadow = true;
    lab.add(tower);

    const hub = new THREE.Group();
    hub.position.set(4.6, 9.9, 0.9);
    const hubCap = new THREE.Mesh(new THREE.SphereGeometry(0.32, 10, 10), makeMat(0xef4444, 0.4));
    hub.add(hubCap);
    for (let i = 0; i < 3; i++) {
      const blade = new THREE.Mesh(new THREE.BoxGeometry(0.26, 2.4, 0.08), makeMat(0xf8fafc, 0.35));
      blade.position.y = 1.2;
      const pivot = new THREE.Group();
      pivot.rotation.z = (i * Math.PI * 2) / 3;
      pivot.add(blade);
      hub.add(pivot);
    }
    lab.add(hub);
    this.windmillHub = hub;

    // Rotating satellite dish
    const satGroup = new THREE.Group();
    satGroup.position.set(-4.2, 6.2, 1.0);
    const dish = new THREE.Mesh(
      new THREE.SphereGeometry(1.1, 14, 10, 0, Math.PI * 2, 0, Math.PI * 0.45),
      makeMat(0xcbd5e1, 0.3, 0.5),
    );
    dish.rotation.x = Math.PI * 0.72;
    satGroup.add(dish);
    lab.add(satGroup);
    this.satelliteDish = satGroup;

    this.group.add(lab);
    this.addCollider(x, z, 13.0, 7.8);
  }

  private buildFenceRow(startX: number, z: number, count: number): void {
    const white = makeMat(0xf8fafc, 0.65);
    const grp = new THREE.Group();
    for (let i = 0; i < count; i++) {
      const post = new THREE.Mesh(new THREE.BoxGeometry(0.22, 1.05, 0.22), white);
      post.position.set(startX + i * 1.4, 0.52, z);
      post.castShadow = true;
      grp.add(post);
    }
    const width = (count - 1) * 1.4;
    const rail = new THREE.Mesh(new THREE.BoxGeometry(width + 0.2, 0.14, 0.12), white);
    rail.position.set(startX + width * 0.5, 0.72, z);
    grp.add(rail);
    this.group.add(grp);
    this.addCollider(startX + width * 0.5, z, width + 0.4, 0.5);
  }

  private buildFlowerBed(cx: number, cz: number, count: number): void {
    const colors = [0xfef08a, 0xfb7185, 0x38bdf8, 0xf97316];
    const stemMat = makeMat(0x16a34a, 0.75);
    for (let i = 0; i < count; i++) {
      const fx = cx + (Math.random() - 0.5) * 4.5;
      const fz = cz + (Math.random() - 0.5) * 1.6;
      const stem = new THREE.Mesh(new THREE.CylinderGeometry(0.03, 0.03, 0.36, 6), stemMat);
      stem.position.set(fx, 0.18, fz);
      this.group.add(stem);
      const col = colors[i % colors.length]!;
      const head = new THREE.Mesh(
        new THREE.DodecahedronGeometry(0.14, 0),
        makeMat(col, 0.4, 0, col, 0.25),
      );
      head.position.set(fx, 0.4, fz);
      this.group.add(head);
      this.flowerHeads.push(head);
    }
  }

  private buildSignpost(x: number, z: number): void {
    const wood = makeMat(0x78350f, 0.75);
    const post = new THREE.Mesh(new THREE.BoxGeometry(0.22, 1.4, 0.22), wood);
    post.position.set(x, 0.7, z);
    post.castShadow = true;
    this.group.add(post);
    const board = new THREE.Mesh(new THREE.BoxGeometry(1.4, 0.75, 0.16), makeMat(0xb45309, 0.7));
    board.position.set(x, 1.35, z);
    board.castShadow = true;
    this.group.add(board);
    this.addCollider(x, z, 1.4, 0.5);
  }

  // ==================== ROUTE 1 (1 号道路) ====================
  private buildRoute1(): void {
    // Interactive 3D Tall Grass patches (can walk into & rustle!)
    this.buildTallGrassPatch(-9.5, -1.5, -22, -8);
    this.buildTallGrassPatch(3.2, 11.5, -14, -2);
    this.buildTallGrassPatch(-10.5, -2.5, -40, -29);
    this.buildTallGrassPatch(3.2, 10.5, -36, -24);

    // Classic Game Boy One-Way Jumping Dirt Ledges (单向跳跃土坡台阶)
    this.buildOneWayLedge(-11, -3, -24.5);
    this.buildOneWayLedge(3.2, 11, -18.0);
    this.buildOneWayLedge(-11, -3, -5.0);

    // Route 1 signposts
    this.buildSignpost(3.5, 4.0);
    this.buildSignpost(-3.6, -42.0);
  }

  private buildTallGrassPatch(minX: number, maxX: number, minZ: number, maxZ: number): void {
    const patchBase = new THREE.Mesh(
      new THREE.PlaneGeometry(maxX - minX, maxZ - minZ),
      makeMat(0x2f7d32, 0.95),
    );
    patchBase.rotation.x = -Math.PI / 2;
    patchBase.position.set((minX + maxX) * 0.5, 0.03, (minZ + maxZ) * 0.5);
    patchBase.receiveShadow = true;
    this.group.add(patchBase);

    const bladeGeo = new THREE.ConeGeometry(0.16, 1.05, 5);
    const bladeMatA = makeMat(0x22c55e, 0.65);
    const bladeMatB = makeMat(0x15803d, 0.68);
    const blades: THREE.Mesh[] = [];

    for (let x = minX + 0.5; x < maxX; x += 0.95) {
      for (let z = minZ + 0.5; z < maxZ; z += 0.95) {
        const blade = new THREE.Mesh(bladeGeo, (Math.floor(x + z) & 1) === 0 ? bladeMatA : bladeMatB);
        blade.position.set(
          x + (Math.random() - 0.5) * 0.35,
          0.52,
          z + (Math.random() - 0.5) * 0.35,
        );
        blade.rotation.y = Math.random() * Math.PI;
        blade.scale.set(1, 0.8 + Math.random() * 0.45, 1);
        blade.castShadow = true;
        this.group.add(blade);
        blades.push(blade);
      }
    }

    this.grassPatches.push({ minX, maxX, minZ, maxZ, blades });
  }

  private buildOneWayLedge(minX: number, maxX: number, z: number): void {
    const w = maxX - minX;
    const cx = (minX + maxX) * 0.5;
    const ridge = new THREE.Mesh(new THREE.BoxGeometry(w, 0.72, 0.85), makeMat(0x92400e, 0.85));
    ridge.position.set(cx, 0.36, z);
    ridge.castShadow = true;
    ridge.receiveShadow = true;
    this.group.add(ridge);

    const grassCap = new THREE.Mesh(new THREE.BoxGeometry(w + 0.06, 0.16, 0.92), makeMat(0x4d7c0f, 0.8));
    grassCap.position.set(cx, 0.75, z);
    this.group.add(grassCap);

    this.ledges.push({ minX, maxX, z });
  }

  // ==================== VIRIDIAN CITY (常磐市) ====================
  private buildViridianCity(): void {
    // Iconic Red-Roof Pokémon Center (精灵中心)
    this.buildServiceBuilding(-12, -72, 0xdc2626, 0xfef08a, 'center');
    // Iconic Blue-Roof Poké Mart (友好商店)
    this.buildServiceBuilding(12, -72, 0x2563eb, 0x38bdf8, 'mart');
    // Grand Viridian Gym Exterior (常磐道馆)
    this.buildViridianGym(0, -94);
    // Ornamental Fountain Plaza (喷泉广场)
    this.buildFountain(0, -72);
  }

  private buildServiceBuilding(
    x: number,
    z: number,
    roofColor: number,
    signGlow: number,
    kind: 'center' | 'mart',
  ): void {
    const bld = new THREE.Group();
    bld.position.set(x, 0, z);
    const winMat = this.makeWindowMat();

    const walls = new THREE.Mesh(new THREE.BoxGeometry(9.2, 4.6, 6.8), makeMat(0xf8fafc, 0.6));
    walls.position.y = 2.3;
    walls.castShadow = true;
    walls.receiveShadow = true;
    bld.add(walls);

    const roof = new THREE.Mesh(new THREE.BoxGeometry(9.8, 1.35, 7.4), makeMat(roofColor, 0.42, 0.15));
    roof.position.y = 5.2;
    roof.castShadow = true;
    bld.add(roof);

    // Glowing emblem on front roof fascia
    const emblem = new THREE.Mesh(
      kind === 'center' ? new THREE.SphereGeometry(0.75, 16, 14) : new THREE.BoxGeometry(2.6, 0.9, 0.25),
      makeMat(signGlow, 0.2, 0.2, signGlow, 1.8),
    );
    emblem.position.set(0, 5.2, 3.78);
    bld.add(emblem);

    // Sliding glass entrance
    const door = new THREE.Mesh(new THREE.BoxGeometry(2.2, 2.5, 0.18), winMat);
    door.position.set(0, 1.25, 3.42);
    bld.add(door);

    for (const wx of [-2.9, 2.9]) {
      const w = new THREE.Mesh(new THREE.BoxGeometry(2.0, 1.6, 0.16), winMat);
      w.position.set(wx, 2.2, 3.42);
      bld.add(w);
    }

    // Glowing floor pad indicator in front of entrance
    const padColor = kind === 'center' ? 0x22c55e : 0x38bdf8;
    const pad = new THREE.Mesh(
      new THREE.RingGeometry(1.1, 1.45, 24),
      new THREE.MeshBasicMaterial({
        color: padColor,
        side: THREE.DoubleSide,
        transparent: true,
        opacity: 0.78,
      }),
    );
    pad.rotation.x = -Math.PI / 2;
    pad.position.set(0, 0.05, 5.4);
    bld.add(pad);

    this.group.add(bld);
    this.addCollider(x, z, 9.6, 7.2);
  }

  private buildViridianGym(x: number, z: number): void {
    const gym = new THREE.Group();
    gym.position.set(x, 0, z);

    const main = new THREE.Mesh(new THREE.BoxGeometry(15, 6.2, 8.5), makeMat(0x334155, 0.55, 0.2));
    main.position.y = 3.1;
    main.castShadow = true;
    main.receiveShadow = true;
    gym.add(main);

    const roof = new THREE.Mesh(new THREE.BoxGeometry(15.8, 1.0, 9.2), makeMat(0x15803d, 0.45, 0.2));
    roof.position.y = 6.6;
    roof.castShadow = true;
    gym.add(roof);

    // Stone pillars
    const pillarMat = makeMat(0x94a3b8, 0.5, 0.15);
    for (const px of [-5.2, -2.4, 2.4, 5.2]) {
      const col = new THREE.Mesh(new THREE.CylinderGeometry(0.45, 0.52, 6.0, 12), pillarMat);
      col.position.set(px, 3.0, 4.4);
      col.castShadow = true;
      gym.add(col);
    }

    // Glowing Gym Emblem
    const badge = new THREE.Mesh(
      new THREE.OctahedronGeometry(0.95, 0),
      makeMat(0x4ade80, 0.2, 0.3, 0x4ade80, 1.9),
    );
    badge.position.set(0, 4.6, 4.45);
    gym.add(badge);

    this.group.add(gym);
    this.addCollider(x, z, 15.6, 9.2);
  }

  private buildFountain(x: number, z: number): void {
    const f = new THREE.Group();
    f.position.set(x, 0, z);

    const basin = new THREE.Mesh(new THREE.CylinderGeometry(3.2, 3.5, 0.85, 24), makeMat(0xe2e8f0, 0.55));
    basin.position.y = 0.42;
    basin.castShadow = true;
    basin.receiveShadow = true;
    f.add(basin);

    const water = new Reflector(new THREE.CircleGeometry(2.85, 24), {
      clipBias: 0.003,
      textureWidth: 256,
      textureHeight: 256,
      color: 0x38bdf8,
    });
    water.rotation.x = -Math.PI / 2;
    water.position.y = 0.78;
    f.add(water);

    const spire = new THREE.Mesh(new THREE.CylinderGeometry(0.42, 0.65, 2.6, 14), makeMat(0xcbd5e1, 0.5));
    spire.position.y = 1.6;
    spire.castShadow = true;
    f.add(spire);

    // Animated fountain water droplets
    const count = 80;
    const pos = new Float32Array(count * 3);
    for (let i = 0; i < count; i++) {
      pos[i * 3] = x;
      pos[i * 3 + 1] = 2.9;
      pos[i * 3 + 2] = z;
    }
    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.BufferAttribute(pos, 3));
    const drops = new THREE.Points(
      geo,
      new THREE.PointsMaterial({
        color: 0xbae6fd,
        size: 0.22,
        transparent: true,
        opacity: 0.82,
        blending: THREE.AdditiveBlending,
        depthWrite: false,
      }),
    );
    this.group.add(drops);
    this.fountainDrops = drops;
    this.fountainDropPos = pos;

    this.group.add(f);
    this.addCollider(x, z, 6.8, 6.8);
  }

  private buildForestPerimeter(): void {
    const trunkMat = makeMat(0x6b4423, 0.85);
    const crownMatA = makeMat(0x1f6f3b, 0.75);
    const crownMatB = makeMat(0x2d8a4e, 0.72);

    const addTree = (x: number, z: number, scale = 1.0) => {
      const t = new THREE.Group();
      t.position.set(x, 0, z);
      const trunk = new THREE.Mesh(new THREE.CylinderGeometry(0.32 * scale, 0.44 * scale, 2.2 * scale, 8), trunkMat);
      trunk.position.y = 1.1 * scale;
      trunk.castShadow = true;
      t.add(trunk);

      const c1 = new THREE.Mesh(new THREE.ConeGeometry(1.9 * scale, 2.8 * scale, 9), crownMatA);
      c1.position.y = 2.8 * scale;
      c1.castShadow = true;
      t.add(c1);

      const c2 = new THREE.Mesh(new THREE.ConeGeometry(1.4 * scale, 2.2 * scale, 9), crownMatB);
      c2.position.y = 4.3 * scale;
      c2.castShadow = true;
      t.add(c2);

      this.group.add(t);
    };

    // East & West lush forest walls along the entire Kanto corridor
    for (let z = -102; z <= 38; z += 4.8) {
      const westX = z < -46 ? -21 : z > 8 ? -18.5 : -14.5;
      const eastX = z < -46 ? 21 : z > 8 ? 18.5 : 14.5;
      addTree(westX, z, 0.95 + ((Math.abs(z) % 3) * 0.12));
      addTree(westX - 3.8, z + 2.2, 1.15);
      addTree(eastX, z, 0.95 + ((Math.abs(z + 1) % 3) * 0.12));
      addTree(eastX + 3.8, z + 2.2, 1.15);
    }

    // North boundary behind Viridian Gym
    for (let x = -22; x <= 22; x += 4.5) {
      addTree(x, -104, 1.1);
    }

    // Corridor outer walls
    this.addCollider(-16.5, -18, 2.2, 54);
    this.addCollider(16.5, -18, 2.2, 54);
    this.addCollider(-21.5, 24, 2.2, 36);
    this.addCollider(21.5, 24, 2.2, 36);
    this.addCollider(-22.5, -75, 2.2, 60);
    this.addCollider(22.5, -75, 2.2, 60);
    this.addCollider(0, -103, 46, 2.5);
  }

  private buildHealVfx(): void {
    const mat = new THREE.MeshBasicMaterial({
      color: 0x4ade80,
      transparent: true,
      opacity: 0.72,
      side: THREE.DoubleSide,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    this.healPillar = new THREE.Mesh(new THREE.CylinderGeometry(1.5, 1.8, 6.5, 24, 1, true), mat);
    this.healPillar.visible = false;
    this.group.add(this.healPillar);
  }

  private bindInput(): void {
    window.addEventListener('keydown', (e) => {
      this.keys.add(e.code);
    });
    window.addEventListener('keyup', (e) => {
      this.keys.delete(e.code);
    });

    const dom = this.kantoRenderer.renderer.domElement;
    dom.addEventListener('mousedown', (e) => {
      if (e.button === 0 || e.button === 2) {
        this.isDragging = true;
        this.lastMouseX = e.clientX;
        this.lastMouseY = e.clientY;
      }
    });
    window.addEventListener('mouseup', () => {
      this.isDragging = false;
    });
    window.addEventListener('mousemove', (e) => {
      if (!this.isDragging) return;
      const dx = e.clientX - this.lastMouseX;
      const dy = e.clientY - this.lastMouseY;
      this.lastMouseX = e.clientX;
      this.lastMouseY = e.clientY;
      this.camYaw -= dx * 0.0065;
      this.camPitch = THREE.MathUtils.clamp(this.camPitch + dy * 0.005, 0.2, 1.05);
    });
    dom.addEventListener(
      'wheel',
      (e) => {
        this.camDistance = THREE.MathUtils.clamp(this.camDistance + e.deltaY * 0.008, 7.5, 22);
      },
      { passive: true },
    );
  }

  private collides(x: number, z: number, prevZ: number): boolean {
    const r = 0.55;
    for (const c of this.colliders) {
      if (x + r > c.minX && x - r < c.maxX && z + r > c.minZ && z - r < c.maxZ) {
        return true;
      }
    }
    // One-way ledges: block moving northward (z decreasing) across ledge
    for (const l of this.ledges) {
      if (x > l.minX - 0.3 && x < l.maxX + 0.3) {
        if (prevZ >= l.z + 0.45 && z < l.z + 0.65) {
          return true;
        }
      }
    }
    return false;
  }

  /**
   * Updates exploration world. Returns `true` when tall grass triggers a wild encounter!
   */
  public update(dt: number, active: boolean): boolean {
    this.worldTime += dt;
    const t = this.worldTime;

    // Animated landmarks
    if (this.windmillHub) {
      this.windmillHub.rotation.z -= dt * 1.45;
    }
    if (this.satelliteDish) {
      this.satelliteDish.rotation.y = Math.sin(t * 0.6) * 0.85;
    }
    for (let i = 0; i < this.flowerHeads.length; i++) {
      this.flowerHeads[i]!.rotation.z = Math.sin(t * 2.5 + i) * 0.22;
    }

    // Animated Viridian fountain droplets
    if (this.fountainDrops && this.fountainDropPos) {
      for (let i = 0; i < 80; i++) {
        const phase = (t * 1.35 + i * 0.13) % 1;
        const angle = i * 2.39996;
        const rad = phase * 2.2;
        const y = 2.85 + Math.sin(phase * Math.PI) * 1.65 - phase * phase * 2.1;
        this.fountainDropPos[i * 3] = Math.cos(angle) * rad;
        this.fountainDropPos[i * 3 + 1] = Math.max(0.82, y);
        this.fountainDropPos[i * 3 + 2] = -72 + Math.sin(angle) * rad;
      }
      (this.fountainDrops.geometry.attributes['position'] as THREE.BufferAttribute).needsUpdate = true;
    }

    // Healing pillar animation
    if (this.healTimer > 0 && this.healPillar) {
      this.healTimer = Math.max(0, this.healTimer - dt);
      const p = 1 - this.healTimer / 1.4;
      this.healPillar.rotation.y += dt * 4.5;
      this.healPillar.scale.set(1 + p * 0.35, 1 + Math.sin(p * Math.PI) * 0.4, 1 + p * 0.35);
      (this.healPillar.material as THREE.MeshBasicMaterial).opacity = (1 - p) * 0.78;
      if (this.healTimer <= 0) {
        this.healPillar.visible = false;
      }
    }

    // Rustling tall grass around player
    for (const patch of this.grassPatches) {
      for (let i = 0; i < patch.blades.length; i++) {
        const b = patch.blades[i]!;
        const dx = b.position.x - this.playerPos.x;
        const dz = b.position.z - this.playerPos.z;
        const distSq = dx * dx + dz * dz;
        if (distSq < 2.2) {
          const push = (1 - Math.sqrt(distSq) / 1.5) * 0.65;
          b.rotation.x = dz * push;
          b.rotation.z = -dx * push;
        } else {
          b.rotation.x = Math.sin(t * 2.2 + b.position.x * 0.7) * 0.1;
          b.rotation.z = Math.cos(t * 1.9 + b.position.z * 0.7) * 0.1;
        }
      }
    }

    if (!active) {
      this.ashRig.update(dt);
      this.followerRig.update(dt);
      return false;
    }

    this.encounterCooldown = Math.max(0, this.encounterCooldown - dt);
    let triggeredEncounter = false;

    // Handle one-way ledge jump arc
    if (this.ledgeJumpTime >= 0) {
      this.ledgeJumpTime += dt * 2.6;
      const p = Math.min(1, this.ledgeJumpTime);
      this.playerPos.lerpVectors(this.ledgeStart, this.ledgeEnd, p);
      this.playerPos.y = Math.sin(p * Math.PI) * 1.35;
      if (p >= 1) {
        this.playerPos.y = 0;
        this.ledgeJumpTime = -1;
      }
      this.ashRig.setAnimState('run');
    } else {
      // WASD / Arrow movement relative to camera yaw
      let moveX = 0;
      let moveZ = 0;
      if (this.keys.has('KeyW') || this.keys.has('ArrowUp')) moveZ -= 1;
      if (this.keys.has('KeyS') || this.keys.has('ArrowDown')) moveZ += 1;
      if (this.keys.has('KeyA') || this.keys.has('ArrowLeft')) moveX -= 1;
      if (this.keys.has('KeyD') || this.keys.has('ArrowRight')) moveX += 1;

      const moving = moveX !== 0 || moveZ !== 0;
      if (moving) {
        const len = Math.hypot(moveX, moveZ);
        moveX /= len;
        moveZ /= len;

        const sinY = Math.sin(this.camYaw);
        const cosY = Math.cos(this.camYaw);
        const worldDX = moveX * cosY + moveZ * sinY;
        const worldDZ = -moveX * sinY + moveZ * cosY;

        const speed = 9.2;
        const nextX = this.playerPos.x + worldDX * speed * dt;
        const nextZ = this.playerPos.z + worldDZ * speed * dt;

        // Check southward one-way ledge jump trigger
        let jumpedLedge = false;
        if (worldDZ > 0.25) {
          for (const l of this.ledges) {
            if (
              this.playerPos.x > l.minX - 0.2 &&
              this.playerPos.x < l.maxX + 0.2 &&
              this.playerPos.z < l.z - 0.1 &&
              nextZ >= l.z - 0.55
            ) {
              this.ledgeStart.copy(this.playerPos);
              this.ledgeEnd.set(this.playerPos.x, 0, l.z + 1.55);
              this.ledgeJumpTime = 0;
              jumpedLedge = true;
              break;
            }
          }
        }

        if (!jumpedLedge) {
          if (!this.collides(nextX, this.playerPos.z, this.playerPos.z)) {
            this.playerPos.x = nextX;
          }
          if (!this.collides(this.playerPos.x, nextZ, this.playerPos.z)) {
            this.playerPos.z = nextZ;
          }
        }

        const targetYaw = Math.atan2(worldDX, worldDZ);
        let diff = targetYaw - this.playerYaw;
        while (diff > Math.PI) diff -= Math.PI * 2;
        while (diff < -Math.PI) diff += Math.PI * 2;
        this.playerYaw += diff * (1 - Math.exp(-dt * 14));
        this.ashRig.setAnimState('run');

        // Tall grass encounter buildup
        if (this.isInTallGrass() && this.encounterCooldown <= 0) {
          this.grassStepAccum += speed * dt;
          if (this.grassStepAccum > 5.8) {
            this.grassStepAccum = 0;
            if (Math.random() < 0.62) {
              this.encounterCooldown = 3.2;
              triggeredEncounter = true;
            }
          }
        }
      } else {
        this.ashRig.setAnimState('idle');
      }
    }

    this.ashRig.root.position.copy(this.playerPos);
    this.ashRig.root.rotation.y = this.playerYaw;
    this.ashRig.update(dt);

    // Yellow-version following Pikachu (spring-damped follow + idle head-tilt)
    const desiredBackX = this.playerPos.x - Math.sin(this.playerYaw) * 1.9 + Math.cos(this.playerYaw) * 0.55;
    const desiredBackZ = this.playerPos.z - Math.cos(this.playerYaw) * 1.9 - Math.sin(this.playerYaw) * 0.55;
    const fdx = desiredBackX - this.followerPos.x;
    const fdz = desiredBackZ - this.followerPos.z;
    const fDist = Math.hypot(fdx, fdz);
    if (fDist > 0.28) {
      const followSpeed = Math.min(11.5, fDist * 4.5);
      this.followerPos.x += (fdx / fDist) * followSpeed * dt;
      this.followerPos.z += (fdz / fDist) * followSpeed * dt;
      const fTargetYaw = Math.atan2(fdx, fdz);
      let fDiff = fTargetYaw - this.followerRig.root.rotation.y;
      while (fDiff > Math.PI) fDiff -= Math.PI * 2;
      while (fDiff < -Math.PI) fDiff += Math.PI * 2;
      this.followerRig.root.rotation.y += fDiff * (1 - Math.exp(-dt * 10));
      this.followerRig.setAnimState('run');
    } else {
      this.followerRig.setAnimState('idle');
    }
    this.followerRig.root.position.copy(this.followerPos);
    this.followerRig.update(dt);

    // Third-person camera orbit smooth follow
    const cam = this.kantoRenderer.camera;
    const horiz = Math.cos(this.camPitch) * this.camDistance;
    const desiredCamPos = new THREE.Vector3(
      this.playerPos.x + Math.sin(this.camYaw) * horiz,
      this.playerPos.y + Math.sin(this.camPitch) * this.camDistance + 1.8,
      this.playerPos.z + Math.cos(this.camYaw) * horiz,
    );
    cam.position.lerp(desiredCamPos, 1 - Math.exp(-dt * 9));
    cam.lookAt(this.playerPos.x, this.playerPos.y + 1.45, this.playerPos.z);

    return triggeredEncounter;
  }
}
