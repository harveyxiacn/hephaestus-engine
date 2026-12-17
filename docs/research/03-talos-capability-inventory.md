# 03 · Talos Engine 0.8.3 能力全清单

> **这是对"Talos Engine 可以做到的所有功能"的逐项盘点**，来源为 2026-12-17 官网 70 个页面 + 0.8.3 文档索引，经 REA 捕获。方法见 [01](01-rea-method-and-evidence.md)。
>
> 状态标记：
> ✅ **已交付**（Shipped，括号内为版本；0.8.3 为当前）
> 🟡 **Beta**（可用，官方称"低于质量线"）
> 🧪 **Experimental**（默认关闭，需在项目清单 `"experimental"` 中列出）
> 👁 **Preview / 测试中**
> 🕒 **计划中**（`v0.9.0` 或 `Later`，官方注明 "Directions, not promises"）
> 【官方称】= 厂商自测数字或声明，未独立复现。
>
> 逐项接口名请查附录：[A 工具 144](appendix/appendix-a-agent-tools.md) · [B Query/CLI](appendix/appendix-b-query-api-cli.md) · [C 组件/类型/清单/脚本](appendix/appendix-c-components-types-manifest-script.md) · [D 规则/运行时码](appendix/appendix-d-rule-and-runtime-codes.md)。

---

## 1. 平台、获取与版本

| 能力 | 状态 | 说明 |
|---|---|---|
| Windows 桌面引擎 + 编辑器 | ✅ 0.8.3 | Windows 10/11 64 位；显卡需 DirectX 12 或 Vulkan 当前驱动；仅桌面显卡测试过，笔记本/核显未测试（官方自述） |
| 启动器 Argus Hub | ✅ | 检查环境、下载/校验安装（MSI + SHA-256）、设备码登录、引擎版本管理、项目版本钉住（project pinning）、示例项目（Kart Starter、First-person `fp-starter` 等）、Start here 引导、原地升级并备份 |
| 邀请制早期测试 | ✅ | 申请制；Beta 条款 `beta-2026-12-16`；Beta 期免费商用/非商用、无版税/运行时费/席位费；已导出成品在资格终止后仍可继续分发 |
| Linux | 👁 | Linux x64 tarball 含编辑器与引擎，但无 Hub、无示例；导出 Linux 游戏需 ALSA 库（Ubuntu 24.04 需 `libasound2t64`）；v0.9.0 计划补齐三平台一致测试 |
| macOS | 🕒 v0.9.0 | 需 Mac 构建/签名；尚无成品 |
| Web 运行时 | 👁 | Web 导出为静态文件夹（WebGPU）；通过自动化浏览器测试；真实 GPU / Firefox / Safari 检查未完成；Web 端脚本运行时尚未实现全部 `ctx`（有 `web-unsupported` 错误） |
| Android | 🧪 | 导出器实验性 |
| 版本管理 | ✅ | 可执行文件可并列安装旧版本；项目可钉住版本；0.8.0/0.8.1/0.8.2 项目可直接在 0.8.3 打开；0.8.2 与 0.8.3 机器不能加入彼此的网络会话；0.8.2 的录制不能在 0.8.3 回放 |
| 崩溃恢复与报告 | 🟡 | 编辑器意外关闭后重开项目会提供未保存内容；导出游戏本地保存脱敏崩溃报告并排队（经玩家同意才发送）；**尚未上传**任何崩溃报告（v0.9.0 计划） |
| 遥测/诊断 | — | Beta 条款：可能发送崩溃报告、错误日志和基础技术信息（版本、OS、硬件）；使用分析（如有）在应用内设置与隐私声明中说明 |

---

## 2. AI 助手能力（Built for AI）

| 能力 | 状态 | 说明 |
|---|---|---|
| 内置 MCP 服务器 | ✅ 0.6.0 | `argus-agent`，stdio；Claude Code、Codex、Cursor、Gemini CLI、Grok、VS Code 等任何支持 MCP 的客户端；`argus-agent mcp install --for <tool>` 写各助手自己的 MCP 配置；项目内 `.mcp.json`（Claude Code）；`argus-agent setup` 一键接入 |
| 工具全量覆盖 | ✅ | 144 个工具（默认 42 + 20 工具集按需 `tools.enable`）；"几乎每个编辑器动作都是有文档的工具" |
| 内置 "Ask AI" 输入框 | ✅ 0.8.0 | 编辑器内直接向 AI 提需求 |
| 自动化试玩 `critic.play` | 🟡 Beta 0.6.0 | 无头运行内置试玩器，用真实控制器按场景 goal 顺序驱动玩家；报告每个 goal：到达 / 卡住 / 掉出世界 / 软锁 / 导航网格覆盖率；能发现死控件、软锁、脚本错误、无声；运行前有预检 |
| 静态批评器 `critic.check` | ✅ | 对场景文件的确定性检查：不可达 goal、悬空脚本模块、无法站立的几何等；保存编辑器编辑后再查 |
| UI 批评器 `critic.check_ui` | ✅ | 跨主题、UI 缩放、语言检查屏幕栈：文本溢出、出屏/重叠控件、对比度等 |
| 自测 `critic.selftest` / `--self-test` | ✅ | 无头回放脚本化场景（按键、按住动作、等待某屏幕/文本/goal），以判定结果退出 |
| 写入即检查 + 拒绝即解释 | ✅ | 每次写操作后 critic 检查；被拒时告知原因，让助手修根因而不是猜；规则码带解释与修复补丁建议 |
| 资产生成与复用 | 🧪 Beta/实验 | 先搜索共享资产库；无合适者才生成概念图/3D 模型；**付费步骤前先展示价格**；游戏就绪门禁（game-readiness gate）；记录来源（provenance）；可选支出上限与审批；`library.gate/generate/import/process/search/share`、Tripo 付费处理（smart_uv、auto_rig、retopo） |
| 多助手并行 | ✅ 0.8.0 | 多个 AI 同时工作；每助手视口光标；Agents 列显示谁在改什么；活动流按 AI 标记 |
| 活动流（Activity） | ✅ | 所有改动（人 + 各 Agent）进入活动流，按 AI 标记；可看 diff、一键 revert；`activity` 工具带游标（cursor）增量读取、roster、holds（人的"拦截/占用"） |
| 项目级记忆 `notes` | ✅ | `notes.append` / `notes.read`：为下一个会话记录决定、命名、失败、拒绝的含义 |
| 项目重放 `argus-agent replay` | ✅ | 把录制的助手会话在同一项目上重放：同样的引擎调用以同名 Agent 身份执行 |
| 自描述/知识包 | ✅ | `for-ai` 单文件包（knowledge pack `140e11531d80`）；`explain.api/component/rule/search`；`example.behaviour` 最小可编译样例；`argus://` 资源；`argus-agent tools` / `tool-arguments` |
| Critic 检查范围 | ✅ | 场景/清单/脚本/UI/VFX/着色器/材质/地形/植被/聚落等都有专门的规则与测量工具（见附录 D） |
| Agent 专用感知 | ✅ | `GET /feel`（给看不见听不见的 Agent 的手感数据）；`play.capture` 可选叠加碰撞体/导航/路径；`play.measure` 逐 tick 测量字段极值；`play.step` 精确步进；`play.wait_event` 等事件 |
| 助手之间/与人之间的"hold" | ✅ | `activity` 中 holds：人对某物的占用，Agent 应尊重 |
| 预算/审批 | 🟡 | 可选支出上限与付费步骤前确认（资产生成）；文档未给出统一的"每次会话 token/金额账本" |

