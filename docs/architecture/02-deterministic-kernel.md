# 架构 02 · 确定性内核

> 对应 ADR：[ADR-0002 确定性契约](../adr/0002-determinism-contract.md)
> 关联：[architecture/01](01-system-overview.md) · [architecture/03 物理](03-simulation-physics-vehicles.md) · [architecture/08 网络](08-networking.md) · [agent/03 验证栈](../agent/03-verification-stack.md)

---

## 1. 契约（我们承诺什么、不承诺什么）

**承诺**：对同一 `engineVersion`（同一 minor 系列内的确定性契约）、同一 `revision`、同一 `determinismProfile = strict`、同一初始世界快照与同一逐 tick 输入序列，无论运行在：

- Windows x64、Linux x64、macOS arm64、WASM32（浏览器/Node）；
- 1 / 4 / 16 个模拟线程；
- debug 或 release 构建；
- 有 GPU 或无 GPU（无头）；

每一个 tick、每一个 `sim-core` 系统的状态摘要**逐位一致**。

**不承诺**：

| 不同 | 原因 |
|---|---|
| 画面像素 / 音频采样 | 渲染、音频混合、粒子属 `cosmetic` 域，使用硬件浮点与 GPU，不进入哈希 |
| 跨引擎版本 | 求解器、数学实现、调度顺序可能改动；升级时 `heph replay verify` 报首个分叉 tick，旧版本运行时保持可安装以回放旧录制 |
| `strict` 与 `local` 两条 profile 之间 | `local` 用硬件 f32，只保证同架构近似可复现（为性能敏感的非竞技项目提供） |
| 跨不同修订 | 修订变了，模拟自然可能不同（这正是回放校验要判断的） |
| 硬件故障、内存位翻转 | 非软件可保证；证据哈希链用于事后发现 |
| 依赖外部世界的脚本 | `sim-core` 脚本被禁止访问时间、随机源、网络、文件系统（见 §4.6） |

---

## 2. 时间模型

```
        ┌────────────── 渲染帧（可变，插值 alpha） ──────────────┐
时间轴  │ frame k-1            frame k                  frame k+1 │
        └──────┬──────────────────┬────────────────────────┬──────┘
               ▼                  ▼                        ▼
   tick:  T-1 │ T │ T+1 │ T+2 │ T+3 │ T+4 │ T+5 …         （固定 1/tickRate 秒）
  输入帧:  I(T-1) I(T)  I(T+1) I(T+2) …   ← 每个 tick 消费一帧输入（设备/脚本/回放/网络）
```

| 概念 | 设计 |
|---|---|
| `tickRate` | 默认 60 Hz；可选 30 / 60 / 120（项目清单 `sim.tickRate`，改它属于破坏性变更需迁移并重录） |
| 固定步长 `dt` | 以 `Fix32` 表示（1/60 不能精确二进制表示；模拟一律使用 tick 计数与定点时间，避免浮点累加漂移） |
| 渲染帧 | 任意帧率；读取「最近两个已提交 tick 的 `sim-core` 状态」，按 `alpha = accumulator / dt` 插值（渲染侧 f32）；不写回模拟 |
| 输入采样 | OS 输入线程把事件打上有序时间戳放入通道；tick 驱动器在每个 tick 的 `input sample` 阶段取出"截至当前"的队列并**归一化**为 `InputFrame { seq, actions: bitset, axes: Fix32[], pointer: … }`。输入从采样到生效的 tick 延迟可配（默认 0；网络/回滚见 [architecture/08](08-networking.md)） |
| 时间缩放 | 仅编辑器 Play 慢放/快放改变 tick 调度节奏（每帧跑几个 tick），**不改变** `dt`；因此慢放不影响确定性 |
| 暂停 / 步进 | `play.step { ticks }` 暂停自动推进并按精确 tick 数执行；`/v1/step` 可同时注入输入并读取指定实体 |
| 单 tick 内阶段 | ① 输入采样 → ② 预更新（脚本 `onTick` 的 early 阶段、AI 决策）→ ③ 物理/移动/导航求解 → ④ 动画求值（状态机时间推进在 sim；采样/混合在 sim，结果用于碰撞的必须 sim）→ ⑤ 水/浮力 → ⑥ 后更新（脚本 late 阶段、事件分发）→ ⑦ 结构变更提交（命令缓冲 flush）→ ⑧ 摘要 |
| 命令缓冲 | 脚本/系统在 tick 中不直接改 ECS 结构；结构增删（生成/销毁实体、增删组件）写入命令缓冲，在阶段 ⑦ 按记录顺序应用；替换组件内容可即时（对后续系统可见） |
| 超时/长帧 | 每帧最多执行 `maxTicksPerFrame`（默认 4）个 tick 防"死亡螺旋"；超出则丢弃落后时间（累加器清零到最近整 tick），**不改变** tick 序列的输入对应关系 |

