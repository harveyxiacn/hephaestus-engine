# 术语表（Glossary）

> 中文为主，保留英文标识符。标 **【Talos】** 的条目是对 Talos Engine 公开文档中概念的描述（观察）；其余为 Hephaestus 设计术语。括号内为首次定义或主要讨论的文档位置。

---

## A. 通用与调研

| 术语 | 英文 / 标识符 | 含义 |
|---|---|---|
| 观察 / 推断 / 设计 / 目标 | Observation / Inference / Design / Target | 文档中的四类标注：来自 Talos 公开材料的事实 / 对 Talos 的推导 / Hephaestus 的设计选择 / 未验证的量化目标（README §8） |
| REA | reverse-engineer-anything | 用于网页分析的 MCP 工具集（浏览器场景捕获、证据留存）；本次调研方法与证据 ID 见 [research/01](research/01-rea-method-and-evidence.md) |
| 证据 ID | Evidence id `ev_…` | REA 返回的捕获证据标识（64 hex）；注意与 Hephaestus 自己的"证据包 `ev_…`"同名不同物——文档中 REA 证据只出现在 research/ 与附录 |
| MCP | Model Context Protocol | Agent 与工具/资源通信的协议；`heph-agent` 以 stdio 实现 |
| Query API | Run Query API v1 | 运行中引擎的本地 HTTP 接口，29 个端点（[specs/01](specs/01-query-api.md)） |

## B. 项目与数据

| 术语 | 标识符 | 含义 |
|---|---|---|
| 工作区 / 项目 | workspace | 一个项目根目录及其 `.heph/` 派生数据 |
| 清单 | `heph.project.json` | 项目唯一必需文件：id、版本、起始场景、模拟/渲染/网络/导出设置 |
| 规范 JSON | canonical JSON | 固定键序/缩进/数字表示的可往返文本形式（[architecture/12](architecture/12-data-and-project-format.md) §3） |
| 类型注册表 | registry（`heph-schema`） | 所有类型/工具/规则/错误码/声明类型的唯一事实来源；生成 schema、`.d.ts`、`heph://` 资源、文档 |
| 实体 UID | `ent_` + 8 位 Crockford Base32 | 实体稳定标识，永不复用（删除进墓碑） |
| 修订 | revision `rev-NNNNNN` | 一次成功写入产生的不可变记录（父、actor、ops、inverseOps、treeHash、claims） |
| 逆命令 | inverse ops | 撤销某命令所需的命令集合；`undo`/`revert` 执行它并产生新修订 |
| 工作树哈希 | `treeHash`（`blake3:…`） | 修订后文件路径→内容哈希映射的默克尔根 |
| 墓碑 | tombstone | 已删除实体的 UID 集合，禁止复用 |
| 内容寻址 | content-addressed | 以内容哈希寻址的存储（资产对象、缓存、证据） |
| 派生数据 | `.heph/` | 可删除重建的缓存/历史/证据/回放（不进 Git） |
| 迁移 | `heph migrate` | 按 `formatVersion` 升级项目文件的确定性过程（产生 `migrate` 修订） |
| 配方 | recipe | 预置的图层/聚落/建筑/任务步骤模板（世界配方与 `heph://recipes/*` 任务配方） |
| 覆盖 | override | 对生成世界的手工编辑记录，以命名层参与合成，可列出/回滚 |

## C. 模拟与确定性

