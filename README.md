# Hephaestus Engine（赫淮斯托斯引擎）

> **一个为 AI Agent 而生的游戏开发引擎设计。**
> 每一次修改都是一条命令，每一条命令都可验证；引擎不只让 Agent "能调"，还让 Agent 的每次改动**可证明正确**。

- 项目目录：`E:\Project\hephaestus-engine`
- 文档语言：简体中文（工具名、文件名、协议字段、代码标识符保留英文）
- 文档基线日期：2026-12-17
- 状态：**已实现可运行的完整核心引擎（Rust 13 Crate Workspace + WASM + Three.js 网页桥接 + Web Studio + MCP 网关 + CLI + 2D/3D/XR 三套示例）**

---

## 1. 名称由来

希腊神话中，青铜巨人**塔洛斯（Talos）**是工匠之神**赫淮斯托斯（Hephaestus）**锻造的作品。被调研的产品叫 Talos Engine；我们把这个项目命名为 **Hephaestus Engine**——不是要"击败神明"，而是回到锻造本身：**造一个能让 Agent 锻造出好游戏的引擎**。

短名 **Heph**（读 /hef/），贯穿所有标识符：

| 标识 | 含义 |
|---|---|
| `heph` | 命令行可执行文件（运行、校验、构建、回放、基准） |
| `heph-agent` | 面向 AI 助手的 Agent 网关（MCP over stdio） |
| `heph-studio` | 人类使用的编辑器（Heph Studio，Tauri + Web 前端） |
| `heph.project.json` | 项目清单文件 |
| `*.scene.json` | 场景文件（规范 JSON） |
| `*.hephspec.json` | 可执行的验证规格（测试） |
| `@heph/api`、`@heph/gameplay` | TypeScript 行为开发包 |
| `.heph/` | 缓存、历史、证据、回放等派生数据 |

---

## 2. 这个仓库是什么

本仓库是 **Hephaestus Engine 的完整设计文档集**，包含四类材料：

1. **调研证据（research/）**：用 REA 对 `https://talosengine.ai/` 与 `https://docs.talosengine.ai/` 做的分析。包括方法、证据 ID、Talos 的能力全清单、Agent 接口面分析，以及 4 个程序生成的全量附录（144 个工具、47 个组件、173 个类型、363 个脚本 API 条目、392 条规则码、525 条运行时码……）。
2. **产品设计（product/）**：愿景、目标用户、需求（FR/NFR）、对标定位与"比 Talos 更好"的论证、用户剧本。
3. **技术设计（architecture/、agent/、specs/）**：总体架构、确定性内核、渲染、世界生成、脚本、音频/UI、网络、资产、编辑器、构建导出、项目格式；Agent 协议、工具目录、验证栈、知识包、安全治理；Query API、CLI、错误码、JSON Schema。
4. **交付设计（delivery/、adr/、glossary.md）**：路线图与里程碑、工程计划、基准与评测、架构决策记录、术语表。

**这不是什么：**

- 不是 Talos Engine 的复刻或窃取材料。所有 Talos 内容来自公开网站与公开文档的引用、归纳与评价。
- 不是已经可运行的引擎。文档中的工具名、端点、Schema 是**设计规格**，用来说明系统应当如何工作；尚未有实现，也没有跑过任何"我们的"基准。
- 不把 Talos 的营销数字当作已独立验证的事实。凡属官方陈述，文中都会标注。

---

## 3. 调研是怎么做的（一句话版）

用 REA（reverse-engineer-anything）的浏览器场景捕获工具 `capture_browser_scenario` 对 Talos 官网与文档站做了 **5 个批次、70 余个页面**的真实浏览器采集（无障碍树、DOM、网络事务、控制台），再用 Python 从 REA 保存的证据文件中抽取正文；同时抓取了站点 `sitemap.xml`、`llms.txt`、`for-ai` Markdown 包与 0.8.3 文档索引作为结构化事实来源。详细方法与每条证据 ID 见 [docs/research/01-rea-method-and-evidence.md](docs/research/01-rea-method-and-evidence.md)。

