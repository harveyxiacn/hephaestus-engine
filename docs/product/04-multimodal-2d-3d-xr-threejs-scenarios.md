# 产品 04 · 多模态（2D / 3D / XR）与 Three.js 网页对接：剧本、示例项目与 Web Viewer 规格

> 所属：产品层。承接 [product/03](03-personas-and-scenarios.md)（画像与剧本 A–H）、[architecture/07](../architecture/07-audio-ui-2d-input.md) §3 2D 与 §4 输入、[architecture/10](../architecture/10-editor-workflow.md)（Studio 与命令协议）、[agent/02](../agent/02-tool-catalog.md)（工具目录）。
> 本文是**提案性设计**：凡标注 `【提案】` 的工具 / 组件 / 字段目前不在既有文档中，落地前需经 ADR 与 `docs/specs/schemas` 补齐；未标注的名称均来自既有文档（核心 30 工具、`rigidBody`、`vehicle`、`camera`、`behaviour` 等）。
> 约定：技术标识符保持英文；所有时间断言以 tick 为准（`fixedHz: 60`），不以墙钟为准。

---

## 0. 设计原则与总览

1. **真值只在 Rust 内核（sim-core）**。Three.js / WebXR 是**呈现与输入适配层**，不拥有游戏状态。网页预览不会引入第二套物理或第二套规则（承接 [ADR 0002 确定性契约](../adr/0002-determinism-contract.md)）。
2. **预览 ≠ 验证**。Three.js 画面用于"看与调"；通过与否只由 `check.run` / `test.run` / 证据包（`evidence`）决定。Viewer 里任何截图都标记为 `source:"viewer"`，**不得**作为 `claims` 的 `discharged` 依据（除非同时有 `play.capture` 的内核渲染证据）。
3. **同协议**。Web Viewer / Studio Lite 与 Heph Studio、CLI、MCP 网关一样是 daemon 的客户端，写入走命令信封（`ifRevision`、`intent`），读取走 `scene.read` / `play.query`。
4. **XR 先模拟、再设备**。每个 XR 能力必须有"桌面模拟模式"（键鼠 / 手柄模拟头显与控制器），使 Agent 在没有头显的 CI 内能确定性回放（输入帧记录的是模拟后的 pose）。
5. **多模态共用一个项目结构**：2D / 3D / XR 项目的目录、行为脚本、规格、策略完全同构，区别仅在 `heph.project.json` 的 `render.mode` 与组件集合（见 [architecture/07](../architecture/07-audio-ui-2d-input.md) §3 末条）。

### 0.1 四剧本与三示例映射

| 剧本 | 模态 | 主要示例项目 | Three.js 作用 |
|---|---|---|---|
| S1 | 3D | `examples/kart-demo` | 实时赛道预览、轨迹与触发器叠加 |
| S2 | 2D | `examples/platformer-2d` | 正交相机预览、瓦片与碰撞叠加、像素对齐 |
| S3 | VR / AR / MR | `examples/xr-spatial-lab` | WebXR 会话、透视、桌面模拟 |
| S4 | Three.js 网页对接 | 任一（默认 `kart-demo`） | Web Viewer / Studio Lite 自身的搭建、调试、导出 |

### 0.2 本文用到的工具名

- **既有（核心 30）**：`project.open` `lease` `notes.append` `scene.read` `scene.patch` `entity.add` `entity.set` `behaviour.write` `play.start` `play.step` `play.input` `play.query` `play.capture` `check.run` `test.run` `evidence.get` `changes.log` `revert` `tools.enable`；
- **既有工具包**：`look.*`、`assets.*`、`editor.*`、`release.*`（具体子工具名以 [agent/02](../agent/02-tool-catalog.md) §3 为准；本文只用到其**能力**，使用处以 `look.camera`、`editor.preview` 这类写法标注，落地时对齐目录）；
- **【提案】新增 `viewer` 工具包**：`viewer.serve` `viewer.attach` `viewer.snapshot` `viewer.diff` `viewer.xr_session`；
- **【提案】新增 `xr` 工具包**：`xr.rig` `xr.anchor` `xr.interactable` `xr.sim_pose` `xr.check`；
- **【提案】`world2d` 工具包**：`tilemap.paint` `sprite.import` `camera2d.set` `anim2d.clip`。

---

## 1. 四个端到端剧本

每个剧本按固定四段：**Agent 指令 → MCP 工具调用链 → 确定性验证与 hephspec → Three.js/WebXR 实时预览效果**。

### 1.1 剧本 S1 · 3D 载具竞速：卡丁车跑完一圈并出成绩（`examples/kart-demo`）

**① Agent 指令**

> "在 kart-demo 里把赛道改成有一个 S 弯和一个检查点；终点门要在玩家绕过检查点后才计时；然后让网页预览里能看到车辆轨迹。完成必须有可复现的规格。"

**② MCP 工具调用链**

```
project.open {path:"examples/kart-demo"}
lease {action:"acquire", scopes:["scene:main","file:behaviours/course_timer.ts","file:tests/*"], note:"S弯+检查点"}
scene.read {sceneId:"scene/main", detail:"summary"}
entity.add {sceneId:"scene/main", name:"Checkpoint1", tags:["gate","checkpoint"],
            transform:{pos:[18,0,90]}, components:{collider:{shape:"box",size:[8,4,1],isTrigger:true,layers:["trigger"],mask:["player"]},
            behaviour:{script:"behaviour/course_timer", params:{gate:"checkpoint"}}},
            ifRevision:N, intent:"增加检查点", claims:[spec.passes, check.clean]}
behaviour.write {path:"behaviours/course_timer.ts", ...}        // 支持 gate:"checkpoint"；finish 需 state.checkpointHit
tools.enable {packs:["viewer"]}                                   // 【提案】
viewer.serve {project:".", port:5173, mode:"live"}                // 【提案】返回 viewerUrl 与 wsUrl
play.start {scene:"scene/main", seed:1}
play.input {hold:{accelerate:1.0}, ticks:90}
viewer.attach {session:"play_01", overlays:["trajectory","triggers","wheels"]}   // 【提案】
play.step {ticks:600}
viewer.snapshot {label:"s_curve", camera:"chase"}                 // 【提案】仅预览证据
test.run {spec:"tests/course_timer.hephspec.json"}
test.run {spec:"tests/checkpoint_order.hephspec.json"}            // 新增
check.run {profile:"standard"}
evidence.get {id:"ev_latest"}
```

**③ 确定性验证与 hephspec**（新增 `tests/checkpoint_order.hephspec.json` 关键片段）