| 术语 | 标识符 | 含义 |
|---|---|---|
| tick | tick、`fixedHz` | 固定时长的模拟步（默认 60 Hz）；时间以整数 tick 计 |
| 模拟内核 | `sim-core`（`heph-sim`） | 进入状态哈希的那部分模拟代码；纯函数式约束、无宿主依赖 |
| 表现/装饰域 | cosmetic | 不进入哈希的渲染/音频/粒子/UI 表现；回滚重放时副作用被抑制 |
| `DF32` | Deterministic Float32 | 软件实现的 IEEE-754 binary32 语义值类型，与硬件浮点/编译器优化解耦 |
| `Fix32` | Q32.32 fixed point | 确定性定点数（`i64` 运算），用于累加/积分路径 |
| `HostF32` | 硬件浮点 | 仅用于表现层的普通 `f32/f64`，禁止进入 sim 状态 |
| `dtrig` | deterministic transcendental functions | `heph-math` 的确定性 sin/cos/atan2/exp/log/pow 等（固定算法、误差界、版本化） |
| `SimNumber` | TS 类型 | 脚本 API 中"可写入模拟"的数值类型（编译为定点/int 语义），与普通 `number` 区分 |
| `simContract` | 模拟契约版本 | 时间、数学语义、调度、随机源、哈希输入集合的版本化契约；不同版本不能同局/回放 |
| 确定性档 | `strict` / `local` | 默认严格档（跨架构一致）；`local` 档更快但仅保证同机同构建（无回滚默认） |
| 名称流 RNG | `Rng::stream(namespace, entity_uid, tick)` | 由 blake3 派生种子的 ChaCha8 流；无全局 RNG |
| 状态摘要 | `stateDigest`（blake3-256） | 每 tick 对注册 sim 状态与 `EventLog` 的哈希 |
| 系统指纹 | `systemDigests` | 每系统第二指纹，用于 desync 定位 |
| 确定性农场 | determinism farm | 在多目标（Win/Linux/macOS/WASM）× 线程数上跑确定性语料并比对摘要的 CI 设施（[delivery/02](delivery/02-engineering-plan.md) §4.2） |
| 回放 | `.hreplay` | 输入 + 场景/修订哈希 + `simContract` + 执行环境；可逐 tick 校验摘要 |
| 飞行记录仪 | `.hephrec`、Flight Recorder | 环形诊断录制（输入、事件、耗时、写入轨迹），比回放富数据 |
| 快照 | snapshot（COW） | 写时复制的世界状态副本，用于试玩分叉、回滚、时间旅行 |
| 回滚 | rollback | 远端输入到达后恢复到预测前状态并重放；网络同步方式 |
| 输入帧 | `InputFrame` | 每 tick 采样后的动作值/边沿；进入回放与回滚输入 |

## D. 物理、载具与导航

| 术语 | 标识符 | 含义 |
|---|---|---|
| 顺序冲量求解器 | sequential impulse solver | 固定迭代次数的确定性刚体约束求解；热启动 + Baumgarte 位置修正 |
| 触发体 | `isTrigger` collider | 不产生冲量、只产生事件（`TriggerEnter/Exit`）的碰撞体 |
| 射线车轮 | raycast wheel（`vehicle` + `wheel`） | 沿悬挂方向射线探测地面的载具车轮模型 |
| 载具辅助 | `assists {abs, traction, stability, steering}` | 从第一天实现并由规格测试覆盖的驾驶辅助（对照 Talos 文档列了但不生效的字段） |
| 道路恢复 | `recovery {to, afterS}` | 翻车/卡住计时后复位到路面或出生点 |
| 浮力探针 | `buoyancy` probes | 按浸没深度产生浮力的探针；水面来自 CPU 侧海洋谱采样 |
| 蒲福风级时间线 | `beaufort {now, schedule}` | 按模拟秒切换风级并驱动浪/泡沫/云的确定性时间线 |
| 船体蒙版 | `hullMask` | 渲染侧把船体内的水面压低的 cosmetic 效果 |
| 导航网格 | navmesh（`.navbake`） | 从碰撞体+地形烘焙的凸多边形分块网格；离线烘焙，Web 导出必需 |
| 导航链接 | `navlink {kind: jump\|drop\|door\|ladder\|swim}` | 非连续可行走面之间的显式连接 |
| 规则列表 AI | `npc` 文件（rules） | 可解释的优先级规则列表（感知→规则→动作），`ctx.ai` 内置（P2） |

## E. 渲染与世界

