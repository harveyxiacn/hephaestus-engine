# 竞争定位：Hephaestus 为什么"类似但更好"

> 本文回答两个问题：(1) 相对 Talos Engine，我们的设计在哪些具体点上更强、凭什么？(2) 哪些地方 Talos 在相当长时间内会比我们强，我们怎么不打消耗战？
> Talos 事实均来自 [research/03 能力清单](../research/03-talos-capability-inventory.md)，标注"官方称"的数字未独立验证。

---

## 1. 市场地图

| 类别 | 代表 | 对 AI Agent 的友好度 | 对用户的意义 |
|---|---|---|---|
| **Agent 原生引擎** | **Talos Engine**、**Hephaestus（本项目）** | 高：工具覆盖设计/运行/验证全链路 | "AI 助手能独立把游戏做出来并自己修" |
| 传统引擎 + 官方 AI 工具 | Unity 6 + 官方 AI 工具包（开放 Beta，据 Talos 对比页）、Unreal + 内置实验性 MCP 插件（actor/蓝图/材质/Sequencer/测试等） | 中：能力强，但工具多为"给已有编辑器加接口"，文档/验证闭环不统一 | 现有 Unity/Unreal 团队的增量提效 |
| 开源引擎 + 社区 MCP | Godot + godot-mcp 等社区项目 | 中低：社区维护，覆盖面与稳定性不一 | 开源拥趸、预算敏感 |
| 代码/Web 引擎 | three.js（MIT）、Babylon 等 | 中：Web 原生，但无完整编辑器/资产/发布闭环，无官方 MCP | Web 优先的团队 |
| AI 游戏生成器 | 各类"一句话出游戏"平台 | 高（生成）低（可控/可维护/可导出） | 快速原型/玩具 |
| 引擎内 AI 角色 | 任何引擎 + LLM 角色 | 与"用 Agent 造游戏"是不同问题 | 游戏内容而非开发工具 |

**Hephaestus 的位置**：Agent 原生引擎中的**"可验证 + 可并发 + 跨平台开放"**一档。不与 Unity/Unreal 比生态，不与 Talos 比功能表长度；比的是 **Agent 一次做对率、回归率、多 Agent 并行效率与环境一致性**。

---

## 2. 定位陈述

- **For**：已经用 AI 编程助手工作、想把 3D 游戏/仿真从"想法"推到"可发行"的个人与团队；以及需要确定性、可审计、可离线的培训仿真客户。
- **Who**：被传统引擎的编辑器中心、导入管线、插件碎片化和"Agent 只能看文件不能看引擎"困住的人。
- **Hephaestus is**：一个 Agent 原生游戏引擎——30 个核心工具 + 12 个按需工具包；**每次修改都是带声明（Claim）的命令，必须由确定性证据（Evidence）解除才算完成**；模拟内核跨架构位一致；多个 Agent 通过租约与语义合并并行工作；项目和导出（含 Web）天然支持联机与开放格式。
- **Unlike Talos Engine**：我们不把"检查"当作可选的工具调用，不把确定性局限于同一台 PC，不依赖闭源二进制与 Windows 独占，不让导出游戏被挡在网络会话之外。
- **Unlike 传统引擎的 AI 插件**：引擎的每个子系统从第一天就为"无头运行、文本化观测、确定性回放、工具调用"设计，而不是事后加接口。

---

## 3. Talos 的 20 个公开可见缺口 → Hephaestus 的对应设计

> "缺口"= 从公开页面/文档/已知问题中观察到的限制或未提供的能力；不排除 Talos 内部已有未公开方案。