```jsonc
{
  "formatVersion": 1,
  "name": "终点门必须在检查点之后才结算",
  "tags": ["race", "regression"],
  "scene": "scenes/main.scene.json",
  "setup": { "seed": 1, "audio": "null", "render": "auto", "spawn": "player" },
  "steps": [
    { "id": "hold_gas", "do": "input", "hold": { "accelerate": 1.0 }, "ticks": 90 },
    { "id": "drive_to_finish_skip_cp", "do": "drive", "bot": "drive_along_road", "to": "ent_f1n2s3h4", "via": [], "maxSeconds": 30 },
    { "id": "no_finish_without_cp", "do": "assert",
      "expect": { "expr": "race.state != 'finished'", "and": [{ "event": { "name": "race.finished", "count": 0 } }] } },
    { "id": "drive_with_cp", "do": "drive", "bot": "drive_along_road", "to": "ent_f1n2s3h4", "via": ["Checkpoint1"], "maxSeconds": 40 },
    { "id": "finish_ok", "do": "assert", "expect": { "expr": "race.state == 'finished'" } }
  ],
  "asserts": [
    { "id": "digest_stable", "digest": { "runs": 2, "equal": true } },
    { "id": "no_console_errors", "console": { "level": "error", "count": 0 } }
  ],
  "budget": { "maxTicks": 7200, "timeoutS": 90 }
}
```

- 通过判据：两个规格通过；`digest` 两次运行相同；`check.clean`；证据包写入 `.heph/evidence/`。
- 注意：`drive` 步骤的 `via` 字段是**对既有 hephspec 的扩展提案**（既有示例只有 `to`）；落地时必须同步更新 `hephspec.schema.json`。

**④ Three.js 实时预览效果**

- 浏览器打开 `viewerUrl`：左侧场景树，中间 Three.js 视口（追随相机 `chase` / 俯视 `top` / 自由 `orbit`），右侧"Agent 调试台"。
- 叠加层：车辆轨迹线（按速度着色）、4 个车轮的接地射线与悬挂压缩量、触发器盒体（`isTrigger` 半透明青色）、检查点序号标签。
- Agent 每次 `entity.add` 提交后，视口以**修订增量**更新：新 Checkpoint 淡入并高亮 1.5 s，调试台 Activity 流出现 `rev_N+1 · agent · "增加检查点"`。
- 时间轴（tick 滑块）可拖回任意 tick，视口显示当时的快照（来自 `play.query` 的 `snapshotAt`，非 Three.js 本地推演）。

---

### 1.2 剧本 S2 · 2D 平台跳跃：加一个移动平台与可收集硬币（`examples/platformer-2d`）

**① Agent 指令**

> "在 platformer-2d 第一关加一个会左右移动的平台和 5 个硬币；玩家跳上平台能被带着走；收集 5 个硬币后门打开。像素风，不要出现亚像素抖动。"

**② MCP 工具调用链**

```
project.open {path:"examples/platformer-2d"}
lease {action:"acquire", scopes:["scene:level1","file:behaviours/*","file:tilemaps/level1.tilemap.json"]}
scene.read {sceneId:"scene/level1"}
tools.enable {packs:["world2d"]}                                 // 【提案】
tilemap.paint {tilemap:"tilemaps/level1.tilemap.json", layer:"ground", rect:[10,6,4,1], tile:"grass_top"}   // 【提案】
entity.add {name:"MovingPlatform", components:{
    sprite:{atlas:"atlas/tiles", frame:"platform_wide"},         // 【提案】2D 组件名
    collider:{shape:"box", size:[3,0.5], layers:["world"], mask:["player"]},
    rigidBody:{kind:"kinematic", planar:true},
    behaviour:{script:"behaviour/mover", params:{axis:"x", range:4, speed:1.5}} }}
behaviour.write {path:"behaviours/mover.ts"}                     // 运动学往复；携带乘客通过 ctx.world 的 contact 查询
entity.add {name:"Coin_1", tags:["coin"], components:{ sprite:{...}, collider:{shape:"circle",radius:0.3,isTrigger:true,layers:["trigger"],mask:["player"]}, behaviour:{script:"behaviour/coin"} }}   // x5，可用 scene.patch 一次提交
camera2d.set {entity:"Camera2D", mode:"pixelPerfect", ppu:16, followTarget:"player", deadzone:[1.5,1], lookahead:2}   // 【提案】
test.run {spec:"tests/moving_platform_carry.hephspec.json"}
test.run {spec:"tests/coins_open_door.hephspec.json"}
check.run {profile:"standard"}
play.capture {camera:"Camera2D", label:"level1_frame0"}          // 内核渲染的黄金图
```

**③ 确定性验证与 hephspec**

```jsonc
{
  "formatVersion": 1,
  "name": "玩家站上移动平台后被携带",
  "tags": ["platformer", "physics2d"],
  "scene": "scenes/level1.scene.json",
  "setup": { "seed": 7, "audio": "null", "render": "auto", "spawn": "player" },
  "steps": [
    { "id": "go_right", "do": "input", "hold": { "move": [1, 0] }, "ticks": 40 },
    { "id": "jump", "do": "input", "press": ["jump"], "ticks": 1 },
    { "id": "wait_landed", "do": "waitUntil", "expr": "player.grounded && player.standingOn == 'MovingPlatform'", "maxTicks": 180, "onTimeout": "fail" },
    { "id": "t0", "do": "assert", "expect": { "capture": { "player.x": "x0" } } },
    { "id": "idle", "do": "input", "hold": { "move": [0, 0] }, "ticks": 60 },
    { "id": "carried", "do": "assert", "expect": { "expr": "abs(player.x - x0) > 0.5" } }
  ],
  "asserts": [
    { "id": "pixel_aligned", "expr": "camera2d.pixelSnapped == true", "message": "像素相机必须整数缩放且位置对齐像素网格" },
    { "id": "golden", "golden": { "capture": "level1_frame0", "tolerance": 0.002 } },
    { "id": "no_console_errors", "console": { "level": "error", "count": 0 } }
  ],
  "budget": { "maxTicks": 1200, "timeoutS": 30 }
}
```

- 对应 [architecture/07](../architecture/07-audio-ui-2d-input.md) §6：2D 黄金图 + 瓦片碰撞规格 + 像素相机整数缩放断言。`capture`、`standingOn`、`golden`、`camera2d.pixelSnapped` 均为 **hephspec 的扩展提案**。
- 第二个规格 `coins_open_door`：驱动机器人收集 5 个硬币 → 断言事件 `door.opened` 出现在第 5 个 `coin.collected` 之后 ≤ 2 tick。

**④ Three.js 实时预览效果**

- Viewer 以 `OrthographicCamera` 渲染，**像素对齐模式**：`renderer.setPixelRatio(1)` + 离屏 `WebGLRenderTarget`（分辨率 = 逻辑分辨率，如 320×180）→ 最近邻放大到画布（整数倍），杜绝亚像素抖动。
- 精灵使用 `THREE.Sprite`/`InstancedMesh` + 图集 UV，`NearestFilter`，`colorSpace = SRGBColorSpace`。
- 叠加：2D 碰撞形状线框（圆/盒/多边形）、瓦片网格、相机死区矩形与前瞻点、移动平台往复范围虚线。
- 调试台按钮"冻结并取帧"：以当前 tick 调 `play.capture`，在 Viewer 中并排显示 **内核渲染图 vs Three.js 预览图**（差异热力图），用于发现 Viewer 渲染偏差（见 §4.7）。

