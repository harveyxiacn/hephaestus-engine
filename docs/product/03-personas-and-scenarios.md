# 用户画像与端到端剧本

> 剧本用于检验设计是否自洽，**不是已运行的通话记录**。其中出现的工具名、端点、命令均为 [agent/02](../agent/02-tool-catalog.md)、[specs/](../specs/01-query-api.md) 中定义的设计接口。

---

## 1. 五个用户画像

### P1 · 独立开发者 "林"（AI 编程助手重度用户）

- 28 岁，做过几个网页/小工具，会用 Claude Code；没学过 Unity，试着看过 Unreal 教程后放弃。
- 设备：一台 Windows 台式（RTX 3060）+ 一台 MacBook。
- 目标：花一个周末做出能发给朋友玩的 3D 小游戏（跑酷/卡丁车/第一人称收集）。
- 痛点：AI 写得出代码，但"没有场景、没有碰撞、没有镜头、跑不起来、出 bug 看不出来"。
- 关键诉求：**一句话 → 能玩**；改坏了能回退；不学新编辑器也能看懂发生了什么。
- 成功画面：周日晚把 `.exe` 和网页链接发到群里，朋友直接玩。

### P2 · 小型工作室技术负责人 "周"

- 35 岁，6 人团队，做风格化 3D 独立游戏；用过 Unity/Godot；团队里 3 个人用 Claude Code/Codex 写玩法代码。
- 痛点：场景文件冲突、美术/程序/策划的修改互相覆盖；回归靠人肉；性能问题靠猜；CI 跑不了"游戏有没有被改坏"。
- 关键诉求：**Agent 的改动可审计、可合并、可回归**；CI 上有确定性门禁；渲染在 Linux/Windows 上一致。
- 成功画面：三个 Agent 并行做"新武器/新关卡/性能优化"，合并零覆盖；PR 附带证据包；回归套件在 CI 上拦截一次隐藏破坏。

### P3 · 培训仿真内容工程师 "王"

- 40 岁，为应急/驾驶培训机构做课件；现有的引擎方案回放不可靠、每次跑出来不一样，验收靠录屏。
- 关键诉求：**可复现、可倒回、可审计**；离线部署；事件/评分卡；教官能在运行中注入事件。
- 成功画面：一次事故演练录制后，任意时刻倒回重新分支；每个学员的操作回放逐秒校验一致；验收报告附证据包。

### P4 · Agent 平台工程师 "Alex"

- 在某个编码 Agent 产品团队，想把"游戏开发"作为垂直场景接入。
- 关键诉求：标准 MCP、稳定的工具契约、可编程的权限与支出控制、可重复的评测、能把引擎嵌进自己的沙箱/CI。
- 成功画面：用同一套 MCP 客户端接上 `heph-agent`，在 30 个任务的 EngineBench 上跑分并出报告。

### P5 · 教师/学生 "陈"

- 在大学教游戏设计导论；机房电脑配置一般，没有管理员权限装大型引擎。
- 关键诉求：浏览器里能打开、能改、能运行；作业可提交、可互相评审；不花钱。
- 成功画面：用 Web 版 Studio 打开课程模板，改场景与行为，导出 Web 链接交作业；老师用 PlayAgent 自动检查基本可玩性。

---

## 2. 剧本 A：周日晚上的卡丁车（画像 P1）

**初始状态**：空文件夹 `kart-night/`；用户已按 `heph-agent setup` 把 MCP 配置写入 Claude Code（或 Codex/Cursor）。