---

## 3. 数字模型

### 3.1 三种数值域

| 类型 | 表示 | 用途 | 允许出现的位置 |
|---|---|---|---|
| `DF32` | `struct DF32(u32)`——IEEE-754 binary32 位模式，运算全部由 `heph-math` 软件实现 | 连续量：位置、速度、四元数、重量、力、时间间隔（tick 内） | 仅 `sim-core` / `sim-derived` |
| `Fix32` | `struct Fix32(i64)`，Q32.32 有符号定点 | 离散/可数状态：计时器、货币、分数、弹药、库存、输入轴、tick 时间、概率采样 | 任何地方，尤其是需要精确十进制语义的状态 |
| `i32/i64/u32/u64/bool/bitset` | 常规整数 | ID、计数、标志位、哈希 | 任何地方 |
| `f32/f64`（`HostF32` 别名） | 硬件浮点 | 渲染、音频、UI 动画、编辑器、工具 | 仅 `cosmetic` / `editor` |

**`DF32` 的运算契约**（`heph-math::df32`）：

- 运算：`add, sub, mul, div, sqrt, mul_add(false), min, max, abs, copysign, floor, ceil, trunc, round_ties_even` 与比较；**无 FMA**（`a*b+c` 严格两次舍入）。每个运算 = IEEE-754 binary32 round-to-nearest-even，含次正规数（不 flush-to-zero）。
- 特殊值：`NaN` 一律规范化为单一 quiet NaN 位模式 `0x7FC0_0000`；`-0.0` 与 `+0.0` 比较相等但**哈希不同**（状态中禁止产生 `-0.0`：规范化步骤把 `-0.0 → +0.0`；`nan` 禁止进入被哈希的状态——调试构建断言）。
- 实现：加减乘除基于整数/`u64`/`u128` 的精确舍入（round-pack 算法）；`sqrt` 用整数逐位法（正确舍入）；全部为纯安全 Rust 位运算，不用 `unsafe`，不用平台 `f32`。
- 性能：单次运算比硬件慢约 5–20 倍；因此 `sim-core` 只承载玩法必需的计算，渲染/粒子/动画表现层不在其中。基准目标：200 动态体 + 100 行为 + 1,000 NPC 简单 AI 的 tick ≤ 8 ms（见 [delivery/03](../delivery/03-benchmarks-and-evaluation.md)）。

**`DF32` 确定性超越函数**（`heph-math::dtrig`）：`sin, cos, tan, asin, acos, atan, atan2, exp, ln, pow, sin_cos`。实现为固定多项式/有理逼近 + 仔细的区间归约（Cody–Waite 三段），结果定义为"该算法在 `DF32` 上的位模式"，而不是"数学上的正确舍入"；用 Massive 测试向量与参考实现逐位锁定。**禁止**在 sim-core 中调用 `std`/LLVM/libm 的浮点超越函数（lint 禁止）。

**`Fix32`**：Q32.32；`+ -` 环绕定义明确（debug 检查溢出，release 环绕并按位定义）；`*` 用 `i128` 取中间结果再舍入（round-half-even）；`/` 定义除零饱和并置错误标志（不 panic 进入哈希）；`sqrt` 整数法。定点时间：`tick: u64` 为权威，`seconds = tick / tickRate` 仅展示用。

### 3.2 随机数

- 每个模拟系统拥有**命名 RNG 流**：`Rng::stream(namespace, entity_uid, tick)` 由 `blake3(namespace ‖ uid ‖ seed)` 派生 256 位状态，算法为 ChaCha8（32 字节密钥 + 16 字节 nonce）。
- RNG 状态属于快照与哈希的一部分；脚本用 `ctx.rng`（只暴露该实体的流）；禁止 `Math.random`、`crypto`、时间种子。
- **稳定性承诺**：RNG 输出是确定性契约的一部分；算法更换 = 契约破坏 = major/minor 迁移事件。