---

### 1.3 剧本 S3 · VR / AR / MR：空间实验室里抓取方块并放到锚点（`examples/xr-spatial-lab`）

**① Agent 指令**

> "在 xr-spatial-lab 里做一个桌面场景：桌上有 3 个可抓取的方块，墙面有一个空间锚点。玩家用控制器抓方块放到锚点上，放对了亮灯。要同时支持 VR 全沉浸和 MR 透视，没有头显时用桌面模拟模式验证。"

**② MCP 工具调用链**

```
project.open {path:"examples/xr-spatial-lab"}
lease {action:"acquire", scopes:["scene:lab","file:behaviours/*","file:tests/*"]}
tools.enable {packs:["xr","viewer"]}                             // 【提案】
xr.rig {action:"set", mode:"auto", reference:"local-floor", features:["hand-tracking","anchors","plane-detection"], sim:"desktop"}   // 【提案】创建/配置 XRRig
entity.add {name:"Cube_A", tags:["grabbable"], components:{
    mesh:{asset:"asset:mesh/cube@...", materials:["material/lab_cube"]},
    rigidBody:{kind:"dynamic", mass:0.4}, collider:{shape:"box", size:[0.1,0.1,0.1], layers:["prop"], mask:["world","prop","hand"]},
    xrInteractable:{grab:"hand-or-controller", snap:"anchor", throwable:true} }}                  // 【提案】组件 xrInteractable
xr.anchor {action:"add", name:"WallAnchor", kind:"spatial", pose:{pos:[0.8,1.3,-1.2]}, persist:"session", fallback:"world-fixed"}   // 【提案】
behaviour.write {path:"behaviours/anchor_snap.ts"}               // trigger 进入锚点半径 → 对齐 → emit "anchor.placed"
xr.sim_pose {action:"script", track:[{t:0,head:{pos:[0,1.6,0]},rightHand:{pos:[0.3,1.1,-0.4]}}, ...]}   // 【提案】脚本化头显/手柄轨迹
play.start {scene:"scene/lab", seed:3, xrMode:"sim"}              // 【提案】xrMode: sim | vr | ar | mr
play.input {xr:{rightHand:{select:true}}, ticks:1}
play.step {ticks:240}
xr.check {profile:"comfort"}                                      // 【提案】舒适度/可用性检查
test.run {spec:"tests/grab_and_place.hephspec.json"}
test.run {spec:"tests/mr_passthrough_fallback.hephspec.json"}
check.run {profile:"standard"}
viewer.xr_session {mode:"immersive-vr" | "immersive-ar" | "sim"}  // 【提案】给人类开会话链接
```

**③ 确定性验证与 hephspec**

```jsonc
{
  "formatVersion": 1,
  "name": "抓取方块并放到墙面锚点",
  "tags": ["xr", "grab", "smoke"],
  "scene": "scenes/lab.scene.json",
  "setup": { "seed": 3, "audio": "null", "render": "auto", "xr": { "mode": "sim", "reference": "local-floor" } },
  "steps": [
    { "id": "reach_cube", "do": "xrPose", "track": "rightHand", "to": { "entity": "Cube_A", "offset": [0, 0.05, 0] }, "ticks": 45 },
    { "id": "squeeze", "do": "input", "xr": { "rightHand": { "select": true } }, "ticks": 1 },
    { "id": "grabbed", "do": "assert", "expect": { "event": { "name": "xr.grab.start", "withinTicks": 2 } } },
    { "id": "move_to_anchor", "do": "xrPose", "track": "rightHand", "to": { "anchor": "WallAnchor" }, "ticks": 90 },
    { "id": "release", "do": "input", "xr": { "rightHand": { "select": false } }, "ticks": 1 },
    { "id": "placed", "do": "waitUntil", "expr": "event('anchor.placed') && lab.lamp == 'on'", "maxTicks": 120, "onTimeout": "fail" }
  ],
  "asserts": [
    { "id": "snap_precision", "expr": "distance(Cube_A.pos, WallAnchor.pos) < 0.02" },
    { "id": "comfort_vignette", "xr": { "check": "comfort", "maxAngularAccelDegS2": 600 } },
    { "id": "digest_stable", "digest": { "runs": 2, "equal": true } }
  ],
  "budget": { "maxTicks": 900, "timeoutS": 60 }
}
```

- `xrPose` 步骤、`xr.*` 事件、`setup.xr` 均为 **hephspec 扩展提案**。XR 模拟 pose 以**设备采样后的 `InputFrame`**记录（沿用 [architecture/07](../architecture/07-audio-ui-2d-input.md) §4 的回放确定性原则：设备差异不影响回放）。
- 第二个规格 `mr_passthrough_fallback`：`setup.xr.mode = "mr"` 且 `passthrough:"unsupported"` → 断言引擎降级为 `environmentBlend:"opaque"` + 虚拟房间，并发出 `xr.passthrough.fallback` 事件；`xr.anchor` 无法持久化时回落为 `world-fixed` 且事件可见。
- 设备级验证（真机）**不进入默认 `check.run`**：属于 `release` 档的 `manual.approval`，证据中标记 `device:"quest3"` 等（见 [agent/03](../agent/03-verification-stack.md) 的人工验收闸）。

**④ Three.js / WebXR 实时预览效果**

- Viewer 提供三种会话模式（顶部切换）：
  1. **Sim（桌面模拟）**：鼠标右键拖动 = 头部朝向，WASD = 头部平移，左/右手用 `Q`/`E` 切换控制并以鼠标射线 + 键盘 `F` 抓取；手柄（Gamepad API）映射为双控制器。显示虚拟头显视锥与控制器模型。
  2. **immersive-vr**：`navigator.xr.requestSession("immersive-vr", {requiredFeatures:["local-floor"], optionalFeatures:["hand-tracking","anchors"]})`；Three.js `renderer.xr.enabled = true`；控制器射线 + 抓取高亮。
  3. **immersive-ar（MR 透视）**：`requestSession("immersive-ar", {optionalFeatures:["anchors","plane-detection","hit-test","hand-tracking"]})`，背景透明，`environmentBlend` 为 `alpha-blend`/`additive`。
- 叠加层：锚点（青色十字 + 名称）、可抓取物高亮环、抓取半径球、舒适度告警（角加速度过大时画面边缘出现红色暗角预览）、平面检测网格。
- 无 WebXR 支持时（桌面 Chrome 无头显）自动落到 Sim，并在调试台提示 `xr.unsupported → using sim`，同一规格可复跑。

---

