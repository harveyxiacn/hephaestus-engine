# Agent 01 · Agent 协议

> 面向 AI 助手的完整接入协议：传输、会话、命令信封、修订、声明与证据、租约与并发、冲突、分叉世界、错误模型、上下文预算。
> 相关：[agent/02 工具目录](02-tool-catalog.md) · [agent/03 验证栈](03-verification-stack.md) · [agent/04 上下文与记忆](04-context-memory-knowledge.md) · [agent/05 安全治理](05-safety-security-governance.md) · [ADR-0004](../adr/0004-agent-gateway-and-revisions.md) · [ADR-0007](../adr/0007-evidence-gated-changes.md)

---

## 1. 传输与会话

| 项 | 设计 |
|---|---|
| 入口 | `heph-agent`：面向 MCP 客户端的 **stdio** 网关（JSON-RPC 2.0，MCP 协议版本协商，支持 `tools`、`resources`、`resources/read`、`resources/subscribe`、日志通知） |
| 连接方式 | 默认**自带 daemon**：`heph-agent` 启动时若工作区没有运行中的 `heph serve`，则为其拉起一个（单实例/工作区）；`heph serve` 亦可在后台运行供 Studio、CLI、多个 Agent 网关共享同一个 daemon |
| 会话 | 每个 MCP 连接 = 一个**会话**（`ses_` + 8 位 hex），主体 `actor = "agent:<clientInfo.name>"`（取自 MCP 初始化信息）；人类客户端主体 `human:<name>`；插件 `plugin:<id>` |
| 绑定 | 连接后调用 `project.open {root}`（或用启动参数 `--project`）；工作区绑定后作为会话默认项目；一个会话同一时间绑定一个项目（切换即 `project.open`） |
| 身份与授权 | 会话的角色来自 `heph.policy.json` 的 `permissions.roles`（见 §10）；无策略文件时使用内置默认：`agent` 角色（见 §10 模板）。角色不足 → `HEPH-POLICY-DENIED` |
| 并发 | 同一工作区可有任意多个会话；并发的正确性由 §5–§7 保证，不靠"一次只连一个 Agent" |

**MCP 能力**：`tools/list` 只返回**当前会话已启用**的工具（默认：核心 30 个，其中写/重工具按角色裁剪掉无权限项，并在 `tools/list` 的注释里说明）；`tools/call` 返回 `content: [{type:"text", text:"<一行摘要 + 结构化 JSON>"}]` 与 `structuredContent`；列表型结果用 `structuredContent`。**不依赖** MCP Sampling/Elicitation（Agent 侧无需额外能力即可工作）；可选的 `notifications/message` 推送长任务进度。

---

## 2. 命令信封

所有写工具（以及带副作用的执行工具，如 `play.start`/`check.run`/`test.run`）都接受同一组**元字段**（与各自参数并列，放在参数对象顶层，以下划线风格不区分——统一 camelCase）：

```json
{
  "...toolArgs": "…",
  "ifRevision": 122,
  "dryRun": false,
  "clientOpId": "op_8f3c1a2e",
  "intent": "给起始门加上计时：穿过起点开始计时，到终点停表",
  "claims": [
    { "id": "c1", "type": "spec.passes", "spec": "tests/course_timer.hephspec.json" },
    { "id": "c2", "type": "no.console-errors", "during": "spec:c1" },
    { "id": "c3", "type": "digest.stable", "scene": "main", "ticks": 180, "across": ["windows-x64", "web"] }
  ],
  "expect": { "revision": 122 },
  "note": "可选，写给人类/审计的说明"
}
```

