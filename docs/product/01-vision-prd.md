# 产品愿景与需求文档（PRD）

> 状态：草案 v0.3 · 2026-12-17 · 仅设计，未实现
> 关联：[product/02 竞争定位](02-competitive-positioning.md) · [product/03 画像与剧本](03-personas-and-scenarios.md) · [product/04 多模态与 Three.js 剧本](04-multimodal-2d-3d-xr-threejs-scenarios.md) · [research/02 Talos 分析](../research/02-talos-engine-analysis.md)
> v0.2 变更：合入 2D / 3D / VR / AR / MR 呈现愿景（§1.2）、Web 3D / Three.js 开发者画像（§2.1）、FR-N1～FR-N10「XR 与 Web/Three.js 嵌入」（§5.14）与 XR NFR（§6.1）；决策依据 [ADR-0008](../adr/0008-xr-spatial-and-threejs-bridge.md)（已接受）、[architecture/13](../architecture/13-xr-spatial-and-web-threejs.md)、[agent/06](../agent/06-xr-2d-threejs-agent-tools.md)。
> **v0.3 变更（战略升级）**：① 愿景升级为 **“上至 3A 高质量游戏，下至普通 2D / Web / XR 游戏”** 全覆盖，正式移除“不做 3A”非目标，引入 **Tier 0（2D/Web/Three.js）→ Tier 1（原生 wgpu S 档）→ Tier 2（原生 3A HD 档）** 三层渲染演进（§1.3、FR-E3/E9～E16）；② 引入 AI 原生资产锻造子系统 **Heph Forge（`heph-forge`）**（§1.4、§5.15 FR-O1～O12、§6.2）。决策依据 [ADR-0009](../adr/0009-heph-forge-and-aaa-tier.md)（已接受）、[architecture/04](../architecture/04-rendering.md)、[architecture/14](../architecture/14-heph-forge-rust-ai-dcc.md)。

---

## 1. 愿景

> **让一句自然语言的意图，变成一款经过证明、可以发行、也能被人继续打磨的游戏。**

- **使命**：构建一个 **Agent 原生**的游戏引擎——引擎的每一种能力都是可发现、可调用、可验证、可回滚的命令；Agent 的每一次修改都带着"我改了什么、为什么、怎么证明它是对的"。
- **一句话定位**：*The agent-first game engine with proof-carrying changes.*（给 AI Agent 使用的、每次修改都可证明的游戏开发引擎。）
- **覆盖范围**：**上至 3A 高质量游戏，下至普通 2D / Web / XR 游戏**——同一个确定性世界、同一套项目数据，通过三层渲染（Tier 0/1/2）与导出目标切换画质与平台；由 AI 原生资产锻造子系统 Heph Forge 供给从小游戏到 3A 的游戏就绪资产。
- **对标的现实**：Talos Engine 已经证明了这个品类可行，并把"工具广度、自动试玩、确定性、文档密度"立了很高的门槛。Hephaestus 不做"功能表更长"的模仿者，而是在 **验证闭环、跨架构确定性、多 Agent 并发、开放格式与跨平台一致** 四处做得更强，并用公开的基准证明。

### 1.1 产品原则（决策准绳）

1. **先可验证，再可生成**：一个功能若没有确定性的检查方式，就不给 Agent 暴露写入口（或明确标记为 `manual-review`）。
2. **一个写入通道**：编辑器、CLI、MCP、插件都发命令；不存在绕过历史/校验的旁路（对应 Talos 的 `editor or disk` 双路径问题）。
3. **文本优先、规范 JSON**：项目是文本，diff 可读，可合并，可被任何工具解析；二进制只在缓存与资产里。
4. **测量先于图像**：能用数字回答的不返回图片；图像必须是带尺寸上限与明确用途的制品。
5. **最小权限、默认本地**：没有同意就不联网；付费步骤先报价并有账本；外部内容永远是数据，不是指令。
6. **默认确定性**：模拟内核默认严格确定性；只有被显式归入 `cosmetic` 类的系统才可使用硬件浮点。
7. **人类不被降级为二等公民**：编辑器是同一协议的第一个人类客户端；不做"只有 Agent 能用"的功能。
8. **文档即产物**：工具说明、Schema、规则、错误码、配方由同一注册表生成，CI 检查一致性。
9. **一个确定性世界，多种呈现**：2D、3D、VR、AR、MR 只是同一个 `sim-core` 世界的不同呈现与输入设备；XR 设备数据在进入模拟前被量化为可录制的输入（`XRInputFrame`），渲染客户端（wgpu、Three.js）永远只读。
10. **画质分层、数据不分叉**：Tier 0/1/2 共享同一场景、材质与资产源；降档只损失效果，不损失玩法与数据；任何高层特性只有在具备降档路径与基准证据后才可对外宣称。
11. **配方是资产的源**：程序化与 AI 生成的资产以文本配方（`*.forge.json`）为源、网格为可重算缓存；配方可 diff、可合并、字节可复现。

### 1.2 呈现形态愿景：2D / 3D / VR / AR / MR 与 Web

> **一句话**：一个确定性世界，五种呈现（2D / 3D / VR / AR / MR），两类渲染客户端（wgpu 原生渲染器与 Three.js 网页渲染器）。（[architecture/13](../architecture/13-xr-spatial-and-web-threejs.md) §0）

| 呈现 | 用户看到的 | 关键承诺 | 首次可用 |
|---|---|---|---|
| **3D** | 桌面窗口 / 浏览器（WebGPU）中的 3D 游戏与仿真 | 主线场景；Tier 1 渲染 + 无头 refraster 验证；Tier 2（3A 档）P3 起 | P1（Tier 1）/ P3（Tier 2） |
| **2D** | 精灵、瓦片地图、像素完美相机、2D 光照与平面物理 | 与 3D 同一项目结构、脚本、验证栈；`2d` 工具包 | P2 |
| **VR** | 头显内 6DoF 头/手柄/手部交互 | **没有头显也能开发与验证**：合成设备 + 桌面 XR 模拟模式 + `xr` 工具包；舒适度有规则与证据 | P2（WebXR）/ P3（OpenXR 原生） |
| **AR** | 手机/头显上把内容放到真实平面与锚点 | 现实世界查询走"神谕输入"，录制后可在 CI 中无设备回放 | P2/P3 |
| **MR** | 透视（passthrough）+ 平面/场景网格 + 持久锚点 | 透视与遮挡属 cosmetic；平面碰撞与锚点属 sim，可回放 | P3 |
| **Web / Three.js** | 已有 Three.js 应用中嵌入 Hephaestus 世界；可分享的网页；Agent 给出的只读观察链接 | `@heph/three-bridge` 只读同步 + `web-threejs` 导出 + `apps/web-studio` | P1（实时桥）/ P2（嵌入与导出） |

