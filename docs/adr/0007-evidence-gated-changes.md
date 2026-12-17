# ADR-0007 · 证据门禁的变更：Claim → Evidence → Gate

- **状态**：已接受（设计基准）
- **日期**：2026-12-17
- **相关**：[agent/01](../agent/01-agent-protocol.md) §4、[agent/03](../agent/03-verification-stack.md)、[product/02](../product/02-competitive-positioning.md)、[delivery/03](../delivery/03-benchmarks-and-evaluation.md) B2/B3

## 背景

- 【观察】Talos 在每次写入后运行 "critic" 检查，并提供自动试玩（按 Goal 顺序、真实控制器）与活动流；其"完成"由 Critic + 试玩 + 用户判断。Critic 与试玩是**工具返回**，不是绑定到修订的、可复算的、受门禁约束的证据。
- 让 Agent 做游戏的核心风险不是"不会写代码"，而是**不知道自己做的东西是不是真的对**：功能实现了一半、改 A 坏 B、画面看起来变了、手感变差了、目标实际不可达——模型却自信地说"已完成"。这是 [product/02](../product/02-competitive-positioning.md) 总结的 Talos 最大缺口 G1/G2/G3/G8 的来源。
- 单纯"更多测试"不够：Agent 可以写一个永远通过的测试、可以改弱已有规格、可以在旧修订上跑测试冒充新修订的证据、可以自报完成。

## 决策

1. **变更携带声明（Claims）**：写命令可附 `claims[]`（如 `spec.passes`、`check.clean`、`play.goal`、`feel.metric`、`perf.budget`、`digest.stable`、`visual.same`、`ui.clean`、`manual.approval` 等）。声明是"改完之后应该成立什么"的机器可判定陈述；可以没有声明（草稿），但草稿不算完成。
2. **验证器解除声明，产出证据包（Evidence Bundle）**：每类声明有固定验证路径（`test.run`、`check.run`、`play.measure`/`feel.report`、`profile.capture`、`replay.verify`、`view.compare`、`ui.check`、`net.test`…）。证据包 `ev_<blake3 hex>` 记录：修订 seq + treeHash、scope（被验证文件）、claimIds、运行配置（seed、render/audio 后端、simContract、引擎构建）、环境指纹、结果、指标、附件（截图/回放/录制/日志）、限制说明、验证器版本，并由 daemon 的工作区密钥 Ed25519 签名。
3. **状态机**：`pending → verified | refuted`；后续修订改变 scope 内文件 → `stale`（否则**继承**：`inheritedFrom`）；人类可 `waived`（带理由）。手写/未签名证据标 `untrusted` 且不解除声明。
4. **门禁（Gate）**：`heph.policy.json` 的 `verification.require` 规定"完成一个修订"所需的声明类型（默认 `check.clean` + `spec.passes`）；`release.require` 规定发布所需（含 `test.run(all)`、`manual.approval` 等）。`project.status`、`export.run {release:true}`、`changes.log` 调用同一门禁实现；未满足 → `HEPH-POLICY-CLAIMS-REQUIRED` / `HEPH-POLICY-RELEASE-BLOCKED`。**Agent 不能自报完成**。
5. **失败固化**：验证失败时冻结回放（`replay.freeze`）生成规格草稿；最小化（`play.desync`）；每个 bug 修复应附"先失败、后通过"的规格（模板与指南约定，策略可强制 `minSpecsPerGameplayChange`）。
6. **反博弈**：
   - 证据由验证器在自己的进程/不可信沙箱中从项目数据重新生成（不接受被验证方提供的截图）；
   - 证据签名 + 审计链；发布可选 `independentVerify` / `twoKey`；
   - `forbidWeakeningTests`：同修订内同时改测试与实现且断言减少/阈值放宽 → `claim-weakened`，需 `manual.approval`；
   - `manual.approval` 只能由人类签发一次性令牌；
   - 预算类声明绑定硬件档（不满足则 `unverified-hardware` 而非通过）；跨架构确定性证据由 CI 农场回填。
7. **无头可验证**：没有 GPU 的 CI 用 `heph-refraster` 出视觉证据（标注 backend），有 GPU 时用真实渲染器；Null 音频后端产生可断言的音频事件日志；PlayAgent 用真实输入通道。
8. **两级策略**：默认轻量（单 Agent 零仪式，核心工具返回 `next` 提示下一步验证），严格策略按项目/团队开启。

## 后果

**正面**
- "完成"有了客观、可复算、与修订绑定的含义；false-done 可被测量并压低（B3、B2）。
- 回归测试与规格随 bug 修复一起沉淀（项目的测试资产随时间增值）。
- 人类审阅的是证据（截图对比、曲线、火焰图、回放）而不是 Agent 的自述；审批只需看 Claim 状态。
- 同一套基础支撑 PlayAgent 试玩、手感调参（`feel.report` A/B）、性能预算、确定性门禁、发布门禁。

**负面 / 代价**
- 验证耗时：完整策略下每次改动都要跑规格（影响图用于缩小集合）；PlayAgent 试玩有成本（时间/token）→ 只在声明要求或 `full` 档运行。
- 证据存储增长（截图/回放/录制）→ `.heph/evidence/` 可配置过期与压缩；发布证据长期保留。
- 声明体系可能被视为繁琐 → 默认轻量、模板自带规格、`next` 引导、`explain.get {topic:"claim:…"}` 解释如何解除。
- 反博弈并不绝对：被验证的规格本身可能写错（断言太弱）→ 规格评审（H2 人工分）、Critic 检查规格质量（如断言恒真 lint）、隐藏检查（EngineBench）；文档明确声明的可信边界。
- PlayAgent 的探索不完备 → 报告必须区分 `reached` / `not-reached` / `blocked`，不把未达目标当作反证。

## 备选方案

| 方案 | 为何不选 |
|---|---|
| 无门禁，Critic/试玩作为工具返回（Talos 现状） | 验证与修订无绑定；证据不可复算/不可继承；"完成"靠自报；无法反博弈 |
| 只靠单元测试（项目自带的 `test` 命令） | 引擎级验证（确定性、性能、视觉、试玩可达、UI 可访问性）不在同一体系；测试可被改弱；缺环境/后端签名 |
| CI 全量门禁（每次写入都跑全部） | 延迟太高；影响图 + 按需声明是折中；CI 农场只承担跨架构等重活 |
| 由第三方云服务做验证与签名 | 违背本地优先/离线可用；信任集中；CI 农场已有自己的签名密钥，无需云依赖 |
| 区块链/不可变账本存证据 | 过度设计；Ed25519 签名 + 链式哈希 + 审计导出已满足防篡改与可审计 |

## 备注

- 声明类型表与状态机见 [agent/01](../agent/01-agent-protocol.md) §4；证据 schema 见 [specs/schemas/evidence.schema.json](../specs/schemas/evidence.schema.json)。
- 策略字段与权限见 [agent/05](../agent/05-safety-security-governance.md) §2–§3。
