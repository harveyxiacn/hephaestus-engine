# Agent 06 · XR、2D 与 Three.js 场景同步的 Agent 工具扩展

> 面向 AI Agent 的游戏引擎扩展设计：新增第 13 工具包 `xr`（VR/AR/MR），以及对 `2d` 与 `web/threejs` 场景同步的工具扩展；同时给出 Query API 的实时桥接端点与 `heph-agent` MCP over stdio 的精确实现规范（供下一阶段直接编码）。
> 前置文档：[agent/01](01-agent-protocol.md)（协议/信封/声明/错误模型）· [agent/02](02-tool-catalog.md)（核心 30 + 12 包 114）· [agent/03](03-verification-stack.md)（验证栈/证据包）· [specs/01](../specs/01-query-api.md)（Query API v1）· [specs/02](../specs/02-cli.md)（CLI）· [specs/03](../specs/03-error-codes.md)（错误/规则码）
> 约定：沿用 [README §8](../../README.md) 的四类标注；本文一切工具名、端点、字段、错误码/规则码均为 **【设计】** 草案，未在既有文档中生效——合并清单见 §8。**本文不修改任何既有文档。**

---

## 0. 结论摘要（给协调者）

| 问题 | 审查结论 | 本文件的设计 |
|---|---|---|
| 现有工具是否覆盖 XR？ | ❌ 12 个工具包无一涉及 VR/AR/MR；`play.*` 无头显/控制器/手部位姿通道；验证栈无晕动症/舒适度/帧率 Critic；`export.run` 目标矩阵无 WebXR/Three.js | 新增第 13 包 **`xr`（18 工具）**；扩展 `play.start/capture/query`、`check.run`、`test.run`、`feel.report`、`export.run` 若干参数 |
| 现有工具是否覆盖 2D？ | ⚠️ 只有模板 `platformer_2d` 与渲染通道描述（[architecture/07](../architecture/07-audio-ui-2d-input.md) §3）；无瓦片地图/精灵/像素相机/2D 光照/2D Critic 工具；2D 数据格式（`*.tilemap.json`）在 [architecture/12](../architecture/12-data-and-project-format.md) 目录树中缺失 | 新增第 14 包 **`2d`（12 工具）**：`tilemap.*`、`sprite.*`、`camera2d.configure`、`light2d.configure`、`layers2d.configure`、`physics2d.check`、`pixel.assert`、`twod.critic` |
| 现有工具是否覆盖 Three.js/Web 同步？ | ❌ `release` 包只有 `export.run`（目标 `web` 是 WASM+WebGPU 自渲染，**不是** Three.js 互操作）；Query API 只有读取运行世界的端点，没有场景快照/增量、WebSocket 桥、Three.js 导出 | 新增第 15 包 **`web`（8 工具）**：`threejs.*` + `bridge.*`；Query API 增加 **8 个桥接端点**（含 `GET /v1/scene/snapshot`、`GET /v1/scene/delta`、`GET /v1/ws/bridge`、`POST/GET /v1/xr/pose`、`POST /v1/export/threejs`） |
| 工具总数与 token 预算 | 30 核心 + 114 包工具 = 144；核心 ≈ 2.1k tokens（预算 ≤ 2.4k） | **30 核心 + 152 包工具（15 包）= 182**；新增三包合计 ≈ 3.05k tokens，**核心 30 与默认常驻不变**，仍满足 M0-5 |
| MCP over stdio 实现规范是否可直接编码？ | ⚠️ [agent/01](01-agent-protocol.md) §1 与 [specs/02](../specs/02-cli.md) §1 只说明了能力集合，未规定协议版本常量、分行帧格式、错误码映射、分页与返回结构 | §7 给出逐字段的 `initialize`、`tools/list`、`tools/call`、`resources/list`、`resources/read` 规范 + 40 条最小必测用例 |

**需要协调者裁决的 3 个开放问题**（有推荐默认值，不阻塞编码）：

1. **包拆分**：`2d`、`web` 作为新包（推荐，token 隔离清晰）还是并入 `look`/`release`（包数仍 13，但 `look` 会涨到 ≈ 18 工具）。本文按新包设计。
2. **XR 渲染后端阶段**：本文假设 `xr` 工具在 **模拟器优先**（无真实 OpenXR 运行时也能全量验证）下交付，真实 OpenXR 设备为可选后端；`xr.capabilities` 返回 `backend: "simulator" | "openxr" | "webxr"`。
3. **Three.js 的定位**：本文定位为**互操作/预览渲染器**（Web 端已有 Three.js 项目消费 Hephaestus 场景，或把场景嵌进 Three.js 页面），不是替代 S 档 `wgpu` 渲染器；WASM+WebGPU 导出（`target:"web"`）保持不变。

---

## 1. 现状审查（对既有 6 份文档的逐项核对）

### 1.1 已有能力盘点

| 文档 | 与 XR/2D/Web 相关的内容 | 缺口 |
|---|---|---|
| [agent/02](02-tool-catalog.md) §1.1、§2.4 | 核心 `play.start/stop/step/input/query/capture`；`play.query` 的 query 枚举：`entity`、`entities`、`expr`、`contacts`、`digest`、`perf`、`console`、`events`、`ai`、`animator`、`nav`、`feel`、`snapshot` | 无 `xr` query；`play.input` 只有 `key/axis/mouse/touch/script`；`play.capture` 只有单目 perspective/free 相机；`play.start` 无 XR 会话参数 |
| [agent/02](02-tool-catalog.md) §3.2、§3.12 | `view.render/compare/inspect`（`look`）；`export.info/run/compose`（`release`）；`export.run` 目标：`windows-x64`/`web`/`linux-x64`/`headless`/`macos-arm64` | 无 2D 专用工具（精灵/瓦片/像素相机仅作为渲染通道存在）；无 Three.js 导出目标或桥；无 WebXR 自检；`export.run` 无 `stereo`/`refreshHz` 概念 |
| [agent/02](02-tool-catalog.md) §2.1 | `project.create` 模板：`empty`、`platformer_2d`、`kart`、`fps`、`third_person`、`topdown`、`ui_app`、`multiplayer_kart` | 无 XR 模板（`xr_room`/`ar_place`）与 `threejs_embed` 模板 |
| [agent/01](01-agent-protocol.md) §4.1 | 14 个内置声明类型（13 个具名 + `custom.<name>` 模板）：`spec.passes`、`check.clean`、`no.console-errors`、`play.goal`、`feel.metric`、`perf.budget`、`digest.stable`、`replay.same`、`visual.same`、`reachable`、`world.valid`、`ui.clean`、`manual.approval`、`custom.<name>` | 无 XR 舒适度/WebXR 会话声明；`perf.budget` 只按 `{frameMs, gpuMs}` 判定，不区分 XR 的 72/90/120 Hz 截止时间与逐眼/重投影预算 |
| [agent/03](03-verification-stack.md) §3.1、§3.3 | `.hephspec.json` steps：`input/release/wait/...`；`expect` 项：`expr/event/audio/entity/component/digest/screenshot/feel/console/navReachable`；PlaySense 指标 | 无 XR 姿态/手势/控制器步骤与期望；无 `motionToPhotonMs`、`frameDropPct`、`comfortScore` 等指标；refraster 黄金图无立体/逐眼对照约定 |
| [agent/03](03-verification-stack.md) §2.3、§4.4 | L2 Critic 规则码：`critic-*`；证据包结构 `ev_<hex>` | 无 `xr-*` 规则码；证据包无 XR 遥测（逐帧时间、姿态轨迹、重投影计数）附件类型约定 |
| [specs/01](../specs/01-query-api.md) | 29 端点（16 GET + 13 POST）；`POST /v1/snapshot` 是**运行世界状态快照**（时间旅行用），与"场景图快照"同名不同物；只支持 `Authorization: Bearer` 头 | 无场景快照/增量、无 WebSocket、无 XR 位姿、无 Three.js 导出；浏览器 WebSocket 无法自定义 `Authorization` 头（认证缺口）；无 origin 校验 |
| [specs/02](../specs/02-cli.md) | `heph-agent [--project] [--transport stdio] [--print-tools] [--allow] [--version]`；`heph export run --target windows-x64\|web\|linux-x64\|headless\|macos-arm64` | 无 `heph xr`、`heph bridge`、`heph export threejs` 命令；无 `heph-agent --protocol-version`/`--print-resources`；`heph tools` 需接受新包名 |
| [specs/03](../specs/03-error-codes.md) | 7 类别 82 错误码；规则码域前缀表无 `xr`/`twod`/`threejs` | 缺 XR 会话/设备/WebXR、桥接断连与 origin 拒绝等错误码；缺 XR/2D/Three.js 规则码 |
| [architecture/04](../architecture/04-rendering.md) §6 | refraster 能力：深度+三角形+内置着色器子集，输出颜色 + 物体 ID + 深度 | 未定义立体渲染（每眼视锥/单趟实例化/多视图）、重投影、late-latching、90 Hz 截止；refraster 未定义立体输出 |
| [architecture/07](../architecture/07-audio-ui-2d-input.md) §3–4 | 2D 渲染通道、2D 物理、`input/actions.json`、触摸 | 无 2D 工具面与数据文件（`*.tilemap.json` 已在 §3 提到，但 [architecture/12](../architecture/12-data-and-project-format.md) §1 目录树未列出 `tilemaps/`、`sprites/`）；无 XR 输入源（6DoF 控制器/手部/手势）到 `InputFrame` 的映射说明 |
| [architecture/11](../architecture/11-build-export-platforms.md) §1 | 目标矩阵：`windows-x64`、`web`（WASM+WebGPU 完整游戏）、`linux-x64`、`headless`、`macos-arm64`；明确不做 `web-basic`（WebGL2 回退） | 无 `web-threejs`（Three.js WebGLRenderer/WebGPURenderer 互操作包）、无 `webxr` 运行时/验证、无 `xr-native`（OpenXR）目标，也未说明导出游戏能否跑 XR |
| [architecture/12](../architecture/12-data-and-project-format.md) §1、§3 | 目录树、清单字段、场景组件示例 | 无 XR 组件（`xrOrigin`/`xrRig`/`hand`/`xrInteractable`/`spatialAnchor`）与 2D 组件（`sprite`/`tilemap`/`light2d`）注册；无 `xr/` 配置目录；`heph.project.json` 无 `xr` 段与 `export.targets` 新值 |
| [agent/04](04-context-memory-knowledge.md) §1.2 | 一致性 CI 断言：核心 30、包合计 114、各包计数与 [agent/02](02-tool-catalog.md) 一致 | **新增工具后这些计数断言必须同步更新**（见 §8 合并清单），否则 `heph-docs-check` 必挂 |
| [delivery/01](../delivery/01-roadmap-milestones.md) | M0–M4 里程碑与出口条件 | 无 XR/2D/Three.js 的交付里程碑与验收条件；建议挂靠 M2（`2d`+`web`）与 M3（`xr` 真实设备） |

### 1.2 设计原则（延续既有约定）

1. **核心 30 不动**：不向核心加工具；新增能力全部走工具包，默认不进入上下文。
2. **四类语义与信封统一**：`xr.*`、`2d`、`web` 的写工具（如 `tilemap.paint`、`sprite.write`、`xr.locom.configure`、`threejs.export` 的落盘模式）仍接受 `ifRevision`/`dryRun`/`clientOpId`/`intent`/`claims`/`note`，返回 `WriteResult`；运行类工具（`xr.session.*`、`xr.comfort.measure`、`xr.webxr.verify` 等）不产生项目修订，但可产生证据。
3. **无设备、无 GPU、无浏览器也能验证**：XR 模拟器、refraster 立体输出、Three.js 无头验证（Node + headless-gl/WebGPU 或 Playwright + 软件渲染）是默认路径；真实设备/真实浏览器为可选加速路径，证据里标注 `environment.backend`。
4. **姿态流是确定性输入**：注入的 XR 位姿/按键/手部关节进入 `InputFrame`（与键鼠/手柄同一通道、同一哈希），因此可回放、可跨架构比对；**渲染/显示域**（timewarp、reprojection、asynchronous spacewarp、foveated rendering）是 cosmetic，不进哈希，只进 XR 性能证据。
5. **不改变 Query API 的边界**：仍然只回环、只读/运行控制，**不提供项目文件写接口**；桥接只做"把已提交的场景/运行状态同步给页面"与"把页面的用户输入回填为输入帧"，写项目仍走 MCP/CLI 命令信封。
6. **错误与规则可解释**：每个新错误码/规则码带注册表条目、`explain` 主题、正反 fixture（沿用 [specs/03](../specs/03-error-codes.md) §4 与 [agent/04](04-context-memory-knowledge.md) §1.2 的 CI 门禁）。

### 1.3 新增总量一览

| 项 | 既有 | 新增 | 新增后合计 |
|---|---|---|---|
| 核心工具 | 30 | 0 | 30（≈ 2.1k tokens，不变） |
| 工具包 | 12 | 3（`xr`、`2d`、`web`） | 15 |
| 包内工具 | 114 | 18 + 12 + 8 = 38 | 152 |
| 工具总数 | 144 | 38 | **182** |
| 声明类型（内置） | 14（含 `custom.<name>` 模板） | 2：`xr.comfort`、`webxr.passes` | 16 |
| 错误码 | 82 | 8（见 §6.1） | 90 |
| Query API 端点 | 29 | 8（见 §5） | 37（路径计） |
| 规则码域前缀 | 现有前缀表 | `xr-*`、`twod-*`、`threejs-*`、`bridge-*` | — |

---

## 2. 第 13 工具包：`xr`（18 工具，≈ 1.5k tokens）

> 定位：让 Agent 在**没有任何真实头显**的机器上完成"写 XR 场景 → 注入位姿/手势 → 自动试玩 → 舒适度/帧率 Critic → WebXR 导出验证"的完整闭环；同时无缝切换到真实 OpenXR 设备或浏览器 WebXR 会话。
> 启用：`tools.enable {enable:["xr"]}`。权限：读/运行类默认 `playtester`+ 可用；写类（`xr.locom.configure`）需 `agent`+。不自动授予设备权限（真实 OpenXR 需策略 `permissions.xr.devices` 允许，默认 `["simulator"]`）。

### 2.1 数据与概念模型（最小集）

| 概念 | 标识/文件 | 说明 |
|---|---|---|
| XR 配置 | `xr/xr.config.json`（项目级，可选） | 默认会话模式（`vr`/`ar`/`mr`）、目标刷新率（72/90/120）、移动/转向方式（smooth/snap/teleport）、vignette/FOV 隧道参数、舒适阈值档、默认设备档案 |
| 设备档案 | 内置 `profiles`（只读）+ 项目覆盖 | `sim.hmd_generic`、`sim.hmd_90hz`、`sim.hmd_120hz`、`sim.hmd_3dof`、`sim.phone_ar`、`sim.holo_mr` 等：IPD、eyeHeight、每眼 FOV/分辨率、刷新率、追踪量程、是否支持手部/眼动/passthrough/anchors/planeDetection |
| 场景组件（新增，见 §8 合并清单） | 场景内 | `xrOrigin`（追踪空间原点 `mode: "floor"\|"local"\|"view"`、`eyeHeight`、`worldScale`）；`xrRig`（头显+左右控制器/手部槽位、`tracking: "6dof"\|"3dof"`、`recenter`）；`xrInteractable`（`kind: "grab"\|"poke"\|"ray"\|"teleport"`、`maxDistanceM`、`haptic`）；`spatialAnchor`（`uuid`、`pose`、`persistent`）；`xrPanel`（世界空间 UI 面板，供 UI 舒适度 Critic 检查距离/角度/字号） |
| 姿态流 / XR InputFrame | 会话内，进入回放 | 每 tick：`head {pos, rot, valid, confidence}`；`controllers.left/right {pose, aim, buttons{trigger, grip, thumbstick[x,y], primary, secondary, menu}, touch, haptics[]}`；`hands.left/right {joints[26], gesture, confidence}`；`eye? {gaze, open}`；`anchors[]`/`planes[]` 夹具变化事件 |
| 模拟器后端 | `backend: "simulator"` | 纯确定性：位姿/输入由脚本或工具注入，按 `fixedHz` 采样为 `InputFrame`；不依赖 OS/OpenXR |
| 真实后端 | `backend: "openxr"`（原生）/ `"webxr"`（浏览器） | 通过宿主运行时采集；**仅用于实时试玩/验证**；回放仍以采样后的 `InputFrame` 为准 |

**坐标系与单位**（与 Three.js/WebXR 对齐）：右手系、Y 向上、米、前进 `-Z`；四元数 `[x, y, z, w]`（与场景 `transform.rot` 相同）；XR 会话内所有位姿为 `xrOrigin` 局部空间的 `trackingSpace` 位姿，`xr.session.status` 可返回 `originPose`（`xrOrigin` 在世界中的变换）。

### 2.2 工具清单（18）