### 3.3 编译器与平台约束

| 约束 | 手段 |
|---|---|
| 禁止 sim 代码直接用硬件浮点 | `heph-math` 不导出 `f32/f64` 运算封装；`heph-core/sim/worldgen` 的 `#![deny(clippy::float_arithmetic)]` + 自定义 lint（`heph-lint`：禁止 `f32`/`f64` 类型出现，除显式 `HostF32` 且仅 cosmetic crate）；CI 运行 `cargo clippy -- -D warnings` |
| 禁止隐式 FMA/收缩 | 软件实现不受影响；`cosmetic` 不承诺；若将来允许硬件 f32 的 `local` profile，显式 `-C target-feature=-fma` 并禁用 `mul_add` |
| 禁止依赖内存地址/哈希顺序 | `HashMap/HashSet` 在 sim crate 中禁用（`disallowed-types`），用 `BTreeMap`/`IndexMap`/排序 Vec；禁止 `TypeId` 顺序、指针比较 |
| 禁止时间/环境/IO | sim crate 不得依赖 `std::time`、`std::env`、`std::fs`、`std::net`、`rand`（`cargo-deny` + `heph-lint`） |
| 编译顺序 | 所有数学实现标注 `#[inline(never)]`?（不依赖内联）；依赖 LLVM 的整数语义是确定的；不启用 fast-math、LTO 不影响整数语义 |
| 大端/小端 | 状态哈希使用显式小端编码（`to_le_bytes`），不哈希内存镜像；WASM 为小端 |

---

## 4. ECS、调度与哈希

### 4.1 实体与组件

- **运行时实体 ID**：`EntityId(u64)` = 索引(32) + 世代(32)；由确定性分配器按 tick 内命令缓冲顺序分配（初始世界按场景文档顺序）。
- **作者实体 UID**：`EntityUid`（8 字符 base32，例如 `ent_7k2m9q4a`）在项目文件中稳定存在；运行时建立 `EntityUid ↔ EntityId` 映射；跨修订、网络、回放、证据都用 UID 指代实体。
- **组件存储**：archetype 列式（SoA），仅注册的组件类型（见 `heph-schema` 注册表）；每个组件类型有稳定数字 tag 与规范化字节编码（字段顺序固定、无 padding、无指针）。
- **哈希只覆盖 sim 组件**：`Transform`（或 `SimTransform`）、`Velocity`、`RigidBody`、`Collider`、`Health`、`Inventory`、行为状态（`ScriptState` 的规范化字节）等标记为 `#[sim_state]`；渲染专用字段（材质颜色、灯光强度等）不属于 sim 哈希（即使它们会被模拟中修改，如生命值→UI，属于派生）。

### 4.2 系统声明与确定性调度

```rust
#[system(
    name = "physics.step",
    phase = Phase::Simulate,
    after = ["nav.steer"],
    reads = [Transform, Velocity, RigidBody, Collider],
    writes = [Transform, Velocity, ContactEvent],
    determinism = SimCore,
    hash = WriteSet,            // 哈希写集
)]
fn physics_step(w: &mut World, dt: Fix32) { … }
```

- **静态依赖图**：加载时根据 `phase / before / after / reads / writes` 构造；读写冲突即顺序边；无冲突且 `parallel = true` 的系统进入同一并行层，按 `systemIndex` 顺序提交写（结果按写者索引合并——实际上读写集已保证不相交）。
- **执行**：调度器对所有系统按固定拓扑序编号；并行层内用确定性任务图（工作窃取可以，但结果写入各自不相交的列；哈希在层末按系统索引顺序计算）。**线程数只改变速度，不改变任何字节**。
- **系统级哈希**：每个系统声明 `hash = WriteSet | None | Custom`；`WriteSet` 时对写入集中所有组件的列（按 archetype 与实体索引排序的规范字节）+ 系统私有状态 + RNG 状态计算 Blake3-256 → 32 字节。`None` 仅允许 `Cosmetic` 系统。
- **事件**：事件队列按产生顺序（系统索引、系统内序号）规范化为 `EventLog` 字节；被下游系统消费后仍在本 tick 的 `Events` 摘要里哈希一次（防"事件顺序不同但状态相同"的漏检）。

