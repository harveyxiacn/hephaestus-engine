# 架构 13 · XR 空间引擎与 Web Three.js 桥接

> 状态：设计草案 · 2026-12-17 · 仅设计，未实现
> 关联 ADR：[0008 XR 空间输入与 Three.js 桥接](../adr/0008-xr-spatial-and-threejs-bridge.md)、[0001 Rust 内核 + wgpu](../adr/0001-rust-core-wgpu.md)、[0002 确定性契约](../adr/0002-determinism-contract.md)
> 关联文档：[architecture/01 系统总览](01-system-overview.md) §6–§7 · [architecture/02 确定性内核](02-deterministic-kernel.md) · [architecture/04 渲染](04-rendering.md) · [architecture/07 输入](07-audio-ui-2d-input.md) §4 · [architecture/08 网络](08-networking.md) · [architecture/11 构建导出](11-build-export-platforms.md) · [specs/01 Query API](../specs/01-query-api.md)
> 约定：【设计】Hephaestus 的选择；【目标】待基准验证的量化目标；【推断】基于公开平台规范的判断。

---

## 0. 一句话

**一个确定性世界，五种呈现（2D / 3D / VR / AR / MR），两类渲染客户端（wgpu 原生渲染器与 Three.js 网页渲染器）。**
XR 设备与浏览器只是"更复杂的输入设备 + 更复杂的显示器"：位姿、手势、凝视、真实世界感知结果，在进入 `sim-core` 之前被**量化为 `XRInputFrame`**，此后一律是可录制、可回放、可无头合成的数据；立体渲染、透视合成、重投影、手部网格、光照估计永远留在 `cosmetic` 域。Three.js 是 Hephaestus 状态的**只读投影器**和**输入采集器**，永远不是权威。

---

## 1. 目标、非目标与分期

### 1.1 目标（按优先级）

1. **确定性不被 XR 打破**：同一 `XRInputFrame` 序列 + 同一修订 + 同一引擎版本 → 逐 tick 相同摘要；XR 玩法可以 `replay verify`、可以冻结为 `.hephspec`、可以在**没有头显**的 CI 里由合成设备驱动。
2. **一套项目跨呈现形态**：同一场景可在桌面 3D、浏览器、VR 头显、AR 手机、MR 透视头显中运行；差异由 `presentation` 配置与能力协商决定，而不是分叉代码。
3. **原生与浏览器两条抽象对齐**：OpenXR（原生）与 WebXR（浏览器）映射到同一个 `XrBackend` 契约与同一套组件/动作命名。
4. **Web 生态接入**：Web 开发者可以把 Hephaestus 的确定性模拟嵌进已有的 Three.js 应用（或反过来，用 Three.js 给 Hephaestus 世界做网页渲染与 WebXR 呈现），无需改动模拟代码。
5. **Agent 可验证**：XR 交互、舒适度、可达性、空间 UI 可读性都有结构化读数和规则码，进入 [agent/03](../agent/03-verification-stack.md) 的证据包。

### 1.2 非目标（v1）

- 不做自研 XR 运行时/合成器（重投影、ASW、畸变校正交给 OpenXR runtime 或浏览器）。
- 不承诺原始相机画面（raw camera access）进入游戏逻辑；不做 SLAM 自研。
- 不承诺 visionOS 原生（RealityKit / 非 OpenXR）；visionOS 仅经 Safari WebXR 尽力支持。
- Three.js 桥接**不**翻译任意自定义 WGSL 着色器，**不**在 JS 侧运行任何物理/玩法（不引入 cannon/rapier-js 作为权威）。
- 不把 Three.js 作为 Heph Studio 的主视口（Studio 仍是 wgpu 视口；Three.js 用于网页预览/嵌入/WebXR）。

### 1.3 分期（与 [delivery/01](../delivery/01-roadmap-milestones.md) 对齐的建议）

| 能力 | 阶段 | 出口条件（摘要） |
|---|---|---|
| `XRInputFrame` 类型、量化器、`SimBackend`（合成设备）、桌面 XR 模拟模式 | **P1** | 无头 CI 中由脚本化位姿驱动"按按钮开门"规格通过；跨四平台摘要一致 |
| `@heph/three-bridge` 只读同步（WebSocket 实时 + HTTP 轮询）、2D 正交 / 3D 透视、插值、拾取 | **P1** | 桥接一致性测试（refraster vs Three.js 物体 ID 覆盖率差 ≤ 5%） |
| `heph-wasm` + Three.js 嵌入（`transport: "wasm"`）、`web-three` 导出目标 | **P2** | 浏览器内 digest 与原生一致；导出自检通过 |
| WebXR VR（`VRButton`）：6DoF 头显、手柄、手部追踪 | **P2** | Quest 浏览器 / Chrome 桌面 + WebXR 模拟器跑通 `xr-smoke` 规格 |
| WebXR AR（`ARButton`）：hit-test、anchors、plane-detection、dom-overlay | **P2/P3** | Android Chrome AR 冒烟；录制的 AR 会话在 CI 回放一致 |
| OpenXR 原生（Windows PCVR：SteamVR / Meta / 其他符合规范的 runtime）+ wgpu 立体渲染 | **P3** | `openxr-windows` 导出 72/90 Hz 帧预算达标 |
| MR 透视（passthrough）、场景网格、空间锚点持久化、眼动凝视交互 | **P3** | 透视 + 平面碰撞 + 持久锚点规格通过；凝视隐私策略门禁 |
| Android 独立头显（OpenXR on Android，Quest/Pico 类） | **Later / P4** | 视移动端整体排期 |

---

## 2. 统一空间模型

### 2.1 坐标与单位（零转换原则）

Hephaestus 已规定：**米、千克、秒；Y 向上、右手系、前向 −Z**（[architecture/03](03-simulation-physics-vehicles.md)）。这与 glTF 2.0、Three.js、WebXR、OpenXR 的约定**完全一致**，四元数分量顺序统一为 `(x, y, z, w)`。因此：

- 原生、WebXR、Three.js 三方之间**不做轴向翻转**，只做数值域转换（DF32/Fix32 ↔ 量化整数 ↔ 硬件 f32）。
- 2D 模式：世界平面为 XY（Z 为图层/排序深度），`pixelsPerUnit` 定义像素与米的比例（默认 100），像素完美相机在 cosmetic 侧做整数缩放与对齐（[architecture/07](07-audio-ui-2d-input.md) §3）。

### 2.2 参考空间与 `xrRig`

真实世界跟踪空间与游戏世界之间只有一个**确定性**的连接点：`xrRig` 实体。

```
world_from_head(显示用) = world_from_tracking(sim, xrRig.transform)  ×  tracking_from_head(设备, cosmetic 最新预测)
world_from_head(玩法用) = world_from_tracking(sim)                   ×  tracking_from_head(XRInputFrame, 量化)
```

| 参考空间（OpenXR / WebXR） | Heph `xrRig.space` | 用途 |
|---|---|---|
| `VIEW` / `viewer` | `viewer` | 头锁定内容（仅 cosmetic HUD） |
| `LOCAL` / `local` | `local` | 坐姿/驾驶舱（载具、飞行） |
| `LOCAL_FLOOR`（EXT）/ `local-floor` | `localFloor` | 默认站立体验 |
| `STAGE` / `bounded-floor` | `stage` | 房间尺度；边界多边形作为输入事件进入 sim |
| `unbounded`（WebXR）/ 平台扩展 | `unbounded` | 大空间 AR/MR |