---

## 3. 渲染与光照

**总体**：两套渲染器——**标准**与**高清（HD）**；同一份 WGSL 着色器（`.shader.wgsl`）两边通用。官方性能数字均在 RTX 3080 测得（【官方称】）。

| 能力 | 状态 | 说明 |
|---|---|---|
| 标准渲染器 | ✅ | 轻量；卡丁车场景 0.75 ms/帧（【官方称】） |
| HD 渲染器 | 🟡 Beta | 光追 GPU 要求；不可用时说明原因并回退 |
| Facet 虚拟化几何 | ✅ 0.7/0.8 | 数百万三角形、屏幕相关细节、磁盘流送；森林场景 4.3 ms/帧（【官方称】）；远景烘焙替身（billboards） |
| Solstice 实时 GI 与光追反射 | 🟡 Beta | HD 射线追踪全局光照/反射；`giVolume` 调整间接光强度 |
| 阴影 | ✅ | 缓存太阳阴影 + 点/聚光阴影；光追阴影 Beta；`light` 组件支持 castShadow、shadowTint、indirectIntensity |
| 物理天空 / 体积云 / 自动曝光 | ✅ | 物理天空、自动曝光；`GET/POST /environment` 实时查看与部分改写天空 |
| 雕刻体积云 | ✅ 🟡 0.8.0 | 甲板/积云/云塔/砧状云；从地面、上方、侧面保持形状；多人会话中所有人看到相同云；`cloud` 组件可手工放置单朵云；0.24–2.73 ms/帧（【官方称】） |
| 局部曝光 | ✅ 0.8.0 Beta | 同一画面里亮天空与暗室内都可读 |
| PBR 材质 | ✅ | 金属、清漆/金属闪片、背光叶片/布料、透明（顺序无关近似）、超分、MSAA；材质文件 `*.material.json` |
| 光照质量 | ✅ 0.8.0 | 灯光光束（light shafts，云隙光/灯柱）；皮肤透光（薄处透光）；0.8.3 支持最多 3,072 个点/聚光源 |
| 着色器面板 | 🟡 Beta | 编辑器内调颜色/滑块（来自代码声明）、错误提示、开销计量、实时预览；`shader.write/measure/preview/library` |
| 外观预设 | ✅ | 良好默认观感 + "sunny-midday" 晴天正午预设；`look.apply`、`look.*` 预设 |
| 纹理流送与帧节奏 | ✅ 0.8.2–0.8.3 | HD 大纹理按相机需要流入；0.8.3 更少显存、更少卡顿、帧间隔更稳、回菜单不卡、游戏运行时后台加载模型 |
| 大气/天空/云对多人一致 | ✅ | 会话内云位置一致（官方称） |
| 离线影片渲染 | ✅（自定义构建） | Orbital 短片用定制 Talos 构建离线渲染；每帧 64 采样覆盖快门区间，60 fps 成片保留运动模糊；说明引擎可被定制用于离线渲染（【官方称】） |
| 性能与纹理压缩 | ✅ | 每平台导出时纹理压缩；`argus cook` 预压缩纹理；`argus scene instance` 合并静态网格实例 |
| 计划 | 🕒 v0.9.0 | 更锐利地形与远景森林、两种渲染器外观趋同、更好半透明与皮肤 |
| 计划 | 🕒 Later | 头发与毛发（单根发丝/毛皮） |
| 工具栏（编辑器） | ✅ | 材质预览与测量（`material.preview/measure/compare`）、着色器面板、VFX 预览、look 预设 |

---

## 4. 世界构建（地形、水、植被、城镇、GIS）

