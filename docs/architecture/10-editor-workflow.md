# 架构 10 · 编辑器与工作流（Heph Studio）

> 所属：`apps/heph-studio`（Tauri v2 + TypeScript 前端 + Rust `wgpu` 视口进程）、`packages/@heph/studio-ui`、`heph-agent` 的 `editor.*` 桥。
> 【观察】Talos 的编辑器以"AI 协作"为卖点（Agents 列、光标跟随、Activity 流、试玩、时间轴、Sequencer、飞行记录仪），但官方也承认编辑器成熟度与人类易用性落后于老牌引擎（[research/02](../research/02-talos-engine-analysis.md) §弱点）。
> 【设计】Heph Studio 不做"另一个专属工具"：它是**同一命令协议的第一个人类客户端**。Agent 能做的事，人类通过界面能做同一种事，产生同一种修订；反之亦然。界面存在的意义是把"命令日志 + 证据 + 验证"变得可看、可审、可点。

---

## 1. 进程与结构

```
┌────────────────────────────── heph-studio (Tauri v2) ──────────────────────────────┐
│  WebView 前端 (TS + @heph/studio-ui)                                                │
│   ├ 场景树 / 检查器 / 资产浏览器 / 内容抽屉 / Activity & Evidence 面板 / Studio AI   │
│   ├ 视口叠加层（gizmo、选择框、网格、灯光、导航、碰撞可视化）                         │
│   ├ 时间轴 / Sequencer / 曲线编辑器 / 着色器与材质编辑 / UI 预览                     │
│   └ 通过 Tauri IPC 或本地 WebSocket 与 daemon 通信（与 heph-agent 相同协议）         │
│  Rust 侧：窗口、文件对话框、系统托盘、快捷键、原生菜单；启动/管理 daemon 子进程        │
└─────────────────────────────────────────────────────────────────────────────────────┘
              │ JSON-RPC 风格本地协议（同 agent 命令信封；见 agent/01）
              ▼
┌──────────────────────────── heph daemon（heph serve，单实例/工作区）────────────────┐
│  workspace（文件、修订、租约、策略） │ sim 运行时（play 会话/多个）│ 渲染进程（wgpu 视口/离屏）│
│  heph-verify（check/test） │ heph-agent（MCP stdio 网关亦可连接同一 daemon）│ 插件宿主     │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

- **Daemon 单一事实来源**：`heph serve` 打开一个工作区（项目目录），持有修订日志（`.heph/history/`）、租约表、运行中的 play 世界。Studio、CLI、MCP 网关都是客户端。Studio 离线打开项目时内嵌启动 daemon。
- **视口**：渲染在 daemon 的渲染进程（独立进程，`wgpu`，Windows 用共享纹理/DXGI、Linux 用 DMA-BUF 或回读、macOS 用 IOSurface；回退路径为离屏 PNG 流）。视口相机、调试叠加、选择高亮属于视图状态，**不进修订、不进哈希**。
- **前端技术**：TypeScript + 轻量响应式视图层（Lit/自研 signals，不绑定重型框架）；UI 本身使用 `@heph/ui` 的玻璃质感设计 token，保证与引擎内 UI 不同的"工具感"（深色主题为默认）。

---

## 2. 一切皆命令：Studio 如何修改项目

- 用户在界面上的每个编辑动作（拖拽实体、改字段、画地形、连 UI、写脚本）都先被翻译为**命令**，经同一协议提交：`{op, args, ifRevision, dryRun?, intent?}`，daemon 返回 `WriteResult {revision, diff, diagnostics, claims?}`；成功则新修订成为当前，界面从修订状态刷新。
- **撤销/重做 = 逆命令**：命令日志是线性的；`undo` 对最近一条可撤销命令执行其逆命令（例如 `entity.add` 的逆是 `entity.remove`，`entity.set` 的逆是恢复旧值）。因为历史是不可变修订，undo 也产生新修订（`revision.kind = "undo"`，带 `inverseOf`），所以**撤销可被撤销**，且与 Agent 的操作按时间统一排序。
- **拖动预览**：拖拽期间在本地做乐观预览（不写修订）；松开时提交一条命令（合并为单条）；若冲突（修订已前进）→ 走三方语义合并或提示（见 [agent/01](../agent/01-agent-protocol.md)）。
- **手工编辑的"编辑即覆盖"**：对生成世界（地形、散布、城镇）的手工改动转为覆盖层命令（[architecture/05](05-world-generation.md) §1），面板显示"派生自配方 `alpine_lake`，含 12 处手工覆盖"以及"重新生成保留覆盖 / 丢弃覆盖"选项。
- **多窗口/多实例**：同一 daemon 可连接多个客户端；Studio 显示当前其他活跃客户端（人类或 Agent）的会话、光标/选区（`editor.state` 读取）与租约占用。

---

## 3. 主要面板与工作流

| 面板 | 内容 | 对应工具/协议 |
|---|---|---|
| **场景树** | 层级、可见性、锁定、标签、搜索、预制体实例标记；多选 | `scene.list/read`、`entity.*` |
| **检查器** | 组件字段编辑（带 Schema 校验、范围、单位、重置、复制值）；行为参数；材质槽；MCP 可见性标注 | `entity.set`、`scene.patch`、`explain.get` |
| **视口** | 导航（轨道/飞行/聚焦）、gizmo（移/转/缩、世界/局部）、吸附、选择、框选、放置工具、地形笔刷、植被笔刷、道路样条工具、测量尺 | 视图状态 + 写入类命令（`terrain.edit`、`road.edit`、`foliage.*`） |
| **资产浏览器** | 缩略图网格、来源/许可徽标（`ai` / `CC-BY` / `local`）、生成入口（报价）、审核队列 | `library.*`、`asset.*` |
| **Activity 流** | 时间序的命令列表（谁：human/agent/plugin；意图；修订号；diff 摘要；证据状态）；可回退到任意修订（生成新修订）；可"从此处 fork 沙箱" | `changes.log`、`revert`、`evidence.get` |
| **Evidence 面板** | 选中修订的证据包：Claim 列表与状态（✅解除 / ❌反证 / ⏳未验证 / ⚠️过期）；点击每条展开证据：截图前后对比、diff、PlaySense 曲线、性能火焰图、回放播放器；可对任意证据"复核/反驳/补充" | `evidence.get`、`check.run` |
| **Play 面板** | 试玩控制（见 §4）；飞行记录仪时间线；观测树；输入叠加 | `play.*`、`profile.*` |
| **时间轴 / Sequencer** | 镜头镜次（shot）、轨道（相机、动画、音频、灯光、触发、字幕、体积）、逐帧/逐 tick 预览；轨道导出到 `*.sequence.json` | `view.render`（预览帧） |
| **UI 编辑器** | 实时预览 TSX 屏幕（可选设计模式：在预览上点选 → 定位到 TSX 源码位置）；主题 token 编辑；设备矩阵预览；`ui.check` 问题列表 | `ui.*` |
| **着色器/材质** | 代码编辑（WGSL 高亮、保存即编译诊断），参数面板，探针球预览，测量读数（GPU 成本、变体数） | `material.*`、`shader.*`、`vfx.*` |
| **世界面板** | 图层栈（算子顺序/参数/耗时/哈希）、配方、生成差异报告、水文/海洋参数、散布规则 | `terrain.*`、`world.*`、`settlement.generate` |
| **插件/设置** | 已装插件（权限清单、启用/禁用、日志）；项目设置；Provider 与审批 | `plugin`、`settings.get/set` |
| **Studio AI（可选）** | 内嵌对话面板：连接用户自带的模型 Provider（本地 Ollama/llama.cpp 或远程 API，密钥存 OS keychain），或直接显示"外部 Agent 已连接"（如 Claude/GPT 通过 MCP 接入时的会话状态）。**Studio 不内置模型**，只提供 UI 与工具桥（BYO） | `editor.*` 桥（Agent 驱动 Studio 时） |

---

## 4. 试玩（Play-in-Editor）与确定性调试

- **启动**：`play.start` 在 daemon 内创建会话世界（从当前修订的场景加载），模式：`stopped → playing → paused`。
- **时间控制**：实时（锁定到显示器刷新或 60/120 fps，步数按固定 dt 累积）；慢速（0.5×/0.25×/0.1×）；单步（`play.step {ticks: 1}` 或按 tick 数）；快进（尽量快，渲染可跳过）；`simulate`（无渲染、尽可能快地跑 N tick——用于测试与批处理）。
- **可控性**：`play.step {ticks, inputs?, until?}`；`play.input` 注入动作/设备输入/光标/触摸；`play.query` 读取状态（实体、组件字段、表达式、观测表）；`play.capture` 截图（含叠加层选项）。所有注入输入进入回放，因此"我手动试玩发现的问题"可精确重放。
- **确定性步进**：在暂停态修改某字段（通过 `entity.set` 对**会话世界**的覆写，记为 debug patch，不写项目修订）→ 单步 → 观察。Debug patch 列入会话的 `sessionDebugPatches`，回放记录它以便复现"带调试覆写的运行"。
- **Eject 相机（自由相机）**：试玩时人类可脱离玩家相机自由观察；`play.capture {camera:"free"}` 同样可用；自由相机不改变模拟。
- **热重载**：脚本保存 → 编译/lint/类型检查通过 → 会话世界内替换模块（保留 `ctx.state` 中仍存在的键；`hot` 钩子迁移）；资产重新导入 → 产物更新 → 会话内实体自动指向新产物；场景文件改动（外部 Agent 写入）→ 会话提示"场景已更新：重载 / 保持当前 / 合并（保持当前世界并应用非冲突字段）"。
- **试玩中的隔离**：默认 `play.start {isolation: "sandbox"}` 创建的会话世界与项目修订解耦：试玩中的临时生成/销毁不进项目历史，除非用户选择"保存为场景/预制体/规格"。Agent 的写入只有在非试玩修订上才影响文件（见 [agent/01](../agent/01-agent-protocol.md)）。
- **退出**：`play.stop {keep?: "none" | "spec" | "replay"}`——可把本次试玩固化为回放或规格草稿。

---

## 5. 飞行记录仪与性能分析

- **飞行记录仪（Flight Recorder）**：一个环形缓冲（默认最近 30 s / 可按会话配置全量），逐 tick 记录：输入帧、事件、脚本日志、实体生成/销毁、组件写入轨迹（可配）、每系统耗时、digest、内存/对象计数、渲染 pass 耗时（最近帧）。**导出**为 `.hephrec`（与 `.hreplay` 互补：recorder 是诊断富数据，replay 是可重放的最小输入）。
- **时间线 UI**：按系统/实体/脚本分色显示耗时；点击 tick → 观测树快照（`play.query`）、"跳转到该 tick 重放"（时间旅行：从快照恢复或重放到该 tick，进入分叉调试）。
- **归因**：`profile.blame`、`profile.explain` 在 Studio 中以火焰图 + 建议列表呈现；`profile.diff` 对比两次捕获（回归高亮）。
- **隐私**：recorder 导出前自动剥离绝对路径、用户名、密钥样式字符串（见 [agent/05](../agent/05-safety-security-governance.md)）。

---

## 6. Sequencer（过场与镜头时序）

- 文件 `*.sequence.json`：以 tick 为时基的轨道：
  - `camera`（镜次 shot：相机位置/朝向、FOV、缓动、切换、目标绑定、手持噪声）；
  - `animator`（实体动画状态/参数关键帧）、`audio`（事件/音乐快照）、`light`/`environment`（关键帧）、`vfx`、`subtitle`、`ui`（显示屏幕）、`signal`（触发行为事件）、`wait`（等待条件）、`timeScale`。
- **播放**：`SequencePlayer` 系统在 sim tick 推进时间与信号（确定性）；镜头的具体插值在视图层求值（cosmetic）；跳过/加速语义明确。
- **编辑**：Studio 时间轴支持关键帧增删拖动、吸附到事件、预览（`view.render` 逐帧出图或实时视口）；Agent 以 `entity.set`/`scene.patch` 写序列文件并可用 `view.render {atTick}` 验证某一镜次画面。

---

## 7. `editor.*` 工具桥（9 个工具 + `editor.*` 的约定）

用途：让 Agent **像人一样操作 Studio 界面**——用于验证 UI 流程（点击真实按钮）、引导人类、或在自动化测试中驱动编辑器（故事 E 场景）。

| 工具 | 作用 |
|---|---|
| `editor.start` | 启动/连接 Studio（可无头：`headless: true` 时用虚拟窗口 + refraster 视口），返回会话与初始状态 |
| `editor.state` | 读取 Studio 当前视图状态：活动面板、选中实体/资产、相机、修订、打开的对话框、可用控件列表（id、角色、标签、边界框、启用状态） |
| `editor.controls` | 列出可交互控件（按面板/角色/标签过滤）；为 `click/key/type/set` 提供目标 id |
| `editor.click` | 点击控件（按 id、角色名或坐标） |
| `editor.hover` | 悬停（触发 tooltip/高亮） |
| `editor.key` | 按键/快捷键（`"ctrl+z"`、`"f"` 聚焦等） |
| `editor.type` | 在输入框输入文本（按字符流，支持 IME 提交） |
| `editor.set` | 设置控件值（下拉、滑块、复选、颜色） |
| `editor.capture` | 截取 Studio 窗口（指定面板/区域），返回 PNG + 控件高亮叠加（可选） |

- **约定**：`editor.*` 是**视图层**操作，不直接改写项目；它们触发的界面动作仍走命令协议（产生正常修订与证据）。每次操作返回 `{ok, stateHash, changed: [修订号], screenshot?}`。
- **选择器**：控件有稳定 `data-heph-id`（如 `inspector.entity.transform.pos.x`、`activity.entry.42.revert`），来自前端组件定义而非运行时生成，保证 Agent 脚本稳定。
- **无头模式**：`editor.start {headless: true}` 在 CI 中运行（refraster 视口 + 虚拟控件边界），使"编辑器 UI 流程"可进规格测试（`*.hephspec` 的 `editor` 动作）。
- **与 `ui.*` 的区别**：`ui.*` 针对**游戏内 UI**（Heph UI，运行在 play 会话中）；`editor.*` 针对 **Studio 自身的界面**。

---

## 8. 测试与验收

- 命令—界面一致性：每个 `entity.*`/`scene.*` 写操作在 Studio 中都有对应交互路径（e2e 测试用 `editor.*` 驱动，同一命令结果断言一致）。
- 撤销/重做性质测试：随机命令序列 → 撤销全部 → 状态哈希等于初始状态。
- 视口：离屏回读与渲染器自身 `view.render` 逐像素一致（同后端时）。
- 无头 Studio 在无 GPU CI 运行 `editor.*` 冒烟套件 ≤ 60 s。
- 崩溃恢复：Studio 崩溃后重启自动重连 daemon 并恢复到最近修订，未提交的对话框输入丢失不产生半写入修订（命令是原子的）。
