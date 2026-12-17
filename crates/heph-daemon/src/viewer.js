const scene = new T.Scene();
scene.background = new T.Color(0x111822);
const camera = new T.PerspectiveCamera(45, 1, 0.01, 10000);
const renderer = new T.WebGLRenderer({antialias:true});
renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
document.body.append(renderer.domElement);
scene.add(new T.HemisphereLight(0xf4f9ff, 0x607493, 2));
const sun = new T.DirectionalLight(0xffeed2, 3);
sun.position.set(4,7,3);
scene.add(sun);
const groups = new Map();
for (const e of doc.entities) {
  const g = new T.Group(), t = e.transform, c = e.components;
  groups.set(e.uid,g);
  g.name = e.name || e.uid;
  g.position.fromArray(t.pos);
  g.quaternion.fromArray(t.rot);
  g.scale.fromArray(t.scale);
  const shape = c.collider || c.collider2d || {};
  if (c.mesh || c.sprite2d || c.vehicle || c.collider || c.collider2d || c.xrRig) {
    const [x,y,z=0.15] = shape.size || [0.4,0.4,0.4];
    const geometry = shape.radius ? new T.SphereGeometry(shape.radius) : new T.BoxGeometry(x,y,z);
    const color = e.tags?.includes('player') ? 0xffad48 : shape.isTrigger ? 0x88e6bc : 0x669ac5;
    const mesh = new T.Mesh(geometry,new T.MeshStandardMaterial({color,wireframe:!!shape.isTrigger}));
    const [dx,dy,dz=0] = shape.offset || [0,0,0];
    mesh.position.set(dx,dy,dz);
    g.add(mesh);
  }
}
for (const e of doc.entities) (groups.get(e.parent) || scene).add(groups.get(e.uid));
const box = new T.Box3().setFromObject(scene);
const center = box.getCenter(new T.Vector3());
const radius = Math.max(1, box.getSize(new T.Vector3()).length()/2);
const planar = doc.tags?.includes('2d') || doc.dimension === '2d';
let angle = planar ? 0 : .55;
function draw() {
  camera.aspect = innerWidth / innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(innerWidth,innerHeight);
  camera.position.set(Math.sin(angle),planar ? 0 : .65,Math.cos(angle))
    .normalize().multiplyScalar(radius*2.8/Math.min(camera.aspect,1)).add(center);
  camera.lookAt(center);
  renderer.render(scene,camera);
}
addEventListener('resize',draw);
addEventListener('pointermove',e=>{if (e.buttons) { angle+=e.movementX*.01; draw(); }});
draw();