- **移动（locomotion）在 sim 中进行**：传送、平滑移动、快速转向修改的是 `xrRig.transform`（sim-core 状态），因此可回放、可回滚、可联机。
- **重新居中 / 跟踪原点重置**（用户长按 Oculus 键、`reset` 事件）是 `XRInputFrame` 中的 `originEpoch` 递增事件，sim 据此决定是否补偿——而不是让平台悄悄改变世界。

### 2.3 呈现配置 `presentation`

项目清单新增（建议，最终以 `project.schema.json` 为准）：

```json
{
  "presentation": {
    "modes": ["3d", "vr", "mr"],
    "default": "3d",
    "xr": {
      "space": "localFloor",
      "requiredFeatures": ["local-floor"],
      "optionalFeatures": ["hand-tracking", "anchors", "plane-detection", "hit-test", "eye-gaze", "passthrough"],
      "handDetail": "joints",
      "comfort": { "snapTurnDeg": 30, "vignette": true, "seated": false },
      "desktopFallback": "simulator"
    }
  }
}
```

- `modes ⊆ {"2d","3d","vr","ar","mr"}`；场景可声明 `supportedModes` 子集。`check.run` 对每个声明的模式跑对应冒烟规格。
- `desktopFallback: "simulator"`：没有头显时自动进入**桌面 XR 模拟模式**（键鼠模拟头部与双手，见 §5.6），让人和 Agent 都能开发 XR 内容。

### 2.4 新增组件（sim-core 只存数据，渲染/平台解释）

| 组件 | 域 | 关键字段 | 说明 |
|---|---|---|---|
| `xrRig` | sim-core | `space`、`transform`、`heightOffset`、`originEpoch` | 跟踪空间 → 世界的唯一桥 |
| `xrHead` | sim-core（只读，由输入系统写） | `pose`、`tracked` | 当前 tick 的量化头部位姿 |
| `xrController` | sim-core（只读） | `hand: left\|right`、`gripPose`、`aimPose`、`profile`、`buttons`、`axes` | 与 OpenXR action / WebXR `XRInputSource` 对应 |
| `xrHand` | sim-core（只读） | 26 关节量化位姿 + 半径、`gestures` | 关节命名与 OpenXR `XR_EXT_hand_tracking` / WebXR Hand Input 一致 |
| `xrGaze` | sim-core（只读，需授权） | `ray`、`confidence`、`fixationTicks` | 眼动射线；未授权时组件不存在 |
| `spatialAnchor` | sim-core | `anchorId`、`state: pending\|tracked\|lost`、`pose`、`persistKey?` | 锚点；平台句柄不进入 sim |
| `anchoredTo` | sim-core | `anchorId`、`localTransform` | 实体挂到锚点 |
| `xrPlane` | sim-core | `planeId`、`label`、`pose`、`polygon[]`（量化）、`collider: bool` | 平面检测结果，可选生成静态碰撞体 |
| `xrSceneMesh` | sim-core（引用） | `meshId`、`blobHash`、`label`、`collider` | 场景网格，几何在旁路 blob |
| `spatialPointer` | sim-core | `source`、`ray`、`select`、`squeeze`、`hoverEntity` | 统一指针（§6.1） |
| `interactable` | sim-core | `grab: direct\|distance\|none`、`poke`、`gazeDwellTicks?`、`sockets[]` | 交互积木的目标 |
| `passthroughLayer` | cosmetic | `blend: opaque\|alphaBlend\|additive`、`opacity`、`occlusion: none\|depth\|planes` | MR 透视呈现 |
| `xrComfort` | cosmetic | `vignette`、`fadeOnTeleport` | 舒适度表现 |
| `worldPanel` | sim-core（布局）+ cosmetic（绘制） | `ppm`（每米像素）、`curvature`、`followMode` | 世界空间 UI（FR-H10），交互经 `spatialPointer` |

---

## 3. 分层架构

