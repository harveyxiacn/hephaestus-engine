# 架构 01 · 系统总览

> 状态：设计草案 · 关联 ADR：[0001 Rust 内核 + wgpu](../adr/0001-rust-core-wgpu.md)、[0003 文本优先格式](../adr/0003-text-first-project-format.md)、[0004 Agent 网关与修订](../adr/0004-agent-gateway-and-revisions.md)、[0005 TypeScript + QuickJS](../adr/0005-typescript-quickjs-behaviours.md)、[0008 XR 空间输入与 Three.js 桥接](../adr/0008-xr-spatial-and-threejs-bridge.md)
> XR / Web 详细设计：[architecture/13](13-xr-spatial-and-web-threejs.md)；对应工具与端点：[agent/06](../agent/06-xr-2d-threejs-agent-tools.md)、[specs/01](../specs/01-query-api.md) §2.17–§3.17。

---

## 1. 架构目标（按优先级）

1. **可验证**：任何对项目的修改都经过同一条命令通道、产生不可变修订、可被独立的验证栈检查并产出证据。
2. **确定性**：模拟内核的输出只取决于（修订、输入、引擎版本），与线程数、硬件浮点实现、操作系统无关。
3. **多客户端一致**：编辑器、CLI、Agent 网关、插件是同一协议的不同客户端，不存在"只有编辑器能做"的写路径。
4. **无头优先**：引擎的每个子系统都能在没有窗口、没有 GPU、没有音频设备的环境里运行并给出可断言的读数。
5. **跨平台**：原生（Windows / Linux / macOS）与 WASM 共用一份模拟与脚本代码；渲染器通过 wgpu 覆盖 DX12 / Vulkan / Metal / WebGPU。
6. **可演进**：格式版本化、协议版本化、插件沙箱化；升级可迁移、可诊断。

**非目标（v1 架构层面）**：分布式模拟（多人是"各机全量模拟 + 输入同步"）、云端渲染、实时协作编辑（CRDT 级）——并发编辑以"命令 + 租约 + 三方合并"解决，足够覆盖 2–5 个 Agent/人。

---

## 2. 系统上下文

```
                          ┌───────────────────────────────────────────────┐
   人（开发者/美术/讲师）──▶│ Heph Studio（Tauri 壳 + TS 前端 + wgpu 视口）  │──┐
                          └───────────────────────────────────────────────┘  │ 命令 / 事件（本地 IPC）
                                                                             ▼
   AI 助手（Claude Code、  ┌──────────────┐   MCP stdio   ┌──────────────────────────────────┐
   Codex、Cursor…）────────▶│ heph-agent   │──────────────▶│   Workspace Host（每个项目唯一）  │
                          └──────────────┘   (客户端)     │  heph-workspace                  │
   CI / 脚本 / 自动化 ─────▶ heph CLI ────── 本地 IPC ─────▶│  · 命令总线 → 修订 → 历史         │
                                                          │  · 构建/烹饪/检查调度             │
   HTTP 客户端 / 测试 ─────▶ Query API（仅回环 + 令牌）────▶│  · 租约 / 合并 / 证据库 / 记忆     │
                          ┌──────────────────────────────────┐                  │
                          │ Runtime（heph-runtime）           │◀── 修订/构建产物 ─┤
                          │ 窗口或无头 · 模拟 tick · 脚本 · 渲染│                  │
                          │ Play 会话管理（step/snapshot/fork）│                  │
                          └──────────────────────────────────┘                  │
                                                                             │
   项目目录（磁盘）◀──── 只有 Workspace Host 写入：source 文件 + .heph/ 缓存与历史

   浏览器（apps/web-studio / 宿主 Three.js 应用）──▶ @heph/three-bridge
        ──▶ Query API：/v1/ws/bridge（实时）· /v1/scene/snapshot|delta（HTTP）· /v1/xr/pose
        只读订阅场景与运行态 + 回传输入帧；永不写项目（ADR-0008）
```

**一句话**：项目磁盘只由 **Workspace Host** 写；所有人（编辑器、Agent、CLI）发**命令**给它；运行中世界由 **Runtime** 承载并提供 Query API；**验证栈**读取修订与运行结果，生成**证据包**写回工作区。浏览器侧（`apps/web-studio` 与嵌入 `@heph/three-bridge` 的宿主 Three.js 应用）是**只读渲染客户端**：只能订阅场景/运行态并回传输入帧，永不写项目（[ADR-0008](../adr/0008-xr-spatial-and-threejs-bridge.md) 决策 7）。