边界（详见 §2.2 非目标）：不自研 XR 运行时/合成器；Three.js 不是权威模拟、不替代 Studio 的 wgpu 视口；浏览器 XR 在 P2 走 Three.js（`renderer.xr` + `VRButton`/`ARButton`），wgpu + WebGPU 的 WebXR 路径待绑定稳定后另立 ADR。

### 1.3 画质与规模愿景：上至 3A，下至 2D / Web / XR

> **一句话**：一个项目，三层画质；从浏览器里的 2D 小游戏，到中高端独显上的 3A 级开放世界，都是同一个引擎、同一套验证闭环。（[architecture/04](../architecture/04-rendering.md) §1）

| 层 | `render.tier` | 面向 | 代表能力 | 首次可用 |
|---|---|---|---|---|
| **Tier 0 · Lite** | `lite` | 2D / Web（Three.js、WebGL2、低端 WebGPU）/ 移动级 XR / 低端核显 | 2D 通道、Three.js 客户端、烘焙光照、Impostor、精灵烘焙 | P1（完整于 P2） |
| **Tier 1 · S** | `S` | 原生 wgpu 标准档；核显到中端独显；WebGPU | PBR 聚类前向、CSM 阴影、IBL、后处理、LOD | P0/P1 |
| **Tier 2 · HD（3A）** | `HD` | 原生中高端独显 | Meshlet 虚拟几何、实时 GI、VSM、大世界流式与 HLOD、虚拟纹理、TAA/TSR、体积云雾、FFT 海洋、GPU 骨骼动画、布料、破坏、Sequencer | P3（T2a）/ P3–P4（T2b） |

- **宣称需证据**：3A 是正式产品目标；但每个 Tier 2 特性只有在具备能力探测、Tier 1 回退、两档差异报告与公开基准后才对外宣称（ADR-0007 / ADR-0009）。
- **阶段约束不是方向限制**：P0–P2 集中交付 Tier 0/1 与验证闭环，同时以 Heph Forge 为 Tier 2 准备资产数据（Meshlet/HLOD/碰撞/烘焙）；Tier 2 自 P3 分批交付。
- **渲染永远是 cosmetic**：更高画质不改变确定性契约；影响玩法的破坏块、布料碰撞等仍在 sim 域求值。

### 1.4 AI 原生资产锻造：Heph Forge

> **一句话**：用 Rust 写的、面向 AI Agent 的开源建模与资产锻造工具——输入文本配方，输出带 UV、LOD、Meshlet、碰撞体与 PBR 贴图的游戏就绪资产；字节可复现、可 diff、可并发、带测量。（[architecture/14](../architecture/14-heph-forge-rust-ai-dcc.md)）

- **定位**：不是“Rust 重写 Blender”，而是无头、批量、确定性的资产锻造厂；程序化建筑/道具/岩石/载具/破坏碎块与外部资产的批量“游戏化”是主场景。
- **与 Blender 的分工**：雕刻、重拓扑、绑定、关键帧动画、路径追踪仍由 Blender 等 DCC 完成，经 glTF 2.0 / OpenUSD 以“密封源资产”进入 Forge 配方，再由 Forge 完成 LOD/Meshlet/碰撞/烘焙。
- **形态**：引擎内建导入器与 Provider、`forge` CLI、独立 MCP 服务器（`forge.*` 工具包）、Forge Web（浏览器预览）与 Forge Studio（桌面）；Apache-2.0 OR MIT 开源，可独立于引擎使用。

---

## 2. 目标用户与非目标

### 2.1 目标用户

| 优先级 | 用户 | 描述 | 核心诉求 |
|---|---|---|---|
| P0 | **AI 编程助手用户 / 独立开发者** | 已用 Claude Code、Codex、Cursor 等；能做网页但做不了 3D 游戏 | "描述出游戏，助手能自己建、自己玩、自己修；我能看懂并回退" |
| P0 | **小型工作室的技术负责人** | 2–20 人；被传统引擎的导入管线、蓝图/代码割裂、插件维护拖慢 | "Agent 写的代码要能进 CI、能回归、能多人并行修改不冲突" |
| P1 | **仿真与培训内容团队** | 应急、驾驶、海事、工业培训；需要可复现、可审计 | "确定性回放、逐秒指纹、事件/评分卡、离线可部署" |
| P1 | **Agent 平台/工具厂商** | 提供编码 Agent 或垂直 Agent 的团队 | "稳定、标准（MCP）、可测、可嵌入的引擎后端" |
| P1 | **Web 3D / Three.js 开发者** | 已在用 Three.js / R3F 做产品页、可视化、数字孪生或网页游戏的前端工程师与创意开发者；有成熟的渲染与美术管线，但缺少"可回放、可验证、可联机"的玩法/仿真内核 | "不换掉我的 Three.js 前端，把确定性内核接进来；Agent 改的场景能实时推到我的页面；一键出 WebXR" |
| P1 | **XR 内容团队（VR/AR/MR 培训、展陈、小型游戏）** | 常常没有足够头显做 CI；被设备碎片化与晕动症返工拖慢 | "没有头显也能写、能测、能回放；舒适度有数字；同一项目覆盖 Web 与原生头显" |
| P2 | **教育者与学生** | 教学场景需要零安装、低门槛、可分享 | "浏览器里能跑、能导出、能协作" |
| P1 | **技术美术 / 程序化内容团队** | 负责资产管线、模块化套件与程序化生成的 TA；被 Blender 脚本维护、版本漂移、不可复现的导出拖慢 | "配方进 Git、产物可复现、批量生成 LOD/碰撞/Meshlet，Agent 也能安全地改" |
| P2（P3 起升 P1） | **中大型工作室 / 3A 方向团队** | 做高画质原生游戏的图形、技术美术与工具团队 | "虚拟几何、实时 GI、大世界流式不与可验证、多 Agent 协作互斥；开放格式、不被锁定" |

> Web 3D / Three.js 开发者的端到端剧本见 [product/04](04-multimodal-2d-3d-xr-threejs-scenarios.md) §1.4（剧本 S4），XR 剧本见 §1.3（S3）；接入步骤见 [guides/quickstart](../guides/quickstart-ai-agent-and-threejs.md)。

### 2.2 明确非目标（至少在第一、二阶段）