| 术语 | 标识符 | 含义 |
|---|---|---|
| S 档 / HD 档 | `render.tier: "S" \| "HD"` | 主渲染档（前向+聚类光、阴影、天空、后处理）与 P3 可选增强档（虚拟几何、GI、RT、体积云、FFT 海洋等） |
| 参考光栅器 | `heph-refraster` | 确定性 CPU 低质量光栅器：无 GPU CI 的视觉证据、结构断言、黄金图 |
| 结构断言 | 物体 ID 缓冲覆盖率等 | 基于物体 ID/深度/直方图的机器可判画面断言（不依赖逐像素黄金图） |
| 黄金图 | golden image / baseline | 由参考光栅器产生的基线截图（`tests/baselines/`） |
| 聚类前向 | clustered forward+ | 视锥聚类光照列表，单帧 1,024 灯（S 档） |
| 着色器文件 | `*.shader.wgsl` / `*.heph.wgsl` | 受限 WGSL 前端；库文件无入口点；写入即编译校验 |
| 材质参数引用 | `{"$param":"roughness"}` | 材质参数可被引用与批量扫描/测量 |
| 渲染图 | RenderGraph | 声明式 pass + 瞬态资源别名的帧结构；每 pass 可计时归因 |
| 算子栈 | terrain `stack[]` | 地形生成的有序算子列表（landform/noise/erosion/pads/shoreline/layers…） |
| tile | 64 m 地形块 | 地形增量重建与哈希的最小单元 |
| 谱海洋 | `ocean.spectrum.layers` | 物理（DF32 正弦叠加，CPU 网格采样）与渲染（顶点位移/FFT）共享的波浪谱定义 |
| 水文 | `hydrology` 图层 | 流向/汇水累积 → 河网/湖泊/流速场；`waterways` 为人工渠道 |
| 分布规则 | `foliage.preset` + `scatter` | 遮罩场 + 泊松/抖动采样 + 名称流 RNG 生成实例列表 |
| 地块 / 聚落 | `parcels` / `settlement` | 路网围合的地块细分与按配方生成聚落 |
| 建筑套件 | kit（`kit.*`） | 模块化墙/门窗/屋顶/楼梯集合与生成规则 |
| 离线地理数据包 | `*.hephgeodata` | GeoTIFF/GeoJSON/OSM 子集的离线数据包 + 许可/署名 |
| 溯源 | provenance（`provenance.jsonl`） | 每个资产的来源、许可、AI 元数据、花费的链式追加记录 |

## F. 脚本、动画与 UI

| 术语 | 标识符 | 含义 |
|---|---|---|
| 行为 | `defineBehaviour`（`behaviours/*.ts`） | 挂在实体上的脚本：params、state、setup、tick、handlers |
| 系统 | `defineSystem`（`systems/*.ts`） | 全局逻辑：固定 stage + order + query |
| 上下文 | `ctx` | 脚本 API 注入对象（entity/world/input/controller/animator/physics/events/time/rng/camera/audio/particles/vfx/labels/render/strings/save/ui/session/net/debug） |
| `ctx.state` | 行为持久状态 | 必须可 JSON 化且进入快照/哈希；禁止模块级可变状态 |
| 积木 | `@heph/gameplay` | 可枚举、可测试的玩法积木（门、触发器、计时器、拾取、重生、路线跟随等） |
| 热重载 | hot reload | 脚本/资产/场景保存后不重启世界即生效；保留可迁移的 `ctx.state` |
| 动画状态机 | `*.animfsm.json` | 状态/过渡/参数/层/混合树/事件；状态推进在 sim-core |
| 根运动 | root motion | 从动画轨道提取位移并应用到角色控制器（进哈希） |
| 动画重定向 | `animator.retarget` | 按骨骼映射把片段转到另一骨架，产出派生资产 + 质量报告 |
| 弹簧骨骼 | `springBones` | 头发/尾巴/披风的确定性弹簧-阻尼跟随 |
| UI 屏幕 / TSX | `defineScreen`（`ui/*.tsx`） | Heph UI 声明式界面：内置组件 + 受限样式子集 + token 主题 |
| 设计 token | `tokens.json` | 颜色语义名、间距、圆角、字号阶、时长；禁止硬编码颜色 |
| UI 批评器 | `ui.check` | 对比度/可达性/布局溢出/本地化/触摸目标/闪烁安全等检查矩阵 |
| 无障碍辅助 | `accessibility.assists[]` | 项目声明的辅助参数（自动瞄准、无限时间、慢速等） |
| Null 音频后端 | `--audio=null` | CI 默认：不发声但记录可断言的音频事件日志 |
| 音频事件 | `*.audioevent.json` | 变化表：变体、随机、曲线、开关、序列、散射、衰减、字幕 |
| 音乐层 | `audio.music.add` | 按小节同步的多层循环，随状态淡入淡出 |

