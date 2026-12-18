import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import type { SpeciesData } from '../data/adapter';

export type RigAnimState =
  | 'idle'
  | 'run'
  | 'throw'
  | 'windup'
  | 'lunge'
  | 'hit'
  | 'faint'
  | 'celebrate'
  | 'evolve';

function makeMat(
  color: number,
  roughness = 0.55,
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

function enableShadows(obj: THREE.Object3D): void {
  obj.traverse((child) => {
    if ((child as THREE.Mesh).isMesh) {
      child.castShadow = true;
      child.receiveShadow = true;
    }
  });
}

export class CreatureRig {
  public readonly root = new THREE.Group();
  public readonly body = new THREE.Group();
  public readonly head = new THREE.Group();
  public readonly leftEar = new THREE.Group();
  public readonly rightEar = new THREE.Group();
  public readonly leftArm = new THREE.Group();
  public readonly rightArm = new THREE.Group();
  public readonly leftLeg = new THREE.Group();
  public readonly rightLeg = new THREE.Group();
  public readonly tailSegments: THREE.Group[] = [];

  public flameNode: THREE.Group | null = null;
  private flameLight: THREE.PointLight | null = null;
  private flameOuter: THREE.Mesh | null = null;
  private flameInner: THREE.Mesh | null = null;
  private auraMesh: THREE.Mesh | null = null;

  public readonly speciesId: number | 'ash';
  public readonly isAvian: boolean;
  public readonly isFloating: boolean;
  public readonly isQuadruped: boolean;

  private animState: RigAnimState = 'idle';
  private animTime = Math.random() * 10;
  private stateTimer = 0;
  private hitFlashTimer = 0;
  private evolveGlow = 0;
  private baseBodyY = 0;
  private readonly flashMaterials: Array<{
    mat: THREE.MeshStandardMaterial;
    origEmissive: THREE.Color;
    origIntensity: number;
  }> = [];

  constructor(species: SpeciesData | 'ash') {
    this.root.add(this.body);

    if (species === 'ash') {
      this.speciesId = 'ash';
      this.isAvian = false;
      this.isFloating = false;
      this.isQuadruped = false;
      this.buildAsh();
    } else {
      this.speciesId = species.id;
      this.isAvian = species.archetype === 'avian' || species.id === 6;
      this.isFloating = species.archetype === 'floating';
      this.isQuadruped = species.archetype === 'quadruped' || species.archetype === 'bulb';
      this.buildCreature(species);
      this.root.scale.setScalar(species.scale);
    }

    // Aura shell for evolution white-light spectacle
    const auraMat = new THREE.MeshBasicMaterial({
      color: 0xffffff,
      transparent: true,
      opacity: 0,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    this.auraMesh = new THREE.Mesh(new THREE.SphereGeometry(1.1, 20, 16), auraMat);
    this.auraMesh.position.y = 0.85;
    this.auraMesh.visible = false;
    this.root.add(this.auraMesh);

    this.baseBodyY = this.body.position.y;
    enableShadows(this.root);
    this.collectMaterials();
  }

  private collectMaterials(): void {
    this.flashMaterials.length = 0;
    this.body.traverse((obj) => {
      const mesh = obj as THREE.Mesh;
      if (mesh.isMesh && mesh.material instanceof THREE.MeshStandardMaterial) {
        this.flashMaterials.push({
          mat: mesh.material,
          origEmissive: mesh.material.emissive.clone(),
          origIntensity: mesh.material.emissiveIntensity,
        });
      }
    });
  }

  public setAnimState(state: RigAnimState, duration = 0): void {
    this.animState = state;
    this.stateTimer = duration;
  }

  public getAnimState(): RigAnimState {
    return this.animState;
  }

  public triggerHitFlash(duration = 0.16): void {
    this.hitFlashTimer = duration;
  }

  public setEvolveGlow(intensity: number): void {
    this.evolveGlow = THREE.MathUtils.clamp(intensity, 0, 1);
    if (this.auraMesh) {
      this.auraMesh.visible = this.evolveGlow > 0.01;
      const mat = this.auraMesh.material as THREE.MeshBasicMaterial;
      mat.opacity = this.evolveGlow * 0.88;
      this.auraMesh.scale.setScalar(0.8 + this.evolveGlow * 0.9);
    }
  }

  /**
   * Optional async Rust Forge `.glb` preview loader.
   * Calls `/v1/forge/build` if a local Hephaestus daemon is running; gracefully
   * keeps the sculpted procedural rig if unavailable.
   */
  public async tryLoadForgeGlb(endpoint: string, slug: string): Promise<boolean> {
    try {
      const res = await fetch(`${endpoint.replace(/\/$/, '')}/v1/forge/build`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ prompt: slug, format: 'glb' }),
      });
      if (!res.ok) return false;
      const data = (await res.json()) as { url?: string };
      if (!data.url) return false;
      const loader = new GLTFLoader();
      const gltf = await loader.loadAsync(data.url);
      this.body.clear();
      this.body.add(gltf.scene);
      enableShadows(gltf.scene);
      this.collectMaterials();
      return true;
    } catch {
      return false;
    }
  }

  private addEyes(
    parent: THREE.Object3D,
    z: number,
    y: number,
    xOffset: number,
    size = 0.075,
    irisColor = 0x111827,
  ): void {
    const eyeMat = makeMat(irisColor, 0.15, 0.1);
    const glintMat = makeMat(0xffffff, 0.1, 0, 0xffffff, 0.8);
    for (const sign of [-1, 1]) {
      const eye = new THREE.Mesh(new THREE.SphereGeometry(size, 12, 10), eyeMat);
      eye.position.set(sign * xOffset, y, z);
      eye.scale.set(0.85, 1.1, 0.6);
      parent.add(eye);
      const glint = new THREE.Mesh(new THREE.SphereGeometry(size * 0.34, 8, 8), glintMat);
      glint.position.set(sign * xOffset + sign * size * 0.18, y + size * 0.25, z + size * 0.45);
      parent.add(glint);
    }
  }

  // ==================== BESPOKE: ASH (小智) ====================
  private buildAsh(): void {
    const skin = makeMat(0xf7cba4, 0.65);
    const jacketBlue = makeMat(0x1d4ed8, 0.55);
    const jacketWhite = makeMat(0xf8fafc, 0.5);
    const shirtDark = makeMat(0x111827, 0.65);
    const jeans = makeMat(0x1e3a5f, 0.72);
    const capRed = makeMat(0xdc2626, 0.48);
    const hairBlack = makeMat(0x111827, 0.7);
    const packGreen = makeMat(0x15803d, 0.62);
    const shoeRed = makeMat(0xb91c1c, 0.5);

    this.body.position.set(0, 0.96, 0);

    // Torso
    const torso = new THREE.Mesh(new THREE.CylinderGeometry(0.24, 0.21, 0.56, 14), jacketBlue);
    torso.position.y = 0.08;
    this.body.add(torso);

    // White collar & front shirt stripe
    const collar = new THREE.Mesh(new THREE.TorusGeometry(0.18, 0.055, 8, 16), jacketWhite);
    collar.rotation.x = Math.PI / 2;
    collar.position.y = 0.35;
    this.body.add(collar);

    const innerShirt = new THREE.Mesh(new THREE.BoxGeometry(0.15, 0.48, 0.24), shirtDark);
    innerShirt.position.set(0, 0.08, 0.12);
    this.body.add(innerShirt);

    // Backpack
    const pack = new THREE.Mesh(new THREE.BoxGeometry(0.34, 0.4, 0.2), packGreen);
    pack.position.set(0, 0.12, -0.22);
    this.body.add(pack);

    // Head
    this.head.position.set(0, 0.54, 0);
    this.body.add(this.head);

    const skull = new THREE.Mesh(new THREE.SphereGeometry(0.24, 16, 14), skin);
    this.head.add(skull);
    this.addEyes(this.head, 0.2, 0.02, 0.085, 0.042, 0x1e1b18);

    // Spiky hair tuft
    const hairBack = new THREE.Mesh(new THREE.SphereGeometry(0.245, 14, 12), hairBlack);
    hairBack.position.set(0, 0.03, -0.05);
    this.head.add(hairBack);

    // Iconic red/white trainer cap
    const capDome = new THREE.Mesh(
      new THREE.SphereGeometry(0.26, 16, 12, 0, Math.PI * 2, 0, Math.PI * 0.56),
      capRed,
    );
    capDome.position.set(0, 0.03, 0);
    this.head.add(capDome);

    const capFront = new THREE.Mesh(new THREE.BoxGeometry(0.26, 0.14, 0.08), jacketWhite);
    capFront.position.set(0, 0.14, 0.21);
    this.head.add(capFront);

    const capBadge = new THREE.Mesh(
      new THREE.TorusGeometry(0.045, 0.015, 6, 12, Math.PI),
      makeMat(0x16a34a, 0.4, 0.1, 0x16a34a, 0.2),
    );
    capBadge.position.set(0, 0.13, 0.255);
    this.head.add(capBadge);

    const visor = new THREE.Mesh(new THREE.CylinderGeometry(0.24, 0.26, 0.035, 16, 1, false, -0.9, 1.8), capRed);
    visor.position.set(0, 0.08, 0.15);
    this.head.add(visor);

    // Arms
    for (const [grp, sign] of [
      [this.leftArm, -1],
      [this.rightArm, 1],
    ] as const) {
      grp.position.set(sign * 0.29, 0.3, 0);
      this.body.add(grp);
      const sleeve = new THREE.Mesh(new THREE.CylinderGeometry(0.08, 0.075, 0.18, 10), jacketWhite);
      sleeve.position.y = -0.08;
      grp.add(sleeve);
      const arm = new THREE.Mesh(new THREE.CylinderGeometry(0.062, 0.055, 0.34, 10), skin);
      arm.position.y = -0.28;
      grp.add(arm);
      const glove = new THREE.Mesh(new THREE.SphereGeometry(0.068, 10, 10), makeMat(0x15803d, 0.55));
      glove.position.y = -0.46;
      grp.add(glove);
    }

    // Legs
    for (const [grp, sign] of [
      [this.leftLeg, -1],
      [this.rightLeg, 1],
    ] as const) {
      grp.position.set(sign * 0.11, -0.2, 0);
      this.body.add(grp);
      const leg = new THREE.Mesh(new THREE.CylinderGeometry(0.085, 0.075, 0.52, 10), jeans);
      leg.position.y = -0.26;
      grp.add(leg);
      const shoe = new THREE.Mesh(new THREE.BoxGeometry(0.14, 0.11, 0.24), shoeRed);
      shoe.position.set(0, -0.55, 0.04);
      grp.add(shoe);
    }
  }

  // ==================== CREATURE DISPATCH ====================
  private buildCreature(sp: SpeciesData): void {
    switch (sp.id) {
      case 25:
      case 26:
        this.buildPikachuLine(sp);
        break;
      case 4:
      case 5:
      case 6:
        this.buildCharmanderLine(sp);
        break;
      case 7:
      case 8:
      case 9:
        this.buildSquirtleLine(sp);
        break;
      case 1:
      case 2:
      case 3:
        this.buildBulbasaurLine(sp);
        break;
      case 16:
      case 17:
      case 18:
        this.buildPidgeyLine(sp);
        break;
      case 19:
      case 20:
        this.buildRattataLine(sp);
        break;
      default:
        this.buildArchetypeGeneric(sp);
        break;
    }
  }

  // ==================== PIKACHU / RAICHU ====================
  private buildPikachuLine(sp: SpeciesData): void {
    const isRaichu = sp.id === 26;
    const yellow = makeMat(sp.palette.primary, 0.45);
    const brown = makeMat(sp.palette.secondary, 0.55);
    const cheekMat = makeMat(
      sp.palette.accent,
      0.3,
      0.1,
      sp.palette.emissive ?? 0xfacc15,
      isRaichu ? 0.55 : 0.7,
    );
    const black = makeMat(0x111827, 0.5);

    this.body.position.set(0, 0.52, 0);

    // Chubby body
    const torso = new THREE.Mesh(new THREE.SphereGeometry(0.34, 18, 16), yellow);
    torso.scale.set(0.95, 1.15, 0.9);
    this.body.add(torso);

    // Back stripes
    for (const yOff of [-0.04, 0.1]) {
      const stripe = new THREE.Mesh(new THREE.BoxGeometry(0.36, 0.06, 0.08), brown);
      stripe.position.set(0, yOff, -0.28);
      this.body.add(stripe);
    }

    // Head
    this.head.position.set(0, 0.46, 0.04);
    this.body.add(this.head);

    const skull = new THREE.Mesh(new THREE.SphereGeometry(0.28, 18, 16), yellow);
    skull.scale.set(1.06, 0.96, 0.98);
    this.head.add(skull);

    this.addEyes(this.head, 0.23, 0.04, 0.11, 0.052, 0x0f172a);

    // Nose
    const nose = new THREE.Mesh(new THREE.SphereGeometry(0.022, 8, 8), black);
    nose.position.set(0, -0.01, 0.27);
    this.head.add(nose);

    // Glowing electric cheeks
    for (const sign of [-1, 1]) {
      const cheek = new THREE.Mesh(new THREE.SphereGeometry(0.068, 12, 10), cheekMat);
      cheek.position.set(sign * 0.19, -0.05, 0.19);
      cheek.scale.set(1, 0.9, 0.55);
      this.head.add(cheek);
    }

    // Articulated long ears with black tips
    for (const [earGrp, sign] of [
      [this.leftEar, -1],
      [this.rightEar, 1],
    ] as const) {
      earGrp.position.set(sign * 0.16, 0.22, -0.02);
      earGrp.rotation.z = -sign * 0.42;
      this.head.add(earGrp);

      const earBase = new THREE.Mesh(new THREE.ConeGeometry(0.075, 0.34, 10), yellow);
      earBase.position.y = 0.17;
      earGrp.add(earBase);

      const earTip = new THREE.Mesh(new THREE.ConeGeometry(0.046, 0.15, 10), black);
      earTip.position.y = 0.33;
      earGrp.add(earTip);
    }

    // Short arms & feet
    for (const [armGrp, sign] of [
      [this.leftArm, -1],
      [this.rightArm, 1],
    ] as const) {
      armGrp.position.set(sign * 0.26, 0.12, 0.14);
      this.body.add(armGrp);
      const arm = new THREE.Mesh(new THREE.CapsuleGeometry(0.06, 0.14, 6, 8), yellow);
      arm.rotation.z = sign * 0.5;
      arm.rotation.x = 0.6;
      armGrp.add(arm);
    }

    for (const [legGrp, sign] of [
      [this.leftLeg, -1],
      [this.rightLeg, 1],
    ] as const) {
      legGrp.position.set(sign * 0.16, -0.32, 0.04);
      this.body.add(legGrp);
      const foot = new THREE.Mesh(new THREE.BoxGeometry(0.11, 0.08, 0.22), yellow);
      foot.position.set(0, -0.1, 0.05);
      legGrp.add(foot);
    }

    // Multi-segment lightning bolt tail
    const seg1 = new THREE.Group();
    seg1.position.set(0, -0.1, -0.28);
    this.body.add(seg1);
    const t1 = new THREE.Mesh(new THREE.BoxGeometry(0.07, 0.24, 0.05), brown);
    t1.position.set(0, 0.12, -0.05);
    t1.rotation.x = -0.45;
    seg1.add(t1);
    this.tailSegments.push(seg1);

    const seg2 = new THREE.Group();
    seg2.position.set(0, 0.22, -0.14);
    seg1.add(seg2);
    const t2 = new THREE.Mesh(new THREE.BoxGeometry(0.09, 0.26, 0.05), yellow);
    t2.position.set(0.04, 0.14, -0.06);
    t2.rotation.z = -0.35;
    t2.rotation.x = -0.35;
    seg2.add(t2);
    this.tailSegments.push(seg2);

    const seg3 = new THREE.Group();
    seg3.position.set(0.08, 0.25, -0.14);
    seg2.add(seg3);
    const boltTip = new THREE.Mesh(
      new THREE.BoxGeometry(isRaichu ? 0.24 : 0.22, isRaichu ? 0.24 : 0.34, 0.05),
      yellow,
    );
    boltTip.position.set(0.04, 0.15, -0.04);
    boltTip.rotation.z = -0.25;
    seg3.add(boltTip);
    this.tailSegments.push(seg3);
  }

  // ==================== CHARMANDER / CHARMELEON / CHARIZARD ====================
  private buildCharmanderLine(sp: SpeciesData): void {
    const isCharmeleon = sp.id === 5;
    const isCharizard = sp.id === 6;

    const skin = makeMat(sp.palette.primary, 0.45);
    const belly = makeMat(sp.palette.secondary, 0.55);
    const wingMembrane = makeMat(0x0d9488, 0.4, 0.1);

    this.body.position.set(0, isCharizard ? 0.78 : 0.58, 0);

    // Torso
    const torso = new THREE.Mesh(
      new THREE.SphereGeometry(isCharizard ? 0.44 : 0.33, 18, 16),
      skin,
    );
    torso.scale.set(0.95, 1.25, 0.92);
    this.body.add(torso);

    const bellyMesh = new THREE.Mesh(
      new THREE.SphereGeometry(isCharizard ? 0.36 : 0.26, 14, 14),
      belly,
    );
    bellyMesh.position.set(0, -0.04, isCharizard ? 0.15 : 0.11);
    bellyMesh.scale.set(0.9, 1.15, 0.72);
    this.body.add(bellyMesh);

    // Neck & Head
    this.head.position.set(0, isCharizard ? 0.72 : 0.52, isCharizard ? 0.14 : 0.06);
    this.body.add(this.head);

    if (isCharizard) {
      const neck = new THREE.Mesh(new THREE.CylinderGeometry(0.14, 0.2, 0.34, 12), skin);
      neck.position.set(0, -0.18, -0.04);
      this.head.add(neck);
    }

    const skull = new THREE.Mesh(new THREE.SphereGeometry(0.25, 16, 14), skin);
    this.head.add(skull);

    // Snout
    const snout = new THREE.Mesh(new THREE.BoxGeometry(0.24, 0.16, 0.26), skin);
    snout.position.set(0, -0.04, 0.2);
    this.head.add(snout);

    this.addEyes(this.head, 0.18, 0.07, 0.11, 0.048, 0x0f766e);

    // Horns for Charmeleon / Charizard
    if (isCharmeleon) {
      const horn = new THREE.Mesh(new THREE.ConeGeometry(0.08, 0.28, 8), skin);
      horn.position.set(0, 0.18, -0.18);
      horn.rotation.x = -0.85;
      this.head.add(horn);
    } else if (isCharizard) {
      for (const sign of [-1, 1]) {
        const horn = new THREE.Mesh(new THREE.ConeGeometry(0.065, 0.34, 8), skin);
        horn.position.set(sign * 0.12, 0.2, -0.16);
        horn.rotation.x = -0.75;
        horn.rotation.z = -sign * 0.2;
        this.head.add(horn);
      }
    }

    // Arms (or Charizard's dragon wings on leftArm/rightArm for dramatic flapping!)
    if (isCharizard) {
      for (const [wingGrp, sign] of [
        [this.leftArm, -1],
        [this.rightArm, 1],
      ] as const) {
        wingGrp.position.set(sign * 0.32, 0.32, -0.22);
        this.body.add(wingGrp);
        const spar = new THREE.Mesh(new THREE.BoxGeometry(0.95, 0.09, 0.09), skin);
        spar.position.set(sign * 0.48, 0.26, -0.06);
        spar.rotation.z = sign * 0.32;
        wingGrp.add(spar);

        const membrane = new THREE.Mesh(new THREE.BoxGeometry(0.92, 0.62, 0.03), wingMembrane);
        membrane.position.set(sign * 0.48, 0.02, -0.1);
        membrane.rotation.z = sign * 0.18;
        wingGrp.add(membrane);
      }
      // Front forelimbs
      for (const sign of [-1, 1]) {
        const foreArm = new THREE.Mesh(new THREE.CapsuleGeometry(0.075, 0.26, 6, 8), skin);
        foreArm.position.set(sign * 0.34, 0.08, 0.22);
        foreArm.rotation.x = 0.7;
        this.body.add(foreArm);
      }
    } else {
      for (const [armGrp, sign] of [
        [this.leftArm, -1],
        [this.rightArm, 1],
      ] as const) {
        armGrp.position.set(sign * 0.27, 0.15, 0.08);
        this.body.add(armGrp);
        const arm = new THREE.Mesh(new THREE.CapsuleGeometry(0.065, 0.2, 6, 8), skin);
        arm.rotation.z = sign * 0.45;
        arm.rotation.x = 0.5;
        armGrp.add(arm);
      }
    }

    // Legs
    for (const [legGrp, sign] of [
      [this.leftLeg, -1],
      [this.rightLeg, 1],
    ] as const) {
      legGrp.position.set(sign * 0.2, isCharizard ? -0.44 : -0.34, 0);
      this.body.add(legGrp);
      const leg = new THREE.Mesh(
        new THREE.CapsuleGeometry(isCharizard ? 0.13 : 0.1, isCharizard ? 0.24 : 0.18, 6, 8),
        skin,
      );
      leg.position.y = -0.14;
      legGrp.add(leg);
    }

    // Multi-segment tail + animated glowing HDR flame!
    let prev: THREE.Object3D = this.body;
    const segCount = 3;
    for (let i = 0; i < segCount; i++) {
      const seg = new THREE.Group();
      if (i === 0) {
        seg.position.set(0, -0.22, -0.28);
      } else {
        seg.position.set(0, 0.06, -0.28);
      }
      prev.add(seg);
      const r = (isCharizard ? 0.14 : 0.11) * (1 - i * 0.22);
      const tailMesh = new THREE.Mesh(new THREE.ConeGeometry(r, 0.34, 10), skin);
      tailMesh.rotation.x = -Math.PI / 2 + 0.22;
      tailMesh.position.set(0, 0.04, -0.15);
      seg.add(tailMesh);
      this.tailSegments.push(seg);
      prev = seg;
    }

    // Glowing Tail Flame
    const flameGrp = new THREE.Group();
    flameGrp.position.set(0, 0.14, -0.28);
    prev.add(flameGrp);
    this.flameNode = flameGrp;

    const flameScale = isCharizard ? 1.55 : isCharmeleon ? 1.25 : 1.0;
    const outerMat = makeMat(0xff5500, 0.2, 0, 0xff6a00, 2.4);
    const innerMat = makeMat(0xfef08a, 0.1, 0, 0xfff59d, 3.0);

    this.flameOuter = new THREE.Mesh(new THREE.ConeGeometry(0.13 * flameScale, 0.36 * flameScale, 10), outerMat);
    this.flameOuter.position.y = 0.16 * flameScale;
    flameGrp.add(this.flameOuter);

    this.flameInner = new THREE.Mesh(new THREE.ConeGeometry(0.075 * flameScale, 0.22 * flameScale, 8), innerMat);
    this.flameInner.position.y = 0.12 * flameScale;
    flameGrp.add(this.flameInner);

    this.flameLight = new THREE.PointLight(0xff7b00, isCharizard ? 2.4 : 1.5, 5.5);
    this.flameLight.position.y = 0.18 * flameScale;
    flameGrp.add(this.flameLight);
  }

  // ==================== SQUIRTLE / WARTORTLE / BLASTOISE ====================
  private buildSquirtleLine(sp: SpeciesData): void {
    const isBlastoise = sp.id === 9;
    const skin = makeMat(sp.palette.primary, 0.42);
    const shellBrown = makeMat(sp.palette.secondary, 0.55);
    const shellRim = makeMat(0xfef3c7, 0.55);

    this.body.position.set(0, 0.52, 0);

    // Shell back + front belly
    const shell = new THREE.Mesh(new THREE.SphereGeometry(0.38, 16, 14), shellBrown);
    shell.position.set(0, 0.02, -0.1);
    shell.scale.set(0.95, 1.15, 0.85);
    this.body.add(shell);

    const rim = new THREE.Mesh(new THREE.TorusGeometry(0.35, 0.06, 10, 20), shellRim);
    rim.position.set(0, 0.02, 0.02);
    rim.scale.set(0.95, 1.12, 0.6);
    this.body.add(rim);

    const belly = new THREE.Mesh(new THREE.SphereGeometry(0.32, 14, 12), shellRim);
    belly.position.set(0, 0.0, 0.08);
    belly.scale.set(0.9, 1.08, 0.65);
    this.body.add(belly);

    // Blastoise hydro cannons
    if (isBlastoise) {
      const steel = makeMat(0x94a3b8, 0.25, 0.85);
      for (const sign of [-1, 1]) {
        const cannon = new THREE.Mesh(new THREE.CylinderGeometry(0.085, 0.095, 0.42, 12), steel);
        cannon.position.set(sign * 0.24, 0.36, -0.02);
        cannon.rotation.x = 0.72;
        this.body.add(cannon);
      }
    }

    // Head
    this.head.position.set(0, 0.48, 0.1);
    this.body.add(this.head);
    const skull = new THREE.Mesh(new THREE.SphereGeometry(0.25, 16, 14), skin);
    this.head.add(skull);
    this.addEyes(this.head, 0.21, 0.04, 0.1, 0.048, 0x7c2d12);

    // Arms & legs
    for (const [armGrp, sign] of [
      [this.leftArm, -1],
      [this.rightArm, 1],
    ] as const) {
      armGrp.position.set(sign * 0.3, 0.14, 0.12);
      this.body.add(armGrp);
      const arm = new THREE.Mesh(new THREE.CapsuleGeometry(0.075, 0.2, 6, 8), skin);
      arm.rotation.z = sign * 0.55;
      armGrp.add(arm);
    }

    for (const [legGrp, sign] of [
      [this.leftLeg, -1],
      [this.rightLeg, 1],
    ] as const) {
      legGrp.position.set(sign * 0.18, -0.32, 0.04);
      this.body.add(legGrp);
      const leg = new THREE.Mesh(new THREE.CapsuleGeometry(0.09, 0.16, 6, 8), skin);
      leg.position.y = -0.12;
      legGrp.add(leg);
    }

    // Curled tail
    const tail = new THREE.Group();
    tail.position.set(0, -0.18, -0.32);
    this.body.add(tail);
    const swirl = new THREE.Mesh(new THREE.TorusGeometry(0.14, 0.075, 10, 16, Math.PI * 1.4), skin);
    swirl.rotation.y = Math.PI / 2;
    swirl.position.set(0, 0.08, -0.12);
    tail.add(swirl);
    this.tailSegments.push(tail);
  }

  // ==================== BULBASAUR / IVYSAUR / VENUSAUR ====================
  private buildBulbasaurLine(sp: SpeciesData): void {
    const skin = makeMat(sp.palette.primary, 0.5);
    const spotMat = makeMat(sp.palette.secondary, 0.55);
    const bulbGreen = makeMat(0x22c55e, 0.48);
    const flowerPink = makeMat(sp.palette.accent, 0.42, 0.05, sp.palette.accent, 0.15);

    this.body.position.set(0, 0.42, 0);

    // Quadruped body
    const torso = new THREE.Mesh(new THREE.SphereGeometry(0.38, 16, 14), skin);
    torso.scale.set(1.0, 0.78, 1.25);
    this.body.add(torso);

    // Spots
    for (const [x, y, z] of [
      [-0.24, 0.1, 0.1],
      [0.26, 0.06, -0.12],
      [0.16, 0.15, 0.22],
    ]) {
      const spot = new THREE.Mesh(new THREE.SphereGeometry(0.08, 8, 8), spotMat);
      spot.position.set(x!, y!, z!);
      this.body.add(spot);
    }

    // Back bulb / blooming flower
    const bulb = new THREE.Mesh(new THREE.ConeGeometry(0.32, 0.48, 12), bulbGreen);
    bulb.position.set(0, 0.36, -0.06);
    this.body.add(bulb);

    if (sp.id >= 2) {
      const petals = sp.id === 3 ? 6 : 4;
      for (let i = 0; i < petals; i++) {
        const a = (i / petals) * Math.PI * 2;
        const petal = new THREE.Mesh(new THREE.SphereGeometry(0.18, 10, 8), flowerPink);
        petal.scale.set(1.2, 0.35, 0.85);
        petal.position.set(Math.cos(a) * 0.24, 0.58, -0.06 + Math.sin(a) * 0.24);
        petal.rotation.y = -a;
        this.body.add(petal);
      }
    }

    // Head
    this.head.position.set(0, 0.12, 0.42);
    this.body.add(this.head);
    const skull = new THREE.Mesh(new THREE.BoxGeometry(0.46, 0.34, 0.36), skin);
    this.head.add(skull);
    this.addEyes(this.head, 0.18, 0.04, 0.13, 0.052, 0xdc2626);

    for (const [earGrp, sign] of [
      [this.leftEar, -1],
      [this.rightEar, 1],
    ] as const) {
      earGrp.position.set(sign * 0.18, 0.18, -0.05);
      this.head.add(earGrp);
      const ear = new THREE.Mesh(new THREE.ConeGeometry(0.07, 0.15, 8), skin);
      earGrp.add(ear);
    }

    // Four stout legs
    for (const [grp, x, z] of [
      [this.leftArm, -0.26, 0.24],
      [this.rightArm, 0.26, 0.24],
      [this.leftLeg, -0.26, -0.24],
      [this.rightLeg, 0.26, -0.24],
    ] as const) {
      grp.position.set(x, -0.18, z);
      this.body.add(grp);
      const leg = new THREE.Mesh(new THREE.CylinderGeometry(0.095, 0.105, 0.28, 10), skin);
      leg.position.y = -0.12;
      grp.add(leg);
    }
  }

  // ==================== PIDGEY / PIDGEOTTO / PIDGEOT ====================
  private buildPidgeyLine(sp: SpeciesData): void {
    const featherBrown = makeMat(sp.palette.primary, 0.58);
    const cream = makeMat(sp.palette.secondary, 0.55);
    const crestColor = makeMat(sp.palette.accent, 0.48);
    const beakMat = makeMat(0xf59e0b, 0.4);

    this.body.position.set(0, 0.95, 0);

    const torso = new THREE.Mesh(new THREE.SphereGeometry(0.28, 16, 14), featherBrown);
    torso.scale.set(0.95, 0.92, 1.3);
    this.body.add(torso);

    const chest = new THREE.Mesh(new THREE.SphereGeometry(0.24, 14, 12), cream);
    chest.position.set(0, -0.06, 0.1);
    chest.scale.set(0.88, 0.85, 1.0);
    this.body.add(chest);

    // Head + Crest
    this.head.position.set(0, 0.24, 0.26);
    this.body.add(this.head);

    const skull = new THREE.Mesh(new THREE.SphereGeometry(0.2, 14, 12), featherBrown);
    this.head.add(skull);

    const crest = new THREE.Mesh(new THREE.ConeGeometry(0.09, 0.28, 8), crestColor);
    crest.position.set(0, 0.18, -0.06);
    crest.rotation.x = -0.65;
    this.head.add(crest);

    const beak = new THREE.Mesh(new THREE.ConeGeometry(0.065, 0.18, 8), beakMat);
    beak.rotation.x = Math.PI / 2;
    beak.position.set(0, -0.02, 0.22);
    this.head.add(beak);

    this.addEyes(this.head, 0.14, 0.05, 0.1, 0.04, 0x111827);

    // Articulated flapping wings
    for (const [wingGrp, sign] of [
      [this.leftArm, -1],
      [this.rightArm, 1],
    ] as const) {
      wingGrp.position.set(sign * 0.24, 0.08, 0.02);
      this.body.add(wingGrp);
      const wingPrimary = new THREE.Mesh(new THREE.BoxGeometry(0.68, 0.06, 0.34), featherBrown);
      wingPrimary.position.set(sign * 0.34, 0, -0.04);
      wingGrp.add(wingPrimary);
      const wingTip = new THREE.Mesh(new THREE.BoxGeometry(0.32, 0.045, 0.22), cream);
      wingTip.position.set(sign * 0.62, 0, -0.08);
      wingGrp.add(wingTip);
    }

    // Talons
    for (const [legGrp, sign] of [
      [this.leftLeg, -1],
      [this.rightLeg, 1],
    ] as const) {
      legGrp.position.set(sign * 0.1, -0.24, 0);
      this.body.add(legGrp);
      const leg = new THREE.Mesh(new THREE.CylinderGeometry(0.03, 0.03, 0.2, 8), beakMat);
      leg.position.y = -0.1;
      legGrp.add(leg);
    }

    // Tail fan
    const tail = new THREE.Group();
    tail.position.set(0, 0.02, -0.34);
    this.body.add(tail);
    const fan = new THREE.Mesh(new THREE.BoxGeometry(0.32, 0.04, 0.32), featherBrown);
    fan.position.z = -0.16;
    tail.add(fan);
    this.tailSegments.push(tail);
  }

  // ==================== RATTATA / RATICATE ====================
  private buildRattataLine(sp: SpeciesData): void {
    const fur = makeMat(sp.palette.primary, 0.55);
    const cream = makeMat(sp.palette.secondary, 0.55);
    const toothMat = makeMat(0xffffff, 0.2);

    this.body.position.set(0, 0.36, 0);

    const torso = new THREE.Mesh(new THREE.SphereGeometry(0.28, 14, 12), fur);
    torso.scale.set(0.9, 0.85, 1.35);
    this.body.add(torso);

    const belly = new THREE.Mesh(new THREE.SphereGeometry(0.23, 12, 10), cream);
    belly.position.set(0, -0.08, 0.04);
    belly.scale.set(0.85, 0.72, 1.2);
    this.body.add(belly);

    this.head.position.set(0, 0.12, 0.34);
    this.body.add(this.head);

    const skull = new THREE.Mesh(new THREE.SphereGeometry(0.21, 14, 12), fur);
    this.head.add(skull);

    // Iconic prominent incisors
    const teeth = new THREE.Mesh(new THREE.BoxGeometry(0.11, 0.12, 0.05), toothMat);
    teeth.position.set(0, -0.1, 0.2);
    this.head.add(teeth);

    this.addEyes(this.head, 0.17, 0.05, 0.09, 0.042, 0x991b1b);

    // Round ears
    for (const [earGrp, sign] of [
      [this.leftEar, -1],
      [this.rightEar, 1],
    ] as const) {
      earGrp.position.set(sign * 0.16, 0.17, -0.04);
      this.head.add(earGrp);
      const ear = new THREE.Mesh(new THREE.CylinderGeometry(0.1, 0.1, 0.04, 12), fur);
      ear.rotation.x = Math.PI / 2;
      earGrp.add(ear);
    }

    // Four legs
    for (const [grp, x, z] of [
      [this.leftArm, -0.18, 0.2],
      [this.rightArm, 0.18, 0.2],
      [this.leftLeg, -0.18, -0.2],
      [this.rightLeg, 0.18, -0.2],
    ] as const) {
      grp.position.set(x, -0.16, z);
      this.body.add(grp);
      const leg = new THREE.Mesh(new THREE.CapsuleGeometry(0.06, 0.14, 6, 8), cream);
      leg.position.y = -0.1;
      grp.add(leg);
    }

    // Curled rodent tail
    const tail = new THREE.Group();
    tail.position.set(0, 0.04, -0.34);
    this.body.add(tail);
    const curl = new THREE.Mesh(new THREE.TorusGeometry(0.16, 0.038, 8, 16, Math.PI * 1.5), fur);
    curl.rotation.y = Math.PI / 2;
    curl.position.set(0, 0.12, -0.14);
    tail.add(curl);
    this.tailSegments.push(tail);
  }

  // ==================== GENERIC ARCHETYPE BUILDER (151 READY) ====================
  private buildArchetypeGeneric(sp: SpeciesData): void {
    const primary = makeMat(sp.palette.primary, 0.45);
    const secondary = makeMat(sp.palette.secondary, 0.5);
    const accent = makeMat(sp.palette.accent, 0.35, 0.1, sp.palette.emissive ?? 0x000000, 0.45);

    this.body.position.set(0, sp.archetype === 'floating' ? 1.05 : 0.56, 0);

    if (sp.archetype === 'serpentine') {
      const headOrb = new THREE.Mesh(new THREE.SphereGeometry(0.28, 14, 12), primary);
      this.head.position.set(0, 0.28, 0.22);
      this.head.add(headOrb);
      this.addEyes(this.head, 0.24, 0.05, 0.1, 0.045, 0xfef08a);
      this.body.add(this.head);

      let prev: THREE.Object3D = this.body;
      for (let i = 0; i < 4; i++) {
        const seg = new THREE.Group();
        seg.position.set(0, i === 0 ? 0 : -0.02, i === 0 ? 0 : -0.34);
        prev.add(seg);
        const coil = new THREE.Mesh(new THREE.SphereGeometry(0.26 - i * 0.04, 12, 10), i % 2 === 0 ? primary : secondary);
        seg.add(coil);
        this.tailSegments.push(seg);
        prev = seg;
      }
      return;
    }

    const torso = new THREE.Mesh(new THREE.SphereGeometry(0.34, 16, 14), primary);
    torso.scale.set(
      1,
      sp.archetype === 'quadruped' || sp.archetype === 'insect' ? 0.8 : 1.15,
      sp.archetype === 'quadruped' || sp.archetype === 'aquatic' ? 1.3 : 0.95,
    );
    this.body.add(torso);

    const crest = new THREE.Mesh(new THREE.ConeGeometry(0.12, 0.26, 8), accent);
    crest.position.set(0, 0.45, 0);
    this.body.add(crest);

    this.head.position.set(0, sp.archetype === 'quadruped' ? 0.15 : 0.44, sp.archetype === 'quadruped' ? 0.36 : 0.06);
    this.body.add(this.head);
    const skull = new THREE.Mesh(new THREE.SphereGeometry(0.24, 14, 12), primary);
    this.head.add(skull);
    this.addEyes(this.head, 0.2, 0.04, 0.09, 0.046, 0x111827);

    if (sp.archetype === 'avian') {
      for (const [wingGrp, sign] of [
        [this.leftArm, -1],
        [this.rightArm, 1],
      ] as const) {
        wingGrp.position.set(sign * 0.26, 0.1, 0);
        this.body.add(wingGrp);
        const wing = new THREE.Mesh(new THREE.BoxGeometry(0.7, 0.05, 0.3), secondary);
        wing.position.set(sign * 0.35, 0, 0);
        wingGrp.add(wing);
      }
    } else if (sp.archetype !== 'floating') {
      for (const [armGrp, sign] of [
        [this.leftArm, -1],
        [this.rightArm, 1],
      ] as const) {
        armGrp.position.set(sign * 0.28, 0.1, 0.1);
        this.body.add(armGrp);
        const arm = new THREE.Mesh(new THREE.CapsuleGeometry(0.065, 0.18, 6, 8), secondary);
        armGrp.add(arm);
      }
      for (const [legGrp, sign] of [
        [this.leftLeg, -1],
        [this.rightLeg, 1],
      ] as const) {
        legGrp.position.set(sign * 0.18, -0.3, 0);
        this.body.add(legGrp);
        const leg = new THREE.Mesh(new THREE.CapsuleGeometry(0.08, 0.18, 6, 8), primary);
        leg.position.y = -0.1;
        legGrp.add(leg);
      }
    }

    const tail = new THREE.Group();
    tail.position.set(0, -0.1, -0.32);
    this.body.add(tail);
    const tMesh = new THREE.Mesh(new THREE.ConeGeometry(0.1, 0.35, 8), accent);
    tMesh.rotation.x = -Math.PI / 2;
    tMesh.position.z = -0.15;
    tail.add(tMesh);
    this.tailSegments.push(tail);
  }

  // ==================== ANIMATION UPDATE ====================
  public update(dt: number): void {
    this.animTime += dt;
    const t = this.animTime;

    if (this.stateTimer > 0) {
      this.stateTimer -= dt;
      if (this.stateTimer <= 0 && this.animState !== 'faint' && this.animState !== 'evolve') {
        this.animState = 'idle';
      }
    }

    // Reset subtle transforms smoothly
    const k = 1 - Math.exp(-dt * 12);
    let targetBodyY = this.baseBodyY;
    let targetBodyRotX = 0;
    let targetBodyRotZ = 0;
    let targetBodyZ = 0;
    let targetScaleY = 1;

    // Breathing & idle life
    const breath = Math.sin(t * 2.8);
    targetBodyY += breath * 0.035;
    targetScaleY = 1 + breath * 0.025;

    if (this.isFloating) {
      targetBodyY += Math.sin(t * 2.2) * 0.16;
    }

    // Ear micro-twitch
    const earTwitch = Math.sin(t * 5.2) * Math.max(0, Math.sin(t * 0.9)) * 0.16;
    this.leftEar.rotation.x = earTwitch;
    this.rightEar.rotation.x = -earTwitch * 0.7;

    // Tail sway
    for (let i = 0; i < this.tailSegments.length; i++) {
      const seg = this.tailSegments[i]!;
      seg.rotation.y = Math.sin(t * 4.2 - i * 0.75) * (0.24 + i * 0.08);
    }

    // Flame flicker (Charmander / Charmeleon / Charizard)
    if (this.flameNode && this.flameOuter && this.flameInner) {
      const flicker = 0.88 + Math.sin(t * 24) * 0.14 + Math.cos(t * 37) * 0.08;
      this.flameOuter.scale.set(1 / Math.sqrt(flicker), flicker, 1 / Math.sqrt(flicker));
      this.flameInner.scale.set(1, flicker * 1.08, 1);
      this.flameNode.rotation.z = Math.sin(t * 14) * 0.14;
      if (this.flameLight) {
        this.flameLight.intensity = 1.6 * flicker;
      }
    }

    // Avian continuous wing flap
    if (this.isAvian && this.animState !== 'faint') {
      const flapFreq = this.animState === 'lunge' || this.animState === 'run' ? 16 : 9.5;
      const flapAmp = this.speciesId === 6 ? 0.35 : 0.62;
      const flap = Math.sin(t * flapFreq) * flapAmp;
      this.leftArm.rotation.z = flap;
      this.rightArm.rotation.z = -flap;
      targetBodyY += Math.cos(t * flapFreq) * 0.08;
    }

    // State-specific overrides
    switch (this.animState) {
      case 'idle': {
        this.head.rotation.z = THREE.MathUtils.lerp(
          this.head.rotation.z,
          Math.sin(t * 1.4) * (this.speciesId === 25 ? 0.16 : 0.06),
          k,
        );
        this.head.rotation.x = THREE.MathUtils.lerp(this.head.rotation.x, 0, k);
        if (!this.isAvian) {
          this.leftArm.rotation.x = THREE.MathUtils.lerp(this.leftArm.rotation.x, 0, k);
          this.rightArm.rotation.x = THREE.MathUtils.lerp(this.rightArm.rotation.x, 0, k);
        }
        this.leftLeg.rotation.x = THREE.MathUtils.lerp(this.leftLeg.rotation.x, 0, k);
        this.rightLeg.rotation.x = THREE.MathUtils.lerp(this.rightLeg.rotation.x, 0, k);
        break;
      }
      case 'run': {
        const stride = Math.sin(t * 13);
        targetBodyY += Math.abs(stride) * 0.09;
        targetBodyRotX = 0.14;
        if (!this.isAvian) {
          this.leftArm.rotation.x = stride * 0.72;
          this.rightArm.rotation.x = -stride * 0.72;
        }
        this.leftLeg.rotation.x = -stride * 0.82;
        this.rightLeg.rotation.x = stride * 0.82;
        this.head.rotation.z = THREE.MathUtils.lerp(this.head.rotation.z, 0, k);
        break;
      }
      case 'throw': {
        targetBodyRotX = 0.22;
        this.rightArm.rotation.x = -2.1;
        this.leftArm.rotation.x = 0.4;
        break;
      }
      case 'windup': {
        // Crouch & charge anticipation
        targetBodyY -= 0.18;
        targetScaleY = 0.84;
        targetBodyRotX = 0.26;
        targetBodyZ = -0.25;
        break;
      }
      case 'lunge': {
        // Forward dash impact
        targetBodyZ = 0.85;
        targetBodyRotX = 0.32;
        targetScaleY = 1.08;
        break;
      }
      case 'hit': {
        // Recoil backward
        targetBodyZ = -0.45;
        targetBodyRotX = -0.42;
        targetBodyRotZ = Math.sin(t * 50) * 0.16;
        break;
      }
      case 'faint': {
        targetBodyY = 0.18;
        targetBodyRotX = -Math.PI * 0.46;
        break;
      }
      case 'celebrate': {
        targetBodyY += Math.abs(Math.sin(t * 9)) * 0.34;
        this.head.rotation.z = Math.sin(t * 9) * 0.18;
        break;
      }
      case 'evolve': {
        targetBodyY += Math.sin(t * 12) * 0.12 + 0.18;
        this.body.rotation.y += dt * 4.5;
        break;
      }
    }

    this.body.position.y = THREE.MathUtils.lerp(this.body.position.y, targetBodyY, k);
    this.body.position.z = THREE.MathUtils.lerp(this.body.position.z, targetBodyZ, k);
    this.body.rotation.x = THREE.MathUtils.lerp(this.body.rotation.x, targetBodyRotX, k);
    this.body.rotation.z = THREE.MathUtils.lerp(this.body.rotation.z, targetBodyRotZ, k);
    if (this.animState !== 'evolve') {
      this.body.rotation.y = THREE.MathUtils.lerp(this.body.rotation.y, 0, k);
    }
    this.body.scale.y = THREE.MathUtils.lerp(this.body.scale.y, targetScaleY, k);

    // Hit flash & evolution white-light override
    if (this.hitFlashTimer > 0) {
      this.hitFlashTimer = Math.max(0, this.hitFlashTimer - dt);
    }
    const whiteFlash = this.hitFlashTimer > 0 ? 1 : this.evolveGlow;
    for (const item of this.flashMaterials) {
      if (whiteFlash > 0.01) {
        item.mat.emissive.setHex(0xffffff);
        item.mat.emissiveIntensity = Math.max(item.origIntensity, whiteFlash * 2.8);
      } else {
        item.mat.emissive.copy(item.origEmissive);
        item.mat.emissiveIntensity = item.origIntensity;
      }
    }
  }
}