- ~~不做照片级 3A 大作画质对标~~ —— **v0.3 已移除**：3A（Tier 2）是正式目标（§1.3、ADR-0009）。保留的阶段约束：P0–P2 不交付、不宣称 Tier 2 特性；任何阶段都不在缺少降档路径与基准证据时对外宣称画质特性。
- 不把 Heph Forge 做成通用 DCC：不做数字雕刻、手工重拓扑、骨骼绑定与权重绘制、关键帧动画编辑、NURBS/B-rep CAD、离线路径追踪；不读写 `.blend`；不自研完整 OpenUSD 组合引擎（这些经 Blender / OpenUSD / glTF 桥接，见 [architecture/14](../architecture/14-heph-forge-rust-ai-dcc.md) §6）。
- 不做主机平台、手机原生发布（路线图后段探索）。
- 不内置大模型、不绑定模型供应商（"bring your own assistant"；编辑器内 AI 框可选接任意 Provider 或本地助手）。
- 不做 UGC 平台 / 应用商店运营。
- 不做通用 2D 像素画/视觉小说创作工具（2D 玩法通过 `2d` 工具包完整支持，但首要场景是 3D 与 2.5D 玩法原型到中小型游戏/仿真）。
- 不自研 XR 运行时、合成器、重投影或 SLAM；不承诺原始相机画面进入玩法；不承诺 visionOS 原生（仅经 Safari WebXR 尽力支持）。
- 不让 Three.js 或任何 JS 物理库成为权威模拟；不自动把自定义 WGSL 翻译为 GLSL（近似项在导出报告中显式列出）；不把 Three.js 作为 Studio 主视口。
- 不做像素流（云端渲染 + 视频推流）形态的 Web/XR 分发。
- 不做实时在线服务（账号、匹配、云存档）在第一阶段。

---

## 3. 用户任务（JTBD）

| # | 当…… | 我想…… | 这样…… |
|---|---|---|---|
| J1 | 我有一个游戏点子，但不会/不想写引擎代码 | 用自然语言让助手做出可玩的第一版 | 几分钟内能在窗口里玩到 |
| J2 | 游戏"能跑但不对"（门该锁着却开了 / 跳起来发飘 / 卡在墙角） | 让助手复现、修好、并证明没把别的地方改坏 | 我不需要读代码也能信任结果 |
| J3 | 我同时让 2–3 个 Agent 做不同功能 | 它们不互相覆盖，冲突能看见、能合并 | 我像 Tech Lead 一样审阅与合并 |
| J4 | 一个 bug 上周修过，这周又回来了 | 引擎自动重跑当时的"冻结"场景并拦住 | 回归不再靠记忆 |
| J5 | 性能不达标（帧率、卡顿、内存） | 知道是谁花的、为什么、能省多少、改完有没有变好 | 有数字、有回归测试 |
| J6 | 我做了个培训/仿真场景 | 每次运行可复现，能回放、倒回、打分、审计 | 结果可被第三方验证 |
| J7 | 我的项目需要长期维护/换引擎 | 数据和格式是开放的、可读的 | 不被单一厂商锁定 |
| J8 | 我已有一个 Three.js 网站/应用 | 把 Hephaestus 的确定性世界嵌进来，Agent 改场景时页面实时更新 | 不重写前端，也能获得回放、证据与联机 |
| J9 | 我在做 VR/AR/MR 内容，但团队头显不够、CI 里没有设备 | 用合成设备与脚本化位姿驱动 XR 玩法测试，并量化舒适度 | XR 改动和普通改动一样"带证据交付" |
| J10 | 我想把同一个项目分别发到桌面、浏览器和头显 | 由 `presentation` 配置与导出目标切换呈现，而不是分叉代码 | 一套内容、多端一致 |
| J11 | 我需要大量风格统一的建筑、道具、岩石，却没有美术人力 | 让 Agent 用 Heph Forge 写配方、批量生成变体，并自带 LOD/碰撞/贴图 | 资产直接可用、可追溯、改参数就能重生成 |
| J12 | 我的游戏从网页原型做大到原生高画质版本 | 在同一项目里从 Tier 0/1 升到 Tier 2，并知道哪些资产缺 Meshlet/HLOD | 不重写、不换引擎，画质升级带差异报告 |

---

## 4. 范围与阶段（产品视角）

| 阶段 | 主题 | 用户得到什么 |
|---|---|---|
| **P0 — 可证明的内核**（0–3 月） | 协议 + 内核 + 无头 | `heph` 能建项目、校验、无头运行、确定性回放；MCP 核心工具可用；编辑器尚未成形 |
| **P1 — 垂直切片**（3–9 月） | 能玩、能看、能修 | Tier 1（S 档）3D 渲染与 Tier 0 网页路径、地形基础、角色控制器、TS 行为、热重载、`check.run`（静态 + PlayAgent）、Web 预览；`XRInputFrame` + 合成设备 + 桌面 XR 模拟；`@heph/three-bridge` 实时只读桥与 `apps/web-studio` 观察页；**Heph Forge F1 内核**（配方 IR、CSG/SDF、半边编辑、UV、LOD、凸包、glb、`forge` CLI + MCP 核心） |
| **P2 — Agent 原生 Beta**（9–18 月） | 完整闭环 + 多 Agent + 导出 | 证据门禁、15 工具包（含 `xr`/`2d`/`web`）+ `forge` 包、世界生成、UI/音频、载具、Win/Linux/Web 导出、基准公开；2D 完整工具面（Tier 0 完整）；WebXR VR（经 Three.js）、`web-threejs` 导出与 WASM 嵌入；**Forge F2**（建筑/道具/岩石生成器、材质图与烘焙、凸分解、USDA、Forge Web/Studio） |
| **P3 — 规模与 3A（Tier 2）**（18–30 月） | 更好看、能联机、能做大 | **Tier 2 T2a**（Meshlet 虚拟几何、探针 GI、VSM、大世界流式与 HLOD、虚拟纹理、TAA/TSR、体积云、FFT 海洋、GPU 骨骼动画、Sequencer 实时）、**Forge F3**（Meshlet DAG、HLOD、破坏碎块、载具生成、USD 旁路、Blender 插件）、回滚多人 + 导出游戏入网、GD 数据导入、培训插件；OpenXR 原生（PCVR）、MR 透视与持久锚点、WebXR AR 完整 |
| **P4 — 生态**（30 月+） | 插件与资产市场、在线服务、移动端探索 | **Tier 2 T2b**（硬件光追增强、布料、破坏、Sequencer 离线）、Forge F4（第三方算子插件、共享配方库）、第三方插件、共享资产库、匹配/专用服务器（视情况） |

> 详细里程碑与出口条件见 [delivery/01](../delivery/01-roadmap-milestones.md)。

---

## 5. 功能需求（FR）

> 优先级：P0 = 首版必须具备；P1 = Beta 必须具备；P2 = 后续。**验收**列指向验证手段（[agent/03](../agent/03-verification-stack.md)）：规则/ Critic / PlayAgent / 规格测试 / 证据包等。

