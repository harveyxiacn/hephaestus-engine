# 交付 04 · MVP 实施蓝图

首期交付一个可重复的实验。Agent 读取场景，预演并提交一次调整，运行固定输入，定位首个分叉 tick，保存证据。Web Studio 能在同一修订上观察结果，导出的网页能在断开 daemon 后重放。本文定义实现顺序和验收条件，仓库当前的设计稿尚未提供这些二进制程序。

## 1. 先固定输入和边界

用三个自包含项目放在 `tests/fixtures/{drop2d,kart3d,grab_xr}`，每个提交清单、场景、实际引用的本地资产、输入流和期望事件。测试在临时副本运行，固定 seed、引擎版本、树哈希、`simContract`、`strict` 与 `sim.fixedHz=60`。默认种子依赖修订，比较两个修订的玩法变化时必须显式使用同一 seed。

| 项目 | 最小内容 | 必须观察到的结果 |
|---|---|---|
| drop2d | 正交相机、精灵圆体、瓦片静态地面、薄触发区 | 圆体穿过触发区后停在地面，Enter 和 Exit 各一次，Z 不漂移 |
| kart3d | 平路、动态盒车身、四轮、门、光源与相机 | 油门推动小车沿 −Z 过门，制动降低轮速，恢复快照后同帧过门 |
| grab_xr | 跟踪原点、头手目标、锚点、可抓盒子、合成层 | 录制帧在 vr/ar/mr 下分别完成选取、抓取、失跟释放，重复播放无重复释放 |

`examples/kart-demo` 原样作为格式兼容样本。它引用的 world、prefab、输入文件及网格未随示例完整提供。现有 [hephspec Schema](../specs/schemas/hephspec.schema.json) 的 step 在外层用 `additionalProperties:false` 封闭，分支声明的 `ticks`、`expect` 等被拒。另案把 step 改为按动作封闭的分支并回归全部动作。首期由 Rust 集成测试直接构造类型化步骤，驱动物理和 XR 输入，覆盖断言成功和失败。文件入口仍严格校验，保留现有错误为负例。将分支修复列为第 4 阶段 heph test 正向端到端验收的前置依赖，届时用 wait、assert 和故意错误的断言分别检查退出码 0 和 10。

## 2. 可构建的依赖图

根目录固定 `rust-toolchain.toml` 的 stable 具体版本和 rustfmt、clippy、wasm32-unknown-unknown。提交 Cargo.lock、package-lock.json、Node 版本和 npm workspaces。Rust 2024，根清单如下。

```toml
[workspace]
resolver = "3"
members = ["crates/*", "xtask"]

[workspace.package]
edition = "2024"
version = "0.1.0"

[workspace.lints.rust]
unsafe_code = "forbid"
```

每个成员继承 edition、version 和 lints。下表左列依赖右列，省略统一的 `heph-` 前缀。按行从上向下建，同行之间没有依赖。仅将有真实调用者和测试的成员加入工作区。

| crate | 直接内部依赖 | 首个可测试接口 |
|---|---|---|
| math、schema | 无 | 位运算和向量，组件 tag、字段单位、默认值及 sim 标记 |
| core、format | core → math、schema，format → schema、math | tick、输入、事件；规范读写、UID Pointer、逆补丁 |
| sim、workspace | sim → core、math、schema；workspace → format、schema | 纯 World 与查询；单写者、持久化、策略 |
| spatial、xr | spatial → sim、core、math、schema；xr → schema | 注册抓取系统；宿主量化器及 SimBackend |
| verify、wasm | verify → sim、spatial、format、schema；wasm → sim、spatial、xr、core、format | 断言、回放差异、证据草稿；同源浏览器内核 |
| daemon | core、format、sim、spatial、xr、workspace、verify、schema | 协议类型和客户端，启用 server 后组装服务 |
| cli、agent | daemon | 二进制 heph 与 heph-agent |
| xtask | schema、format | 生成物检查、依赖检查、测试编排 |

