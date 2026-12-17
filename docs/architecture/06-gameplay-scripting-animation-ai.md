# 架构 06 · 玩法脚本、动画与 NPC 智能

> 所属：`heph-script`（编译/宿主）、`heph-sim`（系统与调度）、`heph-render` 协作（动画求值）、`@heph/api` / `@heph/gameplay`（TS 包）。
> 【观察】Talos 的行为脚本是 TypeScript，运行在 QuickJS 上（文档中可见 `QuickJS` 运行时错误、`ctx` 命名空间与 363 个脚本 API 条目，见 [appendix-c](../research/appendix/appendix-c-components-types-manifest-script.md)）。【设计】我们沿用"TypeScript 编写 + 轻量 JS 运行时执行"的路线，但把**确定性**与**类型/权限门禁**移到编译期完成。

---

## 1. 两段式：编译期（原生 Rust）与运行期（QuickJS-ng）

```
behaviours/*.ts ──(SWC 解析/降级 TS)──▶ JS ──(类型检查 + 确定性 lint)──▶ .heph/script-cache/<hash>.js
                                                                             │
                                            运行时：heph-script (QuickJS-ng, 每世界一 VM)
```

- **编译**：`heph-script` 用 Rust 的 SWC（`swc_ecma_parser` + TS strip）把 TS 降到 ES2020；不做打包器（用户可用 `import`，解析到 `@heph/api` 类型桩或同项目文件）。编译结果带源码映射（`sourcesContent` 内嵌）以便运行时错误定位到 `.ts` 行列。
- **Typecheck 门禁**：`heph check` 先用 `@heph/api` 的 `.d.ts`（由 Rust 侧类型注册表自动生成，单一事实来源）做 `tsc --noEmit` 等价检查；**类型错误不产生可运行修订**。没有 `tsc` 时内置的轻量检查器至少覆盖导出符号与 `ctx` 成员存在性。
- **确定性 lint（编译期静态分析，报 `HEPH-SCRIPT-*`）**：
  - 禁止访问非确定全局：`Date.now`/`new Date()`（无参）、`Math.random`、`performance.now`、`setTimeout/setInterval`、`fetch/XMLHttpRequest/WebSocket`、`crypto` 随机、`Intl` 的时区/区域敏感格式化（白名单 `Intl.NumberFormat` 固定 locale? 不——统一用 `ctx.strings.format`）。
  - 禁止浮点进入模拟状态：行为里允许用 number 做 UI/表现；写入 `ctx.entity`/`ctx.state` 的字段由 `@heph/api` 类型系统区分 `SimNumber`（编译为定点/int）与 `number`；lint 检查 `SimNumber` 属性的右值只来自 SimNumber 运算/常量。
  - 禁止 `eval`/`new Function`/`Proxy`/`with`/`SharedArrayBuffer`/动态 `import()`。
  - 禁止跨 VM 共享对象；禁止给原型打补丁（`Object.prototype.x = …` 报错）。
- **运行时**：QuickJS-ng（ES2023 子集，支持类、生成器、可选链、`??`、BigInt）；**每个世界一个 VM**（回滚时通过快照恢复 VM 内注册的状态，而不是重放 JS）；BigInt 承载 `i64`，`SimNumber` 以数值包装/定点浮点转换。
- **确定性约束**：脚本**不得**依赖对象键枚举顺序以外的隐式迭代顺序；`Map`/`Set` 可用但遍历顺序是插入顺序（确定）；数组排序必须给比较器或对原始类型；**所有随机性来自 `ctx.rng`**。
- **热重载**：编译成功且通过 lint/类型检查 → 新模块替换旧模块（保留带 `hot` 迁移钩子的状态；否则状态重置）→ 失败保留旧版本并返回诊断。运行中世界热重载仅在非回滚会话允许；回滚会话要求重启该世界。

---

## 2. 两种脚本入口

### 2.1 行为（Behaviour）——挂在实体上