### 1.4 剧本 S4 · Three.js 网页对接：Agent 自己搭起 Web Viewer 并导出可分享的网页（跨 3 个示例）

**① Agent 指令**

> "给 kart-demo 生成一个能在浏览器看的实时预览页（Vite + Three.js），能连上本地 daemon，能暂停/单步，能看实体检查器。最后导出一个只读的回放分享页（不用 daemon）。"

**② MCP 工具调用链**

```
project.open {path:"examples/kart-demo"}
tools.enable {packs:["viewer","release"]}
viewer.serve {project:".", port:5173, mode:"live", open:false}   // 起 Vite dev server + 桥接 WS（见 §4.2）
viewer.attach {session:"play_01"}
play.start {scene:"scene/main", seed:1, record:true}
play.step {ticks:1800}
viewer.snapshot {label:"final", withDom:true}                     // 同时抓 DOM 与 canvas，用于 UI 检查
viewer.diff {a:"play.capture:finish", b:"viewer:final", tolerance:0.03}   // Viewer 与内核渲染偏差
release.export {target:"web-replay", from:"replay_01"}            // 【提案】只读回放包：scene + 逐 tick 快照流 + 资产，无需 daemon
test.run {spec:"tests/viewer_smoke.hephspec.json"}
check.run {profile:"standard"}
```

**③ 确定性验证与 hephspec**（`tests/viewer_smoke.hephspec.json` 摘要）

```jsonc
{
  "formatVersion": 1,
  "name": "Web Viewer 冒烟：连接、渲染、单步",
  "tags": ["viewer", "web"],
  "scene": "scenes/main.scene.json",
  "setup": { "seed": 1, "audio": "null", "render": "auto", "viewer": { "browser": "chromium-headless", "url": "auto" } },
  "steps": [
    { "id": "connected", "do": "assert", "expect": { "viewer": { "ws": "open", "withinMs": 3000 } } },
    { "id": "frame", "do": "assert", "expect": { "viewer": { "canvasNonBlank": true, "entityCount": ">=4" } } },
    { "id": "step10", "do": "viewerCommand", "cmd": "step", "ticks": 10 },
    { "id": "tick_sync", "do": "assert", "expect": { "expr": "viewer.tick == sim.tick" } }
  ],
  "asserts": [
    { "id": "no_console_errors", "console": { "level": "error", "count": 0 } },
    { "id": "viewer_vs_kernel", "viewerDiff": { "against": "finish", "maxMeanDelta": 0.03 } }
  ],
  "budget": { "timeoutS": 60 }
}
```

- `viewer` / `viewerCommand` / `viewerDiff` 均为 **hephspec 扩展提案**；浏览器端断言由 daemon 通过 Playwright 驱动（无头 Chromium，WebGL via SwiftShader），属 `check.run` 的 `full` 档，默认 `standard` 档不强依赖浏览器以保持离线与速度。
- 关键边界：`viewer_vs_kernel` 只是**一致性提示**（`warn` 级），不用于判定游戏正确性。

**④ Three.js 实时预览效果**

- 页面加载 → 1 s 内连上 WS → 渲染首帧；顶栏显示 `rev`、`tick`、`seed`、`digest`（前 8 位）。
- Agent 的每次写入，Activity 流实时出现并伴随视口中被改实体的光标跟随（呼应 [architecture/10](../architecture/10-editor-workflow.md) 的"光标跟随"）。
- 导出的 `web-replay` 页：只读，时间轴可拖动，所有 tick 的状态从预录制快照流读取，页面体积受 `heph.policy.json` 的 `budgets.packageMb.web` 约束。

---

## 2. 三个标准示例项目

> 三个示例都必须满足：**clone 后 `heph test --project <dir>` 可零网络运行**；所有资产为随仓库的程序化/CC0 占位（几何体、纯色、生成的图集），并带 `LICENSES.md`；README 开头不再写"不可运行"，改为"最小可运行示例（Tier-0 资产）"。

### 2.1 `examples/kart-demo`（3D 载具竞速；兼容现有文件并补齐可运行数据）

**原则**：现有 5 个文件**不做破坏性改动**（`heph.project.json`、`heph.policy.json`、`scenes/main.scene.json`、`behaviours/course_timer.ts`、`tests/course_timer.hephspec.json` 的字段与语义保持，仅在需要时做**加法**）；补齐其引用但缺失的数据。

| 路径 | 状态 | 内容 / 补齐点 |
|---|---|---|
| `heph.project.json` | 现有 | 保持；将 `net.enabled` 在最小示例中视为可选（运行时若无网络后端则降级），并新增 `render.mode:"3d"`（加法字段）与 `viewer` 段（见 §3.3） |
| `heph.policy.json` | 现有 | 保持；`network.providers:["local"]` 已满足离线 |
| `input/actions.json` | **补** | 动作：`accelerate`(axis1)、`brake`(axis1)、`steer`(axis1)、`drift`(button)、`reset`(button)、`pause`；绑定预设 `keyboard_mouse`、`gamepad_xbox`、`touch_landscape` |
| `prefabs/player_kart.prefab.json` | **补** | 与场景内 `PlayerKart` 同构（引用 `behaviour` 与摄像机子实体 `ChaseCam`） |
| `assets/` | **补** | Tier-0 占位：`mesh/kart_body`（盒体+轮子的程序化 glTF）、`mesh/gate_arch`（程序化拱门，需匹配场景里的 `asset:mesh/gate_arch@9a1b2c3d` 内容哈希——实现时由 `assets.*` 生成并**回填哈希**，而不是改场景引用语义）、`material/gate_frame`、`material/gate_frame_finish` |
| `world/main.world.json` | **补** | 最小世界：平地 + 样条赛道（长度约 200 m，起点 z=-20，终点 z=180，与现有门坐标一致）+ 护栏碰撞 |
| `ui/` | **补** | `ui/hud.screen.json`（速度、计时、圈数；所有文本走 `locales/`，避免触发策略里的 `ui-hardcoded-text: error`） |
| `locales/en.json`、`locales/zh-CN.json` | **补** | HUD 与暂停菜单文本 |
| `audio/events.json` | **补** | 引擎、漂移、过线；`audio:"null"` 后端下仅事件断言 |
| `tests/smoke.inputs.json` | **补** | `heph.project.json` 的 `export.smoke.inputs` 引用的冒烟输入（120 tick 加速） |
| `tests/course_timer.hephspec.json` | 现有 | 保持 |
| `tests/checkpoint_order.hephspec.json` | **新（可选 P1）** | 对应 §1.1 |
| `viewer/`（可选） | **新** | 不放页面源码，仅放 `viewer.config.json`（默认相机、叠加层预设；见 §3.3） |
| `README.md` | 更新 | 说明 Tier-0 可运行；列出 `heph test`/`heph serve`/`heph viewer` 三条命令 |

建议新增 `LICENSES.md` 与 `.gitignore`（忽略 `.heph/cache`，保留 `.heph/history`、`.heph/evidence` 的约定见 [architecture/12](../architecture/12-data-and-project-format.md)）。