| 能力 | 状态 | 说明 |
|---|---|---|
| 地形算子栈 | 🟡 Beta | 地形 = 确定性配方栈（`*.terrain.json` op stack：形状/噪声/侵蚀/整平/岸线等），同时生成绘制、碰撞、导航；`terrain.create/apply/edit/stack/sample/preview/stats/ops`；`terrainmod` 组件允许实体贡献移动算子（如建筑下的整平垫） |
| 地形材料规则 | ✅ | 按坡度/海拔/曲率自动分层（岩壁、高处积雪等）；`splat` 组件 |
| 地形雕刻/绘制 | ✅ | 编辑器工具；`terrain.edit` |
| 岩拱/悬挑 | ✅ 0.7.0 | 地形可生成岩石拱门与悬挑 |
| 命名地貌 / 世界配方 | ✅ 0.8.0 / 0.8.2 | 从命名地貌（landform）建地形；从 world recipe（尺寸、形状、气候、生物群系、地标）一键生成 |
| 海洋与天气 | ✅ 0.6.0（海洋核心 Stable）🟡 | FFT 风浪 + 最多 6 层涌浪；蒲福 0–12 级时间线；白浪/泡沫/飞沫；港口掩码（harbor mask）；5 种水体类型；水下雾与光柱；**CPU 侧波浪副本供物理使用**，使浮力在无头模式也成立；回放确定性 |
| 海岸/沙滩/碎浪 | ✅ 0.8.0 | 地形旁放海洋即自动生成：浅水变陡、破碎、沙滩泡沫、湿沙、清澈浅滩；5 个可调参数 |
| 湖泊/河流/瀑布 | 🟡 Beta / 🧪 | 由地形水文（drainage）生成湖泊与河流（`waterways` 组件）；水面漂浮物顺流而下；瀑布为 Experimental；`water` 组件为有界湖/池（盒/椭圆轮廓、平静或小浪、独立外观） |
| 浮力与船体 | ✅ | `buoyancy` 组件（探针浮力、阻力）；`hullMask`、`waterWake`；船随真实波浪起伏 |
| 植被/森林 | 🟡 Beta | 树木、灌木、草、野花带风动；阔叶树由**真实叶片几何**（非面片）构成（0.8.0 橡树/白桦）；针叶树仍用叶片卡片；植被笔刷（0.7.0）；`foliage` 组件与预设 `foliage.preset/generate/preview/species/stats`；实例化测试过 100 万实例无头运行（【官方称】） |
| 森林地被 | 🧪 | 林下地被（forest-floor ground cover） |
| 聚落/城镇生成 | ✅ 0.8.0 | 配方驱动：`terrain.create/apply` → `network.grow`（从种子点长街道网）→ `parcels.subdivide`（分地块、拟合模块化建筑原型）→ `dress`（按规则摆道具）→ `foliage.preset` → `settlement.generate`；村庄示例约 80 栋房子、大厅、石塔、约 14,000 株植物；预览 33 条街、109 地块、84 栋房（指南） |
| 建筑/围墙/桥梁生成 | ✅ | `building.generate`（模块化套件建筑，米）；`building.kit` 读取套件；`wall.generate`（城墙/塔/门/栅栏沿路径）；`bridge.generate`（石桥：拱、护栏、端塔） |
| 模块化套件 | ✅ | `kit.check/piece/sheet/validate`：读取/拟合模型为套件、contact sheet 预览、网格/枢轴/接缝/纹素密度校验 |
| 道路 | ✅ | `road` 组件（`.road.json` 生成带状路面、路缘、护栏、触发门、三角网格碰撞、中心线）；`junction` 组件（交汇口、圆角、停止线、车道）；`road.edit/sample`；`play.roads` 读取世界空间中心线采样（s、位置、切线、半宽、曲率、坡度） |
| 散布摆放 | ✅ | `scatter.place`（按规则在区域/多边形/路径上摆放道具、杂物、碎片，生成 instancedMesh）；`spline.mesh`（沿路径扫掠截面：管、盒、带、多边形——缆线、管道、轨道、路缘） |
| 真实地点（GIS） | ✅（第一方插件） | 地理数据插件：经纬度 → 高程、道路、建筑；可用第一方 geodata 插件由测绘数据生成可行走城区片段（0.8.2）；离线包；奥兰多示例：5.31 km²、3m49s 构建、143.9 km 道路/603 个路口、2,035 栋建筑、2,019 个 LiDAR 高度、7,262 棵树、Lake Eola；命令 `node plugins/geodata/scripts/area.mjs --city --offline ./pack --size-km 2.24 --project ./city --name orlando_5km`（228.5 s，【官方称】） |
| 交互式世界生成页 `/worlds/` | ✅ | 浏览器内、设备端生成可探索世界（Bellwater、Starfall Weald、Sunspire Aerie），可导出为可编辑的 Talos 项目；`argus-agent world-new` 把 world spec 变成可玩项目 |
| 计划 | 🕒 v0.9.0 | 巨型流送世界（大世界按块加载、寻路跨块工作）；地形/远景更锐利 |
| 计划 | 🕒 Later | 飞行/越野驾驶导航；远离原点的精度（超大坐标）；Squall 流体/特效系统（v0.9.0 列在下一版） |

---

## 5. 物理、载具与运动

| 能力 | 状态 | 说明 |
|---|---|---|
| 确定性刚体 | ✅ | 固定步长刚体、关节（joint：kind、anchor、limits、motor）、触发器（trigger：event、once）、碰撞层、射线/形状查询（`POST /raycast` 支持多射线）；`collider`、`rigidbody`、`joint`、`trigger` 组件；`POST /contacts` 类接触查询（`/contacts`） |
| 物理材质与细节 | ✅ | `PhysicsMaterial`、`PhysicsColliderDetail`、CCD、锁定轴、平面模式（planar） |
| 角色控制器 | ✅ | `controller` 组件（第一/第三人称、速度、跳跃、蹲、台阶、输入模式/基） |
| 轮式载具 | ✅ 0.6.0（" Cars, karts and boats that handle"） | 射线检测车轮 + 悬挂 + 轮胎抓地（`vehicle`/`wheel` 组件：底盘、传动、刹车、轮胎、空气动力、转向、辅助、恢复 `recovery: {to: "road"}`）；车辆预设与 **Kart Starter**（含漂移卡丁车手感）；道路跟随内置行为（0.7.0 起） |
| 船只 | ✅ | 船体随 FFT 海浪；推进器/舵；尾迹/泡沫/飞沫（`waterWake`）；示例"18 节救援 RHIB 顶 40 节风、约 4 m 浪"（Gallery） |
| 飞行器 | ✅ | `fixedWing` 组件（固定翼：按机型数据飞行动力学）；`multirotor` 组件（多旋翼/无人机：旋翼、飞控、推力比、电机时间常数、阻力、限速等）；`ctx.entity.pilot`/`ctx.entity.fly` 脚本接口；`argus direct` 用 LLM 通过 `GET /pilots` 驾驶有人席位（实验性工具） |
| 弹簧骨 | ✅ 0.7.0 | `springBones`：动画骨骼后的弹簧摆动（重力、阻尼、碰撞体） |
| 布料（旗/披风） | ✅ 0.8.3 | 旗帜/披风随风飘动（流体-结构简化） |
| 结构支撑查询 | ✅ 0.8.3 | 查询结构哪些部分失去支撑（为"可破坏物"铺路） |
| 玩家物理交互 | ✅ | 推、碰撞、载具撞击、`POST /entity/{id}/teleport` |
| 计划 | 🕒 Later | 布料/软体模拟、预破碎可回放破坏（Destruction）、布娃娃（Ragdolls）、动作匹配（Motion Matching）、更完整面部动画 |

---

## 6. 玩法与脚本

