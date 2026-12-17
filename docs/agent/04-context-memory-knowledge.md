# Agent 04 · 上下文、记忆与知识包

> 【观察】Talos 的 Agent 上下文策略是：144 个工具常驻 + 工具参数 `detail`（summary/full）+ 知识包（0.8.3 文档索引、规则码 392 条、脚本 API 363 条）+ `for-ai` 单文件 Markdown 包（373 条规则码、组件字段、脚本命名空间）+ 指南（guides）+ 运行时错误码 525 条；另有 `argus://` 类资源（模型文档页由源码生成）。见 [research/04](../research/04-talos-agent-surface.md)。
> 【设计】Hephaestus 保留"单一注册表 → 多形态产物"的思路，并增加四件事：**（1）`explain.get/search` 按名取知识**（而不是把大包塞进上下文）；**（2）`heph://` 资源**让支持 MCP 资源的客户端按需拉取；**（3）项目级结构化记忆**（约定 / 决策 / 失败账本）作为跨会话经验；**（4）透明的 token 计量**。

---

## 1. 知识从哪来：单一注册表 → 全部产物

**唯一事实来源**是 `heph-schema` 的类型注册表（Rust 中的 `Registry` 静态构建）：

| 注册内容 | 字段（节选） | 生成物 |
|---|---|---|
| 组件类型 | name, category, fields[{name, type, default, range, unit, doc, sim, stability}], conflictsWith, requires, rules | JSON Schema、TS `.d.ts`、`heph://schema/components/*`、`explain` 条目、文档页 `docs/for-ai/*` |
| 场景/清单/配方类型 | 同构 | 同上 |
| 工具（144） | name, pack, summary, params schema, returns, mutating, permission, examples[] | MCP `tools/list`、`heph://docs/tools/*`、CLI help |
| 脚本 API（`ctx.*`） | namespace, members（签名、doc、sim 安全性） | `.d.ts`、`heph://schema/script/*` |
| 规则码 | id, category, severity, message 模板, hint, fix 能力, examples | `heph://docs/rules/*`、for-ai 模板、`check.run` 输出 |
| 错误码 | code, category, retryable, hint, docs slug | [specs/03-error-codes.md](../specs/03-error-codes.md)（生成） |
| 声明类型 | type, params schema, verifier, docs | `heph://docs/claims/*`、`check`/门禁帮助 |
| 世界算子 / 配方 | op, params, outputs, docs, recipe 定义 | `heph://docs/world/*`、`heph://recipes/world/*` |
| UI 组件与 token | component, props, style props | `heph://schema/ui/*` |
| 指南 | 手写 Markdown（`docs/guides/*.md`），带 id/标题/标签 | `heph://docs/guides/*`、`llms-full.txt` |

**清单（What exists）**由注册表生成，计数量在 CI 中断言；**知识（How to）**由指南与配方（手写）提供。两者用统一的 `topic` 寻址。

### 1.1 生成的文档产物（每次发布构建）

| 产物 | 形态 | 用途 |
|---|---|---|
| `llms.txt` | 索引式短文件（标题 + 一行说明 + 指向各资源/文档的链接） | 支持 llms.txt 约定的客户端/人类 |
| `heph-for-ai.md` | 单文件紧凑包：工具名与一句话、组件与字段表、脚本命名空间成员名、全部规则码按前缀分组、常见错误码；**不含长说明** | 不能使用资源/工具的离线环境；对标 Talos `for-ai`（373 条规则码等） |
| `docs/for-ai/*.md` | 每类一个长文（如 `components.md` 含每字段说明与示例） | 需要细节时按需读取 |
| `heph://*` 资源 | 运行时由 daemon 提供（见 §2） | MCP 客户端按需读取 |
| 编辑器/Studio 帮助 | 同一注册表渲染的 tooltip/检查器文档 | 人类 |

### 1.2 一致性 CI（`heph-docs-check`）

- 每个规则码在源码中使用 → 必须在注册表登记并自动生成文档页；反向：登记的规则必须有至少一个测试 fixture 触发它。
- 每个组件字段在 schema、TS 桩、for-ai 包中同时出现（三处由同一注册表生成，CI 断言数量相等）。
- 工具数量断言：核心 30；包合计 114；各包数 `world 20 / look 16 / ui 11 / audio 5 / assets 13 / content 11 / perf 7 / measure 6 / gameplay 5 / net 5 / editor 9 / release 6`。**任何工具的增删改必须同时更新注册表**（`tools/list` 运行时也来自它）。
- 全部相对 Markdown 链接可解析；文档中的工具名/组件名/规则码被反引号包裹且存在于注册表（对 `docs/for-ai` 与 `heph://docs`）。
- 生成物与提交物无差异（`generated files are up to date`）。

---

## 2. `heph://` 资源

