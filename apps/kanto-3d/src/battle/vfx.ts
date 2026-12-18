import * as THREE from 'three';
import type { MoveVfxKey } from '../data/adapter';

interface ActiveVfx {
  age: number;
  duration: number;
  update: (dt: number, progress: number) => void;
  cleanup: () => void;
}

export class BattleVfxManager {
  public readonly group = new THREE.Group();
  private readonly effects: ActiveVfx[] = [];
  public onScreenTint?: (colorCss: string | null) => void;

  constructor(scene: THREE.Scene) {
    scene.add(this.group);
  }

  public clear(): void {
    for (const fx of this.effects) {
      fx.cleanup();
    }
    this.effects.length = 0;
    this.onScreenTint?.(null);
  }

  public update(dt: number): void {
    for (let i = this.effects.length - 1; i >= 0; i--) {
      const fx = this.effects[i]!;
      fx.age += dt;
      const p = Math.min(1, fx.age / fx.duration);
      fx.update(dt, p);
      if (fx.age >= fx.duration) {
        fx.cleanup();
        this.effects.splice(i, 1);
      }
    }
  }

  public spawnShockwave(center: THREE.Vector3, colorHex: number, maxScale = 3.2): void {
    const mat = new THREE.MeshBasicMaterial({
      color: colorHex,
      transparent: true,
      opacity: 0.92,
      side: THREE.DoubleSide,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const ring = new THREE.Mesh(new THREE.TorusGeometry(0.65, 0.08, 10, 28), mat);
    ring.position.copy(center);
    ring.position.y = Math.max(0.25, center.y);
    ring.rotation.x = Math.PI / 2;
    this.group.add(ring);

    this.effects.push({
      age: 0,
      duration: 0.42,
      update: (_dt, p) => {
        const s = 0.5 + p * maxScale;
        ring.scale.set(s, s, s);
        mat.opacity = (1 - p) * 0.92;
      },
      cleanup: () => {
        this.group.remove(ring);
        ring.geometry.dispose();
        mat.dispose();
      },
    });
  }

  public spawnDirectionalBurst(
    origin: THREE.Vector3,
    direction: THREE.Vector3,
    colorHex: number,
    count = 28,
  ): void {
    const positions = new Float32Array(count * 3);
    const velocities: THREE.Vector3[] = [];
    const dir = direction.clone().normalize();

    for (let i = 0; i < count; i++) {
      positions[i * 3] = origin.x;
      positions[i * 3 + 1] = origin.y;
      positions[i * 3 + 2] = origin.z;
      const vel = dir
        .clone()
        .multiplyScalar(3.5 + Math.random() * 6.5)
        .add(
          new THREE.Vector3(
            (Math.random() - 0.5) * 6.0,
            1.5 + Math.random() * 5.0,
            (Math.random() - 0.5) * 6.0,
          ),
        );
      velocities.push(vel);
    }

    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.BufferAttribute(positions, 3));
    const mat = new THREE.PointsMaterial({
      color: colorHex,
      size: 0.34,
      transparent: true,
      opacity: 1,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const pts = new THREE.Points(geo, mat);
    this.group.add(pts);

    this.effects.push({
      age: 0,
      duration: 0.55,
      update: (dt, p) => {
        for (let i = 0; i < count; i++) {
          const v = velocities[i]!;
          v.y -= 9.8 * dt;
          positions[i * 3]! += v.x * dt;
          positions[i * 3 + 1]! += v.y * dt;
          positions[i * 3 + 2]! += v.z * dt;
        }
        (geo.attributes['position'] as THREE.BufferAttribute).needsUpdate = true;
        mat.opacity = 1 - p;
      },
      cleanup: () => {
        this.group.remove(pts);
        geo.dispose();
        mat.dispose();
      },
    });
  }

  public spawnMoveVfx(vfx: MoveVfxKey, from: THREE.Vector3, to: THREE.Vector3): void {
    switch (vfx) {
      case 'thunderbolt':
      case 'thunder_shock':
        this.spawnThunderbolt(to);
        break;
      case 'flamethrower':
      case 'fire_blast':
      case 'ember':
        this.spawnFlameStream(from, to, vfx === 'fire_blast');
        break;
      case 'hydro_pump':
      case 'water_gun':
        this.spawnHydroPump(from, to);
        break;
      case 'vine_whip':
        this.spawnVineWhip(from, to);
        break;
      case 'razor_leaf':
        this.spawnRazorLeaf(from, to);
        break;
      case 'psychic':
        this.spawnPsychic(to);
        break;
      case 'gust':
        this.spawnGustTornado(from, to);
        break;
      case 'hyper_fang':
        this.spawnHyperFang(to);
        break;
      case 'quick_attack':
      case 'tackle':
      default:
        this.spawnShockwave(to, 0xf8fafc, 2.6);
        this.spawnDirectionalBurst(to, to.clone().sub(from), 0xe2e8f0, 24);
        break;
    }
  }

  // ==================== 十万伏特 (THUNDERBOLT) ====================
  private spawnThunderbolt(target: THREE.Vector3): void {
    const bolts: THREE.Line[] = [];
    const light = new THREE.PointLight(0xfef08a, 8, 18);
    light.position.set(target.x, target.y + 3.2, target.z);
    this.group.add(light);

    const buildJaggedBolt = (offsetX: number, offsetZ: number, color: number): THREE.Line => {
      const pts: THREE.Vector3[] = [];
      const segments = 11;
      for (let i = 0; i <= segments; i++) {
        const frac = i / segments;
        const jitter = i === 0 || i === segments ? 0 : 0.72;
        pts.push(
          new THREE.Vector3(
            target.x + offsetX + (Math.random() - 0.5) * jitter,
            target.y + (1 - frac) * 10.5,
            target.z + offsetZ + (Math.random() - 0.5) * jitter,
          ),
        );
      }
      const geo = new THREE.BufferGeometry().setFromPoints(pts);
      const mat = new THREE.LineBasicMaterial({ color, transparent: true, opacity: 1 });
      const line = new THREE.Line(geo, mat);
      this.group.add(line);
      return line;
    };

    bolts.push(buildJaggedBolt(0, 0, 0xfef08a));
    bolts.push(buildJaggedBolt(0.35, -0.25, 0x38bdf8));
    bolts.push(buildJaggedBolt(-0.35, 0.25, 0xfacc15));

    // Core luminous column
    const colMat = new THREE.MeshBasicMaterial({
      color: 0xfef08a,
      transparent: true,
      opacity: 0.75,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const col = new THREE.Mesh(new THREE.CylinderGeometry(0.18, 0.35, 10.5, 10), colMat);
    col.position.set(target.x, target.y + 5.2, target.z);
    this.group.add(col);

    this.spawnShockwave(target, 0xfacc15, 3.8);
    this.spawnDirectionalBurst(target, new THREE.Vector3(0, 1, 0), 0xfef08a, 34);
    this.onScreenTint?.('rgba(250, 204, 21, 0.18)');

    this.effects.push({
      age: 0,
      duration: 0.62,
      update: (_dt, p) => {
        const flicker = Math.sin(p * 42) > -0.2 ? 1 : 0.3;
        light.intensity = (1 - p) * 9 * flicker;
        colMat.opacity = (1 - p) * 0.78 * flicker;
        col.scale.x = 1 + Math.sin(p * 30) * 0.25;
        col.scale.z = col.scale.x;
        if (p > 0.35) this.onScreenTint?.(null);
      },
      cleanup: () => {
        this.group.remove(light);
        this.group.remove(col);
        col.geometry.dispose();
        colMat.dispose();
        for (const b of bolts) {
          this.group.remove(b);
          b.geometry.dispose();
          (b.material as THREE.Material).dispose();
        }
        this.onScreenTint?.(null);
      },
    });
  }

  // ==================== 喷射火焰 / 大字爆炎 (FLAMETHROWER / FIRE BLAST) ====================
  private spawnFlameStream(from: THREE.Vector3, to: THREE.Vector3, isFireBlast: boolean): void {
    const orbs: Array<{ mesh: THREE.Mesh; offset: number; wobble: number }> = [];
    const count = isFireBlast ? 20 : 14;
    const matA = new THREE.MeshBasicMaterial({
      color: 0xff5500,
      transparent: true,
      opacity: 0.92,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const matB = new THREE.MeshBasicMaterial({
      color: 0xfef08a,
      transparent: true,
      opacity: 0.95,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });

    for (let i = 0; i < count; i++) {
      const m = new THREE.Mesh(
        new THREE.SphereGeometry(isFireBlast ? 0.38 : 0.28, 10, 8),
        i % 3 === 0 ? matB : matA,
      );
      m.position.copy(from);
      this.group.add(m);
      orbs.push({ mesh: m, offset: i / count, wobble: Math.random() * Math.PI * 2 });
    }

    const fireLight = new THREE.PointLight(0xff6b00, 6.5, 15);
    fireLight.position.copy(from);
    this.group.add(fireLight);

    this.effects.push({
      age: 0,
      duration: 0.72,
      update: (_dt, p) => {
        for (const o of orbs) {
          const localP = THREE.MathUtils.clamp((p * 1.45 - o.offset * 0.45), 0, 1);
          o.mesh.position.lerpVectors(from, to, localP);
          o.mesh.position.y += Math.sin(localP * Math.PI * 2 + o.wobble) * 0.32;
          o.mesh.position.x += Math.cos(localP * Math.PI * 3 + o.wobble) * 0.24;
          const sc = (0.45 + localP * (isFireBlast ? 1.5 : 1.05)) * (1 - p * 0.35);
          o.mesh.scale.setScalar(sc);
        }
        fireLight.position.lerpVectors(from, to, p);
        fireLight.intensity = (1 - p) * 7.5;
        if (p > 0.65 && orbs.length > 0 && isFireBlast) {
          matA.opacity = (1 - p) * 2.5;
        }
      },
      cleanup: () => {
        this.group.remove(fireLight);
        for (const o of orbs) {
          this.group.remove(o.mesh);
          o.mesh.geometry.dispose();
        }
        matA.dispose();
        matB.dispose();
      },
    });
  }

  // ==================== 高压水炮 (HYDRO PUMP — Dual Helical Water Beams) ====================
  private spawnHydroPump(from: THREE.Vector3, to: THREE.Vector3): void {
    const droplets: Array<{ mesh: THREE.Mesh; phase: number; strand: number }> = [];
    const mat = new THREE.MeshBasicMaterial({
      color: 0x38bdf8,
      transparent: true,
      opacity: 0.9,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const dir = to.clone().sub(from);
    const len = dir.length();
    const forward = dir.clone().normalize();
    const side = new THREE.Vector3(-forward.z, 0, forward.x).normalize();
    const up = new THREE.Vector3(0, 1, 0);

    for (let i = 0; i < 24; i++) {
      const m = new THREE.Mesh(new THREE.SphereGeometry(0.24, 10, 8), mat);
      this.group.add(m);
      droplets.push({ mesh: m, phase: i / 24, strand: i % 2 === 0 ? 1 : -1 });
    }

    this.effects.push({
      age: 0,
      duration: 0.68,
      update: (_dt, p) => {
        for (const d of droplets) {
          const lp = THREE.MathUtils.clamp(p * 1.4 - d.phase * 0.4, 0, 1);
          const angle = lp * Math.PI * 5 + (d.strand > 0 ? 0 : Math.PI);
          const radius = 0.28 * Math.sin(lp * Math.PI);
          d.mesh.position
            .copy(from)
            .addScaledVector(forward, lp * len)
            .addScaledVector(side, Math.cos(angle) * radius)
            .addScaledVector(up, Math.sin(angle) * radius);
          d.mesh.scale.setScalar(0.65 + lp * 0.95);
        }
        mat.opacity = 1 - p * 0.7;
      },
      cleanup: () => {
        for (const d of droplets) {
          this.group.remove(d.mesh);
          d.mesh.geometry.dispose();
        }
        mat.dispose();
      },
    });
  }

  // ==================== 藤鞭 (VINE WHIP) ====================
  private spawnVineWhip(from: THREE.Vector3, to: THREE.Vector3): void {
    const mid = from.clone().lerp(to, 0.5).add(new THREE.Vector3(0.9, 1.5, 0));
    const curve = new THREE.QuadraticBezierCurve3(from, mid, to);
    const geo = new THREE.TubeGeometry(curve, 20, 0.1, 8, false);
    const mat = new THREE.MeshStandardMaterial({
      color: 0x22c55e,
      emissive: 0x16a34a,
      emissiveIntensity: 0.9,
      roughness: 0.35,
    });
    const vine = new THREE.Mesh(geo, mat);
    this.group.add(vine);

    this.effects.push({
      age: 0,
      duration: 0.45,
      update: (_dt, p) => {
        vine.scale.set(1, 1 + Math.sin(p * Math.PI) * 0.35, 1);
        mat.opacity = 1 - p;
      },
      cleanup: () => {
        this.group.remove(vine);
        geo.dispose();
        mat.dispose();
      },
    });
  }

  // ==================== 飞叶快刀 (RAZOR LEAF) ====================
  private spawnRazorLeaf(from: THREE.Vector3, to: THREE.Vector3): void {
    const leaves: Array<{ mesh: THREE.Mesh; offset: THREE.Vector3; delay: number }> = [];
    const mat = new THREE.MeshBasicMaterial({
      color: 0x4ade80,
      side: THREE.DoubleSide,
      blending: THREE.AdditiveBlending,
      transparent: true,
      opacity: 0.95,
    });
    for (let i = 0; i < 12; i++) {
      const m = new THREE.Mesh(new THREE.BoxGeometry(0.42, 0.04, 0.18), mat);
      this.group.add(m);
      leaves.push({
        mesh: m,
        offset: new THREE.Vector3(
          (Math.random() - 0.5) * 1.4,
          (Math.random() - 0.3) * 1.1,
          (Math.random() - 0.5) * 1.0,
        ),
        delay: i * 0.03,
      });
    }

    this.effects.push({
      age: 0,
      duration: 0.62,
      update: (dt, p) => {
        for (const l of leaves) {
          const lp = THREE.MathUtils.clamp((p - l.delay) / (1 - l.delay), 0, 1);
          l.mesh.position.lerpVectors(from, to, lp).addScaledVector(l.offset, Math.sin(lp * Math.PI));
          l.mesh.rotation.y += dt * 26;
          l.mesh.rotation.z += dt * 14;
        }
        mat.opacity = 1 - p * 0.55;
      },
      cleanup: () => {
        for (const l of leaves) {
          this.group.remove(l.mesh);
          l.mesh.geometry.dispose();
        }
        mat.dispose();
      },
    });
  }

  // ==================== 精神强念 (PSYCHIC — Screen Purple Tint + Orbiting Rings) ====================
  private spawnPsychic(target: THREE.Vector3): void {
    const rings: THREE.Mesh[] = [];
    const mat = new THREE.MeshBasicMaterial({
      color: 0xe879f9,
      transparent: true,
      opacity: 0.9,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    for (let i = 0; i < 4; i++) {
      const r = new THREE.Mesh(new THREE.TorusGeometry(1.1 + i * 0.32, 0.055, 8, 32), mat);
      r.position.copy(target);
      r.position.y += 0.6;
      r.rotation.set(i * 0.6, i * 0.9, 0);
      this.group.add(r);
      rings.push(r);
    }
    this.onScreenTint?.('rgba(168, 85, 247, 0.28)');

    this.effects.push({
      age: 0,
      duration: 0.78,
      update: (dt, p) => {
        for (let i = 0; i < rings.length; i++) {
          const r = rings[i]!;
          r.rotation.x += dt * (4.5 + i);
          r.rotation.y += dt * (3.5 - i * 0.4);
          const s = 1.25 - p * 0.55 + Math.sin(p * 18) * 0.08;
          r.scale.setScalar(s);
        }
        mat.opacity = (1 - p) * 0.95;
      },
      cleanup: () => {
        for (const r of rings) {
          this.group.remove(r);
          r.geometry.dispose();
        }
        mat.dispose();
        this.onScreenTint?.(null);
      },
    });
  }

  // ==================== 烈暴风 (GUST — Cyan-White Tornado) ====================
  private spawnGustTornado(from: THREE.Vector3, to: THREE.Vector3): void {
    const grp = new THREE.Group();
    grp.position.copy(from);
    const mat = new THREE.MeshBasicMaterial({
      color: 0xbae6fd,
      transparent: true,
      opacity: 0.72,
      wireframe: true,
      blending: THREE.AdditiveBlending,
    });
    const cone = new THREE.Mesh(new THREE.CylinderGeometry(1.25, 0.28, 3.6, 14, 6, true), mat);
    cone.position.y = 1.8;
    grp.add(cone);
    this.group.add(grp);

    this.effects.push({
      age: 0,
      duration: 0.65,
      update: (dt, p) => {
        grp.position.lerpVectors(from, to, p);
        grp.rotation.y += dt * 16;
        mat.opacity = (1 - p) * 0.85;
      },
      cleanup: () => {
        this.group.remove(grp);
        cone.geometry.dispose();
        mat.dispose();
      },
    });
  }

  // ==================== 必杀门牙 (HYPER FANG — Giant Glowing Chomp) ====================
  private spawnHyperFang(target: THREE.Vector3): void {
    const mat = new THREE.MeshBasicMaterial({
      color: 0xffffff,
      transparent: true,
      opacity: 0.95,
    });
    const upper = new THREE.Group();
    const lower = new THREE.Group();
    for (const x of [-0.45, 0, 0.45]) {
      const t1 = new THREE.Mesh(new THREE.ConeGeometry(0.18, 0.72, 6), mat);
      t1.rotation.x = Math.PI;
      t1.position.set(x, 0, 0);
      upper.add(t1);

      const t2 = new THREE.Mesh(new THREE.ConeGeometry(0.18, 0.72, 6), mat);
      t2.position.set(x, 0, 0);
      lower.add(t2);
    }
    upper.position.set(target.x, target.y + 1.5, target.z);
    lower.position.set(target.x, target.y - 0.1, target.z);
    this.group.add(upper, lower);

    this.effects.push({
      age: 0,
      duration: 0.42,
      update: (_dt, p) => {
        const chomp = Math.min(1, p * 2.4);
        upper.position.y = THREE.MathUtils.lerp(target.y + 1.65, target.y + 0.85, chomp);
        lower.position.y = THREE.MathUtils.lerp(target.y - 0.1, target.y + 0.65, chomp);
        mat.opacity = 1 - Math.max(0, (p - 0.5) * 2);
      },
      cleanup: () => {
        this.group.remove(upper, lower);
        mat.dispose();
      },
    });
  }

  // ==================== EVOLUTION SPIRAL LIGHT PARTICLES ====================
  public spawnEvolutionSpiral(center: THREE.Vector3, duration = 2.6): void {
    const count = 90;
    const positions = new Float32Array(count * 3);
    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.BufferAttribute(positions, 3));
    const mat = new THREE.PointsMaterial({
      color: 0xffffff,
      size: 0.34,
      transparent: true,
      opacity: 0.95,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    });
    const pts = new THREE.Points(geo, mat);
    this.group.add(pts);

    this.effects.push({
      age: 0,
      duration,
      update: (_dt, p) => {
        for (let i = 0; i < count; i++) {
          const frac = ((p * 2.2 + i / count) % 1);
          const angle = frac * Math.PI * 8 + i;
          const radius = (1 - frac * 0.65) * 2.2;
          positions[i * 3] = center.x + Math.cos(angle) * radius;
          positions[i * 3 + 1] = center.y + frac * 4.2;
          positions[i * 3 + 2] = center.z + Math.sin(angle) * radius;
        }
        (geo.attributes['position'] as THREE.BufferAttribute).needsUpdate = true;
        mat.opacity = p < 0.8 ? 0.95 : (1 - p) * 4.75;
      },
      cleanup: () => {
        this.group.remove(pts);
        geo.dispose();
        mat.dispose();
      },
    });
  }

  // ==================== 3D POKÉ BALL MESH HELPER ====================
  public createPokeBallMesh(): THREE.Group {
    const ball = new THREE.Group();
    const top = new THREE.Mesh(
      new THREE.SphereGeometry(0.24, 16, 12, 0, Math.PI * 2, 0, Math.PI / 2),
      new THREE.MeshStandardMaterial({ color: 0xef4444, roughness: 0.25, metalness: 0.2 }),
    );
    const bot = new THREE.Mesh(
      new THREE.SphereGeometry(0.24, 16, 12, 0, Math.PI * 2, Math.PI / 2, Math.PI / 2),
      new THREE.MeshStandardMaterial({ color: 0xf8fafc, roughness: 0.25, metalness: 0.15 }),
    );
    const belt = new THREE.Mesh(
      new THREE.TorusGeometry(0.235, 0.028, 8, 24),
      new THREE.MeshStandardMaterial({ color: 0x111827, roughness: 0.4, metalness: 0.5 }),
    );
    belt.rotation.x = Math.PI / 2;
    const btn = new THREE.Mesh(
      new THREE.SphereGeometry(0.068, 12, 10),
      new THREE.MeshStandardMaterial({
        color: 0xffffff,
        emissive: 0x38bdf8,
        emissiveIntensity: 1.6,
      }),
    );
    btn.position.z = 0.22;
    ball.add(top, bot, belt, btn);
    return ball;
  }
}