| # | 工具 | 类 | 一句话 |
|---|---|---|---|
| 1 | `xr.capabilities` | 读 | 探测可用 XR 后端与设备档案：`{backends:[{kind:"simulator"\|"openxr"\|"webxr", available, runtime?, devices?}], profiles:[{id, refreshHz, fovDeg, renderRes, handTracking, eyeTracking, passthrough, anchors, planeDetection, tracking:"6dof"\|"3dof"}]}` |
| 2 | `xr.session.start` | 运行 | 在指定 play 会话上启动 XR 会话（`playId?`, `scene?`, `mode:"vr"\|"ar"\|"mr"`, `profile?`, `backend?`, `refreshHz?`, `renderScale?`, `tracking?`, `passthrough?:{alpha,brightness,occlusion}`, `anchors?`, `planes?`, `playSpace?:{sizeM:[w,h], shape:"rect"\|"stage"}`, `viewConfig?:{stereo:"singlePassInstanced"\|"multiPass", eyeFovDeg?}`）；等价于 `play.start {xr:{…}}`；返回 `{xrSessionId:"xrs_…", playId, backend, profile, refreshHz, deadlineMs, trackingSpace, originPose, warnings[]}` |
| 3 | `xr.session.stop` | 运行 | 结束 XR 会话（`xrSessionId?`, `playId?`, `keep?: "none"\|"replay"\|"evidence"`）；释放自动获取的 `play` 租约分支；返回最终会话摘要（tick、丢帧、追踪丢失次数） |
| 4 | `xr.session.status` | 读 | XR 会话状态：`{active, xrSessionId, playId, mode, backend, profile, refreshHz, deadlineMs, tick, halfRate, reprojection:{count, pct}, tracking:{state:"ok"\|"lost"\|"limited", sinceTick}, anchors, planes, controllers:[bindings], hands:[tracking], lastPoseTick, frame:{p50Ms,p95Ms,p99Ms}}` |
| 5 | `xr.headset.profile` | 读/元 | 读/覆盖会话内头显档案（`action:"get"\|"override"`, `profile?`, `override?:{ipdM?, eyeHeightM?, fovDeg?, renderRes?, refreshHz?}`）；覆盖仅对当前会话生效，不写项目；返回生效档案 + 重新计算的视锥 |
| 6 | `xr.headset.pose` | 运行 | **模拟头显位姿注入**：`{xrSessionId?, playId?, pose:{pos:[x,y,z], rot:[x,y,z,w], tracking?:"ok"\|"limited"\|"lost", linearVel?}` 或 `script:[{tick?, dtTicks?, pos, rot, ease?:"linear"\|"smoothstep"\|"step", valid?}]`, `relativeTo?:"origin"\|"last"` }`；单帧写入下一 tick 的 `InputFrame`，`script` 排入多 tick 时间线；返回 `{ok, tick, appliedTicks, inputSeq, digest}` |
| 7 | `xr.controller.pose` | 运行 | 注入控制器位姿：`{hand:"left"\|"right", pose:{pos, rot, aimRot?, gripRot?, valid?}, script?[]}`；`aimRot` 缺省 = 控制器前向 `-Z`；返回 `{ok, tick, appliedTicks, inputSeq}` |
| 8 | `xr.controller.input` | 运行 | 注入控制器按键/轴/触摸/震动请求回执：`{hand, buttons?:{trigger?, grip?, thumbstick?:[x,y], primary?, secondary?, menu?, touchPrimary?, touchSecondary?}, press?:"primary"\|..., release?:"primary"\|..., holdTicks?}`；返回本 tick 采样后的 `InputFrame` 片段 + `haptics[]`（模拟器记录的震动请求：`{hand, amplitude, durationMs, freqHz, tick}`，供规格断言） |
| 9 | `xr.hand.inject` | 运行 | 注入手部追踪：`{hand, joints:[{id, pos, rot, radius?}×26 或按关节名的 map], gesture?:"pinch"\|"grab"\|"point"\|"open"\|"fist", confidence?, script?[]}`；关节 id 遵循 OpenXR `XR_HAND_JOINT_*` 命名；缺省关节由 `gesture` + 手部姿态合成（确定性） |
| 10 | `xr.gesture.script` | 运行 | 高层手势/交互宏（一次调用排入多 tick 时间线）：`{gesture:"pinchClick"\|"grab"\|"poke"\|"rayClick"\|"teleportArc"\|"swipe"\|"twoHandScale"\|"thumbstickTurn", hand?, target?: uid \| [x,y,z], origin?: "controller"\|"hand"\|"gaze", durationTicks?, steps?:[{tick, do:"pinchStart"\|"pinchEnd"\|"aimAt"\|"moveTo"\|"release"\|"vibrate", ...}]}`；内部调用 6–9 的等价注入并记录起止 tick；返回 `{ok, startTick, endTick, timeline:[…]}` |
| 11 | `xr.anchor.fixture` | 运行 | 空间锚点夹具：`{action:"create"\|"update"\|"remove"\|"list"\|"clear"\|"cloud.save"\|"cloud.load", anchorId?, uuid?, pose?:{pos,rot}, attachedTo?: uid, persistent?: true, anchors?:[…]}`；`cloud.*` 读写 `.heph/xr/anchor-cloud.json`（会话/项目测试夹具，不写项目修订）；返回锚点表 + 被锚定实体的世界位姿 |
| 12 | `xr.plane.fixture` | 运行 | 平面检测夹具（AR/MR）：`{action:"set"\|"add"\|"remove"\|"list"\|"clear", planes:[{planeId, classification:"floor"\|"wall"\|"ceiling"\|"table"\|"seat"\|"door"\|"other", pose:{pos,rot}, sizeM:[w,h], boundary?:[[x,z]…], tracked?: true}]}`；供 hit-test、遮挡与放置类规格使用；返回平面表 + 命中统计 |
| 13 | `xr.raycast` | 读/运行 | XR 选择射线（与引擎 XR 交互系统同一实现）：`{xrSessionId?, from:"left"\|"right"\|"head"\|"gaze"\|{pos,dir}, maxDistanceM?, mask?:["ui","interactable","world","plane","anchor"], types?:[…]}`；返回 `{hits:[{kind:"entity"\|"ui"\|"plane"\|"anchor", uid?, elementId?, planeId?, anchorId?, distanceM, point, normal, surface}]}`；只读，不触发交互 |
| 14 | `xr.locom.configure` | 写 | 写 `xr/xr.config.json`（见 §2.1）：移动/转向模式（`locomotion:{move:"smooth"\|"teleport"\|"none", turn:"smooth"\|"snap"\|"none", snapAngleDeg: 30\|45\|60, speedMs, teleportMaxM}`）、舒适（`comfort:{vignette:"off"\|"on"\|"auto", vignetteStrength, tunnelingFovDeg, snapTransitionMs, cameraShake:"allow"\|"reduce"\|"off", accelerationMode}`）、默认会话/阈值；返回 `WriteResult`；改动触发 `xr-*` 静态规则重检 |
| 15 | `xr.comfort.measure` | 运行 | **舒适度测量**：在 XR 会话上运行脚本化头显/控制器运动（`scenario: {script:[…头显位姿…], locomotion?: "smoothMove"\|"snapTurn"\|"smoothTurn"\|"teleport"\|"elevation", durationS?}` 或引用 `.hephspec`/`xr/scenarios/<name>.json`），逐 tick 采样并计算：峰值线性加速度/加加速度、峰值角速度/角加速度、视野内人造运动占比（vection）、转向方式、vignette 覆盖、镜头被遮挡/穿模、tracking lost 时长、重投影比例、帧时间；返回 `{metrics:{peakLinearAccelMs2, peakAngularVelDegS, vectionScore, comfortScore, ...}, series:{…}, verdict:"comfortable"\|"marginal"\|"uncomfortable", issues:[{rule, tick, value, threshold}], evidenceId?}` |
| 16 | `xr.frame.measure` | 运行 | **XR 帧率/延迟测量**：`{xrSessionId?, frames?: 300, budget?: {refreshHz, frameMs?, gpuMs?, maxDroppedPct?, maxReprojectionPct?, maxMotionToPhotonMs?}, viewpoint?}`；测量每眼/每帧 CPU、GPU、合成耗时、截止时间命中率、丢帧/半帧（half-rate）、重投影次数、motion-to-photon 估计（姿态采样时间戳 → 显示提交时间戳）、双视图绘制调用与三角形；返回指标 + 是否满足 `budget`；可作为 `perf.budget` 的 XR 证据 |
| 17 | `xr.critic` | 运行/验证 | **XR Critic（静态 + 运行态）**：`{scope?: "scene"\|"session"\|"all", scene?, xrSessionId?, profile?, rules?:[…], fix?: "suggest"}`；静态查组件/配置/UI/交互/空间；运行态若存在会话则结合舒适度/帧率/追踪数据；返回问题列表（`{severity, code:"xr-…", message, pointer, hint, fix?, docs}`）；`session` 范围需要活动会话，`scene` 范围纯静态无需设备；写证据（`check.clean` 可包含 `xr-*` 规则，或由 `xr.comfort` 声明解除） |
| 18 | `xr.webxr.verify` | 运行/验证 | **WebXR 会话验证**：在无头浏览器（Playwright/Chromium，`--enable-features=WebXR` + 自定义 WebXR test 注入或 Three.js/导出的 WebXR 页面）或 WebXR 模拟器中对指定页面/导出物运行会话脚本（`target: "web" \| "web-threejs" \| {url}`, `mode:"immersive-vr"\|"immersive-ar"\|"inline"`, `profile?`, `features?:["hand-tracking","hit-test","anchors","plane-detection","layers","passthrough","bounded-floor"]`, `script:[…]`, `budgets?`）；验证：`navigator.xr.isSessionSupported` 探测、会话创建、`XRSession.requestReferenceSpace`、`requestAnimationFrame` 帧循环、`XRInputSource` 与手柄/手部事件、`hit-test`/`anchors` 结果、退出/重入、无未处理异常与控制台 error、帧率与重投影；返回 `{supported, session:{…}, steps:[…], frame:{…}, console:{errors, warnings}, attachments, verdict}`；可解除 `webxr.passes` 声明 |
| — | — | — | 扩展到既有工具（不新增名字）：见 §2.6 |

### 2.3 关键工具参数细节（实现契约）

**`xr.session.start`** 请求/响应示例：

```json
// request
{
  "playId": "play",
  "scene": "scenes/main.scene.json",
  "mode": "vr",
  "backend": "simulator",
  "profile": "sim.hmd_90hz",
  "refreshHz": 90,
  "tracking": "6dof",
  "playSpace": { "sizeM": [3, 3], "shape": "rect" },
  "viewConfig": { "stereo": "singlePassInstanced" },
  "ifRevision": 122,
  "intent": "启动 90Hz VR 模拟会话验证传送门场景"
}
// response
{
  "ok": true,
  "status": "applied",
  "xrSessionId": "xrs_4f1a90c2",
  "playId": "play",
  "mode": "vr",
  "backend": "simulator",
  "profile": {
    "id": "sim.hmd_90hz", "refreshHz": 90, "fovDeg": [96, 96],
    "renderRes": [1832, 1920], "ipdM": 0.063, "eyeHeightM": 1.65,
    "handTracking": true, "eyeTracking": false, "passthrough": false,
    "anchors": false, "planeDetection": false, "tracking": "6dof"
  },
  "deadlineMs": 11.111,
  "trackingSpace": "stage",
  "originPose": { "pos": [0, 0, 0], "rot": [0, 0, 0, 1] },
  "warnings": [],
  "session": { "revision": 122, "tokensReturned": 212 }
}
```

- `mode` 与 `profile` 能力冲突（如 `mode:"ar"` 但档案 `passthrough:false`）→ 返回 `HEPH-CONTRACT-RANGE`（或 `HEPH-CONTRACT-SCHEMA-INVALID`，带 `pointer` 与可选档案建议）；`backend:"openxr"` 不可用 → `HEPH-PLAY-XR-DEVICE-UNAVAILABLE`（`hint`: "使用 backend:\"simulator\" 或安装 OpenXR 运行时"）。
- 会话自动获取 `play` 租约（同 `play.start`），并在 `play.stop` 或 `xr.session.stop` 时释放。
- 会话内 `fixedHz` 仍是模拟 tick 率（默认 60）；`refreshHz` 是渲染/显示率（72/90/120）；tick 与渲染帧解耦，规则见 §4.6。

**`xr.headset.pose`**（单帧与时间线两种形态）：

```json
{
  "xrSessionId": "xrs_4f1a90c2",
  "script": [
    { "dtTicks": 0, "pos": [0, 1.65, 0], "rot": [0, 0, 0, 1], "ease": "step" },
    { "dtTicks": 30, "pos": [0, 1.65, -1.5], "rot": [0, 0.2588, 0, 0.9659], "ease": "smoothstep" },
    { "dtTicks": 60, "pos": [0, 1.65, -3.0], "rot": [0, 0.5, 0, 0.866], "tracking": "ok" }
  ]
}
```

- 时间线语义：`dtTicks` 相对**上一条**（首条相对当前 tick）；`ease` 只作用于位置与旋转（slerp）插值；`tracking:"lost"` 时引擎使用最后有效位姿并置 `tracking.state="lost"`（供规格断言追踪丢失回退行为）；旋转会规范化（`w ≥ 0` 同 [architecture/12](../architecture/12-data-and-project-format.md) §3）；非单位四元数→自动归一化；含 NaN/Inf → `HEPH-CONTRACT-RANGE` 或 `HEPH-PLAY-XR-POSE-REJECTED`（实现约定：静态 schema 范围错误用 CONTRACT；运行期被引擎拒绝用 PLAY，见 §6.1）。
- **确定性**：`script` 展开的每 tick 姿态与控制器/手部/按钮一同序列化为 `XrInputFrame` 并进入 `InputFrame`，因此 `digest` 与回放包含 XR 输入。`xr.*` 注入**不写项目**，不产生修订。

**`xr.gesture.script`** 的 `steps` 会展开为底层注入并校验可达性：如 `aimAt {target: uid}` 在 `origin:"controller"` 时计算控制器到目标的姿态方向（不瞬移实体，只转姿态）；`teleportArc` 只记录"请求传送"，真正传送由场景行为/`xrInteractable` 逻辑处理（与真实设备一致）。若 `target` 不存在 → `HEPH-PLAY-ENTITY-NOT-FOUND`。

**`xr.comfort.measure`** 输入与输出：

```json
// request（内联场景；也可 scenario:"xr/scenarios/room_teleport.json"）
{
  "xrSessionId": "xrs_4f1a90c2",
  "scenario": {
    "locomotion": "smoothMove",
    "speedMs": 3.0,
    "script": [
      { "dtTicks": 0, "pos": [0, 1.65, 0], "rot": [0, 0, 0, 1] },
      { "dtTicks": 120, "pos": [0, 1.65, -6], "rot": [0, 0, 0, 1], "ease": "smoothstep" }
    ]
  },
  "budget": { "maxPeakLinearAccelMs2": 3.0, "maxPeakAngularVelDegS": 120, "minComfortScore": 0.7 },
  "claims": [{ "id": "xr1", "type": "xr.comfort", "scenario": "xr/scenarios/room_teleport.json", "profile": "sim.hmd_90hz" }]
}
// response（摘要 + 序列）
{
  "ok": true,
  "verdict": "comfortable",
  "metrics": {
    "peakLinearAccelMs2": 0.42, "peakLinearJerkMs3": 1.1,
    "peakAngularVelDegS": 35.0, "peakAngularAccelDegS2": 90.0,
    "vectionScore": 0.12, "vignetteCoveragePct": 86.0,
    "trackingLostTicks": 0, "reprojectionPct": 1.2,
    "comfortScore": 0.84
  },
  "issues": [],
  "evidenceId": "ev_7c1d…",
  "series": { "tick": [0, 1, "…"], "linearAccelMs2": [0, 0.1, "…"], "angularVelDegS": [0, 5, "…"] }
}
```

- **指标定义**（写入 `explain` 文档与 `feel.report` 指标表）：
  - `peakLinearAccelMs2`：头显世界空间线速度的有限差分峰值加速度（`DF32` 采样，窗口 1 tick）；`peakLinearJerkMs3` 为其变化率。
  - `peakAngularVelDegS` / `peakAngularAccelDegS2`：头显朝向角速度峰值（由连续位姿旋转差分，单位 deg/s）。
  - `vectionScore`（0–1）：**人造**运动导致的视野运动占比（排除用户主动转头；由脚本化位姿/移动模式推导），越高越易晕。
  - `vignetteCoveragePct`：移动期间 FOV 隧道/暗角覆盖的屏幕面积比例（读渲染后处理配置 + 实际 pass 覆盖）。
  - `comfortScore`（0–1）：加权综合分 = `w1·f(accel) + w2·f(angular) + w3·f(vection) + w4·f(vignette) + w5·f(turnMode) + w6·f(stability)`；权重默认值在 `xr/xr.config.json` 的 `comfort.weights`，档位阈值 `comfortable ≥ 0.75`、`marginal 0.5–0.75`、`uncomfortable < 0.5`；默认权重表由注册表固化并在 `explain.get {topic:"xr:comfort"}` 公布（**可复算、版本化**）。
  - 眩晕问卷（SSQ）不在此测量——本工具测的是**可复现的刺激量**而不是人的主观感受；报告明确标注 `limitations: ["comfortScore 是基于阈值的启发式，不代表个体差异"]`。

**`xr.frame.measure`** 指标：`deadlineHitPct`、`droppedFrames`、`halfRateFrames`、`reprojectionCount/Pct`、`gpuMs:{p50,p95,p99}`、`cpuMs:{game,render,compositor}`、`motionToPhotonMs:{p50,p95}`、`drawsPerEye`、`trianglesPerEye`、`renderScale`、`degraded`。默认预算：`refreshHz` 来自会话；`maxDroppedPct: 1`、`maxReprojectionPct: 5`、`maxMotionToPhotonMs: 20`；每眼 GPU ≤ `1000/refreshHz − 2.0ms`（留合成余量，90Hz 时 ≈ 9.1 ms）。

### 2.4 新增声明类型（Claim）

| type | 参数 | 由什么解除 | 说明 |
|---|---|---|---|
| `xr.comfort` | `scenario`（内联或 `xr/scenarios/<name>.json`）, `profile?`, `budget?: {maxPeakLinearAccelMs2?, maxPeakAngularVelDegS?, minComfortScore?, maxReprojectionPct?}`, `mode?:"vr"\|"ar"\|"mr"` | `xr.comfort.measure`（+ `xr.critic` 无 error 级 `xr-comfort-*` 问题）通过预算 | 证据绑定修订 + `xr/xr.config.json` + 相关场景 scope；失败示例见 `xr-comfort-accel-high` |
| `webxr.passes` | `target: "web" \| "web-threejs" \| {url}`, `mode`, `features?`, `script?` | `xr.webxr.verify` 全部步骤通过且无控制台 error | 证据含浏览器版本、WebXR 后端（真机/模拟器）、逐帧指标 |

> 既有 `perf.budget` 扩展：`budget` 可写 `{xr: {refreshHz, droppedPct, reprojectionPct, motionToPhotonMs}}`，由 `xr.frame.measure` 解除；既有 `spec.passes` 通过 `.hephspec` 的 `setup.xr` 与 `xr*` 步骤覆盖 XR 玩法规格。

### 2.5 新增规则码（`xr-*`，25 条，建议默认严重度）

| 域 | 规则码 | 默认严重度 | 检查内容 / 建议阈值 |
|---|---|---|---|
| 渲染/帧率 | `xr-frame-rate-low` | error | 实测 `deadlineHitPct < 95%` 或刷新率低于项目 `xr.config.refreshHz` 目标 |
| | `xr-frame-missed-spike` | warning | P99 帧时间 > 2× 截止时间；或单帧 GPU > 1.5× 预算 |
| | `xr-reprojection-high` | warning | `reprojectionPct > 5%`（90Hz）或 `> 3%`（120Hz） |
| | `xr-motion-to-photon-high` | warning | `motionToPhotonMs.p95 > 20 ms` |
| | `xr-stereo-draws-exceeded` | info | 双眼总 draw call 超过预算（默认 300/眼） |
| 舒适度 | `xr-comfort-accel-high` | error | 脚本化运动 `peakLinearAccelMs2 > 3.0` 且无 vignette/teleport 缓解 |
| | `xr-comfort-angular-high` | error | `peakAngularVelDegS > 120` 或 `peakAngularAccelDegS2 > 400` |
| | `xr-comfort-smooth-turn-no-vignette` | warning | 启用 smooth turn 且 `comfort.vignette == "off"` |
| | `xr-comfort-snap-angle-invalid` | warning | `snapAngleDeg ∉ {30, 45, 60}` 或 `snapTransitionMs > 200` |
| | `xr-comfort-camera-shake` | warning | 玩法相机震动/屏幕晃动强度 > 阈值且 `cameraShake != "off"`/`"reduce"` |
| | `xr-comfort-teleport-instant-no-fade` | info | teleport 无淡入淡出（fade < 100 ms）或落点提示缺失 |
| | `xr-comfort-height-mismatch` | warning | 玩家眼高与坐/站模式配置不一致（created 相机高度差 > 0.25 m） |
| 交互/UI | `xr-ui-too-close` | error | `xrPanel`/世界 UI 距眼 < 0.35 m（或 > 6 m 且字号 < 0.9° 视角） |
| | `xr-ui-angle-extreme` | warning | 主要 UI 位于视线水平 ±30° 之外或无重定位（recenter） |
| | `xr-ui-text-too-small` | error | 视场角字号 < 0.8°（约 90Hz 下 < 18 px 在 1080p 级每眼分辨率） |
| | `xr-interact-out-of-reach` | error | `xrInteractable` 超出可达范围（ray 类到最近可达距离 `> maxDistanceM`；grab 类无手部可达路径） |
| | `xr-controller-no-bindings` | warning | `xrRig` 控制器槽位未绑定输入动作/交互行为 |
| | `xr-tracking-loss-no-fallback` | warning | 追踪丢失时无回退策略（黑屏/瞬移/软锁风险） |
| 空间 | `xr-playspace-too-small` | warning | `playSpace` 小于建议值（站立 2×2 m / 坐姿 1×1 m）且玩法需要走动 |
| | `xr-anchor-unattached` | info | 存在未附着实体的 `spatialAnchor`（或持久锚点在场景中无对应实体） |
| | `xr-plane-unclassified` | warning | 平面检测夹具中参与放置的平面 `classification == "other"` 且无显式过滤 |
| | `xr-passthrough-occlusion-missing` | warning | AR/MR 中需要遮挡的实体无遮挡代理/深度提交 |
| 会话/WebXR | `xr-session-feature-unsupported` | error | 场景/脚本需要 `anchors`/`hands`/`eye-tracking`，但目标档案或 WebXR 会话未请求/不支持 |
| | `xr-webxr-session-failed` | error | `xr.webxr.verify` 会话创建失败、未获 reference space 或 `requestAnimationFrame` 断流 |
| | `xr-webxr-console-error` | error | 验证期间控制台出现未处理错误 |

> 新增规则码 = 注册表条目 + `explain` 文档 + 正反 fixture；CI 断言的规则计数与 [specs/03](../specs/03-error-codes.md) 表同步更新（见 §8）。`xr.playspace`/`xr-panel` 等组件字段的 schema 范围错误仍用 `HEPH-CONTRACT-*`。

### 2.6 对既有工具的增量扩展（不改工具名、不改核心 30）

| 既有工具 | 新增参数/取值 | 语义 |
|---|---|---|
| `play.start` | `xr?: {mode, backend?, profile?, refreshHz?, playSpace?, passthrough?}` | 等价于 `xr.session.start`（在启动 play 时一并对齐），返回里多 `xrSessionId` |
| `play.input` | `xr?: {head?, controllers?, hands?, buttons?}` 或 `script` 中出现 `xr` 帧 | 与 `xr.headset.pose`/`xr.controller.*` 同一注入实现；`play.input` 的 `script` 每帧可带 `xr` 字段（进回放） |
| `play.query` | `query:"xr"`（会话/追踪/输入/锚点/平面摘要）、`query:"xrComfort"`（最近一次舒适度样本） | 只读；`query:"xr"` 需要活动 XR 会话否则返回 `{active:false}` 而非报错 |
| `play.capture` | `camera: "xrHead"`、`stereo?: "left"\|"right"\|"sideBySide"\|"topBottom"`、`view?: "left"\|"right"` | 立体抓帧：`sideBySide` 返回拼接图 + 每眼元数据；refraster 与 GPU 后端均支持；证据里标注 `stereo` 与 `eye` |
| `view.render` / `view.compare` | `stereo?: "left"\|"right"\|"sideBySide"`、`eyeFovDeg?` | 立体视角渲染/对比；无立体基线时不自动创建 |
| `check.run` | `profile: "xr"`（新增档位：L0+XR 静态规则 + `xr.critic {scope:"scene"}`；`full` 档自动包含 XR 静态规则，若有活动 XR 会话再加运行态） | 不改既有档位语义；`xr` 档耗时 < 2 s |
| `test.run` | `setup.xr?: {mode, profile, refreshHz, playSpace?, anchors?, planes?}`；步骤 `do:"xr"`（内联姿态/手势时间线）；`expect.xr`（舒适度/帧率/追踪断言）；`expect.screenshot.stereo` | `.hephspec` 在 XR 会话内运行；详见 §4.6 扩展 schema 要点 |
| `feel.report` | 指标新增：`motionToPhotonMs`、`frameDropPct`、`reprojectionPct`、`comfortScore`、`peakLinearAccelMs2`、`peakAngularVelDegS`、`snapTurnLatencyMs`、`controllerPoseLatencyMs`、`teleportArrivalTimeMs` | 单次测量或 A/B（同站位/同姿态时间线）；写入证据 |
| `export.info` / `export.run` | `target: "web-threejs"`（§4.4）、`xr?: {refreshHz?, stereo?, passthrough?}`；`export.info` 返回 XR/WebXR 支持矩阵 | `export.run {target:"web", verify:"full"}` 时若项目含 `xr` 配置则自动追加 `xr.webxr.verify` 冒烟 |
| `tools.enable` | 新包名 `xr`、`2d`、`web` | 启用/停用；`list` 输出新增三包工具数、token 估算、权限要求 |
| `project.create` | 模板新增 `xr_room`、`ar_place`（AR 平面放置）、`threejs_embed` | 模板自带规格与 `heph://recipes/xr-*` |
| `heph://` 资源 | `heph://schema/xr/profiles`、`heph://schema/xr/components`、`heph://docs/guides/xr-comfort`、`heph://recipes/xr-room-teleport`、`heph://recipes/xr-ar-placement`、`heph://schema/threejs/mapping`、`heph://schema/2d/components` | 由注册表/手写指南生成；`explain.get` 增加 `kind: "xr"` 与 `kind: "threejs"` 主题 |

---

## 3. 第 14 工具包：`2d`（12 工具，≈ 0.9k tokens）

> 定位：把 [architecture/07](../architecture/07-audio-ui-2d-input.md) §3 的 2D 渲染/物理能力变成 Agent 可写、可查、可验的工具面。2D 与 3D 共享同一项目结构、行为脚本、UI、音频、网络与验证栈（[architecture/07](../architecture/07-audio-ui-2d-input.md) §3），区别只在相机/渲染通道/平面物理，所以本包只补"2D 专属数据与验证"，**不重复**已有的 `entity.*`、`behaviour.*`、`input.configure`、`play.*`。
> 启用：`tools.enable {enable:["2d"]}`。权限：写工具需 `agent`+；读/校验 `observer`+。

### 3.1 数据模型增量（提案，需注册进 `heph-schema`）

| 文件/组件 | 形态 | 说明 |
|---|---|---|
| `tilemaps/<name>.tilemap.json` | `{formatVersion:1, id:"tilemap/<name>", tilesets:[{id, texture, tileSize:[w,h], tileCount, margin, spacing, columns, collision:{tiles:{[idx]: shape}}, tags?}], layers:[{id, name, kind:"tiles"\|"objects"\|"collision", encoding:"dense"\|"sparse"\|"rle", width, height, offset?:[x,y], opacity, parallaxFactor?:[fx,fy], sortingLayer?, collision?:bool, visible, cells?:[...], objects?:[{id, kind, pos, size?, props}]}], rules?:{ruleset:"wang"\|"bitmask", sets:[…]}, meta?}` | 与 [architecture/07](../architecture/07-audio-ui-2d-input.md) §3 的 `*.tilemap.json` 对齐；**写入必须确定性编码**（dense 数组按行主序）且走 `heph-format` 规范 JSON；图块碰撞形状复用 2D collider 投影 |
| `sprites/<name>.sprite.json` | `{formatVersion:1, id:"sprite/<name>", atlas?, nineSlice?:{insets:[l,t,r,b]}, anchor?:[ax,ay], clips:{[name]:{frames:[{rect:[x,y,w,h], durationTicks?, events?:[{name, atFrame}]}], loop, fps?}}, sortPoint?, pixelsPerUnit?}` | 供 `sprite` 组件与 `ui` 的 `Image`/`NineSlice` 复用；帧事件进入 `EventLog`（确定性） |
| 场景组件 `sprite` | `{sprite:"sprite/<name>", clip?, autoplay?, sortingLayer?, order?, flip?:[fx,fy], color?, material?, billboard?}` | 取代裸 `renderable` 的 2D 路径；渲染仍属 cosmetic，**动画状态机时间/事件属于 sim** |
| 场景组件 `tilemap` | `{file:"tilemap/<name>", layerMask?, sortingLayer?}` | 加载时铺开碰撞层到 2D 物理；编辑走 `tilemap.paint`（整文件写） |
| 场景组件 `light2d` | `{type:"point"\|"directional", color, intensity, radius?, normalMap?, castsShadow?, shadowSoftness?, mask?}` | 2D 光照；预算受 `twod.critic` 检查 |
| 场景组件 `camera2d`（或 `camera` 扩展字段） | `{projection:"orthographic", orthoHeight, pixelsPerUnit, pixelPerfect:"on"\|"off", snapToPixel:true, deadZone?, damping?, bounds?, zoomRange?:[min,max], follow?: uid}` | 像素完美相机（整数缩放 + 像素对齐）为默认档；`camera` 现有字段保持兼容 |
| 清单字段 | `render.mode: "3d"\|"2d"\|"mixed"`（默认 `"3d"`）；`render.pixelPerfect: {enabled, minZoom?}` | 驱动独立 2D 通道的装配顺序（[architecture/04](../architecture/04-rendering.md) §2.1、[architecture/07](../architecture/07-audio-ui-2d-input.md) §3） |
| 规则码前缀 | `twod-*` | 见 §3.3 |

