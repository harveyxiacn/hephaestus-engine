# ADR-0006 · Heph Studio = Tauri + TS 前端 + 同协议客户端

- **状态**：已接受（设计基准）
- **日期**：2026-12-17
- **相关**：[architecture/10](../architecture/10-editor-workflow.md)、[agent/01](../agent/01-agent-protocol.md)、[product/02](../product/02-competitive-positioning.md)

## 背景

- 【观察】Talos 的编辑器与 AI 协作是卖点（Agents 列、光标、Activity、试玩、时间轴），但官方也承认编辑器成熟度与人类易用性不如老牌引擎。其编辑器与磁盘是两条写路径。
- 我们需要一个人类能用的编辑器（否则"给 Agent 用的引擎"只是无头工具，团队无法审阅与接手），但团队规模不允许自研原生 UI 框架（像 Unreal Slate / Unity UI Toolkit 那样的投入）。
- 编辑器如果走独立的数据模型与写路径，就会重演双真相问题（ADR-0004），并让"Agent 能做的，人类编辑器不一定能做"。

## 决策

1. **Heph Studio 是协议客户端**：`apps/heph-studio` 用 **Tauri v2**（Rust 壳：窗口、文件对话框、系统托盘、原生菜单、快捷键、管理 daemon 子进程）+ **TypeScript 前端**（`@heph/studio-ui`，轻量 signals 视图层，不绑重型框架）。它通过本地协议（与 `heph-agent` 等价的 JSON-RPC 风格命令信封）连接 daemon（`heph serve`）。
2. **编辑器 UI 动作 = 命令**：拖拽、字段编辑、笔刷、连线、写脚本全部翻译为与 MCP 工具相同的命令提交；成功产生不可变修订（[ADR-0004](0004-agent-gateway-and-revisions.md)）；撤销/重做 = 逆命令；乐观预览只存在于交互过程中，松开鼠标提交一条合并命令。
3. **视口不由 WebView 渲染**：3D/2D 视口由 daemon 的渲染进程（`wgpu`）渲染，把纹理共享给 Studio 窗口（Windows 共享纹理/DXGI、Linux DMA-BUF 或回读、macOS IOSurface），或回落到离屏 PNG 流；视口叠加层（gizmo、选择框、网格）由前端绘制在 WebView 层或由渲染进程绘制。视口相机/高亮/叠加是视图状态，不进修订、不进哈希。
4. **无头模式**：`editor.start {headless: true}` 用虚拟窗口 + refraster 视口运行同一前端逻辑（控件树/边界由前端组件定义汇报），使 Studio 的 UI 流程可进 CI 规格测试（`editor.*` 工具桥）。
5. **稳定控件 id**：每个可交互控件有来自组件定义的 `data-heph-id`（如 `inspector.entity.transform.pos.x`、`activity.entry.42.revert`），供 `editor.click/key/type/set` 定位；不依赖运行时生成的 id。
6. **Studio AI 仅 BYO**：内置对话面板可连接用户自带的模型（本地或远程，密钥存 OS keychain 引用），或只显示"外部 Agent 已连接"的状态；**Studio 不内置模型、不代付模型费用**。
7. **Activity 与 Evidence 是首屏公民**：修订日志与证据包以人类可读（diff 事实、截图前后对比、手感曲线、性能火焰图、Claim 状态）呈现，并提供 `revert`、`fork 沙箱`、审批（`manual.approval`）入口。

## 后果

**正面**
- 人类与 Agent 共用同一命令/修订/证据体系：Agent 写的可以被人类在 Studio 里看到、审阅、回退；人类做的对 Agent 同样可见（同一日志与租约/会话）。
- 前端用 Web 技术：迭代快、跨平台、`@heph/studio-ui` 可复用设计 token；Rust 壳成熟（Tauri v2）体积小。
- 渲染与视口统一走 `heph-render`，编辑器看到的就是游戏运行时看到的（同 S 档管线、同 refraster 回退）。
- `editor.*` 工具让 Agent 能验证"人点按钮"的流程（e2e）。

**负面 / 代价**
- WebView 差异（Windows WebView2 / macOS WKWebView / Linux WebKitGTK）→ 前端需在三个引擎上测试；Linux WebKitGTK 的兼容性风险较高（作为已知限制，Studio 的 Linux 支持在 P2+）。
- 纹理共享的跨平台实现复杂 → 回读（PNG 流）作为始终可用的兜底（延迟略高）。
- Tauri IPC + 本地 WebSocket 两层通信需要清晰的边界（前端只与 daemon 协议对话，Rust 壳只做系统集成与窗口）。
- 重型 3D 视口工具（大量 gizmo、海量对象）在 WebView 叠加层上的性能有限 → 必要时把更多叠加画到渲染进程。
- 相比原生编辑器（Qt/egui/Slate）在原生观感与极端性能上仍有差距；我们以"协议一致性 + 证据可见性"作为差异化而非 UI 细腻度。

## 备选方案

| 方案 | 为何不选 |
|---|---|
| 原生 UI（egui/iced/Slate/Qt） | 3D 编辑器 UI 复杂度极高；团队规模不支持；迭代慢；Web 技术对表单/时间轴/面板类 UI 更高效 |
| 纯 Web 应用（浏览器打开，无桌面壳） | 本地文件系统/进程/快捷键/文件对话框/系统托盘等集成受限；分发体验差；但可作为"远程 Studio"后续变体 |
| Electron | 体积与内存开销大（自带 Chromium + Node）；与 Rust 核心的进程边界重复；Tauri 更贴合已有 Rust daemon |
| 不自研编辑器，只做命令行 + 第三方编辑器插件 | 无法兑现"人类可审阅/可接手"；资产/场景/时间轴/UI 预览类工作必须有 GUI；`editor.*` 桥也无从谈起 |
| WebView 内用 WebGL/Three.js 渲染视口 | 与 `wgpu` 渲染器是两套代码，画面不一致（"编辑器好看、导出变样"）；大场景性能与特性受限 |

## 备注

- 面板清单、试玩（Play-in-Editor）、飞行记录仪、Sequencer 见 [architecture/10](../architecture/10-editor-workflow.md) §3–6。
- 若 Linux WebKitGTK 兼容性问题无法在 P2 解决，Studio 的 Linux 版本降级为"社区构建/实验"，不影响 `heph` CLI 与 `heph-agent`（它们不依赖 Studio）。