| 字段 | 语义 |
|---|---|
| `ifRevision` | **期望的基础修订**。缺省 = 会话上次成功看到的修订（会话当前修订）；`0` 表示"空项目/新项目"。若与 daemon 当前修订不一致 → 尝试**语义三方合并**（§6）或返回 `conflict.stale` |
| `dryRun` | 校验并计算将要发生的变更，但不提交、不产生修订、不占用新修订号；返回与真实写入同构的 `WriteResult`（`status: "dryRun"`） |
| `clientOpId` | 客户端生成的幂等键（建议 `op_` + 随机 hex）。同一会话内相同 `clientOpId` 的重试返回**首次**的结果（即使首次已推进修订）；跨会话不共享。用于网络抖动/超时重试安全 |
| `intent` | 人类可读的意图，写入修订记录、Activity 流、审计日志；用于 Activity 展示与 `changes.log` 检索；不参与逻辑 |
| `claims` | 本次变更**声明**的目标状态（§4）；可以是空数组（纯草稿/探索性修改，按策略可能被标记为"未验证"） |
| `note` | 附加说明 |

**幂等键存储**：修订记录保存 `{sessionId, clientOpId, requestHash, resultRef}`；不同参数但相同 `clientOpId` → `HEPH-CONTRACT-OPID-REUSE`。

---

## 3. 写入结果（WriteResult）与修订

```json
{
  "ok": true,
  "status": "applied",
  "revision": 123,
  "revisionKind": "change",
  "changedFiles": [
    { "path": "scenes/main.scene.json", "op": "patch", "bytesBefore": 5120, "bytesAfter": 5382, "summary": "新增实体 StartGate(ent_g4t7w2m1) 及触发器碰撞体" },
    { "path": "behaviours/course_timer.ts", "op": "add", "bytesAfter": 1840 }
  ],
  "diff": {
    "format": "semantic",
    "summary": "+ 1 实体, + 1 行为, ~ 0 字段",
    "detail": [
      { "ptr": "/entities/ent_g4t7w2m1", "op": "add", "label": "StartGate" }
    ]
  },
  "diagnostics": [
    { "severity": "warning", "code": "HEPH-CONTRACT-UNUSED-PARAM", "message": "行为参数 'penaltyS' 未被任何逻辑读取", "pointer": "behaviours/course_timer.ts#params.penaltyS", "hint": "删除或接入逻辑" }
  ],
  "claims": [
    { "id": "c1", "type": "spec.passes", "status": "pending", "evidence": null },
    { "id": "c2", "type": "no.console-errors", "status": "pending", "evidence": null },
    { "id": "c3", "type": "digest.stable", "status": "pending", "evidence": null }
  ],
  "mergedFrom": null,
  "next": [
    "check.run {profile:'fast'}  // 静态契约与类型检查",
    "test.run {spec:'tests/course_timer.hephspec.json'}  // 解除 c1/c2",
    "explain.get {topic:'claim:digest.stable'}  // 如何解除 c3"
  ],
  "session": { "revision": 123, "tokensReturned": 486 }
}
```

- **`status`**：`applied`（产生新修订）｜`unchanged`（命令合法但结果与当前相同——不产生修订，`revision` 不变）｜`dryRun`｜`queued`（异步长任务，如 `export.run`，返回 `jobId`）。
- **`diff.format`**：`semantic`（面向领域：实体/字段/文件）默认；`json-patch`（RFC 6902）可选（`detail: "patch"` 参数，用于调试或人类审阅）。
- **`diagnostics`**：写入时立即计算的静态诊断（契约、类型、引用、规则），按严重度排序；`error` 级诊断意味着写入**被拒绝**（`ok: false`），不会产生半成品修订。
- **`next`**：建议的下一步工具调用（不超过 5 条），由规则引擎按本次结果生成——这是给 Agent 的"导航提示"，不是必须执行的指令。
- **修订类型** `revisionKind`：`change`（正常写）｜`undo`｜`revert`｜`migrate`｜`external`（协议外文件改动被监听发现）｜`import`（外部导入）｜`auto`（自动生成的后台写入如证据挂接不产生新修订，见下）。
- **证据不产生新修订**：证据包挂接到其对应的修订（`evidence` 字段）与声明上；修订内容哈希 `treeHash` 不因证据变化而变化。