> 命名说明：规则码/错误码不接受以数字开头的标识符，故 2D 规则码统一用域前缀 `twod-*`；工具名沿用约定前缀 `tilemap.*`、`sprite.*`、`camera2d.*`、`light2d.*`、`layers2d.*`、`physics2d.*`、`pixel.*`、`twod.critic`。

### 3.2 工具清单（12）

| # | 工具 | 类 | 关键参数 | 语义 / 返回 |
|---|---|---|---|---|
| 1 | `tilemap.read` | 读 | `{file \| id, layer?, region?:{x,y,w,h}, detail?:"summary"\|"full"}` | 读瓦片地图摘要：图块集、图层表（尺寸/编码/可见/碰撞/排序层）、对象层、规则集、统计（图块数、空层、悬空引用 `twod-tilemap-dangling-ref` 预检）；`full` 或 `region` 返回单元格 |
| 2 | `tilemap.paint` | 写 | `{file, layer, brush:"paint"\|"erase"\|"fill"\|"rect"\|"line"\|"auto", tile?: idx, tiles?: idx[], region?:{x,y,w,h}, cells?:[[x,y,tile]…], tileset?: id, applyRules?: true}` | 编辑瓦片（走命令信封，返回 `WriteResult`）；`fill` 为 4 邻域洪水填充；`auto` 按规则集重算受影响区域；自动同步碰撞层（若图层 `collision:true`）并返回受影响单元格数/碰撞形状数；非法 tile idx → `HEPH-CONTRACT-RANGE`（`pointer: "tilemap/<name>#layers[i].cells[x,y]"`）；超大批量（> 65,536 格）返回 `HEPH-CONTRACT-RANGE` 提示用 `region` |
| 3 | `tilemap.layer` | 写 | `{file, action:"add"\|"remove"\|"reorder"\|"set", layer?, index?, props?:{name, kind, encoding, width?, height?, visible?, opacity?, parallaxFactor?, sortingLayer?, collision?, offset?}}` | 图层增删改/重排；删除非空层需 `force:true` 否则 `conflict.value` 提示；返回 `WriteResult` + 引用该层的对象层/实体检查 |
| 4 | `tilemap.rules` | 写 | `{file, action:"list"\|"set"\|"remove"\|"simulate", ruleset?:{kind:"bitmask"\|"wang", name, tileset?, mapping:{[mask]: tileIdx \| [tileIdx…]}, weights?}, region?}` | 自动瓦片规则写入/查看；`simulate` 只读返回给定区域按当前规则重算后的结果（不落盘）；规则缺少部分掩码时返回诊断 `twod-tilemap-rule-incomplete`（warning） |
| 5 | `sprite.write` | 写 | `{path?: "sprites/<name>.sprite.json", id?, atlas?, clips?, nineSlice?, anchor?, pixelsPerUnit?, edits?:[{find,replace,all?}]}` | 整文件写或（对 JSON 不适用 `edits`；`edits` 保留给未来文本精灵表）——**实现约定：`sprite.write` 只接受结构参数 `clips`/`nineSlice`/`anchor` 与 `removeClips`**；校验图集/纹理存在（`HEPH-CONTRACT-MISSING-REF`）、帧矩形在纹理边界内（`twod-sprite-frame-out-of-bounds`）、clip 非空 |
| 6 | `sprite.atlas` | 运行 | `{action:"pack"\|"inspect"\|"verify", atlas?, textures?:[path], maxSize?: 2048, padding?: 2, extrude?: 1, out?: "sprites/<name>.atlas.json"}` | 打包图集（`pack` 产出资产生成记录 + 映射，写 `assets/` 派生对象并返回资产哈希）或检查现有图集：缺帧、重复帧、空白帧、越界、出血（`twod-sprite-atlas-bleed`）；`verify` 返回结构化结果 + 证据 |
| 7 | `camera2d.configure` | 写 | `{scene, uid?, projection?: "orthographic", orthoHeight?, pixelsPerUnit?, pixelPerfect?, snapToPixel?, deadZone?:[w,h], damping?, bounds?:{min:[x,y], max:[x,y]}, zoomRange?:[min,max], follow?: uid}` | 写 2D 相机组件（`entity.set` 的 2D 语义封装）；`zoom` 为非整数倍且 `pixelPerfect:"on"` 时返回 warning `twod-pixel-camera-non-integer-scale` 并给出建议 `orthoHeight`；返回 `WriteResult` |
| 8 | `light2d.configure` | 写 | `{scene, uid?, action:"set"\|"remove"\|"list", light?:{type, color, intensity, radius?, normalMap?, castsShadow?, shadowSoftness?, mask?}, ambient?:{color, intensity}}` | 写/读 2D 灯；检查灯数/阴影投射体预算（默认 ≤ 32 盏/屏幕可见、≤ 4 投射阴影，超限 warning `twod-light2d-over-budget`）；返回 `WriteResult` |
| 9 | `layers2d.configure` | 写 | `{scene, sortingLayers?:[{name, order, gap?}], ySort?: bool, parallax?:{layers:[{name, factor:[fx,fy], repeat?:bool, autoScroll?:[vx,vy], texture?, depth?}] , camera?}, remove?: [names]}` | 写排序层（含 Y-sort 开关）与视差背景层；引用不存在的 sortingLayer → `twod-sorting-layer-undefined`（error）；返回 `WriteResult` |
| 10 | `physics2d.check` | 校验 | `{scene?, profile?: "fast"\|"standard", include?:["planar","shapes","tileCollision","controller","triggers","oneWay"]}` | 校验 2D 物理一致性：动态/运动学刚体是否 `planar:"xy"`（或 `"xz"`，按项目 2D 平面配置）、2D 形状投影合法（圆/胶囊/盒/多边形在平面内的退化检查）、瓦片碰撞层 == 视觉碰撞标记、`characterController` 的 `side_scroll` 参数（半径/高度比例、台阶、单向平台穿透）、触发器 mask；返回诊断列表 + 可选证据；不改项目 |
| 11 | `pixel.assert` | 运行/读 | `{playId?, camera?: "player"\|"2d"\|uid, checks:["integerScale"\|"pixelSnap"\|"tileGridAlign"\|"ppuConsistency"\|"atlasBleed"\|"textPixelScale"], camera2d?: uid}` | 像素级结构断言（无需黄金图）：整数缩放比（视口像素 / 虚拟像素为整数）、相机与静态精灵像素对齐误差（≤ 0.5 px）、瓦片与碰撞网格对齐、场景 PPU 一致（同屏精灵 pixelsPerUnit 差异）、图集采样无出血、UI 与 2D 世界缩放比一致性；返回 `{checks:[{id, pass, actual, expected, tolerance}], pass}`；可在 `.hephspec` 用 `expect` 引用（§4.6） |
| 12 | `twod.critic` | 运行/验证 | `{scene?, profile?: "static"\|"runtime", rules?:[…]}` | 2D Critic：静态规则（§3.3 全部）+ `profile:"runtime"` 时结合 `pixel.assert` 与 `ui.check`（2D 项目里 UI 默认按 `pixelScale` 适配）产出问题列表；可作为 `check.run {profile:"standard"}` 的一部分或独立调用；可产生证据 |

### 3.3 新增规则码（`twod-*`，16 条）

| 规则码 | 默认严重度 | 触发条件 |
|---|---|---|
| `twod-pixel-camera-non-integer-scale` | warning | `pixelPerfect:"on"` 但当前缩放（视口/orthoHeight/PPU）非整数倍或存在亚像素抖动风险 |
| `twod-pixel-camera-missing` | warning | `render.mode == "2d"` 且起始相机未启用像素完美/正交 |
| `twod-sprite-missing-clip` | error | `sprite` 组件引用的 clip 不存在或 clip 无帧 |
| `twod-sprite-frame-out-of-bounds` | error | clip 帧矩形超出图集/纹理边界 |
| `twod-sprite-anchor-off-texture` | warning | 锚点 [ax,ay] 超出 [0,1] 或位于空白像素 |
| `twod-sprite-atlas-bleed` | warning | 图集相邻帧无 padding/extrude 且采样器为双线性，可能出血 |
| `twod-sprite-ppu-mismatch` | warning | 同屏可见精灵 `pixelsPerUnit` 不一致（> 2 倍差异） |
| `twod-tilemap-dangling-ref` | error | 图层引用了不存在的 tileset/tile、对象层引用不存在的 sprite/prefab |
| `twod-tilemap-collision-mismatch` | error | 标记 `collision:true` 的瓦片在碰撞层缺失/多余，或碰撞形状与图块尺寸不符 |
| `twod-tilemap-rule-incomplete` | warning | 自动瓦片规则缺少部分位掩码映射或权重和为 0 |
| `twod-tilemap-layer-empty` | info | 图层无任何单元格/对象 |
| `twod-sorting-layer-undefined` | error | 实体/图层引用了未在排序层表定义的 `sortingLayer`（或 Y-sort 与显式 order 冲突） |
| `twod-parallax-layer-missing` | error | 视差层引用缺失纹理/精灵，或 factor 为 [0,0]（退化为静态背景） |
| `twod-light2d-over-budget` | warning | 可见 2D 灯 > 32 或阴影投射灯 > 4（默认预算，可被 `budget.set` 覆盖） |
| `twod-physics2d-planar-missing` | error | 2D 模式下受物理影响实体缺少 `planar` 约束或 2D 形状在平面内退化（半径/厚度为 0） |
| `twod-oneway-platform-invalid` | warning | 单向平台缺少方向标记/碰撞层配置，或 `side_scroll` 控制器未开启单向穿透 |

### 3.4 验收

- `tilemap.paint` → `tilemap.read` 往返一致；同一批 `cells` 无论提交顺序，规范写出字节一致；碰撞层自动同步后的实体接触事件在规格中可断言。
- `twod.critic` 对 `platformer_2d` 模板 0 error；缺陷注入（缺 clip、像素相机非整数、悬空 sortingLayer、碰撞瓦片错位）全部检出并产出规则码。
- `pixel.assert` 在 refraster 后端（无 GPU）可全部执行；`view.render` 黄金图基线覆盖 2D 通道（[architecture/04](../architecture/04-rendering.md) §6 已有 2D 标准场景）。
- 2D 规格与 3D 规格共用同一 `test.run`/`hephspec`（`setup.render:"refraster"` 即可），不引入第二套测试 runner。

---

## 4. 第 15 工具包：`web`（8 工具，≈ 0.65k tokens）— Three.js 导出与实时场景同步

> 定位：让 Hephaestus 成为 **Three.js 页面的权威场景源**——场景/材质/灯光/动画/行为可以用 Agent + 验证栈开发，再以导出包（`target:"web-threejs"`）或 WebSocket 实时桥（`bridge.*` + `/v1/ws/bridge`）同步到 Three.js 页面渲染；同时也支持把浏览器里的 Three.js 预览当作"外接视口"来审查（不替代 S 档 `wgpu` 渲染器，见 §0 开放问题 3）。
> 启用：`tools.enable {enable:["web"]}`。运行桥接需要 daemon 运行；`bridge.start` 的 origin 白名单受策略约束（`permissions.bridge.origins`，默认仅 `http://127.0.0.1:*` 与 `http://localhost:*`）。

### 4.1 同步模型

```
            写命令（MCP/CLI/Studio）
                    │
                    ▼
          Workspace Host ──修订 rev N──▶ 场景快照（canonical scene + assets 清单 + sceneHash）
                    │                                   │
                    │ /v1/scene/snapshot  /v1/scene/delta（HTTP，含 ETag / NDJSON）
                    │ /v1/ws/bridge（WebSocket：scene.delta / runtime.delta / xr.pose / perf）
                    ▼                                   ▼
         Three.js 页面（浏览器/Node）◀── 场景图 + 材质 + 动画 + 行为 JS bundle
                    │
                    └─（可选，interactive 模式）用户输入 → /v1/input 或 WS input.frame → 引擎（只影响 play 会话，不写项目）
```

- **三条同步通道**（互不混淆）：
  1. **场景/修订同步**（`scene` topic）：项目数据（场景图、组件、材质、环境、场景内动画/预制体展开结果），以修订为单位；`GET /v1/scene/snapshot`、`GET /v1/scene/delta`、WS `scene.*`。
  2. **运行态同步**（`runtime` topic）：play 会话每 tick 后的**实体运行状态**（动态实体的世界变换、可见性、动画状态、`ctx.visual` 写入的表现参数），以 tick 为单位；只包含变化项，不进入场景修订；来自 WS `runtime.delta`（或 `GET /v1/entities` 轮询兜底）。
  3. **XR 位姿流**（`xr` topic）：头显/控制器/手部位姿与按钮（双向：引擎模拟器→页面渲染，或页面 WebXR/设备→引擎作为输入源时经 `/v1/xr/pose`）。见 §5.6。
- **权威方向**：引擎/修订是唯一权威；页面只能读（`sync`/`mirror`）或在 `interactive` 模式下提交**输入帧**（等同 `POST /v1/input`，受会话令牌与 `play` 租约约束），**永不直接写项目文件**（与 [specs/01](../specs/01-query-api.md) §4 一致）。
- **模式**（`bridge.start {mode}`）：
  - `sync`（默认）：引擎 → 页面推送场景快照 + 增量 +（可选）运行态；页面只渲染。
  - `interactive`：在 `sync` 基础上允许页面回传输入帧（键盘/指针/XR 控制器映射为项目动作名），由引擎模拟后把运行态推回；适合"Three.js 当薄前端、引擎当权威模拟"。
  - `mirror`：不推场景修订，只把运行中 XR 会话的位姿/帧同步给页面（用于 WebXR 回放、外部监视器、录屏）。
- **一致性保证**：每个快照与增量都携带 `sceneHash`（规范化场景图 + 引用资产哈希的 blake3 摘要）、`revision`、`treeHash`；页面端应用增量后本地计算的 `sceneHash` 必须等于服务端值（`bridge.verify` 逐项核对）；若不一致或序号缺口 → 页面发 `resync` → 服务端重发完整快照（快照优先，增量可丢，绝不乱序应用）。
- **背压与合并**：场景增量按修订序号严格有序、不可合并；运行态增量按 tick 单调、**可合并**（同一实体只保留最新状态，单帧最多 N 个实体，超出则发送 `runtime.keyframe` 全量重建）；XR 位姿流按 tick 合并（只保留最新一帧，`poseSeq` 单调，允许跳帧但需带 `tick`）。

### 4.2 工具清单（8）

| # | 工具 | 类 | 关键参数 | 语义 / 返回 |
|---|---|---|---|---|
| 1 | `threejs.export` | 运行/写（`write?`） | `{scene? \| scenes?, outDir?, format?: "esm"\|"umd"?（默认 esm）, include?:["scene","materials","env","lights","animations","behaviours","textures","audioMeta"], embedAssets?: "inline"\|"files", threeVersion?: ">=0.160", revision?, write?: false（默认 false：只产出构建产物与清单，不写项目修订）}` | 生成 Three.js 场景包（§4.4）：`scene.heph.json`（规范化场景图 + 组件→Three.js 映射）、`assets/`（glTF/纹理/环境）、`materials.json`、`behaviours.bundle.js`（行为编译产物，若 `include` 含 `behaviours`）、`heph.manifest.json`（版本、`revision`、`sceneHash`、`threeVersion`、不支持特性与降级表）、`loader.js`（ESM 加载器，把场景图装配为 `THREE.Group`）；返回 `{outDir, files:[{path, bytes, sha256}], manifest, unsupported:[…], jobId?}`；不改项目修订（构建缓存进 `.heph/cache/threejs/`） |
| 2 | `threejs.manifest` | 读 | `{manifest?: path \| {outDir}, diffAgainst?: path}` | 读取/对比清单：schema 版本、`threeVersion`、`sceneHash`、每类对象计数（mesh/light/camera/material/texture/skinned/animation）、**不支持或降级的特性表**（如自定义 WGSL 着色器 → `MeshStandardMaterial` 近似、后处理栈 → 提示用 Three.js `EffectComposer` 等价物、Hephaestus UI → 不导出为 Three 对象，输出 DOM/UI 描述供页面自渲染）；`diffAgainst` 时返回两份清单差异 |
| 3 | `bridge.start` | 运行 | `{playId?: string \| null, mode?: "sync"\|"interactive"\|"mirror", scene?, topics?:["scene","runtime","xr","perf"], origins?: string[], transport?: "ws"（唯一）, ticketTtlS?: 30, auth?: "ticket"\|"bearer", port?: number, syncRuntime?: true, maxClients?: 4}` | 在 daemon 上启动/注册 Web 桥（幂等：已启动则返回现有 `bridgeId` 与新票据）；返回 `{bridgeId:"brg_…", wsUrl:"ws://127.0.0.1:47610/v1/ws/bridge", protocol:"heph.bridge.v1", mode, topics, sceneHash, revision, ticket?:{value, expiresAt, singleUse:true}, allowedOrigins:[…]}`；`origins` 超出策略白名单 → `HEPH-POLICY-ORIGIN-DENIED`；无项目修订/场景 → `HEPH-IO-NOT-FOUND` |
| 4 | `bridge.stop` | 运行 | `{bridgeId?, reason?}` | 停止桥并关闭所有连接（close code 1001）；返回 `{ok, closedClients, finalStats:{messagesIn, messagesOut, bytesOut, deltasSent, snapshotsSent}}` |
| 5 | `bridge.status` | 读 | `{bridgeId?}` | 桥状态：`{active, bridgeId, mode, protocol, clients:[{clientId, origin, userAgent?, connectedAt, subscribedTopics, lastAckSeq, lagRevisions, rttMs?}], scene:{revision, sceneHash, seq}, runtime:{tick, seq, paused}, xr:{active, xrSessionId, poseSeq}, stats:{…}, ticketsOutstanding}` |
| 6 | `bridge.sync` | 运行 | `{bridgeId?, what?: "scene"\|"runtime"\|"xr"\|"all", mode?: "snapshot"\|"delta"\|"auto", sinceSeq?, waitAck?: true, timeoutMs?: 5000}` | 主动触发一次同步：`snapshot` 向所有客户端推完整场景快照（或客户端按 `clientId` 定向）；`delta` 重发自 `sinceSeq` 以来的增量（增量历史环形缓冲默认保留最近 256 条/5 分钟，超出则自动降级为快照）；`waitAck` 等待所有客户端 ack 或超时（超时返回 `HEPH-IO-BRIDGE-DISCONNECTED`? 否——返回 `{acked: n, pending:[clientId…], timedOut:true}` 而不是错误，除非 `requireAll:true`）；返回 `{sent:{snapshots, deltas, frames}, acked, pending, clientHashes?}` |
| 7 | `bridge.verify` | 运行/验证 | `{bridgeId?, clientId?, checks?:["sceneHash"\|"nodeTree"\|"transforms"\|"materials"\|"lights"\|"bounds"\|"runtimeState"], tolerance?:{posM?: 1e-4, rotDeg?: 0.01, color?: 2}, produceEvidence?: true}` | 一致性核对：要求页面端执行 `heph.bridge` 客户端探针脚本回报其加载后的对象树摘要（对象数、名称、世界矩阵、材质参数、灯光、包围盒、当前 `sceneHash`），与 daemon 端快照逐项比较；返回 `{pass, sceneHash:{daemon, client}, diffs:[{path, kind, daemon, client, delta}], checkedAtRevision, evidenceId?}`；发现漂移 → 规则 `bridge-scene-desync`（error）；页面未连接 → `HEPH-IO-BRIDGE-DISCONNECTED` |
| 8 | `threejs.verify` | 运行/验证 | `{outDir \| manifest, browser?: "node"\|"chromium", xr?: bool, mode?: "import"\|"render"\|"smoke", ticks?: 120, inputs?: path, screenshot?: {width, height, camera?}, compareAgainst?: "refraster"\|baseline, maxStructDiffPct?: 5, webxr?: {mode, features?, script?}}` | 导出物自检：在 Node（`three` + headless WebGL/WebGPU 适配）或无头 Chromium 中加载导出包 → 装配场景 → 校验 `sceneHash` 与 daemon 端一致 → 可选推进/渲染（固定时间步）→ 截图与 `view.render {backend:"refraster"}` 做结构对比（物体 ID 覆盖率、主色直方图、可见性与包围盒；**不做逐像素比较**，除非 `compareAgainst:"baseline"` 且同渲染器）→ 控制台 error 必须为 0；`xr:true` 时追加调用 `xr.webxr.verify`（等价参数）验证 WebXR 会话；返回 `{pass, environment:{runtime, threeVersion, browser?, renderer}, sceneHash, render:{frames, draws, triangles, avgFrameMs?}, compare:{structDiffPct?, coverage?}, webxr?:{…}, console:{errors, warnings}, attachments, evidenceId?}` |

### 4.3 Three.js 映射表（`scene.heph.json` → Three.js 对象）