### 5.1 A. 项目、格式与工具链

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-A1 | 项目 = 文件夹（`heph.project.json` + `*.scene.json` + 行为 + 资产 + 规格），规范 JSON 可回写、字节稳定 | P0 | 规则 + 格式化测试 |
| FR-A2 | 不可变修订与命令历史：每次写入生成 `revision` 与 `change`（含父修订、操作者、意图、声明） | P0 | 规格测试（撤销/重做/重放） |
| FR-A3 | 场景的 RFC 6902 JSON Patch 原子写入（全有或全无；非法即拒并给指针） | P0 | 规则 + 规格测试 |
| FR-A4 | 内容寻址的 `.heph/` 缓存（构建、烘焙、缩略图、回放、证据）可丢弃重建 | P0 | 清理后重建一致性测试 |
| FR-A5 | 项目迁移 `heph migrate`（报告/应用/撤销）与引擎版本范围约束 | P1 | 夹具项目迁移测试 |
| FR-A6 | 项目清单版本化（`schemaVersion`）与向后兼容策略 | P0 | 规则 |
| FR-A7 | `heph` CLI：新建、校验、运行（有头/无头）、check、test、replay、cook、build、bench、profile、schema、docs | P0/P1 | CLI 契约测试 |
| FR-A8 | 项目模板：空项目、第一人称、卡丁车、第三人称收集、UI 菜单示例 | P1 | 模板自检（critic + PlayAgent 通过） |

### 5.2 B. Agent 协议与协作

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-B1 | MCP over stdio（`heph-agent`），兼容 Claude Code、Codex、Cursor 等；一键写入客户端配置 | P0 | 集成测试 |
| FR-B2 | 核心工具 ≤ 30 个且 token 预算受控（≈2k）；工具包 `tools.enable` 延迟加载 | P0 | token 计量测试 |
| FR-B3 | 每个写工具统一信封：`ifRevision`、`dryRun`、`clientOpId`、`intent`；返回 diff 摘要、发现与 `next` | P0 | 协议契约测试 |
| FR-B4 | Claim 声明与证据包：写操作可附 `claims[]`；`check.run` 产出 `evidence`；`project.status` 区分 done / unverified | P0 | 规格测试 |
| FR-B5 | 租约：会话对实体子树/文件声明编辑租约（TTL 可续）；冲突返回结构化 `conflict` | P1 | 并发测试（双客户端） |
| FR-B6 | 多会话并发合并：基于 `baseRevision` 的三方语义合并，冲突按 JSON Pointer 报告 | P1 | 并发测试 |
| FR-B7 | 分叉沙箱：`play.start {fork}` 与 `POST /v1/fork` 复制运行世界供 Agent 试验，不影响主世界 | P1 | 规格测试 |
| FR-B8 | 资源协议 `heph://`（schema、docs、recipes、project）与 `explain.get/search` | P0 | 资源列表快照测试 |
| FR-B9 | 项目记忆 `notes.append/read`（追加式 JSONL，带修订、作者、时间） | P0 | 规格测试 |
| FR-B10 | 活动流 `changes.log`（游标、按 Agent 过滤、按文件/实体过滤）与 `revert` | P0 | 规格测试 |
| FR-B11 | 会话统计（资源 `heph://session/stats`、`project.status.session`）：工具调用次数、输出 token 估算、耗时、失败率 | P1 | 计量测试 |
| FR-B12 | `heph-agent` 客户端权限提示的推荐配置模板（只读/作者/运行/发布） | P1 | 文档 + 集成测试 |

### 5.3 C. 模拟内核

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-C1 | 固定步长 tick（默认 60 Hz，可配 30/60/120）；渲染与模拟解耦 | P0 | 确定性测试 |
| FR-C2 | `DF32` 软件数学域 + 整数状态；`sim-core` 禁用硬件浮点与 FMA 收缩 | P0 | 跨平台摘要一致 |
| FR-C3 | 每 tick 每系统状态摘要（blake3）；`/v1/digests` 暴露；回放可逐 tick 校验 | P0 | 确定性套件 |
| FR-C4 | 确定性调度：显式读写集、固定归并顺序、与线程数无关 | P0 | 1/4/16 线程摘要一致 |
| FR-C5 | 快照/恢复/分叉（写时复制 ECS 页 + RNG 状态） | P0 | 规格测试 |
| FR-C6 | 回放文件 = 输入 + 项目修订哈希 + 引擎版本；`heph replay verify/diff` | P0 | 规格测试 |
| FR-C7 | 确定性 CI 矩阵：Windows x64、Linux x64、macOS arm64、WASM；PR 门禁 | P1 | CI 报告 |
| FR-C8 | 物理：刚体、球/胶囊/盒/凸包/网格/高度场碰撞、射线与形状查询、触发器、关节 | P0 | 规格测试 |
| FR-C9 | 角色控制器（胶囊、台阶、坡度、跳跃、蹲伏） | P0 | PlayAgent |
| FR-C10 | 轮式载具（射线车轮、悬挂、轮胎抓地、传动、预设）；船只浮力随波；固定翼/多旋翼（P2） | P1/P2 | 规格测试 + 回放确定性 |
| FR-C11 | 导航网格烘焙（含地形、跳链）；分块寻路（P2） | P1 | 规则 + PlayAgent |
| FR-C12 | 物理与载具回滚安全（确定性、可快照） | P1 | `play.desync` 零分叉 |

### 5.4 D. 脚本与玩法

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-D1 | TypeScript 行为（`defineBehaviour`）与系统（`defineSystem`），SWC 编译 + 类型检查门禁 | P0 | 类型测试 + 规格测试 |
| FR-D2 | QuickJS-ng 运行时；`ctx.state` 自动快照；确定性 RNG；禁用非确定性全局（静态分析拦截） | P0 | 规则 + 回放测试 |
| FR-D3 | `ctx` 命名空间：entity、world、input、controller、animator、events、time、camera、audio、particles、labels、render、strings、save、ui、nav、physics、session、net（≥ Talos 的 17 个覆盖面） | P0 | API 契约测试 |
| FR-D4 | `@heph/gameplay` 积木：状态机、计时器、触发器、目标/胜负/关卡、拾取、库存、转向/避障、目标点 | P1 | 示例项目规格测试 |
| FR-D5 | NPC 规则表（阵营、感知、移动/瞄准/说话、掩体/侧翼/搜索） | P1 | PlayAgent 场景测试 |
| FR-D6 | 录制/回放/任意时刻倒回；从失败录制生成 `.hephspec` | P0/P1 | 规格测试 |
| FR-D7 | 热重载：只重初始化修改过的行为并保留 `ctx.state` | P1 | 规格测试 |
| FR-D8 | 动画状态机、混合树、动画事件、根运动、IK/脚锁、附挂骨骼、重定向 | P1 | 规格测试 + 视觉证据 |
| FR-D9 | 对话/任务积木 | P2 | 规格测试 |

