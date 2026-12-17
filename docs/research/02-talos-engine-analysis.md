# 02 · Talos Engine 深度分析

> 材料截至 2026-12-17。标注约定：**【观察】**= Talos 官网/文档原文所述；**【推断】**= 我们基于公开材料的判断，可能出错；**【设计】**= 对 Hephaestus 的启示。证据来源见 [01-rea-method-and-evidence.md](01-rea-method-and-evidence.md)，功能逐项清单见 [03-talos-capability-inventory.md](03-talos-capability-inventory.md)。

---

## 1. 一句话概括

**【观察】** Talos Engine 是 Cadarn Inc.（美国特拉华州）出品的 3D 游戏引擎，卖点是"**AI game engine for Claude Code, Codex and Cursor. Describe the Game. Your AI assistant builds it.**"：引擎自带 MCP 服务器，把几乎全部编辑器能力暴露为 144 个有文档的工具；AI 助手写 TypeScript 行为、改场景、运行游戏、让内置 critic 检查并自动试玩；所有改动进入活动流，可看 diff、一键回退。当前版本 **0.8.3**，Windows 10/11 64 位，**邀请制早期测试**，Beta 期间免费商用、无版税。

**【推断】** 它不是"给传统引擎加一个 MCP 插件"，而是**以 Agent 为第一用户重新设计的引擎**：数据模型（规范 JSON 场景 + 规则契约）、运行时（本地 HTTP Query API + 确定性固定步长 + 无头运行）、内容生产（程序化世界 + 资产库/生成）、验证（critic + 自动试玩 + 录制回放）都围绕"让一个看不见、听不见的 LLM 能读写、能试、能修"来组织。人类编辑器存在，但官方自己在 `/why/` 承认在成熟度与人类编辑器质量上落后。

---

## 2. 公司与商业

| 项目 | 内容（【观察】） |
|---|---|
| 运营方 | Cadarn Inc.，8 The Green, Suite B, Dover, DE 19901；Beta 条款适用佛罗里达州法、橙县法院管辖 |
| 联系 | support@cadarn.ai、feedback@cadarn.ai、privacy@cadarn.ai；邀请申请 `join.talosengine.ai/talos` |
| 商标/权属 | "Talos" 与 "Talos Engine" 为 Cadarn 经许可使用的商标；软件归其许可方所有，"licensed, not sold" |
| 当前获取方式 | 邀请制；官网 `/start/` 给 AI 助手的安装提示：校验 Windows 10/11 x64 → 读取 `downloads.talosengine.ai/launcher/latest.json`（MSI + SHA-256）→ `msiexec /qn` 安装到 `%LOCALAPPDATA%\Argus\launcher\argus-hub.exe` → `--login` 设备码 → `--install --json` → `--install-sample kart-starter --json` → `--connect-ai "<folder>" --for <claude\|codex\|cursor\|gemini\|grok\|vscode\|other>` |
| Beta 条款 | 版本 `beta-2026-12-16`；Beta **免费用于商业与非商业**；用户保留自己内容的所有权；可分发导出成品中的运行时组件；**无版税、无运行时费、无席位费**；无自动转付费；限制逆向、绕过访问控制等；Beta 可随时终止，但已合规导出的项目可继续分发 |
| 公开计划定价（Beta 之后，目标 2027-03-01） | Community：免费（年总收入 ≤ $1M 且 12 个月融资 ≤ $3M）；Professional：$150/开发者/月（**AI Agent 不需要席位**）；Enterprise：定制（支持、集成、源码协议）；前 100 家付费 Pro 工作室 5 折最多 10 席（$75/人/月）；六周试点费可抵扣年费 |
| 公开对比对象 | `/compare/`：Talos vs Unreal Engine 5.8 vs three.js（Talos：TypeScript、Windows 编辑器、Win/Linux/Web 预览、源码不公开、内置 MCP、早期 Beta、Beta 无版税）；`/compare/engine-mcp/`：对比 Unity 官方 AI 工具包（Unity 6 开放 Beta）、Unreal 内置实验性 MCP 插件（actor/蓝图/控件蓝图/材质/MetaSound/PCG/Sequencer/控件检查/性能分析/自动化测试/自定义工具）、Godot 社区 godot-mcp（启动编辑器、调试输出、场景节点） |

