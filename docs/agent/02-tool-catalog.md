# Agent 02 · 工具目录（核心 30 + 15 工具包 152）

> **182 个工具 = 核心 30（默认常驻）+ 15 个工具包 152（按需经 `tools.enable` 启用）。**
> 版本演进：首版为 12 包 114（合计 144）；2026-12-17 按 [ADR-0008](../adr/0008-xr-spatial-and-threejs-bridge.md)（已接受）合入 [agent/06](06-xr-2d-threejs-agent-tools.md) 的第 13–15 包 `xr`（18）、`2d`（12）、`web`（8），新增 38 个工具；**核心 30 与默认常驻上下文不变**。
> 对比：Talos 0.8.3 为 144 个工具（默认 42 + 20 个工具集 102）——Hephaestus 把"常驻上下文"压到约 1/3，其余全部按需加载；且工具语义统一为"读 / 写（命令信封）/ 运行 / 验证"四类。
> 约定见 §1；所有带副作用工具的**信封元字段**（`ifRevision`, `dryRun`, `clientOpId`, `intent`, `claims`, `note`）见 [agent/01](01-agent-protocol.md) §2，下文不再重复。

---

## 1. 通用约定

- **命名**：`<域>.<动词>`（`entity.set`），动作式工具用 `action` 参数（`lease {action:"acquire"}`）。
- **四类语义**：**读**（只读，无 `ifRevision`）｜**写**（产生修订，返回 [WriteResult](01-agent-protocol.md#3-写入结果writeresult与修订)）｜**运行**（`play.*`、`test.run`、`check.run`、`profile.capture`、`net.test`、`editor.*`、`export.run`，作用于会话世界或工作区，部分产生证据）｜**元**（`tools.enable`、`lease`、`notes.*`）。
- **返回**：成功 `{ok:true, …}`；失败 `{ok:false, error:{code, rule, message, pointer, hint, fix?, docs}}`。列表默认 `detail:"summary"` 分页（`limit`≤200，`nextCursor`）。写工具返回 `next[]` 建议。
- **引用**：实体用 `uid`（`ent_…`）；场景用 `sceneId`（`scene/main` 或 `scenes/main.scene.json`）；组件名 camelCase（`rigidBody`, `collider`, `behaviour`, `vehicle`, `wheel`, `light`, `camera`, `mesh`, `audioSource`, `navAgent`, `uiScreen`…，完整清单在 `heph://schema/components`）。
- **选择器（多工具共用）**：`select: {scene, uids?, tags?, components?, name?, parent?, within?, where?}`；`scene.patch` 用 JSON Pointer/UID 路径（[architecture/12](../architecture/12-data-and-project-format.md) §3）。
- **上下文成本（估算，每工具 schema ≈ tokens）**：核心 30 合计 ≈ **2.1k tokens**；各包见各节标题（含各工具 schema 与包说明，估算值，实际以 `heph-agent --print-tools --tokens` 输出为准）；新增 `xr`/`2d`/`web` 三包合计 ≈ 3.05k tokens，均为按需加载。

### 1.1 核心 30 的工具清单（名称固定）

| # | 工具 | 类 |
|---|---|---|
| 1 | `project.open` | 元 |
| 2 | `project.create` | 元/写 |
| 3 | `project.status` | 读 |
| 4 | `lease` | 元 |
| 5 | `notes.read` | 读 |
| 6 | `notes.append` | 元 |
| 7 | `explain.get` | 读 |
| 8 | `explain.search` | 读 |
| 9 | `scene.list` | 读 |
| 10 | `scene.read` | 读 |
| 11 | `scene.patch` | 写 |
| 12 | `entity.add` | 写 |
| 13 | `entity.remove` | 写 |
| 14 | `entity.set` | 写 |
| 15 | `entity.reparent` | 写 |
| 16 | `behaviour.list` | 读 |
| 17 | `behaviour.read` | 读 |
| 18 | `behaviour.write` | 写 |
| 19 | `play.start` | 运行 |
| 20 | `play.stop` | 运行 |
| 21 | `play.step` | 运行 |
| 22 | `play.input` | 运行 |
| 23 | `play.query` | 运行/读 |
| 24 | `play.capture` | 运行 |
| 25 | `check.run` | 运行 |
| 26 | `test.run` | 运行 |
| 27 | `evidence.get` | 读 |
| 28 | `changes.log` | 读 |
| 29 | `revert` | 写（逆命令） |
| 30 | `tools.enable` | 元 |

---

## 2. 核心 30 详解（≈ 2.1k tokens）

### 2.1 项目与协作（1–8）

| 工具 | 关键参数 | 语义 / 返回 |
|---|---|---|
| `project.open` | `{root?, create?: false}` | 绑定会话到工作区（默认参数 `--project` 或当前目录最近的项目）；返回清单摘要、`revision`、`startScene`、已启用工具包；不存在 → `HEPH-IO-NOT-FOUND` + 建议 `project.create` |
| `project.create` | `{root, name, id?, template?: "empty" \| "platformer_2d" \| "kart" \| "fps" \| "third_person" \| "topdown" \| "ui_app" \| "multiplayer_kart" \| "xr_room" \| "ar_place" \| "threejs_embed", seed?}` | 创建项目（清单、起始场景、模板配方、`tests/smoke.hephspec.json`、`heph.policy.json` 默认、`memory/`）；返回 `project.open` 同构信息 + 初始修订 1。`xr_room`/`ar_place`/`threejs_embed` 模板自带规格与 `heph://recipes/xr-*`（[agent/06](06-xr-2d-threejs-agent-tools.md) §2.6） |
| `project.status` | `{verbose?}` | 只读总览：项目信息、当前 `revision`、`claimsStatus` 汇总（未解除声明数/被反证数）、运行中的 play 会话、租约表、已启用工具包、最近 5 条修订、**`session`**（调用数/token 估算/错误数）、`world` 构建状态、未解决的诊断计数；`verbose` 加：挂起的策略阻断、过期证据列表 |
| `lease` | `{action: "acquire" \| "release" \| "renew" \| "list", scopes?: string[], ttlS?: 300, note?, force?}` | 租约管理（[agent/01](01-agent-protocol.md) §5）；`list` 返回所有会话的租约（持有者、作用域、note、到期）；冲突 → `conflict.lease-held` |
| `notes.read` | `{kind?: "notes" \| "decisions" \| "failures" \| "all", tags?, query?, limit?}` | 读项目记忆（`memory/*.jsonl`，[agent/04](04-context-memory-knowledge.md) §4）：约定、决策、失败账本、当前任务 |
| `notes.append` | `{kind: "note" \| "decision" \| "failure", text, tags?, refs?: [revision\|evidence\|path]}` | 追加记忆（非项目修订，审计留痕）；`failure` 需 `{symptom, cause, fix, refs}`；返回条目 id |
| `explain.get` | `{topic: string, detail?: "summary" \| "full"}` | 按名取解释（`heph://docs/*`、`heph://schema/*`、`heph://recipes/*` 的统一入口）：如 `"component:vehicle"`、`"rule:physics-stack-unstable"`、`"claim:digest.stable"`、`"recipe:kart"`、`"tool:scene.patch"`；未知主题 → 相似主题建议 |
| `explain.search` | `{query, kind?, limit?}` | 全文检索知识包（组件、规则码、配方、工具、指南）；返回标题、`topic` 句柄、摘要片段、token 大小 |

### 2.2 场景与实体（9–15）

| 工具 | 关键参数 | 语义 / 返回 |
|---|---|---|
| `scene.list` | `{tag?, components?, text?}` | 场景列表：id、名称、路径、实体数、标签、是否起始场景、关联 world、最近修改修订 |
| `scene.read` | `{scene, select?, detail?: "summary" \| "full" \| "json", include?: ["environment","instances","scatter","world","meta"], limit?, cursor?}` | 读场景。`summary`（默认）：场景元信息 + 实体紧凑表（uid、name、parent、tags、组件名列表、pos）+ 环境摘要；`select` 过滤；`full`：实体完整组件；`json`：规范文档。大场景分页 |
| `scene.patch` | `{scene, ops: [RFC6902…], ifMatch?: hash, expect?: {path, value}[]}` | 应用 JSON Patch 子集（含 UID 快捷路径）；返回 WriteResult；`test` 失败 → `conflict.value` 且不应用 |
| `entity.add` | `{scene, uid?, name?, parent?, index?, tags?, pos?: [x,y,z], rot?: [x,y,z,w], scale?, components?: {…}, prefab?: "prefab/<name>", overrides?: {…}}` | 新增实体（或从预制体实例化，返回重映射的 UID 表）；`uid` 省略则确定性生成；返回 `{uid, revision, …}`（在 WriteResult 中）；未知组件 → `HEPH-CONTRACT-UNKNOWN-COMPONENT`（带"是否想写"） |
| `entity.remove` | `{scene, uid, recursive?: true}` | 删除实体及子树（UID 进墓碑）；返回被删 UID 列表 |
| `entity.set` | `{scene, uid, component?: string, path?: string, value?: any, expect?: any, fields?: {path: value…}}` | 设置某组件字段（`component` + `path`（组件内相对路径）或 `fields` 批量）；`expect` 条件写（不等于则 `conflict.value`）；`component` 省略且 `path` 以 `transform.` 开头时作用于 transform；未知字段拒绝；返回旧值/新值摘要 |
| `entity.reparent` | `{scene, uid, to: uid \| null, index?}` | 改变父子（保持世界变换或 `keepWorld?: false`）；环检测；被租约触及时检查 `scene:#uid` 与旧/新父的子树作用域 |

### 2.3 脚本（16–18）

| 工具 | 关键参数 | 语义 / 返回 |
|---|---|---|
| `behaviour.list` | `{kind?: "behaviour" \| "system", query?, attachedIn?: scene}` | 列出 behaviours/、systems/、ui/*.tsx 下的源文件：名、路径、导出、参数 schema 摘要、被哪些场景实体引用、编译状态、行数 |
| `behaviour.read` | `{path, range?: [startLine, endLine], includeMeta?: true}` | 读源码（带行号）、返回 `ifHash`（内容哈希，供写入时的乐观并发）、导出参数、诊断 |
| `behaviour.write` | `{path, content?, edits?: [{find, replace, all?}], create?: false, ifHash?, typecheck?: true}` | 整文件写入或**定位替换**（`edits` 在服务端按精确字符串查找替换，失败即不写）；写入路径限 `behaviours/**/*.ts`、`systems/**/*.ts`、`ui/**/*.tsx`、`ui/**/*.css.json`；自动：SWC 编译 + 类型检查（`typecheck` 默认 true）+ 确定性 lint；诊断 error → 拒绝；返回 WriteResult + 编译诊断 |

### 2.4 运行与试玩（19–24）

| 工具 | 关键参数 | 语义 / 返回 |
|---|---|---|
| `play.start` | `{scene?, world?, mode?: "play" \| "simulate", seed?, audio?: "null" \| "device", render?: "auto" \| "refraster" \| "gpu", fork?: {fromRevision?, label?}, isolation?: "sandbox" \| "attached", playId?}` | 启动隔离会话世界（自动获取 `play` 租约）；返回 `playId`、世界摘要、加载诊断（缺失脚本/资产、未构建 world）；`attached` 仅编辑器人类客户端可用 |
| `play.stop` | `{playId?, keep?: "none" \| "spec" \| "replay", specPath?, releaseLease?: true}` | 停止并释放；`keep:"replay"` 写 `.heph/replays/<id>.hreplay` 返回路径；`spec` 生成规格草稿 |
| `play.step` | `{playId?, ticks?: 1, until?: {expr, maxTicks}, inputs?: [{tick, actions}], simulateRender?: false, include?: ["events","digests","contacts"]}` | 推进模拟（暂停态下确定性步进；`until` 条件分批执行，上限 `maxTicks` 默认 3600）；返回新 tick、本批耗时、digest、可选事件列表；运行错误写入 console 计数 |
| `play.input` | `{playId?, player?: "local", actions?: {action: value \| {value, pressed?}}, key?: "space", axis?: [x,y], mouse?: {dx, dy, buttons}, touch?: {id, x, y, down}, script?: [InputFrame…], holdTicks?}` | 注入输入（进入回放）；`script` 一次排入多 tick；返回当前 tick 的 `InputFrame` 与已排队数 |
| `play.query` | `{playId?, query: "entity" \| "entities" \| "expr" \| "contacts" \| "digest" \| "perf" \| "console" \| "events" \| "ai" \| "animator" \| "nav" \| "feel" \| "snapshot", …}` | 读运行世界：`entity {uid}`, `entities {select}`, `expr {expr}`（白名单表达式：`player.pos.x`, `race.state`, `entity("ent_7k3m9q2a").velocity`）, `contacts {uid}`, `digest`（当前/指定 tick）, `perf`（帧/tick 耗时）, `console {since?, level?}`, `events {sinceTick?}`, `ai {uid}`, `animator {uid}`, `nav {from,to}`, `feel {metrics}`；只读不改状态 |
| `play.capture` | `{playId?, camera?: "player" \| "free" \| {pos, lookAt, fov} \| uid, width?, height?, overlays?: ["colliders","navmesh","triggers","lightRanges","perfHeat","grid"], backend?: "auto" \| "gpu" \| "refraster", label?}` | 渲染一帧并返回附件引用 `{imageId, width, height, backend, tick, digest}` + 统计（可见对象、draw call、GPU 估算）；图像在证据中使用；`overlays` 仅调试 |

> **XR 增量（不改工具名，[agent/06](06-xr-2d-threejs-agent-tools.md) §2.6）**：`play.start` 可带 `xr?: {mode, backend?, profile?, refreshHz?, playSpace?, passthrough?}`（等价 `xr.session.start`，返回多 `xrSessionId`）；`play.input` 可带 `xr?: {head?, controllers?, hands?, buttons?}`，`script` 每帧可含 `xr`（进回放）；`play.query` 新增 `query:"xr"`（无会话返回 `{active:false}`）与 `query:"xrComfort"`；`play.capture` 新增 `camera:"xrHead"`、`stereo?: "left" \| "right" \| "sideBySide" \| "topBottom"`。

### 2.5 验证、证据与历史（25–30）

| 工具 | 关键参数 | 语义 / 返回 |
|---|---|---|
| `check.run` | `{profile?: "fast" \| "standard" \| "full" \| "export" \| "world" \| "xr", paths?, scene?, revision?, claimsOf?: "current" \| seq}` | 静态验证：`fast`（schema/引用/类型/确定性 lint）→ `standard`（+Critic 静态 + UI 静态 + 动画/导航/灯光/性能规则）→ `full`（+无头渲染基线与预算，需 GPU 或 refraster；自动包含 XR 静态规则）→ `export`（[architecture/11](../architecture/11-build-export-platforms.md) §3）→ `world`（世界约束）→ `xr`（L0 + `xr-*` 静态规则 + `xr.critic {scope:"scene"}`，< 2 s）；返回问题列表（按严重度、规则码聚合）与本次运行证据 ID；不改项目（可解除 `check.clean` 声明） |
| `test.run` | `{spec?: path, tag?, all?: false, revision?, play?: {render?: …, audio?: …}, timeoutS?, seed?, updateBaselines?: false}` | 运行 `.hephspec.json`/`.hephspec.ts`（在隔离 play 世界或无头模拟中）；每个规格返回通过/失败/步骤报告；失败带首个失败步骤、期望 vs 实际、截图/回放附件；解除 `spec.passes` 并写证据；`updateBaselines` 仅人类角色可用 |
| `evidence.get` | `{revision?, seq?, claimId?, evidenceId?, include?: ["summary","details","images","replay","logs"]}` | 取证据包：修订的声明列表与状态、每条证据的内容（运行配置、环境指纹、指标、附件引用）；`images` 返回附件 id 列表（图像通过 `play.capture` 或证据附件读取，MCP 以 image content 返回） |
| `changes.log` | `{since?, until?, actor?, path?, kind?, tag?, detail?: "summary" \| "full", limit?, cursor?}` | 修订日志（新→旧）；摘要含 seq、actor、intent、changedFiles、claims 计数、evidence 引用、tags；`full` 含 ops 与逆命令 |
| `revert` | `{toSeq, paths?: string[], reason, dryRun?}` | 以逆命令回到 `toSeq` 状态（或指定路径），产生新修订 `revisionKind:"revert"`；需要相应写权限与租约；返回 WriteResult + 被影响声明（旧证据 stale 处理） |
| `tools.enable` | `{enable?: [pack…], disable?: [pack…], list?: true}` | 启用/停用工具包（`world, look, ui, audio, assets, content, perf, measure, gameplay, net, editor, release, xr, 2d, web`）；启用后 `tools/list_changed` 通知（若客户端支持）并更新可用工具；`list` 返回各包工具数、估算 token、启用状态、权限要求；返回 `session` 更新 |

---

## 3. 工具包（15 个，152 工具）

每个包的 schema 只在 `tools.enable` 后进入 `tools/list`。启用包**不**自动授予权限（权限仍由角色与策略决定）；`library.generate`、`export.run`、`plugin` 等受特殊控制的工具在角色不足时即使启用也会拒绝。

**计数总表**（`heph-docs-check` 硬断言的来源；[agent/04](04-context-memory-knowledge.md) §1.2 与 [delivery/02](../delivery/02-engineering-plan.md) §4.3 须同步）：

| # | 包 | 工具数 | ≈ tokens | 节 |
|---|---|---|---|---|
| 1 | `world` | 20 | 1.7k | §3.1 |
| 2 | `look` | 16 | 1.4k | §3.2 |
| 3 | `ui` | 11 | 0.9k | §3.3 |
| 4 | `audio` | 5 | 0.45k | §3.4 |
| 5 | `assets` | 13 | 1.2k | §3.5 |
| 6 | `content` | 11 | 0.8k | §3.6 |
| 7 | `perf` | 7 | 0.65k | §3.7 |
| 8 | `measure` | 6 | 0.65k | §3.8 |
| 9 | `gameplay` | 5 | 0.5k | §3.9 |
| 10 | `net` | 5 | 0.5k | §3.10 |
| 11 | `editor` | 9 | 0.8k | §3.11 |
| 12 | `release` | 6 | 0.55k | §3.12 |
| 13 | `xr` | 18 | 1.5k | §3.13 |
| 14 | `2d` | 12 | 0.9k | §3.14 |
| 15 | `web` | 8 | 0.65k | §3.15 |
| | **包合计** | **152** | | （首版 1–12 合计 114；13–15 新增 38） |
| | **核心 + 包** | **30 + 152 = 182** | | |

### 3.1 `world`（20 工具，≈ 1.7k tokens）— 地形、水、植被、城镇

| 工具 | 一句话 |
|---|---|
| `terrain.create` | 新建地形文件（尺寸、tile、高度范围、初始算子栈）并加入项目/场景 |
| `terrain.apply` | 对现有地形应用一组算子变更（追加/替换顶层算子）并重建受影响 tile |
| `terrain.edit` | 笔刷手工编辑（`brush: raise/lower/smooth/flatten/ridge/erode/paintMaterial`, `center`, `radius`, `strength`, `falloff`）；记为覆盖层 |
| `terrain.stack` | 读/改算子栈：`action: list \| add \| set \| remove \| move \| rewrite` |
| `terrain.sample` | 采样点的高度/法线/坡度/材质/到水面距离 |
| `terrain.preview` | 渲染地形预览（俯视高度图/晕渲/材质图或指定相机）返回图像附件 + 统计 |
| `terrain.stats` | 高度/坡度/材质分布、可行走面积、tile 哈希、与上一修订差异 |
| `water.configure` | 配置水体（湖泊/河/海参数：水位、颜色、透明度、泡沫、流速、风暴等级、岸线） |
| `waterways.configure` | 配置渠道/运河（样条、截面、水位、流速、材质） |
| `foliage.preset` | 读/写植被预设（`action: list \| get \| set`：网格、参数、规则默认值） |
| `foliage.scatter` | 在地形/场景上按遮罩与规则散布植被（种子、密度、规则覆写、排除区） |
| `scatter.props` | 散布道具/岩石/杂物（通用散布：资产列表、分布类型 `random \| cluster \| line \| ring`、对齐地面、尺度范围），并可按查询统计数量 |
| `network.grow` | 程序化生长路网（风格、密度图、主干、边界、种子）→ roads 图层 |
| `parcels.subdivide` | 由路网细分地块（面积、临街、退线、用途）→ parcels |
| `settlement.generate` | 按配方在地块上生成聚落（建筑、街道家具、绿地、标签） |
| `building.generate` | 用建筑套件生成单栋/批量建筑（层数、开间、屋顶、风格、变体） |
| `wall.generate` | 沿样条生成城墙/围墙/护栏（门洞、垛口、拐角、地形贴合） |
| `bridge.generate` | 生成桥梁（跨河/谷/路；arch/beam/suspension/truss；自动落脚、桥面碰撞）。注意：与 `web` 包的 `bridge.*`（Web 桥接）仅前缀相同，语义无关 |
| `spline.mesh` | 样条 + 截面放样为网格（护栏、驳岸、管道、边墙）并存为资产/实体 |
| `road.edit` | 编辑道路：控制点增删改、宽度、路面、检查点、闸门、交叉口；返回穿插与坡度诊断 |

> 世界构建（`world.build`）不是工具：凡改动世界数据/配方的写工具会自动触发受影响图层的增量重建并返回摘要；全量重建用 CLI `heph world build`。配方、溯源与差异用 CLI `heph world diff/trace/recipe list` 或资源 `heph://world/*`。

### 3.2 `look`（16 工具，≈ 1.4k tokens）— 外观、灯光、材质、着色器、VFX、视角

| 工具 | 一句话 |
|---|---|
| `look.apply` | 套用外观预设/风格（`mood: "sunny_day" \| "golden_hour" \| "overcast" \| "night_urban" \| "neon" \| "forest_mist" \| "desert_noon" \| "cozy_indoor"` 等，或项目预置 `looks/*.json`）：批量设置环境、灯、雾、后处理、色调 |
| `environment.set` | 设置环境单例：天空、太阳/月亮、雾、体积雾、风、时间、天气、环境光、后处理默认（AgX、曝光、Bloom、分级） |
| `light.configure` | 配置灯光（太阳/点/聚光/面/矩形；颜色、强度、范围、阴影、温度、IES）；可批量选择 |
| `material.write` | 写入/修改材质（`*.material.json` 或实体材质槽覆写）；写入即编译校验 |
| `material.measure` | 测量材质：GPU 成本分级、变体数、采样数、编译诊断；可指定相机返回缩略图与直方图 |
| `material.preview` | 在探针阵/场景实例上并排渲染材质变体（参数扫描或新旧对比），返回对比图 + 像素差 |
| `shader.write` | 写入/修改 WGSL 着色器（受限前端）；返回编译诊断（文件:行:列） |
| `shader.measure` | 测量着色器：编译期变体、寄存器压力估计、pass 耗时估计、采样数 |
| `shader.preview` | 渲染着色器在标准探针上的结果对比 |
| `vfx.write` | 写粒子/特效定义（发射器、模块栈：形状、速率、生命周期、颜色/大小曲线、材质、灯光、拖尾、子发射器） |
| `vfx.patch` | 对特效做局部补丁（模块/参数/曲线关键点） |
| `vfx.measure` | 测量特效：活跃粒子峰值、overdraw 估计、GPU 时间、对场景帧时间影响 |
| `vfx.preview` | 渲染特效在时间点序列上的帧（可选慢动作参数），返回图像与指标 |
| `view.render` | 以指定相机/时刻/质量渲染一帧（可离屏、可无头），返回 `{imageId, meta, stats}` |
| `view.compare` | 对比两个视角/修订/档位（S vs HD、旧 vs 新、refraster vs GPU）：像素差、结构差（物体 ID）、区域热图 |
| `view.inspect` | 检查视角：可见实体清单、遮挡/视锥统计、相机参数、裁剪、曝光值、贴地误差探针结果 |

### 3.3 `ui`（11 工具，≈ 0.9k tokens）

`ui.schema`、`ui.screens`、`ui.tree`、`ui.input`、`ui.activate`、`ui.focus`、`ui.theme`、`ui.locale`、`ui.scale`、`ui.viewport`、`ui.check` —— 语义见 [architecture/07](../architecture/07-audio-ui-2d-input.md) §2.3。

### 3.4 `audio`（5 工具，≈ 0.45k tokens）

| 工具 | 一句话 |
|---|---|
| `audio.synth` | 写单音合成器定义（振荡器/包络/滤波/LFO/效果），或渲染离线样本 |
| `audio.event.write` | 写/改音频事件（变体、随机、曲线、开关、序列、散射、衰减、字幕） |
| `audio.mixer.set` | 设置总线、效果链、快照、参数默认值；总线图 |
| `audio.measure` | 离线渲染一段会话/场景：响度/峰值/削波/同时发声数/静默缺口/缺失字幕/触发计数 |
| `audio.music.add` | 添加/修改音乐层定义（bpm、小节、层、过渡、状态映射） |

### 3.5 `assets`（13 工具，≈ 1.2k tokens）

`asset.import`、`asset.place`、`asset.reprocess`、`asset.live`、`asset.fidelity`、`asset.ruler`、`rig.inspect`、`library.search`、`library.generate`、`library.process`、`library.import`、`library.share`、`library.gate` —— 语义见 [architecture/09](../architecture/09-asset-pipeline.md) §6。

### 3.6 `content`（11 工具，≈ 0.8k tokens）— 预制体、套件、复制对齐

| 工具 | 一句话 |
|---|---|
| `kit.validate` | 校验建筑/场景套件模块完整性（连接点、材质、碰撞代理、命名） |
| `kit.describe` | 描述套件：模块清单、尺寸、连接点、可组合规则 |
| `kit.sheet` | 渲染套件总览图（各模块并排） |
| `kit.piece` | 写入/替换套件中的单个模块（引用资产 + 元数据） |
| `prefab.create` | 把实体子树或生成结果存为预制体（`prefabs/<name>.prefab.json`） |
| `prefab.place` | 实例化预制体（同 `entity.add prefab:` 的便捷入口，支持批量 `at[]` 与随机旋转/缩放） |
| `entity.copy` | 复制实体子树到剪贴板缓冲（会话级或项目级 `clipboard/`） |
| `entity.paste` | 粘贴（到同场景/其他场景，重映射 UID，可选偏移/保持世界坐标） |
| `entity.fit_proxies` | 为网格/子树生成代理：碰撞体（凸包/盒）、导航贡献、遮挡体、LOD 组，按模式 `collision \| nav \| occluder \| all` |
| `entity.align` | 对齐/分布/吸附到地面/贴墙：`mode: ground \| grid \| edge \| center \| distribute \| snap-normal` |
| `scene.instance_static` | 把选中静态实体转为批量实例（`instances[]`，保留碰撞代理），减小场景体积与绘制调用 |

### 3.7 `perf`（7 工具，≈ 0.65k tokens）

| 工具 | 一句话 |
|---|---|
| `profile.capture` | 捕获一段帧/ tick 的分层耗时（CPU 系统、脚本、GPU pass、内存）为证据；可指定场景、视角、帧数、预热 |
| `profile.blame` | 把热点归因到 pass/材质/实体/脚本/系统（Top-N 表 + 占比） |
| `profile.explain` | 把热点翻译成可行动建议（附规则码、`explain.get` 链接、预期收益量级） |
| `profile.view` | 生成时间线/火焰图视图（图像附件 + 数据） |
| `profile.diff` | 对比两次捕获（回归高亮、阈值判定） |
| `budget.set` | 设定/读取性能预算（帧 ms、GPU ms、内存、draw call、加载时间、tick ms），写入项目策略 |
| `bench.run` | 运行可复现基准场景（固定相机轨迹/输入/种子）并记录为基线或与基线比较 |

### 3.8 `measure`（6 工具，≈ 0.65k tokens）— 手感、回放、确定性测量

| 工具 | 一句话 |
|---|---|
| `play.measure` | 在 play 会话中运行参数化量测（如车速曲线、刹车距离、跳跃高度、帧时间分位）并返回数值 + 曲线数据；可被 `feel.report` 汇总 |
| `road.sample` | 沿道路采样：位置、切线、法线、宽度、表面类型、摩擦、曲率、里程、海拔剖面 |
| `replay.verify` | 校验回放：单份（重放重算 digest 与录制比对）或 `against` 另一份录制/输入日志（两人视角同摘要？）；返回逐段一致性报告与首个分歧 tick |
| `replay.freeze` | 把当前 play 会话/一段 tick 范围冻结为最小 `.hreplay` + 规格草稿（失败场景：把失败状态变为可重复测试） |
| `play.desync` | 离线最小化 desync/失败输入序列（裁剪 tick 与输入，保留分歧），输出最小回放 |
| `feel.report` | 汇总/比较手感指标（`lapTime`, `zeroToHundred`, `stoppingDistance`, `jumpApex`, `airTime`, `steerResponse`, `gripBreakAngle`, `topSpeed`, `cameraLagMs`, `hitstopMs`, `inputToVisibleMs`…）：单次测定或 A/B 对比（基准 vs 候选），输出表格 + 判定 + 证据 |

### 3.9 `gameplay`（5 工具，≈ 0.5k tokens）

| 工具 | 一句话 |
|---|---|
| `npc.author` | 写/改 NPC 规则列表（感知、规则、动作、调参）：`action: create \| setRule \| addRule \| removeRule \| validate` |
| `vehicle.tune` | 调校载具：预设、发动机/变速箱/轮胎/悬挂/空气动力/辅助参数；返回当前值与物理量估计（极速、0-100、抓地极限） |
| `animator.inspect` | 检查动画：状态机结构、过渡、参数、缺失/不可达诊断、当前状态、脚滑估计 |
| `animator.retarget` | 按骨骼映射把动画片段重定向到另一骨架，生成派生资产 + 质量报告 |
| `input.configure` | 写输入动作与绑定（动作定义、键鼠/手柄/触摸预设、死区、重映射档案） |

### 3.10 `net`（5 工具，≈ 0.5k tokens）

`net.test`、`net.relay`、`net.bot`、`net.inspect`、`net.replay_inputs` —— 语义见 [architecture/08](../architecture/08-networking.md) §5。

### 3.11 `editor`（9 工具，≈ 0.8k tokens）

`editor.start`、`editor.state`、`editor.controls`、`editor.click`、`editor.hover`、`editor.key`、`editor.type`、`editor.set`、`editor.capture` —— 语义见 [architecture/10](../architecture/10-editor-workflow.md) §7。**仅当 daemon 以 `--studio` 启动（Studio 可用）时出现在启用列表**；否则 `tools.enable` 返回提示。

### 3.12 `release`（6 工具，≈ 0.55k tokens）

| 工具 | 一句话 |
|---|---|
| `export.info` | 目标矩阵、宿主工具链检测、每个场景的包体/内存估计、不支持特性列表；含 `web-threejs` 行与 XR/WebXR 支持矩阵 |
| `export.run` | 导出：`{target, outDir, profile?, verify?: "smoke" \| "full" \| "off", release?: false, spec?, revision?, xr?}`（`target` 含 `web-threejs`，见 §3.15）；受角色与策略约束；返回 `jobId`（异步）或结果（`queued` 轮询用 `project.status`/`export.info`？——统一：`export.run` 同步等待 ≤ 120 s，否则返回 `jobId`，再次调用 `export.run {jobId}` 查询） |
| `export.compose` | 组合/分包构建（P3）：把多段内容包与运行时组合、设置加载顺序与流式包 |
| `plugin` | 插件管理：`action: list \| info \| enable \| disable \| grant \| revoke`（权限清单显示、需 `maintainer` 才能启用） |
| `settings.get` | 读取项目/用户设置（渲染质量、音频、输入、无障碍、Provider、遥测开关、语言）；敏感值只返回引用名 |
| `settings.set` | 写设置（项目级或用户级；Provider 密钥只能写"keychain 引用"，不能写入明文） |

### 3.13 `xr`（18 工具，≈ 1.5k tokens）— VR / AR / MR 会话、位姿注入、舒适度与 WebXR 验证

> 定位：在**没有任何真实头显**的机器上完成"写 XR 场景 → 注入位姿/手势 → 自动试玩 → 舒适度/帧率 Critic → WebXR 导出验证"闭环；注入的位姿进入 `XRInputFrame`（进哈希与回放，ADR-0008）。默认后端 `simulator`；真实 OpenXR 需策略 `permissions.xr.devices` 允许。完整参数见 [agent/06](06-xr-2d-threejs-agent-tools.md) §2。权限：读/运行类 `playtester`+，写类 `agent`+。

| 工具 | 类 | 一句话 |
|---|---|---|
| `xr.capabilities` | 读 | 探测可用 XR 后端（`simulator`/`openxr`/`webxr`）与设备档案（刷新率、FOV、手部/眼动/透视/锚点/平面能力） |
| `xr.session.start` | 运行 | 在 play 会话上启动 XR 会话（`mode: vr\|ar\|mr`、`profile`、`backend`、`refreshHz`、`playSpace`、`passthrough`）；等价 `play.start {xr}` |
| `xr.session.stop` | 运行 | 结束 XR 会话，可保留回放/证据；返回丢帧与追踪丢失摘要 |
| `xr.session.status` | 读 | 会话状态：刷新率、截止时间、重投影、追踪状态、锚点/平面数、帧时间分位 |
| `xr.headset.profile` | 读/元 | 读取或会话内覆盖头显档案（IPD、眼高、FOV、分辨率、刷新率）；不写项目 |
| `xr.headset.pose` | 运行 | 注入头显位姿（单帧或 `script` 时间线），写入下一 tick 的 `XRInputFrame` |
| `xr.controller.pose` | 运行 | 注入左/右控制器 grip/aim 位姿 |
| `xr.controller.input` | 运行 | 注入按键/轴/触摸；返回采样后的输入片段与模拟器记录的震动请求 |
| `xr.hand.inject` | 运行 | 注入 26 关节手部追踪（OpenXR 命名）或由 `gesture` 确定性合成 |
| `xr.gesture.script` | 运行 | 高层手势/交互宏（`pinchClick`、`grab`、`poke`、`rayClick`、`teleportArc`、`twoHandScale`…）排入多 tick 时间线 |
| `xr.anchor.fixture` | 运行 | 空间锚点夹具（创建/更新/移除/列表/本地"云"存取），不写项目修订 |
| `xr.plane.fixture` | 运行 | AR/MR 平面检测夹具（分类、位姿、尺寸、边界），供 hit-test/遮挡/放置规格使用 |
| `xr.raycast` | 读/运行 | XR 选择射线（与引擎 XR 交互同一实现）；只读，不触发交互 |
| `xr.locom.configure` | 写 | 写 `xr/xr.config.json`：移动/转向方式、vignette、镜头震动策略、阈值档；返回 `WriteResult` |
| `xr.comfort.measure` | 运行 | 脚本化运动下测量峰值加速度/角速度、vection、`comfortScore`，给出判定与证据；解除 `xr.comfort` |
| `xr.frame.measure` | 运行 | XR 帧率/延迟：截止命中率、丢帧、重投影、motion-to-photon、双视图 draw；可解除 `perf.budget.xr` |
| `xr.critic` | 运行/验证 | XR Critic（静态 + 运行态）：产出 `xr-*` 规则问题与修复建议 |
| `xr.webxr.verify` | 运行/验证 | 在无头 Chromium WebXR 模拟或真机上对 `web`/`web-threejs`/URL 跑会话脚本；解除 `webxr.passes` |

新增声明类型：`xr.comfort`、`webxr.passes`（内置声明 14 → 16）；规则码前缀 `xr-*`。

### 3.14 `2d`（12 工具，≈ 0.9k tokens）— 瓦片地图、精灵、像素相机、2D 光照与物理校验

> 定位：只补"2D 专属数据与验证"，不重复 `entity.*`、`behaviour.*`、`input.configure`、`play.*`；数据文件 `tilemaps/*.tilemap.json`、`sprites/*.sprite.json`，组件 `sprite`/`tilemap`/`light2d`/`camera2d`。完整参数见 [agent/06](06-xr-2d-threejs-agent-tools.md) §3。权限：写 `agent`+，读/校验 `observer`+。

| 工具 | 类 | 一句话 |
|---|---|---|
| `tilemap.read` | 读 | 读瓦片地图摘要（图块集、图层、对象层、规则集、统计），可按区域取单元格 |
| `tilemap.paint` | 写 | 绘制/擦除/填充/矩形/直线/自动瓦片；自动同步碰撞层；确定性编码 |
| `tilemap.layer` | 写 | 图层增删改与重排 |
| `tilemap.rules` | 写 | 自动瓦片规则（bitmask/wang）写入、查看与只读模拟 |
| `sprite.write` | 写 | 写精灵定义（clips、nineSlice、anchor、pixelsPerUnit）并校验帧边界 |
| `sprite.atlas` | 运行 | 打包/检查/校验图集（缺帧、重复、越界、出血） |
| `camera2d.configure` | 写 | 像素完美正交相机（orthoHeight、PPU、死区、阻尼、边界、跟随） |
| `light2d.configure` | 写 | 2D 灯与环境光；检查灯数/阴影预算 |
| `layers2d.configure` | 写 | 排序层、Y-sort 与视差背景层 |
| `physics2d.check` | 校验 | 2D 物理一致性（planar 约束、形状退化、瓦片碰撞、单向平台） |
| `pixel.assert` | 运行/读 | 无黄金图的像素级结构断言（整数缩放、像素对齐、网格对齐、PPU 一致、出血） |
| `twod.critic` | 运行/验证 | 2D Critic：`twod-*` 规则 + 运行态像素与 UI 检查 |

规则码前缀 `twod-*`（规则码不接受数字开头，故不用 `2d-*`）。

### 3.15 `web`（8 工具，≈ 0.65k tokens）— Three.js 导出与实时场景同步

> 定位：让 Hephaestus 成为 Three.js 页面的**权威场景源**——导出包（目标 `web-threejs`）或 WebSocket 实时桥（`GET /v1/ws/bridge`，[specs/01](../specs/01-query-api.md) §3.17）；页面只读，`interactive` 模式下仅回传输入帧。运行桥需 daemon；`origins` 受策略 `permissions.bridge.origins` 约束。完整参数见 [agent/06](06-xr-2d-threejs-agent-tools.md) §4；浏览器侧由 `@heph/three-bridge` 消费（[architecture/13](../architecture/13-xr-spatial-and-web-threejs.md) §7）。

| 工具 | 类 | 一句话 |
|---|---|---|
| `threejs.export` | 运行（可选写） | 生成 Three.js 场景包（`heph.manifest.json`、`scenes/`、`materials.json`、`assets/`、`loader.js`）；确定性构建，默认不写项目修订；HTTP 形态 `POST /v1/export/threejs` |
| `threejs.manifest` | 读 | 读取/对比清单：`threeVersion`、`sceneHash`、对象计数、**不支持或降级特性表** |
| `bridge.start` | 运行 | 启动/注册 Web 桥（`mode: sync\|interactive\|mirror`、`topics`、`origins`）；返回 `bridgeId`、`wsUrl` 与一次性票据（可作为给用户的只读观察链接） |
| `bridge.stop` | 运行 | 停止桥并关闭所有连接，返回流量统计 |
| `bridge.status` | 读 | 桥状态：客户端、origin、订阅、滞后修订数、RTT、场景/运行态/XR 序号 |
| `bridge.sync` | 运行 | 主动推送快照或重发增量，可等待客户端 ack |
| `bridge.verify` | 运行/验证 | 要求页面探针回报对象树摘要，与 daemon 快照逐项比对；漂移 → `bridge-scene-desync` |
| `threejs.verify` | 运行/验证 | 在 Node 或无头 Chromium 中加载导出包：校验 `sceneHash`、与 refraster 做结构对比、控制台 0 error；`xr:true` 时追加 `xr.webxr.verify` |

规则码前缀 `threejs-*`、`bridge-*`。导出目标 `web-threejs` 有两种预设：`scene`（默认，渲染互操作包）与 `game`（heph-wasm + 桥的独立网页），见 ADR-0008 R3。

---

## 4. 为什么这样划分（设计理由）

1. **核心 30 覆盖"看项目 → 改数据 → 跑起来 → 查状态 → 拿证据 → 管历史 → 带协作"的完整闭环**，不启用任何工具包即可完成一个小玩法迭代并验证（除了外观/世界等专门域，通过 `explain.*` 与 `heph://` 资源仍可读）。
2. **工具包按领域聚合**：Agent 可只启用当前任务需要的包（例如做 HUD 时 `tools.enable {enable:["ui","look"]}`），每包 ≈ 0.45–1.7k tokens；任务完成后可停用。
3. **写工具数量少**（核心里仅 6 个写工具）且全部共享同一信封与 WriteResult——Agent 学一次即可；领域写工具（`terrain.*`、`material.write`、`library.generate`…）是它们在不同数据域的同构扩展。
4. **每个"写"都有对应的"验证"**：`check.run`、`test.run`、`ui.check`、`audio.measure`、`asset.fidelity`、`profile.*`、`net.test`、`replay.verify`、`feel.report`、`view.compare`、`terrain.stats`/`world` 约束检查——没有只能写不能验的域。
5. **对照 Talos**：Talos 的工具以"域 + 动作"铺开（`terrain.*`, `play.*`, `editor.*`, `world.*`, `vehicle.*`, `ai.*`…），默认 42 个、工具集 20 组；我们的差异不在数量而在：统一信封、`claims`、`next` 提示、`tools.enable` 动态编组、`explain.*` + `heph://` 知识资源、以及 `measure`/`perf`/`release` 这类"证据生产"工具作为一等公民。
6. **为什么新增 `xr`/`2d`/`web` 三包而不并入既有包**：三者是独立呈现域，大多数任务只需其一；并入 `look`/`release` 会把 `look` 撑到 ≈ 18+ 工具、让不做 XR/Web 的会话也为其付 token。独立成包保持"核心 30 不动、新增能力默认不进上下文"（[agent/06](06-xr-2d-threejs-agent-tools.md) §1.2、§8.4 Q1）。每个包仍遵守"每个写都有对应验证"：`xr.critic`/`xr.comfort.measure`/`xr.webxr.verify`、`twod.critic`/`pixel.assert`/`physics2d.check`、`threejs.verify`/`bridge.verify`。