- `format` 将 JSON 转成 schema 中的类型，sim 消费已解析的输入。数值字段保留十进制词法，交给 math 精确舍入。schema 不依赖 sim。workspace 只存文件和证据引用，daemon 在锁外调用 verify，完成后重新核对目标修订。
- daemon 默认只编译客户端协议，服务端依赖均为 optional。cli 的 `serve` 启动入口启用 server，其他子命令及 agent 只调用客户端。单独执行 `cargo tree -p heph-agent` 检查无 sim 依赖。xtask 读取 cargo metadata 验证边界。
- math 用安全整数实现，core/sim 用 blake3、rand_chacha 的显式种子接口。format 用 serde_json 的 arbitrary_precision 和自写规范输出器，主机端用 Draft 2020-12 校验。daemon 使用 tokio、axum，cli 使用 clap。文件、时钟、随机设备、HTTP 和签名密钥留在宿主。
- wasm 同时产出 rlib、cdylib，绑定代码仅在 wasm32 编译。固定 wasm-bindgen 与匹配的 CLI 版本。原生测试直接调用相同的 Rust 门面。npm 包依赖方向为 `apps/web-studio → @heph/three-bridge → @heph/api`，three 是桥的 peerDependency。独立播放器组合桥与 wasm，Studio 可选 daemon 数据源。

## 3. 清单、场景与加载

[清单](../specs/schemas/project.schema.json)和[场景](../specs/schemas/scene.schema.json)保持 formatVersion 1。先按 Schema 检查，再由加载器补缺省值、解引用和检查能力。注册表生成器接管前用现有 Schema 做契约测试，接管后 CI 比较生成结果。以下是完整清单样例。

```json
{
  "formatVersion": 1,
  "id": "dev.heph.grab",
  "name": "Grab",
  "version": "0.1.0",
  "startScene": "scenes/main.scene.json",
  "mode": "mr",
  "dimensions": ["3d", "vr", "ar", "mr"],
  "xr": { "runtime": "webxr", "referenceSpace": "local-floor", "handTracking": true, "passthrough": true },
  "sim": { "fixedHz": 60, "determinism": "strict", "simContract": "1" },
  "render": { "backend": "threejs" },
  "export": {
    "targets": ["web", "threejs"],
    "web": { "backend": "threejs", "outDir": "dist/web" },
    "threejs": { "externalThree": true, "outDir": "dist/threejs" }
  }
}
```

- `mode` 默认 3d，`dimensions` 缺省为 [mode]，显式列表须包含启动模式。2D 和 3D 表现组件可混排。XR 沿用右手 Y 向上、米、−Z 前向。运行时缺省按桌面 openxr、浏览器 webxr 解析。referenceSpace 是引擎语义，适配器逐项协商，缺能力返回明确诊断。
- 渲染预览取 render.backend，网页发布取 export.web.backend，均默认 wgpu。首期实现 headless 和 threejs，wgpu、refraster 仅登记能力，未实现时预检失败。无头测试显式覆盖预览配置并记录实际后端。验证 near < far、目标 UID 存在、父链无环、材质与瓦片可解析、同实体无两套物理体。
- `threejs` 作为场景和实体的可选表现元数据，保留原有自由 meta。只映射 visible、renderOrder、frustumCulled 与隔离的 userData。保持作者数组顺序，规范输出 UTF-8、LF、两空格、注册表键序，组件按 ASCII 排序。旧清单不因读取而写回默认值。

## 4. 一次 tick 的实现

以下类型分属 math、core 和 sim。XRInputFrame 由 schema 定义。输入协议变更通过 simContract 迁移。

```rust
#[derive(Clone, Copy)]
pub struct DF32(pub u32);
#[derive(Clone, Copy)]
pub struct Fix32(pub i64);
pub struct EntityId(pub u64);
use heph_schema::XRInputFrame;
pub struct InputFrame {
    pub tick: u64, pub actions: u64, pub axes: [Fix32; 8],
    pub xr: Option<XRInputFrame>,
}
pub struct Receipt { pub tick: u64, pub digest: [u8; 32], pub systems: Vec<[u8; 32]> }
```