---

## 3. 进程与部署形态

| 进程/二进制 | 角色 | 关键点 |
|---|---|---|
| `heph`（CLI） | 一切命令行入口；也内嵌 Workspace Host（无其他宿主时） | `heph run` 启动 Runtime；`heph serve` 提供 Query API；`heph mcp` 可等价 `heph-agent` |
| `heph-agent` | MCP over stdio 网关（stdio 用 stdin/stdout，日志走 stderr） | 轻量；把工具调用翻译成对 Workspace Host 的 IPC 或本地 Runtime 的 HTTP；自带完整性校验与工具 Schema 生成 |
| Workspace Host（库 `heph-workspace`，可嵌入 `heph`、`heph-agent`、`heph-studio` 或独立 `heph-workspaced`） | 项目的唯一写入者：命令、修订、构建、检查编排、租约、合并、证据、笔记 | 通过 `.heph/lock` 文件与操作系统文件锁保证每项目唯一；崩溃后从命令日志恢复 |
| `heph-studio` | 编辑器：Tauri v2 外壳 + TS 前端 + wgpu 视口（同一进程内嵌 Workspace Host 或连接外部宿主） | 人类客户端；也暴露 `editor.*` 工具给 Agent 操作用户界面 |
| Runtime（`heph-runtime`，嵌入 `heph run`、`heph serve`、Studio 的 Play、导出游戏） | 加载某修订的构建产物，运行世界：模拟 tick、脚本、音频、渲染、Query API | 无头模式不需要 GPU/窗口；窗口模式可热重载修订 |
| Relay / Room Host（`heph relay`、`heph room-host`） | 回滚多人：席位、时钟、输入广播、每房间 checker | 可选独立部署；只转发输入与摘要，不模拟玩家视角（checker 例外） |
| 导出游戏（`heph-runtime` + 打包资源） | 玩家运行的成品；内置只读运行时，不含编辑器与工作区 | 仍可说同一网络协议；崩溃报告本地保存 |
| `apps/web-studio`（浏览器，Vite + Three.js） | Studio Lite / Web Viewer：实时视口、大纲、检查器、Activity、时间轴、Agent 调试台、XR 模拟面板（[product/04](../product/04-multimodal-2d-3d-xr-threejs-scenarios.md) §3） | 基于 `@heph/three-bridge`；经 `/v1/ws/bridge` 连接 daemon（票据 + Origin 白名单）；默认只读，写操作仍走 MCP/CLI 命令信封 |
| 宿主 Three.js 应用 / `web-threejs` 导出页 | 第三方网页嵌入 Hephaestus 世界（T1 实时 / T2 `heph-wasm` Worker 内嵌 / T3 HTTP 轮询） | 渲染器、相机、循环归宿主；Hephaestus 只提供 `heph.root` 与 `heph.frame()`；WebXR 经 `renderer.xr` |

**单机（默认）**：Studio 或 `heph-agent` 之一内嵌 Workspace Host；Play 由 Studio 启动一个 Runtime 子进程或线程。**团队（可选，P2）**：一台机器运行 `heph-workspaced`，多人多 Agent 通过 IPC/网络接入，证据与基准可共享。**CI**：`heph check` 在无头容器中启动临时宿主执行。

---

## 4. 核心数据流

### 4.1 写入路径（唯一）

```
客户端（Studio / Agent / CLI / 插件）
   │  Command { op, args, ifRevision?, dryRun?, clientOpId?, intent?, claims?[], actor }
   ▼
Workspace Host
   ├─ 1. 解析与鉴权：策略（heph.policy.json）、租约、能力范围
   ├─ 2. 期望检查：ifRevision 与 head 比较（或 baseRevision 三方合并）
   ├─ 3. 领域校验：Schema + 语义规则（heph-schema / heph-verify::contract），收集 findings；失败 → 结构化拒绝（含 fix?）
   ├─ 4. dryRun? 返回预测 diff + findings，不落盘
   ├─ 5. 应用为候选树 → 规范化（canonical JSON）→ 计算新修订 ID
   ├─ 6. 追加 Change 记录（history/changes.jsonl，哈希链）
   ├─ 7. 派发事件：revision.created → 构建/烹饪（增量）→ 受影响检查（可选自动 check.run）
   └─ 8. 返回 WriteResult { revision, changeId, diff[], findings[], evidence?, next[] }
```

