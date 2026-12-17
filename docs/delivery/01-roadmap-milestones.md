# 交付 01 · 路线图、里程碑与风险

> 与 [product/01](../product/01-vision-prd.md) §4 的阶段划分一致：**P0 可证明的内核 → P1 垂直切片 → P2 Agent 原生 Beta → P3 规模与 HD → P4 生态**。每个阶段以可检验的**出口条件**结束；出口未达成不进入下一阶段的功能扩张（可以做并行探索，不承诺交付）。
> 工期为**单团队估算**（3–5 名全职工程师 + 1 名设计/技术写作 + 按阶段引入 0.5–1 名美术/TA），以"月"计，从立项算起；包含缓冲但不含不可抗力。请把它当作计划假设而非承诺。

---

## 1. 交付原则

1. **纵切优先**：每个里程碑都有一个"从描述到导出可玩切片"的端到端故事被完整打通（协议 → 写入 → 运行 → 证据 → 修正），而不是先把某一层做到 100%。
2. **每个功能同时交付五件套**：实现 + 注册表登记（schema/规则/工具）+ `explain` 文档 + 正反 fixture + 规格测试。缺任何一件不算完成（CI 门禁）。
3. **门禁先于能力**：验证栈（证据、声明、规格运行器）在功能铺开前先就位——P0 就要能证明"小内核是对的"。
4. **跨平台从第一天**：CI 从 M0 起就构建原生 + WASM-headless 两个目标并比对摘要（哪怕功能很少）。
5. **文档与代码同仓、同步提交**：本仓库的设计文档是实现的入口；实现偏离设计必须先改 ADR/设计文档。
6. **不做的事写清楚**：每个阶段列出"明确不做"，避免范围蔓延。

---

## 2. 里程碑总览

| 里程碑 | 阶段 | 时间 | 一句话 | 关键交付 |
|---|---|---|---|---|
| **M0** | P0 可证明的内核 | 0–3 月 | 无头引擎 + 命令协议 + 证据闭环 | `heph-core`、`heph-sim`（`DF32`、ECS、物理 v0、调度器、digest）、`heph-format/schema/workspace`（修订、租约、三方合并、策略 v0）、`heph-script`（QuickJS-ng、`defineBehaviour`、lint）、`heph-agent`（核心 30 工具 v0）、`heph-verify`（check fast/standard、spec runner、evidence、replay verify）、`heph` CLI、`world`/`look` 等包尚未启用；Win/Linux/WASM-headless CI 确定性矩阵绿色 |
| **M1** | P1 垂直切片 | 3–9 月 | 能玩、能看、能修 | S 档 `heph-render`（wgpu，前向+聚类光、阴影、天空、AgX、后处理）、`heph-refraster`、基础世界（地形 `landform/noise/erosion/pads/layers`、`flat_ground`/`hilly_meadow` 配方）、角色控制器、`.hephspec.json`/`.ts`、PlayAgent v1、`look`/`world`/`ui`/`audio` 包第一批、Studio v0（场景树/检查器/视口/Activity/Play 面板）、热重载、`web` 预览构建（`export.run` debug）、`kart`/`platformer_2d`/`fps` 模板 |
| **M2** | P2 Agent 原生 Beta | 9–18 月 | 完整闭环 + 多 Agent + 导出 | 证据门禁强制化（Claim 全类型）、`measure`/`perf`/`content`/`gameplay`/`net`/`release` 全部 12 包、载具完整（轮胎/传动/辅助/恢复/预设）、船只浮力与海洋、城镇/道路/植被/建筑套件、UI TSX + 批评器矩阵、音频事件/总线/音乐层、动画状态机 + IK + 重定向、资产管线 + 本地库 + `heph-procgen` + Provider/账本/审批、本地化、`windows-x64`/`linux-x64`/`headless` release 导出（含 `--verify`）、`ui` 矩阵、导出后自检、公开 EngineBench 首版结果、公开 Beta（免费）、定价上线 |
| **M3** | P3 规模与 HD | 18–30 月 | 更好看、能联机、能做大 | 回滚多人（`heph-net`：UDP + WebTransport、Relay、MatchPass、checker、`net.test` 矩阵）、导出游戏与 Web 入网、HD 档特性（虚拟几何/GI/RT/体积云/FFT 海洋/局部曝光）逐项带 S 档回退与差异报告、GIS 插件 + 离线数据包、Sequencer、建筑套件完整、布料/破坏评估、Plugins 公共 API v1、企业版功能（组织策略、独立验证、审计导出）、macOS 构建 |
| **M4** | P4 生态（展望） | 30 月+ | 插件与资产市场、在线服务、移动端探索 | 第三方插件目录与签名分发、共享资产库服务、匹配/专用服务器（视需求）、Android/iOS 探索、教学套件 |