### 3.1 修订的不可变性与历史

- `rev-000123.json` 不可变、链式哈希（父修订 + 前索引哈希）；`changes.log` 工具按 `{since, until, actor, path, kind, tag}` 过滤并分页列出修订（默认只返回摘要：seq、actor、intent、changedFiles 名称、claims 状态计数）。
- `changes.log {seq, detail: "full"}` 返回完整命令 ops 与逆命令引用。
- **`revert`** 工具：`revert {toSeq, reason, dryRun?}` → 计算从当前到 `toSeq` 状态所需的逆命令集合，产生**一个新修订**（`revisionKind: "revert"`，`revertsTo: toSeq`），不删除任何历史。局部回退：`revert {seq: 118, paths: ["scenes/main.scene.json"]}` 只撤销某次修订对某些路径的改动。
- 只追加（append-only）历史文件受写锁保护（跨进程文件锁），所有写入者（daemon 内部串行化）一致。

### 3.2 写入的原子性与校验顺序

1. 解析参数 → JSON Schema 校验（失败 `HEPH-SCHEMA-*`，带 pointer）。
2. 权限与租约检查（`HEPH-POLICY-*` / `conflict.lease-held`）。
3. 读取 `ifRevision` 快照（或当前快照）→ 应用操作 → 得到候选新树。
4. 领域规则检查（引用存在、UID 合法、组件字段范围、类型检查、确定性 lint…）→ `diagnostics`。
5. 若有 `error` → 拒绝（`ok:false`，`error.code = HEPH-CONTRACT-…`，`diagnostics` 全量返回）。
6. 冲突检查（若 `ifRevision` 落后）→ 合并或拒绝。
7. 提交：写新修订 + 快照 + 更新索引 + 物化变更文件（原子替换：写临时文件 + rename）。
8. 挂接 `claims`（状态 `pending`），返回 `WriteResult`。

任何一步失败都不产生可见的中间状态。

---

## 4. 声明（Claim）与证据（Evidence）

**核心思想（[ADR-0007](../adr/0007-evidence-gated-changes.md)）**：Agent 说"我改好了"之前，必须说清楚"好"意味着什么——这就是**声明**；验证栈逐条去解除（discharge）声明，结果是挂到修订上的**证据**。人类用户与策略决定哪些声明是"可完成"的必要条件。

### 4.1 声明类型（内置；项目可经策略要求其中若干）

| type | 参数 | 由什么解除 |
|---|---|---|
| `spec.passes` | `spec`（`.hephspec.json`/`.ts`）, `mode?: "fast" \| "full"` | `test.run` 运行该规格通过 |
| `check.clean` | `profile?: "fast" \| "standard" \| "full"` | `check.run` 无 error 级问题（且无指定级别的 warning） |
| `no.console-errors` | `during`: 关联另一个声明或回放 | 该次运行的控制台无 error |
| `play.goal` | `goal`（自然语言目标或 `goalId`）, `scenario`, `maxSeconds?` | PlayAgent 报告该目标达成（含未卡死/无软锁） |
| `feel.metric` | `metric`（如 `lapTime`、`zeroToHundred`、`jumpApex`、`steerResponse`、`stoppingDistance`）, `op`, `value`, `tolerance` | `feel.report`/`play.measure` 量测值满足比较 |
| `perf.budget` | `scene`, `viewpoint`, `budget`（引用 `budget.set` 或内联 `{frameMs, gpuMs}`） | `profile.capture` 在该视角下帧时间/GPU 时间满足预算 |
| `digest.stable` | `scene`, `ticks`, `across: ["windows-x64","linux-x64","web","wasm-headless"…]` | 各目标重放同输入 digest 一致（CI 农场或本地可用的目标） |
| `replay.same` | `replay`, `against`（另一份录制或基线） | `replay.verify` 报告摘要一致 |
| `visual.same` | `shot`（视角/参数）, `baseline`, `maxDiffPct` | `view.compare` 的 refraster/GPU 像素差在阈值内（结构 + 感知两档） |
| `reachable` | `from`, `to`（点或实体）, `agent?` | 导航可达 +（`mode: "walk"` 时）真实控制器走通 |
| `world.valid` | `recipe` 或 `scene` | `check.run {profile:"world"}`：约束（坡度、穿插、水面出口…）通过 |
| `ui.clean` | `screens?`, `matrix?` | `ui.check` 无 error 级问题 |
| `manual.approval` | `reason` | 人类在 Studio/CLI 审批（`heph approve`），不可由 Agent 自行解除 |
| `custom.<name>` | 项目自定义 | 由项目插件/脚本定义的验证器 |