```
┌──────────────────────────────── 设备 / 浏览器（非确定性） ─────────────────────────────────┐
│ OpenXR runtime（SteamVR/Meta/Pico/…）  │  WebXR（XRSession/XRFrame）  │  合成设备 SimBackend │
└───────────────┬────────────────────────┴──────────────┬───────────────┴──────────┬────────┘
                │ xrLocateSpace / actions                │ XRFrame.getPose…         │ 脚本/回放
                ▼                                        ▼                          ▼
┌──────────────────────── heph-xr（平台域，HostF32，可依赖平台设施）────────────────────────┐
│ trait XrBackend { caps(); begin_session(); sample(tick_time) -> RawXrSample;               │
│                   fulfill(XrRequest) ; frame_views() -> [View]（仅渲染）; haptics(..) }    │
│ backends: openxr · webxr(wasm, web-sys) · three(经 @heph/three-bridge 的 JS 侧) · sim · null│
│ Quantizer：RawXrSample(f32) ──▶ XRInputFrame（整数，规范字节）                              │
└───────────────┬─────────────────────────────────────────────────────────┬────────────────┘
   XRInputFrame │（进入回放/网络/摘要）                       XrRequest 响应 │（作为后续输入事件）
                ▼                                                          │
┌──────────────────────── sim-core（DF32 / Fix32 / 整数）──────────────────┴────────────────┐
│ heph-spatial：XR 输入系统（写 xrHead/xrController/xrHand/xrGaze）· 手势识别器（确定性）      │
│               锚点/平面/网格注册表 · spatialPointer 射线拾取（用 heph-sim 碰撞） · 交互积木 │
│               XrRequest 出队（hitTest / anchor.create / anchor.persist / haptics）          │
└───────────────┬───────────────────────────────────────────────────────────────────────────┘
                │ 已提交 tick 状态（只读，COW）
                ▼
┌──────────────────────── cosmetic 渲染客户端（二选一或并存）────────────────────────────────┐
│ heph-render（wgpu）：立体 multiview、注视点渲染、透视合成层、深度遮挡、手部网格、晚锁存    │
│ @heph/three-bridge（Three.js）：WebGLRenderer/WebGPURenderer、renderer.xr、VR/ARButton     │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

### 3.1 Crate / 包落位（建议并入 [architecture/01](01-system-overview.md) §5）

| 单元 | 域 | 依赖约束 |
|---|---|---|
| `heph-spatial`（新 crate） | **sim-core** | 只依赖 `heph-math`、`heph-core`、`heph-sim`、`heph-schema`；禁 `f32/f64`、禁 I/O；包含 `XRInputFrame` 解码、手势识别、锚点/平面注册表、指针拾取、交互积木的 Rust 部分 |
| `heph-xr`（新 crate） | 平台 / cosmetic | 可依赖 `openxr`（feature `openxr`）、`web-sys` WebXR 绑定（feature `webxr`）；包含 `XrBackend`、量化器、`SimBackend`；**不得**被 sim crate 依赖 |
| `heph-render` 扩展 | cosmetic | 立体视图、`OVR_multiview` 等价（wgpu multiview）、透视层、注视点（平台支持时） |
| `heph-wasm` 扩展 | 平台 | 暴露 Bridge ABI（§7.4）与 WebXR 输入注入 |
| `@heph/three-bridge`（新 npm 包） | cosmetic（浏览器） | `three` 作为 peerDependency；子路径 `/ws` `/http` `/wasm` `/xr` `/2d` `/pick` `/debug` |
| `@heph/gameplay/xr`（TS 积木） | sim-core（脚本） | 抓取、戳按、传送、快速转向、插槽、双手操作、凝视停留 |

---

## 4. 平台能力映射

### 4.1 能力矩阵（【推断】基于 2026 年公开规范，实现期以能力探测为准）

| Heph 能力位 | OpenXR（核心 / 扩展） | WebXR（模块 / feature 描述符） | 进入 sim 的形式 |
|---|---|---|---|
| `xr.6dof` | 核心 `XR_REFERENCE_SPACE_TYPE_*` | `immersive-vr`、`local-floor`、`bounded-floor` | 头部位姿 |
| `xr.controllers` | Action 系统 + 交互配置文件 | Gamepads Module、`XRInputSource.profiles` | 按钮/轴/位姿 |
| `xr.hands` | `XR_EXT_hand_tracking` | `hand-tracking` | 26 关节 + 手势 |
| `xr.eyeGaze` | `XR_EXT_eye_gaze_interaction` | 无原始眼动；`transient-pointer`（如 visionOS 凝视 + 捏合，仅在 select 时给出射线） | 凝视射线（需授权） |
| `xr.passthrough` | `XR_FB_passthrough` 等厂商扩展；`environmentBlendMode` | `immersive-ar` + `environmentBlendMode` | 不进 sim（cosmetic） |
| `xr.planes` | `XR_EXT_plane_detection` / 厂商场景理解扩展 | `plane-detection` | 平面事件 |
| `xr.mesh` | 厂商场景网格扩展 | `mesh-detection` | 网格 blob 哈希 + 简化碰撞 |
| `xr.anchors` | `XR_EXT_spatial_anchor` 类 / 厂商空间实体扩展 | `anchors` | 锚点事件 |
| `xr.anchorPersist` | 厂商持久化扩展 | 持久锚点（部分浏览器） | `persistKey` 事件 |
| `xr.hitTest` | （平台射线查询扩展或用平面/网格本地求交） | `hit-test` | 请求/响应事件 |
| `xr.depth` | 厂商环境深度扩展 | `depth-sensing` | 不进 sim（遮挡用，cosmetic） |
| `xr.lightEstimation` | 厂商扩展 | `light-estimation` | 不进 sim（cosmetic） |
| `xr.domOverlay` | — | `dom-overlay` | 不进 sim（2D UI 叠加） |
| `xr.haptics` | `xrApplyHapticFeedback` | `GamepadHapticActuator` | sim **输出**请求 |

- **能力协商**：Runtime 启动 XR 会话时以 `requiredFeatures`/`optionalFeatures` 请求，结果写入 `XRInputFrame` 的会话头（`grantedCaps` 位图），并记录进回放头。玩法通过 `ctx.xr.has("hands")` 读取——读的是**录制下来的授予结果**，不是实时探测，因此回放一致。
- **缺失能力的降级**由项目声明（例如 `hands → controllers`、`planes → 手动放置地面`），`check.run` 对每条降级路径做静态检查（`xr-feature-fallback-missing`）。

### 4.2 动作绑定

沿用 [architecture/07](07-audio-ui-2d-input.md) §4 的命名动作体系，增加 XR 绑定路径（与 OpenXR 交互配置文件路径风格一致，便于两端互译）：

```json
{ "action": "grab",     "bindings": ["xr:/user/hand/*/input/squeeze/value", "xr:/user/hand/*/gesture/pinch"] },
{ "action": "teleport", "bindings": ["xr:/user/hand/left/input/thumbstick/y<-0.7", "key:T"] },
{ "action": "select",   "bindings": ["xr:/user/hand/*/input/trigger/value>0.5", "xr:/user/gaze/pinch", "mouse:left"] }
```

- 原生：映射为 OpenXR action set + 建议绑定（每个交互配置文件一份）。
- WebXR：`XRInputSource.gamepad` 按 `profiles` 查表（复用 WebXR Input Profiles 的布局数据作为 cosmetic 模型与按钮映射来源）。
- 合成设备：直接写动作值。

---

## 5. 确定性边界：`XRInputFrame`

### 5.1 原则（不变量，见 ADR-0008）

1. **量化即入境**：任何 XR 数据进入 sim 之前必须被量化为整数并写成规范字节；sim 只读整数（再按确定性规则转 `DF32`/`Fix32`）。量化本身用硬件浮点完成没关系——它发生在边界之外，结果被录制，回放时直接读整数。
2. **现实世界查询是"神谕"**：hit-test、锚点创建、平面/网格检测的**结果**是输入，不是 sim 计算；sim 发出 `XrRequest`，平台异步完成，结果以带 `requestId` 的事件出现在**之后某个 tick** 的 `XRInputFrame` 中。回放时不需要设备，答案已在录制里。
3. **双位姿模型**：sim 用 tick 对齐的量化位姿（玩法真值）；渲染用平台为显示时刻预测的最新位姿（晚锁存，cosmetic）。玩法代码**只能**读前者；`ctx.visual` 可读后者但只写不读回。
4. **相机永不由 sim 插值驱动**：XR 头部视图 = sim 的 `xrRig`（可插值）× 设备显示位姿；任何情况下都不会因为 tick 抖动让头部画面"跟不上头"（舒适度硬约束）。
5. **一切平台事件都是输入事件**：会话可见性/焦点变化、跟踪丢失、原点重置、能力授予、边界变化——统统进 `XRInputFrame`，使暂停菜单、跟踪丢失处理也可回放。

### 5.2 帧结构

`XRInputFrame` 是现有 `InputFrame`（[architecture/02](02-deterministic-kernel.md) §2）的可选扩展块 `xr`，与动作位图、轴同帧录制：

```rust
// heph-schema（规范字节：小端、定长字段 + 变长事件区；版本 xrf/1）
struct XRInputFrame {
    seq: u32,
    session: XrSessionState,          // Idle | Visible | Focused | Hidden | Ending
    granted_caps: u32,                // 能力位图（变化时才非零扩展，见 delta 编码）
    origin_epoch: u16,                // 原点重置计数
    space: XrSpaceKind,
    head: Option<QPose>,              // None = 未跟踪
    tracking: u8,                     // 位标志：position_valid / orientation_valid / emulated
    hands: [XrHandSample; 2],         // left, right
    gaze: Option<QRay>,               // 仅授权时存在
    pointers: SmallVec<[XrTransientPointer; 2]>, // screen / transient-pointer（AR 触屏、凝视捏合）
    events: SmallVec<[XrEvent; 4]>,   // 锚点/平面/网格/hit-test 结果/边界/重置/授权变化
}

struct XrHandSample {
    source: XrSourceKind,             // None | Controller | Hand | Both
    grip: Option<QPose>, aim: Option<QPose>,
    buttons: u32,  touches: u32,      // 位图，按交互配置文件的规范顺序
    axes: [Q16; 6],                   // trigger, squeeze, thumbstick.xy, touchpad.xy（定点 1/32767）
    joints: Option<Box<[QJoint; 26]>>,// handDetail = joints 时存在
    gestures: u16,                    // 平台上报手势位（pinch/grab/point/…），见 §5.4
}