| 批次 | REA Evidence（parent） | 覆盖 |
|---|---|---|
| 首页 | `ev_95520a1d…c7136a` | 首页完整捕获（DOM / 无障碍 / 网络 / 脚本） |
| Batch 1 | `ev_e1e37023…b09bd8` | 12 个功能页、AI、Why、Compare、Engine MCP 对比、Licensing、Start、Access、FAQ |
| Batch 2 | `ev_550ff26b…0f5e` | 13 个 Roadmap 页、渲染/云/水/材质/多玩家/Sequencer/城市/世界/交付/对比/确定性/Globe 深潜页 |
| Batch 3 | `ev_3bc25c84…c51c` | 培训、数字孪生、飞行仿真、5 个行业用途、Pilot、Guides、Known Issues、Report、Gallery、Marketplace、Beta Terms |
| Docs | `ev_d1d56d25…f185` | docs.talosengine.ai 0.8 文档（工具、工具集、脚本 API、组件、清单、Query、CLI、类型、for-AI、指南、变更） |

> 局限：Talos 处于邀请制早期测试，未完成账号登录，因此**没有拿到引擎二进制、没有实际运行 Talos**；官网数字（性能、基准、计时）均为官方陈述。官网文档称其页面"由引擎源码生成"，因此文档是可信度最高的公开事实来源，但仍是"官方所述"。

---

## 4. 我们想做一个怎样的引擎

Talos 已经把"Agent 能驱动引擎"这件事做得很完整：144 个 MCP 工具、场景目标驱动的自动试玩、确定性的固定步长、每次写入后的 critic 检查、Activity 流与一键回退。**Hephaestus 不否认这些，而是把它们当作起点，补上它公开承认或明显缺失的下一层：**

| # | 设计主张 | 对应文档 |
|---|---|---|
| 1 | **证明随行（Proof-carrying changes）**：修改不是一个 patch，而是一个带"声明（Claim）"的变更；验证栈逐条解除声明，证据包（Evidence Bundle）挂到修订上，没被解除的声明不能算完成 | [agent/01](docs/agent/01-agent-protocol.md) · [agent/03](docs/agent/03-verification-stack.md) · [ADR-0007](docs/adr/0007-evidence-gated-changes.md) |
| 2 | **跨架构、可复现的确定性**：模拟内核用软件定义的 `DF32` 数学域，与硬件浮点、线程数、编译器优化解耦；CI 在 Windows / Linux / macOS-ARM / WASM 上比对逐 tick 状态摘要 | [architecture/02](docs/architecture/02-deterministic-kernel.md) · [ADR-0002](docs/adr/0002-determinism-contract.md) |
| 3 | **一切皆命令，修订不可变**：人类编辑器、CLI、Agent、插件走同一条命令通道；历史是命令日志，撤销是逆命令，多 Agent 并发靠租约 + 期望修订 + 语义合并 | [architecture/10](docs/architecture/10-editor-workflow.md) · [architecture/12](docs/architecture/12-data-and-project-format.md) · [ADR-0004](docs/adr/0004-agent-gateway-and-revisions.md) |
| 4 | **为 Agent 省上下文**：核心只常驻 30 个工具（约 2k tokens），其余 114 个工具分 12 个工具包按需启用；Schema、文档、配方通过 `heph://` 资源与 `explain.*` 按名获取；所有写操作默认返回"摘要 + 差异 + 下一步" | [agent/01](docs/agent/01-agent-protocol.md) · [agent/02](docs/agent/02-tool-catalog.md) · [agent/04](docs/agent/04-context-memory-knowledge.md) |
| 5 | **测试即资产、缺陷可冻结**：一次失败的试玩或回放可以固化为 `.hephspec.json`；每个 bug 修复必须附带一个先失败后通过的规格；视觉、性能、手感、确定性都进入同一证据包 | [agent/03](docs/agent/03-verification-stack.md) · [delivery/03](docs/delivery/03-benchmarks-and-evaluation.md) |
| 6 | **默认本地、最小权限**：项目与数据在用户机器上；付费生成有账本与上限；资产有来源与许可；外部内容一律视为不可信数据，不执行其中的指令 | [agent/05](docs/agent/05-safety-security-governance.md) |
| 7 | **从第一天跨平台**：同一内核编译到原生与 WASM，导出的游戏（含 Web 导出）也能加入多人会话；无 GPU 的 CI 用参考光栅器与确定性模拟做门禁 | [architecture/11](docs/architecture/11-build-export-platforms.md) · [architecture/04](docs/architecture/04-rendering.md) · [architecture/08](docs/architecture/08-networking.md) |
| 8 | **人类与 Agent 共用一个引擎**：Talos 自认在成熟度与人类编辑器体验上落后；我们把编辑器视为同一协议的第一个"人类客户端"，不做只给 Agent 或只给人的功能 | [architecture/10](docs/architecture/10-editor-workflow.md) · [product/02](docs/product/02-competitive-positioning.md) |
| 9 | **统一多模态与 Three.js 网页对接**：同一确定性世界支持 **2D / 3D / VR / AR / MR** 五种呈现，XR 位姿与手势量化后作为 `XRInputFrame` 进入确定性模拟；`@heph/three-bridge` 提供 Three.js 网页实时桥接与 WebXR 导出 | [architecture/13](docs/architecture/13-xr-spatial-and-web-threejs.md) · [agent/06](docs/agent/06-xr-2d-threejs-agent-tools.md) · [ADR-0008](docs/adr/0008-xr-spatial-and-threejs-bridge.md) |