| 能力 | 状态 | 说明 |
|---|---|---|
| TypeScript 行为 | ✅ | 写在 `scenes/behaviors/<name>.ts`；对 `@argus/api` 的 `ctx` 编程（entity/world/nav/input/controller/animator/events/hud/time/camera/audio/particles/labels/render/strings/session 等 17 个命名空间，363 个 API 条目）；**类型检查通过才算落地**；QuickJS 解释执行 |
| 实时热重载 | ✅ | 运行中改脚本/场景/着色器立即生效；只有被编辑的脚本重新初始化并保留其保存的状态（`ctx.state`） |
| 状态保存 | ✅ | `ctx.save` 存储（`play.save` 读取/修改）；跨重载保留；`SessionHandle` |
| 场景目标 Goals | ✅ | `goal` 组件（id、labelKey、order）；自动试玩与进度判定围绕 goal；`/guides/goals-and-levels` |
| 录制与回放 | ✅ | 录制保存输入（`--save-replay`）；回放可从任意相机观看；回放可在修改后的项目上重放；`replay.verify`、`replay diff`、`replay inputs`；`play.measure`、`play.desync` |
| 会话/关卡控制 | ✅ | `ctx.session`（quit、restart 等）；`argus` 多场景切换 `POST /scene`；`POST /time` |
| NPC"思考角色" | ✅ 0.7.0 | 规则列表驱动的 NPC AI（`/guides/npc`："一个 NPC 类型就是一个 TypeScript 数据文件"）：阵营、移动/瞄准/说话、寻找掩体/侧翼/搜索查询；无需 LLM 在运行时 |
| 对话/任务系统 | 🕒 Later | 计划提供现成对话与任务积木（当前可用脚本 + `lipsync`/`face` 组件做表现） |
| 卡丁车起手模板 + 赛事 HUD 套件 | ✅ 0.7.0 | 倒计时、名次、圈速计时、小地图；`argus minimap-bake` 烘焙小地图；"15 分钟做一场卡丁车赛"指南 |
| 第一人称模板 `fp-starter` | ✅ | 带墙、柱、箱子的房间，鼠标视角、移动、射击、拾取 |
| 新手模板与指南 | ✅ | Start here、Starter course（第三人称收集、坡道、楼梯、上锁出口、重开键）、Kart、First-person、UI 指南、VFX、Shaders、Materials、Water、Vehicles、NPC、Physics、Input、Animation、Lighting、Clouds、Foliage、Look presets、Profiler、Self-test、Plugins、Training 系列、Multiplayer 系列 |
| 内置行为示例 | ✅ | `example.behaviour` 返回最小可编译行为（门、拾取、旋转、移动、触发、计时器、HUD、相机……） |
| 脚本性能 | ✅ | QuickJS 为解释器（官方指南专门讲如何写"便宜"的行为）；`profile.blame` 可按行为归因 |
| 脚本 API 规模 | ✅ | 363 个公开条目、17 个 `ctx` 命名空间；`ctx.entity` 提供 set/get/teleport/组件读写/驾驶/飞行等 |
| 计划 | 🕒 Later | 完整对话与任务；团队协作（编辑器内版本控制与合并）；云构建 |

---

## 7. 角色与动画

| 能力 | 状态 | 说明 |
|---|---|---|
| 动画状态机 | ✅ | `animator` 组件：states、parameters、blend trees、transitions、events、layers（遮罩层：上身动作叠加在移动上、附加倾斜）；`AnimState/AnimTransition/AnimLayer/BlendTree/BlendPoint` 等类型 |
| 混合与事件 | ✅ | 混合树、动画剪辑事件、根运动（rootMotion）、循环、速度参数（`AnimSpeedParam`） |
| IK | ✅ | `AnimIk`、脚部锁定 `AnimFootLock`（脚下踩稳）、`AnimPelvis`、`AnimLookAt`（带限位） |
| 分层身体部位动画 | ✅ 0.7.0 | 取消/命中窗口、武器/传感器骨骼挂点（`attach` 组件：跟随骨骼，可带触发器作为传感器报告 overlap 事件）、斜坡脚部贴合 |
| 重定向 | ✅ 0.7.0 | 人形重定向：FBX/BVH/glTF/Blender → 标准骨架；contact-sheet 预览；`AnimRetarget`、`rig.inspect` |
| 程序化次级运动 | ✅ | `springBones`（发辫、尾巴、披风等）；布料旗/披风（0.8.3） |
| 面部与口型 | 🧪 | `face`（眨眼、眼跳、眉毛/脸颊随声音、头部摆动）；`lipsync`（用 `audio` 组件播放的声音驱动模型口型 morph targets）——均实验性 |
| 人形角色动画指南 | ✅ | 导入模型、加 animator、播剪辑、切换、混合、循环、反应 |
| 运动匹配 / 布娃娃 / 更全面部 | 🕒 Later | 见第 21 节 |

---

## 8. 音频

| 能力 | 状态 | 说明 |
|---|---|---|
| 混音器 | ✅ | `crates/audio`（`src/mixer.rs`）；总线、总线状态、快照（snapshot）、效果；`AudioBus/AudioEffects/AudioSnapshot` 类型 |
| 声音事件数据化 | ✅ | `AudioEvent`（`ctx.audio.event` 按名触发）：层（asset / random / sequence / switch）、容器、参数、曲线（音量/音高随参数分段线性）、随机散布（`AudioEventScatter`：雨、鸟、远处枪声）、按表面切换脚步（`switch`）、限制/并发 |
| 定位声 | ✅ | 3D 定位（`audio` 组件：spatial、loop、volume、autoplay、range） |
| 载具引擎声 | ✅ | 随速度变化的引擎声 |
| 音效合成 `audio.synth` | 🟡 Beta | 用内置合成器按预设或在时间线上编排"声音"合成 WAV 资产并导入项目 |
| 背景音乐 | ✅ 0.7.0 Beta | 通过已连接的服务（用户自己的账号）生成，或导入已有文件（如 Suno 下载）；记录来源；场景自动循环；`music.add` |
| 音乐分层切换 | ✅ 0.6.0 | 脚本可按小节（bar）切换音乐层 |
| 无头音频验证 | ✅ | 无头/静音后端记录声音事件，`/feel` 报告"哪些声音开始了"，critic 能报"无声"；`feel/audio-*` 规则 |
| 计划 | 🕒 v0.9.0 | （无直接音频条目） |
| 计划 | 🕒 Later | 空间音频（被墙阻挡、按房间塑形）、自适应音乐（随动作在段落间移动） |

---

## 9. UI、2D、输入与无障碍