**【推断】** 定价的核心话术是"**按人收费，Agent 不占席**"——鼓励一个团队接入尽可能多的 Agent/自动化。这与"Agent 是主要生产力"的叙事一致，也意味着商业模式建立在**人类席位**而非用量上；付费生成（3D 资产、音乐）是另一条可选收入（通过第三方 Provider 账户）。

---

## 3. 产品定位与目标用户

官网按"用途/行业"组织内容，可见目标市场至少四层：

1. **用 AI 编程助手的游戏开发者**（核心）：Claude Code / Codex / Cursor / Gemini CLI / Grok / VS Code 的既有用户；主张"你在网页上能做出高手的模型，在传统引擎里却做不好，原因是可见性——助手看不到也控制不了足够多的引擎"（`/guides/what-is-an-ai-game-engine/`）。
2. **非游戏仿真**：培训仿真（`/training/`）、公共安全、海事、飞行仿真、数字孪生（企业插件）。
3. **内容/影视式演示**：Orbital 短片（离线渲染，自定义构建）、Widowtide、Cloudcourt、Last Train 等展示内容与 3D 资产。
4. **引擎选型者**：用 `/compare/`、`/showdown/`、`/guides/choosing-an-ai-game-engine/` 的"同一扇坏门"测试法做对比。

**【观察】** `/guides/what-is-an-ai-game-engine/` 把 "AI game engine" 的五个含义区分开：为 AI 驱动而建的引擎（Talos 自称）、给人建的传统引擎加 AI 插件、AI 游戏生成器、给游戏内角色用 LLM 的引擎、用世界模型逐帧生成画面的引擎。并给出可检查的五条标准：**看得见引擎而不只是文件、能玩自己的游戏、每次修改都检查、同样输入得到同样结果、人始终掌控**。这五条基本就是 Talos 的竞争壁垒清单。

---

## 4. 技术架构线索（仅从公开文档推断）

> 以下均为文档中出现的名称与结构；没有二进制分析。

### 4.1 内部代号与命名