| # | Talos 的缺口（公开依据） | Hephaestus 的设计回应 | 我们的文档 | 目标阶段 |
|---|---|---|---|---|
| G1 | **检查是可选工具调用，完成没有客观定义**（critic 由助手自行调用；最终"You decide"） | **Claim–Evidence 门禁**：变更附声明；`check.run` 产证据包并挂到修订；策略要求"无未解除声明才可 `ready`"；`project.status` 区分 done/unverified | [agent/03](../agent/03-verification-stack.md)、[ADR-0007](../adr/0007-evidence-gated-changes.md) | P0 |
| G2 | **确定性限于同机**（`/determinism/`：同一台 PC、非跨 CPU、版本锁定；夜间 7 场景 10 秒 Win/Linux） | `DF32` 软件数学域 + 整数状态 + 与线程数无关的调度；CI 矩阵 Windows/Linux/macOS-ARM/WASM 逐 tick 摘要比对；回滚复用同一内核 | [architecture/02](../architecture/02-deterministic-kernel.md)、[ADR-0002](../adr/0002-determinism-contract.md) | P0 设计 / P1 CI |
| G3 | **文档与运行时漂移**（`vehicle.assists` 文档列了但"暂不生效"，`/known-issues/` 自述） | 工具/文档/规则/错误码由同一注册表宏生成；每个工具必须绑定契约测试（调用成功 + 负例）；"能力声明 vs 实现"CI 门禁 | [ADR-0004](../adr/0004-agent-gateway-and-revisions.md)、[agent/04](../agent/04-context-memory-knowledge.md) | P0 |
| G4 | **`editor or disk` 双写路径**（许多工具两种后端；编辑器撤销 vs 磁盘修订两套历史） | **一切皆命令**：唯一命令通道 + 不可变修订；编辑器是客户端；撤销是逆命令；无第二条写路径 | [architecture/10](../architecture/10-editor-workflow.md)、[ADR-0004](../adr/0004-agent-gateway-and-revisions.md) | P0 |
| G5 | **写操作缺通用乐观并发/幂等/预演**（工具描述未见 `ifRevision`、`dryRun`、幂等键） | 统一写信封：`ifRevision`、`dryRun`（返回预测 diff+校验）、`clientOpId`、`intent`；冲突结构化返回 | [agent/01](../agent/01-agent-protocol.md) | P0 |
| G6 | **多 Agent 仅有界面级协作**（Activity、Agents 列、视口光标；无租约/合并协议） | 租约（实体子树/文件，TTL）、意图广播、`baseRevision` 三方语义合并、冲突按 JSON Pointer、分叉世界沙箱、合并队列 | [agent/01](../agent/01-agent-protocol.md) | P1 |
| G7 | **导出游戏与浏览器不能加入联机**；在线多人未上线（`/multiplayer/`、roadmap） | 模拟内核同时编译原生与 WASM；导出物与 Web 是同一协议的节点；relay + checker 从 P1 起 | [architecture/08](../architecture/08-networking.md) | P1/P2 |
| G8 | **平台不均**：引擎仅 Windows；Linux 无 Hub/示例；Web 未真机验证；Android 实验；VR 仅引擎内（`/known-issues/`、roadmap） | M0 起四平台 CI（含 WASM 无头）；编辑器 Tauri 跨平台；"平台一致性"是发布门禁而非口号 | [architecture/11](../architecture/11-build-export-platforms.md)、[delivery/01](../delivery/01-roadmap-milestones.md) | P1 |
| G9 | **闭源**：源码不公开；核心不可审计/扩展 | 规范 + SDK + CLI + 验证工具包开源（Apache-2.0）；项目格式有开源解析器；插件可第三方开发（WASM 沙箱）；核心 open-core | [ADR-0001](../adr/0001-rust-core-wgpu.md)、[product/01](01-vision-prd.md) §8 | P1 |
| G10 | **自动试玩只朝 Goal 走**（`critic.play` 按 goal 顺序；对手感无系统化指标） | **PlayAgent + PlaySense**：目标 + 覆盖引导 + 探索；手感指标（输入→响应延迟、镜头遮挡/穿模、动画滑步/突变、音效缺失、可达性、难度曲线）；回归带阈值 | [agent/03](../agent/03-verification-stack.md) | P1 |
| G11 | **测试不是项目一等资产**（critic.play / replay 是工具调用；无 `.spec` 文件与回归冻结流程） | `.hephspec.json` 一等规格；失败录制最小化→冻结为规格；`heph test` 本地/CI 同一执行器；规格覆盖报告 | [agent/03](../agent/03-verification-stack.md)、[specs/schemas/hephspec.schema.json](../specs/schemas/hephspec.schema.json) | P0 |
| G12 | **项目记忆仅是自由文本 notes**（`notes.append/read` 无结构） | 结构化记忆：决定（ADR 式）、失败台帐（错误码→原因→修法）、命名约定、场景笔记；可被 `explain.search` 检索；带修订与证据链接 | [agent/04](../agent/04-context-memory-knowledge.md) | P1 |
| G13 | **知识产物多份、口径不一**（索引 143 vs 包 144 工具；373 vs 392 规则码） | 知识包由 Schema 单一来源构建，发布前跑一致性校验（数量/名称/必填字段/示例可编译） | [agent/04](../agent/04-context-memory-knowledge.md) | P0 |
| G14 | **无统一支出/审批/网络策略对象**（资产付费有单步报价与可选上限；无项目级策略） | `heph.policy.json`：权限范围、验证门禁、支出账本+上限+审批令牌、网络白名单、许可规则；违规即拒并解释 | [agent/05](../agent/05-safety-security-governance.md) | P1 |
| G15 | **上下文成本偏高**：默认 42 工具；单文件知识包约 100 KB（≈3 万 tokens） | 核心 30 工具 ≤2k tokens；工具包按需；资源分页/按名；`heph://session/stats` 实测 token；知识"摘要→按需展开"两级 | [agent/01](../agent/01-agent-protocol.md)、[agent/04](../agent/04-context-memory-knowledge.md) | P0 |
| G16 | **编辑器对人类仍偏弱**（官方自认；Sequencer 仅相机、无动画/音频轨、无拖拽排序） | 编辑器即协议的第一人类客户端；每个编辑器动作对应命令，可被 Agent 复现；时间旅行与证据审查内建；但画质/体量不冒进 | [architecture/10](../architecture/10-editor-workflow.md) | P1 |
| G17 | **版本间回放不兼容**（0.8.2 录制不能在 0.8.3 回放；跨版本机器不能联机） | 回放带格式版本 + 项目修订哈希；迁移工具输出"首个分叉 tick/系统/字段"；同 minor 严格兼容测试夹具 | [architecture/02](../architecture/02-deterministic-kernel.md) §9 | P1 |
| G18 | **网络规模证明有保留**（5,000 席位为 dev-branch、30 Hz、无角色间碰撞、非公网） | 不做无法兑现的规模口号；公开可复现的 `net.test` 基准（席位/频率/拓扑/硬件写清）；按阶段提升 | [architecture/08](../architecture/08-networking.md)、[delivery/03](../delivery/03-benchmarks-and-evaluation.md) | P1+ |
| G19 | **内容生态冷启动**（市场 7,290 资产但仅 1 个创作者；纹理/场景/世界"即将推出"） | 不承诺"大市场"；先做本地优先库 + 生成 Provider 接口 + 模板/配方；生态是 P4 的结果而非前提 | [architecture/09](../architecture/09-asset-pipeline.md) | P4 |
| G20 | **性能与规模数字全部为厂商自测**（RTX 3080、特定场景） | 公开基准方法、任务、硬件、脚本与原始数据；欢迎第三方复测与提交；不引用不可复现的对比数字作卖点 | [delivery/03](../delivery/03-benchmarks-and-evaluation.md) | P2 |