### 5.5 E. 渲染

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-E1 | wgpu 渲染器（Vulkan/DX12/Metal/WebGPU）；WGSL；HDR 线性、聚类前向+、PBR（金属/粗糙度、清漆、布料 sheen、自发光） | P0 | 视觉证据 + 渲染测试 |
| FR-E2 | 阴影（级联太阳 + 聚光图集）、IBL、环境天空、自动曝光、色调映射（AgX 类）、泛光、色彩分级体积、FXAA/超分辨率（P1） | P0/P1 | 视觉证据 |
| FR-E3 | 三层画质：Tier 0 Lite（2D/Web/Three.js/移动级 XR）、Tier 1 S（原生 wgpu 标准档，默认）、Tier 2 HD（3A 档）；`render.tier: "lite" \| "S" \| "HD"`；三层共享场景/材质/资产源，降档不改变数据语义 | P1/P1/P3 | 基准 + `view.compare` 分层差异报告 |
| FR-E4 | 材质文件 `*.material.json` 与着色器文件 `*.shader.wgsl`（带声明式参数、静态成本计量、错误行列提示） | P1 | 规则 + 工具测试 |
| FR-E5 | 纹理流送与大世界分块加载 | P1/P2 | 基准 |
| FR-E6 | 无头参考光栅器（CPU，确定性）用于 CI 截图与像素快照 | P1 | 规格测试 |
| FR-E7 | 渲染永不进入确定性哈希（cosmetic 域） | P0 | 设计审查 + 测试 |
| FR-E8 | 体积云（P3）；FFT 海洋（P2 简化版、P3 完整版）；VFX 粒子与气体场 | P2/P3 | 视觉 + 基准 |
| FR-E9 | **Tier 2 虚拟几何**：Meshlet 簇 DAG、GPU 驱动剔除、可见性缓冲、小三角形软件光栅；缺 Meshlet 数据时规则 `render-meshlet-missing` 提示经 Forge 重新锻造 | P3 | 基准（高密度城市场景）+ 降档测试 |
| FR-E10 | **Tier 2 实时 GI**：探针 GI + 屏幕空间追踪（T2a）；硬件光线查询增强 GI/反射/阴影（T2b，能力探测） | P3/P4 | 视觉证据 + 基准 |
| FR-E11 | **Tier 2 虚拟阴影贴图（VSM）**：虚拟分辨率、页缓存、与 Meshlet 剔除共用簇数据；降档到 CSM | P3 | 视觉 + 基准 |
| FR-E12 | **大世界流式**：世界分区 + HLOD + 异步上传 + 相机相对渲染 + 软件虚拟纹理（与 FR-E5 衔接）；高速穿越无可见空洞 | P3 | 基准（开放世界穿越） |
| FR-E13 | **时域抗锯齿与超分**（TAA + 时域超分）、局部曝光、最多 3,072 灯 | P3 | 视觉 + 基准 |
| FR-E14 | **角色与表现**：GPU 骨骼动画与大群体实例化动画（T2a）；cosmetic 布料（T2b；影响玩法的布料在 sim 域） | P3/P4 | 视觉 + 基准 |
| FR-E15 | **破坏**：Forge 预切碎块 + 运行时连接图断裂；影响玩法的碎块在 sim 域（进入哈希），细碎屑为 cosmetic | P3/P4 | 确定性测试 + 视觉 |
| FR-E16 | **Sequencer**：相机/动画/事件/后处理轨道的时间轴（项目 JSON），实时播放（T2a）与离线高质量帧序列（T2b）；事件轨在 sim 域确定执行；三层均可播放 | P3/P4 | 规格测试 + 视觉 |

### 5.6 F. 世界生成

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-F1 | 地形算子栈（`.terrain.json`）：基础地貌、噪声、侵蚀、整平、岸线、材质层；依赖图增量重建 | P1 | 规则 + 确定性测试 |
| FR-F2 | 水文派生：流向、湖泊、河流、瀑布（P2）；水位与浮力采样一致 | P1/P2 | 规格测试 |
| FR-F3 | 海洋：谱（FFT）波浪层 + 蒲福风级时间线；CPU 侧波高/法线供模拟；漂浮与船 | P1 | 规格测试 |
| FR-F4 | 植被：预设与笔刷、散点、实例化、风动；分层 LOD | P1 | 基准 + 视觉 |
| FR-F5 | 道路网络生长、地块细分、模块化建筑套件、聚落配方（`*.settlement.json`） | P1/P2 | 规则 + 规格测试 |
| FR-F6 | 配方溯源：生成物记录基因（种子/版本/参数/哈希）；手工改动显式记录为覆盖 | P1 | 规则 |
| FR-F7 | 地理数据导入插件：高程/道路/建筑（OSM 类开放数据、离线包、署名台帐） | P2 | 规格测试 |
| FR-F8 | 散射/道具、样条扫掠网格 | P1 | 规格测试 |

### 5.7 G. 资产

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-G1 | 导入 glTF 2.0（首选）、FBX（经用户 Blender 可选）、PNG/JPG/WebP/KTX2、OGG/WAV、TTF/OTF | P0 | 导入夹具测试 |
| FR-G2 | 内容寻址资产存储 + 导入设置 + 烹饪缓存 + 缩略图 | P0 | 规则 |
| FR-G3 | 来源记录（来源/作者/许可/工具/时间）写入 `provenance.jsonl`；许可门禁 | P1 | 规则 `licence/*` |
| FR-G4 | 本地资产库搜索/导入/导出/分享；共享库可选 | P1 | 工具测试 |
| FR-G5 | 第三方生成（3D/音频/音乐）通过 Provider 接口：先搜后生成、先报价、账本、审批令牌 | P2 | 治理测试 |
| FR-G6 | 程序化音频合成（`audio.synth`）与资产质量测量（`asset.fidelity`：面数/包围盒/材质/纹素密度） | P1 | 工具测试 |
| FR-G7 | 批量实例化与 `heph cook` 预压缩 | P1 | 基准 |
| FR-G8 | `*.forge.json` 配方作为一等源资产（`importer:"forge"`），烹饪时求值；外部网格缺少目标 Tier 所需数据时由 Forge 自动游戏化（详见 §5.15） | P1 | 导入夹具 + 规则 |

### 5.8 H. 音频、UI、2D 与输入

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-H1 | 混音器（总线、效果、快照）、声音事件数据（层/随机/序列/切换/散布/曲线）、3D 定位 | P1 | 规格测试（无头事件日志） |
| FR-H2 | 音乐层按小节切换；背景音乐导入 | P2 | 规格测试 |
| FR-H3 | 无头音频验证：事件日志 + 响度/削波/未触发检查 | P1 | 规则 `audio/*` |
| FR-H4 | Web 风格 UI：TSX 声明 + 样式表（flex/grid 子集、设计令牌、主题）；屏幕栈、焦点、手柄/键盘导航 | P1 | UI 规格 + Critic |
| FR-H5 | UI Critic：跨主题/缩放/语言检查溢出、重叠、出屏、对比度 | P1 | 规格测试 |
| FR-H6 | 2D：精灵、动画剪辑与事件、瓦片地图、2D 光照法线、像素完美相机、2D 物理（复用内核 planar）；Agent 工具面为第 14 工具包 `2d`（12 工具，[agent/06](../agent/06-xr-2d-threejs-agent-tools.md) §3） | P2 | 规格测试 + `twod.critic` 0 error + `pixel.assert` |
| FR-H7 | 输入：命名动作、键鼠/手柄/触摸、重映射、触摸区域；输入记录/回放 | P0/P1 | 规格测试 |
| FR-H8 | 无障碍：色盲滤镜、文字大小、字幕、亮度；UI 语义树；屏幕阅读器（P3） | P1/P3 | 规格测试 |
| FR-H9 | 本地化：语言文件、运行时切换、伪本地化测试 | P1 | UI Critic |
| FR-H10 | 世界空间 UI 面板（XR 中经 `spatialPointer` 交互，见 FR-N5） | P2 | 视觉 + `xr-ui-*` 规则 |

