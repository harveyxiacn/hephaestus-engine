# Agent 03 · 验证栈与证据包

> **验证栈是 Hephaestus 的核心差异点。** Talos 有 Critic、自动试玩（按 Goal 顺序）与可回退的修订；Hephaestus 把它们统一成"声明 → 验证器 → 证据 → 门禁"的闭环，并补上无 GPU 也能跑的视觉/结构断言、可量化的手感指标、失败最小化固化、以及不可伪造的证据链。
> 相关：[agent/01](01-agent-protocol.md) §4（Claim 模型）· [agent/02](02-tool-catalog.md) · [architecture/04](../architecture/04-rendering.md) §6（参考光栅器）· [ADR-0007](../adr/0007-evidence-gated-changes.md) · [delivery/03](../delivery/03-benchmarks-and-evaluation.md)

---

## 1. 验证器总览

```
                     ┌──────────────────────────── 静态层（无需运行）────────────────────────────┐
变更 → 影响图 ──────▶ │ L0 Schema/引用校验   L1 类型检查+确定性 lint   L2 Critic 静态规则          │
                     │ L3 UI 批评器(静态)   L4 动画/导航/灯光/预算启发式   L5 导出前检查          │
                     └──────────────────────────────────────────────────────────────────────────┘
                     ┌──────────────────────────── 运行层（隔离世界）────────────────────────────┐
                     │ R1 无头模拟步骤断言（.hephspec：play.step + input 注入 + 表达式断言）       │
                     │ R2 PlayAgent（真实控制器，按 Goal 试玩：卡死/软锁/错误/覆盖）              │
                     │ R3 PlaySense（手感与时间量测：lapTime / 0-100 / 跳跃高度 / 输入延迟…）     │
                     │ R4 回放/确定性：replay.verify / 双跑摘要一致 / 跨目标矩阵                   │
                     │ R5 视觉：refraster 黄金图 + 结构断言 + GPU 可选 + UI 截图矩阵                │
                     │ R6 性能：profile.capture / blame / diff 对照 budget                        │
                     │ R7 音频（Null 后端事件断言 + audio.measure） R8 UI 运行态（ui.tree/input/check）│
                     │ R9 网络（net.test 注入延迟/丢包矩阵） R10 导出物自检（export.run --verify）  │
                     └──────────────────────────────────────────────────────────────────────────┘
                                      │ 每次运行产出：结构化结果 + 附件 + 指标
                                      ▼
                               证据包 ev_<64hex> ──挂接──▶ 修订 / 声明（verified | refuted）
                                      │
                          heph.policy.json 门禁：什么才算"完成/可发布"
```

| 层 | 实现位置 | 默认档 | 触发 |
|---|---|---|---|
| L0 契约 | `heph-schema` + `heph-workspace` | 每次写工具内联 | 所有写入 |
| L1 类型/lint | `heph-script` 编译期 | 写脚本时内联；`check.run fast` | `behaviour.write`、`check.run` |
| L2 Critic 静态 | `heph-verify::critic` | `check.run standard` | 场景/组件/世界变化 |
| L3 UI 批评器 | `heph-verify::ui_critic` + `heph-ui` 布局 | `check.run standard`（静态）/`ui.check`（矩阵） | UI 变化 |
| L4 动画/导航/灯光/预算 | `heph-verify::heuristics` | `check.run standard` | 对应数据变化 |
| L5 导出前 | `heph-build::precheck` | `check.run export`；`export.run` 自动 | 导出 |
| R1 规格 | `heph-verify::spec` + `heph-runtime`（无头 play） | `test.run` | 声明 / 显式调用 |
| R2 PlayAgent | `heph-verify::playagent` | `test.run {playagent:true}` / `play.goal` 声明 | 声明 / 显式调用 |
| R3 PlaySense | `heph-verify::playsense` | `feel.report` / `play.measure` | 声明 / 显式调用 |
| R4 确定性 | `heph-verify::replay` + CI 农场 | `replay.verify`、`digest.stable` 声明 | 声明 / `full` |
| R5 视觉 | `heph-render`（refraster/GPU） | `view.render/compare`、`visual.same` 声明 | 声明 / `check.run full` |
| R6 性能 | `heph-verify::profile`（读飞行记录仪/渲染计时） | `profile.*`、`perf.budget` 声明 | 声明 |
| R7 音频 | `heph-audio` Null 后端 | `test.run` 自动；`audio.measure` | 规格内断言 |
| R8 UI 运行态 | `heph-ui` + `ui.*` | `ui.check` | 声明 / 显式 |
| R9 网络 | `heph-net` 回环客户端 | `net.test` | 声明 / 显式 |
| R10 导出 | `heph-build` + `heph-runtime --verify` | `export.run` 自动 | 导出 |