| Hephaestus | Three.js | 规则 |
|---|---|---|
| 坐标/单位 | 原生 | 同为右手 Y-up、-Z 前向、米；`pos` 直接 `Vector3`；`rot [x,y,z,w]` 直接 `Quaternion.set(x,y,z,w)`；`scale` 直接；**不做轴交换**（避免左手/右手转换引入负缩放） |
| 场景树 `parent/children` | `Object3D` 层级 | 同名 `name`、`userData.hephUid = uid`；`userData.hephTags` |
| `mesh` + `materials[]` | `Mesh`（`BufferGeometry` + 材质数组） | glTF 几何 → `GLTFLoader`/预解析 `BufferGeometry`；多材质槽保持顺序 |
| `.material.json` PBR（metallic/roughness/clearcoat/sheen/emission） | `MeshPhysicalMaterial` / `MeshStandardMaterial` | 支持字段一一映射；`clearcoat/sheen` 需 `MeshPhysicalMaterial`；`textures` 用 KTX2 → 导出时转 WebP/PNG 或保留 KTX2 + `KTX2Loader`；参数引用 `{"$param":…}` 在导出时求值为字面量 |
| 自定义 WGSL 着色器 | **不支持**（`MeshStandardMaterial` 近似或 `ShaderMaterial` 由用户提供） | 写入 `unsupported[]`，`degraded:true`；`threejs.manifest` 明示 |
| `light`（point/spot/area/directional） | `PointLight` / `SpotLight` / `RectAreaLight` (+`RectAreaLightUniformsLib`) / `DirectionalLight` | `intensity` 按单位换算（Hephaestus 物理单位 → Three.js `useLegacyLights=false` 的坎德拉/勒克斯），导出时写明换算系数；`castsShadow` → `castShadow`；IES 不支持（降级） |
| `camera`（perspective/orthographic） | `PerspectiveCamera` / `OrthographicCamera` | `fovDeg`→`fov`；`priority` 决定默认激活相机；`camera2d` → 正交 + `pixelPerfect` 由页面/加载器处理 |
| `environment` | `Scene.environment` + `Scene.background` + `Fog`/`FogExp2` | 天空预设 → 程序化天空/等距柱状贴图近似；后处理（AgX、Bloom、LUT、景深）**不映射**，清单里列出建议的 Three.js 等价（`EffectComposer` + `OutputPass` 等） |
| `animator`（状态机/片段） | `AnimationMixer` + `AnimationClip` 映射表 | 导出当前状态机参数→clip 的映射与默认状态；状态机逻辑（sim）由 `behaviours.bundle.js` 或页面侧驱动；不导出 QuickJS 进入浏览器（行为在引擎内跑，页面只消费 `runtime.delta` 里的动画状态） |
| `behaviour` | **不直接导出为 JS**（`sync`/`interactive` 模式由引擎执行） | `include:"behaviours"` 只导出"表现提示"（如 `ctx.visual` 写入项）与状态机驱动接口；**禁止**把项目脚本以可执行 JS 形式注入页面（安全边界，§4.7） |
| `uiScreen` / Heph UI | 不导出为 Three 对象 | 清单给出 `ui` 屏幕描述（布局树 JSON）供页面用 DOM/Canvas 自渲染；`interactive` 模式下 UI 输入回传引擎 |
| `xrOrigin` / `xrRig` | `Group`（`userData.hephXr = {origin, rig}`） | WebXR 会话时页面用 `renderer.xr` + `XRReferenceSpace` 驱动同一 `Group`；`xr.pose` 流可直接写入 `rig` 位姿 |
| `particleEmitter` / `vfx` | 不支持（清单列出）；可选导出为 `Points` 描述 | `unsupported[]`，或导出静态参数供页面自实现 |
| `sprite` / `tilemap`（2D） | `Sprite`/`Mesh`（PlaneGeometry + 纹理）；tilemap 合并为静态网格或 `InstancedMesh` | 2D 相机正交；像素完美由 `loader.js` 的 `pixelPerfect` 选项处理 |
| 资产引用 `asset:<kind>/<path>@<hash8>` | manifest `assets[{ref, file, sha256, type}]` | 导出时按内容哈希复制/转码；Web 端 URL 由 `loader.js` 的 `assetBase` 决定 |

### 4.4 导出物结构（`target: "web-threejs"`）

```
dist/threejs/
├─ heph.manifest.json      # {schemaVersion:1, generator, revision, treeHash, sceneHash, threeVersion, preset, scenes:[…], assets:[…], unsupported:[…], exportedAt? (no: 确定性构建不写时间)}
├─ scenes/<scene>.scene.json   # Three.js 友好的场景图（同由快照派生；含 uid/name/transform/components）
├─ materials.json
├─ assets/                 # glTF/GLB、纹理(WebP/PNG/KTX2)、环境贴图、音频元数据
├─ behaviours.bundle.js    # 可选：仅表现提示；不含项目业务逻辑
├─ loader.js / loader.d.ts # ESM：createHephScene({scene, assetBase, renderer?, pixelPerfect?}) → THREE.Group（+ dispose()）
└─ README.md               # 集成示例（含 import map、WebXR 可选挂载点）
```

- 通过 `export.run {target:"web-threejs", outDir, revision?, verify:"smoke"}` 调用时：导出后自动执行 `threejs.verify {mode:"smoke"}`；失败 → `HEPH-BUILD-EXPORT-SMOKE-FAILED`（同既有约定）。`export.info` 增加 `web-threejs` 行：工具链（检测 Node/Three 版本缓存）、包体估计、不支持特性统计。
- **确定性构建**：清单不含构建时间戳；`sceneHash`/`contentHash` 与修订内容一致；相同输入 + 相同导出器版本 → 相同 `sceneHash`（资产转码产物哈希记录在 manifest）。
- 与 `target:"web"`（WASM+WebGPU 完整游戏）的关系：两者并列；`web-threejs` 是**渲染互操作/嵌入**目标，不包含模拟内核、验证栈与网络入网。

### 4.5 桥接协议语义（与 §5 端点配合）

- 所有 WS 帧为 UTF-8 JSON 文本帧；二进制帧保留（`xr.pose.bin`：Float32 小端姿态数组，可选，客户端在 `hello` 中声明 `binary:true` 后启用）。
- 消息信封：`{ "v": 1, "type": "<type>", "id"?: "c_…", "seq"?: <int>, "ack"?: <int>, "ts"?: <int ms>, "payload": { … } }`；`seq` 在每条通道（scene/runtime/xr/perf）独立单调递增；`ack` 表示"已收到并应用 ≤ ack 的所有消息"。
- 服务端→客户端类型：`hello.ok`、`scene.snapshot`、`scene.delta`、`scene.unchanged`、`runtime.keyframe`、`runtime.delta`、`xr.pose`、`xr.session`、`perf.frame`、`input.ack`、`pong`、`error`。
- 客户端→服务端类型：`hello`、`subscribe {topics, since?: {scene: seq, runtime: seq, xr: seq}}`、`resync {topic, sinceSeq?}`、`ack {topic, seq}`、`input.frame {tick?, actions, key?, axis?, mouse?, touch?, xr?}`（仅 `interactive` 模式允许；服务端转成 `POST /v1/input` 等价操作并盖 `source:"bridge:<clientId>"` 进回放）、`probe.report {checks}`（回应 `bridge.verify`）、`ping`。
- 关键规则：`scene.delta` 的 `fromSeq` 必须与客户端当前 `seq` 连续，否则客户端必须 `resync`；新连接/重连一律先收完整 `scene.snapshot`（若带 `since.scene` 且服务端环形缓冲可用，可直接补发增量）；`runtime.*` 在 `playId == null` 时不发送；`xr.*` 在无活动 XR 会话时不发送并在 `subscribe` 回执里说明；任何方向性错误发 `error {code, message, pointer?}`（业务错误码复用 `HEPH-*`）+ 对 `input.frame` 以 `input.ack {id, ok, tick, error?}` 回应。
- 心跳：服务端每 15 s 发 `ping`（或 `ws` ping 帧），客户端 10 s 内未回应则断开（`1001`）；连接关闭码表：`1000` 正常、`1001` 停止/重启、`1008` 策略/令牌失败、`1009` 消息过大（> 4 MiB 或单场景快照 > 16 MiB 需走 HTTP 分页）、`1011` 内部错误、`1013` 背压过大（客户端过慢，服务端丢弃 `runtime`/`xr` 帧并合并，必要时关 `1013` 要求重连）。
- 限制：单连接订阅主题 ≤ 全部 4 个；`maxClients` 默认 4；单帧上限 1 MiB（快照除外，走分块或 HTTP）；`scene.delta` 只在修订变化时发（同一修订多次写入会合并到新修订序号）。
- **HTTP 兜底**：不支持 WS 的环境用 `GET /v1/scene/snapshot`（ETag/`If-None-Match` → 304）+ `GET /v1/scene/delta?from=<sceneHash>&waitMs=25000` 长轮询；语义与 WS 一致。

### 4.6 `.hephspec` / 规格运行扩展要点（XR 与 2D）

- `setup` 新增（可选，均不破坏现有字段）：`setup.xr: {mode, profile, refreshHz, backend?, playSpace?, anchors?, planes?, locomotion?}`；`setup.twoD: {pixelPerfect?, camera?, viewport?:[w,h]}`。
- `steps` 新增 `do:"xr"`（等价于 `xr.headset.pose`/`xr.controller.*`/`xr.gesture.script` 的时间线；字段 `script:[{tick?, dtTicks?, head?, left?, right?, buttons?, gesture?, anchor?, plane?}]`），以及 `do:"xrAssert"` 可被 `assert` 取代。
- `expect` 新增：
  - `xr: {comfort?: {min?: number}, peakLinearAccelMs2?: {op, value}, peakAngularVelDegS?: {op, value}, frame?: {deadlineHitPctMin?, droppedFramesMax?, reprojectionPctMax?, motionToPhotonMsP95Max?}, tracking?: {state: "ok"\|"lost"\|"limited"}, anchors?: {count?}, haptics?: {hand, minCount}}}`
  - `pixel: {checks: ["integerScale","pixelSnap","tileGridAlign","ppuConsistency"], expected?: {integerScale?: number}}`（2D）
  - `screenshot.stereo: "left"\|"right"\|"both"`（与 `baseline` 搭配；`both` 需两份基线）
  - `bridge: {topic:"scene", sceneHashEquals:"client"\|"<hash>", maxLagRevisions?: 0}`（可选，用于桥接规格）
- `asserts` 中 `feel {metric}` 可直接用 §2.6 新增的 XR 指标名；`audio`/`console` 期望在 XR 会话内同样生效。
- 证据包（[agent/03](03-verification-stack.md) §4.4）新增附件角色：`xr.pose-log`（`application/x-heph-xr-pose`，NDJSON：每 tick 的 `XrInputFrame` 摘要 + 时间戳）、`xr.frame-metrics`（JSON）、`xr.comfort-series`（JSON）、`stereo.png`（左右拼接）、`bridge.trace`（可选，JSONL 消息摘要）；`environment` 增加 `xrBackend`、`deviceProfile`、`refreshHz`、`threeVersion`、`browser` 字段（均为可选，向后兼容）。

### 4.7 安全边界

- 桥与所有 Query API 端点一样**仅回环**（`127.0.0.1`）；不提供公网监听（[specs/01](../specs/01-query-api.md) §4）。
- 浏览器 WebSocket 不能自定义 `Authorization` 头 → 使用 `POST /v1/bridge/ticket` 签发一次性短时票据（见 §5.4）；`Origin` 头必须命中策略白名单，否则 `HEPH-POLICY-ORIGIN-DENIED`；无 `Origin`（非浏览器客户端）时要求 `Authorization: Bearer`。
- 票据绑定：`bridgeId`、`origins`、`topics`、`mode`、`exp`（默认 30 s，最大 120 s）、一次性；重连需新票据（`bridge.start` 或 `POST /v1/bridge/ticket` 用会话 Bearer 申请）。
- 页面端永不接收项目源码/密钥/Provider 凭据；导出物经既有 secret 扫描（`export-secret-leak`）；`behaviours.bundle.js` 不含业务逻辑源码。
- `interactive` 模式的 `input.frame` 只影响当前 play 会话（进入回放、可审计 `trace kind:"write"` 等价），不产生修订；限流默认 120 帧/秒/客户端，超限丢弃并回 `input.ack {ok:false, error:{code:"HEPH-POLICY-DENIED"}}`。
- 不可信内容：从页面回报的 `probe.report`、`userAgent` 在工具返回中标记 `untrusted: true`（[agent/05](05-safety-security-governance.md) §5）。

---

## 5. Query API 扩展：Web / Three.js / XR 实时桥接端点（新增 8 路径）

> 全部遵守 [specs/01](../specs/01-query-api.md) §1 的约定：基地址 `http://127.0.0.1:<port>`（`daemon.json` 端口，默认 47610）、`Authorization: Bearer <token>`、`Heph-Play: <playId>`、错误对象同构、未知字段 → 422 `HEPH-CONTRACT-UNKNOWN-FIELD`、响应头 `Heph-Api: 1` / `Heph-Engine` / `Heph-Tick` / `Heph-Digest`、POST 串行化、GET 读取最近提交的一致快照、仅回环。
> 端点计数：原 29（16 GET + 13 POST）→ **新增 8 路径**：GET 4、POST 3、WebSocket Upgrade 1 → **共 37（20 GET + 16 POST + 1 WS）**。合并进 `specs/01` 时同步更新其 §0 计数与 §5 契约测试。

### 5.1 端点总览

| # | 方法与路径 | 类型 | 认证 | 作用 |
|---|---|---|---|---|
| 1 | `GET /v1/scene/snapshot` | 读 | Bearer | 权威场景快照（规范化场景图 + 资产清单 + `sceneHash`，ETag/304） |
| 2 | `GET /v1/scene/delta` | 读 | Bearer | 从 `from` 到 `to` 的场景增量（RFC 6902 ops + 语义摘要；支持长轮询与 NDJSON 流） |
| 3 | `POST /v1/bridge/ticket` | 元（会话内） | Bearer | 为浏览器 WebSocket 签发一次性短时票据（绑定 origin/topics/mode） |
| 4 | `GET /v1/ws/bridge` | WS Upgrade | 票据或 Bearer + `Origin` 白名单 | 实时桥：`scene`/`runtime`/`xr`/`perf` 四个主题的订阅与推送 |
| 5 | `POST /v1/xr/pose` | 运行（输入） | Bearer | 注入 XR 位姿/控制器/手部/按钮帧（单帧或时间线）到 XR 会话的下一 tick |
| 6 | `GET /v1/xr/pose` | 读 | Bearer | 读取最近 XR 姿态帧/追踪状态/输入序号（或 `sinceTick` 历史） |
| 7 | `POST /v1/export/threejs` | 运行（构建） | Bearer | 导出 Three.js 场景包（异步任务；产出 `.heph/cache/threejs/<jobId>/` 或 policy 允许的 `outDir`） |
| 8 | `GET /v1/export/threejs/{jobId}` | 读 | Bearer | 查询 Three.js 导出任务状态与结果（文件清单、`sceneHash`、不支持特性、可选自检结果） |

**对既有端点的兼容扩展**（不新增路径，合并时写入 `specs/01` 对应小节）：
- `GET /v1/status`：当存在活动 XR 会话时附加 `xr: {active, xrSessionId, mode, backend, profile, refreshHz, tracking, halfRate}`；否则省略该字段。
- `POST /v1/input`：请求体新增可选 `xr` 字段（`{head?, left?, right?, hands?, buttons?}`），等价于 `POST /v1/xr/pose` 的单帧注入；无活动 XR 会话时 → 409 `HEPH-PLAY-XR-NO-SESSION`。
- `POST /v1/capture`：请求体新增可选 `camera:"xrHead"`、`stereo:"left"|"right"|"sideBySide"|"topBottom"`；响应 `stats` 新增 `stereo:{eye, ipdM, fovDeg:[h,v]}`。
- `POST /v1/step`：不变（XR 时间线按 tick 随 `step` 推进自动展开，无需新字段）。

### 5.2 `GET /v1/scene/snapshot`

**查询参数**：`scene`（可选，默认 `heph.project.json` 的 `startScene`）；`revision`（可选，缺省 = head；指定历史修订时只读该修订）；`include`（逗号分隔：`scene,environment,assets,ui,meta`，默认 `scene,environment,assets`）；`expand`（`instances` 默认展开 `instances[]`/`scatter[]` 为实体；`none` 保留压缩表示）；`format`（`canonical` 默认 = 与 `*.scene.json` 同构的规范文档；`flat` = 扁平实体数组 + `children[]` 引用，对 Three.js 加载器友好）；`limit`（entities 分页，默认 5000，最大 20000）；`cursor`。
**请求头**：`If-None-Match: "<sceneHash>"` 或 `If-None-Match: "rev-000123"` → 内容未变时返回 **304 Not Modified**（空体，保留 `ETag` 与 `Heph-Revision`）。
**响应头**：`ETag: "<sceneHash>"`、`Heph-Revision: 123`、`Heph-Scene-Hash: blake3:<hex>`、`Heph-Api: 1`、`Heph-Total`/`Heph-Next-Cursor`（当 entities 分页时）；`Cache-Control: no-store`。
**响应体**：

```json
{
  "ok": true,
  "schemaVersion": 1,
  "snapshotId": "ss_7d2e9a1b",
  "scene": "scene/main",
  "revision": 123,
  "treeHash": "blake3:9f2a…",
  "sceneHash": "blake3:4c7e1b90…",
  "coord": { "handedness": "right", "up": "y", "forward": "-z", "unit": "m", "quaternionOrder": "xyzw" },
  "doc": {
    "formatVersion": 1, "id": "scene/main", "name": "Main",
    "entities": [
      { "uid": "ent_d00r7a2b", "name": "StartGate", "parent": null, "tags": ["gate"],
        "transform": { "pos": [0, 0, -20], "rot": [0, 0, 0, 1], "scale": [1, 1, 1] },
        "components": { "mesh": { "asset": "asset:mesh/gate_arch@9a1b2c3d" }, "collider": { "shape": "box", "size": [8, 4, 1], "isTrigger": true } } }
    ],
    "environment": { "preset": "clear_noon" }
  },
  "assets": [
    { "ref": "asset:mesh/gate_arch@9a1b2c3d", "kind": "mesh", "sha256": "…", "bytes": 48210, "mediaType": "model/gltf-binary", "url": "/v1/assets/asset:mesh/gate_arch@9a1b2c3d" }
  ],
  "meta": { "entityCount": 412, "truncated": false, "nextCursor": null, "generatedFrom": "revision" },
  "session": { "tokensReturned": 0 }
}
```

**语义**：
- `sceneHash = blake3(canonical(coord) ‖ canonical(doc 展开 instances/scatter 后) ‖ 有序 assets 列表)`；同一修订重复请求必得同一 `sceneHash`；`doc` 使用 [architecture/12](../architecture/12-data-and-project-format.md) §3 的规范形式（键序、DF32 十进制、`rot` 规范化 `w ≥ 0`）。`flat` 格式仅重排 `doc`，`sceneHash` 仍按 canonical 计算。
- **只读**：不改变世界/修订/digest；即使存在 play 会话也不包含运行态（运行态走 WS `runtime.*` 或 `GET /v1/entities`）。
- **与 `POST /v1/snapshot` 的区别**：后者是 play 会话的运行世界状态快照（时间旅行/回滚），名词同名不同物；本端点是**项目场景图快照**，按修订寻址、永不释放、可跨会话读取。合并文档时建议在 `specs/01` §3.4 加一行交叉引用避免混淆。
- 分页：当 `meta.truncated: true` 时按 `nextCursor` 取后续实体；游标绑定 `sceneHash`（跨修订失效 → 409 `HEPH-CONFLICT-CURSOR-STALE`）。
- 错误：场景不存在 → 404 `HEPH-IO-NOT-FOUND`（`pointer: "scene:<id>"`）；修订不存在 → 404 `HEPH-IO-NOT-FOUND`；未知 `include` 值 → 422 `HEPH-CONTRACT-TYPE-MISMATCH`；单页实体过大（> 8 MiB）→ 416? 否，按 `limit` 截断并在 `meta.truncated` 标注。

### 5.3 `GET /v1/scene/delta`

**查询参数**：`from`（必填：`sceneHash`、`blake3:<hex>`、或 `rev-NNNNNN`/`seq` 整数）；`to`（可选，缺省 = 当前 head；也可为 revision 以比较历史）；`scene`（默认起始场景；若跨场景批量导出则按 `scene` 单独请求）；`format`（`json` 默认｜`ndjson` 流）；`waitMs`（0–25000，`from == to` 时服务端长轮询等待至 `to` 前进或超时）；`maxOps`（默认 10000，最大 100000）；`limit`+`cursor`（`json` 格式下对 `ops` 分页）。
**响应头**：`ETag: "<to.sceneHash>"`、`Heph-Revision: <to.revision>`、`Heph-Scene-Hash: <to.sceneHash>`；`format=ndjson` 时 `Content-Type: application/x-ndjson`、`Cache-Control: no-store`。
**响应体（`format=json`）**：

```json
{
  "ok": true,
  "from": { "revision": 122, "sceneHash": "blake3:0a11…" },
  "to": { "revision": 123, "sceneHash": "blake3:4c7e…", "treeHash": "blake3:9f2a…" },
  "upToDate": false,
  "revisionSpan": 1,
  "coalesced": false,
  "ops": [
    { "op": "add", "path": "/entities/ent_g4t7w2m1", "value": { "uid": "ent_g4t7w2m1", "name": "StartGate", "transform": { "pos": [0, 0, -20], "rot": [0, 0, 0, 1], "scale": [1, 1, 1] }, "components": {} } },
    { "op": "replace", "path": "/entities/ent_d00r7a2b/components/collider/size", "value": [8, 4, 1.2] }
  ],
  "semantic": [
    { "op": "add", "kind": "entity", "uid": "ent_g4t7w2m1", "label": "StartGate" },
    { "op": "replace", "kind": "field", "uid": "ent_d00r7a2b", "component": "collider", "field": "size" }
  ],
  "tombstones": [],
  "assets": { "added": [], "removed": [], "changed": [] },
  "truncated": false,
  "nextCursor": null
}
```

**语义**：
- `ops` 是对 `format=canonical` 展开后的场景文档（与 snapshot 的 `doc` 同一根）应用 RFC 6902 子集（`add/replace/remove/move/copy/test`；`test` 不会出现在服务端输出中），客户端从 `from.sceneHash` 对应文档按序应用后必得 `to.sceneHash`（`bridge.verify` 与契约测试断言此不变量）。
- 若 `from` 与 `to` 之间跨多个修订（`revisionSpan > 1` 或存在非场景文件改动），`coalesced: true`，服务端把中间态合并为一次从 `from` 树到 `to` 树的差异；合并后的 `ops` 只保证结果等价，不保证逐修订语义。
- `upToDate: true` 表示 `from.sceneHash == to.sceneHash`（`ops: []`）；带 `waitMs > 0` 时长轮询至变化或超时后返回 `upToDate: true`（HTTP 200，不返回 304——304 仅用于条件 GET snapshot）。
- `truncated: true`（ops 数超过 `maxOps` 或单 op 超过 1 MiB）→ 客户端必须重新拉取 snapshot；`nextCursor` 分页仅用于 `json` 格式。
- `format=ndjson` 行协议：`{"type":"begin","from":{…},"to":{…}}` → 若干 `{"type":"op","seq":1,"op":{…}}`（单行 ≤ 64 KiB）→ `{"type":"end","opsCount":2,"to":{…},"truncated":false}`；客户端若在 `end` 前断开则丢弃不完整增量。
- **历史窗口**：`from` 只能解析为仍在修订历史中且可重建场景文档的修订（默认至少保留最近 200 个修订 / 项目策略 `history.retain` 内）；找不到 → 409 `HEPH-CONFLICT-STALE`（`hint`: "重新获取 GET /v1/scene/snapshot"）；`sceneHash` 未知 → 409 同码。
- 只读，不推进 digest；不包含运行态（`runtime` 见 WS）。
- 错误：缺 `from` → 400 `HEPH-CONTRACT-MISSING-FIELD`；`from` 不是合法 hash/revision → 422 `HEPH-CONTRACT-INVALID-POINTER`? 改用 `HEPH-CONTRACT-TYPE-MISMATCH`（带 pointer `from`）。

### 5.4 `POST /v1/bridge/ticket`

浏览器 `WebSocket` API 无法设置 `Authorization` 头，故先以 Bearer 签发一次性票据（替代把长期 token 放进 URL）。

**请求**：

```json
{
  "bridgeId": "brg_2b9c0a41",
  "origins": ["http://localhost:5173"],
  "topics": ["scene", "runtime"],
  "mode": "sync",
  "ttlS": 30
}
```

**响应（200）**：