**验收**：`heph test --project examples/kart-demo` 通过 `course_timer`；`heph check --profile standard` 无 error；`heph export --target web --verify smoke` 能产出包。

### 2.2 `examples/platformer-2d`（2D 平台跳跃）

展示：2D 物理（`planar` 刚体、`side_scroll` 控制器）、Sprite 与序列帧、Tilemap、`Camera2D`（像素完美 + 跟随 + 死区 + 前瞻）、输入缓冲（`bufferMs`，土狼时间 `coyoteMs`）。

```
examples/platformer-2d/
├─ heph.project.json            # render.mode:"2d", render.pixel:{ppu:16, logicalSize:[320,180]}, sim.fixedHz:60
├─ heph.policy.json             # 与 kart-demo 同构；预算 frameMs 8，packageMb.web 10
├─ input/actions.json           # move(axis2) jump interact pause；keyboard/gamepad/touch_landscape 预设
├─ scenes/
│  ├─ level1.scene.json         # Player、Camera2D、MovingPlatform、Coin×5、Door、KillZone、Checkpoint
│  └─ menu.scene.json           # 标题菜单（UI only）
├─ tilemaps/
│  ├─ level1.tilemap.json       # 图层：background / ground(含碰撞层) / decor / objects
│  └─ tileset_grass.tileset.json# 图集引用 + 每瓦片碰撞/标签/自动瓦片位掩码
├─ prefabs/
│  ├─ player.prefab.json        # sprite + collider(capsule) + rigidBody{planar} + character{controller:"side_scroll"}
│  └─ coin.prefab.json
├─ behaviours/
│  ├─ player_feel.ts            # coyote time / jump buffer / variable jump height
│  ├─ mover.ts                  # 运动学往复平台（携带乘客）
│  ├─ coin.ts                   # 收集 → coin.collected；5 个 → door.opened
│  └─ checkpoint.ts
├─ assets/
│  ├─ atlas/tiles.png + tiles.atlas.json      # 程序化像素图集（16×16 瓦片，带 meta 与 LICENSE）
│  ├─ atlas/player.png + player.atlas.json    # idle/run/jump/fall 序列帧
│  └─ anim/player.anim2d.json   # 状态机：idle↔run↔jump↔fall，帧率与事件
├─ ui/hud.screen.json           # 硬币计数、生命
├─ locales/en.json, zh-CN.json
├─ audio/events.json
├─ tests/
│  ├─ smoke.inputs.json
│  ├─ jump_height.hephspec.json            # 跳跃高度与土狼时间窗口
│  ├─ moving_platform_carry.hephspec.json  # 见 §1.2
│  ├─ coins_open_door.hephspec.json
│  ├─ tilemap_collision.hephspec.json      # 瓦片碰撞：不穿墙、单向平台
│  └─ pixel_camera.hephspec.json           # 整数缩放与像素对齐
├─ viewer/viewer.config.json    # 默认 orthographic，pixelPerfect:true
└─ README.md
```

关键字段示例（`heph.project.json` 增量字段，**提案**，需同步 `project.schema.json`）：

```jsonc
{
  "render": { "mode": "2d", "tier": "A", "pixel": { "ppu": 16, "logicalSize": [320, 180], "scaleMode": "integer", "filter": "nearest" } },
  "sim": { "fixedHz": 60, "determinism": "strict", "physics": { "dimension": "planar", "gravity": [0, -28] } },
  "player": { "prefab": "prefabs/player.prefab.json", "controller": "side_scroll" }
}
```

`Camera2D` 组件字段（**提案**）：`{ "mode": "pixelPerfect|smooth", "ppu": 16, "follow": "uid", "deadzone": [w,h], "lookahead": 2, "bounds": [x0,y0,x1,y1], "shake": {"reduceMotion": true} }`。屏幕震动遵循 [architecture/07](../architecture/07-audio-ui-2d-input.md) §5 的 `reduceMotion`。

**验收**：5 个规格全通过；黄金图 `level1_frame0` 在 `tolerance ≤ 0.002`；`pixel_camera` 断言整数缩放；`digest` 双跑一致。

### 2.3 `examples/xr-spatial-lab`（VR / AR / MR 空间实验室）

展示：`XRRig`（头显 + 双控制器 + 双手）、空间锚点（`xrAnchor`）、抓取交互（`xrInteractable`）、**WebXR 透视（MR）**与**桌面模拟模式**，以及舒适度设置（传送/平滑移动、暗角、快速转向）。

```
examples/xr-spatial-lab/
├─ heph.project.json            # render.mode:"xr", xr:{ modes:["vr","ar","mr","sim"], reference:"local-floor", features:[...] }
├─ heph.policy.json             # verification.release 增 "xr.comfort"；deny "export.run:release" 保留
├─ input/actions.json           # xr 动作：select(grip/trigger) squeeze teleport turn menu；sim 预设：keyboard_mouse_xr、gamepad_xr
├─ scenes/
│  ├─ lab.scene.json            # XRRig、Table、Cube_A/B/C、WallAnchor、Lamp、Room(虚拟房间，用于 VR 与 MR 降级)
│  └─ lobby.scene.json          # 模式选择（VR / MR / 桌面模拟）
├─ prefabs/
│  ├─ xr_rig.prefab.json        # xrRig + 子实体 Head、LeftController、RightController、LeftHand、RightHand
│  ├─ grabbable_cube.prefab.json
│  └─ spatial_anchor.prefab.json
├─ behaviours/
│  ├─ xr_grab.ts                # 抓取状态机：hover → grab → hold → release(throw)
│  ├─ anchor_snap.ts            # 进入锚点半径 → 对齐 → anchor.placed
│  ├─ xr_locomotion.ts          # 传送 / 平滑移动 / 快速转向，含暗角
│  └─ mr_adapter.ts             # 透视可用性检测；不可用降级为虚拟房间
├─ assets/                      # Tier-0 程序化：cube、table、room、锚点标记；手模型为简化骨架
├─ ui/
│  ├─ world_menu.screen.json    # 世界空间 UI（`uiScreen` 的 worldSpace 变体，提案）
│  └─ hud_sim.screen.json       # 仅 sim 模式显示：头显/手位姿调试
├─ locales/en.json, zh-CN.json
├─ tests/
│  ├─ grab_and_place.hephspec.json       # 见 §1.3
│  ├─ mr_passthrough_fallback.hephspec.json
│  ├─ anchor_persist.hephspec.json       # 会话内锚点持久；不支持时回落
│  ├─ locomotion_comfort.hephspec.json   # 角加速度、暗角触发
│  └─ sim_input_replay.hephspec.json     # 记录 sim pose → 回放 digest 稳定
├─ viewer/viewer.config.json    # 默认 sim；允许 immersive-vr / immersive-ar；叠加层：anchors、grab radius、comfort
└─ README.md                    # 含真机验证清单（Quest 3 / Pico / Apple Vision Pro Safari 的差异备注）
```

