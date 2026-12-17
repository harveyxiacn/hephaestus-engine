# ADR-0005 · TypeScript 行为脚本运行在 QuickJS-ng，编译期门禁

- **状态**：已接受（设计基准）
- **日期**：2026-12-17
- **相关**：[architecture/06](../architecture/06-gameplay-scripting-animation-ai.md)、[architecture/02](../architecture/02-deterministic-kernel.md)、[agent/05](../agent/05-safety-security-governance.md) §4.1

## 背景

- 【观察】Talos 的行为脚本是 TypeScript，运行在 QuickJS 上：文档的脚本 API 有 363 条（17 个 `ctx` 命名空间）；运行时错误码包含 QuickJS 栈帧信息；脚本 API 覆盖实体、世界、输入、控制器、动画、事件、时间、相机、音频、粒子、标签、渲染、字符串、存档、UI、导航、物理、会话、网络等。
- Agent（以及人类）写游戏逻辑最自然的语言是 TypeScript：类型信息强、模型训练充分、生态工具多。但脚本是**不可信输入**（可能是模型幻觉、复制粘贴、被提示注入引导），且玩法逻辑必须**确定、可快照、可回滚、不可逃逸**。
- 备选是嵌入 Lua（如很多引擎）、C#（.NET 热重载复杂）、WASM 自编译脚本（工具链重）或纯数据驱动（表达力不足）。

## 决策

1. **脚本语言为 TypeScript 子集**：`behaviours/*.ts`（`defineBehaviour`）与 `systems/*.ts`（`defineSystem`），另有 UI 的 TSX（`defineScreen`）。官方包 `@heph/api`（类型桩由注册表生成）与 `@heph/gameplay`（积木库）。
2. **编译期（Rust，SWC）**：写入时 `swc_ecma_parser` 解析并把 TS 降级为 ES2020 JS（内嵌 source map）；随后做 **类型检查**（外部 `tsc --noEmit` 优先；无 `tsc` 时内置最小检查器）与 **确定性 lint**：禁止 `Date.now`/`new Date()`（无参）/`Math.random`/`performance`/定时器/网络/`eval`/`new Function`/动态 `import`/`Proxy`/`with`/`SharedArrayBuffer`/原型补丁；`SimNumber` 属性只接受 `SimNumber` 来源；禁止模块级可变状态（状态必须在 `ctx.state`）；写入阶段/所有权检查。任何 error 级诊断 → **不产生可运行修订**。
3. **运行期（QuickJS-ng，`rquickjs`）**：每个世界一个 VM；只暴露白名单全局与 `ctx` 注入对象（冻结/代理，返回值深拷贝或只读包装）；每 tick 指令预算与堆上限（超限中止并禁用该脚本实例，`HEPH-PLAY-SCRIPT-BUDGET`）；无文件/网络/时钟/随机/定时器。
4. **确定性与回滚**：`ctx.rng` 由 `Rng::stream("script/<behaviour>/<uid>", tick)` 派生；`ctx.state` 进入快照与哈希；回滚重放期间不重新执行 JS 闭包状态（VM 中的持久状态只在 `ctx.state`，其余在回滚时由引擎恢复）；表现性副作用（音效/粒子/相机震动）在重放期间被抑制。
5. **时间模型**：没有 `update(dt)` 变体自由度——`dt = 1/fixedHz` 是常量；系统有固定阶段与顺序；行为处理器由确定性事件驱动。
6. **热重载**：编译+lint+类型检查通过 → 在非回滚会话中替换模块（`hot` 迁移钩子；`ctx.state` 中仍存在的键保留）。
7. **错误处理**：脚本异常映射回 `.ts` 行列（source map），写入控制台/飞行记录仪，按策略"记录并继续"或"失败"；每 VM 内存上限默认 64 MB。

## 后果

**正面**
- Agent 用最擅长的语言写玩法；类型系统 + 生成 `.d.ts` 让 `ctx` 误用在写入前被拒（对比 Talos 的"写完运行时才发现"）。
- 编译期消除整类非确定与逃逸（无网络/IO/时钟），沙箱面小；QuickJS 轻量（~几百 KB），每世界一 VM 可行。
- 状态在 `ctx.state` 的规则使快照/回滚/确定性变得简单可验证；`ctx.rng` 与 tick 绑定后随机可回放。
- 脚本可被 `behaviour.read/list` 检索、被 `rules`/`explain` 解释、被影响图关联到规格。

**负面 / 代价**
- 不是完整 Node/浏览器环境：没有 `npm` 依赖（除 `@heph/*` 类型与积木），没有异步 IO/定时器；复杂算法需手写；第三方 TS 库不能直接用（鼓励用积木或系统）。
- 类型检查依赖外部 `tsc`（体积/启动成本）或内置简化检查器覆盖不足 → 两种路径的差异需测试保证；`tsc` 不在 PATH 的机器诊断能力降级（写明 `checkedBy: "builtin"`）。
- QuickJS 性能低于 V8/JIT：大量实体逐帧逻辑会慢 → 热点应下沉为原生系统/组件；指令预算可能误伤重度脚本（需调参指南）。
- TS→JS 降级与 source map 增加构建链复杂度；TSX 需要额外的转换（`@heph/tsx-compiler`）。
- 双运行时一致性（外部 tsc 与内置检查器）是持续维护成本。

## 备选方案

| 方案 | 为何不选 |
|---|---|
| Lua / Luau | 模型训练少、类型弱（Luau 改善但生态在 TS 世界弱）；生成 `.d.ts` 式契约与类型门禁困难 |
| C# 脚本（.NET） | 运行时重、AOT/WASM/移动目标难；热重载复杂；与 Rust 核心的 FFI 边界大 |
| 独立 WASM 编译脚本（Rust→WASM 玩法） | 每脚本编译链重、迭代慢；Agent 写 Rust 的把握与速度不如 TS；热重载与状态迁移难 |
| 纯数据驱动/可视化脚本 | 复杂玩法表达力不足；Agent 写 JSON 行为树不如写 TS 直观；可作补充（NPC 规则列表、Sequencer） |
| V8（deno_core） | 体积与启动成本大（数 MB–数十 MB）；沙箱隔离与确定性控制复杂；QuickJS 足以支持本设计的脚本模式 |
| 无沙箱的执行（信任脚本） | 不可接受：模型生成的脚本必须当作不可信输入 |

## 备注

- `ctx` 的完整成员表见 [architecture/06](../architecture/06-gameplay-scripting-animation-ai.md) §3；`@heph/api` 的 `.d.ts` 由注册表生成，与 `heph://schema/script/*` 同源。
- 脚本运行时与 `simContract` 的关系：JS 语义（数字为 IEEE-754 double）只用于计算意图；写入模拟的数值必须经 `SimNumber`/`ctx` API 的定点转换，转换规则属于 `simContract`。