---

## 2. 静态层

### 2.1 L0 契约校验（写入内联，毫秒级）

Schema 字段/类型/范围/枚举；引用完整性（资产、材质、脚本、预制体、实体 UID、本地化 key、动作名、音频事件名）；UID 规则与唯一性；组件兼容性（同一实体上互斥组件、必需组件如 `wheel` 需要 `vehicle`）；`sim` 字段只能接受 `SimNumber`/定点整数字面量。错误用 `HEPH-CONTRACT-*` + pointer + `fix`。

### 2.2 L1 类型检查与确定性 lint

见 [architecture/06](../architecture/06-gameplay-scripting-animation-ai.md) §1：TS 类型检查（`@heph/api` 生成的 `.d.ts`）、禁止 API 列表、`SimNumber` 流检查、所有权检查（`full` 档运行期辅助）、模块级可变状态检查、`.hephspec` 中引用的表达式/事件名/实体存在性检查。

### 2.3 L2 Critic 静态规则（`heph-verify::critic`，规则码前缀 `critic-`）

| 类别 | 示例规则 | 严重度 |
|---|---|---|
| 场景基础 | 无相机/无光源/无起始出生点/出生点位于碰撞体内/出生点悬空或嵌入地面/场景为空 | error |
| 引用与可达 | 没有任何可达路径从出生点到目标（基于 navmesh，`critic-goal-unreachable`）；门/开关没有被任何触发器引用；行为脚本存在但未被挂载 | error / warning |
| 交互 | 可交互物在玩家可达高度之外（>1.9 m 且无跳跃/梯子路径）；按钮/门碰撞层错误（射线被遮挡）；触发体没有 `mask` | warning / error |
| 组件一致性 | 载具无车轮；有 `collider` 但无 `rigidBody` 且非静态；`navAgent` 无 navmesh；灯光超出范围/强度为 0；材质槽未引用；`behaviour` 引用的参数不存在 | error / warning |
| 玩法 | 目标/胜利条件未定义（对含 `score`/`timer` 行为的场景）；无失败/重生路径；计分器无重置逻辑（`critic-no-reset`）| warning |
| 内容 | 大量未使用资产；场景里不可见的实体；重复名称 | info |
| 世界 | 见 `check.run world`（[architecture/05](../architecture/05-world-generation.md) §9） | 混合 |

规则由注册表声明（id、默认严重度、说明、`explain.get` 主题、自动修复是否可用 `fix`），**新增规则必须带正例/反例 fixture**。

### 2.4 L3 UI 批评器

见 [architecture/07](../architecture/07-audio-ui-2d-input.md) §2.4。静态（无法解析、未知属性、缺 key、硬编码颜色）+ 运行时布局矩阵（断点 × 主题 × 语言 × 缩放）由 `ui.check` 执行并出证据。

### 2.5 L4 动画/导航/灯光/预算启发式

- 动画：不可达状态、无退出过渡、缺失 clip、根运动与步幅不匹配（脚滑估计）、状态机参数未使用。
- 导航：navmesh 覆盖率（可行走碰撞体被烘焙的比例，低于阈值 → `navmesh-coverage-low`）；`navLink` 悬空；代理半径大于通道宽度（用 navmesh 做膨胀测试 → `nav-corridor-too-narrow`）。
- 灯光：主光方向照不到起始镜头、曝光估计（场景平均亮度超出动态范围）、雾浓度遮挡玩法视野（起始镜头中心对比度低于阈值）。
- 预算启发式：静态三角形/材质/灯光/纹理内存估算，对照 `budget.set` 给出预计超限。

---

## 3. 运行层

### 3.1 `.hephspec.json`：可执行规格（R1）