- **声明可组合为规格**：多数玩法验证写成一个 `.hephspec.json`，声明只需 `spec.passes`。声明类型只是让策略能说"每次改动必须附：1 条规格 + 确定性 + 性能预算"。
- **状态**：`pending`（未验证）→ `verified`（已解除，附证据 ID）｜`refuted`（反证：验证运行失败）｜`stale`（证据针对旧修订；当新修订改变了相关文件时自动失效）｜`waived`（人类豁免，带理由与作者）。整体 `revision.claimsStatus`：`all-verified` / `partial` / `none` / `has-refuted`。
- **策略门禁**（`heph.policy.json`，[agent/05](05-safety-security-governance.md) §3）：`verification.require` 可规定：例如 `["spec.passes", "check.clean"]` 之下才算"完成"；`test.run` 的工具返回与 `evidence.get` 都显示哪些修订因缺少证据而不能被 `export.run {release:true}` 发布。
- `evidence.get {revision | claimId | evidenceId}` 返回完整证据包（见 [agent/03](03-verification-stack.md) §7）。

### 4.2 Claim 生命周期示例

```
entity.set (claims: [c1 spec.passes, c2 perf.budget])         → rev 123, c1=pending, c2=pending
test.run {spec}                                               → c1=verified (ev_ab12…), rev 123 evidence: ev_ab12
profile.capture {budget}                                      → c2=verified (ev_cd34…)
entity.set (另一个文件)                                        → rev 124: c1,c2 若相关文件未变 → 仍 verified（引用同一证据 + 其 treeHash 符合）；若相关 → stale
```

证据对修订的绑定不只是 `revision == seq`：每条证据记录 `{revision, treeHash, scope: [paths]}`；若后续修订未改变该 scope 内文件，证据**继承**（标记 `inheritedFrom`），否则 `stale`。

---

## 5. 租约（Leases）

**问题**：多个 Agent（或 Agent 与人类）同时编辑一个项目时，最容易发生的是"我没看到你的改动就把你覆盖了"。修订 + 期望修订只能做到"检测到冲突"；**租约**让协作可预期：先声明意图范围，再写入。

- **工具**：`lease {action: "acquire" | "release" | "renew" | "list", scopes?, ttlS?, note?, holderNote?, force?}`。
- **作用域语法**：

| 语法 | 覆盖范围 |
|---|---|
| `scene:<sceneId>` | 整个场景文件（`scenes/<id>.scene.json`） |
| `scene:<sceneId>#<uid>` | 某实体及其**子树**（reparent 进出该子树都算触碰） |
| `scene:<sceneId>#<uid>/<component>` | 某实体的某组件（字段级） |
| `file:<path>` | 单个文件（`behaviours/x.ts`、`materials/a.material.json`…） |
| `tree:<dir>/` | 目录前缀（`tree:world/`、`tree:ui/`） |
| `world:<layer>` | 某世界图层（`world:terrain.valley`、`world:roads.kart_track`） |
| `asset:<path>` | 某资产源文件及其导入设置 |
| `play` | 独占运行中的 play 会话（同一世界同一时刻只能有一个"玩家控制者"；默认 `play.start` 自动获取短租约 120 s） |
| `project` | 全项目（仅 `maintainer`+ 角色可获取；用于迁移/批量重构；会阻塞所有其他写租约） |