- **修订 ID**：`rev_` + 项目源树（不含 `.heph`）的 Blake3 Merkle 根的前 16 字节 base32。同样内容 = 同样修订 ID；修订不可变。
- **构建流水线**（异步，按依赖图增量）：`parse → schema → typecheck(TS) → behavior bundle → scene bake/contract → asset cook → playable build`。状态机：`editing → building → checking → ready | failed | superseded`，与 Talos 的 `build.status` 概念相同，但**检查结果与证据绑定到修订**。
- **写入类型**：`scene.patch`、`entity.*`、`behaviour.write`、`terrain.*`、`material.write`、`shader.write`、`vfx.write`、`settings.set`、`notes.append`（非项目树）、`lease`（非修订操作）、`revert`（生成逆变更的新修订）、`replay.freeze`（把当前回放冻结为 `tests/*.hephspec.json`）。

### 4.2 运行路径

```
修订（ready） ──load──▶ Runtime
   input（OS 设备 | play.input 脚本 | 回放文件 | 网络对等输入 | XR 设备→量化→XRInputFrame | 桥接 input.frame）
        │
        ▼  每个固定 tick
   Scheduler：按静态顺序执行系统（有读写集的系统按确定性任务图并行）
     Input（含 heph-spatial：XR 输入系统/手势/锚点与平面注册表） → 脚本(behaviour/system) → 物理/角色/载具/导航 → 动画求值 → 水/浮力 → 事件 → 哈希
        │
        ├─ 每系统 digest（blake3）→ 累计 tick digest → 写入回放/暴露 /v1/digests
        ├─ 状态快照钩子（回滚/step/snapshot/分叉）
        └─ 事件总线（脚本、触发器、UI 通知、Query 长轮询）
   渲染帧（可变帧率）：读取「已提交 tick 状态 + 插值」→ wgpu 绘制（cosmetic，不写回模拟）
                       └→ 同一份渲染世界抽取 → @heph/three-bridge（第二个 cosmetic 客户端；XR 头部视图用设备最新位姿）
   Query API（仅回环 + 会话令牌）：读状态、step、snapshot/restore/fork、输入、抓帧、场景快照/增量、XR 位姿、桥接 WebSocket
```

### 4.3 验证路径

```
修订 R + 策略 → check.run(profile)
   fast     : 契约 + Schema + 类型检查 + 受影响 hephspec（无 PlayAgent）            （秒级）
   standard : + 受影响场景 PlayAgent 冒烟 + UI critic + 视觉基线（受影响镜头）      （十秒–分钟）
   full     : + 全部规格 + 全量 PlayAgent + 性能预算 + 确定性套件 + 导出冒烟         （分钟）
   → Evidence Bundle（哈希链、可签名）写入 .heph/evidence/ 并挂到修订 R
   → 声明（Claim）状态更新：discharged / failed / unverified
   → 策略门禁：R 可标记 ready/done 当且仅当所有必需声明已解除（或策略允许 manual-review）
```

---

## 5. Crate 地图（Rust 工作区）