MCP 客户端可通过 `resources/list`（过滤可浏览的合集）与 `resources/read` 获取；未知客户端用 `explain.get` 取得同一内容。所有资源是只读、确定性文本（Markdown/JSON），返回带 `mimeType` 与 `tokens` 估计。

| URI 模式 | 内容 |
|---|---|
| `heph://project/tree` | 项目文件树（路径、类型、大小、哈希、修订；不含 `.heph/`）；支持 `?dir=scenes&depth=2` |
| `heph://project/manifest` | 当前清单（`heph.project.json`） |
| `heph://project/status` | 同 `project.status` 的只读快照 |
| `heph://session/stats` | 会话计量：每工具调用数、返回 token 估计、错误数、截断次数、预算建议 |
| `heph://schema/components` · `heph://schema/components/{name}` | 组件目录 / 单个组件字段（含默认、范围、规则） |
| `heph://schema/types/{namespace}` | 场景/清单/配方类型（`scene`, `manifest`, `world`, `material`, `vfx`, `audioevent`, `animfsm`, `npc`, `ui`, `spec`…） |
| `heph://schema/script/{namespace}` | 脚本 API（`ctx.entity`, `ctx.animator`, `ctx.rng`…）签名与说明 |
| `heph://schema/ui/{components\|tokens\|breakpoints}` | UI 组件/属性/样式/token 键 |
| `heph://schema/tools/{name}` | 工具详细 schema、示例、权限 |
| `heph://schema/claims` | 声明类型目录与参数 |
| `heph://schema/error-codes` | 错误码目录（类别、可重试、提示） |
| `heph://docs/rules/{rule}` | 规则说明：为什么、如何修、示例（正/反） |
| `heph://docs/guides/{id}` | 指南（手写）：`first-game`、`door-and-interaction`、`vehicle-tuning`、`lighting-moods`、`ui-hud`、`multiplayer-rollback`、`world-terrain`、`world-town`、`audio-events`、`determinism`、`shipping`… |
| `heph://docs/claims/{type}` | 如何解除某类声明（需要什么工具、参数、常见失败） |
| `heph://docs/errors/{code}` | 错误码详情（同 `heph://docs/rules` 风格的错误页） |
| `heph://recipes/{name}` | 任务配方（可执行步骤 + 工具调用模板 + 验证）：`kart-prototype`、`platformer-2d`、`fps-arena`、`hud-basic`、`lock-and-key`、`checkpoint-respawn`、`lap-timer`、`ai-guard`、`door-open-close`、`pickup-counter`、`vehicle-physics-fix`… |
| `heph://recipes/world/{name}` | 世界配方说明（`flat_ground`, `coastal_town`, `alpine_lake`…） |
| `heph://world/{layerOrRecipe}` | 当前项目的世界图层/配方摘要（算子栈、哈希、统计） |
| `heph://examples/{name}` | 内置示例片段（behaviour、hephspec、material） |

- 资源内容随注册表/引擎版本发布；项目级资源（`heph://project/*`、`heph://world/*`）由 daemon 按当前修订实时生成。
- 每个资源顶部显示 `tokens≈N` 与 `basis: heph-0.1.0`，让 Agent 预估读取成本。

---

## 3. `explain.get` / `explain.search`：按名取知识

- `explain.get {topic}` 的 topic 语法：`<kind>:<name>`；`kind ∈ {component, type, script, ui, tool, rule, error, claim, guide, recipe, world, example, pattern}`。例：`component:vehicle`、`script:ctx.animator`、`rule:physics-stack-unstable`、`claim:feel.metric`、`recipe:lap-timer`、`guide:first-game`。
- 返回 JSON：`{topic, title, tokens, summary (≤ 120 tokens), body (Markdown), related: [topics], examples_inline: [...], schema?: {...}}`；`detail: "summary"` 只返回 summary+related。
- 未知 topic → `HEPH-CONTRACT-UNKNOWN-TOPIC` + `suggestions`（编辑距离 + 标签匹配，最多 5 条）。
- `explain.search {query, kind?, limit?}`：对标题、标签、摘要、正文做 BM25 检索；返回 `{hits: [{topic, title, snippet, tokens}], total}`；不返回正文，由 Agent 再 `explain.get`。
- **何时用哪个**：已知道具名 → `explain.get`；找东西/规则报错不知所措 → `explain.search`；项目内数据 → 读工具；大段文档 → 资源（如果客户端支持 `resources/read`）。

---

## 4. 两级上下文：摘要 → 展开（summary → expand）

所有返回大对象的工具都遵守同一模式：

| 级别 | 内容 | 默认 |
|---|---|---|
| **摘要**（默认） | 一行人类可读摘要 + 结构化关键字段 + 计数 + 分页游标 + `next` 建议 | ✅ |
| **展开** | `detail:"full"` / `include` / `cursor` 取具体部分 | 按需 |

