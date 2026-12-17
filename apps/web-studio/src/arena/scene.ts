import * as T from 'three';
import { disposeGroup } from '@heph/three-bridge';
import type { Studio } from '../studio';
import type { Actor, Battle } from './battle';
import { actor } from './actors';
import { storm } from './storm';

const V = T.Vector3;
export function battlefield(studio: Studio, signal: AbortSignal) {
  const renderer = studio.bridge.renderer;
  const scene = new T.Scene(),
    world = new T.Group(),
    camera = new T.PerspectiveCamera(39, 1, 0.08, 160);
  scene.add(world);
  const weather = storm(scene);
  const ambient = new T.HemisphereLight(0xdbeeff, 0x77748a, 1.75);
  const key = new T.DirectionalLight(0xffedd6, 2.45);
  key.position.set(-6, 8, 5);
  const rim = new T.DirectionalLight(0xbadfff, 3.6);
  rim.position.set(2, 3, -6);
  scene.add(ambient, key, rim);
  const start = [new V(-2.2, 0, 2.1), new V(-1.65, 0, -3.7), new V(2.8, 0, -3.45)] as const;
  const actors = ([0, 1, 2] as const).map((id) => {
    const a = actor(id);
    world.add(a.root);
    a.root.scale.setScalar(id === 2 ? 1.08 : id === 0 ? 0.81 : 1);
    const shadow = new T.Mesh(
      new T.CircleGeometry(1, 32),
      new T.MeshBasicMaterial({ color: 0x071024, transparent: true, opacity: 0.39, depthWrite: false }),
    );
    shadow.rotation.x = -Math.PI / 2;
    shadow.position.y = 0.014;
    shadow.scale.set(id === 1 ? 1.95 : 0.78, 1.16, 1);
    a.root.add(shadow);
    return a;
  });
  const presets = ['elemental_fox', 'rust_spider', 'patrol_hound'];
  void studio
    .forgePresets(signal)
    .then(async () => {
      // The daemon bounds concurrent Forge jobs and returns 429 when busy.
      for (const [i, name] of presets.entries()) {
        if (signal.aborted) return;
        await actors[i]!.build(studio, name, signal).catch((e) => {
          if (!signal.aborted) studio.addLog('warn', 'arena', name + ' · ' + String(e));
        });
      }
    })
    .catch(() => {
      if (!signal.aborted) studio.addLog('info', 'arena', 'Forge offline · using articulated models');
    });

  const fx = new T.Group();
  world.add(fx);
  const glow = new T.MeshBasicMaterial({ transparent: true, blending: T.AdditiveBlending, depthWrite: false });
  const light = new T.PointLight(0xffffff, 0, 6);
  fx.add(light);
  const halo = glow.clone();
  const rings = Array.from({ length: 5 }, (_, i) => {
    const r = new T.Mesh(new T.TorusGeometry(1, 0.014 + i * 0.004, 8, 96), glow);
    r.add(new T.Mesh(new T.TorusGeometry(1, 0.072, 8, 96), halo));
    fx.add(r);
    return r;
  });
  const beam = new T.Mesh(new T.CylinderGeometry(0.13, 0.19, 1, 16), glow);
  beam.add(new T.Mesh(new T.CylinderGeometry(0.24, 0.31, 1, 16), halo));
  const core = new T.Mesh(
    new T.CylinderGeometry(0.055, 0.09, 1, 12),
    new T.MeshBasicMaterial({ color: 0xf2ffff }),
  );
  fx.add(beam, core);
  const sparks = new T.InstancedMesh(new T.OctahedronGeometry(0.045), glow, 180);
  sparks.frustumCulled = false;
  fx.add(sparks);
  const dummy = new T.Object3D();
  const ray = new T.Raycaster();
  function project(id: Actor) {
    const p = actors[id]!.root.position.clone();
    p.y = [2, 2.15, 2.74][id]!;
    p.project(camera);
    return { x: (1 + p.x) * 50, y: (1 - p.y) * 50 };
  }
  function pick(x: number, y: number) {
    ray.setFromCamera(new T.Vector2(x * 2 - 1, 1 - 2 * y), camera);
    const hits = ray.intersectObjects(
      actors
        .slice(1)
        .filter((a) => a.root.visible)
        .map((a) => a.body),
    );
    for (const hit of hits) {
      let node: T.Object3D | null = hit.object;
      while (node && node.visible) {
        if (node === actors[1]!.root) return 1;
        if (node === actors[2]!.root) return 2;
        node = node.parent;
      }
    }
  }
  function render(t: number, b: Battle) {
    const m = b.move,
      p = m ? m.elapsed / m.duration : 0;
    const pulse = Math.sin(Math.PI * p),
      hit = Math.max(0, 1 - Math.abs(p - 0.56) * 10);
    const psychic = b.form === 3 && m?.kind === 1;
    const dash =
      m && (m.from || (m.kind !== 2 && m.kind !== 'shift' && [0, 2, 7].includes(b.form))) ? Math.pow(pulse, 4) : 0;
    const focus = start[m?.to ?? b.target];
    actors.forEach((a, i) => {
      const id = i as Actor;
      const run = m?.from === i ? dash : 0;
      a.root.position.copy(start[id]).lerp(focus, run * 0.74);
      const dest = start[i ? 0 : b.target];
      a.root.lookAt(dest.x, 0, dest.z);
      a.root.visible = !!b.hp[i] || (m?.to === i && p < 0.82);
      a.animate(t, run, m?.from === i ? pulse : 0, m?.to === i ? hit : 0, b.form, b.element[2]);
    });
    const tint = psychic ? pulse : 0;
    ambient.color.set(0xdbeeff).lerp(new T.Color(0x5533d1), tint);
    rim.intensity = 3.6 - tint * 3;
    key.intensity = 2.45 - tint * 2.3;
    scene.fog!.color.set(0x95a9bb).lerp(new T.Color(0x261055), tint);
    fx.visible = !!m;
    if (m) {
      const at = focus.clone();
      at.y = 1;
      const source = actors[0]!.mouth.getWorldPosition(new V());
      const stream = m.kind === 1 && [1, 4, 6].includes(b.form);
      const color = m.from ? '#ff7328' : psychic ? '#dc55ff' : b.element[2];
      glow.color.set(color).multiplyScalar(2);
      glow.opacity = Math.min(1, pulse * 1.55);
      halo.color.copy(glow.color);
      halo.opacity = 0.14 * glow.opacity;
      light.position.copy(at);
      light.color.set(color);
      light.intensity = 55 * pulse;
      for (const mesh of [beam, core]) {
        mesh.visible = stream && p > 0.12 && p < 0.84;
        const delta = at
          .clone()
          .sub(source)
          .multiplyScalar(Math.min(1, Math.max(0, (p - 0.12) * 4)));
        mesh.position.copy(source).addScaledVector(delta, 0.5);
        mesh.scale.set(1 + 0.4 * Math.sin(t * 71), delta.length(), 1);
        mesh.quaternion.setFromUnitVectors(new V(0, 1, 0), delta.normalize());
      }
      rings.forEach((r, i) => {
        r.visible = !m.from || hit > 0;
        r.position.copy(at);
        if (stream || m.kind === 0) {
          const q = Math.min(1, Math.max(0, p * 2.3 - i * 0.12));
          r.position.lerpVectors(source, at, q);
          r.lookAt(at.clone().add(at.clone().sub(source)));
          r.scale.setScalar((0.16 + q * 0.53) * pulse);
        } else {
          r.rotation.set(psychic ? t * 6 + i : 1.5 + Math.sin(t * 4 + i) * 0.27, psychic ? i * 1.04 : 0, t * 3);
          r.position.y += Math.sin(t * 6 + i) * 0.54;
          r.scale.setScalar((psychic ? 1.45 + i * 0.24 : 1 + i * 0.16) * pulse);
        }
      });
      for (let i = 0; i < sparks.count; i++) {
        const a = i * 2.4 + t * 3,
          q = (p * 2 + i * 0.618) % 1,
          r = q * pulse * 2.3;
        dummy.position.copy(at);
        const fire = b.form === 2 && m.kind === 1;
        if (fire) dummy.position.lerp(source, q).addScaledVector(new V(0, 1, 0), q * 1.75);
        if (stream && i % 2) dummy.position.lerp(source, q);
        const size = stream && i % 2 ? 0.09 : r;
        dummy.position.add(
          new V(Math.cos(a) * size, Math.sin(i * 15) * size + q * (1 - q) * size, Math.sin(a) * size),
        );
        dummy.scale.set(1, 1 + q * 3, 1).multiplyScalar((1 - q) * (fire ? 3 : psychic ? 2 : 1));
        dummy.rotation.z = a;
        dummy.updateMatrix();
        sparks.setMatrixAt(i, dummy.matrix);
      }
      sparks.instanceMatrix.needsUpdate = true;
    }
    camera.aspect = renderer.domElement.clientWidth / Math.max(1, renderer.domElement.clientHeight);
    camera.fov = 42;
    camera.updateProjectionMatrix();
    const pull = Math.max(0, 1.37 / camera.aspect - 1) * 7;
    camera.position.set(
      0.6 + 0.12 * Math.sin(t * 0.48) + pulse * pulse * (dash ? 4 : 1.6),
      3.05 + pull * 0.48 + 0.08 * Math.sin(t * 0.61) + hit * 0.1 * Math.sin(91 * t),
      9.6 + pull - pulse * pulse * 3,
    );
    const aim = new V(0, 1, -0.65).lerp(focus, 0.53 * pulse * pulse);
    aim.y = 1.2 + hit * 0.08 * Math.cos(77 * t);
    camera.lookAt(aim);
    weather.update(t);
    renderer.render(scene, camera);
  }
  return {
    render,
    project,
    pick,
    dispose() {
      weather.ground.dispose();
      weather.ground.geometry.dispose();
      weather.ground.removeFromParent();
      scene.traverse((o) => {
        if (o instanceof T.InstancedMesh) o.dispose();
      });
      disposeGroup(scene);
    },
  };
}
