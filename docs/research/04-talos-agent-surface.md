# 04 · Talos 的 Agent 接口面分析

> 本文只看"给 AI Agent 用的那一层"：MCP 网关、144 个工具怎么组织、Query API、CLI、知识包、错误码与记忆机制。逐条原文目录见附录 A–D。结论用于指导 [agent/01–05](../agent/01-agent-protocol.md) 的设计。

---

## 1. 接入方式

| 项 | 观察 |
|---|---|
| 协议 | MCP over **stdio**（`argus-agent` 可执行文件）；也有 `argus-agent tools` 直接打印 `tools/list` 的返回后退出、`argus-agent tool-arguments` 打印参数详细说明 |
| 安装/连接 | `argus-agent setup` 写项目的 `.mcp.json`（Claude Code 读取）；`argus-agent mcp install --for <claude\|codex\|cursor\|gemini\|grok\|vscode\|other>` 按各助手自己的配置格式写入；其他 MCP 客户端打印配置；连完要重启助手（助手只在启动时读配置） |
| 启动器 | `argus-hub --connect-ai "<folder>" --for <tool>`；`--install --json`、`--install-sample kart-starter --json` |
| 会话重放 | `argus-agent replay`：把录制的助手会话在同一项目上重放，"同样的引擎调用作为同名 Agent 落地" |
| 无编辑器模式 | 工具说明中的 `[editor or disk]`、`[disk (starts an editor)]`、`[editor or service]`、`[disk (with a Ready build)]` 标注了每个工具需要什么运行环境；`editor.start` 可从一个纯磁盘会话启动编辑器并等待其控制端点 |
| 正常运行位置 | 工具既可在 Agent 进程内直接改磁盘修订，也可连接正在运行的编辑器/工作区服务/Play 会话 |

> **【推断】** `argus-agent` 是一个薄网关：把 MCP 调用翻译成工作区服务（修订/构建）、编辑器控制端点、或运行中引擎的 HTTP Query API。文档里 "editor or disk" 的双路径说明它必须同时支持这三种后端。

---

## 2. 工具面结构

### 2.1 总量与层次

- **144 个工具** = 42 个默认工具 + 20 个工具集（102 个，`tools.enable` 按需启用）。
- 官方为其中 14 个工具集标了启用后的 token 估算（约 412–1,836 tokens），说明**上下文预算被当作产品指标管理**。
- 工具按 **43 个命名空间前缀**分布（下表按数量排序，前 20）：

| 前缀 | 数量 | 代表工具 |
|---|---|---|
| `ui` | 12 | `ui.schema` `ui.tree` `ui.push` `ui.input` `ui.theme` `ui.locale` `ui.scale` `ui.viewport` |
| `play` | 11 | `play.start/stop/step/input/capture/query/measure/wait_event/save/roads/desync` |
| `editor` | 9 | `editor.start/state/controls/click/hover/key/type/set/capture` |
| `entity` | 8 | `entity.add/add_behaviour/set_component/reparent/copy/paste/align/fit_proxies` |
| `terrain` | 8 | `terrain.create/apply/edit/ops/stack/sample/preview/stats` |
| `asset` | 7 | `asset.import/place/live/reprocess/fidelity/ruler/derived` |
| `library` | 6 | `library.search/gate/import/process/generate/share` |
| `vfx` | 6 | `vfx.read/describe/patch/report/sheet/explain` |
| `foliage` `profile` `project` | 5 各 | `foliage.*`、`profile.capture/blame/explain/view/diff`、`project.create/open/files/settings.get/set` |
| `critic` `explain` `kit` `material` `scene` `shader` | 4 各 | `critic.check/play/check_ui/selftest`、`explain.*`、`kit.*`、`material.*`、`scene.list/open/read/patch`、`shader.*` |
| `behaviour` `build` `export` `view` | 3 各 | `behaviour.list/read/write`、`build.apply/status/wait`、`export.compose/info/run`、`view.render/compare/inspect` |
| 其余 23 个前缀 | 1–2 各 | `activity` `audio.synth` `bridge.generate` `dress` `example.behaviour` `look.apply` `music.add` `network.grow` `notes.*` `parcels.subdivide` `plugin` `prefab` `revert` `replay.verify` `rig.inspect` `scatter.place` `settlement.generate` `spline.mesh` `tools.enable` `wall.generate` |