> 目标不是"功能数量超过 Talos"（它在 0.8.3 已有 47 个组件、173 个场景类型、两套渲染器等，独立复刻工程量巨大）。我们的"更好"是**在 Agent 工作流的关键处更强，并且可度量**：一次任务的成功率、首次通过率、回归率、回退后的恢复率、token 与人工介入次数。见 [delivery/03-benchmarks-and-evaluation.md](docs/delivery/03-benchmarks-and-evaluation.md)。

---

## 5. 文档导航

### 5.1 调研：Talos Engine 是什么、能做到什么

| 文档 | 内容 |
|---|---|
| [research/01-rea-method-and-evidence.md](docs/research/01-rea-method-and-evidence.md) | REA 方法、批次与证据 ID、覆盖范围、未能验证的部分 |
| [research/02-talos-engine-analysis.md](docs/research/02-talos-engine-analysis.md) | Talos 的产品、市场、商业模式、技术架构线索、优势与短板、对我们设计的启示 |
| [research/03-talos-capability-inventory.md](docs/research/03-talos-capability-inventory.md) | **Talos 全部功能清单**（22 个小节：20 个功能域 + 路线图 + 数字汇总，逐项标注：已交付/Beta/实验/预览/计划中/后续） |
| [research/04-talos-agent-surface.md](docs/research/04-talos-agent-surface.md) | Talos 的 Agent 接口面：144 工具、20 工具集、Query API、CLI、知识包与 for-AI 包、规则码体系的分析 |
| [附录 A：144 个 Agent 工具全目录](docs/research/appendix/appendix-a-agent-tools.md) | 默认 42 + 工具集 102，逐条原文说明 |
| [附录 B：Query API 与 CLI 条目](docs/research/appendix/appendix-b-query-api-cli.md) | 28 个端点 + 51 条命令 + 索引页注释 |
| [附录 C：组件 / 类型 / 清单 / 脚本 API](docs/research/appendix/appendix-c-components-types-manifest-script.md) | 47 组件字段、173 类型、72 清单条目、363 脚本 API 条目 |
| [附录 D：规则码与运行时错误码](docs/research/appendix/appendix-d-rule-and-runtime-codes.md) | 392 条规则码、525 条运行时码，按前缀分组 |