### 5.9 I. 编辑器与工作流

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-I1 | Heph Studio（Tauri + TS）：视口、大纲、检查器、内容浏览器、历史/活动流、AI 面板（可选 BYO） | P1 | 手工 + 自动化 UI 测试 |
| FR-I2 | 编辑器全部通过命令通道写项目（与 Agent 同路径）；撤销/重做 = 命令逆 | P1 | 集成测试 |
| FR-I3 | Play-in-editor：慢放/快放、Simulate（无输入）、确定性步进、弹出相机；热重载 | P1 | 规格测试 |
| FR-I4 | 活动流：每条变更显示作者、意图、声明状态、差异、证据摘要；一键回退 | P1 | 集成测试 |
| FR-I5 | 飞行记录仪 + 性能面板：预算线、尖峰时间线、火焰图、`profile.explain` | P1 | 工具测试 |
| FR-I6 | Sequencer：相机镜头表（持机/路径/环绕/跟随/双人镜头）、切镜混合、联系表；后续扩展动画/音频轨 | P2 | 规格测试 |
| FR-I7 | 预制体（嵌套、循环检测）与实例；多实例一个撤销步 | P1 | 规则 + 规格测试 |
| FR-I8 | 插件系统：清单 + 权限 + 版本范围；首方与第三方（WASM 沙箱优先） | P2 | 治理测试 |
| FR-I9 | 编辑器的 Agent 桥接工具：`editor.controls/click/type/...` 供 Agent 操作用户界面 | P2 | 工具测试 |

### 5.10 J. 网络

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-J1 | 回滚网络：输入 + 校验和；本地预测与回滚；快照恢复 | P1 | `net.test` 零分叉 |
| FR-J2 | Relay：每房间一个 checker 校验；通行证签名；房间托管 | P1 | `net.test` |
| FR-J3 | 导出游戏与 Web 导出可加入（与引擎同协议） | P1 | 导出规格测试（P2 起） |
| FR-J4 | 本地同屏 2–4 人（分屏/共享相机） | P2 | 规格测试 |
| FR-J5 | 互联网在线多人（NAT 穿透/中继/匹配/账号） | P3 | — |

### 5.11 K. 构建与发布

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-K1 | `heph build --target windows-x64`：单文件可执行；资源内置；首次启动快速 | P1 | 导出规格（`export.run` 离屏启动 + 首帧） |
| FR-K2 | `--target web`：静态文件夹（WASM + WebGPU 渲染）；可联机。Three.js 互操作/WebXR 导出为独立目标 `web-threejs`（见 FR-N9） | P1/P2 | 浏览器自动化测试 |
| FR-K3 | `--target linux-x64`、`--target headless`（服务端/CI） | P1 | 导出规格 |
| FR-K4 | 导出前静态检查：非法文件名、大小写冲突、缺失引用、许可缺失 | P1 | 规则 |
| FR-K5 | 纹理/网格按平台烹饪、包体报告 | P1 | 基准 |
| FR-K6 | 崩溃报告本地保存、脱敏、需用户同意才发送（或自建端点） | P2 | 治理测试 |
| FR-K7 | macOS / 移动端 | P3+ | — |

### 5.12 L. 验证与基准

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-L1 | §见 [agent/03](../agent/03-verification-stack.md)：静态契约、类型检查、Critic、PlayAgent、`.hephspec`、视觉基线、性能预算、确定性门禁、证据包 | P0/P1 | 自身即验收 |
| FR-L2 | `check.run` 画像：`fast`（秒级：契约+类型+受影响规格）、`standard`（+PlayAgent+视觉）、`full`（+全量回归+性能+跨平台） | P1 | 基准 |
| FR-L3 | 失败最小化：录制 → 精简 tick 与输入 → 生成可重放的 `.hephspec` | P2 | 工具测试 |
| FR-L4 | 公开基准 `EngineBench`（见 [delivery/03](../delivery/03-benchmarks-and-evaluation.md)）与可复现报告 | P2 | 报告 |

### 5.13 M. 安全与治理

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-M1 | 脚本沙箱：无文件/网络/进程访问；宿主调用受清单与策略约束 | P0 | 治理测试（逃逸用例） |
| FR-M2 | 策略文件 `heph.policy.json`：工具范围、验证门禁、支出上限、网络白名单、许可规则 | P1 | 治理测试 |
| FR-M3 | 支出账本：每次付费调用预授权、上限、审批令牌、可审计 | P2 | 治理测试 |
| FR-M4 | 提示注入防御：资产/文档/项目文本带 `untrusted` 标记；引擎绝不因项目内容执行系统操作 | P1 | 红队用例 |
| FR-M5 | 无遥测默认；遥测可选且本地可查 | P1 | 设置测试 |
| FR-M6 | 证据与历史可导出、可校验（哈希链 + 可选 ed25519 签名） | P2 | 工具测试 |

### 5.14 N. XR 与 Web / Three.js 嵌入

> 设计依据：[ADR-0008](../adr/0008-xr-spatial-and-threejs-bridge.md)（已接受）· [architecture/13](../architecture/13-xr-spatial-and-web-threejs.md) · [agent/06](../agent/06-xr-2d-threejs-agent-tools.md) · [specs/01](../specs/01-query-api.md) §2.17–§3.17。命名以 ADR-0008 "合入裁决" 为准。