---

## 4. 逐维对比表（Talos 0.8.3 公开现状 vs Hephaestus 设计目标）

图例：Talos 列 ●已交付 / ◐Beta 或预览 / ○未见公开 / —；Hephaestus 列为设计覆盖的阶段（P0–P4）。

| 维度 | Talos Engine 0.8.3 | Hephaestus 设计 | Heph 阶段 |
|---|---|---|---|
| MCP 服务器与工具 | ● 144 工具 / 42 默认 / 20 工具集（带 token 估算） | ● 设计：30 核心 + 12 包 114（≈144）；统一信封；`heph://` 资源 | P0 |
| 自动试玩 | ● `critic.play` 按 goal | ● PlayAgent + PlaySense + 覆盖 + 分叉 | P1 |
| 静态 Critic / 校验 | ● 规则码 392、清单 50、运行时 525 | ● 同类注册表（核心码约 60 起步，随实现增长） | P0 |
| 规格测试（可版本化的 `.spec`） | ○（`--self-test` 场景脚本、replay 是相关能力） | ● `.hephspec.json` + bug 固化 + CI 同一执行器 | P0 |
| 证据绑定/门禁 | ○ | ● Claim + Evidence Bundle + 策略门禁 | P0 |
| 确定性范围 | ◐ 同机；夜间 Win/Linux 指纹；非跨 CPU | ● 设计：跨架构逐 tick 一致（DF32+整数+调度） | P0/P1 |
| 回放校验 | ● `replay.verify/diff`、`play.desync` | ● 同等 + 跨平台门禁 + 最小化复现 | P0/P1 |
| 多 Agent 并发 | ◐ 界面可见（活动流/光标/Agents 列） | ● 租约 + 意图 + 三方合并 + 分叉沙箱 | P1 |
| 程序化世界 | ● 地形/水/植被/城镇/GIS/Globe（Beta 起） | ◐ 设计同构，P1–P2 分期；增量重建 + 溯源 | P1–P2 |
| 渲染（S 档） | ● 标准渲染器 + HD 渲染器（多项 Beta） | ◐ wgpu S 档 P0–P1；HD 特性 P3 | P1/P3 |
| 物理/载具 | ● 刚体、角色、轮式/船/固定翼/多旋翼、弹簧骨、旗布 | ◐ 设计覆盖核心；布料/破坏 Later | P1–P2 |
| 动画 | ● 状态机/混合树/IK/重定向/附挂（口型/面部实验） | ◐ 设计覆盖状态机/IK/重定向；口型 P2 | P1–P2 |
| 音频 | ● 混音/事件/定位/合成/音乐层 | ◐ 设计覆盖；空间音频 P3 | P1–P2 |
| UI / 2D | ● Web 风格 UI、Critic、2D 瓦片、像素相机 | ◐ 设计覆盖 UI/Critic；2D P2 | P1–P2 |
| 编辑器 | ● Windows 原生；Profiler、Sequencer（仅相机） | ◐ Tauri 跨平台；同协议；Profiler/证据审阅 P1；Sequencer P2 | P1–P2 |
| 多人 | ◐ 回滚 LAN/tailnet；导出/Web 不能加入 | ● 设计：导出/Web 可入网（P1/P2）；互联网多人 P3 | P1–P3 |
| 平台 | ◐ Win 发布级；Linux 预览；Web 预览；Android 实验 | ◐ 设计：Win/Linux/macOS 编辑器 + WASM 运行时 | P1 |
| 导出 | ● 单 .exe；Web 静态目录；Linux tarball | ● 设计同构；`export.run` 离屏验证 | P1 |
| 资产库/生成 | ● 本地+共享库；Tripo 付费；市场 7,290 资产 | ◐ 本地库 + Provider 接口 + 账本；市场 P4 | P1–P4 |
| 培训/仿真 | ● 教官控制台/评分卡/DIS/复盘/数字孪生/时间倒回 | ◐ 内核确定性 + 规格 + 证据为基础；插件 P2–P3 | P2–P3 |
| 开放程度 | ○ 闭源；Beta 条款许可使用 | ● 规范/SDK/CLI/验证包开源；open-core | P1 |
| 定价 | 计划：社区免费、Pro $150/人/月、企业定制 | 建议：社区免费、Pro $39/人/月、Team $79/人/月；Agent 永不占席 | — |
| 成熟度 | ● 0.8.3，迭代快，功能多 | ○ 设计阶段 | — |