## G. 资产与导出

| 术语 | 标识符 | 含义 |
|---|---|---|
| 导入设置 | `*.import.json` | 每源文件的导入/再处理设置（碰撞生成、LOD、材质重映射、校验预算） |
| 再处理 | `asset.reprocess` | 改导入设置后重导入（新哈希），列出受影响的场景引用 |
| 烹饪 | cook | 导出时按目标平台转换/压缩/裁剪资产 |
| 保真度测量 | `asset.fidelity` | texel 密度、UV 拉伸、LOD 跳变等指标的机器判定 |
| 尺寸标尺 | `asset.ruler` | 资产与参照物（角色/门/车/台阶）并排渲染，报告世界尺度错误 |
| 资产库 | library | 本地优先的资产集合；内置 starter 包；`library.search/generate/process/import/share/gate` |
| 生成 Provider | `AssetProvider`（`library.generate`） | 外部/本地生成服务接口：报价 → 账本 → 审批 → 生成 → 审核 → 落盘 |
| 程序化 Provider | `heph-procgen` | 本地、免费、确定的纹理/网格/天空/音效生成器（无外部花费的兜底） |
| 花费账本 | `.heph/spend/ledger.jsonl` | 每次外部生成的花费记录（链式） |
| 导出目标 | `windows-x64` / `web` / `linux-x64` / `headless` / `macos-arm64` | 目标平台矩阵（[architecture/11](architecture/11-build-export-platforms.md) §1） |
| 导出自检 | `export.run --verify`、`--verify` | 启动导出物无头运行 smoke、比对 digest、存截图；失败即导出失败 |
| 内容哈希 | `contentHash` | 清单 + 场景/脚本/资产产物哈希的有序组合；用于 MatchPass/缓存/报告 |
| 发布标签 | `export/<name>/<n>` | `.heph/tags.json` 中导出记录（revision、buildId、target…） |

## H. Agent 协议与验证