1. **数学**。DF32 拆解符号、指数、尾数，整数对齐并保留 guard/round/sticky 位，最近偶数舍入，保留次正规数，乘加分两次舍入，平方根用整数逐位法。NaN 规范到 0x7fc00000，提交前拒绝非有限值并清除负零。Fix32 用 Q32.32，乘除扩至 i128 后最近偶数舍入，加减显式 wrapping，除零饱和并置可回放错误位。向量测试覆盖半途值、次正规、进位、负数、溢出和除零。转向使用锁定系数的 DF32 sin_cos。
2. **加载**。按文件顺序分配 index 与 generation 各 32 位，建立 UID 双向表。World 持有按组件 tag 排列的 SoA 列、空闲表、命名 ChaCha8 流、事件、接触缓存、命令缓冲、tick 和前摘要。初始摘要覆盖未来会影响模拟的状态。每个系统按 namespace、UID、seed 派生独立流，快照保存计数器。
3. **推进**。`World::step(&mut self, frame: InputFrame) -> Result<Receipt, SimError>` 只接收下一 tick。输入从 0 开始，dt 由 1/fixedHz 一次舍入。输入、预更新、物理、动画、水、后更新、结构提交、摘要依次执行。空阶段保留顺序，声明未实现组件则拒载。读写冲突按稳定系统编号排序，环在加载时报错。首期串行，结构命令按系统编号和局部序号提交。
4. **物理**。XY 约束锁 Z 平移与 X/Y 转动，圆盒用二维接触法线，瓦片按层、行、列生成静态盒。3D 先做球、盒及射线。共用层过滤、半隐式欧拉和顺序冲量。默认确定性 BVH 按最长轴和 ID 分割，sweep-prune 按端点与 ID 排序。候选对按较小 ID、较大 ID、特征编号去重排序。热启动后默认速度 8 轮、位置 4 轮。触发器只发事件。射线同距取较小 ID，查询前后摘要不变。
5. **载具**。固定左前、右前、左后、右后顺序，沿局部 −Y 探测，轮荷取 max(0, k·压缩量 + c·压缩速度)。油门经扭矩曲线和档位驱动轮速，滑移与侧偏产生纵横力，摩擦圆限幅后在接地点施力。离地清轮荷。分别构造抱死、空转、过度横摆、松开方向输入，断言 abs、traction、stability、steering 改变对应遥测。轮速、前次压缩、档位及恢复计数均进快照。
6. **摘要与回滚**。按原型、实体索引、组件 tag 编码写集、私有状态和 RNG，事件即使消费也按产生顺序单独摘要。小端整数、变长字段加长度，无内存填充。以 initialDigest 为前值，按[内核 §4](../architecture/02-deterministic-kernel.md)串联 tick 和系统名称、摘要。只读快照使用 Arc 列页写时复制，保留分配器、事件、热启动、调度状态和前摘要。失败丢弃候选页。回放先比头和初值，再逐 tick 比系统，首次差异输出 UID、字段和双方原始位。

### XR 输入边界

按[架构 13 §5](../architecture/13-xr-spatial-and-web-threejs.md)实现 xrf/1。清单 mode、dimensions 分别对应其提案中的 default、modes。referenceSpace 的 local-floor 和 bounded-floor 分别映射到 xrRig.space 的 localFloor 和 stage，其余同名。显式设置冲突时拒载。xrAnchor、xrInteractable 分别生成运行时锚点和可交互目标。

OpenXR 在目标时刻定位，WebXR 缓存相邻显示帧并插值到 tick。位置按 2^-16 米量化为 i32，四元数统一 w ≥ 0 后用 smallest-three 编码。帧含 seq、session、granted_caps、origin_epoch(u16)、space、head、tracking、hands、gaze、pointers 和 events。双手记录 grip、aim、按钮与量化轴，关节模式由 spatial 从量化关节计算手势。缺失姿态写 None，重置递增 origin_epoch，释放旧抓取。按手序和最近射线确定目标，抓取偏移和所有权进模拟。锚点变更通过 AnchorUpdate 录制。首期固定世界锚点或跟随头手。

回放只消费已量化帧。预测显示姿态、透视图像及 GPU 合成留在表现层，禁录相机画面。首期 CI 使用合成输入和录制流，真机权限、持久锚点和 OpenXR 合成各自需要设备报告。未授权时不启动透视层，明确报告能力缺失。

## 5. Workspace 写入与验证

依据[协议](../agent/01-agent-protocol.md)和[格式](../architecture/12-data-and-project-format.md)，实现一个工作区单写者和多个固定修订的只读 play 会话。以下是存储边界，磁盘字段以 revision、policy、evidence Schema 为准。

| 对象 | 键和内容 | 不变量 |
|---|---|---|
| Tree | BTreeMap<相对路径, 内容哈希> | 仅项目输入，排除 .heph、构建输出和密钥，路径解析后仍在根内 |
| Revision | seq、parent、parentHash、treeHash、ops、inverseOps、changedFiles、tombstones | 初始 seq=1、parent=null、父哈希全零。对象只写一次，撤销追加新修订 |
| Lease | session、规范作用域、到期时间 | 默认 300 秒，上限 3600 秒，父子作用域相交，宿主负责过期 |
| Receipt 索引 | (session, clientOpId) → requestHash、原始响应引用 | 同参重试返回原结果，异参复用报 HEPH-CONTRACT-OPID-REUSE |
| Evidence 索引 | (seq, treeHash, claimId) → ev_id 列表 | 附加证据和声明状态通过追加记录派生，禁止改写原修订 |

**提交流程**

