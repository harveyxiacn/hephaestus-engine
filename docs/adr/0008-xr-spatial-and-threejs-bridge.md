# ADR-0008 · XR 空间输入量化为确定性输入帧，Three.js 作为只读 cosmetic 渲染客户端

- **状态**：已接受（2026-12-17 由总架构师合入；命名对齐裁决见文末"合入裁决与修订记录"）
- **日期**：2026-12-17
- **相关**：[architecture/13](../architecture/13-xr-spatial-and-web-threejs.md)（主设计）、[architecture/01](../architecture/01-system-overview.md) §6–§7、[architecture/02](../architecture/02-deterministic-kernel.md)、[architecture/04](../architecture/04-rendering.md)、[architecture/11](../architecture/11-build-export-platforms.md)、[ADR-0001](0001-rust-core-wgpu.md)、[ADR-0002](0002-determinism-contract.md)

## 背景

- 产品范围扩展为覆盖 **2D / 3D / VR / AR / MR**，并要求能对接网页端 **Three.js**。
- XR 设备天然非确定：位姿以硬件浮点给出、按显示刷新率（72/90/120 Hz）而非 tick 采样，平台会做位姿预测、重投影与原点重置；AR/MR 的平面、网格、锚点、hit-test 结果来自设备的世界理解，同一房间两次运行也不同。
- ADR-0002 要求 `sim-core` 只依赖（修订、输入、引擎版本）；ADR-0007 要求"完成"由证据解除。若 XR 数据以原始浮点或实时查询的方式进入玩法，录制/回放、无头测试、回滚联机与证据门禁都会失效。
- 浏览器侧：截至本文日期，WebXR 与 WebGPU 的绑定仍属实验阶段【推断】，而 Three.js（`WebGLRenderer` + `renderer.xr` + `VRButton`/`ARButton`）是最成熟的浏览器 XR 路径，且拥有庞大的 Web 开发者生态。ADR-0001 规定渲染统一用 wgpu，但并未禁止额外的 cosmetic 客户端。

## 决策

1. **`XRInputFrame` 是 XR 进入模拟的唯一入口。** 头部/手柄/手部关节/凝视位姿、按钮与轴、会话状态与平台事件，在边界处量化为整数（位置 2⁻¹⁶ m、四元数 smallest-three `i16`、轴 Q1.15），写成规范字节，作为现有 `InputFrame` 的 `xr` 扩展块录制、联机与哈希。
2. **现实世界查询采用"神谕输入"模式。** sim 发出 `XrRequest`（hit-test、创建/持久化锚点、触觉），平台异步完成，结果以带 `requestId` 的事件出现在后续 tick 的 `XRInputFrame` 中；平面/网格/锚点更新同样是输入事件。大几何走内容寻址旁路 blob，帧内只存哈希。
3. **双位姿模型。** 玩法只读 tick 对齐的量化位姿；渲染使用平台为显示时刻预测的最新位姿（晚锁存）。头部视图 = sim `xrRig`（跟踪空间→世界，sim-core 状态）× 设备显示位姿，**永不**由 sim 插值驱动。
4. **统一后端契约 `XrBackend`**（新 crate `heph-xr`，平台域），实现：`openxr`（原生）、`webxr`（wasm）、`three`（经 `@heph/three-bridge` 的 JS 侧）、`sim`（合成设备，无头 CI 与桌面模拟模式）、`null`。确定性的 XR 逻辑（输入系统、手势识别、锚点/平面注册表、统一指针拾取、交互积木）位于新 crate `heph-spatial`（sim-core）。
5. **手势若影响玩法，必须在 sim 内由量化关节识别，或作为平台手势位录制为输入**；渲染侧/JS 侧的识别结果不得进入玩法。
6. **Three.js 是第二个 cosmetic 渲染客户端**，通过 `@heph/three-bridge` 读取与 `heph-render` 同源的渲染世界抽取。三种拓扑：T1 实时远程（新增 WebSocket 桥；草案名 `GET /v1/stream` / Heph Scene Stream v1，**规范名 `GET /v1/ws/bridge` + `heph.bridge.v1`，见文末 R1**）、T2 浏览器内嵌（`heph-wasm` 在 Worker 中运行，`SharedArrayBuffer`/`Transferable` 同构通道）、T3 HTTP Query API 轮询。
7. **桥接只读、拾取归 sim。** 桥接从不暴露项目写命令；玩法输入只能是射线/坐标，由 sim 对碰撞体求交；Three.js `Raycaster` 结果仅用于悬停高亮与编辑选择（editor 域）。
8. **P2 的浏览器 XR 走 Three.js**（`web-threejs` 导出目标，草案名 `web-three`，见文末 R3；WebGL2 起步）；wgpu/WebGPU 的 WebXR 路径在绑定稳定后另立 ADR 评估。原生 XR 走 OpenXR + wgpu 立体渲染（P3）。
9. **零坐标转换。** Hephaestus（米、Y 上、右手、−Z 前）与 glTF/Three.js/WebXR/OpenXR 约定一致，四元数统一 `(x,y,z,w)`；桥接只做数值域转换，`DF32` 按位转 `Float32Array`。