### 2.2 默认 42 工具的构成（观察）

| 组 | 工具 | 数量 |
|---|---|---|
| 会话与项目 | `project.create` `project.open` `build.apply` `build.status` `build.wait` `scene.list` `scene.open` `scene.read` `activity` | 9 |
| 场景/实体写入 | `scene.patch` `entity.add` `entity.add_behaviour` `entity.set_component` `entity.reparent` | 5 |
| 行为 | `behaviour.list` `behaviour.read` `behaviour.write` `example.behaviour` | 4 |
| 知识 | `explain.api` `explain.component` `explain.rule` `explain.search` | 4 |
| 记忆 | `notes.read` `notes.append` `revert` | 3 |
| 试玩/观测 | `play.start` `play.stop` `play.step` `play.input` `play.capture` `play.query` `play.wait_event` | 7 |
| 编辑器桥接 | `editor.click` `editor.controls` `editor.start` | 3 |
| 检查 | `critic.check` `critic.play` `critic.check_ui` | 3 |
| UI 读写 | `ui.screens` `ui.tree` | 2 |
| 导出/杂项 | `export.compose` `tools.enable` | 2 |

**【推断】** 默认集刻意覆盖"建项目 → 读/写场景与行为 → 检查 → 试玩 → 看结果 → 查知识 → 记笔记"的最小闭环；编辑器控件类工具只放了 3 个，其余（`editor.capture/hover/key/type/set/state` 与 `entity.copy/paste`）在 `editor` 工具集里；`terrain.*`、`profile.*`、`vfx.*`、`shader.*`、`foliage.*` 等全部按需加载。

### 2.3 工具命名与语义约定（观察）

- **命名**：`命名空间.动词` 或 `命名空间.动词_宾语`；少数无命名空间（`activity`、`dress`、`plugin`、`prefab`、`revert`）；`prefab` 同时是动词与名词（create 子命令 + place）。
- **读/写分离**：`*.read/list/describe/schema/stats/sample` 只读；`*.write/apply/patch/edit/set/add/remove/place/generate/create` 写；`*.check/validate/report/measure/compare/explain/diff` 只分析。
- **写操作的原子性说明写在描述里**：`one undo step`、`ONE undo step, all or nothing`、`one revision (or undo step)`、`ONE change, a whole recipe a call`、`as ONE undo step and revision`。
- **多模式参数**：`plugin`（list/info/add/remove/run/tools…）、`prefab`（create/…）、`profile.capture`（save/list/read/export）用"动作参数"而非多个工具；`project.settings.set` 用 `{field, expect, set}` 三元组做乐观并发与三方合并。
- **输入形式**：大量工具接收"人类可写的自然参数"（名称、路径、米、度）并返回"结构化读数"；`scene.patch` 与 `vfx.patch` 用 RFC 6902 JSON Patch；`road.edit` 用点分路径；`vfx.patch` 的路径支持按名字定位发射器（`/emitters/@smoke/init/life`）。
- **图像输出约定**：`play.capture` 最大 1024 px（除非 `image:false`）；`view.render`/`material.preview`/`shader.preview`/`vfx.sheet`/`foliage.preview`/`kit.sheet` 返回 contact sheet PNG；`editor.capture` 默认显示图像。
- **无 GPU/无窗口优先**：`vfx.report`（"measured with no GPU and no project"）、`shader.measure`（静态开销）、`material.measure`、`terrain.stats/sample`、`road.sample`、`profile.diff`（重放旧捕获）、`critic.play`（无头）。

### 2.4 写路径与事务语义（观察）

| 机制 | 说明 |
|---|---|
| 修订（revision） | `build.status` 返回"最新修订的构建状态：editing, building, checking, ready, failed, superseded；lastReady；pendingExternal"——说明每次写入形成修订并异步经历构建/检查/就绪 |
| 撤销步 | 编辑器会话内每次工具写入对应一个撤销步；`revert` 把"你的某次变更"作为新的 revert 变更撤销 |
| 外部磁盘编辑 | `build.apply`：把外部磁盘编辑提交为修订并等待构建 |
| 全有或全无 | `scene.patch`（非法结果被拒并附契约违规）；`vfx.patch` |
| 并发 | `project.settings.set` 需要运行工作区服务，字段编辑三方合并，每字段 `expect`（期望原值） |
| 缺少的 | 工具描述中未见：`ifRevision`（期望修订）通用参数、`clientOpId` 幂等键、`dryRun`、显式租约/锁、批量多操作事务、证据绑定到修订 |