struct QPose  { p: [i32; 3], q: QQuat }   // p 单位 2^-16 m（≈15 µm，量程 ±32.7 km）
struct QQuat  { idx: u8, v: [i16; 3] }    // smallest-three 压缩，规范化：w≥0、确定性重建
struct QJoint { p: [i32; 3], q: QQuat, radius: u16 } // radius 单位 0.1 mm
struct QRay   { origin: [i32; 3], dir: [i16; 3] }    // dir 为单位向量 ×32767，重建后确定性归一化
```

- **整数 → DF32 的转换函数**位于 `heph-math`（`DF32::from_q16_16`、`QQuat::to_df32_quat`），是确定性的位级实现，跨平台一致。
- **规范化**：四元数统一 `w ≥ 0`；未跟踪的位姿为 `None` 而非"上一帧值"（保持旧值是 sim 的策略，由 `heph-spatial` 决定，所以也可回放）。
- **事件区**：`XrEvent::{AnchorUpdate{anchorId, state, pose}, PlaneAdded{planeId, label, pose, polygon}, PlaneUpdated, PlaneRemoved, MeshUpdated{meshId, blobHash, label}, HitTestResult{requestId, hits[]}, AnchorCreated{requestId, anchorId|error}, BoundaryChanged{polygon}, OriginReset, CapsChanged}`。

### 5.3 采样时刻与 tick 对齐

```
显示帧（72/90/120 Hz，平台节奏）  ─┬──────┬──────┬──────┬──────┬──
固定 tick（项目 tickRate，如 90 Hz）──●─────────●─────────●───────
                                     ↑ 采样：对 tick 的目标时间 t_k 定位位姿
```

- 原生：`xrLocateSpace(space, base, t_k)` 直接以 tick 目标时间查询（OpenXR 支持对过去/近未来时刻定位）。
- WebXR：只能在 `requestAnimationFrame(XRFrame)` 中取位姿；`heph-xr`（或 three-bridge 的 XR 适配器）缓存最近两次显示帧的位姿，在 tick 边界**按时间戳线性/球面插值到 `t_k`** 后量化（硬件浮点，边界外进行，结果被录制）。
- 推荐 XR 项目 `tickRate ∈ {72, 90}`，与主流头显刷新率对齐以减少插值；sim 与显示帧率仍解耦（FR-C1）。
- **输入延迟**：采样到生效的 tick 延迟与普通输入相同（默认 0，联机时按 [architecture/08](08-networking.md) 设定）。

### 5.4 手势：在哪里识别

| 方案 | 何时用 | 确定性 |
|---|---|---|
| **A. sim 内识别（默认）**：`heph-spatial::gesture` 以 `DF32` 从量化关节计算 pinch（拇指尖–食指尖距离 + 滞回）、grab（指曲率）、point、thumbs-up、手掌朝向 | `handDetail: "joints"` | 完全确定；阈值是项目数据（可调参、可测） |
| **B. 平台手势作为动作输入**：平台上报的 pinch/select（如 visionOS 凝视捏合、系统手势）写入 `gestures` 位 | 平台不提供关节或关节受限 | 确定（作为录制输入），但语义依赖平台 |

规则：**玩法若依赖某个手势，该手势必须来自 A 或 B 之一，且来源写在动作绑定中**；Three.js 侧/渲染侧的"看起来像捏合"不能影响玩法。

### 5.5 录制、回放与带宽

- 回放文件（`.hephreplay`，[architecture/02](02-deterministic-kernel.md) §7）新增 `xr` 轨：会话头（设备配置文件、授予能力、参考空间、量化版本 `xrf/1`）+ 每 tick `XRInputFrame` 的**逐字段 delta + zstd**。
- 大对象（场景网格、平面多边形大于阈值）走内容寻址旁路 `replay/blobs/<blake3>`；帧内只存哈希。sim 从 blob 确定性构建简化碰撞（顶点量化 + 固定简化算法）。
- 体量估算【目标】：头 + 双手柄 ≈ 160 B/tick 原始；含 2×26 关节（每关节 21 B）≈ 1.25 KB/tick；90 Hz 原始约 110 KB/s，delta + zstd 后 ≤ 20 KB/s（关节模式）、≤ 3 KB/s（仅手柄）。
- **联机**：`XRInputFrame` 随 `InputFrame` 进入回滚协议；可配置 `net.xrDetail: "pose" | "joints"`——当 sim 只需要手势结果时，客户端发送"已识别手势 + 手柄位姿"以节省带宽，但此时手势识别必须在 sim 内对**本地**关节运行并把结果作为输入的一部分（即降级为方案 B 的语义），由 `export-xr-net-detail` 规则在导出时检查一致性。

### 5.6 无头与合成设备（`SimBackend`）

让没有头显的 Agent、CI 与开发者也能完整测试 XR：

| 能力 | 设计 |
|---|---|
| 设备配置文件 | `quest3-like`、`index-like`、`hands-only`、`phone-ar`、`gaze-pinch`（凝视 + 捏合）；决定可用能力与按钮布局 |
| 位姿脚本 `*.xrscript.json` | 关键帧时间线（头/手位姿、按钮、手势），以及高层动作：`lookAt(entity)`、`reach(entity, hand)`、`pinch(hand)`、`walk(path)`、`teleport(point)`；脚本编译为逐 tick `XRInputFrame`（确定性，DF32 生成） |
| 合成房间 `*.xrroom.json` | 平面（地板/墙/桌）、场景网格 blob、边界多边形；用于 AR/MR 无头测试 |
| 神谕模拟 | hit-test 对合成房间做确定性求交；锚点创建按配置延迟 N tick 后 `tracked`，可注入 `lost` 故障 |
| 桌面模拟模式 | 有窗口无头显时：鼠标转头、WASD 移动、Q/E 切换手、鼠标键 = trigger/squeeze；输出的仍是 `XRInputFrame`（`tracking.emulated = 1`） |
| PlayAgent | 新增 XR 目标原语：`goal.reach`、`goal.grab`、`goal.press`、`goal.gazeAt`；PlayAgent 生成位姿脚本而非键鼠序列 |
| 规格 | `.hephspec` 可直接引用 `xrscript` 与 `xrroom`；真实设备录制可 `replay.freeze` 为规格（录制里已有全部神谕答案） |

### 5.7 cosmetic 域（不进入哈希）

立体视图与投影矩阵、注视点渲染（可用凝视驱动，但只影响像素）、重投影与晚锁存、透视合成（`environmentBlendMode`）、深度遮挡、光照估计、手部/手柄模型渲染、舒适度暗角、触觉的实际振动波形（**是否**振动由 sim 决定并作为输出请求记录）、DOM overlay。

### 5.8 隐私与治理（并入 [agent/05](../agent/05-safety-security-governance.md)）

- 眼动、房间几何、锚点持久键属于**敏感空间数据**：默认不请求 `eye-gaze`；授权需项目声明用途（`presentation.xr.privacy.purpose`）。
- 含空间数据的回放/证据自动标记 `containsSpatialData: true`；`heph replay redact --spatial` 可移除网格 blob、把凝视替换为"命中实体 ID"序列（保留可回放性需要 sim 不依赖原始射线——规则 `xr-gaze-raw-dependency` 会提示）。
- 引擎从不请求原始相机画面；Agent 工具返回的 XR 截图默认只含虚拟层（透视层以纯色占位），除非用户显式允许。

---

## 6. 交互模型

### 6.1 统一空间指针 `spatialPointer`

所有"指向并选择"的输入都归一为一条 sim 内的射线 + 选择状态，**拾取在 sim 中对碰撞体完成**（确定性）：

| 来源 `source` | 射线来源 | 选择信号 |
|---|---|---|
| `mouse` | 相机 + 屏幕坐标（2D/3D） | 鼠标键 |
| `touch` / `screen`（AR 手机） | 相机 + 触点 | 触摸按下 |
| `controller` | `aimPose` | trigger |
| `hand` | 手部射线（肩–掌根启发式，DF32） | pinch |
| `gaze` | `xrGaze.ray` | 捏合 / 停留计时（`gazeDwellTicks`） |
| `transient` | WebXR transient-pointer 射线 | select 事件 |

`worldPanel`（世界空间 UI）复用同一指针，UI 焦点与命中测试与 [architecture/07](07-audio-ui-2d-input.md) 的 UI 输入路由一致。

### 6.2 交互积木（`@heph/gameplay/xr`）

抓取（直接/远距/双手缩放旋转）、戳按（按钮/滑杆，基于手指尖与平面穿透深度）、插槽吸附、传送（抛物线 + 可行走判定，用导航网格）、快速转向/平滑转向、攀爬、凝视停留选择。全部是 sim-core 系统 + 只写的 `ctx.visual` 表现钩子。

### 6.3 舒适度与可达性（Critic 规则）

| 规则码 | 检查 |
|---|---|
| `xr-comfort-acceleration` | 非用户驱动的 rig 线/角加速度超阈值（相机被动移动导致晕动） |
| `xr-comfort-horizon` | rig 滚转/俯仰被玩法修改 |
| `xr-frame-budget` | 帧时间超出 `1000/refreshRate` ms（72 Hz → 13.9 ms；90 Hz → 11.1 ms） |
| `xr-ui-angular-size` | 世界 UI 文本角尺寸过小（建议 ≥ 1° 视角高度的字形 x-height 等价阈值，可配） |
| `xr-reach-zone` | 必须交互物体超出站立/坐姿可达范围（默认 0.3–0.75 m 手臂半径，按 `seated` 区分） |
| `xr-floor-missing` | 站立模式场景无可站立地面 / 出生点悬空 |
| `xr-feature-fallback-missing` | 可选能力缺失时没有降级路径 |
| `xr-gaze-raw-dependency` | 玩法依赖原始凝视射线而非命中结果（隐私脱敏后不可回放） |

---

## 7. Three.js 网页渲染桥接（`@heph/three-bridge`）

### 7.1 定位

Three.js 在 Hephaestus 中是**第二个 cosmetic 渲染客户端**，与 `heph-render` 平级，读取同一份"渲染世界抽取"（[architecture/04](04-rendering.md) §2）。它解决三个现实问题：

1. **Web 生态嵌入**：大量 Web 开发者已有 Three.js 应用、R3F 组件与美术管线；他们需要"确定性的游戏/仿真内核"，而不是换掉整个前端。
2. **WebXR 的成熟路径**【推断】：截至本文日期，WebXR 与 WebGPU 的绑定（`XRGPUBinding`）仍处于实验阶段，而 Three.js `WebGLRenderer` 的 `renderer.xr` + `VRButton`/`ARButton` 是浏览器 XR 最成熟的路径。因此 **P2 的浏览器 XR 走 Three.js**；wgpu/WebGPU 的 WebXR 路径在绑定稳定后再评估（ADR-0008 备选方案）。
3. **Agent 与人的网页观察窗**：Agent 或评审者可以在浏览器里实时观看无头运行的世界（含调试叠加），无需安装 Studio。

### 7.2 三种拓扑

```
T1 实时远程（Live）
  heph-runtime（原生/无头） ──WebSocket /v1/stream（HSS）──▶ 浏览器 @heph/three-bridge
                            ◀── input / pick（需 play:input 范围）──