```json
{
  "formatVersion": 1,
  "name": "起始门开始计时，终点门停表",
  "description": "门锁测试的计时版本：穿过起点后状态变为 running，完成赛道后 finished 且成绩合理",
  "scene": "scenes/main.scene.json",
  "setup": { "seed": 1, "audio": "null", "render": "auto", "spawn": "player" },
  "steps": [
    { "id": "accelerate", "do": "input", "hold": { "accelerate": 1.0 }, "ticks": 60 },
    { "id": "wait_start", "do": "waitUntil", "expr": "race.state == 'running'", "maxTicks": 900,
      "onTimeout": "fail" },
    { "id": "check_running", "do": "assert", "expect": { "expr": "race.state == 'running'", "and": [
        { "event": "race.started", "withinTicks": 0 } ] } },
    { "id": "drive", "do": "drive", "bot": "drive_along_road", "to": "ent_f1n2s3h4", "maxSeconds": 30 },
    { "id": "check_finished", "do": "assert", "expect": { "expr": "race.state == 'finished'",
        "event": "race.finished", "withinTicks": 2 } },
    { "id": "finish_shot", "do": "capture", "camera": "player", "label": "finish" }
  ],
  "asserts": [
    { "id": "time_sane", "expr": "race.elapsedS >= 8 && race.elapsedS <= 30",
      "message": "成绩应在 8–30 秒之间（参考自动驾驶成绩）" },
    { "id": "no_console_errors", "console": { "level": "error", "count": 0 } },
    { "id": "sfx_played", "audio": { "event": "sfx/gate_pass", "minCount": 1, "withinTicks": 2 } }
  ],
  "artifacts": ["finish_shot"],
  "budget": { "maxTicks": 7200, "timeoutS": 90 }
}
```

- **步骤动作（verbs）**：`input`（设置/保持动作值或按键，持续 `ticks`）、`press`/`release`、`wait {ticks}`、`waitUntil {expr, maxTicks, onTimeout}`、`assert {expect}`、`set`（会话内 debug patch）、`spawn`/`despawn`（从预制体）、`teleport {uid|player, to}`、`emit {event, payload}`、`drive {bot, to, maxSeconds}`、`navigate {to, maxSeconds}`、`query {expr, save}`（保存值供后续断言引用）、`capture {camera, label}`、`checkpoint {name}`（用于二分定位失败步骤）。
- **期望（expect 项）**：`expr`（白名单表达式，可跨 step 用 `saved.*`）、`event {name, withinTicks, where?}`、`noEvent`、`audio {event, minCount|count, withinTicks}`、`entity {uid, exists}`、`component {uid, component, path, equals|approx}`、`digest {tick, equals}`、`screenshot {label, baseline, maxDiffPct, region?}`、`feel {metric, op, value, tolerance}`、`console`、`navReachable {from, to}`。
- **表达式解析**：`expr` 中的标识符按顺序解析：内建（`player` 本地玩家实体、`tick`、`time`、`saved.*` 为 `query` 步骤保存的值）→ 行为通过 `ctx.debug.watch(name, value)` 发布的观测值（按 name 直接引用，如 `race.state`、`race.elapsedS`——观测值不参与哈希，权威事实仍是事件与实体状态）→ 实体组件（`entity("ent_…").velocity.x`）。未解析标识符 → `HEPH-PLAY-EXPR`。
- **执行**：在隔离的无头 play 世界中运行（`render: "refraster"` 时截图走参考光栅器；有 GPU 的机器可 `render: "gpu"`）；`drive`/`navigate` 由内置 bot 用真实输入通道（`play.input` 等价）驱动，**禁止直接瞬移**（除非步骤显式 `teleport`，且报告中标注）。
- **结果**：每步 pass/fail/耗时/tick；首次失败附：期望 vs 实际、当时的 `play.capture` 截图（默认在失败前一步自动截一张）、最近 10 s 的回放片段、控制台、digest。整份结果是一个证据包。
- **`.hephspec.ts`**：需要复杂逻辑（循环参数扫描、数据驱动生成规格、调用 `@heph/verify` API 自定义断言 `expectCustom(name, fn)`）时用 TS 编写，经同一运行器与沙箱（无网络、无文件系统，除声明附件）。
- **回归集合**：`tests/` 下的规格自动成为回归集；`test.run {all:true}` 或 `heph test` 运行全部；**影响图**（§4.3）决定快跑集。

### 3.2 PlayAgent：目标驱动的自动试玩（R2）