## 不变量（CI / 规则强制）

| # | 不变量 | 强制方式 |
|---|---|---|
| I1 | `heph-spatial` 及所有 sim crate 不依赖 `heph-xr`、`openxr`、`web-sys`、`three`；不出现 `f32/f64` | `cargo-deny` + `heph-lint` |
| I2 | 同一 `XRInputFrame` 序列 + 修订 + 引擎版本 → 跨 Windows/Linux/macOS-ARM/WASM 逐 tick 摘要一致 | 确定性矩阵（含 XR 夹具回放） |
| I3 | 回放不需要设备：录制包含全部神谕答案与授予能力；`ctx.xr.has()` 读录制值 | `replay verify` 无设备运行 |
| I4 | Rust 与 TS 两份量化器对共享黄金向量输出逐位相同 | 双端单元测试 |
| I5 | 渲染/透视/重投影/光照估计/手部网格不进入状态哈希 | 依赖规则 + 设计审查 |
| I6 | 桥接令牌默认 `stream:read`；发送输入需 `play:input`；任何桥接通道均无项目写能力 | 协议契约测试 |
| I7 | Three.js 拾取结果不作为玩法输入 | 规则 `bridge-cosmetic-pick-in-gameplay` |
| I8 | 眼动默认不请求；含空间数据的回放/证据标记 `containsSpatialData` | 策略 + 证据 Schema |
| I9 | `web` 与 `web-threejs {preset:"game"}` 两种导出共享同一模拟构建，自检 digest 相同 | 导出后自检 |

## 后果

**正面**
- XR 玩法获得与普通玩法同等的可验证性：录制、回放、冻结为 `.hephspec`、在无头 CI 中用合成设备（位姿脚本 + 合成房间）测试，PlayAgent 可用 `reach/grab/press/gazeAt` 目标试玩。
- XR 联机自然复用回滚协议；sim 内的传送/转向可回滚。
- Web 开发者可把确定性内核嵌入现有 Three.js 应用；Agent 可给用户一个只读观察链接；`web-threejs` 顺带覆盖无 WebGPU 的浏览器（以材质近似为代价并显式报告）。
- OpenXR 与 WebXR 映射到同一组件、动作与能力命名，跨平台项目不分叉。

**负面 / 代价**
- 维护两个渲染客户端：外观差异需要 bridge parity 测试与"近似项"报告；自定义 WGSL 在 Three.js 中只能回退或由宿主替换。
- 量化损失（≈15 µm / ≈0.003°）与 WebXR 下的 tick 插值误差进入玩法真值——对一般游戏不可感知，对高速节奏类输入需研究"子样本"扩展。
- sim 内 DF32 手势识别有 CPU 成本；关节模式回放体积约为手柄模式的 6–8 倍。
- 维护 Rust/TS 双量化器、Three.js 版本区间兼容与 OpenXR 厂商扩展碎片化。
- 新增隐私面（眼动、房间几何），需要策略、标记与脱敏工具。