T2 浏览器内嵌（Embedded WASM）
  Web Worker: heph-wasm（sim + 脚本） ──Bridge ABI（SharedArrayBuffer / Transferable）──▶ 主线程 three-bridge
                                     ◀── InputFrame / XRInputFrame（WebXR 采样）──
T3 轮询（Polling，低频）
  HTTP Query API：GET /v1/entities?fields=transform,renderable&since=<tick> （仪表盘、工具、调试）
```

| 维度 | T1 Live | T2 Embedded WASM | T3 Polling |
|---|---|---|---|
| 模拟在哪 | 原生 Runtime | 浏览器 Worker | 原生 Runtime |
| 典型用途 | Agent 观察、Studio 网页预览、LAN 头显预览 | 导出网页游戏、嵌入现有 Three.js 应用、WebXR 发行 | 看板、低频可视化 |
| 延迟 | 回环 < 2 ms；LAN 数 ms–数十 ms | 0（同机） | 轮询周期 |
| WebXR | 可用（仅开发预览：交互有网络往返） | **推荐** | 不适用 |
| 确定性证明 | Runtime 侧 digest | 浏览器内 digest 与原生一致（CI 矩阵已覆盖 WASM） | — |

### 7.3 协议：Heph Scene Stream（HSS v1）

新增 Query API 端点 **`GET /v1/stream`**（WebSocket 升级；建议写入 [specs/01](../specs/01-query-api.md)）。控制消息用 JSON 文本帧，批量状态用二进制帧。

| 方向 | 消息 | 内容 |
|---|---|---|
| S→C | `hello` | `hss: 1`、`engine`、`simContract`、`revision`、`tickRate`、`caps`（`xr`、`2d`、`hd`…）、坐标约定声明、可用组件子集 |
| C→S | `subscribe` | `components: ["transform","renderable","light","camera","sprite2d","tilemap","xr*","debug.*"]`、`rate`（≤ tickRate）、`interest`（视锥/半径/实体集合，可选）、`quantize`（`f32`/`q16`） |
| S→C | `keyframe` | 序号、tick、全部订阅实体的完整组件；连接时与每 N tick（默认 300）或客户端请求时发送 |
| S→C | `delta`（二进制） | tick、`spawned[]`、`despawned[]`、组件字段变更；变换用 SoA 类型化数组：`ids: u64[]`、`pos: f32[3n]`、`rot: i16[4n]` 或 `f32[4n]`、`scale`（仅变化时）、`flags: u8[n]`（含 `discontinuity` 位） |
| S→C | `assets` | 内容寻址清单：`hash → {kind: "gltf"|"ktx2"|"png"|"hdr", url: "/v1/assets/{hash}", bytes}` |
| S→C | `events` | 订阅的 sim 事件（UI 通知、音频触发、粒子发射器启停——用于浏览器端 cosmetic 表现） |
| C→S | `ack` | `lastTick`（流控） |
| C→S | `input` | 部分 `InputFrame`（动作/轴/指针/`xr` 块），与 `POST /v1/input` 同语义 |
| C→S | `pick` | `{requestId, ray, mode: "sim"|"select"}` |
| S→C | `pickResult` | `{requestId, tick, hits: [{entityId, point, normal, distance}]}` |

- **数值**：sim 的 `DF32` 位模式就是 IEEE binary32 子集，可**零成本按位转成 JS `Float32Array`**；`Fix32` 字段转为 `f64`。浏览器侧一切计算属 cosmetic。
- **流控与合并**：客户端慢时服务端按"每实体每组件最新值优先"合并 delta，丢弃中间 tick（插值只需最近两个状态）；`ack` 落后超过阈值则改发 keyframe。
- **兴趣管理**：大世界下按视锥/半径过滤；离开兴趣区的实体发 `despawned{reason:"interest"}`（客户端隐藏而非销毁资源）。
- **鉴权与范围**：沿用 Query API 的 Bearer 令牌；新增令牌范围 `stream:read`（默认）与 `play:input`；**桥接从不暴露写命令**（项目修改仍只走 Workspace Host 命令通道）。默认仅回环；`heph serve --bridge-listen 0.0.0.0:PORT` 需显式开启，并强制 `Origin` 白名单与单独的只读令牌（LAN 头显预览）。

### 7.4 嵌入模式 ABI（T2）

`heph-wasm` 在 Worker 中运行 tick 循环，对主线程暴露与 HSS 同构的数据（同一套 `keyframe`/`delta` 结构，只是不经网络）：

- 有 `crossOriginIsolated`：变换写入 `SharedArrayBuffer` 双缓冲（`tick` 原子序号 + seqlock），主线程零拷贝读取。
- 无隔离：每 tick 以 `Transferable` 的 `ArrayBuffer` 发送 delta。
- 输入：主线程把 DOM/Gamepad/WebXR 采样写入输入环形缓冲；Worker 在 tick 的 `input sample` 阶段消费（同 [architecture/01](01-system-overview.md) §6 的输入边界）。
- **WebXR 位姿只能在主线程的 `XRFrame` 回调中读取**，所以 XR 量化器运行在主线程（three-bridge `/xr`），产出的 `XRInputFrame` 字节交给 Worker——量化结果才是录制真值。

### 7.5 实体生命周期同步

```
EntityRegistry: Map<EntityId(u64: index+generation), Binding{ object3D, kind, assetRefs, lastPose[2] }>
spawned   → 按组件选择构建器：renderable→Mesh/InstancedMesh；sprite2d→Sprite/实例化四边形；tilemap→分块合并几何；
            light→对应 Light；camera→Camera；xrPlane/xrSceneMesh→调试可视化（可选）
