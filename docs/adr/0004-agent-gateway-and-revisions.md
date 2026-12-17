# ADR-0004 · Agent 网关与不可变修订：一切皆命令

- **状态**：已接受（设计基准）
- **日期**：2026-12-17
- **相关**：[agent/01](../agent/01-agent-protocol.md)、[architecture/10](../architecture/10-editor-workflow.md)、[architecture/12](../architecture/12-data-and-project-format.md) §5

## 背景

- 【观察】Talos 内置 MCP 服务器（`argus-agent`，144 工具，42 默认），Agent 直接调用工具改项目，"每次写入是一个修订/撤销步"，Activity 流可看 diff 与回退；同时文档提到写入可以走"编辑器 or 磁盘"两条路径。多个助手可以同时连接（Agents 列、光标）。
- 直接改文件 + 事后记录的问题：
  1. **并发**：两个 Agent 各读旧文件、各自写回，后写者静默覆盖前者（lost update）；
  2. **幂等**：网络抖动重试可能重复执行（例如重复生成实体）；
  3. **审计**：工具调用与文件变化之间没有统一的事务边界，失败可能留下半成品；
  4. **双路径漂移**：编辑器内部状态与磁盘文件可能不一致；
  5. **撤销粒度**：撤销的是"一步"还是"一个命令"语义模糊。

## 决策

1. **单一写通道：命令**。所有修改（人类编辑器 UI 动作、CLI、MCP 工具、插件、脚本化写入）都表达为命令，经 daemon 的同一入口校验、应用、提交为新修订；没有"绕过命令直接落盘"的合法路径（协议外的磁盘改动被文件监听发现后记为 `kind: "external"` 修订，不丢失）。
2. **不可变修订 + 逆命令**：每次成功写入产生 `rev-NNNNNN.json`（父、actor、intent、ops、inverseOps、treeHash、changedFiles、tombstones、claims），链式哈希、追加式；`undo` 执行逆命令、`revert` 计算到目标状态的逆命令集合——两者都产生**新修订**，历史永不删除。
3. **统一命令信封**：写工具共享元字段 `ifRevision`、`dryRun`、`clientOpId`（幂等键）、`intent`、`claims`、`note`；返回 `WriteResult`（revision、changedFiles、semantic diff、diagnostics、claims、next）。
4. **并发 = 期望修订 + 租约 + 三方语义合并**：
   - `ifRevision` 落后时，以 `base=ifRevision`、`ours=head`、`theirs=apply(base, ops)` 做语义三方合并，不改动者可自动合并；重叠则返回 `conflict.stale` / `conflict.value` / `conflict.ambiguous`，**永不静默覆盖**。
   - `lease` 工具对实体子树/组件/文件/目录/图层/世界/资产/play 会话/全项目获取带 TTL 的租约；他人持有时写入被拒 `conflict.lease-held`；租约是建议性但被强制执行的写锁，读不阻塞。
   - 分叉世界（`play.start {fork}`）供试验，不污染主线。
5. **MCP 网关 `heph-agent`**：stdio JSON-RPC；核心 30 工具默认常驻，12 个工具包 114 工具经 `tools.enable` 延迟暴露；`heph://` 资源 + `explain.*` 按名取知识；建议下一步在 `next[]` 返回；`session` 计量每次返回的 token 估计。
6. **权限在入口统一检查**：角色（observer/playtester/agent/maintainer/admin）来自 `heph.policy.json`；`manual.approval` 只能由人类签发一次性令牌；`heph.policy.json` 的修改本身也是受审计的命令。
7. **写入顺序**：参数 schema → 权限/租约 → 应用 → 领域规则 → 冲突检查 → 原子提交（临时文件 + rename），任何一步失败不产生可见中间状态。

## 后果

**正面**
- 多 Agent/人类并行编辑的失败模式从"静默覆盖"变为"显式冲突 + 合并/重试"（B5）。
- 幂等重试安全（`clientOpId`）；审计完整（谁、为何、改了什么、逆操作是什么）；`revert` 精确且可被撤销。
- 编辑器、CLI、Agent 行为一致：无"双路径"漂移；Activity 流是修订日志的视图。
- 工具面收敛：核心 30 个 schema 约 2k tokens，按需启用包（B4）。

**负面 / 代价**
- daemon 成为必需组件（单进程串行化写入）→ 单实例/工作区，崩溃恢复依赖追加式日志（重放索引到最后一个完整修订）。
- 修订日志与快照占磁盘（`heph gc` 按策略清理快照，保留元数据）；大文件（资产）只存哈希不存内容。
- 三方语义合并需要为每类命令声明"作用路径"（字段/实体/文件），实现复杂度高于覆盖写；无法合并的命令（整文件替换）退化为冲突让 Agent 重读重试。
- 租约增加了 Agent 的心智负担 → 默认不强制（单 Agent 零仪式），多会话/策略要求时才提示获取。
- 每个写工具都必须走信封与校验，早期开发速度略慢。

## 备选方案

| 方案 | 为何不选 |
|---|---|
| 直接写文件 + 文件锁（Talos 的"磁盘"路径近似） | 无事务/幂等/语义合并；失败留半成品；撤销粒度是文件快照而非命令；编辑器状态与磁盘两条真相 |
| 编辑器内存为唯一真相 + 定时存盘 | Agent 无法可靠操作；崩溃丢数据；不 Git 友好；与 ADR-0003 冲突 |
| Git 作为唯一历史（每次写入一次 commit） | Git 适合里程碑，不适合每命令；并发合并语义是文本而非领域；难以在写入前做领域规则与租约；可选导出为 Git（P2）而非替代 |
| 只靠"一次一个 Agent"的互斥锁 | 排除了人类与 Agent 同工、多 Agent 协作的真实场景；锁粒度粗导致长时间阻塞 |
| 无状态 HTTP 工具直接改文件（MCP 常见做法） | 无共享会话/修订/租约语义；多客户端冲突不可见 |

## 备注

- 冲突码、租约作用域语法、角色矩阵见 [agent/01](../agent/01-agent-protocol.md) §5、§10。
- 命令集合由各域工具定义；`ops`/`inverseOps` 的规范编码在实现期随 `heph-format` 规范补充（设计约束：逆命令必须能从修订记录独立执行，不依赖当时内存状态）。