**组件草案（提案，需 ADR）**

| 组件 | 关键字段 | 说明 |
|---|---|---|
| `xrRig` | `mode: auto\|vr\|ar\|mr\|sim`、`reference: local\|local-floor\|bounded-floor\|viewer`、`features[]`、`height`、`locomotion` | 唯一根；`auto` 按设备能力选择；`sim` 为桌面模拟 |
| `xrController` | `hand: left\|right`、`profile: auto`、`ray: {length, visible}`、`actions` | 位姿由 `InputFrame` 提供 |
| `xrHand` | `hand`、`joints: 25`、`fallbackToController: true` | 无手部追踪则回退控制器 |
| `xrAnchor` | `kind: world-fixed\|spatial\|plane\|image`、`persist: none\|session\|device`、`fallback` | 不支持的 kind → `fallback` 并发事件 |
| `xrInteractable` | `grab: hand\|controller\|hand-or-controller`、`snap`、`throwable`、`twoHanded`、`hoverHighlight` | 与 `rigidBody` 配合 |
| `uiScreen.worldSpace` | `pos/rot/size`、`followHead`、`billboard` | 世界空间 UI |

**确定性处理**：XR pose 视为输入（`InputFrame.xr`），在 tick 起点采样并写入回放；渲染预测（延迟补偿）只影响呈现，**不进状态哈希**，与 [architecture/10](../architecture/10-editor-workflow.md) §1 对"视图状态不进修订/哈希"的原则一致。

**验收**：5 个规格全通过（均在 `xrMode:"sim"` 下）；`xr.check {profile:"comfort"}` 无 error；Viewer 能以 sim 打开，在支持的浏览器能进入 immersive-vr/ar。

---

## 3. Web Viewer / Studio Lite 规格（Vite + Three.js）

### 3.1 定位与形态

| 形态 | 说明 | 依赖 daemon |
|---|---|---|
| **Web Viewer（Live）** | 浏览器里的实时预览 + 只读/轻编辑；Agent 与人类共看 | 是（WS） |
| **Studio Lite** | 在 Viewer 上加检查器、Activity 流、Agent 调试台、时间轴；**不是**完整 Heph Studio | 是 |
| **Web Replay（只读）** | 无 daemon 的分享页，读取回放包 | 否 |
| **Embed** | 作为 `<heph-viewer>` 自定义元素嵌入第三方页面 | 可选 |

【设计】**Viewer 是呈现适配层**：它把 sim-core 的快照流画到 Three.js；不执行游戏规则；不在浏览器里跑第二份 `sim-core`（避免漂移）。P2 后可评估 WASM 版 sim-core 做离线回放（承接 [product/03](03-personas-and-scenarios.md) 剧本 H 的"Web 形态在 P2 之后评估"）。

### 3.2 包结构（可直接开工）

```
packages/
├─ @heph/viewer-core/           # 与 UI 无关：协议客户端、场景镜像、渲染适配（Three.js）
│  ├─ src/protocol/             # WS 客户端、消息类型、重连、背压
│  ├─ src/mirror/               # SceneMirror：scene.read 初始化 + 修订增量 + tick 快照
│  ├─ src/render/               # three-adapter：实体→Object3D；材质/灯光/相机映射
│  ├─ src/overlay/              # 叠加层插件（trajectory/colliders/triggers/anchors/...）
│  ├─ src/xr/                   # WebXR 会话、sim 模式、控制器/手
│  ├─ src/capture/              # 取帧、哈希、与内核图对比
│  └─ src/index.ts
├─ @heph/viewer-ui/             # Studio Lite UI（Lit 或 signals，不绑重型框架，与 architecture/10 一致）
│  ├─ panels/ outliner / inspector / activity / console / timeline / evidence / xr-debug
│  └─ theme/
└─ apps/heph-viewer/            # Vite 应用壳（index.html、main.ts、vite.config.ts）
```

- 技术栈：`vite` ≥ 5、`three`（固定到锁定版本，如 r16x+，保留 `three/examples/jsm` 的 `GLTFLoader`、`KTX2Loader`、`DRACOLoader`、`XRControllerModelFactory`、`XRHandModelFactory`）、TypeScript strict、`vitest`、`playwright`（e2e）。
- 构建：`vite build` 产出静态站点；`heph viewer build` 将其拷贝为 `dist/viewer/` 并随 `export.run {target:"web"}` 打包（可选）。

### 3.3 配置：`viewer/viewer.config.json`

```jsonc
{
  "formatVersion": 1,
  "connect": { "ws": "auto", "token": "env:HEPH_VIEWER_TOKEN", "reconnect": { "maxMs": 10000 } },
  "camera": { "default": "orbit", "presets": ["chase", "top", "free"], "fov": 60, "near": 0.1, "far": 2000 },
  "ortho": { "pixelPerfect": false, "ppu": 16 },
  "overlays": { "default": ["triggers", "colliders"], "available": ["trajectory", "wheels", "navmesh", "anchors", "grabRadius", "comfort"] },
  "xr": { "modes": ["sim", "immersive-vr", "immersive-ar"], "defaultMode": "sim", "requiredFeatures": ["local-floor"], "optionalFeatures": ["hand-tracking", "anchors", "plane-detection", "hit-test"] },
  "render": { "pixelRatioMax": 2, "shadows": "auto", "tonemap": "agx", "colorSpace": "srgb" },
  "budget": { "targetFps": 60, "maxDrawCalls": 1500 }
}
```

### 3.4 传输协议（Viewer ↔ daemon）

- 传输：`ws://127.0.0.1:<port>/viewer`（默认仅回环地址；非回环必须启用 token 并在 `heph.policy.json` 的 `permissions.network` 显式允许）。
- 消息为 JSON（元数据）+ 二进制帧（快照/资产）。沿用 [agent/01](../agent/01-agent-protocol.md) 的命令信封，Viewer 作为 `role: viewer` 默认**只读**；升级为 `editor` 需 daemon 侧确认。

**服务端 → Viewer**

| 消息 | 载荷 | 说明 |
|---|---|---|
| `hello` | `{protocol, projectId, revision, simContract, caps}` | 握手 |
| `scene.init` | `{sceneId, entities[], environment, assets[]}` | 初始镜像（来自 `scene.read`） |
| `revision` | `{rev, diff, intent, actor}` | 修订增量（驱动 Activity 流与光标跟随） |
| `snapshot` | 二进制：`{tick, entities:[uid, pos, rot, scale, flags]…, events[]}` | 每 N tick；可配置 `rate`（默认 30 Hz，插值到 60 fps） |
| `watch` | `{key, value}` | `ctx.debug.watch` 的值 |
| `event` | `{tick, name, data}` | 游戏事件（如 `race.started`） |
| `diag` | `{level, rule, pointer, message}` | 诊断（`check.run` 结果实时推送） |
| `capture.ready` | `{label, tick, path, hash}` | 内核渲染图可用 |