changed   → 只更新变化字段（材质参数、可见性、层、父子关系）
despawned → 从场景移除；资源引用计数 -1，归零时 geometry/material/texture.dispose()
```

- **父子关系**：按 sim 层级重建 `Object3D` 树；sim 传世界变换还是局部变换由 `subscribe.space` 决定（默认局部 + 父 ID，避免重复计算）。
- **实例化启发式**：同一 `mesh + material` 组合数量 ≥ 32 时自动合并为 `InstancedMesh`（cosmetic 优化，可关闭）。
- **对象与实体互查**：`object3D.userData.hephId = entityId`；`bridge.objectOf(id)` / `bridge.entityOf(object3D)`。
- **用户自定义覆盖**：宿主应用可注册 `bridge.registerBuilder(componentType | tag, factory)`，把某类实体渲染成自己的 Three.js 组件（例如用自己的角色模型），但**不能把任何结果写回 sim**（除经 `input`）。

### 7.6 资产、材质、光源与相机映射

**资产**：glTF 2.0 → `GLTFLoader`（共享缓存，按内容哈希去重）；KTX2 → `KTX2Loader`（Basis 转码器随包分发）；Draco/Meshopt 按烹饪设置启用。资产 URL 来自 `assets` 清单（T1：`/v1/assets/{hash}`；T2/T3：导出目录中的内容寻址路径）。

**材质**（Heph 内置着色器库 → Three.js）：

| Heph 着色器 | Three.js | 说明 |
|---|---|---|
| `heph::pbr` | `MeshStandardMaterial` | `baseColor→color`（sRGB）、`metallic`、`roughness`、`emission→emissive`、贴图逐一映射；非颜色贴图 `colorSpace = NoColorSpace` |
| `heph::pbr_clearcoat` | `MeshPhysicalMaterial` | `clearcoat`、`clearcoatRoughness` |
| `heph::pbr_cloth` | `MeshPhysicalMaterial` | `sheen`、`sheenColor`、`sheenRoughness` |
| `heph::unlit` / `heph::ui` | `MeshBasicMaterial` | — |
| `heph::emissive_add`、`heph::vfx_additive` | `MeshBasicMaterial` + `AdditiveBlending`，`depthWrite: false` | — |
| `heph::vfx_alpha` / `vfx_dissolve` | `MeshBasicMaterial` / 桥接内置 `ShaderMaterial` | dissolve 用桥接提供的近似着色器 |
| `heph::water`、`heph::terrain`、`heph::foliage`、`heph::sky`、`heph::decal` | 桥接内置近似实现（`@heph/three-bridge/materials`：`ShaderMaterial`，WebGPURenderer 下为 TSL 节点版） | 标注 `approximated: true` |
| 项目自定义 `*.shader.wgsl` | 回退 `MeshStandardMaterial`（取 `Material` 参数块中的 `baseColor/roughness/metallic` 约定字段）或宿主注册的替代材质 | **不自动翻译 WGSL→GLSL**；在 `hello.caps` 与渲染统计中报告 `customShadersApproximated` |

`renderState`：`cull: back|front|none → side: FrontSide|BackSide|DoubleSide`；`blend: opaque|alpha|additive|alphaTest → transparent/blending/alphaTest`。色调映射：`AgX → THREE.AgXToneMapping`、`ACES → ACESFilmicToneMapping`、`Reinhard`、`Neutral → NeutralToneMapping`；输出色彩空间 sRGB。

**光源**（`light.type`）：

| Heph | Three.js | 换算 |
|---|---|---|
| `directional` | `DirectionalLight`（+ 可选 CSM 插件，级联数按质量档） | `intensity` 视为照度（lux）；方向由实体变换的 −Z 决定，target 自动放置 |
| `point` | `PointLight`，`decay = 2`，`distance = range` | 发光强度（cd）；若项目以光通量（lm）给出：`cd = lm / 4π` |
| `spot` | `SpotLight`，`angle = spotAngleDeg/2`（转弧度），`penumbra` 映射软边 | `cd = lm / 4π`（与 Three.js 物理光照约定一致） |
| `area` | `RectAreaLight`（需 `RectAreaLightUniformsLib`；无阴影） | 亮度单位按 Three.js 约定（nit） |
| `ambient` / `hemisphere` | `AmbientLight` / `HemisphereLight` | 直接映射 |
| `environment` / `skybox` | `PMREMGenerator` 处理 IBL；解析天空 → `Sky` 插件 | — |

> 注：当前 `scene.schema.json` 的 `light.intensity` 未声明物理单位。建议新增 `intensityUnit: "lux" | "candela" | "lumen" | "nit"`（按灯类型给默认值），否则 wgpu 与 Three.js 两个客户端的亮度只能"看起来差不多"，无法做一致性比对。

**相机**：`projection: perspective → PerspectiveCamera(fovDeg 垂直视角, aspect, near, far)`；`orthographic → OrthographicCamera`（由 `orthoSize`/`pixelsPerUnit` 计算 left/right/top/bottom）；`camera.priority` 最高者为活动相机；宿主可改为使用自己的相机（例如 OrbitControls 调试视角，属 `editor` 域）。

**2D 模式**：`OrthographicCamera` + 像素对齐（相机位置按 `1/pixelsPerUnit` 吸附，渲染目标整数缩放 + `NearestFilter`）；`sprite2d` → 实例化四边形（图集 UV、翻转、序列帧由 sim 给出帧索引）；`tilemap` → 每 32×32 块一个合并 `BufferGeometry`；Y-sort → `renderOrder`；2D 光照 → 桥接近似（法线贴图 + 少量点光），标注 `approximated`。

### 7.7 插值渲染

- 客户端为每个实体保存最近两个 tick 的变换 `(T_prev, T_curr)`；渲染时刻 `renderTick = latestTick − delayTicks + α`。
- **T2（嵌入）**：`delayTicks = 0`，`α` 来自 Worker 公布的 tick 累加器（与 [architecture/04](04-rendering.md) §2 的插值语义一致）。
- **T1（远程）**：抖动缓冲 `delayTicks` 默认 1（可配 0–4），按到达间隔自适应；不默认外推。
- 位置 `lerp`，旋转 `slerp`（最短路径），缩放 `lerp`；带 `discontinuity` 标志（传送、重生、快照恢复、回滚纠正超阈值）的实体**直接跳变**，避免拖影。
- **XR 例外**：头部视图永远用设备的最新位姿（§5.1-4）；手柄/手部模型用 `renderer.xr` 的最新位姿渲染（cosmetic），被抓取物体在视觉上以 sim 给出的"抓取偏移"跟随 cosmetic 手（晚锁存视觉校正），sim 真值不变。

### 7.8 双向输入与射线拾取

```
浏览器事件 ──▶ @heph/three-bridge/input ──▶ 规范化（动作/轴/指针/XR）──▶ T1: ws `input` │ T2: 输入环形缓冲
               （keyboard / pointer / Gamepad API / WebXR XRInputSource）            │
                                                                                    ▼
                                                     sim 在目标 tick 消费；录入回放（确定性）