| 能力 | 状态 | 说明 |
|---|---|---|
| Web 风格 UI | ✅ | 文件 + TSX + 样式表（见 `/guides/ui`）；布局、样式、焦点、手柄导航、菜单内 3D 模型、触摸；`ctx.ui`、`ui.schema` 枚举全部样式属性/单位/选择器/伪类/角色/设计令牌/绑定/拒绝码 |
| 屏幕栈 | ✅ | `ctx.ui.push/pop`；屏幕模态、可关闭、点击穿透、输入上下文、焦点、props；`ui.screens`、`ui.tree`（读屏树：稳定 id、角色、类、逻辑/设备像素边界、状态） |
| UI 自动化测试 | ✅ | `ui.push/pop/activate/focus/input/theme/locale/scale/viewport`：可按 id 点击/聚焦/注入指针与导航事件、切主题/语言/缩放/分辨率做截图矩阵 |
| UI 批评器 | ✅ | 跨主题、缩放、语言：文本溢出、出屏/重叠、对比度等 |
| UI 统计 | ✅ | `GET /ui/stats`：上一帧 UI 开销（时间、绘制调用、四边形、文本数）与每屏布局次数、上次弄脏布局的原因 |
| 设计令牌与主题 | ✅ | CSS 变量式令牌、主题切换、设计系统一致性检查（`ui.style.*`、`ui.theme.*` 规则码） |
| 本地化 | ✅ | 语言文件 `locale`；运行时切语言；`ui.locale`；阿拉伯语等 RTL 处理（已知问题：以数字开头的阿拉伯语文本可能丢失数字）；`[[key]]` 文本键 |
| 2D 游戏 | ✅ | `sprite`（帧、动画剪辑与事件、锚点、billboard、排序层）、`tilemap`（瓦片集、图层、图例、cell 尺寸、alpha 阈值、受光）、2D 光照法线贴图、像素完美相机（0.8.0 Beta）、2D 精灵动画事件 |
| 瓦片地图编辑器 | ✅ | 图层、直线工具、多瓦片笔刷 |
| 输入 | ✅ | 命名输入动作（`meta.input`）：键盘/鼠标/手柄/触摸；重映射；`ActionBinding/ActionState/TouchRegion/TouchBinding`；手柄导航；脚本 `ctx.input`；输入映射与按键保存在项目/玩家设置 |
| 玩家设置 | ✅ 0.8.2 | 三种色盲滤镜、亮度、文字大小、字幕（对白） |
| 屏幕阅读器 | 🕒 Later | 游戏内屏幕阅读器支持（当前有 UI 树/语义角色作为基础） |
| 翻译工具 | 🕒 Later | 编辑器内管理翻译文本（当前可发多语言文件并运行时切换） |
| 触摸控件映射 | ✅ | 屏幕区域 → 动作（摇杆/视角拖动/按钮/点按） |
| 计划 | 🕒 v0.9.0 | "更快的第一个小时"：更清晰启动步骤、更平实错误信息、更多示例 |

---

## 10. 特效（VFX）

| 能力 | 状态 | 说明 |
|---|---|---|
| 粒子/特效数据 | ✅ 0.7.0 | `*.vfx.json`：1–8 个发射器；`vfx.read/describe/patch/report/sheet/explain`；粒子 `particles` 组件可引用预设/效果；`ParticlePreset` |
| 2D 气体场 | ✅ 0.8.0 | 粒子驱动的 2D 气体场（烟、雾）；`vfx bake` 可离线烘焙为循环翻页动画（flipbook），在所有渲染器作为单张精灵播放 |
| VFX 测量与校验 | ✅ | 无 GPU 测量：寿命、屏幕尺寸、存活数、内存、警告；`vfx report/sheet/clip/diff/baseline/check`（相对基线容差回归）；`vfx.explain` 给修复建议 |
| 场景特效 | ✅ | 预设特效库（烟花、晨露蒸汽、激流白水、彩带、霜击、合成波网格、凤凰重生、地磁脉冲、沙暴、炉渣辉光等官方 VFX 资产）；粒子发射器、子发射器（"N emitters"） |
| 编辑器预览 | ✅ | VFX 预览面板 |
| 计划 | 🕒 v0.9.0 | **Squall**：新特效与流体系统，加入流体模拟与更多现成特效 |

---

## 11. 编辑器与工作流

| 能力 | 状态 | 说明 |
|---|---|---|
| 编辑器内 Play | ✅ | 慢放/快放；弹出自由相机（eject）；Simulate（无输入运行，0.6.0 Beta）；Play 时 Sequencer 只读 |
| 运行中编辑 | ✅ | 改脚本/场景/着色器不重启即可见；编辑过的脚本保留已保存状态 |
| 确定性步进 | ✅ | `play.step` 暂停并按固定 tick 推进；`play.input` 通过绑定键触发动作 |
| 场景/实体编辑 | ✅ | Outliner（选中、隐藏、隔离、锁定）、内容浏览器、字段检查器、撤销；`editor.set/state/capture/controls/click/hover/key/type` |
| 多场景 | ✅ | `scene.list/open/patch/read`；`POST /scene` 切换运行世界 |
| 预制体 | ✅ 0.7.0 | 嵌套预制体，带循环检测；`prefab`（子树立为预制体 + 实例）、`prefab.place`（多个实例一个撤销步）；`entity.copy/paste` |
| 毛坯与对齐工具 | ✅ | `entity.align`（3+ 点对刚体/相似对齐，可只测量）、`entity.fit_proxies`（为网格拟合静态碰撞盒）、`asset.ruler`（单位标定） |
| 插件系统 | ✅ | 第一方/受信插件由启动器安装；`plugin` 工具与 `argus plugin`（list/info/add/remove/attach/pack/run、key set/list）；首批：移动套件（翻越、翻滚、游泳、攀爬）、能力系统、运行时建造、射击套件（0.8.2）、DIS 网络、教官控制台、评分卡、数字孪生、Globe、海事套件、地理数据；插件可带脚本、行为与设置、密钥（按主机存储） |
| Profiler | ✅ | 每一帧对照预算；点击尖峰看时间线与火焰图；**常开飞行记录仪**（环形缓冲）；`profile.view`（strip/timeline/flame/heat）、`profile.capture`（保存最近几秒、列表、读取、导出 Perfetto trace，脱敏）、`profile.blame`（按行为/阶段/实体/绘制组/物理/资产内存/加载阶段归因）、`profile.explain`（按预估节省排序的原因 + 证据 + 建议改动）、`profile.diff`（重放旧捕获对比编辑后项目或另一捕获，带噪声带）
| Sequencer（相机时间线） | ✅ 0.8.0 | 每场景一份镜头表：5 种镜头（hold、path、orbit、follow、two-shot）；切镜/混合；从视口取关键帧；重定时；一个撤销步；游戏/录制共用；约 40 tokens 的工具面；给 AI 的 contact sheet；局限：仅相机（无动画/音频轨）、无拖拽排序 |
| 呈现视图（Presentation view） | ✅ | 干净的展示/录屏视图 |
| 报告 bug | ✅ | 编辑器 `Help > Report a bug…`（Ctrl+Shift+F1）；启动器顶栏；可选择是否附日志；附日志时带 24 小时内最新崩溃记录；`/report/` 说明 |
| 无头/服务模式 | ✅ | `editor.start`（启动编辑器并等待控制端点）、`argus run`（加载项目/场景、运行、渲染 PNG、可选保持服务与监视） |
| 计划 | 🕒 v0.9.0 | "更快的第一个小时" |
| 计划 | 🕒 Later | 团队协作（编辑器内版本控制与合并场景）；过场动画时间线（相机 + 动画 + 声音同步）；社区资产库（公共共享） |