---

## 3. 验证与测量工具面（Talos 最强的一块）

| 类别 | 工具/端点 | 特点 |
|---|---|---|
| 静态契约 | `critic.check`、`argus validate`、`explain.rule` | 场景文件级；不可达 goal、悬空脚本、无法站立几何；规则码 392 条 |
| UI | `critic.check_ui`、`ui.tree/input/activate/focus/theme/locale/scale/viewport`、`GET /ui/stats` | 跨主题/缩放/语言矩阵；可注入指针/键盘/手柄导航事件；精确读与稳定 id |
| 试玩 | `critic.play`、`critic.selftest`、`play.step/input/measure` | 以真实控制器朝 goal 走；报告卡住/掉出/软锁/导航覆盖；`play.measure` 逐 tick 读字段极值；确定性步进 |
| 感知代理 | `GET /feel`、`play.capture`（overlay）、`view.render`、`GET /frame.png` | 动画状态/姿势、相机近平面临界、玩家是否在视野、声音是否响起等数值；可视叠加层 |
| 视觉比对 | `view.compare`（SSIM/颜色/影调/细节/布局 + 提示）、`asset.fidelity`（轮廓 IoU 等） | 面向"和参考图比"的自动化评分 |
| 材质/着色器 | `material.measure/compare`、`shader.measure/preview` | 对照真实表面测量（albedo/粗糙度/金属度/发光 nits）；静态着色器成本/上限/HD 降级 |
| 特效 | `vfx.report/explain/sheet`、`argus vfx baseline/check/diff` | 无 GPU 的寿命/计数/屏幕尺寸测量；基线容差回归；解释与修复建议 |
| 性能 | `profile.capture/blame/view/diff/explain`、`GET /perf` | 常开飞行记录仪；按行为/阶段/实体/绘制组归因；"原因 + 证据 + 建议 + 预估节省"；Perfetto 导出（脱敏） |
| 确定性 | `replay.verify`、`play.desync`、`argus replay/diff/inputs` | 逐系统哈希；分叉定位到 tick/系统/实体/字段；两份录制对比 |
| 网络 | `argus net-test`、`net-bot`、`net-bridge`、`play.desync` | 一条命令起 relay + 模拟对等端 + 按 tick 输入；负载机器人；外部实体桥接 |
| 导出 | `export.run` | 离屏启动合成后的可执行文件，返回屏幕栈与首帧 PNG |

**设计模式提炼**：
1. **先量后看**：能用数字回答的不用图片（省 token、可进 CI）；图片只在需要"看"时给，并且常是 contact sheet 或带最大尺寸。
2. **解释而不只是报错**：`vfx.explain`、`profile.explain`、`explain.rule` 都输出"原因 + 修复 + 预期收益"。
3. **基线化回归**：`vfx baseline/check`、`view.compare`、`profile.diff`（带噪声带）——把"之前是什么样"变成可执行的回归资产。
4. **探针式规则（`feel/*`）**：把主观手感拆成一串可检测的客观信号（如 `feel/anim-foot-slide`、`feel/camera-clipped`、`feel/audio-jump-silent`、`feel/action-unreachable`——名称见附录 D），属于"Agent 不能看不能听"的补偿。

---

## 4. 感知与 Query API

- **28 个逐条列出的端点**（附录 B），覆盖：实体与场景读取（`/entities`、`/entity/{id}`、`/environment`、`/navmesh`、`/contacts`、`/state`）、运行控制（`/step`、`/time`、`/scene`、`/input`、`/entity/{id}/teleport`、`/environment`）、状态存取（`/snapshot` GET/POST、`/capture`）、观测（`/frame.png`、`/feel`、`/perf`、`/trace`、`/events`、`/console`、`/ui`、`/ui/schema`、`/ui/stats`、`/input`）、世界查询（`/raycast`、`/path`）。
- **语义细节**：`/entities` 返回裸数组，分页元数据放在响应头 `x-argus-total`、`x-argus-next-cursor`；`/ui` 是"精确读取"，接受 `?at=` 并报告回答时的状态，"给按了某物、等了某 tick、再读的 Agent 用"；`POST /step` 一次调用完成"输入 + 若干 tick + 读某实体"；`/trace` 返回冻结的 `Vec<FrameDelta>`。
- **Play 工具与 Query 的分工**：`play.start` 启动最新 Ready 构建；`play.query` 是 Query API 的透传；`play.wait_event` 阻塞等待 `/events` 匹配事件。