```

| 拾取方式 | 在哪里算 | 用途 | 能否影响玩法 |
|---|---|---|---|
| **cosmetic 拾取**：`THREE.Raycaster` 对渲染网格 | 浏览器 | 悬停高亮、光标形状、调试检查器 | **否** |
| **sim 拾取**：发送射线（`pick.mode = "sim"` 或作为 `spatialPointer` 输入） | sim（碰撞体，确定性） | 一切玩法：点击开门、选择单位、XR 指向 | 是（射线作为输入被录制） |
| **编辑选择**：cosmetic 拾取结果 → `entity.select`（editor 域命令） | Workspace Host | 网页预览中选中实体并在 Studio/Agent 中检查 | 否（editor 域） |

规则：**Three.js 的拾取结果（实体 ID）不得作为玩法输入**——玩法输入只能是射线/坐标，由 sim 自己求交（规则 `bridge-cosmetic-pick-in-gameplay`）。这样联机时也不会出现"客户端声称点中了谁"的作弊面。

### 7.9 WebXR（VRButton / ARButton）

```ts
import { HephBridge } from "@heph/three-bridge";
import { createXRButton } from "@heph/three-bridge/xr";

const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.xr.enabled = true;

const heph = await HephBridge.create({
  transport: { kind: "wasm", project: "/game/" },   // 或 { kind: "ws", url: "ws://127.0.0.1:7777/v1/stream", token }
  scene, renderer,
});
document.body.append(createXRButton(heph, "vr"));   // "vr" → VRButton；"ar" → ARButton（features 取自 presentation.xr）
renderer.setAnimationLoop((t, xrFrame) => { heph.frame(t, xrFrame); renderer.render(scene, heph.activeCamera); });
```

- `createXRButton` 内部调用 Three.js 的 `VRButton.createButton` / `ARButton.createButton`，并把 `presentation.xr.requiredFeatures/optionalFeatures` 透传为会话初始化参数（AR 下可附 `domOverlay` 根节点）。
- **rig 挂接**：`renderer.xr` 的相机放在 `heph.xrRigGroup` 下；`xrRigGroup` 的变换 = sim `xrRig.transform` 的插值结果。因此 sim 中的传送/转向自然作用于网页头显视图。
- **采样**：`heph.frame(t, xrFrame)` 从 `XRFrame` 读取 viewer/grip/aim/joint 位姿与 `gamepad` 状态，缓存带时间戳样本，供 tick 边界插值与量化（§5.3）；`selectstart/selectend/squeeze*` 事件转为按钮边沿。
- **神谕实现**：`XrRequest.hitTest` → `session.requestHitTestSource` / `requestHitTestSourceForTransientInput`；`anchor.create` → `XRFrame.createAnchor` / `XRHitTestResult.createAnchor`；平面 → `frame.detectedPlanes`；网格 → `frame.detectedMeshes`（几何上传为 blob）。
- **cosmetic 模型**：`XRControllerModelFactory`、`XRHandModelFactory`（WebXR Input Profiles 资产，本地打包，不依赖 CDN——符合"默认零出站"NFR）。
- **AR 合成**：`environmentBlendMode` 由浏览器决定；`passthroughLayer.occlusion: "depth"` 在支持 `depth-sensing` 时启用深度遮挡（cosmetic）。
- **T1 远程 + WebXR**（头显浏览器连接桌面 Runtime）：仅限开发预览；交互有网络往返延迟，规则 `bridge-xr-remote-latency` 在证据里提示，不可作为发行形态。

### 7.10 包结构与 API 面

```
@heph/three-bridge
  index        HephBridge.create / connect；activeCamera；root；frame(t, xrFrame?)；dispose
  /ws          HSS WebSocket 传输（重连、keyframe 重同步、流控）
  /http        Query API 轮询传输
  /wasm        heph-wasm Worker 加载、SharedArrayBuffer/Transferable 通道
  /scene       EntityRegistry、构建器注册、实例化、层级
  /materials   内置着色器映射与近似实现（GLSL + TSL）
  /assets      内容寻址加载缓存（GLTF/KTX2/HDR），引用计数释放
  /interp      插值与抖动缓冲
  /input       DOM/Gamepad → InputFrame 规范化；动作映射来自项目 input map
  /pick        cosmetic Raycaster 与 sim 拾取请求
  /xr          XR 适配器、量化器（与 Rust 量化器共享测试向量）、createXRButton、神谕实现
  /2d          正交相机、像素对齐、精灵/瓦片
  /debug       碰撞体、导航网格（/v1/world/navmesh）、触发器、锚点/平面可视化、性能 HUD