**不早于 P3/P4 的明确非目标**：主机平台；Photoreal 级 HD 与 Unreal/Unity HDRP 的全面对比；大规模开放世界流式（> 16 km²）；通用可视化脚本/蓝图；商业级音频中间件替代；云游戏/云编辑器。

---

## 3. 各里程碑的出口条件（Exit Criteria）

> 出口条件是**可测量的**；由交付负责人在里程碑评审会上逐条演示（用 `heph` CLI / Benchmark 记录，而非 PPT）。

### M0（P0，第 3 月）

| # | 条件 | 验证方式 |
|---|---|---|
| M0-1 | `heph new` → 纯文本操作建出一个含脚本行为的场景 → `heph test` 通过；全程无需 Studio | 集成脚本（CI） |
| M0-2 | 同一输入序列在 **win-x64 / linux-x64 / wasm32-headless** 以及 1/4/16 线程下逐 tick digest 完全一致（覆盖刚体堆、角色、脚本 RNG、事件） | `heph determinism run`（CI 矩阵） |
| M0-3 | 修订日志：并发 2 会话对同一场景不同实体写入 100 次无丢失、无静默覆盖；冲突返回 `conflict.*` 且状态不变 | 并发属性测试 |
| M0-4 | `revert` 回到任意历史修订后 treeHash 等于当时 treeHash；撤销全部 = 初始哈希 | 性质测试 |
| M0-5 | 核心 30 工具 `tools/list` 估算 token ≤ 2,400；`session.tokensReturned` 与实际计量同量级 | `heph-agent --print-tools --tokens` 快照 |
| M0-6 | 证据链：手改证据 JSON → 验证拒绝；`check.run`/`test.run` 证据全部带有效签名 | 安全测试 |
| M0-7 | 无 GPU 容器（无网络）中 `heph selftest --quick` 通过 | CI |
| M0-8 | 性能：10,000 动态体简单堆叠的物理 tick ≤ 8 ms（4 核桌面） | `bench run physics_pile` |

### M1（P1，第 9 月）

| # | 条件 | 验证方式 |
|---|---|---|
| M1-1 | 模板 `platformer_2d` 与 `kart` 作为项目创建后，`check.run standard` 0 error、模板自带规格全过、PlayAgent 达成模板目标 | 模板自检 CI |
| M1-2 | 在无 GPU CI 上用 refraster 截出 HUD 与场景基线，`visual.same` 断言通过；在有 GPU 机器上 S 档 1080p 中端独显 ≥ 60 fps（kart 模板赛道） | `view.compare`、`profile.capture` |
| M1-3 | 一次"给门加锁与钥匙"任务（门锁测试变体）由**全新会话的 Agent**在 20 分钟内完成并通过全部声明；同任务人工干预 ≤ 1 次 | 内部试用（n ≥ 10 次运行记录） |
| M1-4 | 修改行为脚本保存后到游戏世界生效 ≤ 500 ms（热重载） | 计时测试 |
| M1-5 | Studio v0 能用 `editor.*` 无头驱动（打开项目→选实体→改位置→撤销）且产生的修订与 MCP 写入同构 | e2e 规格 |
| M1-6 | 第 1 版 EngineBench 的 12 项任务全部可由给定基线 Agent 跑通 ≥ 70%（首次尝试） | EngineBench 报告 |