- **语义**：租约是**建议性但被强制执行**的写锁：任何写命令若触碰了**其他会话**持有的作用域 → 拒绝 `conflict.lease-held`（错误里带持有者会话、角色、`note`、过期时间、作用域交集）。
  - 读操作永远不被阻塞。
  - 同一会话可重入（持有者可写自己的作用域）；租约可嵌套（持有 `scene:main` 覆盖其下实体）。
  - 租约不因会话空闲自动释放：`ttlS` 默认 300，最大 3600，可 `renew`；会话断开/崩溃后到期自动释放；`release` 释放其全部或指定作用域。
  - **不获取租约也能写**（单 Agent 场景零仪式）；但若策略 `verification.requireLeaseFor: ["scene:*"]` 或存在其他活跃会话的写历史，则建议/要求先获取。`lease {action:"list"}` 随时可见。
  - `force: true`：仅 `maintainer`+ 且策略允许 `lease.override` 时可用，强制收回并记录审计（`lease.forced`）。
- **意图广播**：`lease acquire` 的 `note`（"我在改赛道闸门逻辑"）会出现在其他会话的 `lease list`/`project.status` 与 Studio 的 Agents 列，帮助协调。
- **自动租约**：`entity.add`/`scene.patch` 等写入若未持有租约，成功后不会自动获得租约；工具返回的 `next` 会提示"如需继续编辑，`lease acquire scene:main#ent_…`"。`play.start` 例外（自动 `play` 租约）。`behaviour.write` 写入大文件时原子替换整个文件，等价于 `file:<path>` 作用域。

**冲突错误一览**：

| 码 | 含义 | Agent 应做什么 |
|---|---|---|
| `conflict.lease-held` | 作用域被其他会话持有 | 等待/读其 note/协商；或改做别的；不要盲目 force |
| `conflict.stale` | `ifRevision` 落后且无法自动合并（同文件/同字段/整体替换） | `scene.read`/`behaviour.read` 取最新 → 重算意图 → 重试 |
| `conflict.value` | 基于旧值的条件写入失败（`expect`/JSON Patch `test`/`entity.set {expect:…}` 不满足） | 更新期望值或改用 `scene.patch` 精确路径 |
| `conflict.uid` | 提供的 UID 已被占用/墓碑 | 换 UID 或不传由引擎生成 |
| `conflict.ambiguous` | 三方合并时同一字段两侧都改 | 人工/Agent 读两侧 diff 后显式选择 |

---

## 6. 并发与三方语义合并

当 `ifRevision < head` 时，daemon 以 `base = snapshot(ifRevision)`、`ours = snapshot(head)`、`theirs = apply(base, ops)` 做**语义三方合并**：

- **可自动合并**：命令改动的目标路径在 `base → head` 之间未变（按内容哈希比较该字段/实体的序列化值）。结果 = `head` 上重新应用 ops；新修订 `mergedFrom: {baseRevision: ifRevision, headAtMerge: head}`；返回里 `status: "applied"`, `merged: true`。
- **不可自动合并**：同路径两侧都变（或命令是整文件/整数组替换且该文件已变）→ 拒绝 `conflict.stale`（或 `conflict.value` / `conflict.ambiguous`），返回 `conflict` 详情：`{ path, baseValue, oursValue, theirsValue }` 摘要 + 提示（"重新读取后再应用；或改用字段级 entity.set"）。
- **永不静默覆盖**：任何情况下不会出现"以旧快照整体写回"。
- `dryRun` 也执行合并检查并报告 `wouldConflict`。
- **文件级写入（`behaviour.write` 等）**：请求携带 `ifHash`（写入前读到的文件内容哈希，可由 `behaviour.read` 返回）或依赖 `ifRevision`：若文件在 `base → head` 未变则通过；否则 `conflict.stale`。

---

## 7. 分叉世界与沙箱（Forked Worlds）