- **Goal 的形式**：自然语言 `goal: "拿到黄铜钥匙并打开门"`（由 GoalParser 规则化：提取动词/目标实体/前置物，匹配场景实体标签；解析失败时降级为探索 + 交互穷举并在报告中标注 `goalParsed: false`）或结构化 `{type: "reach"|"interact"|"collect"|"trigger"|"complete"|"explore", target?, via?: [...]}`。
- **行为策略**：基于真实输入通道（控制器/交互动作）；探索使用前沿/新奇度驱动的路径选择（`ctx.rng` 种子化，因此可复现）；遇到可交互物尝试交互；卡住（N tick 内位移 < ε 且无目标进展）→ 尝试跳跃/绕行/脱离，仍失败记 `stuckAt`；软锁（无状态变化/无事件/玩家不可行动）记 `softlockAt`；错误与异常来自控制台日志。
- **报告**：`{goalReached, reachedTick, path (waypoints), interactions[], stucks[], softlocks[], errors[], coverage {entitiesTouched, eventsFired, statesVisited}, digestAtEnd, determinism {rerunSameDigest}, durationTicks}`；失败时附冻结回放（`replay.freeze` 自动调用）。
- **与 Fuzz 的区别**：不主张"AI 会玩得比人好"——目标是用**确定的、可复现的输入策略**给出"这个目标在这份修订上能否完成"的证据；探索不保证完备，报告必须区分 `reached` / `not-reached (exhausted-budget)` / `blocked (stuck/softlock)`。
- **多 Goal 顺序**：`test.run {playagent: {goals: [...]}}` 依次尝试；某个 Goal 达成后状态保留（或按规格 `resetBetween`）。
- **时间旅行辅助**：卡住时保存检查点，尝试替代输入序列后回滚（复用回滚快照），提高覆盖率；全部尝试被记录。

### 3.3 PlaySense：手感与时间量测（R3）

`feel.report` / `play.measure` 的指标（每个指标 = 定义 + 测量条件 + 值 + 单位 + 样本数 + 置信说明）：

| 类别 | 指标（示例） |
|---|---|
| 载具 | `lapTime`、分段 `splitTime`、`topSpeed`、`zeroToHundred`、`stoppingDistance`（从 100 km/h 到静止）、`steerResponse`（转向输入到横摆角速度达 90% 的时间）、`gripBreakAngle`（后轮侧滑角阈值，漂移起始）、`rolloverAngle`、`recoveryTime`（翻车到复位）、`tractionLossRatio`（各表面打滑比例） |
| 角色 | `jumpApex`、`airTime`、`runSpeed`、`accelTime`、`coyoteTimeUsed`、`stepUpMax`、`slopeSlideAngle`、`landingRecoveryMs` |
| 相机 | `cameraLagMs`、`fovOvershoot`、`lookInversion`、`collisionSnapCount` |
| 表现/响应 | `inputToVisibleMs`（输入到下一渲染帧反映）、`hitstopMs`、`shakeAmplitude`、`animEventLatencyTicks` |
| 战斗/玩法 | `timeToKill`、`shotsToKill`、`enemyReactionMs`、`respawnDelayS`、`pickupReachRadius` |
| 帧 | 帧时间 P50/P95/P99、tick 耗时、掉帧段、输入到处理延迟 |

- **方法**：脚本化输入序列（如"满油门直到 100 km/h"）+ 高采样 `play.measure`（逐 tick 采样）→ 曲线数据 + 标量；或 PlayAgent 完成一次目标的过程量测（lapTime）。
- **A/B 对比**：`feel.report {compare: {a: revA|baseline, b: "current"}}` 输出差值表与显著性提示（同一种子、同一输入序列下确定性比较，所以差异即真实差异）；写入证据并在 Studio 中以曲线叠加显示。
- **用途**：调参的"测试驱动"——`vehicle.tune` 后立刻 `feel.report` 验证目标（如"0-100 提升 0.3 s 且不掉 topSpeed"）。

### 3.4 回放与确定性（R4）

- `replay.verify {replay}`：从头重放 `.hreplay`，在每个记录点比较 digest 与录制值；`{replay, against}` 比较两份录制（例如双人各自客户端视角、或两次运行）：输入日志一致且最终 digest 一致。
- `digest.stable` 声明：`{scene, ticks, inputs: "replay"|"spec"|"smoke", across: [...]}`：本地可执行的目标（如 `windows-x64` 原生 vs `wasm-headless` 同机可跑）立即验证；跨架构目标由 CI 确定性农场（[delivery/02](../delivery/02-engineering-plan.md)）完成并写回证据（证据记录 `pendingFarm: true` 直至 CI 返回）。
- **双跑一致性**：同一规格用 `seed` 跑两次 → 断言每 tick digest 相同（抓未初始化内存/哈希顺序类 bug）。
- 规格中的 `expect.digest {tick, equals}` 记录黄金摘要（随 fixture 维护）。