@heph/three-bridge-r3f（P3，可选）  React Three Fiber 适配：<HephWorld/>、useHephEntity(id)
```

- `three` 为 `peerDependency`，声明受测版本区间（实现期确定；CI 对区间两端各测一次）；HSS 协议版本独立于 npm 版本，`hello` 中协商。
- **量化器一致性**：Rust（`heph-xr`）与 TS（`/xr`）两份量化器共享一组**黄金测试向量**（f32 输入 → 期望整数输出），任何一端改动必须同时通过，否则同一真实会话在原生与网页录制出的帧不同。

### 7.11 网页内嵌与独立导出

| 形态 | 说明 | 阶段 |
|---|---|---|
| **库嵌入**（npm） | 宿主应用拥有渲染器、相机、循环；Hephaestus 只提供 `heph.root`（`Group`）与 `heph.frame()`；可与宿主自己的 Three.js 内容混合 | P2 |
| **iframe 嵌入** | 导出页面通过 `postMessage` 暴露有限 API（暂停、重启、发送动作、订阅事件）；跨源安全，宿主无需打包 Three.js | P2 |
| **独立导出** `--target web-three` | 静态目录：`index.html`、`game.wasm`、`bridge.js`（含 Three.js 与 Basis 转码器）、内容寻址资产、COOP/COEP 头示例、`xr: true` 时包含 XR 按钮与 Input Profiles 资产 | P2 |
| **Studio / Agent 网页预览** | `heph serve` 附带的只读观察页 `/viewer`（T1），供 Agent 让用户"点开链接看"与评审 | P1 |

- 与现有 `web` 目标（wgpu + WebGPU）的关系：`web` 是**高保真**路径（材质与原生一致）；`web-three` 是**兼容与 XR** 路径（WebGL2 即可运行，覆盖无 WebGPU 的浏览器与 WebXR）。两者共享同一 `game.wasm` 模拟构建与同一 `contentHash`；导出自检比较两者 digest 一致。
- 这也部分回答了 [architecture/11](11-build-export-platforms.md) §1 中"`web-basic` 不承诺"的问题：`web-three` 以"材质近似"为代价提供 WebGL2 覆盖，**近似程度在导出报告中显式列出**。

### 7.12 验证与验收

| 测试 | 内容 |
|---|---|
| 协议契约 | `hello/subscribe/keyframe/delta/ack/input/pick` 的正常/边界/坏令牌/越权（无 `play:input` 发送输入 → 403 `HEPH-POLICY-SCOPE`） |
| 桥接一致性（bridge parity） | 10 个标准黄金场景（[architecture/04](04-rendering.md) §8）在 refraster 与 Three.js（Playwright + 无头 Chrome，WebGL 软件后端）各渲染一次：物体 ID 覆盖率差 ≤ 5%、主色区域差 ≤ 阈值；材质近似项列入报告而非失败 |
| 生命周期 | 10k 次随机 spawn/despawn 后 `renderer.info.memory` 中 geometries/textures 回到基线（无泄漏） |
| 插值 | 匀速实体在 T1 人为抖动（0–30 ms）下渲染位置误差 ≤ 一个 tick 位移；`discontinuity` 不产生拖影帧 |
| 确定性 | T2 浏览器内 300 tick digest = 原生 digest；XR 录制在原生与浏览器回放 digest 一致 |
| XR 冒烟 | `xr-smoke.hephspec`：合成设备在无头 CI 中"看向按钮 → 捏合 → 门打开"；WebXR 模拟（如 Immersive Web Emulator 类工具）下的浏览器端同规格 |
| 性能【目标】 | T1 回环：5,000 动态实体 @60 Hz，delta ≤ 300 KB/s（q16 旋转）；T2：2,000 动态实体 @72 Hz 在 Quest 级浏览器帧时间 ≤ 13.9 ms（S 档近似材质） |

---

## 8. Agent 工具与读数（建议新增工具包 `xr`，按需 `tools.enable`）

| 工具 | 作用 |
|---|---|
| `xr.capabilities` | 返回项目 `presentation`、目标平台能力矩阵、当前会话授予能力 |
| `xr.sim.configure` | 选择设备配置文件、合成房间、神谕延迟与故障注入 |
| `xr.input` | 注入一段 XR 输入（位姿/按钮/手势/凝视），等价 `POST /v1/input` 的 `xr` 块 |
| `xr.script.write` / `xr.script.run` | 写入/运行 `*.xrscript.json` 位姿脚本，返回逐 tick 交互读数 |
| `xr.anchors.list` / `xr.planes.list` | 读取 sim 中的锚点/平面/网格状态 |
| `xr.view.render` | 渲染左右眼或单眼离屏图（refraster 或 GPU），返回视锥内实体、UI 角尺寸、可达性叠加 |
| `xr.comfort.check` | 运行 §6.3 规则并返回结构化发现 |
| `bridge.status` | 已连接的 Three.js 客户端、订阅、延迟、丢帧、近似材质列表 |
| `bridge.viewer.url` | 生成一次性只读观察链接（T1 `/viewer`），供用户在浏览器打开 |

错误码前缀建议：`HEPH-XR-*`（能力缺失、会话失败、量化版本不符、神谕超时）、`HEPH-BRIDGE-*`（协议版本不符、范围不足、资产缺失、流控溢出）。规则码见 §6.3 与 `bridge-*`、`export-xr-*`。

---

## 9. 平台导出补充（建议并入 [architecture/11](11-build-export-platforms.md) §1）

| 目标 id | 产物 | 图形 | XR | 阶段 |
|---|---|---|---|---|
| `web-three` | 静态目录（heph-wasm + three-bridge） | WebGL2（默认）/ WebGPU（可选 `WebGPURenderer`） | WebXR VR/AR（可选） | P2 |
| `openxr-windows` | `windows-x64` + OpenXR loader，启动时探测 runtime，无头显时回落桌面 3D 或桌面模拟 | DX12/Vulkan（wgpu，立体） | OpenXR | P3 |
| `android-openxr` | APK（独立头显） | Vulkan | OpenXR（含透视/手部/场景扩展） | Later |
| visionOS（Safari WebXR） | 使用 `web-three` | WebGL2 | `immersive-vr` + `transient-pointer`（尽力） | 尽力支持，不承诺 |

导出前检查新增：`export-xr-feature-unsupported`（目标不支持项目必需的 XR 能力）、`export-xr-input-profiles-missing`（未本地打包控制器模型）、`export-xr-net-detail`、`export-bridge-custom-shader`（`web-three` 中存在仅能近似的自定义着色器，按策略警告或阻断）。

---

## 10. 风险与开放问题

| 风险 / 问题 | 影响 | 缓解 / 决策点 |
|---|---|---|
| WebXR 位姿仅在显示帧可得，tick 插值引入的误差 | 手部快速动作的玩法精度 | tickRate 与刷新率对齐；误差在量化前，且被录制，确定性不受影响；对抓取用"事件发生的显示帧样本"补偿（P3 研究） |
| 厂商扩展碎片化（透视、场景理解、锚点持久化） | MR 功能平台差异大 | 能力位 + 降级路径 + 合成设备覆盖测试；先支持 `EXT_`/`KHR_` 跨厂商扩展，厂商扩展作为第一方插件 |
| Three.js 版本快速迭代（每月发布） | 桥接维护成本 | peerDependency 区间 + CI 两端测试 + 只用稳定 API；材质近似层隔离 |
| 两个渲染客户端外观差异 | Agent 在一个客户端调好、另一个变样 | bridge parity 测试 + 导出报告列出近似项；以 `heph-render` 为外观基准 |
| 敏感空间数据进入回放/证据 | 隐私与合规 | §5.8 标记 + 脱敏工具 + 默认不请求眼动 |
| sim 内 DF32 手势识别成本 | 关节模式 90 Hz × 2 手 × 26 关节 | 仅对订阅手势的手计算；预算进入 `profile.*`；可降级为平台手势 |
| 开放问题 | — | ① `XRInputFrame` 是否允许"每 tick 多个子样本"用于高速挥动（如节奏游戏）；② 持久锚点键存于存档还是项目（倾向存档，项目只存逻辑名）；③ R3F 适配器是否进入 P2 |

---

## 11. 与现有文档的一致性检查清单

- [architecture/01](01-system-overview.md)：§5 crate 地图加入 `heph-spatial`（sim-core）与 `heph-xr`（平台）；§7 确定性边界表加入"XR 设备位姿 → 量化 → `XRInputFrame`（sim-core 输入）"行。
- [architecture/04](04-rendering.md)：新增"立体/XR 渲染"小节与"第二渲染客户端（Three.js）"说明；§7 平台表加入 OpenXR 与 `web-three`。
- [architecture/07](07-audio-ui-2d-input.md)：输入映射加入 `xr:` 绑定路径；FR-H10 世界空间 UI 与 `spatialPointer` 统一。
- [architecture/08](08-networking.md)：`InputFrame` 的 `xr` 扩展块与 `net.xrDetail`。
- [architecture/11](11-build-export-platforms.md)：§1 目标矩阵与 §3 导出检查（见本文 §9）。
- [specs/01](../specs/01-query-api.md)：新增 `GET /v1/stream`（WebSocket，HSS v1）、`GET /v1/assets/{hash}`、`POST /v1/input` 的 `xr` 字段、令牌范围 `stream:read` / `play:input`。
- [specs/schemas](../specs/schemas/)：`project.schema.json` 加 `presentation`；`scene.schema.json` 加 §2.4 组件与 `light.intensityUnit`。
- [agent/02](../agent/02-tool-catalog.md)：新增 `xr` 工具包（§8）。
- [glossary.md](../glossary.md)：`XRInputFrame`、神谕输入（oracle input）、双位姿模型、HSS、bridge parity、`spatialPointer`。