---

## 5. 知识与上下文系统

| 组成 | 观察 |
|---|---|
| 单文件包 | `talos-0.8.3-for-ai.md`：102,903 字节、1,346 行，含 144 工具名、47 组件字段、17 个 `ctx` 命名空间脚本 API 列表、规则码（按严重级）、迁移/系列/亮点/已知；开头写明"Generated from the same sources as the agent knowledge pack (pack 140e11531d80). Read it once." |
| 按页 Markdown | 每个文档页有 `.md` 孪生；`llms.txt` 按系列（0.6/0.7/0.8）索引全站页面；"Copy for AI" 按钮 |
| `explain.*` | `explain.api`（符号声明、文档、import 行、使用示例）、`explain.component`（字段、类型、默认值、值域、嵌套类型、拒绝它的规则、合法片段）、`explain.rule`（严重级、触发、指向、是否带修复补丁）、`explain.search`（在规则码/运行时码/组件/API/示例/配方/文档/UI 中按词搜索） |
| 配方与示例 | `example.behaviour`（按意图给最小可编译行为）；`terrain.ops`（算子字段、默认值、影响范围、可运行示例）；`shader.library`（模型、函数、glsl 速查、6 个示例）；`vfx.describe`（每个设置的单位/范围/默认/效果）；`ui.schema` |
| 资源协议 | `argus://docs/...`、`argus://contract/scene` 等；`explain.search` 在"explain 工具与 argus:// 资源"中查找 |
| 工具参数说明 | `argus-agent tool-arguments`："打印每个工具参数的含义，针对工具清单里留白的那些参数" |
| 项目记忆 | `notes.append/read`：为**本项目**记录决定、命名、失败、拒绝含义，供下一个会话读取 |
| 人机边界 | `activity` 的 holds：人的占用；`activity` 以游标返回自某点以来的变更 |
| 一致性缺陷 | 索引 143 vs 包 144 工具；373 vs 392 规则码；`vehicle.assists` 文档与实现漂移 |

**【推断】** Talos 的知识策略是"**大而全的单文件包 + 按名精确查询 + 按页 Markdown 兜底**"。优点是快、离线、零配置；缺点是单文件包 100 KB 对每次会话仍偏大（约 3 万 tokens），且多份产物之间可能出现口径漂移（已观察到 3 例）。

---

## 6. 多 Agent 与协作

- **官方叙事**：多个助手同时工作（0.8.0）；每个助手有自己的视口光标；Agents 列显示谁在改什么；Activity 按 AI 标记；`activity` 工具返回 roster（Agents、人、各自在做什么）、holds、自游标以来的变更、以及"你自己的变更"。
- **未见（推断为缺口）**：会话身份与权限、编辑租约/锁、冲突检测与合并协议、修订级期望值、独立沙箱世界、合并队列、谁有权把修订标为完成。`project.settings.set` 的 `expect` 字段级三方合并是唯一可见的并发原语。
- **人在环**：`/guides/build-a-game-with-claude-code/` 提到 Claude Code 首次使用每个工具要审批（"第一次小改可能要批十次左右"）——这是**客户端**的权限提示，不是引擎自己的策略。

---

## 7. 错误与拒绝体系

| 层 | 数量 | 用途 |
|---|---|---|
| 规则码（静态/批评器） | 392（索引口径；Error 236 / Warning 126 / Info 11，另有 `feel/*` 等 19 条） | 场景/清单/脚本/UI/VFX/材质/地形/植被/聚落契约；消息以代码开头；`explain.rule` 解释并可能带修复补丁 |
| 清单校验诊断 | 50 | `argus.project.json` 校验器 |
| 运行时码 | 525 | HTTP 状态类（`unavailable` 503、`unsupported` 501、`unsupported_media_type` 415）、脚本调用被拒（`vehicle.*`、`ui.*`、`water.*`、`xr.*`、`wheel.*`、`wind.set-invalid`、`world.weather-invalid`、`world-support-invalid`、`views-*`、`web-unsupported` 等） |
| 工具拒绝 | 规则码/运行时码 + 文字原因 | "当动作被拒，助手被告知原因，于是修根因而非猜测" |