---

## 12. 多人

| 能力 | 状态 | 说明 |
|---|---|---|
| 回滚网络 | 👁 0.8.0 Preview（LAN/tailnet） | 每台机器跑完整模拟，只传输入 + 校验和；断开/重连/中途加入；`argus relay`（席位、时钟、广播每 tick 输入）、`argus relay-host`（一个 relay 托管多个房间，每房间独立 checker 跑一份游戏验证每 tick）、`argus relay-pass keygen/sign`（签名通行证）、`argus room-host`、`argus room-play`（本机多个玩家并排窗口）、`argus net-test`（一条命令本机测试：relay + 模拟对等端 + 按 tick 发所有席位输入）、`argus net-bot`（负载机器人）、`argus net-bridge`（stdin 行 JSON → 席位输入，把外部实体接入） |
| 规模 | 👁 | LAN/tailnet 下最高 1,024 玩家（0.8.0，【官方称】）；开发分支证明：5,000 脚本化席位，3 台机器，0 不一致；relay 占 1/3 核、94 MB；每玩家 38 B/s；40 秒会话 14.5 MB；tick 模拟 13–20 ms；RTX 3080 绘制 15 ms；30 Hz sealed ticks |
| 设计取舍 | — | 官方明示：不是互联网多人；确认的 tick 意味着本地输入被延迟；尚无 60 fps 的 5,000 实窗；无角色间碰撞/转向；仅引擎内（**导出游戏与浏览器不能加入**） |
| 本地同屏 | ✅ 0.7.0 | 沙发合作：最多 4 名本地玩家，分屏或共享相机；`ctx.views`（最多 4 视图、布局、rect） |
| 多人脚本指南 | ✅ | `Writing a networked-ready game`（哪些 `ctx` 可回滚安全使用） |
| 计划 | 🕒 v0.9.0 | **在线多人**（互联网）；三平台（Win/Linux/Web）同功能同测试 |
| 计划 | 🕒 Later | 专用服务器、匹配与排行榜、Voice chat、云构建、主机平台探索、带沙箱脚本的 Modding |

---

## 13. 平台、构建与发布

| 能力 | 状态 | 说明 |
|---|---|---|
| Windows 导出 | ✅ | 单个 `.exe`，玩家机器无需安装任何东西；首次启动解包引擎（数秒），之后约 1 秒；`export.compose`（从 Ready 构建合成）、`export.run`（无窗口离屏启动、返回屏幕栈与首帧 PNG）、`export.info`（载荷：场景、引擎、源码修订、品牌） |
| 导出规则检查 | ✅ | 拒绝 Windows 不合法文件名（大小写仅差、`< > " \| ? *`、结尾点/空格、`CON/AUX/NUL/COM1/LPT1` 等）；大小写不一致路径 `project-path-missing`；报错点名文件并给修正建议 |
| 纹理/资源预烹饪 | ✅ | `argus cook` 预压缩模型纹理，玩家机器不再压缩；导出按平台压缩纹理 |
| Web 导出 | 👁 | 静态文件夹（WebGPU）；`argus nav-bake` 输出 `.navbake` 供浏览器构建寻路（Web 无烘焙能力）；通过自动浏览器测试，真实 GPU/跨浏览器未验证 |
| Linux 导出 | 👁 | tarball；需要 ALSA |
| Android 导出 | 🧪 | 实验性 |
| VR / XR | 👁 | 引擎内 OpenXR（`xrOrigin` 组件、`ctx.xr` 手部追踪/震动）；桌面无头模拟 `argus run --xr-sim`；**导出游戏无 VR**（v0.9.0 计划） |
| 品牌/设置 | ✅ | 导出品牌（`export.info` 含 branding）；`project.settings.set` 三路合并；`project-settings` 清单字段 |
| 平台一致性 | 👁 | 官方承认三大平台仍有差距；v0.9.0 目标"每个版本 Windows/Linux/Web 同功能同测试" |
| 发布计划 | 🕒 Later | 手机画质档位、云构建、主机（探索中）、带脚本沙箱的 Modding、崩溃报告上传 |

---

## 14. 培训与仿真

| 能力 | 状态 | 说明 |
|---|---|---|
| 培训场景 | ✅ | `/training/`：驾驶、海事、应急响应、地面作业；`/guides/training*` 系列（第一天穿越 Drive、事件与指标与评分卡、教官、复盘）；`training-events-scorecards` |
| 录制/回放 | ✅ | 录制保存输入；任意相机回看；在修改后的工程回放 |
| 确定性仿真 | ✅ | `/determinism/`：录制 = 输入；教官操作也是输入并可回放；**可倒回到任意时刻**；逐秒自检指纹，不一致时指出第几秒、哪一部分；夜间对 7 个场景（救护车、消防车 ABS/ESC、160 人人群等；每场景 10 秒）比对 Win 与 Linux；**局限**：同一台 PC、不是跨 CPU、版本锁定、模拟而非画面 |
| 教官控制台 | ✅ 0.8.0（第一方插件） | `training-instructor` 指南；注入事件、控制台 |
| 复盘（After-action review） | ✅ | `training-review` 指南 |
| 事件、指标与评分卡 | ✅ | 插件：事件、指标、scorecard |
| DIS 网络 | ✅ 0.8.0（第一方插件） | 分布式交互仿真协议接入 |
| 无头自测 | ✅ | `critic.selftest`；`--self-test <scenario>` 在引擎内回放场景并以判定退出 |