### M2（P2，第 18 月）

| # | 条件 | 验证方式 |
|---|---|---|
| M2-1 | 策略门禁：未解除声明的修订 `export.run --release` 被拒（`HEPH-POLICY-CLAIMS-REQUIRED`）；`manual.approval` 只能人类解除 | 负例测试 |
| M2-2 | 双 Agent + 1 人类并发编辑同一关卡（租约 + 合并）1 小时无静默覆盖、无丢失；Activity/证据完整 | 并发演练脚本 |
| M2-3 | `windows-x64` 与 `linux-x64` release 导出的 kart 模板：`--verify full` 通过，导出物与编辑器 digest 一致；冷启动 ≤ 1.5 s | CI + 计时 |
| M2-4 | 载具 A/B：同一赛道 `feel.report` 对比"修正前/后"可区分且同种子结果逐位可复现 | 手感基准 |
| M2-5 | 依赖图选择：改 1 个行为文件，`test.run` 选出的规格集 ⊆ 全集的 25% 且不漏检（注入回归 bug 的检出率 100%） | 影响图测试 |
| M2-6 | 资产流程：`library.search` → `library.generate`（本地 procgen，无花费）→ `library.gate` 通过 → 导出含 `ATTRIBUTION.txt`；远程 Provider 在 mock 下走完报价/账本/审批/审核 | 集成测试 |
| M2-7 | UI 批评器在 3 断点 × 3 主题 × 2 语言 × 2 缩放下对模板零 error；人为注入对比度/溢出缺陷全部检出 | 缺陷注入测试 |
| M2-8 | 公开 Beta：≥ 50 个外部用户完成安装与首个项目；崩溃率（会话）< 1%；NPS/满意度基线记录 | Beta 运营数据 |
| M2-9 | 7 项可证伪主张（B1–B7）全部有公开可复现的实验报告 | [delivery/03](03-benchmarks-and-evaluation.md) §5 |

### M3（P3，第 30 月）

| # | 条件 |
|---|---|
| M3-1 | `net.test` 默认矩阵（含 250 ms/5% 丢包抖动）8 玩家 60 tick 全程 0 desync；回滚深度 P99 ≤ 6 tick；原生与 Web 客户端同房间对局通过（`net.test --web`） |
| M3-2 | 每个 HD 特性有 `available` 探测 + S 档回退；`view.compare {S, HD}` 差异报告在 3 个基准场景上生成并入库 |
| M3-3 | GIS 导入：1 个真实 OSM/GeoTIFF 样例（离线包）生成可玩街区，署名文件自动生成，许可门禁通过；无网络构建成功 |
| M3-4 | 插件公共 API v1 冻结；3 个官方插件（procgen、gis、blender-bridge）+ 2 个第三方示例在沙箱与权限模型下通过安全测试套件 |
| M3-5 | 确定性农场：每次 PR 在 4 目标矩阵上比对摘要，误报率（flaky）< 0.5% |
| M3-6 | 大场景基准（`urban_block` 2 km² + 200 动态体 + 8 玩家）tick P95 ≤ 8 ms、帧 GPU ≤ 11 ms（S 档，中端独显） |

### M4（P4，30 月+）

生态指标（非承诺）：插件市场 ≥ 20 个已签名插件；共享资产库；教学课程 ≥ 2 套；移动端可行性报告。

---

## 4. 工作流（Workstreams）与依赖

```
协议/格式 ──▶ 内核(sim) ──▶ 脚本 ──▶ 验证栈 ──▶ Agent 工具/知识
     │             │                       ▲
     └──▶ 工作区/修订 ──▶ daemon ──▶ Studio ─┘
                               │
           渲染 ──▶ 世界生成 ──▶ 资产管线 ──▶ 导出/运行时 ──▶ 网络
```

- **关键路径**：格式与工作区 → sim 内核 → 脚本 → 规格运行器 → PlayAgent → 模板与基准。渲染/世界/资产/网络都可以与关键路径并行，但在 M1 前以"最小可用"为限。
- **耦合点**：`judge` 一个功能的"完成"永远经过 `heph-verify` + 注册表（五件套）。