1. 校验身份、角色、deny 优先、操作参数及路径，核对幂等键。解析 UID Pointer，展开递归删除、move 来源及目标等实际写集。其他会话租约相交返回 `conflict.lease-held`。强制收回须角色和策略允许，记录审计。
2. 在 base=ifRevision 上应用全部 ops 得 ours，令当前树为 theirs。逐目标比较 base 与 theirs，未变则向 theirs 重放，异字段可合并。同字段双改、删除对修改、整数组替换遇并发修改均返回冲突和三方摘要。重新执行 test 条件和引用检查。以真实 head 生成逆操作和 mergedFrom，删除 UID 进入墓碑。dryRun 和 unchanged 不分配 seq。
3. 提交锁内复核 head、租约和策略，禁止候选策略给自身提权。先持久化内容对象和快照，再写临时修订、刷盘、原子发布修订，追加带 prevIndexHash 的索引并刷盘，以完整索引记录为提交点。最后更新 HEAD、物化工作树并返回。重启校验哈希链，截断未完整写入的尾行，隔离未提交对象，从最后有效索引重建 HEAD、幂等索引及物化任务。磁盘出现非预期内容先保存为外部修改，避免恢复时覆盖。
4. 验证器固定 treeHash，在隔离副本运行静态检查、规格和回放。附件记录 SHA-256、长度和作用，证据绑定 actor、scope、claimIds、config、environment、verifierVersion。headless 映射为 none，硬件 Three.js 映射为 gpu，具体实现写 config。结果分 passed、failed、error、inconclusive。只允许有效且匹配的 passed 解除声明。依赖变更标 stale，pendingFarm 不得证明跨平台一致。
5. **待统一的编码约定**。evidence Schema 的描述若保留派生 id 会产生自引用。建议以去掉 id、hash、signature 的规范载荷求 BLAKE3，分别加 ev_ 和 blake3: 前缀，Ed25519 签摘要原始字节。用固定向量冻结后再跨实现互认。revisionHash 按原定义排除 revisionHash 和 evidence。策略选择器如 check.clean 映射到内部声明类型时使用显式注册表，避免将含点字符串直接写入受限的 claims.type。
6. 导出前重验附件、签名、父证据、声明覆盖、测试削弱、独立验证和发布审批。threejs 先规范到平台 web，再执行 allowedTargets、网络和源码映射限制，保留原产物类型供审计。web 被拒时两个产物均拒。输出目录必须彼此隔离，拒绝覆盖项目输入和越界链接。

## 6. 一个服务，三个入口

daemon 在回环地址启动，凭据写入仅当前用户可读的 .heph/daemon.json。工作区事务与每个 play 的串行队列分离。长验证任务固定修订并可取消。新的提交不改变已启动的世界。

| 调用方 | 首期路径 | 契约测试 |
|---|---|---|
| [heph CLI](../specs/02-cli.md) | serve、check、test、export run，JSON 走 stdout，日志走 stderr | 检查错误退出 3，规格失败退出 10，成功退出 0 |
| heph-agent | stdio JSON-RPC 初始化、tools/list、tools/call、resources/read，经本地 WebSocket 转发 | 只列已实现工具，读取 heph://schema 资源，错误保留 code、pointer、hint |
| [Query API](../specs/01-query-api.md) | GET /v1/status、entities、events、digests、world/contacts，POST /v1/step、snapshot、restore、raycast | Bearer 失败 401，Heph-Play 隔离会话，GET 读取提交快照，POST 顺序执行 |

首个 MCP 集成测试用两个会话。A 通过 scene.read 取得 r，lease 锁住车身，scene.patch 以 dryRun 预览再用新 clientOpId 提交。B 写同范围应失败。释放后 B 基于 r 修改灯光应合并，基于 r 再改车身同字段应冲突。随后 check.run、test.run、evidence.get 读回新树证据。对两个相同初态会话分别执行 play.step 和以下 HTTP 请求，比较每 tick 完整摘要，不能只比较 Heph-Digest 短头。

```http
POST /v1/step HTTP/1.1
Authorization: Bearer <token>
Heph-Play: <playId>
Content-Type: application/json

{"ticks":120,"emit":["events","digests","contacts"],"digest":true}
```

## 7. Three.js 桥与 Web Studio

桥只读取已提交的局部变换。daemon 模式先暂停再分页读取 entities?detail=full，检查每页 Heph-Tick 一致，否则丢弃重读。WASM 模式从同一 Rust World 导出快照。桥内部统一为以下 TS 接口，tick 用十进制字符串跨越 JS 整数精度边界。