```ts
// behaviours/door.ts
import { defineBehaviour } from "@heph/api";
import { onInteract, playOneShot, tweenOpen } from "@heph/gameplay";

export default defineBehaviour({
  name: "door.locked",
  label: "上锁的门",
  params: {
    locked: { type: "boolean", default: true },
    requiredKey: { type: "string", default: "key_brass" },
    openAngle: { type: "simDeg", default: 95, min: 0, max: 120 },
  },
  events: ["opened", "unlockFailed"],
  state: { open: false, unlocked: false },
  setup(ctx) { ctx.state.open = false; },
  tick(ctx) { /* 每 tick，可选；默认不注册时零开销 */ },
  handlers: {
    interact(ctx, ev) {
      if (ctx.state.unlocked || !ctx.params.locked) return tweenOpen(ctx, { to: ctx.params.openAngle });
      const item = ctx.input.actor?.inventory?.find("key_brass");
      if (!item) { ctx.events.emit("unlockFailed"); playOneShot(ctx, "sfx/door_rattle", { at: ctx.entity.pos }); return; }
      ctx.state.unlocked = true; ctx.events.emit("opened");
    },
  },
});
```

- **生命周期**：`setup`（加载时一次）/ `tick`（可选）/ `handlers`（事件驱动：`interact`、`trigger`、`contact`、`damage`、`signal`、自定义）/ `teardown`。系统顺序与同阶段内顺序确定（见 [architecture/02](02-deterministic-kernel.md)）。
- **参数**：`params` 在检查器中成为强类型面板/工具 Schema 来源（`behaviour.list` 可返回参数 schema）；场景里覆写的参数存于实体组件 `behaviourRef.params`。

### 2.2 系统（System）——全局逻辑

```ts
import { defineSystem } from "@heph/api";

export const lapTimer = defineSystem({
  name: "race.lap_timer",
  stage: "postPhysics",
  order: 50,
  query: { players: ["Player", "LapProgress"] },
  run(ctx, { players }) {
    for (const e of players) {
      const lap = e.components.LapProgress;
      if (ctx.world.crossedGate(e, "finish")) ctx.events.emitTo("race.finished", { entity: e.id, ticks: ctx.time.tick });
    }
  },
});
```

- 阶段（stage）固定：`input → prePhysics → physics（引擎）→ postPhysics → gameplay → animation → commit`；每阶段内按 `order` 再按名称排序；同一查询结果按 `EntityId` 升序（[architecture/02](02-deterministic-kernel.md) §5）。
- 系统与行为共享同一个 `ctx`；**没有** `update(dt)` 回调（时间是离散 tick）；`ctx.time.dt` 是常量（1/fixedHz）。

---

## 3. `ctx` 命名空间（脚本 API 设计面）

> 目标：覆盖 Talos 的 363 条脚本 API 条目的能力面（见 [appendix-c](../research/appendix/appendix-c-components-types-manifest-script.md)），同时更窄、更正交。所有成员由类型注册表生成 `.d.ts` 与 `heph://schema/script/*` 文档。