| 步骤 | 谁 | 发生什么（设计） |
|---|---|---|
| 1 | 用户 | "做一个小的卡丁车赛：湖边一圈赛道，三圈，屏幕上有圈速，卡丁车能漂移，方向键或手柄控制，结束时显示最佳圈速。" |
| 2 | Agent | `explain.search("kart vehicle drift presets")` → 得到 `vehicle` 预设名、`@heph/gameplay` 的 `race` 积木、`terrain`/`water` 配方示例 → `project.create {template: "kart-starter", name: "kart-night"}`（P1 模板；P0 阶段用 `empty` 模板逐步搭） |
| 3 | Agent | `tools.enable ["world", "content"]`；`terrain.apply` 设定湖泊 + 环形地形；`look.apply {preset: "sunny-midday"}` |
| 4 | Agent | `road.edit` 写闭环 `.road.json` 路径；`entity.add` 赛车实体并 `entity.set` 加 `vehicle`（drifting 预设）、`controller`（手柄/键盘）；`entity.add` 3 个 `goal`（检查点） |
| 5 | Agent | `behaviour.write` 写 `race.ts`（用 `ctx.road`/`ctx.time`/`ctx.ui` 推送 HUD 状态）与 `hud.tsx` 屏幕（圈速/最佳圈/倒计时）；启动 `play.start` → `check.run {profile: "fast"}`：类型检查、契约、可达性、`ui` 布局检查 |
| 6 | Agent | `check.run {profile: "standard"}` 含 PlayAgent：自动跑一圈（或若赛道太难，PlayAgent 报告"检查点 2 在 180 秒内不可达 + 卡在弯道内墙"）→ Agent 调 `road.edit` 加宽弯道、`vehicle` 降漂移角 → `check.run` 复跑 |
| 7 | 用户 | 在 Studio 里按 Play，觉得"漂移太滑"。说："转弯太飘了。" |
| 8 | Agent | `play.measure` 读取漂移时侧滑角/轮胎抓地参数与输入响应；`entity.set` 改 `vehicle.tyres.muLat`/`steer`；`check.run {profile: "fast"}`；在证据里附"手感指标对比（响应对齐、侧滑角下降 18%）" |
| 9 | Agent | `changes.log` 显示 9 条变更，每条有作者、意图、声明状态（discharged / unverified）与证据 id；用户点开 diff 满意后 `revert` 掉一次不满意的大改动 |
| 10 | 用户 | "导出 Windows 版和网页版。" → `export.info`/`export.run`（离屏启动、首帧 PNG、屏幕栈）→ 双击 `kart-night.exe` 或打开 `dist/web/index.html` 分享 |

**剧本中体现的设计点**：PlayAgent 先于用户发现"不可达检查点"；`check.run` 的证据挂在修订上；手感改动用数字说明；回退是一次新命令而不是重写历史。

---

## 3. 剧本 B："同一扇坏门"——用 Hephaestus 重做 Talos 的公开测试

> Talos 的 `/guides/choosing-an-ai-game-engine/` 给了一个跨引擎测试：房间 + 钥匙 + 上锁的门，故意埋一个"没钥匙也能开门"的 bug；同一个助手、同一时限，要求复现两条路径、修规则不改布局、从新起点重放并给 diff。评分项：Reproduction（从运行中的游戏取观察）、Review（改了哪些文件）、Regression（有钥匙仍能过）、Recovery（撤销修改后故障回归）。我们把它变成 Hephaestus 的规格：**Bug 优先固化成 `.hephspec.json`，修复后证据包必须通过"修复前失败、修复后通过、回退后再次失败"三态检查。**

**固定夹具**：`examples/door-test/`（房间、`key_01`、`door_01`、`behaviour door.ts` 中故意的 `if (hasKey || door.unlockedBySensor)` 错误条件）。以下展示 Agent（或人）在 Hephaestus 上完成测试的流程：

| 步骤 | 命令 | 结果（设计） |
|---|---|---|
| 1 复现 | `play.start` → `play.step {ticks: 1}` → `play.input {action:"interact", at:{entity:"door_01"}}` → `play.query /v1/entities/door_01` 返回 `open: true` 且 `player.keys: []`；再 `play.step {ticks: 30}` → `play.capture` | 观察到"无钥匙门开"；`play.measure` 记录 tick 序列 |
| 2 固化 | `replay.freeze {from: "lastSession", name: "door-locked-without-key"}`（`measure` 工具包；等价于 CLI `heph replay freeze`） | 生成 `tests/door-locked-without-key.hephspec.json`：启动快照 + 输入序列 + 断言 `expect entity door_01.open == false`、`expect event trigger(door_01) not within 30 ticks` |
| 3 观察失败 | `test.run {name: "door-locked-without-key"}` | 失败；返回 `tick 14: door_01.open == true (expected false)` 与指针到触发实体 |
| 4 审阅性阅读 | `behaviour.read {name: "door"}`；`explain.get {kind:"component", name:"trigger"}` | 发现两处开门来源：钥匙条件 + 另一个 `trigger` 的 `onEnter` 也调了 `open()` |
| 5 修复 | `behaviour.write {name:"door", mode:"patch", patch:"…"}`，只改条件；`intent` 说明；附声明 `claims:[{id:"c1", text:"无钥匙时门不打开", acceptance:[{kind:"spec", name:"door-locked-without-key"}]}, {id:"c2", text:"有钥匙时门能打开", acceptance:[{kind:"spec", name:"door-opens-with-key"}]}]` | 产生修订 `rev_…`；类型检查通过才落地；`check.run {profile:"fast"}` 自动跑受影响规格 |
| 6 回归 | 新增/已有的 `door-opens-with-key.hephspec.json`：走到 `key_01` → `interact` 拾取 → 走到 `door_01` → `interact` → 等待 `goal` 事件 | 通过 |
| 7 证据 | `evidence.get {revision:"rev_…"}` | 证据包：`spec:door-locked-without-key` fail→pass（修复后），`spec:door-opens-with-key` pass，`contract` pass，`typecheck` pass；声明 c1、c2 `discharged` |
| 8 恢复 | `revert {changeId}` → 自动重跑受影响规格 | `door-locked-without-key` **再次失败**（证明规格确实咬住了 bug），`project.status` 显示该回退修订为 `failed(regression)`；再 `revert` 回来 |
| 9 交付 | `project.status` | `done`：修订 `ready`、无未解除声明、证据哈希 `ev_…`；活动流可见完整过程 |

