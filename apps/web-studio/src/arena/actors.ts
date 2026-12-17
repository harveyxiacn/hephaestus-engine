import * as T from 'three';
import { RoundedBoxGeometry } from 'three/examples/jsm/geometries/RoundedBoxGeometry.js';
import { loadGlbFromArrayBuffer } from '@heph/three-bridge';
import type { Studio } from '../studio';
import type { Actor } from './battle';
export function actor(id: Actor) {
  const root = new T.Group(),
    body = new T.Group(),
    rig = new T.Group();
  root.add(body);
  body.add(rig);
  const spider = id === 1,
    fox = id === 0;
  const paint = (color: number, metalness = 0.42) =>
    new T.MeshStandardMaterial({ color, metalness, roughness: fox ? 0.79 : 0.32 });
  const coat = paint(fox ? 0xb05d2a : spider ? 0xe67424 : 0xa9bbca, fox ? 0 : 0.54);
  const dark = paint(fox ? 0x36212a : 0x19212d),
    trim = paint(fox ? 0xffedce : 0x63788a);
  const eye = new T.MeshBasicMaterial({ color: 0xff7628 });
  const box = new RoundedBoxGeometry(1, 1, 1, 2, 0.16),
    ball = new T.SphereGeometry(0.5, 20, 14),
    tip = new T.ConeGeometry(0.5, 1, 7);

  function part(
    parent: T.Object3D,
    material: T.Material,
    x: number,
    y: number,
    z: number,
    w: number,
    h: number,
    d: number,
    g: T.BufferGeometry = fox ? ball : box,
  ) {
    const mesh = new T.Mesh(g, material);
    mesh.position.set(x, y, z);
    mesh.scale.set(w, h, d);
    parent.add(mesh);
    return mesh;
  }
  function joint(parent: T.Object3D, x: number, y: number, z: number) {
    const node = new T.Group();
    node.position.set(x, y, z);
    parent.add(node);
    return node;
  }
  const legs: T.Group[] = [],
    tails: T.Group[] = [],
    fins: T.Mesh[] = [],
    flames: T.Mesh[] = [];

  const head = joint(rig, 0, spider ? 1.03 : 1.3, spider ? 0.55 : 0.74);
  if (spider) {
    part(rig, dark, 0, 1, 0, 1.55, 0.83, 1.74);
    for (let i = -1; i <= 1; i++) {
      part(rig, coat, 0, 1.42, i * 0.52, 1.67, 0.27, 0.47).rotation.x = i * 0.19;
      part(rig, dark, 0, 1.56, i * 0.52, 0.19, 0.04, 0.38);
    }
    part(head, dark, 0, 0, 0.38, 0.94, 0.83, 0.53, ball);
    part(head, eye, 0, 0.01, 0.58, 0.49, 0.49, 0.2, ball);
    part(head, new T.MeshBasicMaterial({ color: 0xfff2ba }), 0, 0.01, 0.67, 0.27, 0.27, 0.07, ball);
  } else {
    part(rig, coat, 0, 0.88, 0, 0.8, 0.84, 1.68);
    part(rig, fox ? trim : dark, 0, 1, 0.54, 0.99, 1.01, 0.75);
    part(head, coat, 0, 0.14, 0.04, 1, 0.84, 0.87);
    part(head, fox ? trim : dark, 0, -0.04, 0.46, 0.59, 0.37, 0.53);
    part(head, dark, 0, 0.035, 0.71, 0.23, 0.15, 0.14);
    for (const s of [-1, 1]) {
      if (fox) {
        const cheek = part(head, trim, s * 0.4, -0.04, 0.025, 0.34, 0.52, 0.42, tip);
        cheek.rotation.z = -s * 1.8;
      }
      part(head, coat, s * 0.36, 0.66, -0.08, 0.44, 0.83, 0.35, tip).rotation.z = -s * 0.26;
      part(head, dark, s * 0.38, 0.67, 0.001, 0.27, 0.61, 0.24, tip).rotation.z = -s * 0.26;
      part(head, fox ? dark : eye, s * 0.265, 0.23, fox ? 0.418 : 0.494, 0.218, 0.106, 0.103).rotation.z =
        s * 0.23;
      if (!fox) {
        part(head, dark, s * 0.245, 0.234, 0.434, 0.455, 0.25, 0.115).rotation.z = s * 0.18;
        part(head, coat, s * 0.46, 0.015, 0.09, 0.18, 0.52, 0.59).rotation.x = -0.22;
        for (let j = 0; j < 4; j++)
          part(rig, trim, s * 0.402, 0.96, j * 0.21 - 0.52, 0.08, 0.42, 0.13).rotation.x = -0.26;
        part(rig, dark, s * 0.27, 1.36, -0.27, 0.19, 0.18, 1.15);
        part(rig, eye, s * 0.27, 1.36, 0.31, 0.12, 0.11, 0.03);
      }
    }
  }
  for (const s of [-1, 1])
    for (const f of [-1, 1]) {
      const leg = joint(rig, s * (spider ? 0.65 : 0.31), spider ? 1 : 0.8, f * 0.56);
      legs.push(leg);
      if (spider) {
        leg.rotation.y = -s * f * (f === 1 ? 0.72 : 0.32);
        part(leg, dark, s * 0.54, 0.16, 0, 1.22, 0.28, 0.29).rotation.z = s * 0.32;
        part(leg, coat, s * 0.56, 0.34, 0, 0.9, 0.27, 0.48).rotation.z = s * 0.32;
        part(leg, trim, s * 1.06, 0.34, 0, 0.46, 0.46, 0.46, ball);
        part(leg, dark, s * 1.34, -0.36, 0, 0.24, 1.61, 0.23).rotation.z = s * 0.39;
        part(leg, coat, s * 1.24, -0.09, 0, 0.42, 0.85, 0.49).rotation.z = s * 0.39;
        part(leg, eye, s * 1.25, -0.1, 0.25, 0.22, 0.07, 0.025);
      } else {
        part(leg, coat, 0, -0.08, 0, 0.39, 0.69, 0.46).rotation.x = f * 0.26;
        part(leg, dark, 0, -0.49, -0.05, 0.225, 0.58, 0.24).rotation.x = -f * 0.18;
        part(leg, fox ? trim : coat, 0, -0.69, 0.055, 0.32, 0.24, 0.48);
        if (!fox) {
          part(leg, dark, s * 0.19, 0.12, 0, 0.17, 0.43, 0.43, ball);
          part(leg, eye, s * 0.28, 0.12, 0, 0.04, 0.19, 0.19, ball);
          part(leg, trim, 0, -0.46, 0.09, 0.28, 0.37, 0.16);
        }
      }
    }
  if (fox) {
    for (const s of [-1, 1]) {
      const tail = joint(rig, 0, 0.85, -0.55);
      tails.push(tail);
      for (let i = 0; i < 29; i++) {
        const u = i / 3;
        const size = 0.26 + Math.sin(u * 0.38) * 0.45;
        part(tail, u > 6 ? trim : coat, s * u * 0.095, 0.012 * u * u, -u * 0.16, size, size, size * 1.24);
      }
    }
    for (let i = 0; i < 5; i++)
      fins.push(part(rig, trim, 0, 1.43 - i * 0.049, 0.25 - i * 0.24, 0.14, 0.62 - i * 0.05, 0.41, tip));
    for (let i = 0; i < 12; i++) {
      const a = (i * Math.PI) / 6;
      const tuft = part(rig, trim, 0.44 * Math.sin(a), 1 + 0.43 * Math.cos(a), 0.46, 0.34, 0.65, 0.46, tip);
      tuft.rotation.z = -a;
      flames.push(tuft);
    }
  }

  // Extra silhouettes are local attachments, independent of the neutral GLB.
  const ornaments = new Map<number, T.Group>();
  if (fox) {
    for (const form of [4, 5, 6, 7, 8]) {
      const crest = joint(head, 0, 0.42, 0);
      ornaments.set(form, crest);
      for (const side of [-1, 1]) {
        if (form === 4) {
          for (let j = 0; j < 3; j++) {
            part(
              crest,
              coat,
              side * (0.39 + 0.09 * j),
              0.14 + j * 0.17,
              -0.25,
              0.115,
              0.29,
              0.095,
              box,
            ).rotation.z = side * (j === 1 ? 0.53 : -0.73);
          }
        } else if (form === 5) {
          part(crest, coat, side * 0.36, 0.22, -0.27, 0.36, 0.89, 0.14).rotation.z = -side * 0.79;
          part(crest, trim, side * 0.36, 0.22, -0.35, 0.036, 0.66, 0.04).rotation.z = -side * 0.79;
        } else if (form === 6) {
          for (let j = 0; j < 3; j++)
            part(crest, trim, side * (0.14 + 0.14 * j), 0.23 - j * 0.09, -0.33, 0.19, 0.55, 0.24, tip).rotation.z =
              -side * j * 0.3;
        } else if (form === 7) {
          part(crest, dark, side * 0.46, 0.13, -0.24, 0.27, 0.84, 0.32, tip).rotation.z = -side * 0.69;
        } else {
          part(crest, coat, side * 0.36, 0.11, -0.32, 0.59, 0.36, 0.17).rotation.z = side * 0.47;
          part(crest, trim, side * 0.15, -0.13, -0.39, 0.16, 0.54, 0.1).rotation.z = side * 0.36;
        }
      }
    }
  }
  const lamp = new T.PointLight(0xff5314, fox ? 0 : 1.8, 2);
  lamp.position.set(0, 0.12, 0.99);
  head.add(lamp);
  const mouth = joint(body, 0, 1.32, 1.38);

  // Forge emits a flat mesh. Preserve each part's bind transform via its
  // material name so the returned primitives can follow the same joints.
  rig.updateMatrixWorld(true);
  const parts: { mesh: T.Mesh; bind: T.Matrix4 }[] = [];
  rig.traverse((o) => {
    if (
      o instanceof T.Mesh &&
      !fins.includes(o) &&
      !flames.includes(o) &&
      o.parent !== tails[1] &&
      !Array.from(ornaments.values()).includes(o.parent as T.Group)
    ) {
      parts.push({ mesh: o, bind: o.matrixWorld.clone() });
    }
  });
  return {
    root,
    body,
    mouth,
    async build(studio: Studio, name: string, signal: AbortSignal) {
      const materials = parts.map(({ mesh }, i) => {
        const mat = mesh.material as T.MeshStandardMaterial;
        return {
          name: 'part_' + i,
          baseColor: [...mat.color.toArray(), 1],
          metallic: mat.metalness ?? 0,
          roughness: mat.roughness ?? 0.5,
        };
      });
      const children = parts.map(({ mesh, bind }, i) => {
        const translation = new T.Vector3(),
          scale = new T.Vector3(),
          q = new T.Quaternion();
        bind.decompose(translation, q, scale);
        const angles = new T.Euler().setFromQuaternion(q, 'ZYX');
        const shape =
          mesh.geometry === ball
            ? { kind: 'sphere', segments: 16, rings: 10 }
            : mesh.geometry === tip
              ? { kind: 'cone', segments: 7 }
              : { kind: 'box' };
        return {
          kind: 'transform',
          translation: translation.toArray(),
          scale: scale.toArray(),
          rotation: [angles.x, angles.y, angles.z].map(T.MathUtils.radToDeg),
          child: { ...shape, material: materials[i]!.name },
        };
      });
      const result = await studio.forgeBuild({ name, materials, root: { kind: 'group', children } }, 0, signal);
      if (signal.aborted) return;
      const asset = await loadGlbFromArrayBuffer(result.buffer);
      try {
        if (signal.aborted) return;
        const geometries = new Map<string, T.BufferGeometry>();
        asset.group.updateMatrixWorld(true);
        asset.group.traverse((o) => {
          if (o instanceof T.Mesh) geometries.set(o.material.name, o.geometry);
        });
        if (!materials.every((m) => geometries.has(m.name))) throw new Error('Incomplete Forge mesh');
        const old = new Set(parts.map((p) => p.mesh.geometry));
        parts.forEach(({ mesh, bind }, i) => {
          mesh.geometry = geometries.get(materials[i]!.name)!.clone().applyMatrix4(bind.clone().invert());
        });
        // Extra form decorations still share the original spheres and cones.
        rig.traverse((o) => {
          if (o instanceof T.Mesh) old.delete(o.geometry);
        });
        old.forEach((g) => g.dispose());
        studio.addLog('info', 'arena', name + ' · GLB ' + asset.stats.triangles + ' triangles');
      } finally {
        asset.release();
      }
    },
    animate(t: number, run: number, cast: number, hit: number, form: number, color: string) {
      body.position.y = 0.035 * Math.sin(t * 3 + id) + run * 0.14 * Math.abs(Math.sin(t * 19));
      body.rotation.x = hit * 0.32 - cast * 0.17;
      head.rotation.y = 0.1 * Math.sin(t * 1.5);
      legs.forEach((leg, i) => (leg.rotation.x = (i === 0 || i === 3 ? 1 : -1) * run * 0.68 * Math.sin(19 * t)));
      if (!fox) return;
      ornaments.forEach((crest, index) => (crest.visible = index === form));
      coat.color.set(form ? color : '#bb602c');
      trim.color.set(form === 2 ? '#ffce49' : '#fff2df');
      tails.forEach((tail, i) => {
        tail.visible = i === 0 || form === 3;
        tail.rotation.y = (i ? -1 : 1) * (0.32 + 0.18 * Math.sin(t * 2));
        tail.rotation.x = 0.1 * Math.sin(t * 3);
        tail.scale.setScalar(form === 1 ? 1.22 : 1);
      });
      fins.forEach((f) => (f.visible = form === 1));
      flames.forEach((f, i) => {
        f.visible = form === 2;
        f.scale.y = 0.7 + 0.18 * Math.sin(t * 11 + i);
      });
    },
  };
}