| 命名空间 | 读 | 写 / 动作 |
|---|---|---|
| `ctx.entity` | `id`, `pos`, `rot`, `vel`, `scale`, `get(comp)`, `has(comp)`, `find(tag)`, `vehicle()`（载具遥测：轮速/转速/档位/打滑，仅读） | `set(comp, patch)`, `spawn(prefab, at)`, `despawn()`, `destroy()`, `applyImpulse()`, `pilot(controls)`（载具/飞机） |
| `ctx.world` | `time`, `weather`, `tick`, `query(comp)`, `raycast()`, `overlap()` | `setEnvironment(patch)`, `setTimeOfDay()`, `paused`（仅编辑器/暂停态） |
| `ctx.input` | `down(action)`, `pressed(action)`, `released(action)`, `axis2(action)`, `cursor`, `touches`, `gamepad`, `actor`（当前控制实体） | `setCursorLock`, `vibrate(gamepad, …)` |
| `ctx.controller` | `velocity`, `grounded`, `slope`, `crouched` | `move(dir, {run, jump, crouch})`, `look(delta)` |
| `ctx.animator` | `param(name)`, `state()`, `normalizedTime()`, `boneWorld(name)`, `footLock` | `setParam(name, v)`, `play(state, {blend, layer})`, `setLayerWeight`, `crossFade`, `attach(handle)` |
| `ctx.physics` | `raycast`, `sweep`, `overlap`, `contacts()`（当前） | `addForce`, `setMaterial`, `setGravityScale`（只对它自己，通过 `ctx.entity.set`） |
| `ctx.nav` | `pathTo(p)`, `isReachable(p)` | `moveTo(p, opts)`, `stop()`, `warp(p)` |
| `ctx.events` | `on(name, fn)`（仅初始化时） | `emit(name, payload)`, `emitTo(target, name, payload)`, `signal(tag)` |
| `ctx.time` | `tick`, `dt`, `elapsed`, `timeOfDay` | — |
| `ctx.rng` | `float()`, `range(a,b)`, `int(a,b)`, `pick(arr)`, `unit2()`, `unit3()`, `chance(p)` | 流由 `("script/<behaviour>/<entityUid>", tick)` 派生；同一 tick 内调用顺序决定序列 |
| `ctx.camera` | `main()`, `pos`, `fwd` | `shake(amp, dur)`, `setTarget(preset)`（只改表现性相机状态；影响玩法的相机由实体 `camera` 组件 + 系统完成） |
| `ctx.audio` | — | `play(event, {at?, params?, bus?})`, `setParam(name, v)`, `setState(name, v)`, `stop(handle, fade)` |
| `ctx.particles` | — | `emit(preset, {at, dir, count, params})`（cosmetic） |
| `ctx.vfx` | — | `spawnEffect(preset, at, rot)`, `setParam` |
| `ctx.labels` | `text(tag)` | `setText(tag, s)`、`setNumber(tag, n)`（世界空间 HUD 标签/血条） |
| `ctx.render` | `raycastScreen(x,y)` | `setOverlay(tag, json)`（仅调试叠加与自定义小工具，不参与哈希） |
| `ctx.strings` | `t(key, vars?, locale?)` | —（本地化表，见 [architecture/07](07-audio-ui-2d-input.md)） |
| `ctx.save` | `get(slot, key)`, `list(slot)` | `set(slot, key, value)`, `delete`（存档值必须是 JSON + 模拟安全数值类型；槽位由项目定义） |
| `ctx.ui` | `screen()`, `find(id)` | `open(screen, params)`, `close()`, `set(screen, patch)`, `toast(msg)`（UI 状态机由 UI 系统驱动，脚本只发意图） |
| `ctx.session` | `players`, `localPlayer`, `role` | `endRound(result)`, `restart()`（需主机权限） |
| `ctx.net` | `isAuthority()`, `ping()` | `send(kind, payload)`（仅注册的可复制消息类型，经 rollback 输入通道） |
| `ctx.debug` | — | `log(...)`, `watch(name, value)`（输出到控制台/飞行记录仪，不影响状态） |

- **`ctx.state`**：行为实例的持久状态，必须初始可 JSON 化（或通过 `state` 字段声明结构）；每 tick 进入快照与哈希；访问未声明字段报运行时错误（严格模式）。
- **所有权规则**：脚本只能修改自己拥有的实体组件（或其所在系统声明的写集合）；在 `run` 中写别人拥有的字段报 `HEPH-SCRIPT-OWNERSHIP`（`full` 档检查）；跨实体修改通过 `ctx.events`/命令队列延迟到 `gameplay` 阶段。

---

## 4. `@heph/gameplay` 玩法积木库

纯 TS、零隐藏状态、全部基于 `ctx` 与组件：`onInteract`、`triggerOnce`、`tweenOpen`/`tweenMove`/`tweenScale`、`playOneShot`、`spawnWithLifetime`、`health`/`damage`（带事件）、`timer`/`cooldown`、`score`/`leaderboard`、`checkpoint`/`respawn`、`pickup`/`inventory`、`collectible`（计数器 + 目标）、`gate`/`unlock`、`pressurePlate`、`movingPlatform`、`patrolPath`、`follower`、`dialogueRunner`（P2）、`stateMachine`、`drive_along_road`（沿 `road.json` 路线跟随的载具 AI）、`chase`/`evade`、`spawnWave`。每个积木是一个 TS 模块 + 一个标准 `behaviour` 或 `system`，可被 `behaviour.list` 检索、被 `explain.get` 解释内联。