| 术语 | 标识符 | 含义 |
|---|---|---|
| 会话 | `ses_` + 8 hex | 一个 MCP 连接；主体 `agent:<client>` / `human:<name>` / `plugin:<id>` |
| 命令信封 | `ifRevision`、`dryRun`、`clientOpId`、`intent`、`claims` | 所有写工具共享的元字段 |
| 写入结果 | WriteResult | `{ok, status, revision, changedFiles, diff, diagnostics, claims, next, session}` |
| 幂等键 | `clientOpId`（`op_…`） | 同会话重试返回首次结果；参数不同复用 → `HEPH-CONTRACT-OPID-REUSE` |
| 租约 | `lease {action, scopes, ttlS, note}` | 带 TTL 的强制写锁：`scene:<id>#<uid>[/<component>]`、`file:`、`tree:`、`world:`、`asset:`、`play`、`project` |
| 三方语义合并 | three-way semantic merge | `ifRevision` 落后时按 base/ours/theirs 合并；不改动者自动合并，否则 `conflict.*` |
| 冲突码 | `conflict.lease-held` / `.stale` / `.value` / `.ambiguous` / `.cursor-stale` | 并发冲突的结构化结果（对应 `HEPH-CONFLICT-*`） |
| 分叉世界 | fork（`play.start {fork}`） | 隔离的试玩世界副本，不污染主线 |
| 声明 | Claim | 对"改完后应成立什么"的机器可判定陈述（`spec.passes`、`check.clean`、`play.goal`、`feel.metric`、`perf.budget`、`digest.stable`、`visual.same`、`ui.clean`、`manual.approval`…） |
| 解除声明 | discharge / verify | 验证器运行并产出证据，把声明置为 `verified`；失败为 `refuted` |
| 证据包 | Evidence Bundle `ev_<64hex>` | 签名、与修订/范围绑定的验证结果（配置、环境、结果、指标、附件） |
| 证据继承 / 过期 | inheritedFrom / stale | scope 未变的后续修订继承证据；变了则过期 |
| 门禁 | Gate | `heph.policy.json` 规定完成/发布所需声明；由 daemon 单一实现评估 |
| 策略文件 | `heph.policy.json` | 角色、验证、预算、花费、导出、脱敏、上下文的项目级规则 |
| 角色 | observer / playtester / agent / maintainer / admin | 主体权限档位 |
| 审批令牌 | `apr_…` | 人类对 `manual.approval`/花费/放宽测试/基线更新签发的一次性令牌 |
| 知识包 | `heph://schema|docs|recipes|project|session|world|examples/*` | 由注册表/项目生成的可按需读取资源 |
| 解释 | `explain.get(topic)` / `explain.search(query)` | 按名取知识 / 全文检索 |
| 目标级摘要 | summary → expand | 工具默认返回摘要与游标，按需展开 |
| 项目记忆 | `memory/notes.jsonl`、`decisions.jsonl`、`failures.jsonl` | 跨会话的约定、决策、失败账本（追加式，不随修订回退） |
| 规格 | `*.hephspec.json` / `.ts` | 可执行验证规格：步骤（input/waitUntil/assert/drive/navigate/capture…）+ 期望 + 断言 |
| PlayAgent | `play.goal` | 用真实控制器按目标自动试玩，报告 reached/not-reached/blocked 与卡死/软锁/错误 |
| PlaySense | `feel.report`、`play.measure` | 手感与时间指标（lapTime、zeroToHundred、stoppingDistance、jumpApex、cameraLagMs…）与 A/B 对比 |
| 冻结 | `replay.freeze` | 把失败场景固化为最小 `.hreplay` + 规格草稿 |
| 最小化 | `play.desync` | 离线裁剪输入/时长，保留分歧的最小复现 |
| 影响图 | impact graph | 文件→实体/场景/规格/资产的依赖图，用于选出受影响测试集 |
| 弱化测试 | test weakening（`claim-weakened`） | 同修订内放宽断言/阈值的行为，被检测并需审批 |
| false-done | 虚假完成 | 声称完成但隐藏检查失败或声明未解除；基准核心负指标 |

## I. 网络

| 术语 | 标识符 | 含义 |
|---|---|---|
| 签名通行证 | `MatchPass` | 房间服务/房主签发的 Ed25519 凭证：参与者、`simContract` 哈希、内容哈希、tick 率、过期 |
| 摘要信标 | `DigestBeacon {tick, digest}` | 定期广播的已确认 tick 摘要，用于 desync 检测 |
| 回执 | `MatchReceipt` | 每局结束各端签名的最终摘要与输入日志哈希；供 checker 重放验证 |
| checker | — | 用输入日志在干净环境重放整局并验证摘要的独立验证者 |
| Relay | `heph relay` | 无状态输入包中继（UDP/WebTransport）；可自托管 |
| 房间主机 | `room-host` | 一名参与者承担房间协调（加入、开始、座位、中继） |
| 回滚窗口 | `maxRollbackTicks` | 可回滚的最大 tick 数（默认 8@60 Hz）；超出则冻结而非 desync |
| 输入日志 | `.heph.inputs.jsonl` | 每 tick 每玩家的输入；checker 与 `replay.verify` 使用 |

## J. 基准与评测

| 术语 | 标识符 | 含义 |
|---|---|---|
| EngineBench | v1.0 | 12 个标准任务 + 故障注入子集 + B1–B7 系统套件的公开基准（[delivery/03](delivery/03-benchmarks-and-evaluation.md)） |
| 门锁评测 | Door Test（T1） | 需求文本 + 10 分评分细则（7 机器 + 3 人工盲评）的最小可信任务 |
| TSR / FPVR | 任务成功率 / 首次验证通过率 | 达成通过线的运行比例 / 首次提交即全绿的运行比例 |
| RER | 回归逃逸率 | 注入的隐藏回归未被检出而交付的比例 |
| HIR | 人工介入率 | 需要人类审批/澄清/修复的运行比例 |
| B1–B7 | 七项可证伪主张 | 跨架构确定性、更少回归、更高首次通过率、更省上下文、多 Agent 不互相破坏、导出即可联机、数据不锁定 |