- `play.start {scene, mode?: "play" | "simulate", fork?: {fromRevision?: n, label?: "try-a"}}`：在**隔离世界**中运行——世界状态从修订快照加载到内存并复制，试玩期间对世界的任何修改（debug patch、生成、销毁）不写项目文件；`play.stop {keep?: "none" | "spec" | "replay"}` 决定留下什么。
- **多个分叉并行**：`play.start` 可同时开多个会话世界（`playId` 标识，默认 `play` 最近一个；`play.*` 工具接受 `playId`）。这允许"A/B 两个 Agent 各自试验不同改法，用同一规格与 `feel.report` 比较"，而不污染主线。
- **分叉用于危险实验**：`revert`/`check.run`/`export.run` 不会在分叉世界执行；`fork` 的底层机制与回滚快照相同（[architecture/02](../architecture/02-deterministic-kernel.md) §7）。
- 分叉世界可导出为 `replay.freeze` 或作为证据附件；若想把分叉中的修改带回主线，走正常写命令（在主线重新应用）。

---

## 8. 错误模型

所有工具失败返回统一的错误对象（`ok: false` + `error`，同时 MCP 层 `isError: true`，但**不要**用 MCP 协议错误表示业务失败，以便 Agent 读到结构化内容）：

```json
{
  "ok": false,
  "error": {
    "code": "HEPH-CONTRACT-UNKNOWN-COMPONENT",
    "rule": "schema.unknown-component",
    "category": "contract",
    "message": "实体 ent_7k3m9q2a 使用了未注册的组件 'vehcle'",
    "pointer": "scenes/main.scene.json#/entities/ent_7k3m9q2a/components/vehcle",
    "hint": "是否想写 'vehicle'？",
    "fix": { "kind": "rename", "from": "vehcle", "to": "vehicle" },
    "docs": ["heph://schema/components/vehicle", "heph://docs/rules/schema.unknown-component"],
    "retryable": false
  }
}
```

- **类别**：`contract`（schema/引用/类型/确定性 lint）、`build`（编译/类型检查/着色器）、`play`（运行期/试玩/超时）、`policy`（权限/花费/审批/许可）、`conflict`（§5 表）、`io`（文件/磁盘/锁）、`internal`（引擎缺陷；附 `incidentId` 与日志位置）。
- **`retryable: true`** 用于暂时性错误（锁忙、daemon 重启中、任务队列满）并带 `retryAfterMs`。
- **`docs`** 指向 `heph://docs/rules/<rule>`（每条规则码一页文档，由注册表生成）。
- 完整码表见 [specs/03-error-codes.md](../specs/03-error-codes.md)；规则码命名 `domain-kebab-case`，工具错误码 `HEPH-<CATEGORY>-<NAME>`。
- **诊断（diagnostics）** 与错误对象同构但非致命，`severity: "error" | "warning" | "info"`。

---

## 9. 上下文预算与 `session` 反馈

- 每个工具返回都带 `session: {revision, tokensReturned, contextBudget?}`；`project.status` 返回 `session` 段（调用次数、按工具汇总的返回 token 估计、错误计数、当前租约、当前修订、上下文提示）。
- **资源 `heph://session/stats`**：完整统计（每工具调用数/平均与累计 token、前 10 大返回、被截断次数、剩余预算建议）。
- **两级返回**：列表/读取类工具默认 `detail: "summary"`（摘要 + 分页游标 `nextCursor`，每页默认 50 项、上限 200）；`detail: "full"` 仅在明确请求时返回大对象。`scene.read` 默认返回结构摘要 + 实体的紧凑表，不是整个 JSON；需要完整字段时 `scene.read {uid, detail:"full"}` 或 `scene.patch` 读回。
- **预算策略**：`heph.policy.json` 的 `context.budgetTokens`（默认不限制；可设单次响应上限使超限返回被截断并附 `nextCursor`）；daemon 不猜测模型上下文窗口，只做**透明计量**与**按需展开**。