- 引擎与项目内部名 **Argus**：项目清单 `argus.project.json`、场景 `*.scene.json`、缓存目录 `.argus`、TypeScript 包 `@argus/api` 与 `@argus/gameplay`、Agent 可执行文件 `argus-agent`、命令行 `argus`、启动器 `argus-hub.exe`。对外品牌才是 Talos。
- 安装路径 `%LOCALAPPDATA%\Argus\launcher\`。文档中出现 `crates/audio`（`src/mixer.rs`）、`crate::types::NavMeshQuery`、`World::bake_navmesh`、`Vec<FrameDelta>` 等 Rust 代码标识——**【推断】** 引擎核心用 Rust 编写，并采用多 crate 工作区。

### 4.2 分层结构（【推断】）

```
┌─────────────────────────────────────────────────────────────────────┐
│  人类界面：Hub 启动器 (argus-hub) · 编辑器（Windows 原生）· CLI argus  │
├─────────────────────────────────────────────────────────────────────┤
│  Agent 网关 argus-agent（MCP over stdio；tools / resources / prompts）│
│    144 工具（42 默认 + 20 工具集）· editor.* 控件驱动 · explain.* 知识 │
├─────────────────────────────────────────────────────────────────────┤
│  工作区服务（workspace service）：修订、构建状态、场景规范 JSON、      │
│  three-way merge（project.settings.set）· build.apply/status/wait    │
├─────────────────────────────────────────────────────────────────────┤
│  运行时（argus run / Play）：固定步长模拟 · 热重载 · 查询服务（HTTP）  │
│  /entities /entity/{id} /state /step /snapshot /feel /frame.png ...   │
│  无头运行（headless）· 确定性指纹（逐 tick 每系统哈希）· 回放           │
├─────────────────────────────────────────────────────────────────────┤
│  子系统（Rust）：ECS/场景契约 · 物理与载具 · 角色/动画 · 导航 · 地形/水 │
│  植被/聚落 · 渲染（标准 + HD，WGSL）· 音频混音 · UI 运行时 · 网络/Relay │
│  · 资产烹饪 · 插件宿主                                                  │
├─────────────────────────────────────────────────────────────────────┤
│  脚本层：TypeScript 行为 → QuickJS 解释器（文档明示）→ @argus/api 的    │
│  ctx（entity/world/nav/input/controller/animator/events/hud/time/...） │
├─────────────────────────────────────────────────────────────────────┤
│  项目数据：argus.project.json · *.scene.json · scenes/behaviors/*.ts    │
│  · *.material.json · *.shader.wgsl · *.vfx.json · *.terrain.json ·       │
│  *.road.json · *.instances · .argus/ 缓存                               │
└─────────────────────────────────────────────────────────────────────┘
```

### 4.3 已确认的架构事实（【观察·文档】）

| 方面 | 事实 | 来源 |
|---|---|---|
| 单位与坐标 | 米；Y 向上；右手系；朝向 −Z；角度在未注明时为弧度 | `for-ai` 包 |
| 项目模型 | 项目 = 文件夹：`argus.project.json` + `*.scene.json`（实体带组件，按命名规则契约校验）；逻辑 = TypeScript 行为（`@argus/api` 的 `ctx` + `@argus/gameplay`） | `for-ai` 包 |
| 脚本运行时 | "Behaviours run on QuickJS, an interpreter"；行为写入 `scenes/behaviors/<name>.ts`，**只有通过类型检查构建才算落地**；支持热重载（编辑脚本只重新初始化被改的脚本并保留其已保存状态） | 指南 `script-performance`、`build` 工具说明、首页/功能页 |
| 两套渲染器 | 标准与 HD（高清）；同一份 WGSL 着色器两边都能用；HD 含虚拟化几何 Facet、Solstice 实时光追 GI/反射、体积云、FFT 海洋、局部曝光、纹理流送等；HD 依赖光追 GPU，不可用时报告原因并回退 | `/features/rendering`、`/rendering/`、`/clouds/`、`/water/`、`/known-issues/` |
| 确定性 | 固定步长；录制保存的是输入；逐秒指纹（夜间对 7 个场景在 Windows 与 Linux 比对，一个 bit 不同即失败）；`argus replay` 用逐系统状态哈希检查录制/两份录制差异（`replay diff` 报告 tick、系统、实体、字段） | `/determinism/`、附录 B |
| 多玩家 | 回滚网络：每台机器跑完整模拟，只传输入 + 校验和；relay 托管多个房间，每个房间有独立 checker 跑一份游戏；30 Hz sealed ticks；LAN/tailnet 预览；引擎内可玩，**导出游戏与浏览器暂不能加入** | `/multiplayer/`、`docs…/guides/netcode` 索引说明 |
| 工作区与修订 | 每次写入（工具或编辑器操作）形成一个修订/撤销步；`build.*` 有 editing/building/checking/ready/failed/superseded 状态；`scene.patch` 是 RFC 6902 JSON Patch、一个撤销步、全有或全无，非法结果带契约违规被拒；`revert` 作为新变更撤销自己的某次变更 | 附录 A 工具说明 |
| 资产 | 内容/来源追踪：`AssetProvenance`、资产库（搜索、门禁、导入、生成、处理、分享）；GLB/FBX（FBX 由用户的 Blender 转换）/音频/字体导入；场景实例化（`argus scene instance`） | 附录 A/C、`argus scene instance` |
| 构建/导出 | `export.compose` 从 Ready 构建合成玩家原生可执行文件；导出为单 .exe（首次启动解包引擎，之后约 1 秒）；Web 导出为静态文件夹（WebGPU）；Linux tarball/AppImage；Android 实验性 | 附录 A/B、`/ship/`、`/known-issues/` |
| 运行/查询 | 引擎运行时提供本地 HTTP Query API（`/entities`、`/step`、`/feel`、`/frame.png`、`/snapshot`、`/ui`、`/navmesh`、`/raycast`、`/trace`、`/state`、`/perf` 等），`play.*` 工具与 `play.query` 对其封装 | 附录 A/B |

### 4.4 值得注意的设计细节

- **`/feel` 端点**（【观察】）：官网文档描述为"给看不见、听不见的 Agent 判断手感所需的数据：动画器状态与姿势、相机近平面是否在碰撞体内、玩家是否在视野中、哪些声音已开始、动画名……"。这是 Talos 设计里最"Agent 原生"的一笔——它承认了纯数值状态不足，专门为无感知的 Agent 设计了感知代理。
- **无头与 CPU 渲染**：多 Agent 场景用 5/10/20 个无头副本 + CPU 渲染（`/why/`）；`critic.play` 在无头模式驱动玩家；`play.step` 可暂停并按精确 tick 推进"以推理一帧而不是看一帧"。
- **`editor.*` 控件驱动**（【观察】）：`editor.controls` 列出编辑器上一帧画出的每个控件名与矩形，`editor.click` 按名字点击（移动光标、按下、松开跨三帧）；目的是让 Agent 能像人一样操作用户的编辑器界面（例如处理未保存提示）。
- **知识包**：`for-ai` 包注明与"agent knowledge pack (pack `140e11531d80`)"同源；`explain.*` 工具和 `argus://` 资源（`argus://contract/scene`、`argus://docs/...`）构成可按名检索的离线知识库；`argus-agent tool-arguments` 打印工具参数的详细说明（因为工具清单里只给了简述）。
- **规则即文档**：392 条规则码 + 525 条运行时码 + 50 条清单诊断，消息以代码开头，`explain.rule` 解释触发条件、指向位置、是否附带修复补丁。这使"拒绝"成为可教学的事件。
- **`argus-agent replay`**（【观察】）：把一次录制下来的助手会话在同一项目上重放——同样的引擎调用作为同名 Agent 落地，即可回放 Agent 的工作过程。这既是调试也是演示/基准工具。

---

## 5. Agent 工作流分析

### 5.1 官方描述的闭环（【观察】）

```
Describe → Build (project.create / behaviour.write / scene.patch)
         → Check (critic.check：运行前静态检查场景与脚本)
         → Play-test (critic.play：真实控制器按 Goal 顺序走一遍)
         → Fix (behaviour.write 精确行编辑)
         → You decide (Activity 流 · Diff · Revert)
```

配套：每帧对预算的 Profiler（可让 AI 要一份"按预估节省排序的原因列表"）；`profile.*` 工具；`replay.verify`/`play.desync` 找分叉；`bookkeeping`：`activity`、`notes.append/read`（项目级跨会话笔记）、`revert`。

官方 "Build a game with Claude Code" 指南给的用户建议本身也透露了工具的性格：

- "一次只改一件事"（小 diff、可读、可回退）；
- "给场景设 goals"（因为自动试玩依靠 goal 驱动）；
- "描述手感而不是代码"（"跳起来发飘" 比说某个变量好）。

### 5.2 工具面统计（【观察】，由附录 A 汇总）

| 类别 | 数量 | 说明 |
|---|---|---|
| 默认工具 | 42 | 项目/场景/行为/构建/critic/play/explain/notes/activity 等 |
| 工具集 | 20（其中 14 个有 token 估算） | assets(11) buildings(8) editor(8) foliage(5) kit(4) library(6) materials(4) measure(5) profile(7) release(5) shaders(4) terrain(8) ui(10) vfx(6) + audio(1) dressing(2) music(1) prefabs(2) selftest(1) view(4) |
| 总工具 | 144 | 按 `for-ai` 包 |
| 命名空间前缀 | 约 40 个 | activity, asset, audio, behaviour, bridge, build, building, critic, dress, editor, entity, example, explain, export, foliage, kit, library, look, material, music, network, notes, parcels, play, plugin, prefab, profile, project, replay, revert, rig, road, scatter, scene, settlement, shader, spline, terrain, tools, ui, vfx, view, wall |

**观察到的模式**：

1. **按领域打包的工具集 + 延迟加载**：核心 42 个常驻，其余 102 个用 `tools.enable` 按需引入；官方给出每个工具集启用后的 token 估算（412–1836）。这是对上下文预算的直接管理。
2. **"editor or disk" 双路径**：许多写工具标注 `[editor or disk]`，有编辑器时走编辑会话（可撤销步），没有时走磁盘修订；`build.apply` 把外部磁盘修改提交为修订。**【推断】** 这是为了支持"人开着编辑器"和"纯 CLI/CI/无头 Agent"两种工作方式，但也带来语义分叉成本（同一工具两条路径、撤销与修订两种历史）。
3. **原子的场景级操作**：`scene.patch`（JSON Patch 全有或全无）、`entity.add/set_component/reparent`（各一个撤销步）、`prefab.place`（多个实例一个撤销步）、`terrain.apply`（整份配方一次调用）——提供"小粒度但事务性"的写入。
4. **验证工具细分为"静态 / 试玩 / 自测 / 视觉 / 性能"**：`critic.check`、`critic.check_ui`、`critic.play`、`critic.selftest`（`--self-test` 场景脚本）、`view.compare`（SSIM/颜色/影调/细节/布局）、`asset.fidelity`、`shader.measure`、`vfx.report`、`profile.*`、`replay.verify`、`play.desync`。
5. **测量先于观看**：大量工具在无 GPU/无窗口下给出数字（`vfx.report`、`material.measure`、`shader.measure`、`road.sample`、`play.measure`、`terrain.sample`），再有选择地给图（contact sheet、PNG 预览、`play.capture` 最大 1024 px）。这显然是为了让文本型 Agent 低 token 地"看懂"。
6. **知识查询工具**：`explain.api/component/rule/search`、`example.behaviour`（最小可编译行为样例，按意图取用：门、拾取、旋转、移动、触发、计时器、HUD……），`terrain.ops`、`vfx.describe`、`shader.library`、`ui.schema` 等"自描述"工具。

### 5.3 公开可见的弱点与缝隙（【推断】，均有公开依据）

| # | 弱点 | 依据 |
|---|---|---|
| 1 | **"检查通过"不等于"证据绑定"**：critic 与试玩是工具调用，结果是否、何时、针对哪个修订被跑过，没有在协议层被强制；完成判定依赖用户或 Agent 自觉 | 工具清单与指南（Critic 是可选调用；"You decide"） |
| 2 | **文档与运行时可能漂移**：车辆 assists "描述里列了但暂不生效" | `/known-issues/` 原文 |
| 3 | **确定性不是跨架构的**：官方明说"同一台 PC""不是跨 CPU""版本锁定""模拟而非画面"；夜间只比 Win vs Linux 的 7 个场景、每场景 10 秒 | `/determinism/` |
| 4 | **多 Agent 只有协作界面，没有并发控制模型**：Activity 显示谁改了什么、Agents 列与光标；但未见租约、冲突合并、期望修订等协议概念（`project.settings.set` 的三方合并是少见的例外） | 页面与工具清单中未见 |
| 5 | **导出游戏与浏览器不能联机；在线多人尚不可用**；relay 仅 LAN/tailnet；5000 席位是 dev-branch 证明且 30 Hz、无角色间碰撞 | `/multiplayer/`、roadmap |
| 6 | **平台不均**：引擎仅 Windows；Linux 无 Hub/示例；Web 导出未经真实 GPU/Firefox/Safari 验证；Android 实验性；VR 仅引擎内（导出无 VR） | `/known-issues/`、`/ship/`、`/roadmap/` |
| 7 | **闭源**：源码不公开，不能审计/扩展核心（插件为第一方或受限形式）；对需要深度定制的团队是门槛 | `/compare/`、Beta 条款 |
| 8 | **索引与包的轻微不一致**（143 vs 144 工具；373 vs 392 规则码）说明多份知识产物之间缺少单一生成校验 | 本调研附录核对 |
| 9 | **人类侧偏弱**：官方自认在成熟度与人类编辑器质量上落后；一些编辑器能力仍缺（Sequencer 仅相机、无拖拽排序、无动画/音频轨） | `/why/`、`/sequencer/` |
| 10 | **性能数字均为官方自测**：RTX 3080 等；笔记本/核显未经测试（官方自述） | `/known-issues/`、功能页 |

---

## 6. Talos 的核心优势（值得学习的）

1. **单一事实来源的项目格式**：文本 JSON + TypeScript + JSON Schema 式契约，规则码可解释、可修复。diff 友好、生成友好、跨工具。
2. **把"检查"产品化**：critic、自动试玩、UI 批评器、视觉比对、性能归因、确定性校验；错误信息带代码、位置、提示、修复补丁。
3. **测量型工具设计**：先给数字与 contact sheet，再给可选图像；"无 GPU 也能测"。
4. **按需工具集 + 自描述 + 知识包**：对上下文预算有明确意识（token 估算写在文档里）。
5. **确定性作为一等公民**：录制=输入、逐系统哈希、`replay diff` 定位到 tick/系统/实体/字段、夜间跨 OS 指纹。
6. **程序化世界生成**：地形算子栈、水文驱动的湖泊河流、FFT 海况、植被、城镇配方（`network.grow → parcels.subdivide → settlement.generate/dress`）、GIS 真实地点导入；生成是**可重复的配方**，不是一次性烘焙。
7. **产品叙事清晰**：用"同一扇坏门"的开放测试法（Reproduction / Review / Regression / Recovery 四项证据）教育市场，而不是只发 benchmark。
8. **安全与来源意识**：资产来源、付费步骤先报价、离线安装包、无账密远程遥测，Beta 条款对诊断数据有明确说明。

---

## 7. 对我们的启示（【设计】）→ 详见 product/02

| Talos 的优势/缺口 | Hephaestus 的回应 | 文档 |
|---|---|---|
| 检查是"可选的工具调用" | **证据门禁**：修订完成 = 声明被证据解除；`check.run` 按策略自动触发；没有证据的完成在 `project.status` 中不可见为 done | [agent/03](../agent/03-verification-stack.md)、[ADR-0007](../adr/0007-evidence-gated-changes.md) |
| 文档/运行时漂移 | 工具 Schema、文档、校验规则、错误码、测试**同一宏/同一注册表**生成；"能力声明"必须有契约测试，CI 失败即阻断发布 | [ADR-0004](../adr/0004-agent-gateway-and-revisions.md) |
| 同机确定性 | 数学域与平台解耦（`DF32` + 整数状态）+ 跨架构 CI 矩阵 + 每个 PR 的确定性门禁 | [architecture/02](../architecture/02-deterministic-kernel.md)、[ADR-0002](../adr/0002-determinism-contract.md) |
| 多 Agent 仅界面级协作 | 会话身份 + 租约 + 期望修订 + 意图广播 + 实体级语义合并 + 分叉世界沙箱 | [agent/01](../agent/01-agent-protocol.md) |
| 写路径分叉（editor / disk） | **一切皆命令**：只有一条写入通道，编辑器/CLI/MCP/插件都是客户端；历史只有一种 | [architecture/10](../architecture/10-editor-workflow.md)、[ADR-0004](../adr/0004-agent-gateway-and-revisions.md) |
| 导出/Web 不能联机 | 同一模拟内核编译到原生与 WASM；导出游戏与 Web 从协议层就是网络节点 | [architecture/08](../architecture/08-networking.md) |
| 知识产物多份、口径不一 | 知识包由 Schema 单一来源构建并带一致性校验；`explain.*` 与资源同源 | [agent/04](../agent/04-context-memory-knowledge.md) |
| 闭源 | 格式、协议、SDK、CLI 开放规范；核心许可建议 open-core（见 product/01） | [product/01](../product/01-vision-prd.md) |
| 自动试玩只看 goal 达成 | PlayAgent + **PlaySense** 手感指标 + 覆盖引导 + 失败最小化 + 固化回归规格 | [agent/03](../agent/03-verification-stack.md) |
| 工具面偏大（42 默认 / 144 总） | 默认 30、12 包 114；返回默认 diff 摘要 + `next` 提示；`session.stats` 计量 token | [agent/01](../agent/01-agent-protocol.md) |

**同时保持克制的地方**（不声称"更好"的）：渲染画质上限（Talos 的 HD 渲染器已有虚拟几何、光追 GI、体积云、FFT 海洋等大量积累），短期不应以画质对赌；应选**确定性、可验证、跨平台、文本优先的中小规模 3D 游戏/仿真**作为切入点，渲染以"够好且跨平台一致"为先。完整论证见 [product/02](../product/02-competitive-positioning.md)。

---

## 8. 结论

- Talos 证明了"Agent 原生引擎"这个品类成立：**结构化项目 + 全量工具化 + 自动检查/试玩 + 确定性回放 + 人可审阅的变更流**，是当前公开可见的最完整答案。
- 它的护城河来自**引擎本体（渲染/世界生成/物理/资产）与 Agent 工具体系的双重厚度**，以及"1 个引擎跑通 Claude Code/Codex/Cursor"的分发位势。
- 它的公开短板集中在**验证的强制性、跨平台确定性、并发与协作模型、开放程度、平台均一性**——这些恰好是"Agent 开发闭环"里最影响**一次做对率**和**规模化多 Agent** 的地方。
- 因此 Hephaestus 的定位是：**不造一个"工具更多的 Talos"，而造一个"每个改动都可证明、每个证明都可复现、多个 Agent 可并行且不互相踩"的引擎**，并用量化基准把这件事讲清楚。