> 这张表最重要的读法：**在"引擎本体功能"上，Hephaestus 是追赶者（◐/○），在"Agent 闭环质量"上，Hephaestus 是挑战者（●）。** 我们的路线图也按这个顺序排：先把闭环与内核做硬，再逐步补齐渲染与内容厚度。

---

## 5. 七个可证伪的"更好"主张

每一条都可以用 [delivery/03](../delivery/03-benchmarks-and-evaluation.md) 的 `EngineBench` 在同等条件（同一模型、同一助手、同一任务、同一硬件）下与 Talos 对比；我们不预设结论，只承诺方法公开。

| # | 主张 | 检验方式 | 判定 |
|---|---|---|---|
| B1 | **跨架构确定性**：同修订 + 同输入在 Win x64 / Linux x64 / macOS arm64 / WASM 上逐 tick 摘要一致 | 确定性套件：5 个场景 × 10,000 tick × 4 平台 × 3 线程配置 | 任一分叉即失败 |
| B2 | **更少回归**：证据门禁 + 规格消除"修好 A 弄坏 B" | EngineBench 故障注入任务（预埋 2 个隐藏回归）：比较任务结束后隐藏回归通过率、回退率 | 组间差 ≥ 15 个百分点（目标） |
| B3 | **更高首次通过率与更少修复轮次** | 12 个标准任务：首次 `check.run` 全绿比例；平均 `check.run` 次数 | 首次通过率 ≥ 60%（目标） |
| B4 | **更省上下文**：核心工具定义 ≤ 2k tokens；单任务中位输出 token 低于对照 | 计量：固定任务、固定模型下的 tool schema 与总 token | ≤ Talos 公开的默认 42 工具/for-ai 包口径（对照需实测） |
| B5 | **多 Agent 不互相破坏**：两个会话同时改同一场景不同实体全部成功；改同一实体时冲突 100% 被检出且不丢改动 | 并发套件：10 组场景 | 静默覆盖 = 0 |
| B6 | **导出即可联机**：`heph build --target web` 的同一回合与原生引擎会话互通 | 跨端 net-test（浏览器 WASM ↔ 原生） | 分叉 = 0 |
| B7 | **数据不锁定**：任意导出包可用开源解析器读出场景/行为/资产清单 | 开放解析器测试套件 | 通过率 100% |