### 4.3 每 tick 摘要

```
tick_digest(T)   = Blake3-256( tick_digest(T-1) ‖ u64le(T) ‖ for sys in schedule_order:
                                sys.name_len ‖ sys.name ‖ sys.digest(T) )[..32]
second_fingerprint(S) = Blake3-256( concat(tick_digest(T) for T in [S*rate, (S+1)*rate)) )
```

- 每 tick 的 `tick_digest` 写入回放的 `digests.log`（每 tick 32 字节；60 Hz 下 1 小时约 6.9 MB，可压缩）或按 `stride`（默认每 60 tick 存一个 second fingerprint + 分叉时按需全量）。
- `GET /v1/digests?fromTick=&toTick=&systems=1` 返回每系统摘要（调试/分叉定位）；`play.desync` 比较两个运行的每 tick 哈希并报告**首个分叉的 tick、系统、首个不同的字段**（`heph-verify::diff_states` 对两份规范化字节做字段级 diff）。
- 调试开关 `--dump-state-at tick` 导出该 tick 的规范化状态（人类可读 JSON），与哈希同源。

### 4.4 快照（COW）与回滚

- ECS 存储按页（如 4 KiB 块）分配；`snapshot()` 记录每列的页表并标记 COW；写时复制未共享页；一帧快照成本 ≈ "页表 + 自上次快照以来修改的页"。
- 快照包含：所有 sim 组件列、`EntityId` 分配器、RNG 状态、事件队列、脚本世界的 `ctx.state` 序列化字节（见 [architecture/06](06-gameplay-scripting-animation-ai.md)）、调度器确定性状态（floor/phase 计数器等）、世界时间。
- 用途：`play.step`、`/v1/snapshot`、`/v1/fork`、回滚网络（环形缓冲 16–64 tick）、时间旅行调试、`critic.play` 的分叉探索。
- **限制**：快照大小随实体数线性增长；100k 实体的世界单快照目标 ≤ 32 MB 且快照耗时 ≤ 2 ms（基准待测）。

---

## 5. 初始世界与场景加载

- 场景文件加载是纯函数：`load(scene.json, revision, seed) → World`。所有派生（地形高度场、导航网格、植被实例、水面初始相位、物理宽相）要么从修订内已烘焙的确定性数据（字节相同）读取，要么由确定性算法从种子/修订哈希生成。
- **世界种子**：`seed = blake3("heph.world" ‖ revision ‖ sceneName)[..8]`，除非清单显式指定；回放/证据记录 seed。
- 加载后计算 `initial_digest` 并写入回放文件；两个平台加载同一修订必须得到相同 `initial_digest`（CI 门禁之一）。
- 资产烹饪产物（纹理压缩、网格量化）包含在修订/构建产物里，由内容哈希保证字节一致；模拟只读几何/碰撞数据的规范化形式（`sim` 侧不读 GPU 压缩纹理）。

---

## 6. 回放与确定性诊断

**回放文件** `.hreplay`（JSONL 或二进制；扩展名保持文本友好）：

```json
{"header":{"format":"heph.replay/1","engine":"0.4.2","simContract":"2026.1","revision":"rev_2m8k…","scene":"scenes/main.scene.json","tickRate":60,"seed":"0x9f3a1c2b7d5e4f60","initialDigest":"…","profile":"strict"}}
{"input":{"tick":0,"actions":0,"axes":[0,0,0,0]}}
{"input":{"tick":1,"actions":32,"axes":[0,0,0,0]}}
{"checkpoint":{"tick":60,"digest":"…"}}
{"checkpoint":{"tick":120,"digest":"…"}}
{"end":{"tick":1200,"finalDigest":"…"}}
```

- **录制**：Runtime 在每个 tick 把输入帧追加写入；checkpoint 按间隔写入；`heph replay verify` 重放并比较每 tick 摘要（不仅 checkpoint，若 `--strict-full` 则每 tick）。
- **对比**：`heph replay diff A B` 在分叉时导出双份状态 diff（tick、系统、实体 UID、字段、both 值），可定位到"哪个字段哪一步不同"。
- **固化为规格**：`replay.freeze` 从一段录制中截取窗口，生成最小化的 `.hephspec.json`（删去无关 tick、缩短输入序列而不改变首个失败点——delta debugging）。
- **版本升级**：`heph replay verify --with-engine <old>` 可调用仍安装的旧引擎运行时证书；升级前 `heph migrate --check-replays` 报告哪些录制/规格会受影响。