---

## 15. 数字孪生（企业插件）

| 能力 | 状态 | 说明 |
|---|---|---|
| 2D 平面图 → 3D | ✅（企业插件，`/training/digital-twinning/`） | 离线/气隙环境；2D 平面图/CAD/PDF + 现场照片 → 1:1 多层可行走几何；门/铰链/锁/开关/疏散/视线/掩体 |
| 照片标定材质 | ✅ | 由照片标定的 PBR 反照率/法线/粗糙度 |
| 审计溯源 | ✅ | 4 类审计来源：Measured Plan / Scaled Geometry / Photo-Matched PBR / Architectural Standard |
| 运行环境 | ✅ | 90 Hz OpenXR；Win/Linux；AI 引导漫游（AI walkthrough） |
| 离线 | ✅ | 气隙可用（离线安装包 + 离线包） |

---

## 16. Globe 与地理数据

| 能力 | 状态 | 说明 |
|---|---|---|
| Globe 插件 | ✅ 0.8.0（按团队启用） | 从轨道到屋顶任意缩放；免费开放数据（Mapzen/AWS 地形、NASA Blue Marble/GIBS、USDA/USGS 影像、城市 3D 模型如赫尔辛基）；可接自有城市/影像/地形服务器；密钥存于机器；离线预取；60 fps 飞入（RTX 3080，【官方称】）；新开 Claude Sonnet 会话通过 3 项任务（官方演示） |
| Geodata 插件 | ✅ | 见第 4 节"真实地点（GIS）"：OSM 风格城市生成、LiDAR 高度；`argus-agent world-new` |

---

## 17. 行业方案、示例与演示内容

| 方案/内容 | 状态 | 说明 |
|---|---|---|
| 游戏 | ✅ | `/uses/gaming/`：Orbital 太空战短片、Cloudcourt（宫殿场景与角色 Mei）、Widowtide（海上风暴）、Last Train、平台跳跃、卡丁车、第一人称；Orbital 用定制构建离线渲染（见 §3） |
| Web / 移动 | 👁 | `/uses/web/`、`/uses/mobile/`：Web 预览与移动端方向（Android 导出实验性、手机画质档位 Later） |
| 公共安全 | ✅ 演示 | County Response：雨夜车祸；救护车与消防；IK 乘员；程序化道路生成器 |
| 海事 | ✅ 套件 | 海事插件套件：海况/天气、船体（浮力、推进器、舵）、尾迹/飞沫/漂浮、培训插件、运动平台插件（运动座椅）、舵机仪表 |
| 飞行仿真 | ✅ 演示 | F-16 演示（座舱部分为装饰）；固定翼飞行模型；`argus direct` LLM 驾驶实验 |
| 交互式世界页 `/worlds/` | ✅ | 见 §4 |
| Gallery | ✅ | 16 组引擎内截图/视频（Meridian、Gullhaven、Into a gale、海滩、云塔、水下、六种材质、海洋天气、AI 助手、车辆/船、体积云 4 组、真实叶片树、18,523 株植物草甸 23–49M 三角形约 50 fps RTX 3080 2560×1440 开光追【官方称】） |
| 对比/Showdown | ✅ | Talos vs Unreal 5.8 vs three.js；多引擎 MCP 对比 |

---

## 18. 资产库、生成与市场

| 能力 | 状态 | 说明 |
|---|---|---|
| 资产库（项目/共享） | ✅ 0.7.0 | 存放生成、导入或复用的模型以便跨项目再用；`library.search/gate/import/process/generate/share`；新安装默认本地；可配置共享库（含评分与下载数） |
| 生成资产 | 🧪 | 见 §2；先搜后生成；付费步骤预报价；就绪门禁（`library.gate`）；`library.process`：Tripo 付费处理（smart_uv、auto_rig 默认 mixamo 预设、retopo faceLimit）；生成/导入记录 `AssetProvenance` |
| 资产导入/烹饪 | ✅ | GLB、FBX（经用户 Blender）、OGG/WAV/FLAC/MP3、TTF/OTF；`asset.import/place/live/reprocess/ruler/derived`；`asset.live` 热推 GLB 立即重载；`asset.fidelity` 渲染比对参考图（轮廓 IoU、5 段宽度误差、饱和度/暗金属检查、红青差异图） |
| 市场 `/marketplace/` | ✅（页面） | 官网列：7,290 个免费资产、1 个创作者（Talos Engine）、每个模型经引擎检查；分类：3D 模型 2,747、材质 2,876、VFX 200、音频 1,437、脚本 30；纹理/场景/世界"即将推出"；揭晓预告片 51 个模型可下 ZIP/GLB（Cloudcourt 23、Orbital 5、Widowtide 8、Last Train 15）；**Agent 可搜可装**：`GET /marketplace/api/search?q=kart&maxTriangles=25000&sort=downloads`（按种类、场景、风格、许可、面数过滤；按下载/日期/三角形排序；一次调用装入项目）；上传/分享（引擎检查、打标签、署名） |
| 许可 | ✅ | `library.share`：gate-passed、`attest:true`、默认 CC0-1.0；服务方资产需策略清理后分层与同意；市场免费资产；`licence` 前缀规则码 19 条（记录来源/许可） |

---

## 19. 文档、知识包与开发者体验

| 能力 | 状态 | 说明 |
|---|---|---|
| 文档站 | ✅ | `docs.talosengine.ai` 0.8：每页有纯 Markdown 孪生、Copy for AI 按钮、`llms.txt` 索引（0.6/0.7/0.8 系列）、`for-ai` 单文件包（0.8.3，102,903 字节）、whats-changed、changelog、guides（39 篇） |
| 文档由源码生成 | ✅（官方称） | "Every page here is generated from the engine's own sources" |
| 知识检索工具 | ✅ | `explain.api/component/rule/search`、`example.behaviour`、`terrain.ops`、`vfx.describe`、`shader.library`、`ui.schema`、`argus-agent tool-arguments` |
| 资源协议 | ✅ | `argus://docs/...`、`argus://contract/scene` 等 |
| 迁移 | ✅ | `argus project migrate`（报告、应用或撤销升级）；`argus-agent world-new`；系列内项目兼容；Breaking changes 指南（承诺草案） |
| 版本/系列 | ✅ | 0.6 / 0.7 / 0.8 三个系列文档；同系列项目直接打开；跨版本机器不互通网络会话、录制不跨版本 |
| 入门 | ✅ | `/start/` 一段提示词完成安装、登录、建项目、接入 AI；Start here 指南 ~10 分钟到可发送的游戏；`argus-agent setup` 写 `.mcp.json` |
| 错误信息 | ✅ | 规则码消息以代码开头；`explain.rule` 给严重级、触发条件、指向位置、是否提供修复补丁；运行时码 525 条（HTTP 状态类如 `unavailable` 503、`unsupported` 501、`unsupported_media_type` 415） |
| 基准与教育内容 | ✅ | "同一扇坏门"测试（`/fieldwork/door-test.txt` 可下载：测试、期望结果、空白评分卡）；Cloudcourt 路线 CSV；Widowtide 浪花对比；Orbital 光照四通道拆解；"15 分钟卡丁车赛"；城镇生成 |