### 5.2 产品

| 文档 | 内容 |
|---|---|
| [product/01-vision-prd.md](docs/product/01-vision-prd.md) | 愿景、目标/非目标用户、JTBD、功能需求 FR 与非功能需求 NFR、成功指标、定价与许可取向 |
| [product/02-competitive-positioning.md](docs/product/02-competitive-positioning.md) | 与 Talos（及 Unity/Unreal/Godot 的 Agent 方案）的逐项对比，Talos 的 20 个短板与我们的对应设计 |
| [product/03-personas-and-scenarios.md](docs/product/03-personas-and-scenarios.md) | 5 个用户画像 + 6 个端到端剧本（含"门锁测试"由我们重做一遍的样子） |
| [product/04-multimodal-2d-3d-xr-threejs-scenarios.md](docs/product/04-multimodal-2d-3d-xr-threejs-scenarios.md) | 2D / 3D / VR / AR / MR 与 Three.js 网页对接的 4 个端到端 Agent 剧本、3 个标准示例规格与 Web Viewer 交互设计 |

### 5.3 架构

| 文档 | 内容 |
|---|---|
| [architecture/01-system-overview.md](docs/architecture/01-system-overview.md) | 总体架构、进程与 crate 地图、数据流、部署形态 |
| [architecture/02-deterministic-kernel.md](docs/architecture/02-deterministic-kernel.md) | 时间模型、ECS、数学域、调度器、状态哈希、快照/回滚、跨平台确定性 |
| [architecture/03-simulation-physics-vehicles.md](docs/architecture/03-simulation-physics-vehicles.md) | 刚体、角色控制器、载具、浮力、载具/飞机/船只、导航 |
| [architecture/04-rendering.md](docs/architecture/04-rendering.md) | 渲染器两档策略（S / HD）、材质与着色器语言、管线、性能预算、无头参考光栅器 |
| [architecture/05-world-generation.md](docs/architecture/05-world-generation.md) | 地形算子栈、水文、海洋、植被、道路/地块/聚落、GIS 数据导入、配方与溯源 |
| [architecture/06-gameplay-scripting-animation-ai.md](docs/architecture/06-gameplay-scripting-animation-ai.md) | TypeScript 行为与系统、确定性约束、动画、NPC 与玩法积木 |
| [architecture/07-audio-ui-2d-input.md](docs/architecture/07-audio-ui-2d-input.md) | 音频总线/事件/音乐层、Web 风格 UI 与批评器、2D、输入映射与无障碍 |
| [architecture/08-networking.md](docs/architecture/08-networking.md) | 回滚网络、Relay、房间、校验、导出游戏入网 |
| [architecture/09-asset-pipeline.md](docs/architecture/09-asset-pipeline.md) | 内容寻址存储、导入/烹饪、资产库、生成资产、来源与许可 |
| [architecture/10-editor-workflow.md](docs/architecture/10-editor-workflow.md) | Heph Studio、热重载、分析器/飞行记录仪、Sequencer、多 Agent 协作界面 |
| [architecture/11-build-export-platforms.md](docs/architecture/11-build-export-platforms.md) | 构建、打包、平台矩阵、Web 导出、崩溃报告、版本与迁移 |
| [architecture/12-data-and-project-format.md](docs/architecture/12-data-and-project-format.md) | 项目目录、清单、场景、配方文件、补丁语义、ID 规则、迁移 |
| [architecture/13-xr-spatial-and-web-threejs.md](docs/architecture/13-xr-spatial-and-web-threejs.md) | 2D / 3D / VR / AR / MR 统一空间架构、确定性 `XRInputFrame` 边界、`@heph/three-bridge` 与 `web-three` 导出 |

### 5.4 Agent 层