### 3.5 视觉（R5）

- **黄金图**（`tests/baselines/*.png`）：refraster 输出，逐像素比较（`maxDiffPct` 默认 0.1%，区域可选）；结构断言：物体 ID 缓冲的覆盖率、主色直方图、对比度阈值（UI）、可见性（"目标门在起始镜头中占 ≥ 2% 像素"）。
- **GPU 可选**：`view.render {backend:"gpu"}` 的证据标注 `backend:"gpu"` 与驱动信息；GPU 图不做逐像素黄金比较（驱动差异），只做结构 + 感知差（SSIM/pHash 类阈值更宽）。
- **UI 截图矩阵**：`ui.check` 对断点 × 主题 × 语言 × 缩放出图并断言无溢出/重叠/对比度不足。
- **反作弊**：不接受"截图由被验证方提供"——所有视觉证据由验证器在自己的进程中从场景数据重新渲染生成。

### 3.6 性能（R6）

- `profile.capture` → 分层捕获；`profile.diff {a, b}` 判定回归（阈值来自 `budget.set` 或默认 10%）；`perf.budget` 声明 = 在指定 `{scene, viewpoint, frames}` 下 P95 帧时间 ≤ 预算且无单项 pass 超过其份额。
- 证据记录硬件指纹（CPU 型号/核数、GPU、驱动、后端）与载荷；不允许在不同机器上比较绝对预算（声明带 `minHardwareTier`，不满足 → 证据标注 `unverified-hardware` 而非通过）。

### 3.7 音频、UI 运行态、网络（R7–R9）

见 [architecture/07](../architecture/07-audio-ui-2d-input.md) §1.5、§2.4 与 [architecture/08](../architecture/08-networking.md) §5：规格里直接写 `audio` / `ui` / `net` 期望；`net.test` 的矩阵报告作为证据（desync 数必须为 0、最大回滚深度 ≤ 窗口）。

### 3.8 导出物自检（R10）

见 [architecture/11](../architecture/11-build-export-platforms.md) §4：`export.run` 自动执行 smoke 并比对 digest（编辑器会话 vs 导出物），失败则导出失败。

---

## 4. 运行与选择

### 4.1 `check.run` 档位

| 档 | 内容 | 典型耗时（中型项目） |
|---|---|---|
| `fast` | L0 + L1（受影响文件） + 轻量 L2（引用/组件一致性） | < 1 s |
| `standard` | + 完整 L2/L3 静态/L4 | 1–5 s |
| `full` | + 无渲染或 refraster 的视觉基线、预算估计、确定性双跑（小规格集） | 10–60 s |
| `world` | 世界约束（地形/道路/水/地块/聚落） | 1–30 s |
| `export` | L5 导出前检查 | 1–10 s |

### 4.2 证据与门禁

- **策略**（`heph.policy.json` 的 `verification`）：`require`（完成一个修订所需声明类型）、`minSpecs`、`requirePlayGoalFor: ["gameplay"]`、`forbidWeakeningTests: true`、`release.require: ["check.clean(full)", "test.run(all)", "ui.clean", "perf.budget", "digest.stable"]` 等。门禁评估函数在 daemon 内单一实现，`project.status`、`export.run`、`changes.log` 都调用它，结论一致。
- **完成度不是自报的**：Agent 不能在返回里"声称完成"——只能写入 `claims`；状态由验证器更新。

### 4.3 影响图（决定跑哪些测试）

- 维护一张依赖图：文件 → 场景实体（prefab 展开、behaviour→实体、组件引用资产）→ 规格（`spec.scene`、步骤中引用的 uid/事件/表达式标识符）→ 世界图层 → 资产产物哈希。
- 一次改动的**受影响规格** = 引用被改文件/实体/资产/行为的规格 + 其 `dependsOn` 传递闭包 + 标记 `always` 的冒烟规格。`test.run {all:false}` 默认跑受影响集（在 WriteResult 的 `next` 中提示）；`all:true` 跑全部；发布前必须 `all`。
- **过近似**（宁可多跑）：行为文件改动 → 所有挂载它的场景的所有规格；资产重导入 → 所有引用旧哈希的场景。

### 4.4 证据包（Evidence Bundle）结构