```
crates/
  heph-math        DF32 软件浮点、Q32.32 定点、det RNG、向量/四元数/矩阵、确定性超越函数表、几何基元
  heph-core        ID、ECS（archetype + COW 页）、事件总线、时钟、确定性调度器、Blake3 状态哈希、快照
  heph-schema      所有可序列化类型、serde、JSON Schema 生成、注册表宏（组件/工具/规则/错误码单一来源）
  heph-format      项目/场景/配方文件的规范化读写、JSON Pointer、RFC 6902 Patch、三方合并、迁移
  heph-workspace   Workspace Host：命令总线、修订、历史哈希链、租约、合并、构建状态、证据库、笔记、策略
  heph-sim         刚体/碰撞/关节/触发器、角色控制器、射线载具、浮力、固定翼/多旋翼、导航网格与寻路、动画求值
  heph-spatial     【sim-core，ADR-0008】XRInputFrame 解码、XR 输入系统（xrHead/xrController/xrHand/xrGaze）、确定性手势识别、
                   锚点/平面/场景网格注册表、spatialPointer 射线拾取（用 heph-sim 碰撞）、XrRequest 出队、交互积木 Rust 部分
  heph-worldgen    地形算子依赖图、水文、海洋谱（CPU 确定性）、植被散射、道路/地块/聚落、GIS 导入
  heph-script      QuickJS-ng 宿主、@heph/api 绑定、ctx 命名空间实现、状态序列化、静态禁用检查
  heph-render      wgpu 设备/交换链、渲染图、S 档管线、HD 模块（P3）、材质系统、WGSL 编译与静态计量；XR 立体 multiview、透视层、晚锁存（P3）
  heph-refraster   无头参考光栅器（确定性三角形/线条/UI 光栅，CI 截图与像素快照）
  heph-asset       内容寻址存储、导入器（glTF/KTX2/PNG/OGG/WAV/TTF）、烹饪、缩略图、来源、库
  heph-audio       混音图、总线/效果/快照、事件求值、Null 后端、离线合成器
  heph-ui          布局引擎（flex/grid 子集）、样式/令牌/主题、屏幕栈、焦点与导航、输入路由、无障碍树
  heph-net         回滚协议、输入帧、校验和、Relay/Room、checker、通行证
  heph-xr          【平台域，ADR-0008】trait XrBackend（openxr · webxr · three · sim · null）、量化器 RawXrSample(f32) → XRInputFrame、
                   SimBackend 合成设备（位姿脚本 + 合成房间）；feature `openxr` / `webxr`；不得被任何 sim crate 依赖
  heph-verify      契约规则、Critic、PlayAgent、hephspec 执行器、视觉比对、性能预算、证据包构建
  heph-agent       MCP 服务器、工具注册表、explain、资源、会话、权限/支出账本钩子
  heph-runtime     引擎宿主：加载修订、tick 循环、Play 会话、Query API（axum，含 /v1/scene/*、/v1/xr/pose、/v1/ws/bridge）、抓帧、热重载
  heph-build       导出合成（单文件打包）、Web 导出、web-threejs 导出（preset scene/game）、头部校验、崩溃报告
  heph-plugin-host 插件清单、WASM 沙箱（wasmtime）与首方原生插件接口
  heph-cli         `heph` 二进制与子命令
  heph-wasm        Runtime 的 WASM 绑定（浏览器/导出 Web）；暴露 Bridge ABI（T2 嵌入：SharedArrayBuffer/Transferable）与 WebXR 输入注入
apps/
  heph-studio/     Tauri 应用（Rust 壳 + packages/studio-ui）
  heph-agent-bin/  `heph-agent` 二进制（薄壳）
  web-studio/      Vite + Three.js 的 Studio Lite / Web Viewer（基于 @heph/three-bridge；只读观察 + Agent 调试台 + XR 模拟面板）
plugins/           first-party：geodata、training-kit、digital-twin（P3）、maritime（P3）…
packages/          TS：@heph/api、@heph/gameplay（含 /xr 交互积木）、@heph/verify-types、@heph/studio-ui、@heph/tsx-compiler（Studio 内嵌）、
                   @heph/three-bridge（Three.js 只读渲染客户端；`three` 为 peerDependency；子路径 /ws /http /wasm /scene /materials
                   /assets /interp /input /pick /xr /2d /debug；/xr 内含 TS 量化器，与 heph-xr 共享黄金向量）
specs/             规范文档 + JSON Schema + 错误码注册表快照（由 heph-schema 生成）
tests/             conformance（规则/工具/端点）、determinism（跨平台摘要）、fixtures（项目/资产）
```

**依赖规则**：`heph-math` 不依赖任何 I/O；`heph-core`/`heph-sim`/`heph-worldgen`/`heph-spatial` 不得依赖 `wgpu`、`tokio`、`std::time`、`std::fs`、`rand`（由 CI 的 `cargo-deny`/自定义 lint 检查）；`heph-spatial` 只依赖 `heph-math`、`heph-core`、`heph-sim`、`heph-schema`，禁止出现 `f32/f64`，且任何 sim crate 不得依赖 `heph-xr`、`openxr`、`web-sys`（ADR-0008 不变量 I1）；`heph-render`/`heph-audio`/`heph-ui`/`heph-xr` 是 cosmetic/平台域，可依赖平台设施但不得进入状态哈希；`@heph/three-bridge` 与 `apps/web-studio` 只通过 Query API / 桥协议或 `heph-wasm` Bridge ABI 访问引擎，不依赖任何写命令接口；`heph-agent` 只依赖 `heph-workspace` 的客户端 API 与 `heph-runtime` 的 HTTP 客户端。