```json
{
  "ok": true,
  "ticket": "htk_5f0c9d2e8a7b1c34d5e6f708",
  "bridgeId": "brg_2b9c0a41",
  "expiresAt": "2026-12-17T10:42:41Z",
  "wsUrl": "ws://127.0.0.1:47610/v1/ws/bridge?ticket=htk_5f0c9d2e8a7b1c34d5e6f708",
  "protocol": "heph.bridge.v1",
  "topics": ["scene", "runtime"],
  "singleUse": true
}
```

- 票据 = `htk_` + 32 hex；服务端只存哈希；一次性（`hello` 成功后即作废并加入已用集合防重放）；`ttlS` 默认 30，最大 120；绑定 `bridgeId`、`origins`（必须 ⊆ 桥/策略允许列表，否则 403 `HEPH-POLICY-ORIGIN-DENIED`）、`topics`（⊆ 桥已启用主题）、`mode`。
- 若桥未启动：先要求 `bridge.start`（MCP）或 409 `HEPH-PLAY-NO-SESSION`? 桥与 play 会话独立 → 新增错误码 `HEPH-IO-BRIDGE-DISCONNECTED` 用于"桥未运行"及连接断开；此处返回 409 `HEPH-IO-BRIDGE-DISCONNECTED`（`hint: "调用 bridge.start 或 POST /v1/bridge/start"`，见下）。为使纯 HTTP 客户端也能起桥，补一个内部等价入口：`POST /v1/bridge/start`？——**不新增**：约定由 MCP `bridge.start`/`bridge.stop` 管理生命周期（Agent 与 Studio 走 MCP），HTTP 侧仅签票与连接；无桥时返回 409 并提示。若后续需要供非 MCP 宿主使用，可评估 `POST /v1/bridge`（v1.1，不在本次范围）。
- 速率限制：每桥每 10 s 最多签发 20 张；超出 429 `HEPH-POLICY-DENIED`（`retryable:true`, `retryAfterMs`）。

### 5.5 `GET /v1/ws/bridge`（WebSocket）

**握手**：
- 请求：`GET /v1/ws/bridge?ticket=htk_…` 或（非浏览器）`Authorization: Bearer <token>`；头 `Upgrade: websocket`、`Connection: Upgrade`、`Sec-WebSocket-Key`、`Sec-WebSocket-Version: 13`、`Sec-WebSocket-Protocol: heph.bridge.v1`、`Origin: <页面 origin>`。
- 校验顺序：① 协议子串（必须包含 `heph.bridge.v1`，否则 400 拒绝升级）；② 认证（票据有效/未过期/未用/绑定匹配；或 Bearer 有效）；③ `Origin`（存在时必须命中票据/桥/策略允许列表；无 `Origin` 仅接受 Bearer）；④ `bridgeId` 状态（`maxClients`、未停止）。失败返回 HTTP 错误（401 `HEPH-POLICY-UNAUTHENTICATED`、403 `HEPH-POLICY-ORIGIN-DENIED`、409 `HEPH-IO-BRIDGE-DISCONNECTED`）并在升级前结束连接（不返回 JSON-RPC/WS 错误帧）。
- 成功：`101 Switching Protocols`，`Sec-WebSocket-Protocol: heph.bridge.v1`；随后第一条服务端消息为 `hello.ok`（若 10 s 内未收到客户端 `hello` 则关闭 `1008`）。

**消息信封**：`{"v":1,"type":"…","id"?:string,"seq"?:int,"ack"?:int,"ts"?:int,"payload":{…}}`（`ts` 仅诊断，不参与任何确定性判断）。

**客户端 → 服务端**：

| type | payload | 说明 |
|---|---|---|
| `hello` | `{clientInfo?:{name, version}, topics?:[…], since?:{scene?:seq, runtime?:seq, xr?:seq}, binary?:bool, probe?:bool}` | 首条消息；订阅主题；`probe:true` 表示该客户端支持 `probe.report`（`bridge.verify` 用） |
| `subscribe` | `{topics:[…], since?:{…}}` | 动态增删订阅 |
| `ack` | `{topic, seq}` | 累计确认；服务端据此回收增量历史与流控（每客户端未确认窗口：`scene` ≤ 64 条、`runtime`/`xr` ≤ 16 帧） |
| `resync` | `{topic, sinceSeq?}` | 请求重发快照/keyframe（`scene`→snapshot；`runtime`→keyframe；`xr`→最新 pose） |
| `input.frame` | `{actions?, key?, axis?, mouse?, touch?, xr?}` | 仅 `interactive` 模式；等价 `POST /v1/input`；每客户端限 120 帧/s；是否进回放与 `/v1/input` 相同（`source:"bridge:<clientId>"`） |
| `probe.report` | `{requestId, revision, sceneHash, checks:{nodeTree:{count, hash, byUid}, transforms:{…}, materials:{…}, lights:{…}, bounds:{min,max}, runtime?:{tick, stateHash}}}` | 回应服务端 `probe.request`（`bridge.verify` 触发） |
| `ping` | `{nonce}` | 回应 `pong` |

**服务端 → 客户端**：

| type | payload | 说明 |
|---|---|---|
| `hello.ok` | `{clientId:"wc_…", bridgeId, protocol:"heph.bridge.v1", mode, topics, scene:{revision, sceneHash, seq}, runtime:{active, playId, tick, seq}, xr:{active, xrSessionId, poseSeq}, limits:{maxMessageBytes:1048576, runtimeFramesPerSec:30}, heartbeatMs:15000}` | 握手完成 |
| `scene.snapshot` | 同 `GET /v1/scene/snapshot` 响应体（去掉 `ok`/`session` 或保留；含 `seq`） | 完整场景快照；连接后首帧或 `resync` 时发送 |
| `scene.delta` | `{from:{revision, sceneHash, seq}, to:{revision, sceneHash, seq}, ops:[…], semantic:[…], tombstones, assets, coalesced}` | 与 `/v1/scene/delta` 同构；`seq` 连续；`from.sceneHash` 必须等于客户端当前值，否则客户端 `resync` |
| `scene.unchanged` | `{revision, sceneHash, seq}` | 心跳式确认（仅在客户端 `resync` 且无变化时） |
| `runtime.keyframe` | `{tick, seq, playId?, entities:[{uid, pos, rot, scale?, visible?, anim?:{fsm, state, timeTicks}, visual?:{…}}], full:true}` | 运行态全量（连接时/`resync`/超出合并上限）；仅当订阅 `runtime` 且存在 play 会话 |
| `runtime.delta` | `{tick, seq, fromTick, removed:[uid…], changed:[{uid, pos?, rot?, scale?, visible?, anim?, visual?}], truncated:false}` | 每模拟 tick 或每 `runtimeFramesPerSec` 节流合并后的变化项；不含静态实体 |
| `xr.pose` | `{xrSessionId, tick, poseSeq, head:{pos, rot, valid}, left?:{pose, aim, buttons?}, right?:{…}, hands?:{left?:{joints, gesture}, right?:{…}}, tracking:"ok"\|"lost"\|"limited"}` | `mirror`/`sync` 下推送引擎内 XR 会话的位姿；`poseSeq` 单调，允许跳帧 |
| `xr.session` | `{active, event:"started"\|"stopped"\|"recentered", xrSessionId, mode, profile, refreshHz}` | 会话生命周期 |
| `perf.frame` | `{tick, frameMs, gpuMs, draws, triangles, deadlineHit?}` | 订阅 `perf` 且 play 存在时按节流发送（默认 ≤ 4 Hz） |
| `probe.request` | `{requestId, checks:[…], tolerance?, revision, sceneHash}` | `bridge.verify` 触发，要求客户端回报探针结果（15 s 超时） |
| `input.ack` | `{id, ok, tick?, error?}` | 回应 `input.frame`（`id` 回显） |
| `pong` | `{nonce}` | 心跳回应 |
| `error` | `{code, message, pointer?, hint?, retryable?}` | 非致命错误（如未知 type → `HEPH-CONTRACT-UNKNOWN-COMMAND`）；致命协议错误后服务端关闭连接 |

**可靠性规则**：
- 每个主题独立 `seq`（从 1 递增，重连从 `hello.ok` 的当前 seq 重新开始或按 `since` 续传；续传窗口：`scene` 最近 256 个增量或 5 分钟，`runtime` 最近 2 秒，`xr` 最近 64 帧；超出窗口 → 直接发 snapshot/keyframe）。
- `runtime` 与 `xr` 是可合并主题：服务端在客户端 `ack` 滞后或发送队列积压时**丢弃旧帧**只保留最新（`runtime.delta` 的 `fromTick` 与上一帧 `tick` 可不连续，客户端以 keyframe 为准重同步；`xr.pose` 的 `poseSeq` 可跳号）。`scene` 不可丢不可合并（必须连续，缺口 → 客户端 `resync`）。
- 心跳：服务端每 `heartbeatMs`(15 s) 发 `ping` 帧；90 s 内无任何客户端帧（任何 `ack`/`pong`/消息）→ 关闭 `1001`；服务端自己每 30 s 发 WS ping 帧。
- 关闭码：`1000` 正常；`1001` 桥停止/服务端关闭；`1008` 认证/策略失败；`1009` 消息/reason 过大；`1011` 内部错误；`1013` 客户端持续过慢（队列 > 8 MiB 且无 `ack`）；`4409` 需 `resync`（服务端无法续传时主动关闭，客户端带新票据重连）——自定义应用码 `4000–4999` 仅此一枚。
- 传输安全：仅回环明文 `ws://`（无 TLS，与 Query API 一致）；不接收来自非白名单 Origin 的握手；不解析/执行客户端发来的任何脚本或 HTML。

**示例（节选）**：

```json
// S→C
{"v":1,"type":"scene.delta","seq":13,"payload":{"from":{"revision":122,"sceneHash":"blake3:0a11…","seq":12},"to":{"revision":123,"sceneHash":"blake3:4c7e…","seq":13},"ops":[{"op":"add","path":"/entities/ent_g4t7w2m1","value":{"uid":"ent_g4t7w2m1","name":"StartGate","transform":{"pos":[0,0,-20],"rot":[0,0,0,1],"scale":[1,1,1]},"components":{}}}],"semantic":[{"op":"add","kind":"entity","uid":"ent_g4t7w2m1","label":"StartGate"}],"tombstones":[],"assets":{"added":[],"removed":[],"changed":[]},"coalesced":false}}
// S→C
{"v":1,"type":"runtime.delta","seq":881,"payload":{"tick":1842,"fromTick":1841,"removed":[],"changed":[{"uid":"ent_7k3m9q2a","pos":[1.25,0.35,8.4],"rot":[0,0.1305,0,0.9914],"anim":{"fsm":"anim/kart","state":"drive","timeTicks":311}}],"truncated":false}}
// C→S
{"v":1,"type":"input.frame","id":"c_01","payload":{"actions":{"throttle":1.0,"steer":0.25}}}
```

### 5.6 `POST /v1/xr/pose` 与 `GET /v1/xr/pose`

**`POST /v1/xr/pose`** 请求：

```json
{
  "xrSessionId": "xrs_4f1a90c2",
  "mode": "inject",
  "atTick": 1843,
  "frame": {
    "tracking": "ok",
    "head": { "pos": [0.0, 1.65, -1.2], "rot": [0, 0.0872, 0, 0.9962] },
    "left": {
      "pose": { "pos": [-0.22, 1.10, -0.45], "rot": [0, 0, 0, 1] },
      "aim": { "pos": [-0.22, 1.10, -0.45], "rot": [0, 0, 0, 1] },
      "input": { "trigger": 0.0, "grip": 0.0, "thumbstick": [0.0, 0.0], "primary": false, "secondary": false, "menu": false }
    },
    "right": {
      "pose": { "pos": [0.22, 1.10, -0.45], "rot": [0, 0, 0, 1] },
      "input": { "trigger": 1.0, "grip": 0.2, "thumbstick": [0.1, -0.3], "primary": true }
    },
    "hands": {
      "right": { "gesture": "pinch", "confidence": 0.92, "joints": { "palm": { "pos": [0.2, 1.2, -0.4], "rot": [0, 0, 0, 1] } } }
    }
  },
  "frames": null,
  "script": null
}
```

- 三种用法：**单帧** `frame`（写入 `atTick`，缺省 = 下一 tick；`mode:"inject"` 仅覆盖本帧给出的子结构，其余沿用上一帧；`mode:"replace"` 整帧替换——未给出的控制器/手部视为 `valid:false`）；**批量** `frames:[{atTick?, frame}…]`（≤ 3600 帧，必须按 `atTick` 严格递增）；**时间线** `script:[…]`（同 `xr.headset.pose` 的 `script` 语法，可同时给控制器/手部/按钮轨道）。三者互斥（同时给出多个且非空 → 422 `HEPH-CONTRACT-SCHEMA-INVALID`）。
- 应用点：模拟在 tick 开始采样输入前应用所有 `atTick ≤ nextTick` 的帧，合并进该 tick 的 `XrInputFrame`（进入 digest 与回放）；`atTick < nextTick` → 422 `HEPH-PLAY-XR-POSE-REJECTED`（`hint` 给出 `nextTick`）。
- 校验：四元数有限且非零（自动归一化，`w ≥ 0`）；`pos` 分量有限且绝对值 ≤ 1e6；`trigger/grip ∈ [0,1]`；`thumbstick ∈ [-1,1]²`；`joints` 键必须是 OpenXR 关节名（`palm`,`wrist`,`thumbMetacarpal`,… 共 26 个，或数组形式，缺省由 `gesture` 合成）；未知关节 → 422 `HEPH-CONTRACT-UNKNOWN-FIELD`；NaN/Inf → 422 `HEPH-PLAY-XR-POSE-REJECTED`。
- 响应：

```json
{ "ok": true, "tick": 1843, "xrSessionId": "xrs_4f1a90c2", "inputSeq": 1843, "appliedFrames": 1, "scheduledFrames": 0, "tracking": "ok", "digest": "blake3:77c1…" }
```

- 错误：无 XR 会话 → 409 `HEPH-PLAY-XR-NO-SESSION`；`xrSessionId` 不匹配/已结束 → 409 `HEPH-PLAY-XR-SESSION-ENDED`；会话处于 `mirror`/`webxr` 外部驱动模式且策略禁止混用注入 → 409（`HEPH-PLAY-XR-SESSION-ENDED` 不合适 → 用 422 `HEPH-PLAY-XR-POSE-REJECTED` 带 reason `"session-driven-by-external-source"`）；`backend:"openxr"` 且真实设备活跃时可注入（作为覆盖/模拟输入），由 `xr.session.start {inputSource:"injected"|"device"}` 决定，默认模拟器注入、真实设备 `device`（注入仍允许，`device` 来源在 trace 标注）。
- **与 WS `input.frame.xr` 的关系**：`interactive` 模式下浏览器页面（如 WebXR 页面）把 `XRFrame` 位姿经 WS 或本端点回传，服务端等价处理并标注 `source:"bridge"`。

**`GET /v1/xr/pose`**：查询参数 `xrSessionId?`、`sinceTick?`（返回该 tick 之后的帧，默认最近 1 帧）、`limit?`（默认 1，最大 600）、`detail?:"summary"|"full"`。响应：

```json
{
  "ok": true,
  "active": true,
  "xrSessionId": "xrs_4f1a90c2",
  "tick": 1843,
  "inputSeq": 1843,
  "tracking": { "state": "ok", "sinceTick": 0 },
  "originPose": { "pos": [0, 0, 0], "rot": [0, 0, 0, 1] },
  "items": [
    { "tick": 1843, "head": { "pos": [0, 1.65, -1.2], "rot": [0, 0.0872, 0, 0.9962], "valid": true },
      "left": { "valid": true, "pose": { "pos": [-0.22, 1.10, -0.45], "rot": [0, 0, 0, 1] }, "buttons": { "trigger": 0, "grip": 0, "thumbstick": [0, 0], "primary": false, "secondary": false, "menu": false } },
      "right": { "valid": true, "pose": { "pos": [0.22, 1.10, -0.45], "rot": [0, 0, 0, 1] }, "buttons": { "trigger": 1, "grip": 0.2, "thumbstick": [0.1, -0.3], "primary": true } },
      "hands": { "right": { "tracking": true, "gesture": "pinch", "jointCount": 26 } } }
  ],
  "nextCursor": null
}
```

- 无活动会话时 `POST` 报错、`GET` 返回 `{ok:true, active:false, items:[]}`（与 `play.query {query:"xr"}` 一致：只读查询不视为错误）。只读不改 digest。

### 5.7 `POST /v1/export/threejs` 与 `GET /v1/export/threejs/{jobId}`

**`POST /v1/export/threejs`**（等价于 MCP `threejs.export` 的 HTTP 形态，供 Studio/外部工具使用）：

```json
{
  "scenes": ["scene/main"],
  "outDir": "dist/threejs",
  "format": "esm",
  "include": ["scene", "materials", "env", "lights", "animations", "textures"],
  "embedAssets": "files",
  "threeVersion": ">=0.160",
  "revision": 123,
  "verify": "smoke"
}
```

- 响应：任务在 10 s 内完成 → `200 {ok:true, status:"succeeded", jobId, result:{…}}`；否则 `202 {ok:true, status:"queued"|"running", jobId:"job_7c2f…", statusUrl:"/v1/export/threejs/job_7c2f…"}`。`outDir` 必须是工作区内相对路径且不得指向 `.heph/` 之外的源码目录（除策略 `export.allowedTargets`/`permissions.exportOut` 允许的目录），否则 403 `HEPH-POLICY-DENIED`；与 `export.run` 共享同一套导出预检（`check.run {profile:"export"}` 的 `web-threejs` 版本：不支持特性记入 `unsupported` 并在 `strict` 策略下阻断）。
- **`GET /v1/export/threejs/{jobId}`**：`{ok, jobId, status:"queued"|"running"|"succeeded"|"failed"|"cancelled", progress:{phase:"precheck"|"cook"|"pack"|"verify", pct}, createdAt, finishedAt?, result?:{outDir, files:[{path, bytes, sha256}], manifest:{sceneHash, revision, threeVersion, unsupported, contentHash}, verify?:{passed, environment, console, compare}}, error?:{code, …}}`。任务结果保留至 daemon 退出或 1 小时；`Job not found` → 404 `HEPH-IO-NOT-FOUND`。`DELETE /v1/export/threejs/{jobId}` 可取消（未列入上表 8 路径，作为同一资源的取消方法在合并时注明；若不需要可省——**实现约定：v1 不提供 DELETE，任务≤ 数秒完成**）。

### 5.8 契约与验收（Query 扩展）

- 每个新端点参数化测试：正常/边界/未知字段（422 `HEPH-CONTRACT-UNKNOWN-FIELD`）/缺 token（401）/坏 token（401）/无权限 origin（403）/无会话（409 `HEPH-PLAY-NO-SESSION` 或 `HEPH-PLAY-XR-NO-SESSION`）；错误结构与 [specs/01](../specs/01-query-api.md) §1 一致。
- 只读性：任意 `GET /v1/scene/snapshot`、`/v1/scene/delta`、`/v1/xr/pose` 后会话 `digest` 与修订号不变。
- 快照/增量不变量：对随机 100 对修订 `(a,b)`，`snapshot(a)` 应用 `delta(from=a,to=b)` 的结果规范 JSON 的哈希 == `snapshot(b).sceneHash`。
- ETag：`If-None-Match` 命中返回 304 且空体；修订变化后 ETag 变化。
- WS：握手失败码、票据一次性与过期（30 s）、origin 拒绝、`scene.delta` 连续性、`runtime.delta` 合并后 `bridge.verify` 仍能收敛、`ack` 流控、`1013` 过慢断开、`4409` 重同步、`input.frame` 仅在 `interactive` 模式生效且被限流。
- XR：注入 → 下一 tick `GET /v1/xr/pose` 可见且 `play.query {query:"digest"}` 与未注入时不同（姿态进哈希）；同一 `frames` 批重放两次 digest 相同；非法姿态错误码正确。
- 导出：`POST /v1/export/threejs` → 轮询 `GET` 至 `succeeded`，产出文件哈希与 `threejs.export` 工具结果一致（确定性构建同输入同 `sceneHash`/`contentHash`）。

---

## 6. 错误码、规则码与声明增量汇总（提案）

> 不改 [specs/03](../specs/03-error-codes.md) 的七类别与命名规则；新增码沿用 `HEPH-<CAT>-<NAME>`，登记进注册表后由其生成文档与计数。合并后 `specs/03` §4 计数：**CONTRACT 21、BUILD 18、PLAY 19、POLICY 16、CONFLICT 5、IO 7、INTERNAL 4，合计 90**。

### 6.1 新错误码（8 条）

| code | 类别 | HTTP | CLI 退出码 | 可重试 | 含义 / Agent 应做什么 |
|---|---|---|---|---|---|
| `HEPH-CONTRACT-XR-PROFILE-UNKNOWN` | contract | 422 | 3 | 否 | `profile` 不在内置/项目档案中；`hint` 附最相近档案名；`data.suggestions`（`fix: {kind:"use_profile", to}`） |
| `HEPH-PLAY-XR-NO-SESSION` | play | 409 | 10 | 否 | 当前 play 会话没有活动 XR 会话；先 `xr.session.start`（`hint` 给调用模板） |
| `HEPH-PLAY-XR-DEVICE-UNAVAILABLE` | play | 409 | 10 | 否 | 请求的 `backend`（如 `openxr`）不可用；改用 `simulator` 或安装运行时；`details:{requested, available:["simulator"]}` |
| `HEPH-PLAY-XR-SESSION-ENDED` | play | 409 | 10 | 否 | `xrSessionId` 不存在或已结束；`hint`: 调 `xr.session.status` 或重新 `xr.session.start` |
| `HEPH-PLAY-XR-POSE-REJECTED` | play | 422 | 10 | 否 | 姿态帧被拒：`atTick` 早于下一 tick、NaN/Inf、外部驱动模式下禁止注入等；`details:{reason, nextTick?}` |
| `HEPH-PLAY-WEBXR-UNSUPPORTED` | play | 422/409 | 10 | 否 | 浏览器/环境不支持所请求的 WebXR 模式或特性（`details:{missing:["immersive-ar","anchors"]}`）；回退到模拟器或换目标 |
| `HEPH-POLICY-ORIGIN-DENIED` | policy | 403 | 5 | 否 | WS/票据请求的 `Origin` 不在允许列表；`hint`: 在 `heph.policy.json` 的 `permissions.bridge.origins` 添加（需 `maintainer`+） |
| `HEPH-IO-BRIDGE-DISCONNECTED` | io | 409/503 | 6 | 是（`retryAfterMs`） | 桥未启动、页面未连接或连接中断；检查 `bridge.status`，重连需新票据；`retryable:true` |

- 既有码复用：鉴权失败（票据过期/重放/无效）沿用 `HEPH-POLICY-UNAUTHENTICATED`；场景/修订/任务不存在沿用 `HEPH-IO-NOT-FOUND`；`from` 过期/游标失效沿用 `HEPH-CONFLICT-STALE` / `HEPH-CONFLICT-CURSOR-STALE`；未知工具 `HEPH-CONTRACT-UNKNOWN-TOOL`；未知状态/字段沿用 `HEPH-CONTRACT-UNKNOWN-FIELD`；导出不支持特性沿用 `HEPH-BUILD-EXPORT-UNSUPPORTED`；导出冒烟失败沿用 `HEPH-BUILD-EXPORT-SMOKE-FAILED`。
- 运行期脚本错误（`ctx.xr.*` 传入非法 hand/振幅）沿用 `HEPH-PLAY-SCRIPT-ERROR` + 规则码 `xr-controller-invalid`（新增运行期校验规则，见下）。
- **不新增第八类别**：XR 会话/运行时属于 `play`，参数契约属于 `contract`，origin 授权属于 `policy`，桥连接属于 `io`。