```json
{
  "id": "ev_ab12cd34ef56…(64 hex)",
  "kind": "spec.run",
  "revision": { "seq": 123, "treeHash": "blake3:9f2a…" },
  "scope": ["behaviours/course_timer.ts", "scenes/main.scene.json"],
  "claimIds": ["c1", "c2"],
  "tool": "test.run",
  "session": "ses_3f9a1c2b",
  "actor": "agent:claude-code",
  "createdAt": "2026-12-17T10:42:11Z",
  "config": { "spec": "tests/course_timer.hephspec.json", "seed": 1, "render": "refraster", "audio": "null", "simContract": "1", "engineBuild": "heph-0.1.0+20261217.abc1234", "determinism": "strict" },
  "environment": { "os": "windows", "osVersion": "11 Pro", "arch": "x86_64", "cpu": "…", "gpu": null, "backend": "refraster" },
  "result": { "status": "passed", "steps": [ { "id": "wait_start", "status": "passed", "ticks": 137 } ], "asserts": [ { "id": "time_sane", "status": "passed", "actual": 18.42 } ] },
  "metrics": { "durationTicks": 1290, "elapsedMs": 4120, "finalDigest": "blake3:77c1…" },
  "attachments": [
    { "id": "att_finish_png", "type": "image/png", "sha256": "…", "size": 182344, "role": "screenshot", "label": "finish" },
    { "id": "att_replay", "type": "application/x-heph-replay", "sha256": "…", "role": "replay" }
  ],
  "limitations": ["goalParsed:false; exploration budget exhausted"],
  "parents": [],
  "verifierVersion": "heph-verify/0.1.0",
  "hash": "blake3(规范 JSON 去掉本字段)"
}
```

- **存储**：`.heph/evidence/ev_<hex>.json` + 附件（PNG、`.hreplay`、`.hrec`、日志）在 `.heph/evidence/attachments/`；`id` 即 `hash` 的 hex。
- **绑定**：`revision.seq` + `treeHash` + `scope`（被验证文件路径集合）。继承规则见 [agent/01](01-agent-protocol.md) §4.1。
- **不可伪造性（分级）**：
  - 证据由 daemon 内的验证器生成并签名（工作区密钥 `heph.key`，Ed25519；公钥记录在项目/CI 配置）；手写 JSON 无有效签名 → `evidence.get` 标注 `untrusted: true` 且不解除声明；
  - 发布门禁可选 `verify.mode: "independent"`：证据哈希链 + 签名由独立进程/CI 复验；`twoKey`：`maintenance` 发布需人类 `manual.approval` 声明 + CI 证据双份；
  - 规格文件本身是项目数据：修改测试以绕过失败 → 策略 `forbidWeakeningTests` 检测"同一修订内同时改 spec 与实现且 spec 断言减少/阈值放宽" → 标记 `claim.weakened` 并需审批（`manual.approval`）。
- **`evidence.get`**：按 revision/claim/evidenceId 取；图像附件以 MCP image 内容返回（`include: ["images"]`）；回放可交给 `replay.verify`。

---

## 5. 示例：一次"上锁的门"的验证闭环（摘要）

```
entity.add   door (behaviour: door.locked, collider, collider trigger)        claims: [c1 spec.passes("tests/door_locked.hephspec.json"), c2 check.clean]
behaviour.write behaviours/door.ts（若模板不满足则改）                         → rev 124
check.run {profile:"standard"}                                                → c2 verified（0 error；1 warning: 缺音效）
test.run {spec:"tests/door_locked.hephspec.json"}                             → 第一次 refuted：无钥匙走到门前仍打开（expr door.open == false 失败）→ 附截图+回放
behaviour.write 修正（条件写反）                                               → rev 125；c2 stale → 重跑
test.run                                                                      → c1 verified
play.capture / audio 断言                                                      → 步骤内
export.run {target:"web", verify:"smoke"}                                     → 检查 claims all-verified + policy → 自检 digest 一致 → tag export/web/2
```

---

## 6. 与其他文档的接口

- 规则码与错误码命名：[specs/03-error-codes.md](../specs/03-error-codes.md)。
- PlayAgent/PlaySense 的基准定义与 B1–B7 度量：[delivery/03](../delivery/03-benchmarks-and-evaluation.md)。
- 策略文件字段：[agent/05](05-safety-security-governance.md) §3；Schema：`specs/schemas/hephspec.schema.json`、`evidence.schema.json`。