**设计点（【设计】）**：把 Talos 教程反复演示的"门 / 按钮 / 收集 / 计时 / 重生 / 闸门"做成**可枚举、可测试的积木**，Agent 优先复用而不是每次生成新代码；`heph://recipes/*` 里每个积木带规格片段与已知陷阱。这就是"门锁测试"能被一致复现的基础（见 [delivery/03](../delivery/03-benchmarks-and-evaluation.md)）。

---

## 5. 动画

### 5.1 资产与状态机（数据驱动，`*.anim.json` / `.animfsm.json`）

- **片段（clip）**：从 glTF/FBX 导入（或重定向）；轨道：位移/旋转/缩放（四元数）、事件、根运动标记；循环模式、采样率、插值（线性/阶梯/三次可选）。
- **状态机**：状态 = clip 或 blend tree；过渡 = 条件（参数比较、`exitTime`、事件、布尔/触发器）+ 时长/曲线 + 可选目标状态；层（layer）带遮罩（骨骼遮罩）与混合模式（覆盖/叠加）、IK 通道。
- **混合树**：`blend1D`（阈值数组）、`blend2D`（方向/笛卡尔）、`additive`（相对参考姿势）、`override`；参数来自组件或脚本 `ctx.animator.setParam`。
- **事件**：动画事件在 sim tick 内确定性触发（触发 tick 写入哈希），回调进行为 `handlers.onAnimEvent`；可触发音效（经音频事件）、发射体、脚步/接触、粒子（cosmetic）。
- **根运动**：状态可声明 `rootMotion: "on" | "onWithGravity" | "off"`；位移从动画轨道提取并应用到角色控制器（与 move_and_slide 合成），进入哈希。

### 5.2 逆运动学（在 sim-core 求值，确定性）

- 两骨/多骨 IK（脚、手）、`footlock`（脚部贴地/固定）、`lookAt`（头/眼追踪，带权重与角度限制）、`attach`（武器/道具跟随骨骼，组件 `attach {bone, offset}`）。
- 求值顺序：状态机采样 → 混合 → 根运动提取 → 层混合 → IK/约束 → 附着更新 → 输出姿势。所有骨骼索引按名称映射到排序后的骨骼表，不依赖导入顺序。

### 5.3 重定向与检查

- **`animator.inspect`**：返回状态机结构图（状态/过渡/参数/层/事件/未使用参数与不可达状态）、当前实体动画状态（可配合 play 会话）、片段统计（时长、骨骼、根运动、事件）、以及规则诊断：没有退出路径的状态、永远为假的过渡条件、缺少的 clip 引用、脚滑（foot sliding）估计（根运动速度与步幅匹配度）。
- **`animator.retarget`**：基于骨骼映射表（人形规范 `HephHumanoid` 与前缀/名称启发式 + 手动映射）把片段重定向到另一骨架；输出映射报告与质量估计（关节角度偏差）；不修改原资产而是生成派生资产（内容寻址）。
- **性能预算**：单角色 ≤ 120 骨骼、状态机求值 ≤ 0.15 ms；支持 GPU 蒙皮（cosmetic）但影响碰撞/查询的姿势在 CPU 求值（如命中盒）。

### 5.4 程序化与实验

- **弹簧骨骼**（`springBones`）：头发/尾巴/披风跟随，见 [architecture/03](03-simulation-physics-vehicles.md) §4.4。
- **面部/口型**：表情混合形状（blendShape）与基础口型同步列为**实验（🧪，P3+）**；不在 P0–P2 承诺。
- **动作匹配（motion matching）**：Later。
- **过场/时序**：Sequencer 的镜头与轨道求值在 sim tick 中确定性推进（镜头本身是 cosmetic，但触发的事件与状态切换进入哈希）；见 [architecture/10](10-editor-workflow.md)。