**XR / Web 单元落位速查**（详见 [architecture/13](13-xr-spatial-and-web-threejs.md) §3.1）：

| 单元 | 类型 | 确定性域 | 依赖约束 / 职责边界 |
|---|---|---|---|
| `heph-spatial` | Rust crate | **sim-core** | 仅 `heph-math`/`heph-core`/`heph-sim`/`heph-schema`；无 I/O、无硬件浮点；一切影响玩法的 XR 逻辑在此 |
| `heph-xr` | Rust crate | 平台（HostF32） | 可依赖 `openxr`/`web-sys`；只产出 `XRInputFrame` 字节与渲染视图；不得被 sim crate 依赖 |
| `@heph/three-bridge` | npm 包 | cosmetic（浏览器） | 只读渲染 + 输入采集；拾取结果不得作为玩法输入；无项目写能力 |
| `apps/web-studio` | Vite 应用 | cosmetic + editor | 组合 `@heph/three-bridge` 与 Studio Lite 面板；编辑动作仍经 MCP/CLI 命令信封（带 `ifRevision`），预览证据不得单独解除声明 |

---

## 6. 线程模型

| 域 | 线程 | 说明 |
|---|---|---|
| 模拟 | 1 个 tick 驱动器 + N 个确定性工作线程（固定大小，可配 1–16） | tick 内按任务图并行（有读写集的系统）；归并按索引顺序；N 不影响结果 |
| 渲染/呈现 | 主线程（窗口事件循环）+ 渲染线程 | 只读已提交 tick 状态的插值视图；GPU 提交；不阻塞 tick |
| 脚本 | 由 tick 驱动器在同 tick 内顺序调用各行为的 `onTick`（确定性）；可选的"沙箱并行"仅限无状态纯函数（P2 研究） | QuickJS 实例每世界一个；禁止在脚本中创建线程/异步竞态；JS 的 `Promise` 微任务在 tick 末尾按确定顺序排空 |
| 宿主/IO | Tokio 运行时（CLI、Query API、Workspace IPC、资产烹饪、遥测） | 不参与模拟状态；与模拟通过无锁通道/命令队列交互 |
| 编辑器 UI | 主线程（Studio）+ 前端 webview | 通过 IPC 发命令；渲染视口共享纹理或独立窗口（Tauri 多 webview/原生子窗口） |

**tick 的输入边界**：操作系统输入在 `input sample` 阶段被收集为有序列的输入帧（设备事件带序号），一旦进入模拟即被视为数据；回放/测试/网络输入走同一输入帧结构。输入延迟模型固定（采样→生效 tick 数可配），保证确定性。

---

## 7. 确定性边界

| 域 | 允许的数学 | 是否进入状态哈希 | 例子 |
|---|---|---|---|
| `sim-core` | `DF32`（软件 IEEE-754 binary32 子集）+ `Fix32` + 整数；禁 FMA/禁 fast-math/禁依赖 libm 的超越函数（用 `heph-math` 的确定性实现） | 是（每系统摘要） | 刚体、角色、载具、导航、脚本状态、水位/浮力、动画状态机时间、得分/计时；**`heph-spatial`**：`xrRig` 变换与移动、量化头/手位姿组件、手势识别、锚点/平面注册表、`spatialPointer` 拾取 |
| `sim-input`（边界） | 整数（量化后的规范字节） | 是（作为输入进入回放与哈希） | `InputFrame`（键鼠/手柄/触摸）及其 `xr` 扩展块 **`XRInputFrame`**：XR 设备位姿 → `heph-xr` 量化（位置 2⁻¹⁶ m、四元数 smallest-three）→ sim；神谕答案（hit-test/锚点/平面）；桥接 `input.frame` / `POST /v1/xr/pose` 注入 |
| `sim-derived` | 输入为 sim-core 状态 + 种子；允许 `DF32` | 是（若被 gameplay 读取）或否（纯表现） | 程序化植被摆放（由种子决定）、程序化动画（IK 目标来自 sim）——凡影响玩法的必须确定为 sim-core |
| `cosmetic` | 硬件 f32、SIMD、GPU | 否 | 渲染、粒子、音频混音、UI 动画过渡、后处理；**XR 显示**：立体渲染、透视合成、重投影、晚锁存头部视图、手部网格、光照估计（`heph-render`、`heph-xr` 的渲染部分）；**`@heph/three-bridge`**：Three.js 渲染、插值、近似材质、`Raycaster` 悬停高亮 |
| `platform` | 任意（不进入 sim） | 否 | `heph-xr` 后端（OpenXR/WebXR/three/sim 的原始采样、会话管理）——只有量化后的 `XRInputFrame` 跨过边界 |
| `editor` | 任意 | 否 | 视口相机、gizmo、缩略图；**`apps/web-studio`** 的视角、选中、叠加层；Three.js 拾取 → `entity.select` |