---

## 10. 权限角色模板（默认，可被 `heph.policy.json` 覆盖）

| 角色 | 读 | 写（项目/场景/脚本） | play / check / test | export.run | policy / plugins / spend |
|---|---|---|---|---|---|
| `observer` | ✅ | ❌ | ❌（可 `check.run` 只读） | ❌ | ❌ |
| `playtester` | ✅ | ❌ | ✅（play、test、check） | ❌ | ❌ |
| `agent`（默认 Agent） | ✅ | ✅（需 respect 租约） | ✅ | `export.run` 仅 `debug`/非发布 | ❌ |
| `maintainer` | ✅ | ✅（可 `force` 租约） | ✅ | ✅（可 `release: true`） | 可改 `heph.policy.json`、启用插件（白名单内） |
| `admin` | ✅ | ✅ | ✅ | ✅ | ✅（含审批令牌签发） |

- 角色在 `heph.policy.json` 中按主体映射：`{"permissions": {"roles": {"agent:claude-code": "agent", "agent:ci-bot": "playtester", "human:mei": "admin"}}}`；未匹配主体使用 `default`（默认 `agent`）。
- 工具级的细粒度覆盖：`{"permissions": {"allow": ["library.generate"], "deny": ["plugin"], "spend": {...}}}`。
- **人类永远保留最终权力**：`manual.approval` 声明只能由人类解除；`revert` 人类客户端随时可用；`heph.policy.json` 的修改需要 `maintainer` 以上并记入审计。

---

## 11. 一次完整交互（时序）

```
Agent(MCP client)                heph-agent                daemon                        验证栈
     │ tools/call scene.read ──────▶│ JSON-RPC ─────────────▶│ 读快照 → 紧凑表                 │
     │◀─────────────────────────────│◀───────────────────────│ rev 122                       │
     │ tools/call lease acquire ───▶│───────────────────────▶│ 租约 scene:main#ent_…          │
     │ tools/call entity.set ──────▶│ ifRevision 122, claims:[c1,c2] ─▶ 校验→应用→rev 123(c1,c2 pending)
     │◀─ WriteResult{rev 123, next:[test.run, profile.capture]}
     │ tools/call test.run ────────▶│ spec ──────────────────▶│ 运行规格（无头 play 会话）──────▶ c1 verified (ev_…)
     │ tools/call profile.capture ─▶│ budget ────────────────▶│ 捕获帧时间 ───────────────────▶ c2 verified (ev_…)
     │ tools/call export.run ──────▶│ target web, verify ────▶│ 检查 claims 全部 verified → 打包 → 自检 → 标签 export/web/4
     │ tools/call changes.log ─────▶│ 列出 rev 123..124 + 证据引用
```

---

## 12. 设计依据（为什么不是 Talos 的做法）

| Talos 0.8.3 的做法（观察） | 本协议的变化（设计） |
|---|---|
| 工具直接改项目，每次写入是一个修订/撤销步；Activity 可查看与回退 | 写命令带 `ifRevision`/`dryRun`/`clientOpId`/`intent`/`claims`；**不可变修订** + 逆命令；回退产生新修订 |
| "完成"由 Critic + 试玩 + 用户判断 | **声明—证据门禁**：未解除的声明不能被算作完成；策略可强制 |
| 没有租约/期望修订/合并的公开机制；多 Agent 靠"同时工作 + 光标 + Activity" | 租约 + 期望修订 + 三方语义合并 + 冲突码 + 分叉世界 + 意图广播 |
| 144 个工具常驻；上下文靠 `detail` 参数与分页 | 核心 30 + 按需 12 包；`heph://session/stats` 透明计量；`next` 导航提示；`explain.*` 按名取知识 |
| 写入路径含"编辑器 or 磁盘"双路径 | 单一命令通道（人类编辑器、CLI、Agent、插件同一协议）；协议外文件改动被监听并记为 `external` 修订 |