### 6.2 新增规则码汇总

| 前缀 | 数量 | 来源 | 说明 |
|---|---|---|---|
| `xr-*` | 25（§2.5）+ 1 运行期 `xr-controller-invalid` = 26 | §2.5、§2.6 | 帧率/舒适度/UI/交互/空间/WebXR；`xr.critic`、`xr.frame.measure`、`xr.comfort.measure`、`xr.webxr.verify` 产出 |
| `twod-*` | 16（§3.3） | §3.3 | 像素相机/精灵/瓦片/排序/2D 光照/2D 物理 |
| `threejs-*` | 6 | 本节 | `threejs-unsupported-feature`（warning，导出清单含降级项）；`threejs-material-degraded`（warning，自定义着色器/不支持的材质参数被近似）；`threejs-export-missing-asset`（error，闭包缺失引用）；`threejs-scene-hash-mismatch`（error，导出物场景哈希与修订不一致）；`threejs-verify-console-error`（error，自检期间控制台/页面错误）；`threejs-verify-struct-diff`（error，与 refraster 结构对比超阈值） |
| `bridge-*` | 1 | 本节 | `bridge-scene-desync`（error，`bridge.verify` 检出页面端 `sceneHash`/对象树/变换/材质与 daemon 快照不一致） |

- 严重度默认值、规则说明与正反 fixture 按 [agent/04](04-context-memory-knowledge.md) §1.2 登记；`heph-docs-check` 断言更新后总数：规则码 ≈ 120 + 49 = 169（26 + 16 + 6 + 1；最终以注册表为准，“≈120”为 [specs/03](../specs/03-error-codes.md) 首版的估数，实现时以注册表精确计数替换）。
- **声明类型**：新增 `xr.comfort`、`webxr.passes` 两种（§2.4），总数 14 → 16；`heph://docs/claims/xr.comfort`、`heph://docs/claims/webxr.passes` 随之生成。

---

## 7. `heph-agent` MCP over stdio 精确实现规范（可直接编码）

> 适用：`crates/heph-agent`（协议/会话/工具注册表投影/资源投影/stdio 循环）与 `apps/heph-agent-bin`（薄壳，含 CLI 参数）。
> 依据：MCP stdio 传输规范（UTF-8、按行分隔的 JSON-RPC 2.0）、[agent/01](01-agent-protocol.md) §1/§8/§9、[agent/04](04-context-memory-knowledge.md) §2、[specs/02](../specs/02-cli.md) §1。凡既有文档未明确处，本文以 **【实现约定】** 标出并给出理由；其余为对既有约定的精确化。

### 7.1 传输、分行帧与输出约束

| 项 | 规范 |
|---|---|
| 传输 | `stdin` → 请求/通知；`stdout` → 响应/通知。**stdout 只允许出现 JSON-RPC 帧**；任何日志/警告/diagnostic 写 `stderr` |
| 分行帧 | **换行分隔 JSON（NDJSON）**：每条消息 = 单个 JSON 对象 + `\n`（U+000A），对象内部不得含未转义换行；读取端接受 `\n` 或 `\r\n`；**不使用** `Content-Length` 头（那是 LSP 的帧格式，不是 MCP stdio） |
| 编码 | UTF-8（无 BOM）；输出 ` / ` 按 JSON 转义或原样均可（客户端按 JSON 解析） |
| 批量 | JSON-RPC batch（数组）**不支持**：收到数组 → `-32600 Invalid Request`（单条错误响应，`id: null`） |
| 帧上限 | 单条请求 ≤ **16 MiB**；超出 → 响应 `-32600`（`data.code = "HEPH-CONTRACT-RANGE"`）并继续读下一行（不崩溃、不断连） |
| 响应写出 | 每条响应/通知立即 `flush`；写失败（EPIPE）→ 进入关停流程，退出码 0 |
| 并发模型 | **单连接内 FIFO 顺序处理**：stdin 读取循环解析 → 校验 → 分发 → 写响应，逐条完成；长任务在等待 daemon 时通过 `notifications/progress` / `notifications/message` 推进度，不阻塞读取 `notifications/cancelled`（读循环与处理循环分离：读线程只解析并入队 + 处理取消；工作线程顺序执行请求） |
| 顺序保证 | 同一连接内的 `tools/call` 严格按到达顺序执行（写命令的顺序即修订顺序）；`initialize` 必为首条 |
| 日志 | stderr 每行一个 JSON：`{"ts":"<RFC3339>","level":"debug\|info\|warn\|error","logger":"heph-agent","msg":"…", …fields}`；**禁止**输出 `daemon.json` 的 token、Authorization 头、票据明文；`--verbose` 提升到 debug |
| 信号/EOF | stdin EOF → 等待在途请求 ≤ 2 s → 若本进程拉起的 daemon 则发关闭 → 退出 0；`SIGINT`/`SIGTERM` → 同上；`--version` → stdout 打印版本后退出 0（不进入 JSON-RPC 模式） |

### 7.2 常量与 JSON-RPC 错误码

```rust
// crates/heph-agent/src/protocol.rs
pub const PROTOCOL_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"]; // 降序；实现时按最新 MCP 规范追加
pub const LATEST_PROTOCOL: &str = PROTOCOL_VERSIONS[0];
pub const SERVER_NAME: &str = "heph-agent";
pub const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;
pub const TOOLS_PAGE_SIZE: usize = 50;        // 默认；上限 200
pub const RESOURCES_PAGE_SIZE: usize = 50;    // 默认；上限 200
```

| JSON-RPC 错误码 | 何时 | `error.data`（必有 `code`） |
|---|---|---|
| `-32700` Parse error | 行不是合法 JSON | `{code:"HEPH-CONTRACT-SCHEMA-INVALID", message:"malformed JSON"}`；`id:null` |
| `-32600` Invalid Request | 非对象、`jsonrpc != "2.0"`、`method` 非字符串、批量数组、**初始化前**的非 `initialize`/`ping` 请求、帧超限 | `{code:"HEPH-IO-PROTOCOL" | "HEPH-CONTRACT-SCHEMA-INVALID", state?:"uninitialized"}` |
| `-32601` Method not found | 未知方法 / 未实现的能力（`prompts/*`、`completion/*`、`logging/setLevel` 等，除非后续实现） | `{code:"HEPH-CONTRACT-UNKNOWN-COMMAND", method}` |
| `-32602` Invalid params | 参数结构错误、未知 `cursor`、**未知/未启用工具**、未知资源模板、`resources/read` 的 URI 语法非法 | `{code:"HEPH-CONTRACT-UNKNOWN-TOOL" | "HEPH-CONTRACT-SCHEMA-INVALID" | "HEPH-CONTRACT-MISSING-FIELD" | "HEPH-CONTRACT-UNKNOWN-FIELD", pointer?, suggestions?, enablePack?}` |
| `-32603` Internal error | 网关自身缺陷（panic 捕获、序列化失败） | `{code:"HEPH-INTERNAL-PANIC"|"HEPH-INTERNAL-INVARIANT", incidentId}` |
| `-32002` Resource not found | `resources/read` 的 URI 未注册/不存在 | `{code:"HEPH-CONTRACT-UNKNOWN-TOPIC", suggestions:[…]}` |
| `-32001` Request cancelled | 保留（仅当请求已取消但实现选择回错误时；默认被取消请求**不回响应**） | — |

**业务失败不是 JSON-RPC 错误**（[agent/01](01-agent-protocol.md) §8）：工具执行失败（契约、权限、冲突、IO、运行期、内部）一律返回正常 JSON-RPC `result`，其中 `isError: true`、`structuredContent = {ok:false, error:{…}}`。
**例外（协议级，走 JSON-RPC error）**：① 未知/未启用工具名（MCP 规范要求 `-32602`）；② `arguments` 不是对象或缺少 `name`；③ 未知方法；④ 未初始化；⑤ 解析失败。`arguments` 是对象但不符合工具 `inputSchema` → **工具错误**（`isError:true`，`HEPH-CONTRACT-*`），因为它属于"工具输入校验失败"且应让模型读到 pointer/hint/fix。

### 7.3 `initialize` 与生命周期

**请求**（客户端 → 网关）：

```json
{ "jsonrpc": "2.0", "id": 1, "method": "initialize",
  "params": {
    "protocolVersion": "2025-06-18",
    "capabilities": { "roots": { "listChanged": true }, "sampling": {} },
    "clientInfo": { "name": "claude-code", "version": "2.1.0" }
  } }
```

**响应**（网关 → 客户端）：

```json
{ "jsonrpc": "2.0", "id": 1,
  "result": {
    "protocolVersion": "2025-06-18",
    "capabilities": {
      "tools": { "listChanged": true },
      "resources": { "subscribe": true, "listChanged": false },
      "logging": {}
    },
    "serverInfo": { "name": "heph-agent", "version": "0.1.0", "title": "Hephaestus Engine Agent Gateway" },
    "instructions": "Hephaestus Engine gateway. Call project.open (or rely on --project), then project.status and notes.read before editing. Core 30 tools are loaded; enable domain packs with tools.enable. Writes return WriteResult with claims/next; every write accepts ifRevision, dryRun, clientOpId, intent, claims. Run check.run/test.run to discharge claims. Use explain.get when unsure. Docs: heph://docs/guides/*.",
    "_meta": { "heph": { "sessionId": "ses_3f9a1c2b", "engine": "heph-0.1.0", "simContract": "1", "packsEnabled": [], "daemon": { "autoStarted": true, "port": 47610 } } }
  } }
```

**规则**：
1. **版本协商**：若客户端 `params.protocolVersion` ∈ `PROTOCOL_VERSIONS` → 原样返回该版本；否则返回 `LATEST_PROTOCOL`（客户端可据此决定是否断开）。缺 `protocolVersion` → `-32602`。
2. `capabilities` 固定为上面三项；**不声明** `prompts`、`completions`、`experimental`、`sampling`、`elicitation`（[agent/01](01-agent-protocol.md) §1：不依赖 Sampling/Elicitation）。
3. 服务端在写出 `initialize` 响应后即创建会话 `ses_` + 8 位小写 hex（来自 daemon `session.create`）；`actor = "agent:" + sanitize(clientInfo.name)`（`sanitize`：截断 64 字符、仅保留 `[A-Za-z0-9._-]`、空则 `"unknown"`）；`clientInfo.name` 及其 title/version 视为**不可信内容**，只用于主体映射与审计展示。
4. 客户端随后必须发 `notifications/initialized`（无 `id`、无响应）。网关收到后进入 `Ready`。客户端若跳过该通知直接发 `tools/list`：**【实现约定】容忍**（记录 stderr warning，不拒绝）——许多客户端实现省略该通知。
5. 初始化前（未收到 `initialize`）除 `initialize` 与 `ping` 外的任何请求 → `-32600`，`data: {code:"HEPH-IO-PROTOCOL", state:"uninitialized"}`；通知（无 `id`）一律忽略。
6. 重复 `initialize`（已初始化后再次收到）→ `-32600`（`data.code:"HEPH-IO-PROTOCOL"`），不改变已有会话。
7. `ping`（任意状态）→ `result: {}`。
8. `--project <dir>`：在 `initialize` 响应写出**之前**由网关自动调用 `project.open {root}`；成功则 `_meta.heph.project = {id, startScene, revision}`；失败**不**让 `initialize` 失败——把错误放入 `instructions` 前缀与 `_meta.heph.projectError`，首个 `tools/call` 会得到完整错误（`HEPH-IO-NOT-FOUND` + 建议 `project.create`）。无 `--project` 时提示客户端先调 `project.open`。
9. 会话关闭（stdio EOF/信号）：`session.close` 给 daemon；若 daemon 为本进程自动拉起且以 `--idle-exit 0` 运行 → 通知关闭（发送 `shutdown` 控制帧）。

### 7.4 `tools/list`

**请求**：`{ "jsonrpc":"2.0", "id":2, "method":"tools/list", "params": { "cursor": "<opaque>" } }`（`params` 可省略；`cursor` 可空/缺省）。

**响应结构**：

```json
{
  "jsonrpc": "2.0", "id": 2,
  "result": {
    "tools": [
      {
        "name": "scene.read",
        "title": "Read scene",
        "description": "读场景。summary（默认）：场景元信息 + 实体紧凑表（uid、name、parent、tags、组件名列表、pos）+ 环境摘要；full：实体完整组件；json：规范文档。大场景分页（limit ≤ 200，nextCursor）。",
        "inputSchema": {
          "$schema": "https://json-schema.org/draft/2020-12/schema",
          "type": "object",
          "additionalProperties": false,
          "properties": {
            "scene": { "type": "string", "description": "sceneId（scene/main 或 scenes/main.scene.json）" },
            "select": { "type": "object", "description": "选择器 {uids?, tags?, components?, name?, parent?, within?, where?}" },
            "detail": { "enum": ["summary", "full", "json"], "default": "summary" },
            "include": { "type": "array", "items": { "enum": ["environment", "instances", "scatter", "world", "meta"] } },
            "limit": { "type": "integer", "minimum": 1, "maximum": 200, "default": 50 },
            "cursor": { "type": "string" }
          },
          "required": ["scene"]
        },
        "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
        "_meta": { "heph": { "pack": "core", "class": "read", "tokens": 78 } }
      }
    ],
    "nextCursor": null,
    "_meta": { "heph": { "total": 30, "pageSize": 50, "packsEnabled": [], "packsAvailable": ["world","look","ui","audio","assets","content","perf","measure","gameplay","net","editor","release","xr","2d","web"], "hiddenByPermission": [], "tokensEstimated": 2087 } }
  }
}
```

**规则**：
1. **内容** = 当前会话已启用且当前角色可用的工具。顺序固定：核心 30（按 [agent/02](02-tool-catalog.md) §1.1 编号 1→30）→ 已启用包按 `PACK_ORDER = ["world","look","ui","audio","assets","content","perf","measure","gameplay","net","editor","release","xr","2d","web"]` → 包内按注册表声明顺序。
2. **权限裁剪**：角色无权调用的工具**不出现**在 `tools` 中，其名字列在 `result._meta.heph.hiddenByPermission`（数组，按同序）；`SESSION` 的 `tools/list` 规则（[agent/01](01-agent-protocol.md) §1"在注释里说明"）由该 `_meta` 字段 + `description` 末尾无额外文案实现。`editor.*` 仅在 daemon `--studio` 时可用；未启用该条件时 `tools.enable {enable:["editor"]}` 的回执中说明原因，`tools/list` 不包含它们。
3. **分页**：`TOOLS_PAGE_SIZE = 50`；`cursor` 是不透明 base64url 字符串（内部 `{v:1, offset, sessionId, listHash}`）；`listHash = blake3(工具名与顺序 + 角色 + 启用包)`；会话工具集变化（`tools.enable` 成功）导致旧游标失效 → `-32602`（`data.code:"HEPH-CONTRACT-INVALID-POINTER"`，`hint:"工具集已变化，请从头请求 tools/list"`）。`nextCursor` 在最后一页为 `null`（字段总是存在）。
4. **描述与 schema 来源**：单一注册表 `heph-schema`（[agent/04](04-context-memory-knowledge.md) §1）；`description` = 摘要句 +（写/运行工具）一行副作用说明（如 "Returns WriteResult; mutates project files."）；写/运行/元工具（有副作用的）的 `inputSchema.properties` 必含信封元字段（`ifRevision`, `dryRun`, `clientOpId`, `intent`, `claims`, `note`），由序列化器自动注入，不在每个工具手写；只读工具的 `additionalProperties:false` 且不含信封字段（客户端误传 → 业务错误 `HEPH-CONTRACT-UNKNOWN-FIELD`）。
5. **annotations**：由工具注册表的 `mutating`/`class` 派生——读：`readOnlyHint:true, destructiveHint:false, idempotentHint:true`；写：`readOnlyHint:false, destructiveHint: depends(工具：`entity.remove`/`revert`/`entity.repair` 为 true), idempotentHint: depends(有 `clientOpId` 幂等键 → true)`；运行：`readOnlyHint:false, destructiveHint:false（除 `play.step`/`xr.session.start` 等修改会话世界）：openWorldHint:false`；`xr.webxr.verify`/`threejs.verify` 启动浏览器/子进程 → `openWorldHint:false`（仅本地）仍成立。
6. **`_meta.heph`**：工具级 `{pack, class:"read"|"write"|"run"|"meta", tokens}`（`tokens` = 该工具 schema+描述在 `--print-tools --tokens` 中的估算，整数）；列表级 `{total, pageSize, packsEnabled, packsAvailable, hiddenByPermission, tokensEstimated}`。
7. **变更通知**：`tools.enable` 成功后，网关向客户端发送 `{"jsonrpc":"2.0","method":"notifications/tools/list_changed"}`（仅在 `capabilities.tools.listChanged:true` 时；当前客户端能力不支持也可发，客户端会忽略）；同时刷新会话缓存。
8. **`--print-tools`**：输出 `{"tools":[…], "packs":[…]}` JSON（`--pack <name>` 指定单包或 `all`；`--tokens` 追加 `tokensEstimated` 与逐工具 token）；不连接 daemon，使用注册表静态数据；退出码 0。

### 7.5 `tools/call`

**请求**：

```json
{ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
  "params": {
    "name": "entity.set",
    "arguments": {
      "scene": "scenes/main.scene.json", "uid": "ent_d00r7a2b",
      "component": "collider", "path": "size", "value": [8, 4, 1.2],
      "ifRevision": 122,
      "intent": "把起始门触发体加厚到 1.2m",
      "claims": [{ "id": "c1", "type": "spec.passes", "spec": "tests/course_timer.hephspec.json" }]
    },
    "_meta": { "progressToken": "pt_1" }
  } }
```

> `progressToken` 按 MCP 规范放在 `params._meta`；`arguments` 内只允许工具 schema 声明的字段（含信封元字段），出现 `_meta` 等未声明键 → 业务错误 `HEPH-CONTRACT-UNKNOWN-FIELD`。

**处理管线**（顺序固定）：

1. `name` 非字符串 → JSON-RPC `-32602`。查注册表：不存在或本会话未启用 → JSON-RPC `-32602`，`data = {code:"HEPH-CONTRACT-UNKNOWN-TOOL", tool:name, enabledPacks, suggestion, enablePack?}`。未启用但已注册的给 `enablePack`（如 `"xr"`）。
2. `arguments` 缺省视为 `{}`；非对象 → JSON-RPC `-32602`。按工具 `inputSchema` 校验（`additionalProperties:false`、枚举、范围、未知字段建议）→ 失败返回**工具错误**（`isError:true`，`structuredContent:{ok:false, error:{code:"HEPH-CONTRACT-SCHEMA-INVALID"|"HEPH-CONTRACT-UNKNOWN-FIELD"|"HEPH-CONTRACT-MISSING-FIELD"|"HEPH-CONTRACT-TYPE-MISMATCH"|"HEPH-CONTRACT-RANGE", pointer, hint, fix?, docs}}`）。
3. 权限检查：被裁剪的工具仍可被显式调用 → 业务错误 `isError:true` + `HEPH-POLICY-DENIED`（或 `HEPH-POLICY-READONLY`），**不**返回 `-32602`。
4. 组装命令信封转发给 daemon（WebSocket 本地协议，`Authorization: Bearer <token>`，请求方法 `tool.call {sessionId, tool, args, actor}`）；工具级超时：读/写 30 s、运行类 120 s（`export.run`/`test.run` 等按工具注册表 `timeoutS`，默认 120 s，长任务可传 `timeoutS` 参数；超时返回错误或 `jobId` 由工具语义决定）。若 `params._meta.progressToken` 存在，网关在等待期间每收到 daemon 进度事件发 `notifications/progress {progressToken, progress, total?, message?}`（用于 `test.run`、`export.run`、`xr.comfort.measure`、`threejs.export` 等）。
5. 映射响应为 `CallToolResult`：

**成功响应**（`isError` 省略或 `false`）：

```json
{
  "jsonrpc": "2.0", "id": 3,
  "result": {
    "content": [
      { "type": "text", "text": "applied rev 123 · collider.size 4 → 1.2 · claims: c1 pending\n{\"ok\":true,\"status\":\"applied\",\"revision\":123,…}" }
    ],
    "structuredContent": { "ok": true, "status": "applied", "revision": 123, "changedFiles": [ … ], "diff": { … }, "diagnostics": [], "claims": [ … ], "next": [ … ], "session": { "revision": 123, "tokensReturned": 412 } },
    "_meta": { "heph": { "revision": 123, "tokensReturned": 412, "truncated": false, "untrusted": false } }
  }
}
```

- `content[0].text` = **一行摘要**（≤ 200 字符，人类可读，规则引擎生成）+ `\n` + `structuredContent` 的紧凑 JSON（仅当 `structuredContent` 估算 ≤ 4 KB 时附带；更大则只给摘要 + `hint:"见 structuredContent"`；`--verbose` 或 `detail:"full"` 不影响此规则，客户端应读 `structuredContent`）。
- `structuredContent` 必为 JSON 对象（MCP 要求）；与 [agent/01](01-agent-protocol.md) §3 的 `WriteResult`/各工具返回同构，**不删字段**。
- 图像结果（如 `play.capture`、`view.render`、`ui.viewport`）：`content` 追加 `{ "type": "image", "data": "<base64 PNG>", "mimeType": "image/png" }`；`structuredContent` 仅含元数据（`imageId, width, height, backend, tick, digest, stats`），**不含 base64**（避免重复与 token 膨胀）。`include:["images"]` 时才附带图像内容。
- 不可信标记：若结果含 `untrusted: true` 的字段，网关在 `content[0].text` 外层用 `⟦untrusted⟧…⟦/untrusted⟧` 包裹对应片段（[agent/05](05-safety-security-governance.md) §5），并置 `_meta.heph.untrusted = true`。
- 截断：daemon 因 `context.budgetTokens` 截断时，`structuredContent.truncated = true` 且附 `nextCursor`；`_meta.heph.truncated = true`。

**业务失败响应**（`isError: true`）：

```json
{
  "jsonrpc": "2.0", "id": 3,
  "result": {
    "isError": true,
    "content": [
      { "type": "text", "text": "HEPH-POLICY-DENIED: 角色 agent 不能执行 export.run {release:true}\nhint: 需要 maintainer 角色或人类审批 manual.approval\n{\"ok\":false,\"error\":{…}}" }
    ],
    "structuredContent": { "ok": false, "error": {
      "code": "HEPH-POLICY-DENIED", "category": "policy",
      "message": "角色 agent 不能执行 export.run {release:true}",
      "hint": "需要 maintainer 角色或人类审批 manual.approval",
      "fix": { "kind": "request_approval", "claim": "manual.approval" },
      "docs": ["heph://docs/errors/HEPH-POLICY-DENIED"], "retryable": false
    } },
    "_meta": { "heph": { "retryable": false } }
  }
}
```

**通知（网关 → 客户端）**：