- **规则**：任何脚本可读回并影响玩法的数据必须属于 `sim-core` 或由 `sim-core` 确定性派生；`ctx.visual` 类只写不读。
- **XR 规则**（ADR-0008）：玩法只读 tick 对齐的量化位姿，渲染用设备最新预测位姿（双位姿模型）；影响玩法的手势必须在 `heph-spatial` 内识别或作为平台手势位录制为输入；Three.js / 渲染侧的拾取与手势结果永不进入玩法（规则 `bridge-cosmetic-pick-in-gameplay`）。
- 细节、验证与跨平台 CI 见 [architecture/02](02-deterministic-kernel.md)。

---

## 8. 插件与扩展

- **第一方插件**（随启动器/版本分发）：geodata、training-kit、maritime、digital-twin、dis-bridge 等；可提供组件、系统、工具、命令、编辑器面板。
- **第三方插件**（P2 起）：清单 `heph.plugin.json`（名称、版本、引擎版本范围、权限：读/写命令/渲染钩子/网络域/文件域）、代码默认编译为 WASM 组件（wasmtime），通过稳定 ABI 注册组件/系统/命令/工具；数据只经宿主 API。
- **资产 Provider**（生成/搜索/付费处理）：本地可插拔进程/HTTP 适配器；策略与账本由宿主强制。
- **知识扩展**：插件可贡献 `explain` 条目与 `heph://docs/plugins/<id>` 资源，这样 Agent 能像用内置功能一样使用插件。

---

## 9. 失败与恢复

| 故障 | 行为 |
|---|---|
| Studio 崩溃 | 已提交修订在磁盘；未提交的编辑器草稿按命令日志重放；重开项目提示恢复（与 Talos 类似的"未保存内容"体验） |
| Workspace Host 崩溃 | `.heph/history/changes.jsonl` 是权威日志（追加 + 哈希链）；重启时重放到最后完整记录并校验树哈希；临时候选树丢弃 |
| Runtime 崩溃（编辑器内 Play） | 宿主捕获退出码与脱敏崩溃记录；Play 会话标记 `crashed` 并保留最后已提交 tick 的回放 |
| 导出游戏崩溃 | 本地保存脱敏崩溃记录（修订、场景、tick、栈、系统信息）；玩家同意后才可能上传（P2） |
| 模拟分叉 | `replay.verify` 报首个分叉 tick/系统/字段；`play.desync` 在线检测；证据包标记 `determinism.failed` |
| 构建失败 | 修订状态 `failed`，附构建诊断（文件、行、列、规则码、fix?）；不阻塞后续修订（superseded 语义） |
| 磁盘/缓存损坏 | `.heph/cache` 可整体删除自动重建；历史与证据用哈希校验，不可静默修复的条目报告给用户 |

---

## 10. 质量属性 → 机制对照

| 质量属性 | 机制 | 验证 |
|---|---|---|
| 可验证 | 命令信封的 claims、`check.run`、证据包、`project.status` 的 done/unverified | 规格 + EngineBench B2/B3 |
| 确定性 | DF32/Fix32、确定性调度、每系统摘要、CI 矩阵 | determinism 套件 B1 |
| 并发安全 | 租约、`ifRevision`、三方语义合并、不可变修订 | 并发套件 B5 |
| 可移植 | Rust + wgpu + QuickJS-ng（纯 C，WASM 可编）；无平台分支进入 sim-core | 四平台 CI |
| 性能 | 零拷贝渲染读状态、COW 快照、增量构建图、内容寻址缓存 | 基准 |
| 安全 | WASM 插件、脚本沙箱、策略文件、支出账本、内容标记 | 红队用例 |
| 可观测 | 飞行记录仪、`/v1/feel`、`/v1/digests`、`profile.explain` | 工具测试 |
| 可演化 | schemaVersion、迁移工具、能力协商（`/v1/status` 报引擎版本与能力位） | 迁移夹具 |
| 可审计 | 历史哈希链、证据哈希链、可选签名、来源台帐 | 校验工具 |