**与 Talos 公开测试的差异**：Talos 的评分靠人按四项打分；Hephaestus 把四项变成**可执行证据**：Reproduction=录制+查询输出；Review=命令级 diff；Regression=规格通过；Recovery=回退后规格再次失败。四项之外还多一项：**证据被绑定到修订**。

---

## 4. 剧本 C：三个 Agent 并行（画像 P2）

**场景**：工作室项目 `emberfall/`。三个会话同时连接同一项目：

- 会话 `agent-weapons`：在 `scenes/arena.scene.json` 中给玩家加"新武器：回旋镖"（新增实体 + 行为 `behaviours/weapon_boomerang.ts` + 输入动作 `attack.secondary`）。
- 会话 `agent-level`：在 `scenes/arena.scene.json` 中加一段新平台与三个敌人（同一场景文件！不同实体子树）。
- 会话 `agent-perf`：优化 `systems/spawner.ts` 与 `world/terrain.valley.terrain.json` 的算子参数（只读场景）。

**过程（设计）**：

1. `project.open` 后每个会话得到 `head = rev_A`。`agent-weapons` 调用 `lease {action:"acquire", scopes: ["scene:arena#ent_p1a7e2r9", "file:behaviours/weapon_boomerang.ts", "file:input/actions.json"], ttlS: 600, note:"新武器：回旋镖"}`，`agent-level` 调用 `lease {action:"acquire", scopes: ["scene:arena#ent_p1a7f9r2", "scene:arena#ent_e3n8m1y5", "scene:arena#ent_sp0w9n3r"], ttlS: 600, note:"新平台、敌人与刷怪点"}`（`ent_p1a7f9r2` 为新平台，`ent_e3n8m1y5` 为敌人，`ent_sp0w9n3r` 为刷怪点及其子树），各得租约 `lease_w1`、`lease_l1`，作用域不相交：可并存。`agent-perf` 只读场景，不需要场景租约。租约规则见 [agent/01](../agent/01-agent-protocol.md) §5。
2. 每个会话写入前带 `ifRevision: rev_A`。`agent-weapons` 先提交 `rev_B`（实体新增 + 行为文件 + 输入动作）。`agent-level` 提交时 `ifRevision: rev_A` 已过期：服务器做**三方语义合并**（base=`rev_A`、当前 `head`=`rev_B`、theirs=`agent-level` 的补丁）——两者都是 JSON Pointer 不相交的增改、涉及文件不同、输入动作不冲突 → 合并成功生成 `rev_C`（父修订 `rev_B`，`mergedFrom: {baseRevision: rev_A, headAtMerge: rev_B}`）。
3. `agent-perf` 改 `systems/spawner.ts`（`behaviour.write` 带 `ifHash`）时发现 `ifRevision` 过期但文件未被他人触碰 → 自动合并成功；其 `entity.set` 试图改 `ent_sp0w9n3r.collider`（已被 `agent-level` 的租约覆盖）→ 返回 `conflict.lease-held`，带租约持有者、过期时间、建议"等租约或改用只读建议"。
4. 双方完成后各自 `check.run {profile: "standard"}`；合并后的 `rev_D` 由项目策略要求"合并提交也须有证据"：`check.run` 在 `rev_D` 上运行受影响规格的并集。
5. 用户/负责人打开 Studio 的 Activity：每个变更一张卡：作者、意图、租约范围、合并结果、声明状态、证据摘要、diff；一键回退任意一个"逻辑变更"（即使它已被后续修订吸收，回退会生成新的逆命令并被合并历史追踪）。
6. 若两个会话改了同一个字段：第二个提交收到 `conflict.value` + 三向差异（base/ours/theirs）+ `explain.get`；Agent 必须显式选择保留哪一方或重写，**不会静默覆盖**。