## 备选方案

| 方案 | 为何不选 |
|---|---|
| 原始浮点位姿直接进入 sim，或 sim 实时调用平台查询 | 违反 ADR-0002；无法跨平台一致、无法无设备回放、无法回滚 |
| 把 XR 全部视为 cosmetic（玩法不读位姿） | XR 玩法本质依赖手与头的位置（抓取、戳按、指向）；会把核心交互挤出验证闭环 |
| 只做 OpenXR 原生，不做 WebXR | 失去零安装分发、教育与 Web 生态；visionOS/移动 AR 只能经浏览器触达 |
| 浏览器 XR 只走 wgpu + WebGPU | WebXR–WebGPU 绑定尚不稳定；会把浏览器 XR 推迟到不确定的时间点（保留为后续 ADR） |
| 让 Three.js（及 JS 物理库）承担模拟，Heph 只做工具链 | 失去确定性、回放、证据与原生/网页同一内核（ADR-0001 的核心论点） |
| 像素流（云端渲染 + WebRTC 视频） | 违背"默认本地"、XR 延迟不可接受、成本高，且不能让宿主应用混合自己的 Three.js 内容 |
| 以 glTF 场景文件周期性导出代替实时流 | 适合静态预览，不支持实体生命周期、插值与输入回传；作为 T3 轮询的补充保留 |

## 备注

- 量化参数（`xrf/1`）、桥接协议版本（`heph.bridge.v1`，承接 HSS v1 语义）、`three` peerDependency 区间与 OpenXR 扩展优先级在首次实现时以补充 ADR 或本 ADR 修订记录。
- 合入同步状态（2026-12-17）：
  - ✅ [architecture/01](../architecture/01-system-overview.md) §5 crate 地图、§7 确定性边界表（`heph-spatial`、`heph-xr`、`@heph/three-bridge`、`apps/web-studio`）
  - ✅ [specs/01](../specs/01-query-api.md) 新增 8 个端点（29 → 37）
  - ✅ [agent/02](../agent/02-tool-catalog.md) 第 13–15 工具包 `xr`/`2d`/`web`（30 核心 + 15 包 152 = 182）
  - ✅ [product/01](../product/01-vision-prd.md) FR-N1～FR-N10 与 XR NFR
  - ✅ 实战指南 [guides/quickstart-ai-agent-and-threejs](../guides/quickstart-ai-agent-and-threejs.md)
  - ⏳ 待后续合入（不在本轮文件边界内）：`docs/adr/README.md` 索引状态、`project.schema.json`/`scene.schema.json` 新字段、[glossary.md](../glossary.md)、[specs/02](../specs/02-cli.md)（`--target web-threejs` 等）、[specs/03](../specs/03-error-codes.md)（82 → 90）、[agent/01](../agent/01-agent-protocol.md)/[agent/04](../agent/04-context-memory-knowledge.md)（工具计数断言 114 → 152）、[delivery/02](../delivery/02-engineering-plan.md) §4.3 暴露面检查、根 `README.md`。

## 合入裁决与修订记录

本 ADR 的主设计（[architecture/13](../architecture/13-xr-spatial-and-web-threejs.md)）、Agent 工具扩展（[agent/06](../agent/06-xr-2d-threejs-agent-tools.md)）与产品剧本（[product/04](../product/04-multimodal-2d-3d-xr-threejs-scenarios.md)）由不同作者并行起草，存在命名分歧。合入时按以下裁决统一；**以"规范名"为准**，草案名不实现、不作别名（除非另注）：