- 列表返回 `{items, total, nextCursor}`；`nextCursor` 是不透明字符串（内部含查询哈希，客户端原样回传）。
- 文本大字段（源码、日志、diff）按需：`behaviour.read {range}`、`play.query {query:"console", since, level, limit}`。
- `session.tokensReturned` 为结构化估算（按文本字节/4 + JSON 键开销的保守模型，与具体模型无关），Agent 可据此决定是否继续展开。
- 资源 `heph://session/stats` 与 `project.status.session` 给汇总；策略 `context.budgetTokens` 设限后，超限返回会被截断为摘要并置 `truncated: true`（`next` 提示如何分页）。

---

## 5. 项目记忆（结构化、跨会话）

Talos 的"Activity 流"记录了发生过什么；Hephaestus 在此之上让项目**记住结论**：

```
memory/
├─ notes.jsonl       # 约定、背景、当前任务状态（kind: "note" | "convention" | "task"）
├─ decisions.jsonl   # 架构/玩法决策（kind: "decision"）
└─ failures.jsonl    # 失败账本（kind: "failure"）
```

**条目结构**：

```json
{"id":"mem_0a1b2c3d","ts":"2026-12-17T09:10:00Z","author":"agent:claude-code","kind":"convention","text":"所有门的开合角度用 openAngleDeg（度），不要弧度；统一用 @heph/gameplay 的 tweenOpen。","tags":["doors","conventions","ui"],"refs":["rev:118","ev:ev_ab12…"]}
{"id":"mem_4d5e6f70","ts":"2026-12-17T09:40:00Z","author":"agent:claude-code","kind":"failure","symptom":"门在无钥匙时仍打开","cause":"handler 里 unlocked 初始值与条件写反，且未读 ctx.state","fix":"改为先查 ctx.state.unlocked 再判断钥匙；补规格 tests/door_locked.hephspec.json","refs":["rev:124","ev:ev_cd34…","tests/door_locked.hephspec.json"],"tags":["doors","behaviour"]}
{"id":"mem_7g8h9i01","ts":"2026-12-17T09:55:00Z","author":"human:mei","kind":"decision","text":"赛道每圈 3 个检查点，漏过检查点按 +5 秒罚时，不做圈数限制。","tags":["race","design"],"refs":["rev:126"]}
```

- **写入**：`notes.append`（工具）；人类在 Studio 的 Memory 面板写；`kind:"failure"` 需要 `{symptom, cause, fix, refs}`；所有条目追加式，可被 `supersededBy` 标记（不删除）。
- **读取（会话开始协议）**：建议 Agent 在 `project.open` 后立即 `notes.read {kind:"all", limit:50}`（返回按相关性/时间排序的摘要，默认只给约定与最近失败），相关时再 `notes.read {kind:"failures", query:"doors"}`。
- **何时写**：修复一个非平凡 bug 后写 `failure`；做了影响后续工作的决定写 `decision`；发现项目约定写 `note`；**不写**能从代码/git 直接读出的内容、不写逐次操作日志（历史在修订日志里）。
- **跨项目复用**：`@heph/gameplay` 的配方与指南是"通用经验"；项目 `memory/` 是"这个项目的经验"。导出模板（`project.create`）会附带示例 memory 与读取说明。
- **与修订的关系**：memory 不随修订回退（它是学习，不是代码）；但条目带 `refs` 指向修订/证据，过时条目应写新的 `decision` 取代（`supersededBy`）。

---

## 6. 上下文压缩策略（给 Agent/宿主实现的建议，非协议强制）

1. **先地图后细节**：`project.status` → `heph://project/tree`（或 `scene.list`）→ 再读具体文件。
2. **任务配方先行**：不确定步骤时 `explain.get {topic:"recipe:<task>"}`，比逐工具摸索省 token。
3. **每轮只启用需要的工具包**；结束停用。
4. **读用摘要**，写后看 WriteResult 的 `diff.summary` 与 `diagnostics`，不要整文件回读。
5. **验证结果看结构化输出**；截图只在需要视觉判断时请求（图像 token 贵）。
6. **失败先查 `explain.get {topic:"error:<code>"}` 或 `{topic:"rule:<rule>"}`**，再改。
7. **会话结束** `notes.append` 一条 `failure` 或 `decision`（如适用），让下一个会话受益。
8. 用 `heph://session/stats` 自查哪类调用最贵。

---

## 7. 验收

- `heph-docs-check` 全绿：计数、链接、注册表覆盖、生成物一致。
- 资源读取：任意 `heph://schema|docs|recipes/*` 在 daemon 中可在 ≤ 20 ms 返回；未知 URI 返回 `HEPH-CONTRACT-UNKNOWN-TOPIC` + 建议。
- Token 估算：`session.tokensReturned` 对同一响应稳定（相同字节 → 相同值），并与实际客户端计数器同量级（±30%）。
- 记忆：`notes.append`→`notes.read` 往返；`supersededBy` 生效；`memory/*.jsonl` 不进入修订快照（CI 断言）。