| 文档 | 内容 |
|---|---|
| [agent/01-agent-protocol.md](docs/agent/01-agent-protocol.md) | MCP 传输、会话、命令信封、修订与证据、并发/租约/冲突、错误模型、上下文预算 |
| [agent/02-tool-catalog.md](docs/agent/02-tool-catalog.md) | 核心 30 工具 + 12 工具包 114 工具的完整目录与约定 |
| [agent/03-verification-stack.md](docs/agent/03-verification-stack.md) | 静态契约、类型检查、Critic、PlayAgent、规格测试、视觉比对、性能预算、确定性门禁、证据包 |
| [agent/04-context-memory-knowledge.md](docs/agent/04-context-memory-knowledge.md) | 知识包生成、`heph://` 资源、`explain.*`、项目记忆、上下文压缩策略 |
| [agent/05-safety-security-governance.md](docs/agent/05-safety-security-governance.md) | 权限范围、脚本沙箱、支出账本、供应链与许可、提示注入防御、审计、遥测 |
| [agent/06-xr-2d-threejs-agent-tools.md](docs/agent/06-xr-2d-threejs-agent-tools.md) | `xr` / `2d` / `web` 扩展工具包、Three.js/XR Query API 与 WebSocket 桥接端点、`heph-agent` MCP 实现契约与必测用例 |

### 5.5 规范、交付与决策

| 文档 | 内容 |
|---|---|
| [specs/01-query-api.md](docs/specs/01-query-api.md) | 运行中引擎的 HTTP Query API v1（29 个端点） |
| [specs/02-cli.md](docs/specs/02-cli.md) | `heph` 与 `heph-agent` 命令面 |
| [specs/03-error-codes.md](docs/specs/03-error-codes.md) | 错误/诊断码命名规则与核心码表 |
| [specs/schemas/](docs/specs/schemas/) | JSON Schema：项目清单、场景、规格、修订、证据、策略 |
| [delivery/01-roadmap-milestones.md](docs/delivery/01-roadmap-milestones.md) | 四阶段路线图、里程碑出口条件、风险 |
| [delivery/02-engineering-plan.md](docs/delivery/02-engineering-plan.md) | 仓库结构、技术选型、测试金字塔、CI/确定性农场、团队与估算 |
| [delivery/03-benchmarks-and-evaluation.md](docs/delivery/03-benchmarks-and-evaluation.md) | 基准套件（EngineBench）、门锁测试、指标定义、与 Talos 的比较方法 |
| [delivery/04-mvp-implementation-blueprint.md](docs/delivery/04-mvp-implementation-blueprint.md) | 首期可编译可运行的 Rust Workspace + Three.js 桥接实施蓝图与门禁 |
| [adr/](docs/adr/README.md) | 8 篇架构决策记录 |
| [glossary.md](docs/glossary.md) | 中英术语表 |

---

## 6. 阅读路线

- **只想快速了解结论**：本 README → [research/02](docs/research/02-talos-engine-analysis.md) 第 7 节 → [product/02](docs/product/02-competitive-positioning.md)。
- **想核对 Talos 到底有什么**：直接看 [research/03](docs/research/03-talos-capability-inventory.md)，需要逐个名字再查附录 A–D。
- **要评审架构**：[architecture/01](docs/architecture/01-system-overview.md) → [architecture/02](docs/architecture/02-deterministic-kernel.md) → [agent/01](docs/agent/01-agent-protocol.md) → [agent/03](docs/agent/03-verification-stack.md) → 对应的 ADR。
- **要开始实现**：[delivery/02](docs/delivery/02-engineering-plan.md) → [delivery/01](docs/delivery/01-roadmap-milestones.md) 的 M0 出口条件 → `specs/schemas/` 与 `examples/kart-demo/`。

---

## 7. 一页速览：Talos Engine 0.8.3 vs Hephaestus 设计