**体现的设计点**：同一场景文件并行不靠文件锁；作用域租约 + JSON Pointer 三方合并 + 合并提交也要证据。

---

## 5. 剧本 D：回归不会"复活"（画像 P2/P3）

- 周五：玩家报告"敌人有时会卡在出生点不动"。Agent 用 `play.query` 找到触发条件（出生点被另一敌人占据 2 秒后导航失败）。
- `replay.freeze {from:"lastSession", name:"enemies-no-spawn-stuck"}` 生成 `enemies-no-spawn-stuck.hephspec.json`，`test.run` 失败并定位到 tick。
- 修复 `npc_ai.ts` 的重试/偏移逻辑；`check.run {profile:"standard"}` 通过；证据包 `ev_old` 存入 `.heph/evidence/`。
- 三周后，另一个 Agent 优化导航网格，`check.run` 自动选中所有引用 `arena` 场景与 `npc_ai.ts` 的规格（影响图）→ `enemies-no-spawn-stuck` 失败 → 被拦截在 `ready` 之前；报错带"首次失败 tick 与上次通过证据 `ev_old` 的对比（`replay.verify {against: "ev_old"}`）"。
- 若有人用 `--no-verify` 绕过，`project.status` 永久标记该修订 `unverified`，策略可禁止其进入发布分支。

---

## 6. 剧本 E：性能归因与回归带（画像 P2）

- Profiler 自动记录每一帧；某次提交后 `check.run {profile:"full"}` 发现 `perf.frame.p95` 从 11.2 ms 升到 14.8 ms（超出噪声带 0.6 ms）。
- `profile.explain {revision}` 返回排序原因：① `npc_ai.ts` 每 tick 为 180 个 NPC 调 `ctx.world.raycast`（证据：火焰图中该 span 占 2.9 ms；建议：每 4 tick 错峰查询或改用网格查询；预估节省 2.2 ms）；② 新增 340 个独立 `mesh` 实体未实例化（建议 `content` 包的 `scene.instance_static`；预估 0.8 ms）。
- Agent 采用建议①：`profile.diff {baseline: "ev_prev", candidate: "rev_new"}` 显示 p95 回落到 11.4 ms（噪声带内通过）；证据包含进修订。规格 `perf/arena-baseline.hephspec.json` 固定了预算断言。

---

## 7. 剧本 F：仿真训练的一节课（画像 P3）

1. 讲师用模板 `training/convoy` 建项目：道路、天气、救护车/消防车、3 个可交互开关、2 个 `goal`。
2. 学员运行场景并做出一系列操作；引擎录制输入流。
3. 课后复盘：`heph replay open session.hreplay` —— 任意时刻拖回、切换相机、叠加 `feel` 指标；在任何时刻分叉："如果这里没让消防车左转会怎样？" 分叉世界在沙箱中运行，不影响原录制。
4. 教官在运行中注入事件（插件，P3）：事件也是输入流的一部分，可回放。
5. 评分卡：`.hephspec` 断言关键事件顺序与时间窗；`heph test` 对每个学员的录制生成证据包；验收报告 = 证据包 + 逐秒指纹校验（`ok` 或首个分叉 tick）。
6. 气隙部署：`heph build --target linux-x64 --offline-bundle`；所有资产与许可清单内置；无出站网络。

---

## 8. 剧本 G：Agent 平台接入评测（画像 P4）

- Alex 在 CI 沙箱里执行：`heph-agent` 接入自己的 Agent；对 EngineBench 的 12 个任务逐个在全新项目上运行；每个任务结束后读取 `project.status`、证据包、`heph://session/stats`。
- 评分器只看公开字段：声明是否全部 `discharged`、隐藏回归是否通过、token/工具调用/墙钟/人工介入；结果写入公开榜单格式（见 [delivery/03](../delivery/03-benchmarks-and-evaluation.md)）。

---

## 9. 剧本 H：课堂（画像 P5）

- 老师在浏览器打开 Web 版 Studio（P2 起，WASM 编辑器壳 + 远端/本地引擎？——设计上 Studio 的 Web 形态在 P2 之后评估，课堂先用桌面版 + 导出的 Web 游戏）。
- 学生改 `platformer-intro` 模板：加一个移动平台与拾取物；`check.run` 在浏览器内以 `fast` 画像运行（契约 + 类型 + PlayAgent 的一个短目标）。
- 提交：导出 `dist/web` 链接；老师批量运行 `heph test --project <student>` 的冒烟规格，10 秒内给出每个学生项目的"可玩/不可玩 + 原因"。