---

## 5. 风险登记（Top 12）

| # | 风险 | 概率 | 影响 | 缓解 / 早期信号 |
|---|---|---|---|---|
| R1 | **`DF32` 软件浮点性能不足**（物理/大场景 tick 预算） | 中 | 高 | M0 即做定点/软浮点基准；关键路径（物理求解）允许 `Fix32`（Q32.32）与定点向量；shader/表现域不限制；若仍不足，提供"高性能非严格档"（`local`）作为降级而非默认 |
| R2 | **范围过大**（144 工具、两档渲染、世界生成、网络……） | 高 | 高 | 纵切与"明确不做"清单；每阶段出口条件；引擎与工具裁剪（先启用包，后补域） |
| R3 | **PlayAgent 的"目标达成"证据不可靠**（探索不完备、被错误激励） | 中 | 高 | 报告区分 reached / not-reached / blocked；结构化 Goal；失败时冻结回放；不用"覆盖率"代替"可达性"；基准含反例（目标确实不可达时应报 blocked） |
| R4 | **HD 档追不上 Talos/主流引擎的视觉水准** | 高 | 中 | 定位为"够好、可测、够用"的 S 档为主；HD 逐项增量、带回退与差异报告；不把 HD 作为 Beta 卖点 |
| R5 | **跨架构确定性被第三方插件/QuickJS 边界破坏** | 中 | 高 | 插件确定性声明 + 回滚禁用不确定性插件；QuickJS 仅用整数/BigInt/DF32 桥；CI 农场每日全量；desync 最小化进入回归 |
| R6 | **QuickJS-ng 性能或生态限制**（大脚本、缺少某些 TS 特性） | 低中 | 中 | 编译期降级 + 类型检查；指令预算；热点（大量代理）走原生系统；预留"脚本系统 → 原生组件"的优化路径 |
| R7 | **第三方 Asset Provider 的费用/质量/条款不可控** | 中 | 中 | 报价→账本→审批→审核全链；本地 procgen 兜底；Provider 条款 id 随资产记录；熔断与上限 |
| R8 | **用户对"AI 生成资产"的版权与质量顾虑** | 中 | 中 | 来源链记录 `ai` 元数据；审核队列；许可门禁；允许完全不用 AI 生成（本地/手工） |
| R9 | **MCP/客户端生态变化**（工具数量、上下文限制、资源支持不一） | 中 | 中 | 不依赖 Sampling/Elicitation；核心 30 工具不超预算；`heph` CLI 提供非 MCP 路径；客户端配置模板随版本更新 |
| R10 | **团队规模与资金**（30 个月路线图对 3–5 人偏紧） | 高 | 高 | 分阶段融资/收入假设；M2 前以开源 SDK/社区版建立采用；每阶段末重新评估是否延长而非全面赶工 |
| R11 | **证据/声明体系对用户过于繁琐**（仪式感） | 中 | 中 | 默认策略轻量（`check.clean` + `spec.passes`）；单 Agent 单机可零仪式；声明由工具返回的 `next` 引导生成；模板自带规格 |
| R12 | **安全事件**（恶意插件/提示注入导致用户损失） | 低 | 高 | 沙箱与权限清单；默认无网络无遥测；发布/花费需人类审批；安全测试套件进 CI；漏洞响应流程（安全公告渠道、90 天披露） |

---

## 6. 每阶段末的"停止/继续"决策

每个里程碑评审回答三个问题，并记录在 `delivery/decisions-log.md`（实现期新建）：

1. 出口条件是否**全部**由可复现证据支持？（非"基本完成"）
2. 基准指标（[delivery/03](03-benchmarks-and-evaluation.md)）相对上一里程碑是改善还是退化？退化项是否有补救计划？
3. 下一阶段的最高风险是否已有一个**可承受失败的实验**在 M 之前完成？

未通过时：范围不扩大，先补出口条件或调整路线图（并更新本文档）。