**不做的比较**：不用"引擎功能条数"、"画质截图投票"、"厂商自测帧率对比"作为卖点。

---

## 6. 我们承认 Talos 更强、且短期不与之正面竞争的方面

| 方面 | 为什么 Talos 领先 | 我们的策略 |
|---|---|---|
| HD 画质上限 | 已有虚拟几何、光追 GI/反射、体积云、FFT 海洋、3,072 光源等已交付或 Beta 的实现与实测数字 | S 档先做到"清晰、稳定、跨平台一致"；HD 只做被基准证明对目标用户有影响的特性 |
| 内容与模板厚度 | 多个展示项目、Kart/FP 模板、7,290 个免费资产、大量指南 | 先做少而精的模板（4 个）与"配方生成"；用 PlayAgent 保证每个模板自检通过 |
| 仿真行业大单交付能力 | 数字孪生插件、海事套件、DIS、教官控制台、90 Hz OpenXR 等已成体系 | 以确定性 + 证据 + 离线为切入口，P3 起与行业集成商合作插件 |
| 品牌与先发 | 已被多家对比文章/指南提及，有实际测试用户 | 用公开基准、开源协议与"可复现"建立技术信任；不烧钱做品牌 |

**一句话**：**Talos 在造"更强的引擎"，我们在造"更可信的 Agent 开发闭环"，并让这个闭环跨平台、可验证、可开放。**

---

## 7. 护城河（为什么难被抄）

1. **证据格式与验证栈的网络效应**：一旦团队用证据包做代码评审、CI 门禁、审计，迁移成本高；规格库（`.hephspec`）随项目积累成为资产。
2. **跨架构确定性内核**：软件数学域 + 调度器 + 跨平台 CI 装甲是一笔前期重投入，后来者需要重做内核而不是加工具。
3. **命令–修订–租约协议**：多 Agent 并发下的正确性靠协议与形式化测试，不是提示词。
4. **开放格式的开发者信任**：第三方工具、插件、CI、解析器围绕规范生长。
5. **基准的公共品属性**：`EngineBench` 成为"Agent 做游戏"的事实度量，定义者定义讨论框架。

---

## 8. 定位风险与反制

| 风险 | 反制 |
|---|---|
| Talos 补齐证据/并发/跨平台，差距缩小 | 我们的优势是协议与内核级选择（软件数学域、命令通道），Talos 受既有架构牵制；持续在基准上迭代并公开 |
| 传统引擎官方 MCP 迅速变强（Unreal/Unity） | 它们的工具是"给编辑器加接口"，验证/确定性/并发不是其核心 KPI；我们服务"没有传统编辑器包袱"的新用户 |
| 用户觉得"可验证"是噱头 | 用 B2/B3 基准与真实 bug 回放演示；把证据做成默认体验（编辑器活动流里直接可见） |
| 定价太低撑不起引擎研发 | 引擎研发成本高；$39 Pro 依赖规模；企业版/培训仿真/团队版贡献主要收入；HD 渲染与企业插件在 P3 后成为溢价点 |
| 模型能力提升后"什么引擎都行" | 模型越强，越需要**确定性、可验证、可并行**的底座；工具面与证据协议的价值不降反升 |