**Viewer → 服务端**

| 消息 | 说明 | 权限 |
|---|---|---|
| `subscribe {topics, rate}` | 订阅 | viewer |
| `play.control {action: pause\|resume\|step\|seek, ticks?, tick?}` | 暂停/单步/拖时间轴（`seek` 通过重放到该 tick 或读已录快照） | viewer（会话属人类时）|
| `play.input {...}` | 注入输入（含 `xr` 位姿） | editor |
| `cmd {op,args,ifRevision}` | 写命令（拖动实体等，松手时提交一条） | editor |
| `viewer.snapshot` | 上传 canvas 截图（用于证据 `source:"viewer"`） | viewer |

**背压**：服务端按客户端 ack 的 `tick` 丢帧（保最新）；Viewer 帧率低时下调 `rate`，不阻塞 sim。

### 3.5 坐标、单位与映射约定

- 引擎坐标系：右手系，Y 向上，前向 -Z（与场景 `rot [0,0,0,1]` 车头朝向、门沿 z 轴布置一致），单位米；Three.js 同为右手系 Y-up，**无需翻转**；四元数顺序 `[x,y,z,w]` 相同。
- 2D：`Planar` 轴映射到 XY（[architecture/07](../architecture/07-audio-ui-2d-input.md) §3），Viewer 用 `OrthographicCamera`，`1 world unit = ppu 像素`。
- 颜色：材质 `baseColor` 视为 sRGB；`renderer.outputColorSpace = SRGBColorSpace`；色调映射 `AgXToneMapping`（对应项目 `tonemap:"agx"`）。
- 实体映射：`mesh` → `Mesh`（glTF 经 `GLTFLoader`，`KHR_materials_*` 优先）；`light` → `DirectionalLight/PointLight/SpotLight`；`camera` → `PerspectiveCamera`；`sprite` → `Sprite`/`InstancedMesh`；碰撞体 → 线框叠加（`LineSegments`）；`environment.sun` → 方向光 + `Sky`；`fog.density` → `FogExp2`。
- **保真度声明**：Viewer 对材质/着色器/后处理是**近似**（PBR 近似，不含引擎自定义着色图）；`viewer.diff` 用于度量偏差。对 Agent 提供 `viewer.fidelity` 能力位：`{shaders:"approx", shadows:"approx", post:"basic"}`，避免 Agent 因预览差异误判画面。

### 3.6 界面规格（Studio Lite 布局）