---

## 20. 质量标签、已知问题与限制（来自 `/known-issues/` 与各页）

**Beta（可用但低于质量线）**：地形、水（湖/河/岸/水线）、植被（含蕨类预设）、光照与 GI、角色与动画、载具、特效、编辑器本身。

**Experimental（默认关闭，需项目清单 `"experimental"` 声明）**：瀑布、森林地被、口型同步、Android 导出器、资产生成。

**官方自曝的已知问题（0.8.3 节选）**：

- 0.8.2 与 0.8.3 机器不能加入彼此的网络会话；0.8.2 录制不能在 0.8.3 回放；0.8.0–0.8.2 项目可在 0.8.3 打开。
- 登录需邀请邮箱；离线安装包不能登录，只能用测试令牌或离线包。
- 新第一人称项目可能偏暗偏平（提高曝光/环境光）。
- 卡丁车车头撞墙打方向盘可能卡住、擦到细柱可能打转（按 R/Y 或 3 秒自动复位）；AI 自建车辆若无 `recovery` 块不会自动复位；**车辆 assists（牵引力/稳定/转向辅助）暂不生效，尽管描述里列了它们**。
- 导出：Windows 非法文件名/大小写冲突被拒；首次启动解包数秒。
- Linux 无 Hub/示例；导出游戏需 ALSA。
- 以数字开头的阿拉伯语文本可能丢数字。
- 仅测试桌面显卡；笔记本/核显未测。

**其他限制（各页明示）**：确定性不跨 CPU、版本锁定、只保证模拟不保证画面；回滚多人非互联网、导出游戏/浏览器不可加入、5,000 席位的 30 Hz 证明不是 60 fps 实时窗口、无角色间碰撞；Sequencer 仅相机、无动画/音频轨、无拖拽排序；Web 导出未在真实 GPU/Firefox/Safari 验证；VR 仅引擎内；F-16 座舱部分装饰；Orbital 为定制构建离线渲染。

---

## 21. 路线图（官方路线图页的去重并集）

### v0.9.0（Next release，10 项）

1. 更锐利的地形与远景森林；两种渲染器外观趋同。
2. 更好的半透明与皮肤。
3. 巨型流送世界（按玩家位置分块加载，寻路跨块）。
4. Squall：新特效与流体系统（流体模拟 + 更多现成特效）。
5. "更快的第一个小时"：更清晰启动步骤、更平实错误信息、更多示例。
6. 在线多人（互联网；当前仅 LAN/tailnet）。
7. Windows/Linux/Web 每版同功能同测试。
8. 手机与 Mac（Android/iPhone/Mac 构建；当前 Android 实验性、Mac/iPhone 需 Mac 签名构建）。
9. 导出游戏中的 VR（当前 OpenXR 仅引擎内）。
10. 崩溃报告（把玩家本地脱敏崩溃报告发送给开发者；当前只排队不发送）。

### Later（22 项，无发布日期，"方向而非承诺"）

头发与毛发；更多移动方式（飞行导航、越野驾驶导航）；远离原点的精度；更多角色工具（布娃娃、更完整面部）；动作匹配（Motion Matching）；布料与软体；可回放破坏（预破碎）；对话与任务；空间音频；自适应音乐；团队协作（编辑器内版本控制与场景合并）；电影化时间线（动画/声音与相机同步）；社区资产库；专用服务器；匹配与排行榜；语音聊天；手机画质档位；云构建；主机支持（探索中）；Modding（玩家自定义关卡/资产/沙箱脚本）；无障碍（屏幕阅读器）；翻译工具。

---

## 22. 数字汇总表

| 项目 | 数量 | 出处 |
|---|---|---|
| 已捕获站点页面 | 70（sitemap 76 条中 67 条 + 首页 + 站外 2 页） | 本文档 §调研方法 |
| 文档索引页面（0.8） | 12 个索引页 + 纯文本包 | 调研方法 |
| Agent 工具 | **144**（默认 42 + 20 工具集 102） | 附录 A |
| 工具集 | 20（14 个有 token 估算：412–1,836） | 附录 A |
| 场景组件 | **47** | 附录 C.1 |
| 场景类型 | **173** | 附录 C.2 |
| 项目清单条目 | 72（索引列出；文档页 89 页含分组页） | 附录 C.3 |
| 脚本 API 条目 | **363**（17 个 `ctx` 命名空间） | 附录 C.4 |
| Query API 端点 | 索引逐条 28（+ 合集页 68 短条目 = 96 页） | 附录 B.1 |
| CLI 条目 | 逐条 51（+ 合集页 10 短条目） | 附录 B.2 |
| 规则码 | 索引 392；for-ai 包按严重级 373（Error 236 / Warning 126 / Info 11） | 附录 D.1 |
| 运行时错误码 | **525** | 附录 D.2 |
| 清单校验诊断 | 50 | 附录 D 注 |
| 版本 | 0.8.3；前序 0.8.0/0.8.1/0.8.2；系列 0.6/0.7/0.8 | 官网 |
| 定价（计划，2027-03-01 起） | 社区免费（≤$1M 收入且 ≤$3M 融资）；Pro $150/人/月；企业定制；前 100 家 Pro 工作室 5 折 | `/licensing/`、首页 |
| 市场资产（官网列） | 7,290 免费：模型 2,747、材质 2,876、VFX 200、音频 1,437、脚本 30 | `/marketplace/` |
| 已知问题 | 官方按 8 个类别列出（见 §20） | `/known-issues/` |
| Roadmap | v0.9.0：10 项；Later：22 项 | `/roadmap/` |