| 方法 | 触发 | params |
|---|---|---|
| `notifications/tools/list_changed` | `tools.enable` 成功 | 无 |
| `notifications/progress` | 调用带 `progressToken` 且为长任务 | `{progressToken, progress, total?, message?}`（`progress` 单调递增） |
| `notifications/message` | 长任务阶段/服务端日志（`logging` 能力） | `{level:"info"\|"warn"\|"error", logger:"heph-agent", data:{jobId?, phase?, message}}` |
| `notifications/resources/updated` | 订阅的资源内容变化（修订/会话统计） | `{uri}` |

**取消**：客户端发 `{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":3,"reason":"user"}}`。处理：
- 请求仍在队列未分发 → 移出队列，**不发响应**。
- 已在执行且是只读/测量/运行类可安全中止 → 向 daemon 发 `tool.cancel`，丢弃结果，**不发响应**。
- 已在执行的**写命令**（`entity.*`、`scene.patch`、`behaviour.write`、`tilemap.paint`、`xr.locom.configure` 等）→ 让 daemon 完成提交，**仍发送响应**（客户端得到真实修订号，避免"以为取消了其实已写"）；`_meta.heph.cancelledAfterDispatch = true`。
- 未知 `requestId` 的取消通知静默忽略。

**错误对象映射**（daemon → 工具结果）：daemon 返回的 `{ok:false, error}` 原样进入 `structuredContent.error`；网关不得改写 `code`/`pointer`/`hint`；仅补充 `content[0].text` 首行 `"<code>: <message>"`。若 daemon 不可达/连接中断：`{ok:false, error:{code:"HEPH-IO-DAEMON-DOWN", category:"io", message:"…", retryable:true, retryAfterMs:500, docs:[…]}}` 作为 `isError:true` 结果返回（**不**是 `-32603`）；网关自动重启 daemon 并重试**只读**调用一次；写调用不自动重试（客户端用相同 `clientOpId` 重试由 [agent/01](01-agent-protocol.md) §2 幂等保证安全）。

### 7.6 `resources/list` 与 `resources/templates/list`

**`resources/list` 请求**：`{ "jsonrpc":"2.0", "id":4, "method":"resources/list", "params": { "cursor": "<opaque>" } }`（`params` 可省略）。

**响应示例**：

```json
{
  "jsonrpc": "2.0", "id": 4,
  "result": {
    "resources": [
      {
        "uri": "heph://project/tree",
        "name": "project/tree",
        "title": "项目文件树",
        "description": "项目文件树（路径、类型、大小、哈希、修订；不含 .heph/）。查询参数：?dir=scenes&depth=2",
        "mimeType": "application/json",
        "_meta": { "heph": { "kind": "project", "tokens": 420, "dynamic": true } }
      },
      {
        "uri": "heph://project/manifest",
        "name": "project/manifest",
        "title": "项目清单",
        "mimeType": "application/json",
        "_meta": { "heph": { "kind": "project", "tokens": 260, "dynamic": true } }
      },
      {
        "uri": "heph://project/status",
        "name": "project/status",
        "title": "项目状态快照",
        "mimeType": "application/json",
        "_meta": { "heph": { "kind": "project", "tokens": 610, "dynamic": true } }
      },
      {
        "uri": "heph://session/stats",
        "name": "session/stats",
        "title": "会话计量",
        "mimeType": "application/json",
        "_meta": { "heph": { "kind": "session", "tokens": 180, "dynamic": true } }
      },
      {
        "uri": "heph://schema/components",
        "name": "schema/components",
        "title": "组件目录",
        "mimeType": "text/markdown",
        "_meta": { "heph": { "kind": "schema", "tokens": 900, "dynamic": false } }
      }
    ],
    "nextCursor": "eyJ2IjoxLCJvZmZzZXQiOjUwLCJzZXNzaW9uIjoic2VzXzNmOWExYzJiIiwiaGFzaCI6IjlmMmEifQ",
    "_meta": { "heph": { "total": 48, "pageSize": 50 } }
  }
}
```

**规则**：
1. **列出"可枚举的具体资源"**：注册表中 `listable: true` 且无路径参数的资源实例。每个支持参数化路径的合集同时提供**实例**（枚举全部条目，如每个内置组件 `heph://schema/components/<name>` 逐条列出，索引分页）与**模板**（`resources/templates/list`：`heph://schema/components/{name}`、`heph://docs/rules/{rule}`、`heph://docs/errors/{code}`、`heph://docs/guides/{id}`、`heph://recipes/{name}`、`heph://schema/tools/{name}`、`heph://schema/script/{namespace}`、`heph://examples/{name}`、`heph://docs/claims/{type}`、`heph://world/{layerOrRecipe}`、`heph://recipes/world/{name}`）。**禁止**在 `resources/list` 中返回含 `{…}` 的模板字符串（MCP 客户端会当作字面 URI 读取）。
2. **顺序固定**：按 `RESOURCE_ORDER` = `project`（仅当已绑定项目）→ `session` → `schema`（含 `xr`/`2d`/`threejs` 新 schema）→ `docs`（rules/errors/claims/guides）→ `recipes` → `world` → `examples`；同类内按名称 ASCII 升序。总条目约 48 + 规则码（约 169）+ 错误码（90）+ 指南/配方（约 30）≈ 340，分页 `RESOURCES_PAGE_SIZE = 50`。
3. **未绑定项目**（未 `--project` 且未 `project.open`）：只列 `session`、`schema`、`docs`、`recipes`、`examples`（不含 `project/*`、`world/*`）；`tools/call project.open` 之后列表变化——因为 `resources.listChanged: false`，网关**不**发 `notifications/resources/list_changed`；客户端在 `project.open` 成功后重新 `resources/list` 即可。`--project` 启动时已绑定则首次列表即含项目资源。
4. **权限**：`resources/list` 不裁剪（资源是只读知识；角色不足只影响 `project/*` 的项目级内容——`observer` 仍可读）。
5. **`resources/templates/list`** 响应：

```json
{ "jsonrpc": "2.0", "id": 5, "result": { "resourceTemplates": [
  { "uriTemplate": "heph://schema/components/{name}", "name": "schema/component", "title": "单个组件字段", "mimeType": "text/markdown", "description": "组件名 camelCase，如 vehicle" },
  { "uriTemplate": "heph://docs/rules/{rule}", "name": "docs/rule", "title": "规则说明", "mimeType": "text/markdown" },
  { "uriTemplate": "heph://recipes/{name}", "name": "recipes/recipe", "title": "任务配方", "mimeType": "text/markdown" },
  { "uriTemplate": "heph://world/{layerOrRecipe}", "name": "world/layer", "title": "世界图层/配方摘要", "mimeType": "application/json" }
] } }
```

   分页同 `resources/list`（`cursor`/`nextCursor`，模板数量少通常单页）。
6. **订阅**：`resources/subscribe {uri}` → 成功 `result: {}`；资源必须存在且支持订阅（`project/status`、`project/tree`、`project/manifest`、`session/stats`、`world/*` 标记 `subscribable: true`；静态注册表资源不可订阅 → `-32602`，`data.code:"HEPH-CONTRACT-UNKNOWN-TOPIC"`? 统一用 `-32002`? 约定：不可订阅返回 `-32602` + `HEPH-CONTRACT-UNSUPPORTED`? 为不新增错误码，用 `HEPH-CONTRACT-INVALID-POINTER`? 不贴切——**【实现约定】** 用 `-32002`（Resource not found / not subscribable），`data: {code:"HEPH-CONTRACT-UNKNOWN-TOPIC", reason:"not-subscribable"}`）。订阅后：修订变化 → `notifications/resources/updated {uri:"heph://project/status"}`、`{uri:"heph://project/manifest"}`；`heph://session/stats` 在每次工具调用后更新（合并节流 1 s）；`heph://project/tree` 在修订变化时。`resources/unsubscribe {uri}` 取消。
7. 每页条目上限 `limit ≤ 200`；未知 `cursor` → `-32602`（`HEPH-CONTRACT-INVALID-POINTER`）。

### 7.7 `resources/read`

**请求**：`{ "jsonrpc":"2.0", "id":6, "method":"resources/read", "params": { "uri":"heph://schema/components/vehicle" } }`

**成功响应**（文本资源）：

```json
{
  "jsonrpc": "2.0", "id": 6,
  "result": {
    "contents": [
      {
        "uri": "heph://schema/components/vehicle",
        "mimeType": "text/markdown",
        "text": "# component: vehicle\ntokens≈310 · basis: heph-0.1.0\n\n…\n"
      }
    ],
    "_meta": { "heph": { "tokens": 310, "basis": "heph-0.1.0", "revision": null } }
  }
}
```

JSON 资源（如 `heph://project/status`）：`mimeType: "application/json"`，`text` 为规范 JSON 字符串（键序稳定），并在 `_meta.heph` 带 `revision`/`treeHash`（项目级）。

**规则**：
1. **URI 语法**：`heph://<namespace>[/<path>][?<query>]`；namespace ∈ `{project, session, schema, docs, recipes, world, examples}`；不含 `.`/`..` 路径段、无 scheme/host、长度 ≤ 1024。语法非法 → `-32602`（`HEPH-CONTRACT-INVALID-POINTER`，`pointer:"uri"`）。语法合法但未注册/不存在 → **JSON-RPC 错误 `-32002`**，`data = {code:"HEPH-CONTRACT-UNKNOWN-TOPIC", uri, suggestions:[…≤5 条，按编辑距离 + 相似命名空间]}`。
2. **内容来源**：
   - 静态资源（`schema/*`、`docs/*`、`recipes/*`、`examples/*`）：由 `heph-schema` 注册表与内置知识包在进程内生成（≤ 20 ms，P95）；返回文本顶部第一行固定为 `tokens≈N · basis: heph-<version>`（Markdown）或 JSON 的 `_meta`（JSON 资源不加头部行，保持纯 JSON 可解析）。
   - 动态资源（`project/*`、`session/*`、`world/*`）：经 daemon 读取当前修订/会话快照生成；未绑定项目时访问 `project/*`、`world/*` → `-32002`（`data: {code:"HEPH-IO-NOT-FOUND", hint:"先 project.open 或使用 --project"}`）。`heph://session/stats` 在任何状态可用（未初始化前不可调用 `resources/read`，见 7.3）。
3. **参数化查询**：`heph://project/tree?dir=scenes&depth=2&limit=200`、`heph://schema/components?tag=vehicle` 等查询参数在资源文档中声明；未知查询参数 → `-32602`（`HEPH-CONTRACT-UNKNOWN-FIELD`）；`depth` 上限 6。
4. **返回形态**：`contents` 数组恒为 1 项（不返回多段）；**仅文本**（`text`）——v0 不返回二进制 `blob`（图像证据走 `evidence.get`/`play.capture` 的工具结果内容，不走资源）；请求二进制型 URI → `-32002`。
5. **大小**：单个资源响应 ≤ 2 MiB 文本；超出 → 返回 `-32002`? 不——**【实现约定】** 大资源必须在生成层分页（`?cursor=`），若仍超过 2 MiB → `-32603`（`data.code:"HEPH-INTERNAL-RESOURCE"`, `hint:"使用查询参数缩小范围"`）。
6. **缓存**：静态资源按 `basis`/注册表哈希缓存；动态资源不缓存跨修订（以 `revision` 为键）。
7. **只读**：`resources/read` 永不改变项目/会话世界/修订；`_meta.heph.tokens` 计入 `session.tokensReturned`（与工具返回同一计量模型，[agent/04](04-context-memory-knowledge.md) §4）。

### 7.8 与 daemon 的连接、自动拉起与重连

| 阶段 | 行为 |
|---|---|
| 发现 | 读 `<project>/.heph/daemon.json` `{port, token, pid, startedAt, protocolVersion}`（权限 0600）；校验 `pid` 存活 + `GET /v1/status` 200 |
| 自动拉起 | 无可用 daemon 时 `spawn(heph serve --port 47610 --idle-exit 0 --project <dir>)`，stdout/stderr 重定向到父进程 stderr（前缀 `[daemon]`）；轮询 `daemon.json` 至多 5 s（每 100 ms） |
| 连接 | 本地 WebSocket `ws://127.0.0.1:<port>/agent?token=<…>`（头 `Authorization: Bearer`；非浏览器客户端可设头），子协议 `heph.agent.v1`；单连接多路复用 `sessionId` |
| 重连 | 断线 → 指数退避 200 ms→2 s→5 s（上限 10 s），在途请求返回 `HEPH-IO-DAEMON-DOWN`（`retryable:true`）；只读调用自动重试 1 次；写调用不重试 |
| 启动失败 | `daemon` 拉起失败（二进制定位失败/端口耗尽/超时）→ `initialize` 仍成功但 `_meta.heph.daemon = {autoStarted:false, error:"HEPH-IO-DAEMON-DOWN"}`；后续工具调用返回 `isError:true` + `HEPH-IO-DAEMON-DOWN`；stderr 打印诊断；`heph-agent` 进程本身退出码 0（除非 `--strict-daemon`）——**实现约定**：默认容错，便于客户端看到结构化错误 |
| 退出 | 关闭顺序：停止接受新请求 → 等在途 ≤ 2 s → 取消订阅 → `session.close` → 若自己拉起 daemon 则 `shutdown` → 关闭 WS → 退出 0 |

### 7.9 最小必测用例清单（编码完成后必须全绿）

> 测试工具：`tests/mcp/` 下的集成测试驱动（启动 `heph-agent --project <fixture>` 子进程，按行写 JSON-RPC、按行断言）。标记 `[unit]` 的可不起子进程。每条用例至少断言：JSON-RPC 结构、错误码（`data.code`）、关键字段与 `_meta`。

| ID | 类别 | 输入 / 场景 | 期望 |
|---|---|---|---|
| MCP-01 | 传输 | 发送非法 JSON 行 `{not json` | 响应 `-32700`，`id:null`，`error.data.code = HEPH-CONTRACT-SCHEMA-INVALID`；进程仍存活，下一请求正常 |
| MCP-02 | 传输 | 发送 JSON 数组 `[{"jsonrpc":"2.0","id":1,"method":"ping"}]` | `-32600`，`id:null`（不支持批量） |
| MCP-03 | 传输 | 发送 > 16 MiB 单行 | `-32600`，`data.code = HEPH-CONTRACT-RANGE`；后续正常 |
| MCP-04 | 传输 | 请求后检查子进程 stdout | 每一行都是合法 JSON-RPC（`jsonrpc:"2.0"` + `id` 或 `method`），无日志/横幅/BOM；stderr 才有日志 |
| MCP-05 | 生命周期 | 未 `initialize` 直接 `tools/list`（`id:9`） | `-32600`，`data:{code:"HEPH-IO-PROTOCOL", state:"uninitialized"}` |
| MCP-06 | 生命周期 | `initialize {protocolVersion:"2025-06-18", clientInfo:{name:"claude-code"}}` | `result.protocolVersion == "2025-06-18"`；`capabilities` 恰含 `tools.listChanged:true`、`resources.subscribe:true`、`resources.listChanged:false`、`logging:{}`；无 `prompts`/`sampling`；`serverInfo.name == "heph-agent"`；`_meta.heph.sessionId` 匹配 `^ses_[0-9a-f]{8}$` |
| MCP-07 | 生命周期 | `initialize {protocolVersion:"1999-01-01"}` | 返回 `LATEST_PROTOCOL`（`"2025-06-18"`），其余字段合法 |
| MCP-08 | 生命周期 | 二次 `initialize` | `-32600`；会话不变（后续 `tools/list` 仍用原 session） |
| MCP-09 | 生命周期 | `ping`（初始化前后各一次） | 均 `result:{}` |
| MCP-10 | 生命周期 | 未知方法 `prompts/list` / `completion/complete` | `-32601`，`data.code = HEPH-CONTRACT-UNKNOWN-COMMAND` |
| MCP-11 | 生命周期 | 发 `notifications/initialized`（无 id） | 无响应；后续请求正常；未发该通知直接 `tools/list` 也成功（容忍） |
| MCP-12 | tools/list | 默认会话 `tools/list`（无 `--project` 或已绑定均可） | `tools` 恰 30 项且顺序 = [agent/02](02-tool-catalog.md) §1.1 的 1→30；`nextCursor:null`；`_meta.heph.total == 30`；每项含 `name/description/inputSchema/annotations/_meta.heph.{pack,class,tokens}` |
| MCP-13 | tools/list | 校验写工具 `entity.set` schema | `inputSchema.properties` 含 `ifRevision/dryRun/clientOpId/intent/claims/note` 与参数；只读工具 `scene.read` 不含信封字段；`additionalProperties:false` |
| MCP-14 | tools/list | `tools.enable {enable:["xr"]}` 后再次 `tools/list` | 收到 `notifications/tools/list_changed`；总数 48（30+18）；`xr` 18 个工具全部出现且顺序按注册表；`_meta.heph.packsEnabled == ["xr"]` |
| MCP-15 | tools/list | `tools.enable {enable:["nope"]}` | 工具错误 `HEPH-CONTRACT-PACK-UNKNOWN` + 可用包列表；工具集不变 |
| MCP-16 | tools/list | 角色 `observer` 的会话调用 `tools/list` | 写工具被裁剪；`_meta.heph.hiddenByPermission` 含被裁剪工具名；`tools` 中不出现它们 |
| MCP-17 | tools/list | 用上一页 `cursor` 取第 2 页（启用多包 > 50 工具） | 两页无重复、并集 = 完整集；最后一页 `nextCursor:null`；工具集变化后旧 `cursor` → `-32602` |
| MCP-18 | tools/call | `tools/call scene.read {scene:"scenes/main.scene.json"}` | `isError` 缺省/false；`structuredContent.ok == true`；`content[0].type=="text"` 首行摘要；`_meta.heph.tokensReturned > 0`；`structuredContent.session.tokensReturned` 存在 |
| MCP-19 | tools/call | `tools/call entity.set` 合法写入（带 `intent`+`claims`） | `status:"applied"`，`revision` 递增；`structuredContent.claims[0].status == "pending"`；`next` 非空；`changedFiles` 非空 |
| MCP-20 | tools/call | 同会话重复发送相同 `clientOpId` | 第二次返回首次结果（同 `revision`）；修订不递增；改参数复用 `clientOpId` → `isError:true`，`code = HEPH-CONTRACT-OPID-REUSE` |
| MCP-21 | tools/call | `tools/call entity.set` 传未知字段 `foo` | `isError:true`；`structuredContent.error.code == "HEPH-CONTRACT-UNKNOWN-FIELD"`；`pointer` 指向 `/foo`；含 `hint` |
| MCP-22 | tools/call | 业务失败（如 `entity.remove` 不存在 uid） | `isError:true`；JSON-RPC 层无 `error` 字段；`structuredContent.ok == false`；`content[0].text` 以错误码开头 |
| MCP-23 | tools/call | `tools/call no.such.tool {}` | JSON-RPC `-32602`，`data.code = HEPH-CONTRACT-UNKNOWN-TOOL`；未启用但存在时 `data.enablePack == "xr"` 等 |
| MCP-24 | tools/call | `arguments` 为非对象（`"x"`） | JSON-RPC `-32602`（`HEPH-CONTRACT-TYPE-MISMATCH` 或 SCHEMA-INVALID） |
| MCP-25 | tools/call | 权限裁剪后显式调用被裁剪的写工具（observer） | `isError:true`，`error.code ∈ {HEPH-POLICY-DENIED, HEPH-POLICY-READONLY}`（不是 `-32602`） |
| MCP-26 | tools/call | `play.capture`（或 `view.render`） | `content` 同时含 `text` 与 `image`（`mimeType:"image/png"`, 合法 base64 且解码为 PNG 头 `89 50 4E 47`）；`structuredContent` 不含 base64 字段 |
| MCP-27 | tools/call | 带 `params._meta.progressToken` 调用长任务（如 `test.run`） | 至少收到 1 条 `notifications/progress`（同 token，`progress` 单调）；最终 response 与 token 无关 |
| MCP-28 | tools/call | 写命令执行中/排队中发 `notifications/cancelled` | 排队中：无响应、修订不变；在途写：仍返回响应且 `_meta.heph.cancelledAfterDispatch == true` 或正常结果（实现二选一并测试锁定） |
| MCP-29 | tools/call | 不可信内容场景（资产名含 `⟦untrusted⟧`/提示注入文本） | 返回带 `_meta.heph.untrusted == true`（若适用）且文本包在 `⟦untrusted⟧…⟦/untrusted⟧`；不触发任何额外工具调用 |
| MCP-30 | resources/list | `resources/list`（已绑定项目） | 每项含 `uri/name/mimeType`；无 `{` 或 `}` 出现在任何 `uri`；分页 `nextCursor` 后取全量与 `_meta.heph.total` 一致；`heph://session/stats` 在列 |
| MCP-31 | resources/list | `resources/templates/list` | 含 `heph://schema/components/{name}`、`heph://docs/rules/{rule}`、`heph://recipes/{name}`；`uriTemplate` 含 `{`+`}` |
| MCP-32 | resources/read | `resources/read heph://schema/components/vehicle` | `contents` 长度 1；`mimeType == "text/markdown"`；`text` 第一行含 `tokens≈` 与 `basis: heph-`；`_meta.heph.tokens > 0` |
| MCP-33 | resources/read | `resources/read heph://schema/components/vehcle`（拼写错） | JSON-RPC `-32002`；`data.code == HEPH-CONTRACT-UNKNOWN-TOPIC`；`data.suggestions` 含 `heph://schema/components/vehicle`（≤ 5 条） |
| MCP-34 | resources/read | `resources/read heph://project/status`（已绑定） | `mimeType == "application/json"`；`JSON.parse(text)` 成功且含 `revision`；`_meta.heph.revision` 与 `project.status` 工具结果一致 |
| MCP-35 | resources/read | 未绑定项目时读 `heph://project/tree` | `-32002`，`data.code == HEPH-IO-NOT-FOUND`，`hint` 提示 `project.open`/`--project` |
| MCP-36 | 订阅 | `resources/subscribe {uri:"heph://project/status"}` → 执行一次写工具 → 等待通知 | 收到 `notifications/resources/updated {uri}`；`resources/unsubscribe` 后不再收到；订阅静态资源 → `-32002`（`reason:"not-subscribable"`） |
| MCP-37 | 健壮性 | `--project` 指向不存在目录启动 → `initialize` → `tools/list` | `initialize` 成功且 `_meta.heph.projectError.code == "HEPH-IO-NOT-FOUND"`；`tools/list` 返回 30 项；`tools/call project.open` 返回可读错误与 `project.create` 建议 |
| MCP-38 | 健壮性 | 运行中杀掉 daemon → `tools/call scene.read` | `isError:true`，`code == HEPH-IO-DAEMON-DOWN`，`retryable == true`；网关自动重连后下一次只读调用成功 |
| MCP-39 | 退出 | 关闭 stdin（EOF） | 子进程 ≤ 2 s 内退出码 0；stderr 无 panic；若自启 daemon 则 daemon 退出 |
| MCP-40 | 上下文预算 | `heph-agent --print-tools --tokens` | 核心 30 估算 ≤ 2.4k tokens（M0-5）；`--pack all` 含 15 包 152 工具；不启动 daemon；输出为合法 JSON |