```
┌ 顶栏：项目名 · rev N · tick T · seed · digest · 连接状态 ●  | 模式 [Live|Replay|XR-Sim] | 相机 | 叠加层 ▾ ┐
├ 左栏（可折叠）          ┬ 视口（Three.js canvas）                 ┬ 右栏（标签页）               ┤
│ Outliner（场景树）      │  - 选择高亮 / gizmo（仅 editor）        │ Inspector（组件字段）        │
│ 资产（缩略图）          │  - 叠加层、HUD 调试文字                  │ Agent 调试台（见 §3.7）      │
│                         │  - XR 虚拟头显/手柄模型（sim）           │ Evidence / Diagnostics       │
├ 底栏：Timeline（tick 滑块 + 事件标记 + digest 条 + 录制/回放）  ┴ Console（watch / events / logs）  ┤
└─────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**交互表**

| 区域 | 操作 | 行为 | 命令/消息 |
|---|---|---|---|
| Outliner | 点击实体 | 选中并在视口高亮；Inspector 显示组件 | 本地视图状态（不进修订） |
| Outliner / 视口 | 拖动实体（editor） | 本地乐观预览；松手提交单条命令；冲突提示 | `cmd entity.set` + `ifRevision` |
| Inspector | 改字段（editor） | 校验失败内联显示 `error.hint`/`fix` | `entity.set` |
| 视口 | 轨道/平移/缩放；`F` 聚焦选中；`1/2/3` 切相机预设 | 视图状态 | — |
| Timeline | 拖动 | seek 到 tick（只读回看，不改世界）；"从此分叉"按钮在沙箱创建分叉会话 | `play.control seek` / 分叉 |
| Timeline | 空格 / `.` / `,` | 暂停恢复 / 前进 1 tick / 后退 1 tick（后退用快照） | `play.control` |
| Activity | 点击一条 | 视口定位并闪烁相关实体；显示 diff；"撤销"仅 editor | `revert` |
| Console | 过滤 `watch:`、`event:`、`diag:` | 实时 | 订阅 |
| 叠加层菜单 | 勾选 | 本地视图状态 | — |
| XR 面板 | 切换 Sim / VR / AR；"进入 XR"按钮 | 用户手势触发 `requestSession`（浏览器要求） | `viewer.xr_session` |

### 3.7 Agent 调试台（Agent Debug Console）

目的：让**人类**看清 Agent 在做什么，让**Agent**拿到比"看截图"更可靠的调试数据。

面板：

1. **Activity 流**：按时间统一排序显示 Agent / 人类的命令（`rev`、`actor`、`intent`、`claims`、`diff 摘要`、耗时）。支持过滤 `actor`、`op`、`status`。
2. **Claims 看板**：每个 `claims`（如 `spec.passes`、`check.clean`）的状态 `pending/discharged/failed`，点击跳到对应证据（`evidence.get`）。
3. **Verification 面板**：最近一次 `check.run` / `test.run` 的结果；失败时显示首次失败 tick、期望值与实际值，点击 → Timeline 跳到该 tick 并冻结。
4. **Watch 与事件**：`ctx.debug.watch` 的值曲线（如 `race.elapsedS`）；事件列表与时间轴标记。
5. **Digest 条**：每 N tick 的状态指纹；双跑不一致处标红（定位首个分叉 tick）。
6. **Viewer vs Kernel**：并排显示 Three.js 预览与内核 `play.capture`，显示差异热力图与保真度提示。
7. **XR 调试（仅 xr 项目）**：头显/手位姿数值、`xrAnchor` 状态与 `fallback` 触发、舒适度指标（角加速度、帧间隔）。
8. **Agent 可读 API**：以上数据同样通过 `viewer.snapshot {withDom:true}` 和 `play.query` 给 Agent 提供**结构化**输出（JSON：选中实体、叠加层状态、画面非空检查、可见实体列表），Agent 不必依赖像素。

### 3.8 性能与质量预算（Viewer）

| 项 | 目标 |
|---|---|
| 首帧（本地） | ≤ 1.5 s（kart-demo Tier-0 资产） |
| 帧率 | ≥ 60 fps @ 1k 可见实体（`InstancedMesh` 合批、对象池、增量更新） |
| 快照带宽 | 默认 ≤ 1 MB/s（量化位姿：位置 16 位定点、旋转 smallest-three 压缩） |
| 内存 | 资产纹理使用 KTX2 + mipmap；Viewer 内存 ≤ 512 MB（Tier-0） |
| XR | 90 fps 目标（设备决定）；XR 下关闭重叠加层；Sim 模式 60 fps |
| 可访问性 | Studio Lite 全键盘可达；对比度 ≥ 4.5:1；`prefers-reduced-motion` 时关闭光标跟随动画与闪烁（闪烁频率 ≤ 3 Hz，呼应 [architecture/07](../architecture/07-audio-ui-2d-input.md) §5） |
| 安全 | 默认回环；token；不执行来自 daemon 的任意 JS；资产经内容哈希校验；遵守 `redact` 规则（日志中隐藏密钥与用户路径） |

### 3.9 WebXR 适配细节

- **能力探测**：`navigator.xr?.isSessionSupported('immersive-vr' | 'immersive-ar')`；不支持 → sim。需要 HTTPS 或 `localhost`（Viewer 开发服务器默认 `localhost`；远程设备测试用 `vite --host` + 本地证书，并在 `heph.policy.json` 里显式允许）。
- **参考空间**：优先 `local-floor`；失败回退 `local`，并向引擎上报 `xr.reference.fallback`。
- **输入**：每帧读取 `XRFrame` 的 pose → 经量化与时间戳写成 `InputFrame.xr` 发送；daemon 在下一 tick 起点采样。网络延迟下 Viewer 做**视觉预测**（只用于画面，不影响 sim）。
- **手与控制器**：`XRHandModelFactory` 与 `XRControllerModelFactory`；无手追踪 → 控制器；二者皆无 → gaze + 点击（`transient-pointer`）。
- **MR 透视**：`immersive-ar` 会话下，`scene.background = null`，`renderer.setClearAlpha(0)`；`environmentBlend` 读取后上报；不支持 `plane-detection` / `anchors` 则触发项目的 `fallback`。
- **锚点**：`XRAnchor` 创建成功 → 引擎实体 `xrAnchor.state = tracked`；丢失 → `limited`；不可用 → `fallback` 的 `world-fixed`。
- **舒适度**：平滑转向默认关闭；快速转向 30°；移动时暗角；加速度上限由 `xr.check` 的 `comfort` 档校验。
- **会话启动门**：`requestSession` 必须由用户手势触发；Agent 无法"自动进入头显"，调试台给出二维码/链接由人类在设备上打开。

### 3.10 测试与验收矩阵（Viewer）

| 层 | 工具 | 覆盖 |
|---|---|---|
| 单元 | `vitest` | 协议解码、量化/反量化、坐标映射、SceneMirror 增量 |
| 组件 | `vitest` + `@testing-library` | 面板交互、过滤、键盘可达 |
| 渲染回归 | `playwright` + 无头 Chromium | 黄金图（Viewer 渲染自己的基线）、`canvasNonBlank`、与内核图的偏差上限（warn 级） |
| 协议契约 | 自动化 | daemon 与 Viewer 共用 schema（`docs/specs/schemas` 扩展 `viewer.schema.json`），双向校验 |
| XR | Sim 模式的脚本化 pose 回放；WebXR Emulator 扩展（人工） | 抓取、锚点、降级 |
| 真机 | 清单化（README） | Quest / Pico / Vision Pro Safari；只作为 `release` 的人工验收闸 |

---

## 4. 与既有设计的衔接与待决事项

### 4.1 需要新增/修改的既有文档（本任务未修改，仅列清单）

| 文档 | 建议修改 |
|---|---|
| `architecture/04-rendering.md` | 增加 Web 呈现目标（Three.js 适配）与 XR 渲染（立体、注视点渲染、延迟补偿）章节 |
| `architecture/07-audio-ui-2d-input.md` | 输入章节增加 `InputFrame.xr`；2D 章节补 `Camera2D`、`sprite` 组件、像素相机字段 |
| `architecture/10-editor-workflow.md` | 增加 Studio Lite / Web Viewer 形态，与 §3 对齐 |
| `architecture/11-build-export-platforms.md` | 增加 `web-replay` 导出目标、Viewer 打包 |
| `agent/02-tool-catalog.md` | 新增 `viewer` / `xr` / `world2d` 工具包（及 token 估算） |
| `specs/schemas/*` | `project.schema.json`（`render.mode`、`render.pixel`、`xr`）；`hephspec.schema.json`（`xrPose`、`viewerCommand`、`capture`、`golden`、`via`）；新增 `viewer.schema.json`、`viewer.config.schema.json` |
| `adr/` | 新 ADR：`Viewer 是呈现适配层而非第二份 sim`；`XR pose 作为 InputFrame 输入`；`Viewer 证据不得单独 discharge claims` |

### 4.2 关键决策与取舍

1. **不在浏览器跑第二份 sim**：牺牲离线交互，换取零漂移；离线仅回放（快照流）。
2. **XR 真机验证放在发布闸**：默认流水线只依赖 sim，保证 CI 与 Agent 可闭环。
3. **Viewer 保真度是近似**：用 `viewer.diff` 与 `fidelity` 能力位显式承认差异，避免"预览好看 = 正确"的误判。
4. **新增 hephspec 步骤要克制**：`xrPose`、`viewerCommand` 等只在对应模态启用，核心步骤集（`input`/`waitUntil`/`assert`/`drive`/`capture`）保持稳定。

### 4.3 未决问题（交总协调者）

- **Q1**：`xrRig` 是否作为内建组件，还是插件（`plugins[]`）提供？建议内建，因 `InputFrame`、回放、`rollback` 都需要它。
- **Q2**：2D 组件名（`sprite`、`tilemap`、`camera2d`）是否进入 `heph://schema/components` 核心清单？
- **Q3**：Viewer 的 `seek` 向后能力取决于快照保留策略，默认保留多少 tick（建议 3600 tick = 60 s 环形缓冲 + 手动录制）？
- **Q4**：`viewer` 工具包是核心 30 外的新包，还是并入 `editor` 包（9 工具）？建议独立包，避免常驻上下文增长。
- **Q5**：`kart-demo` 的 `net.enabled: true` 在无网络后端的最小可运行版本里如何处理（建议运行时降级为 `offline` 并给 `info` 诊断）。

### 4.4 实施顺序（建议）

1. **P0**：kart-demo 补齐 Tier-0 数据 + `heph test` 通过；`viewer-core` 协议与 `scene.init`/`snapshot` 渲染（3D）。
2. **P1**：Studio Lite 面板（Outliner、Inspector、Activity、Timeline）；`platformer-2d` 与 2D 像素相机；`viewer.diff`。
3. **P2**：`xr-spatial-lab` + Sim 模式 + WebXR 会话；`xr.check`；`web-replay` 导出。
4. **P3**：真机清单与舒适度评测；Embed 自定义元素；评估 WASM sim 的离线交互。