| # | 主题 | 规范名（以此为准） | 草案中出现的名字 | 说明 |
|---|---|---|---|---|
| R1 | 实时桥 WebSocket 端点 | `GET /v1/ws/bridge`，子协议 `heph.bridge.v1`（[agent/06](../agent/06-xr-2d-threejs-agent-tools.md) §5.5） | `GET /v1/stream`（architecture/13 §7.3）、`ws://…/viewer`（product/04 §3.4） | HSS v1 的 `keyframe`/`delta` 语义映射为 `runtime.keyframe`/`runtime.delta` 主题消息；`pick`/`pickResult` 作为 v1.1 候选消息，未进入 v1 |
| R2 | 桥接鉴权与范围 | 浏览器：`POST /v1/bridge/ticket` 一次性票据 + `Origin` 白名单；非浏览器：Bearer | 令牌范围 `stream:read` / `play:input` | 决策 7 与不变量 I6 不变：`sync`/`mirror` 模式 ≙ `stream:read`；`interactive` 模式 ≙ `play:input`；任何模式均无项目写能力 |
| R3 | Three.js 导出目标 id | `web-threejs`（工具 `threejs.export`、端点 `POST /v1/export/threejs`） | `web-three`（本 ADR 决策 8、architecture/13 §7.11 §9） | 两种预设：`preset:"scene"`（默认，渲染互操作包，不含模拟内核，agent/06 §4.4）与 `preset:"game"`（`heph-wasm` + `@heph/three-bridge` 独立网页游戏，architecture/13 §7.11）；不变量 I9 适用于 `preset:"game"` |
| R4 | `xr` 工具包工具名 | [agent/06](../agent/06-xr-2d-threejs-agent-tools.md) §2.2 的 18 个工具 | architecture/13 §8 的 `xr.sim.configure`、`xr.input`、`xr.script.*`、`xr.anchors.list`、`xr.view.render`、`xr.comfort.check`、`bridge.viewer.url` | 映射：`xr.sim.configure` → `xr.headset.profile` + `xr.anchor.fixture`/`xr.plane.fixture`；`xr.input` → `xr.headset.pose`/`xr.controller.*`/`xr.hand.inject`；`xr.script.*` → `xr.gesture.script`；`xr.anchors.list`/`xr.planes.list` → `play.query {query:"xr"}`；`xr.view.render` → `play.capture`/`view.render` 的 `stereo` 参数；`xr.comfort.check` → `xr.critic` + `xr.comfort.measure`；`bridge.viewer.url` → `bridge.start` 返回的 `wsUrl`/票据 + Web Studio 链接 |
| R5 | 错误码 | `HEPH-PLAY-XR-*`、`HEPH-PLAY-WEBXR-UNSUPPORTED`、`HEPH-POLICY-ORIGIN-DENIED`、`HEPH-IO-BRIDGE-DISCONNECTED`（agent/06 §6.1，不新增类别） | `HEPH-XR-*`、`HEPH-BRIDGE-*`（architecture/13 §8） | 遵守 specs/03 七类别规则 |
| R6 | 规则码 `bridge-*` | `bridge-scene-desync`（agent/06）+ `bridge-cosmetic-pick-in-gameplay`（本 ADR I7）+ `bridge-xr-remote-latency`（architecture/13 §7.9） | — | 三条均保留；规则总数以注册表为准 |
| R7 | Web 预览应用 | `apps/web-studio`（Studio Lite / Web Viewer，product/04 §3），构建在 `@heph/three-bridge` 之上 | `@heph/viewer-core`、`@heph/viewer-ui`、`apps/heph-viewer` | `viewer-core` 的协议/镜像/渲染适配职责并入 `@heph/three-bridge`；Studio Lite 面板属 `apps/web-studio` |
| R8 | 资产下载 | 快照 `assets[].url` 指向的下载路径 **待定**（未计入 37 个端点） | `GET /v1/assets/{hash}`（architecture/13 §7.6） | 实现前二选一：计入 Query API（→ 38），或 T1 下由 `heph serve` 静态挂载内容寻址目录；见 [specs/01](../specs/01-query-api.md) §4 |