| ID | 需求 | 优先级 | 验收 |
|---|---|---|---|
| FR-N1 | **统一呈现配置**：清单 `presentation.modes ⊆ {2d,3d,vr,ar,mr}` + 场景 `supportedModes`；同一项目跨桌面/浏览器/头显运行，差异由能力协商决定而非分叉代码；无头显时 `desktopFallback:"simulator"` | P1 | 规则 + `check.run` 按声明模式各跑一条冒烟规格 |
| FR-N2 | **`XRInputFrame` 确定性输入**：头/手柄/手部关节/凝视位姿、按钮与轴、会话事件在边界量化为整数（位置 2⁻¹⁶ m、四元数 smallest-three、轴 Q1.15），作为 `InputFrame` 的 `xr` 扩展块进入回放、哈希与回滚联机 | P1 | 确定性矩阵：同帧序列跨 Win/Linux/macOS-ARM/WASM 逐 tick 摘要一致；Rust/TS 量化器黄金向量逐位一致 |
| FR-N3 | **统一后端契约 `XrBackend`**（`heph-xr`）：`sim`（合成设备）、`null` → `webxr` / `three`（经 `@heph/three-bridge`）→ `openxr`（原生 + wgpu 立体）；OpenXR 与 WebXR 映射到同一组件、动作与能力命名 | P1（sim）/ P2（webxr、three）/ P3（openxr） | 后端契约测试；同一 `xr-smoke` 规格在各后端通过 |
| FR-N4 | **神谕输入与双位姿**：hit-test、锚点创建/持久化、触觉等现实世界查询以 `XrRequest` → 带 `requestId` 的后续输入事件完成；平面/网格/锚点更新是输入事件；玩法只读 tick 对齐的量化位姿，渲染用平台最新预测位姿（晚锁存） | P2 | `replay verify` 无设备通过（录制含全部神谕答案）；渲染位姿不进入状态哈希 |
| FR-N5 | **空间交互**：统一指针 `spatialPointer`（控制器射线/手部/凝视）由 sim 对碰撞体求交；交互积木 `@heph/gameplay/xr`（抓取、戳按、传送、快速转向、插槽、双手操作、凝视停留）；影响玩法的手势在 sim 内由量化关节识别 | P2 | PlayAgent `reach/grab/press/gazeAt` 目标 + 规格测试 |
| FR-N6 | **XR 无设备验证闭环**：第 13 工具包 `xr`（18 工具）——位姿/手势注入、锚点与平面夹具、XR 射线、舒适度与帧率测量、`xr.critic`、`xr.webxr.verify`；`.hephspec` 支持 `setup.xr`、`do:"xr"`、`expect.xr`；新声明 `xr.comfort`、`webxr.passes`；`perf.budget` 扩展 XR 截止时间 | P2 | `xr_room` 模板 `xr.critic` 0 error；`xr-*` 规则正反 fixture；声明可被对应工具解除 |
| FR-N7 | **`@heph/three-bridge` 只读同步**：三种拓扑——T1 实时（`GET /v1/ws/bridge`，主题 `scene`/`runtime`/`xr`/`perf`）、T2 浏览器内嵌（`heph-wasm` Worker + `SharedArrayBuffer`/`Transferable`）、T3 HTTP（`GET /v1/scene/snapshot` + `GET /v1/scene/delta`）；实体生命周期、材质/光源/相机映射、插值与 2D 正交像素对齐；每个快照/增量带 `sceneHash` | P1（T1/T3）/ P2（T2） | `bridge.verify` 零差异；快照 + 增量属性测试（随机 100 对修订）；bridge parity：refraster vs Three.js 物体 ID 覆盖率差 ≤ 5% |
| FR-N8 | **桥接安全与权威**：桥永不暴露项目写能力；浏览器经 `POST /v1/bridge/ticket` 一次性票据 + `Origin` 白名单接入；`interactive` 模式仅回传输入帧（限流、进入回放）；Three.js `Raycaster` 结果不得作为玩法输入（规则 `bridge-cosmetic-pick-in-gameplay`） | P1 | 协议契约与安全测试（伪造 Origin、票据重放、超大帧、越权输入） |
| FR-N9 | **Web 导出与 WebXR**：`web-threejs` 导出目标（`preset:"scene"` 渲染互操作包 / `preset:"game"` heph-wasm + 桥的独立网页）、`threejs.export`/`threejs.verify`、`POST /v1/export/threejs`；WebXR VR/AR 经 `renderer.xr` + `VRButton`/`ARButton`；控制器/手部模型本地打包（零出站） | P2 | 导出确定性（同输入同 `sceneHash`）；`threejs.verify` 冒烟；`xr.webxr.verify` 在无头 Chromium WebXR 模拟中解除 `webxr.passes`；`preset:"game"` 与 `web` 自检 digest 一致 |
| FR-N10 | **Web Studio 与观察链接**：`apps/web-studio`（Vite + Three.js，基于 `@heph/three-bridge`）提供实时视口、大纲、检查器、Activity 流、时间轴、Agent 调试台、XR 模拟面板；Agent 可经 `bridge.start` 生成只读观察链接交给用户；预览保真度以能力位显式声明，Viewer 证据不得单独解除声明 | P1（只读观察）/ P2（Studio Lite 面板） | Playwright 端到端 + 键盘可达 + 首帧预算 |

---

## 6. 非功能需求（NFR）

| 类别 | 需求 | 目标（待基准检验） |
|---|---|---|
| 确定性 | `sim-core` 跨平台逐 tick 位一致（同引擎版本、同项目修订、同输入） | 0 分叉；CI 矩阵 100% 通过 |
| 性能 | 中端独显（RTX 3060 级）1080p：S 档 60 fps 的场景复杂度（如 200 动态体 + 10 万实例） | 见 delivery/03 基准表 |
| 启动 | 编辑器冷启动；导出游戏冷启动（小项目） | < 5 s；< 2 s |
| Agent 效率 | 一次"小改+验证"往返（工具调用到结果） | p50 < 3 s（不含模型时间） |
| 上下文 | 核心工具定义 token | ≤ 2,000（不含系统提示） |
| 可移植 | 引擎 + 编辑器：Win/Linux/macOS；引擎运行时：+WASM | M2 起四平台 CI 绿 |
| 可靠性 | 编辑器崩溃不丢已提交修订；自动恢复未提交草稿 | 崩溃测试 |
| 安全 | 脚本沙箱逃逸 = 0；付费超限 = 0 | 治理测试 |
| 隐私 | 默认零网络出站（除用户显式启用的 Provider） | 网络抓包测试 |
| 无障碍 | 编辑器与游戏 UI 的键盘可达、对比度、UI 树语义 | UI Critic 规则 |
| 本地化 | 文档/架构错误信息支持中文与英文 | — |
| 兼容 | 同一 minor 系列内项目向上兼容；跨系列提供迁移并报告首个分叉 tick | 迁移夹具 |

### 6.1 XR 与 Web / Three.js NFR