按前缀看，规则码最多的领域是 `ui`(26)、`animator`(24)、`vfx`(22)、`licence`(19)、`material`(13)、`prefab`(13)、`feel/anim`(12)、`ocean`(12)、`shader`(11)、`terrain`(11)；运行时码最多的是 `ui`(112)、`render`(53)、`net`(29)、`build`(28)、`animator`(19)、`service`(18)、`terrain`(18)。

**【推断】** 这是个被低估的资产：**把"拒绝"做成可解释、可修复、可搜索的知识**，让 Agent 的错误变成可学习信号。Hephaestus 应继承并加强（例如把规则码、工具错误与"修复补丁"统一在一个可生成注册表里）。

---

## 8. 从 Talos 的 Agent 面学到什么

**直接继承（好设计）**

1. 工具名称以领域前缀 + 动作为主，读写命名可区分；原子性写在契约里。
2. 默认工具集小、领域工具集按需加载，并公开 token 估算。
3. `explain.*` 按名解释 API/组件/规则；"最小可编译示例"（`example.behaviour`）比长文档更有效。
4. 无 GPU / 无头 / 确定性步进 / 感知代理（`/feel`）/ 先测量后看图。
5. 错误以代码开头 + 解释 + 修复补丁 + 文档链接。
6. 项目记忆（notes）与活动流（activity）是低成本、高回报的机制。
7. `scene.patch`（JSON Patch）、`vfx.patch`（按名定位）、`terrain.apply`（整份配方一次调用）这样"事务性批处理"的粒度设定。
8. 把"Agent 会话重放"（`argus-agent replay`）做成原语——天然支持复现、演示与基准。

**必须补强（我们的差异化）**

| 缺口 | Hephaestus 的做法 |
|---|---|
| 检查是可选调用，完成没有客观定义 | Claim + Evidence Bundle 门禁（[agent/03](../agent/03-verification-stack.md)） |
| `editor or disk` 双写路径 | 单一命令通道（Command → Revision），编辑器是客户端（[ADR-0004](../adr/0004-agent-gateway-and-revisions.md)） |
| 写操作缺 `ifRevision` / `dryRun` / 幂等键 | 每个写工具统一信封：`ifRevision`、`dryRun`、`clientOpId`、`intent`（[agent/01](../agent/01-agent-protocol.md)） |
| 并发只有"界面级可见" | 租约、意图、冲突合并、分叉沙箱（[agent/01](../agent/01-agent-protocol.md)） |
| 知识多份产物口径漂移 | 单一宏/注册表生成 Schema、工具、文档、测试；CI 一致性门禁（[agent/04](../agent/04-context-memory-knowledge.md)） |
| 单文件知识包 100 KB + 整体工具面 144 | 核心 30 工具约 2k tokens；资源按需 `heph://` 取用；`session.stats` 计量 |
| 无统一"支出/权限/网络"策略对象 | `heph.policy.json`：能力范围、支出账本、审批令牌、网络白名单（[agent/05](../agent/05-safety-security-governance.md)） |
| 测试未成为项目资产 | `.hephspec.json` + bug 固化 + 自动生成回归（[agent/03](../agent/03-verification-stack.md)） |
| 导出/Web 无法联机、平台不均 | WASM/原生同内核，M0 起跨平台 CI 与导出游戏入网（[architecture/08](../architecture/08-networking.md)） |

---

## 9. 结语

Talos 的 Agent 面是"**广度与贴心**"的典范：几乎每个编辑动作都有工具，每个工具都考虑了无头、无 GPU、token 和可解释性。它没有走到的一步是：**把 Agent 的产出与可验证的事实绑定起来，并让多个 Agent 在同一个项目里安全地并行**。这正是 Hephaestus 的切入点，也是后续 agent/ 五篇文档的主题。
