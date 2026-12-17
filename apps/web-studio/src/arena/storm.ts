import * as T from 'three';
import { Reflector } from 'three/examples/jsm/objects/Reflector.js';

export function storm(scene: T.Scene) {
  let seed = 713;
  const rand = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  scene.fog = new T.FogExp2(0x95a9bb, 0.026);
  scene.background = new T.Color(0x95a9bb);
  const sky = new T.Mesh(
    new T.SphereGeometry(110, 32, 16),
    new T.ShaderMaterial({
      side: T.BackSide,
      vertexShader: `varying vec3 p;
    void main(){p=position;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
      fragmentShader: `varying vec3 p;
    float hash(vec2 v){return fract(sin(dot(v,vec2(45.28,87.13)))*4567.1);}
    float noise(vec2 v){
      vec2 i=floor(v),f=smoothstep(0.,1.,fract(v));
      return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+1.),f.x),f.y);
    }
    void main(){
      vec2 uv=p.xz/(12.+max(0.,p.y))*1.8;
      float clouds=noise(uv)*.52+noise(uv*3.)*.27+noise(uv*9.)*.14+noise(uv*28.)*.07;
      gl_FragColor=vec4(mix(vec3(.54,.65,.76),vec3(.021,.042,.082)*clouds, smoothstep(-.04,.42,p.y/110.+.32*clouds)*smoothstep(-.04,.14,p.y/110.)),1.);
      #include <colorspace_fragment>
    }`,
    }),
  );
  scene.add(sky);
  const blocks = new T.InstancedMesh(new T.BoxGeometry(), new T.MeshStandardMaterial(), 6500);
  const dummy = new T.Object3D();
  let count = 0;
  function block(x: number, y: number, z: number, w: number, h: number, d: number, c: number, roll = 0) {
    dummy.position.set(x, y, z);
    dummy.rotation.z = roll;
    dummy.scale.set(w, h, d);
    dummy.updateMatrix();
    blocks.setMatrixAt(count, dummy.matrix);
    blocks.setColorAt(count++, new T.Color(c));
  }
  const steel = 0x27343c;
  for (let i = 0; i < 46; i++) {
    const x = rand() * 110 - 55,
      z = -24 - rand() * 36,
      h = 4 + rand() * 22,
      w = 3 + rand() * 5;
    block(x, h / 2, z, w, h, 5, 0x445161);
    block(x + 0.5, h, z, w * 0.5, rand() * 4, 3, steel);
    block(x, h + 2, z, 0.07, 6, 0.07, steel);
    for (let j = 1; j < h; j += 1.3) block(x, j, z + 2.52, w * 0.93, 0.46, 0.1, rand() < 0.06 ? 0xd99359 : steel);
  }
  // A broken facade closer to the road gives the distant skyline depth.
  for (const side of [-1, 1]) {
    const x = side * 11;
    for (let floor = 0; floor < 9; floor++) {
      const y = 1.35 * floor;
      block(x, y, -21, 7, 0.25, 4, steel);
      for (let j = -3; j <= 3; j++) {
        if (floor > 6 && j * side > 0) continue;
        block(x + j, y + 0.66, -19.2, 0.22, 1.35, 0.28, steel);
        if ((floor * 17 + j * 13) % 7 === 1) block(x + j + 0.49, y + 0.65, -19.5, 0.76, 0.8, 0.1, 0xffad5e);
      }
    }
  }
  for (let i = -4; i <= 4; i++) {
    const x = i * 10,
      z = -18 + i * 1.3;
    block(x, 1.95, z, 1.4, 3.9, 2, steel);
    block(x, 3.45, z, 3.6, 0.6, 3, steel);
    block(x, 4.05, z, 10.1, 0.82, 4, 0x485058);
    block(x, 4.7, z + 1.9, 10, 0.11, 0.1, steel);
    block(x, 6, z, 0.09, 3.6, 0.09, steel);
    block(x + 0.55, 7.7, z, 1.25, 0.1, 0.12, steel);
    block(x + 0.9, 7.61, z, 0.55, 0.09, 0.16, 0xffc873);
  }
  for (let i = -22; i <= 22; i++) {
    block(i, 0.6, -9, 0.09, 1.2, 0.1, steel);
    block(i, 0.83, -9, 1, 0.26, 0.12, 0x697079);
    if (i % 3 === 0) block(i, 0.85, -8.92, 0.28, 0.14, 0.05, 0xf39536);
  }
  for (let i = 0; i < 15; i++) {
    const x = (i % 2 ? 1 : -1) * (5 + rand() * 17),
      z = -5 - rand() * 9;
    const branch = (a: number, b: number, len: number, angle: number, n: number) => {
      const dx = -Math.sin(angle) * len,
        dy = Math.cos(angle) * len;
      block(a + dx / 2, b + dy / 2, z, len * 0.065, len, 0.09, 0x192329, angle);
      if (n)
        for (const s of [-1, 1])
          branch(a + dx, b + dy, len * (0.52 + rand() * 0.32), angle + s * rand() * 0.87, n - 1);
    };
    branch(x, 0, 1 + rand() * 2, rand() - 0.5, 4);
  }
  for (const s of [-1, 1]) {
    block(s * 7, 1.6, -5, 0.1, 3.2, 0.1, steel);
    block(s * 7, 2.9, -5, 1.05, 1.05, 0.08, 0xe79e31, 0.785);
    block(s * 7, 3.02, -4.92, 0.12, 0.46, 0.04, steel);
    block(s * 7, 2.62, -4.92, 0.12, 0.12, 0.04, steel);
    for (let i = 0; i < 950; i++) {
      const z = rand() * 17 - 9,
        x = s * (6.5 + rand() * 6);
      block(x, 0.12, z, 0.04, rand() * 0.67, 0.055, rand() < 0.5 ? 0x444931 : 0x252f30, rand() * 1.6 - 0.8);
    }
    for (let i = -7; i < 7; i++) block(s * 4.8, 0.006, i * 1.6, 0.085, 0.01, 1, 0x8e805b);
  }
  blocks.count = count;
  scene.add(blocks);
  const ground = new Reflector(new T.PlaneGeometry(160, 160), {
    textureWidth: 1024,
    textureHeight: 640,
    multisample: 0,
    clipBias: 0.001,
  });
  ground.rotation.x = -Math.PI / 2;
  const mat = ground.material as T.ShaderMaterial;
  mat.uniforms.clock = { value: 0 };
  mat.vertexShader = 'varying vec2 road;\n' + mat.vertexShader.replace('vUv =', 'road=position.xy; vUv =');
  mat.fragmentShader =
    `varying vec2 road; uniform float clock;
    float hash(vec2 p){return fract(sin(dot(p,vec2(122.1,45.13)))*4321.12);}
    vec2 ripple(vec2 uv){
      vec2 cell=floor(uv),d=fract(uv)-.5;
      float t=fract(clock*1.35+hash(cell));
      return d*sin((length(d)-t*.44)*85.)*(1.-t)*(1.-smoothstep(.0,.065,abs(length(d)-t*.44)));
    }
    ` +
    mat.fragmentShader
      .replace(
        'vec4 base = texture2DProj( tDiffuse, vUv );',
        `
      vec2 wave=ripple(road*1.6)+ripple(road*2.1+.47);
      float grain=hash(floor(road*vec2(140.,240.)));
      float wet=smoothstep(-.9,.5,sin(road.x*2.+sin(road.y*4.))+sin(road.y*3.+road.x)+grain*.9);
      vec2 offset=wave*.039+vec2(.002,.006)*(grain-.5)*(2.-wet);
      vec4 base=texture2D(tDiffuse,vUv.xy/vUv.w+offset);
    `,
      )
      .replace(
        'blendOverlay( base.rgb, color )',
        'mix(base.rgb*(.21+.39*wet)+vec3(.026,.044,.062)*(.82+.45*grain)+length(wave)*.24,vec3(.30,.39,.49),smoothstep(6.,27.,length(road)))',
      );
  scene.add(ground);
  const positions = new T.BufferAttribute(new Float32Array(6 * 1500), 3);
  const drops = Array.from({ length: 1500 }, () => [rand() * 26 - 13, rand() * 12, rand() * 21 - 13] as const);
  const rain = new T.LineSegments(
    new T.BufferGeometry().setAttribute('position', positions),
    new T.LineBasicMaterial({ color: 0xc4e7ff, transparent: true, opacity: 0.28, depthWrite: false }),
  );
  rain.frustumCulled = false;
  scene.add(rain);
  return {
    ground,
    update(t: number) {
      mat.uniforms.clock!.value = t;
      drops.forEach(([x, y, z], i) => {
        const h = (y + 12 - ((t * 10) % 12)) % 12;
        positions.setXYZ(i * 2, x + h * 0.19, h, z);
        positions.setXYZ(i * 2 + 1, x + h * 0.19 + 0.041, h + 0.215, z);
      });
      positions.needsUpdate = true;
    },
  };
}