```ts
type Pose = {
  uid: string
  parent: string | null
  pos: [number, number, number]
  rot: [number, number, number, number]
  scale: [number, number, number]
}
type Frame = { treeHash: string, tick: string, digest: string, poses: Pose[] }
interface Bridge {
  load(scene: Scene): Promise<void>
  present(previous: Frame, current: Frame, alpha: number): void
  dispose(): void
}
```

Scene 从 @heph/api 导入。load 按 UID 建 Map，再接父子，避免依赖父实体排列。primitiveMesh 创建几何，camera 按 active、priority 和 UID 选取，light 映射到对应灯型。sprite2d 用带纹理平面，tilemap2d 按图集合批，camera2d 正交绘制。按 order、UID 稳定排序。present 只插值相邻同树帧，位置线性、四元数最短弧，恢复快照或切换修订立即清缓存。删除节点释放引用，最后一个使用者回收几何、材质和纹理。宿主传入的 renderer 由宿主管理。

- **Web Studio** 由 heph serve --studio 同源提供静态资源。一次性启动凭证换取限权会话，只在内存保存，服务端检查 Origin。左侧实体树，中间画布，右侧字段与补丁预览，底部显示 revision、tick、digest、事件和证据。点击车身修改 mass，先 dryRun 展示 diff，再提交并新开 play，保留旧会话对比。暂停、单步、恢复、保存回放都经同一服务。模拟写入只通过输入帧。
- **web** 输出 index.html、播放器、WASM、场景与带内容哈希的资产清单。**threejs** 输出 ESM、声明文件、WASM 和资产，提供 createPlayer、step、dispose。externalThree 默认复用宿主 three。现有 CLI 用目标 web 构建网页，另由 xtask 调用相同导出服务构建模块，待 CLI 目标枚举同步再公开简写。导出物不包含 daemon token 或编辑接口。
- **演示验收** 在本地静态服务器打开网页并另开最小宿主页导入 ESM。断开 daemon，回放 600 tick，对比原生摘要、过门事件和节点数。用 Playwright 检查可见画布、非空前景、选择高亮、恢复后位置、重复加载后资源计数和零控制台异常。无头浏览器使用软件 WebGL，像素不进入模拟摘要。

## 8. 施工顺序与绿色门禁

| 合入顺序 | 可运行增量 | 阻断条件 |
|---|---|---|
| 1 | math、schema、core、format、xtask，读写 kart-demo | 黄金位不一致、往返字节漂移、未知键被接受、旧清单或场景失败 |
| 2 | sim、spatial、xr，三个项目均可原生步进和恢复 | 触发事件错序、辅助无效、失跟未释放、恢复后任一系统摘要偏离 |
| 3 | workspace、verify，磁盘重启与证据核验 | 重试双提交、冲突覆盖、宕机丢已提交修订、篡改仍通过 |
| 4 | daemon、cli、agent，双会话端到端 | 网关与 HTTP 步进不一致、未授权写入、失败断言退出成功 |
| 5 | wasm、TS 桥、Studio、双导出 | 原生与 WASM 每 tick 不一致、页面依赖 daemon、模块无法独立导入 |

以下是实现完成后的根目录 CI 命令。xtask 的 wasm 子命令运行锁定版本的绑定生成器，e2e 负责临时工作区、启动服务、等待就绪、调用 CLI 与 MCP、关闭子进程。npm 脚本分别执行 tsc、Vitest、Vite 和 Playwright。预装工具链、浏览器及锁定依赖缓存后，运行阶段禁止外网。

```sh
cargo fmt --all -- --check
cargo build --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo test --locked --workspace --release
cargo run --locked -p xtask -- deps-check
cargo run --locked -p xtask -- schema-check
cargo build --locked -p heph-wasm --release --target wasm32-unknown-unknown
npm ci
cargo run --locked -p xtask -- wasm
npm run typecheck
npm test
npm run build
cargo run --locked -p xtask -- e2e
npm run test:browser
```

每个阶段仅运行已经引入的目标，最终合并必须完整跑通上述命令，缺产物、零用例、跳过必测场景均失败。保留逐系统摘要流、首个分叉、JUnit、浏览器日志与证据包。PR 对比本机 debug/release 和 Node WASM，夜间扩至 Windows、Linux、macOS arm64 和浏览器各 10,000 tick。并行调度落地后增加 1/4/16 线程矩阵。跨平台或设备报告缺失时相应声明保持待验证。完整脚本宿主、网络回滚、原生渲染器和全量工具目录继续按[工程计划](02-engineering-plan.md)交付。