| 类别 | 需求 | 目标（待基准检验） |
|---|---|---|
| XR 确定性 | 同一 `XRInputFrame` 序列 + 修订 + 引擎版本 → 跨四平台（含 WASM）逐 tick 摘要一致；回放无需设备 | 0 分叉；XR 夹具回放进入确定性矩阵 |
| 量化精度 | 位置 ≈ 15 µm、旋转 ≈ 0.003°；Rust 与 TS 量化器对共享黄金向量输出逐位相同 | 双端单元测试 100% |
| XR 帧预算 | 72/90/120 Hz 截止时间命中率；重投影比例；motion-to-photon | 命中率 ≥ 95%；重投影 ≤ 5%（90 Hz）/ ≤ 3%（120 Hz）；MTP p95 ≤ 20 ms（`xr.frame.measure`） |
| 舒适度 | 平滑移动/转向有缓解；峰值线加速度、角速度受预算 | `peakLinearAccelMs2 ≤ 3.0`、`peakAngularVelDegS ≤ 120`（`xr.comfort.measure`；只断言刺激量，不宣称主观舒适） |
| 浏览器嵌入（T2） | 浏览器内 Quest 级设备 2,000 动态实体 @72 Hz | 帧时间 ≤ 13.9 ms（S 档近似材质） |
| 实时桥（T1） | 回环 5,000 动态实体 @60 Hz | 回环延迟 < 2 ms；`runtime` 带宽 ≤ 300 KB/s（q16 旋转） |
| Web 首帧 | `apps/web-studio` 本地打开示例项目 | ≤ 1.5 s；≥ 60 fps @ 1k 可见实体 |
| 一致性 | 桥接页面与 daemon 数据一致；两渲染客户端外观差异可度量 | `sceneHash` 相等；物体 ID 覆盖率差 ≤ 5%；近似项列入报告而非静默 |
| 安全 | 桥仅回环；票据一次性、TTL 默认 30 s（≤ 120 s）；任何桥接通道无项目写能力 | 安全测试零越权 |
| 隐私 | 眼动默认不请求；含空间数据的回放/证据标记 `containsSpatialData` | 策略 + 证据 Schema 检查 |
| 兼容 | `three` 以 peerDependency 声明受测区间；WebGL2 为浏览器基线 | CI 对区间两端各测一次 |
| 上下文 | 新增 `xr`/`2d`/`web` 三包按需加载（≈ 3.05k tokens），核心 30 与默认常驻不变 | 核心预算不变（见上表"上下文"行） |

---

## 7. 成功指标

### 7.1 北极星指标

**"带证据交付的任务比例"（Verified Task Completion, VTC）**：在给定 Agent 与基准任务集上，最终提交的修订满足全部声明、通过全部策略要求的检查、且未引入回归的任务占比。

### 7.2 分层指标

| 层 | 指标 | 说明 |
|---|---|---|
| 任务 | VTC；首次通过率（首次 `check.run` 即解除全部声明）；平均修复轮数 | 见 EngineBench |
| 效率 | 每任务 token（输入/输出）、工具调用数、墙钟时间、人工介入次数 | 与 Talos 公开基准 + 同等模型对比 |
| 质量 | 回归引入率；回退率；证据覆盖率；被 Critic 提前拦截的缺陷比例 | — |
| 确定性 | 跨平台分叉 tick 数；回放校验通过率；回滚 desync 率 | 目标 0 |
| 性能 | 各基准场景 p50/p95 帧时间、内存、加载时间、导出大小 | 回归带噪声容忍 |
| 采用 | 周活项目；每项目周变更数；插件/模板安装量 | 上线后 |
| 体验 | 编辑器无崩溃率；用户"信任 Agent 修改"的 5 点量表评分 | 上线后 |

目标值不在此处拍脑袋，统一在 [delivery/03](../delivery/03-benchmarks-and-evaluation.md) 中立基线与目标。

---

## 8. 定价与许可取向（建议，待商业决策）

> 背景：Talos Beta 免费无版税；计划社区免费（≤$1M 收入且 ≤$3M 融资）、Pro $150/人/月（Agent 不占席）、企业版定制。Unreal 免费但超 $1M 收入收 5% 版税；Unity 按席位/收入分档；Godot MIT 全免费。

**建议方案**：

| 版本 | 价格（建议） | 包含 | 边界 |
|---|---|---|---|
| Community | **免费**（含商用，无版税/运行时费；年收入超过阈值后需升级） | 完整引擎运行时与编辑器、全部核心工具、本地资产库、社区支持 | 构建产物带可选署名；不含团队协作服务 |
| Pro | **$39 / 人 / 月**（**AI Agent 永不占席**；年付 8 折） | Community 全部 + 共享资产库、证据服务器（团队内共享证据包/基准）、CI 加速缓存、HD 渲染特性（P3 起）、优先修复 | 按自然人人头，不按 Agent/自动化数量 |
| Team | **$79 / 人 / 月** | Pro + 团队协作（租约/合并/审计）、私有插件分发、单点登录 | — |
| Enterprise | 定制 | 支持、集成、源码许可、离线/气隙部署、自定义插件 | — |
| 第三方用量 | 由用户直接向 Provider 付费 | 引擎不经手；只提供报价展示、账本与上限 | — |

**开源取向**：

- **规范与协议**（项目格式、Query API、MCP 工具契约、证据包格式、错误码）：以 Apache-2.0 发布规范文本与 JSON Schema。
- **SDK / CLI / 验证工具包 / 参考光栅器**：Apache-2.0 开源，让第三方能写工具、插件、CI 集成。
- **引擎核心与 HD 渲染器**：open-core（source-available 或专有，取决于融资与社区策略）；对外承诺"项目数据永不被锁定：任何导出都能用开源解析器读取"。
- **基准套件**：开源任务与评分器，公开提交结果；与 Talos 的对比用同一模型、同一助手、同一时限。

---

## 9. 假设与风险（产品层）

| 假设 | 若不成立 |
|---|---|
| 模型能力足够用 TS + 工具写出可玩原型 | 降低门槛：更多模板、更多积木、更强的 PlayAgent 诊断 |
| 用户愿意为"可证明"付溢价 | 定价下调或改为免费 + 云服务收费 |
| 跨平台一致与确定性是差异化点而非"锦上添花" | 调整叙事到"并发与验证" |
| Talos 保持闭源、邀请制与 Windows 优先 | 加速开放格式/跨平台/导出联机，强调数据主权与价格 |
| 小型 3D 玩法/仿真市场足够大 | 聚焦培训/仿真与企业（确定性、审计、离线） |
| Web 开发者愿意把 Three.js 页面当作"只读渲染端"，接受玩法权威在 Hephaestus | 强化 `registerBuilder` 等定制点与 R3F 适配；`web-threejs {preset:"scene"}` 作为低门槛入口 |
| WebXR 与 Three.js 生态在 P2 时间点仍是浏览器 XR 最成熟路径 | 依 ADR-0008 备选方案切换到 wgpu + WebGPU 的 WebXR 路径（另立 ADR） |
| XR 内容团队接受"合成设备 + 模拟器"作为默认验证、真机作为发布闸 | 增加真机冒烟清单与设备农场集成（可选） |

风险与缓解详见 [delivery/01](../delivery/01-roadmap-milestones.md) §风险登记册。