| 维度 | Talos Engine（2026-12-17 公开信息） | Hephaestus（本设计） |
|---|---|---|
| 形态 | Windows 10/11 64 位桌面引擎 + 启动器 + 编辑器；Rust 核心；引擎闭源 | Rust 核心 + wgpu；Tauri 编辑器；Win/Linux/macOS/Web 同一内核；格式与协议开放 |
| 当前版本 / 可用性 | 0.8.3；邀请制早期测试；Beta 期免费商用 | 设计阶段；路线图见 delivery/01 |
| Agent 接入 | 内置 MCP（`argus-agent`），144 工具，42 默认；另文档一键写入各助手 MCP 配置 | `heph-agent` MCP；**30 核心 + 12 包 114**；资源 `heph://`；`explain.*` |
| 修改模型 | 工具直接改项目；`editor or disk` 双路径；每次写入一个修订/撤销步；Activity 流可查看 diff 与回退 | **命令 → 不可变修订 → 证据包**；`dryRun`、`ifRevision`、`clientOpId` 幂等、租约；人类与 Agent 同通道 |
| 完成判定 | Critic 检查 + 自动试玩 + 用户决定 | **Claim 声明 + 证据解除**；策略可要求回归规格、确定性、性能、视觉不退化 |
| 确定性 | 固定步长；同机录制回放；夜间 Win/Linux 指纹；官方承认非跨 CPU、版本锁定 | 软件 `DF32` 数学域 + 整数状态；跨架构矩阵（x64 Win/Linux、ARM64、WASM）；每 tick 每系统摘要；回滚校验 |
| 自动试玩 | 按 Goal 顺序、真实控制器；报告卡死/软锁/错误 | PlayAgent + PlaySense 手感指标 + 覆盖引导 + 时间旅行分叉 + 失败最小化固化为规格 |
| 并发 Agent | 多个助手同时工作、光标与 Agents 列、Activity | 会话 + 实体/文件租约 + 意图广播 + 期望修订 + 语义三方合并 + 沙箱分叉世界 |
| 平台 | Windows 发布级；Linux 测试中；Web 预览（WebGPU，导出游戏不能联机）；Android 实验 | 原生 + WASM 同源；导出游戏/Web 可联机（M0 起 CI 矩阵，移动端后续阶段） |
| 渲染 | 标准 + HD 双渲染器；WGSL；虚拟几何、RT GI、体积云、FFT 海洋等 | S（前向+聚类）与 HD（虚拟几何、GI、云、海洋）分阶段；同一 WGSL 材质模型；无头参考光栅器做 CI |
| 世界生成 | 地形算子栈、水文海洋、植被、城镇配方、GIS 插件、Globe | 同类配方体系 + 算子依赖图增量重建 + 生成物溯源与"手工覆盖显式化" |
| 内容/资产 | 资产库、生成资产（先搜后生成，付费步骤明示）、市场 7290 免费资产、来源记录 | 本地优先资产库、生成即外部 Provider 可插拔、账本+上限+审批令牌、许可门禁、内容寻址 |
| 定价 | Beta 免费无版税；计划：社区版免费、Pro $150/席/月（Agent 不占席）、企业版 | 建议：社区版免费、Pro 按人（Agent 不占席）、开源 SDK/规范；见 product/01 |

---

## 8. 文档约定

- **【观察】** 指来自 Talos 官网/文档原文的事实（附证据 ID 或附录条目）。
- **【推断】** 指从公开材料推导出的判断，可能有误，文中给出依据与反例边界。
- **【设计】** 指 Hephaestus 的设计选择，不是 Talos 的事实。
- **【目标】** 指尚未验证的量化目标，需在 delivery/03 的基准中检验。
- Talos 的数字、日期与版本均以 2026-12-17 的公开页面为准；Talos 可能在之后更新。
- 文档中的 JSON 示例均为说明性示例，字段以 `docs/specs/schemas/` 为准；示例项目 `examples/kart-demo/` 不可运行，仅演示文件形态。