---

## 7. 跨平台确定性 CI（"确定性农场"）

| 门禁 | 内容 | 频率 |
|---|---|---|
| 单元位精确 | `heph-math` 运算/超越函数/定点/RNG 的黄金向量（数十万条）逐位比对 | 每次 PR |
| 场景套件 | `tests/determinism/`：5+ 场景（刚体堆、角色跑酷、载具碰撞、船浪、NPC 群 + 行为），各 10,000 tick，多输入脚本 | 每次 PR（Linux x64 单线程 + 4 线程） |
| 跨平台矩阵 | 同一套件在 Windows x64、Linux x64、macOS arm64、WASM（wasmtime 与 headless Chrome）上运行，比较 `tick_digest` 序列与 `finalDigest` | 每夜 + 发布阻断 |
| 线程无关 | 1/2/4/16 线程在 Linux x64 比对 | 每次 PR（抽样）/每夜（全量） |
| 构建模式 | debug 与 release 比对 | 每夜 |
| 回滚一致性 | 随机丢包/延迟注入下的 `heph net-test`，比较各席位每 tick 摘要 | 每次 PR（小）/每夜（大） |
| 契约审计 | 扫描 sim crate：禁止类型/函数/无序容器；哈希覆盖与 `writes` 集合一致性静态检查 | 每次 PR |

---

## 8. 性能策略（在确定性约束下）

1. **缩小 sim-core 表面积**：只有影响玩法的量用 `DF32`；装饰性运动（草、旗帜视觉、粒子）在 cosmetic 域。
2. **批量与缓存**：物理宽相 BVH 是 `sim-core` 的整数/DF32 结构，构造顺序确定；窄相用 SIMD 不可移植 → 标量 DF32 + 算法优化（岛屿、休眠、固定迭代次数）。
3. **`local` profile**（可选）：`determinism: "local"` 时 sim-core 使用硬件 f32（关闭 FMA 收缩、固定求值顺序），速度接近传统引擎；仅保证同一机器/架构加同编译产物可复现；回放头部标记 `profile:"local"`，跨平台不作承诺，也不可提交到 `strict` 套件。
4. **行为脚本**：QuickJS 解释执行；热路径用原生组件/系统；`ctx.batch` 查询接口避免每 tick 分配；见 [architecture/06](06-gameplay-scripting-animation-ai.md)。

---

## 9. 版本与契约演进

- 确定性契约有独立版本号 `simContract`（如 `2026.1`），与引擎版本分开；同一 `simContract` 内任何 PR 若改变任一黄金向量或场景摘要，**必须**升级 `simContract` 并在 `docs/migrations/` 写说明，否则 CI 阻断。
- 项目清单可钉 `simContract`（默认随引擎 minor）；引擎保留旧 `simContract` 的运行时实现至少一个 minor 周期以回放旧录制（与 Talos"旧版本并存安装"的做法一致，但提供渲染无关的轻量旧内核）。
- 网络会话要求双方 `engineVersion`、`simContract`、`revision` 三者一致（`/v1/status` 能力协商）。

---

## 10. 反模式清单（实现者必读）

- ❌ 在 sim 代码里写 `0.1f32`、`std::f32::consts::PI` → 用 `DF32::from_bits` 常量或 `Fix32`。
- ❌ 用 `f32` 做计时累加（`t += dt`）→ 用 `tick: u64`。
- ❌ 用 `HashMap` 迭代决定系统顺序或生成 ID。
- ❌ 让渲染帧率或 `Instant::now()` 影响任何 sim 分支（如"超时则跳过"）；超时只能影响"本帧跑几个 tick"，不能影响 tick 内容。
- ❌ 在哈希写集之外偷偷改共享状态（系统私有状态必须显式声明并进哈希）。
- ❌ 把 `NaN`/`-0.0` 留在被哈希的状态里。
- ❌ 用平台 `sort_unstable_by` 对含相等键的元素排序（不稳定）→ 用稳定排序或带唯一 tie-break 的键。
- ❌ 依赖 `rand`、系统时间、locale、文件系统遍历顺序、环境变量。