---

## 6. NPC 与"规则列表"智能

【观察】Talos 的 NPC/敌人主要靠行为脚本 + 简单状态机 + 导航（`npc.*` 工具与 ai 相关组件）。【设计】Hephaestus 不内置大型行为树商业库，而是提供一个**可检查、可解释的规则列表 AI**（`ctx` 内置 `ctx.ai`，P2）：

```json
// npcs/guard.npc.json
{
  "name": "npc.guard",
  "senses": { "sight": { "range": 22, "fovDeg": 100, "requiresLos": true }, "hearing": { "radius": 14 } },
  "rules": [
    { "id": "attack_intruder", "priority": 10, "when": { "and": [ { "seen": "player" }, { "inRange": 6 } ] },
      "do": { "advance": { "speed": 3.2 }, "face": "player" }, "cooldownS": 0.5 },
    { "id": "chase", "priority": 5, "when": { "seen": "player" }, "do": { "navTo": "lastSeen", "speed": 4.5 } },
    { "id": "investigate", "priority": 2, "when": { "heard": "noise" }, "do": { "navTo": "noisePos", "lookAroundS": 3 } },
    { "id": "patrol", "priority": 0, "when": { "always": true }, "do": { "patrol": "route.west" } }
  ],
  "tuning": { "repathS": 0.5, "reactionS": 0.25 }
}
```

- **谓词**：`seen`（带视线遮挡的 `raycast`）、`heard`、`inRange`、`hasLineOfSight`、`healthBelow`、`varEquals`、`timerExpired`、`always`；**动作**：`patrol`/`navTo`/`flee`/`advance`/`face`/`hold`/`playState`（动画）/`emote`/`callAlly`（广播信号）/`script`（自定义行为名）。规则按优先级选第一条满足条件的；运行结果可解释（`play.query {query:"ai", uid}` 返回：当前规则、所有规则的求值结果与失败原因；HTTP 侧对应 `GET /v1/entities/{id}?include=ai`）。
- 不写代码即可生成有层次的敌人；需要复杂逻辑时 `do.script` 转交行为脚本。**全部在 sim-core 确定性求值**（感知的 raycast、导航、计时器）。
- 工具：`npc.author {file, op: "create" | "setRule" | "addRule" | "removeRule" | "validate"}`；运行时 `/v1/entities/{id}?include=ai` 可看当前规则与状态。
- **对话/任务系统**：P2 起提供 `dialogue`（节点图 JSON：说话人、文本 key、选项、条件、效果）与 `quest`（目标、前置、奖励、事件触发）；P3 评估。

---

## 7. 可测试性与错误处理

- **运行时错误**：脚本异常 → 定位到 `.ts` 行列 + 调用栈（源码映射）→ 记录到控制台与飞行记录仪（`/v1/console`），节流计数，不进入状态哈希；默认策略为"记录并继续"（错误的行为实例该 tick 跳过），可在 `heph.policy.json` 设为"失败"。
- **无限循环防护**：QuickJS 中断回调按 tick 指令预算（默认每 VM 每 tick 5,000,000 指令）中止越界脚本 → `HEPH-SCRIPT-BUDGET`，该实例禁用并报告。
- **规格测试钩子**：`.hephspec.json` 可直接调用行为/系统（`play.step` + `play.query`），或对 `ctx.debug.watch` 注册的表达式断言；`test.run` 支持 TypeScript 规格（`*.hephspec.ts`，通过 `@heph/verify` 在 Node/QuickJS 中执行，访问与 `.hephspec.json` 相同的沙箱 API）。
- **内存**：每 VM 堆上限（默认 64 MB）；状态快照仅序列化 `ctx.state` 与组件数据，不含 JS 闭包状态——所以行为要求"状态在 `ctx.state`，不在模块级变量"（lint 检查模块级 `let`/对象突变）。