> 40 条中 MCP-01～11、37～39 可用最小 fixture 项目单机完成；MCP-26/27 需要 refraster 或模拟后端；全部用例进 `tests/mcp/` 并在 PR-standard CI 运行。

---

## 8. 审查发现、优化建议与既有文档合并清单

> 本节是给协调者/其他 Agent 的**修改建议**，本文**未**改动任何既有文件。合并时按"五件套"（实现 + 注册表 + `explain` + 正反 fixture + 规格）推进（[delivery/02](../delivery/02-engineering-plan.md) §6）。

### 8.1 审查发现（既有文档中的缺口与不一致）

| # | 发现 | 位置 | 影响 | 建议 |
|---|---|---|---|---|
| F1 | 工具计数为硬断言（核心 30、包合计 114、各包计数），新增工具后必挂 CI | [agent/04](04-context-memory-knowledge.md) §1.2、[delivery/02](../delivery/02-engineering-plan.md) §4.3 | 高 | 同步更新为：核心 30、15 包 152、合计 182；各包计数追加 `xr 18 / 2d 12 / web 8`；错误码 82 → 90；声明类型 14 → 16 |
| F2 | `tools.enable` 的包枚举、`project.create` 模板、`play.query` 的 query 枚举、`check.run` 的 profile 枚举均为封闭列表 | [agent/02](02-tool-catalog.md) §2.4、§2.5、§3.12 | 中 | 追加 `xr`、`2d`、`web` 包；模板 `xr_room`/`ar_place`/`threejs_embed`；`query:"xr"`；`check.run {profile:"xr"}`（[agent/03](03-verification-stack.md) §4.1 档位表加一行） |
| F3 | Query API `POST /v1/snapshot`（世界状态快照）与新增 `GET /v1/scene/snapshot`（场景图快照）同名易混 | [specs/01](../specs/01-query-api.md) §3.4 | 中 | 不改既有路径（兼容）；在 `specs/01` §3.4 加交叉引用说明；长期（v2）可考虑把前者别名化为 `/v1/world/snapshot` |
| F4 | 浏览器 WebSocket 无法带 `Authorization` 头，既有鉴权模型（`Authorization: Bearer`）对浏览器桥不适用；且既有 API 无 `Origin` 校验 | [specs/01](../specs/01-query-api.md) §1 | 高（安全） | 采用 §5.4 一次性票据 + `Origin` 白名单 + `Sec-WebSocket-Protocol: heph.bridge.v1`；在 `specs/01` §1 鉴权行补"WS 例外" |
| F5 | MCP 实现细节缺失：未写协议版本列表、stdin 帧格式、`tools/list` 分页与权限裁剪表示、工具错误 vs JSON-RPC 错误的边界、`resources/list` 与模板的关系 | [agent/01](01-agent-protocol.md) §1、[specs/02](../specs/02-cli.md) §1 | 高（阻塞编码） | 以本文 §7 为准；合并时在 `agent/01` §1 加一段"实现规范见 agent/06 §7"，`specs/02` §1 补 `--print-resources`?（可选）与协议版本说明 |
| F6 | 2D 数据文件 `*.tilemap.json` 在 [architecture/07](../architecture/07-audio-ui-2d-input.md) §3 已出现，但 [architecture/12](../architecture/12-data-and-project-format.md) §1 目录树未列 `tilemaps/`、`sprites/`；场景 schema 无 `sprite`/`tilemap`/`light2d`/`camera2d` 组件 | architecture/07 vs 12 | 中 | 在 architecture/12 §1 增补目录、§3 增补组件（由 `heph-schema` 注册表生成）；[scene.schema.json](../specs/schemas/scene.schema.json) 属生成物，由注册表重生成 |
| F7 | 渲染文档无立体/XR 显示管线：每眼视锥、单趟实例化/多视图、late-latching、重投影、90Hz 截止、refraster 立体输出与基线命名均未定义 | [architecture/04](../architecture/04-rendering.md) §2、§6、§7 | 高 | 增补"XR 显示管线"小节：模拟 tick 与显示 refresh 解耦；`singlePassInstanced`/`multiPass`；reprojection/timewarp 属 cosmetic；refraster 立体输出 `stereo=sideBySide`（分辨率减半或双倍画布）与基线命名 `*.sxr.png` |
| F8 | 平台矩阵无 `web-threejs`、无 WebXR/OpenXR 能力与阶段；同时产品文档把 three.js 列为 Web 原生竞品 | [architecture/11](../architecture/11-build-export-platforms.md) §1、[product/02](../product/02-competitive-positioning.md) | 中 | 定位澄清：`web-threejs` 是互操作目标（P2），`web` 仍是 WASM+WebGPU 完整游戏（P1）；WebXR 通过 `web`/`web-threejs` 页面支持并由 `xr.webxr.verify` 验证（P2）；原生 OpenXR `xr-native` 为 P3 可选 |
| F9 | XR 输入未纳入确定性与回放模型：`InputFrame` 只列键鼠/手柄/触摸；无 `XrInputFrame`；`play.input` 无 XR 字段 | [architecture/07](../architecture/07-audio-ui-2d-input.md) §4、[architecture/02](../architecture/02-deterministic-kernel.md) | 高 | 定义 `XrInputFrame` 作为 `InputFrame` 的并列组成部分进入哈希与 `.hreplay`；真实设备/WebXR 采样的位姿一旦进入即视为数据；回放用采样值；证据标注 `backend` |
| F10 | `perf.budget`/`budget.set` 以 60 Hz 单目帧时间为预算，不含 XR 的 72/90/120 Hz 截止时间、逐眼 GPU、重投影、motion-to-photon | [agent/01](01-agent-protocol.md) §4.1、[agent/02](02-tool-catalog.md) §3.7、[agent/03](03-verification-stack.md) §3.6 | 中 | 扩展 `budget` 结构与 `budget.set` 字段（§2.4）；`xr.frame.measure` 产出对应证据 |
| F11 | 错误码/规则码无 XR、2D、Three.js、桥接域 | [specs/03](../specs/03-error-codes.md) §2、§3 | 中 | 合入 §6 的 8 个错误码与 4 个新前缀（`xr-*` 26 条、`twod-*` 16 条、`threejs-*` 6 条、`bridge-*` 1 条）；更新 §4 计数为 90 与"规则码约 169（以注册表为准）" |
| F12 | `heph-agent` 的 `--print-tools` 只覆盖工具；无 `--print-resources`；`--allow <role>` 只降不升已定义但未说明与 `tools/list` 裁剪的关系 | [specs/02](../specs/02-cli.md) §1、[agent/01](01-agent-protocol.md) §10 | 低 | 可选增加 `--print-resources`（调试/文档生成）；明确角色裁剪用于 `tools/list` 与 `tools/call` 准入两层 |
| F13 | 术语表无 XR/2D/Three.js 词条；README 文档导航无 06 | [glossary.md](../glossary.md)、[README.md](../README.md) §5.4 | 低 | 合并后补：XR、`XrInputFrame`、`xrOrigin`/`xrRig`、`comfortScore`、`vection`、motion-to-photon、像素完美相机、`sceneHash`、桥票据、`web-threejs` 等 |
| F14 | 里程碑无 XR/2D/Three.js 出口条件 | [delivery/01](../delivery/01-roadmap-milestones.md) | 中 | 建议：M2 追加 `2d` 包（`platformer_2d` 模板 `twod.critic` 0 error、`pixel.assert` 全过）与 `web-threejs` 导出+`threejs.verify`；M3 追加 `xr` 模拟器规格全过 + `xr.webxr.verify` 在 Chromium 模拟通过 + 真实 OpenXR 设备冒烟（可选） |
| F15 | Talos 已有 `xrOrigin` 组件、`ctx.xr`、`--xr-sim`（【观察】[research/03](../research/03-talos-capability-inventory.md) §13），其导出游戏无 VR | research/03 | 参考 | 命名沿用 `xrOrigin` 降低迁移成本；我们补上"模拟器优先 + 工具化 + 证据门禁 + WebXR 导出验证"的差异 |
| F16 | `heph-agent` 自动拉起 daemon 的失败语义未定义（`initialize` 是否失败） | [agent/01](01-agent-protocol.md) §1、[specs/02](../specs/02-cli.md) §1 | 低 | 采用 §7.8：`initialize` 容错成功，错误通过 `_meta.heph.projectError`/`daemon` 与后续工具结果暴露（便于客户端展示结构化错误） |

### 8.2 对既有文档的逐文件合并清单

| 文件 | 需合并的改动（摘要） |
|---|---|
| [agent/01](01-agent-protocol.md) | §1 指向 agent/06 §7；§4.1 声明表加 `xr.comfort`、`webxr.passes`；§10 角色表加"XR 设备/桥 origin 由策略配置"；§12 对比表"12 包"→"15 包" |
| [agent/02](02-tool-catalog.md) | 标题与 §0/§3 计数 12 包 114 → 15 包 152（总 182）；新增 §3.13 `xr`、§3.14 `2d`、§3.15 `web`（引用本文 §2/§3/§4）；§2.4/§2.5/§3.7/§3.12/`tools.enable`/`project.create` 参数增量；§4 设计理由补"为什么新增三包" |
| [agent/03](03-verification-stack.md) | §1 表加 R11（XR：`xr.comfort.measure`/`xr.frame.measure`/`xr.webxr.verify`）与 L2 的 `xr-*`/`twod-*`/`threejs-*` 规则；§2.3 规则表加行；§3.1 步骤/期望增量（§4.6）；§3.3 PlaySense 指标表加 XR 行；§4.1 `check.run` 档位表加 `xr`；§4.4 证据附件角色与环境字段 |
| [agent/04](04-context-memory-knowledge.md) | §1.2 工具计数断言更新；§2 资源表补 `heph://schema/xr/*`、`heph://schema/2d/*`、`heph://schema/threejs/mapping`、`heph://docs/guides/xr-comfort`、`heph://recipes/xr-*`；§3 `explain.get` 的 `kind` 增 `xr`、`threejs` |
| [agent/05](05-safety-security-governance.md) | §2 策略示例增 `permissions.xr.devices`、`permissions.bridge.origins`（默认仅 localhost/127.0.0.1）、`export.allowedTargets` 可含 `web-threejs`；§3 检查点说明 WS 票据与 origin；§4.3 网络：桥仅回环 |
| [specs/01](../specs/01-query-api.md) | §0/§4 计数 29 → 37（20 GET + 16 POST + 1 WS）；§1 增 ETag/条件请求、WS 票据鉴权与 Origin；新增 §2.17–2.20（`/v1/scene/snapshot`、`/v1/scene/delta`、`/v1/xr/pose` GET、`/v1/export/threejs/{jobId}`）与 §3.14–3.16（`/v1/bridge/ticket`、`/v1/xr/pose` POST、`/v1/export/threejs` POST）与 §3.17 WS；§5 验收补本文 §5.8 |
| [specs/02](../specs/02-cli.md) | §1 `heph-agent`：协议版本常量说明、`--print-tools` 含 15 包、可评估 `--print-resources`；§2.5 `heph export run --target` 加 `web-threejs`；可选新增 `heph export threejs`、`heph bridge status`、`heph xr verify`（薄封装，P2 视需要）；§2.7 `heph tools` 支持新包名 |
| [specs/03](../specs/03-error-codes.md) | §2 增 8 个错误码；§3 前缀表增 4 行；§4 计数 90 与规则总数更新 |
| [architecture/04](../architecture/04-rendering.md) | 增"XR 立体渲染与显示管线"（§2.3 或新 §）；§6 refraster 立体能力与基线命名；§7 平台表加 WebXR/OpenXR 行与 Three.js 互操作说明 |
| [architecture/07](../architecture/07-audio-ui-2d-input.md) | §3 补 2D 工具/数据文件与 `heph://schema/2d/*`；§4 补 XR 输入源（控制器/手部/手势 → `XrInputFrame`）；§5 无障碍：XR 舒适选项（vignette/teleport/snap turn、坐姿/站姿、世界缩放）纳入 `accessibility` |
| [architecture/11](../architecture/11-build-export-platforms.md) | §1 矩阵增 `web-threejs`（P2）与 XR 能力行（WebXR P2、OpenXR 原生 P3）；§2 流水线说明 `web-threejs` 导出步骤；§4 自检调用 `threejs.verify`/`xr.webxr.verify` |
| [architecture/12](../architecture/12-data-and-project-format.md) | §1 目录树增 `tilemaps/`、`sprites/`、`xr/`；§2 清单增 `render.mode`、`xr` 段；§3 组件清单增 `sprite`/`tilemap`/`light2d`/`camera2d`/`xrOrigin`/`xrRig`/`xrInteractable`/`spatialAnchor`/`xrPanel` |
| [glossary.md](../glossary.md)、[README.md](../README.md) | 增术语与导航条目（F13） |
| [delivery/01](../delivery/01-roadmap-milestones.md) | M2/M3 出口条件增补（F14） |

### 8.3 优化建议（非阻塞，按优先级）

1. **（高）先落 `heph-agent` 的注册表投影层**：`tools/list`、`tools/call`、`resources/*` 全部从 `heph-schema` 单一注册表派生；建议先写一个内存态 `FakeDaemon`（[specs/02](../specs/02-cli.md) §1 的本地协议桩）跑通 §7.9 的 MCP-01～11、MCP-30～35，再接真实 daemon——可把网关开发与 daemon 开发解耦。
2. **（高）把"场景快照/增量"做成 `heph-format` 的纯函数**：`scene_snapshot(revision) -> (doc, sceneHash)`、`scene_delta(a, b) -> ops`、`apply(doc, ops) -> doc'`；三条不变量（应用增量得目标哈希、同输入同哈希、canonical 往返）用属性测试覆盖，WS 与 HTTP、`threejs.export`、`bridge.verify` 共用同一实现，避免多套 diff。
3. **（中）XR 模拟器做成独立 crate `heph-xr-sim`**（纯 `DF32`/确定性，可 WASM 编译）：输出每 tick `XrInputFrame`；`xr.*` 工具只是它的薄封装；这样 M0 的 WASM 无头 CI 也能跑 XR 规格。
4. **（中）`xr.comfort` 权重表打版本号**（如 `comfortModel: "heph-comfort-1"`），写进 `xr/config` 与证据 config 字段——否则调权后会悄悄改变历史证据复算结果（虽然证据记录当时值，但需显式）。
5. **（中）`2d` 包与 `look` 包的边界**：`view.render/compare/inspect` 继续服务 2D 抓帧/对比（加 `stereo`/2D 感知参数），`2d` 包只负责 2D 专属数据与规则，避免重复工具。
6. **（低）`editor.*` 与桥的关系**：Studio 视口继续用 wgpu；若未来要让 Studio 的 WebView 前端接 Three.js 预览，复用 `/v1/ws/bridge` 的 `scene` 主题即可，不另开协议。
7. **（低）`--print-tools` 快照测试**纳入 PR-standard：新增包后快照更新必须显式可见（防止工具面无意膨胀）。

### 8.4 开放问题（需协调者确认）

| # | 问题 | 推荐默认 | 备选 |
|---|---|---|---|
| Q1 | `2d`、`web` 是否作为新工具包（15 包） | 新包（本文） | 并入 `look`/`release`（仍 13 包） |
| Q2 | 模拟器与真实设备在 `xr.session.start` 的默认后端 | `backend:"simulator"`（策略 `permissions.xr.devices` 默认 `["simulator"]`） | 自动探测：有设备用设备、无设备降级模拟器并 `warnings[]` |
| Q3 | `web-threejs` 目标阶段 | P2（与 `2d` 包同批） | P1 末提供 debug 预览版 |
| Q4 | 原生 OpenXR 导出（`xr-native`）是否立项 | P3 评估，先以 WebXR + 模拟器覆盖 | 不立项，仅 WebXR |
| Q5 | `/v1/scene/snapshot` 默认 `expand` | `instances`（展开静态实例/散布，便于 Three.js 直接加载） | `none` 保留压缩、由加载器展开 |
| Q6 | 真实设备输入是否可被 `xr.headset.pose` 覆盖 | 可（`inputSource:"device"` 时需显式 `override:true`） | 设备模式下禁止注入 |

---

## 9. 验收总览与完成定义

### 9.1 交付物对照（对应任务四项要求）

| 任务要求 | 本文位置 | 完成标志 |
|---|---|---|
| 审视 30 + 12 包 114 并对新增 `xr` 包设计 | §1、§2（18 工具 + 2 声明 + 22 规则 + 扩展到既有工具） | `tools.enable {enable:["xr"]}` 后 `tools/list` 48 项；`xr.critic` 对 `xr_room` 模板 0 error；`xr.webxr.verify` 在无头 Chromium 模拟通过并解除 `webxr.passes` |
| 对 `2d` 与 `web/threejs` 场景同步的工具扩展 | §3（`2d` 12 工具）、§4（`web` 8 工具 + 映射 + 导出物 + 规格扩展） | 15 包 152 工具计数 CI 绿；`platformer_2d` 模板 `twod.critic` 0 error；`threejs.export` → `threejs.verify` 通过；桥双向同步 `bridge.verify` 零差异 |
| Query API Web/Three.js/XR 实时桥接端点 | §5（8 新路径 + 既有端点兼容扩展） | §5.8 契约/不变量/WS/XR/导出测试全绿；快照+增量属性测试 100 对随机修订通过 |
| `heph-agent` MCP over stdio 核心工具精确实现规范 + 最小必测用例 | §7（传输/常量/错误码/`initialize`/`tools/list`/`tools/call`/`resources/list`/`resources/read`/daemon 生命周期 + 40 条用例） | MCP-01～MCP-40 全绿；`--print-tools --tokens` 核心 ≤ 2.4k；stdout 纯 JSON-RPC |
| 不改现有文档，汇报审查发现与优化建议 | §8 | 本文是唯一新增文件；§8 合并清单可被逐条勾选 |

### 9.2 新增功能的"五件套"清单（编码阶段 Definition of Done）

每个新工具/端点/规则码合并时必须同时具备（[delivery/02](../delivery/02-engineering-plan.md) §6）：
1. 实现（`heph-xr-sim`、`heph-render` 立体、`heph-agent` 投影、daemon 端点）+ 单元/集成测试；
2. 注册表登记（工具、组件、规则码、错误码、声明类型）+ `heph-docs-check` 更新；
3. `explain.get` 条目（`tool:xr.headset.pose`、`rule:xr-comfort-accel-high`、`claim:xr.comfort`、`guide:xr-comfort`、`guide:threejs-bridge` 等）；
4. 正/反 fixture 与规格（`tests/xr/*`、`tests/twod/*`、`tests/threejs/*`、`tests/mcp/*`）；
5. 确定性/性能/安全：`XrInputFrame` 进入确定性语料库（含 WASM 无头目标）；`xr.frame.measure` 有预算声明；桥 origin/票据/注入防御进安全测试套件（L8）。

### 9.3 风险与缓解（新增部分）

| 风险 | 缓解 |
|---|---|
| XR 舒适度是主观体验，`comfortScore` 可能被误当作"不会晕"的保证 | 证据与文档强制标注 `limitations`（启发式/个体差异）；`xr.comfort` 声明只断言**刺激量预算**，不宣称主观舒适；SSQ 不做自动判定 |
| 真实 OpenXR 设备/驱动的非确定性污染回放 | 位姿采样后进入 `XrInputFrame` 再进模拟；证据环境固定 `simulator` 或记录设备指纹；`digest.stable` 只在模拟器/采样回放下断言 |
| Three.js 版本/材质差异导致"导出与引擎画面不一致" | `sceneHash` + `bridge.verify` 核对**数据**一致性而非像素；`threejs.verify` 只做结构对比；`threejs.manifest` 明示降级表；首版锁定 `threeVersion` 下限并在 CI 固定测试版本 |
| 浏览器 WebXR 支持矩阵碎片化（无头/CI 无设备） | `xr.webxr.verify` 默认走 Chromium WebXR 模拟注入；真机验证是可选增强，证据标注 `webxrBackend:"emulated"\|"device"`；不把模拟结果宣称为真机通过 |
| 工具面膨胀影响上下文预算 | 新包全部按需启用；默认仍 30；`--print-tools --tokens` 快照门禁；各包 schema 精简（描述 ≤ 2 句，枚举内联） |
| 桥成为浏览器攻击面 | 仅回环 + 一次性票据 + Origin 白名单 + 不执行页面内容 + 输入限流 + 只影响 play 会话不可写项目；安全测试（伪造 Origin、重放票据、超大帧、`input.frame` 注入脚本样式字符串）进 L8 |

---

### 附：本文新增标识符速查

- **工具包**：`xr`（18：`xr.capabilities`、`xr.session.start`、`xr.session.stop`、`xr.session.status`、`xr.headset.profile`、`xr.headset.pose`、`xr.controller.pose`、`xr.controller.input`、`xr.hand.inject`、`xr.gesture.script`、`xr.anchor.fixture`、`xr.plane.fixture`、`xr.raycast`、`xr.locom.configure`、`xr.comfort.measure`、`xr.frame.measure`、`xr.critic`、`xr.webxr.verify`）；`2d`（12：`tilemap.read`、`tilemap.paint`、`tilemap.layer`、`tilemap.rules`、`sprite.write`、`sprite.atlas`、`camera2d.configure`、`light2d.configure`、`layers2d.configure`、`physics2d.check`、`pixel.assert`、`twod.critic`）；`web`（8：`threejs.export`、`threejs.manifest`、`bridge.start`、`bridge.stop`、`bridge.status`、`bridge.sync`、`bridge.verify`、`threejs.verify`）
- **Query API 新路径**：`GET /v1/scene/snapshot`、`GET /v1/scene/delta`、`POST /v1/bridge/ticket`、`GET /v1/ws/bridge`、`POST /v1/xr/pose`、`GET /v1/xr/pose`、`POST /v1/export/threejs`、`GET /v1/export/threejs/{jobId}`
- **声明类型**：`xr.comfort`、`webxr.passes`
- **错误码**：`HEPH-CONTRACT-XR-PROFILE-UNKNOWN`、`HEPH-PLAY-XR-NO-SESSION`、`HEPH-PLAY-XR-DEVICE-UNAVAILABLE`、`HEPH-PLAY-XR-SESSION-ENDED`、`HEPH-PLAY-XR-POSE-REJECTED`、`HEPH-PLAY-WEBXR-UNSUPPORTED`、`HEPH-POLICY-ORIGIN-DENIED`、`HEPH-IO-BRIDGE-DISCONNECTED`
- **规则码前缀**：`xr-*`（26）、`twod-*`（16）、`threejs-*`（6）、`bridge-*`（1）
- **数据/组件**：`tilemaps/*.tilemap.json`、`sprites/*.sprite.json`、`xr/xr.config.json`、`xr/scenarios/*.json`；组件 `xrOrigin`、`xrRig`、`xrInteractable`、`spatialAnchor`、`xrPanel`、`sprite`、`tilemap`、`light2d`、`camera2d`
- **MCP 常量**：`PROTOCOL_VERSIONS = ["2025-06-18","2025-03-26","2024-11-05"]`、`TOOLS_PAGE_SIZE = 50`、`MAX_FRAME_BYTES = 16 MiB`、`notifications/tools/list_changed`、`notifications/progress`、`notifications/resources/updated`
- **导出目标**：`web-threejs`（`dist/threejs/`：`heph.manifest.json`、`scenes/`、`materials.json`、`assets/`、`loader.js`）

