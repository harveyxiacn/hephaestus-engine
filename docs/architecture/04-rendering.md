# 架构 04 · 渲染

> 渲染属于 **cosmetic 域**：不进入状态哈希，不参与回滚；但它的**输入**（场景、材质、灯光、相机、环境）是项目数据，受修订与证据管辖。
> **v0.3 战略升级（[ADR-0009](../adr/0009-heph-forge-and-aaa-tier.md)，已接受）**：引擎画质愿景为 **“上至 3A 高质量游戏，下至普通 2D / Web / XR 游戏”**。渲染按 **Tier 0（Lite：2D/Web/Three.js）→ Tier 1（S：原生 wgpu 标准档）→ Tier 2（HD：原生 3A 档）** 三层演进；外加一个无 GPU 也能跑的无头参考光栅器，让"看得见的东西"进入 Agent 的验证闭环。3A 档所需的离线资产数据（Meshlet 簇 DAG、HLOD、碎块、凸分解碰撞、高→低烘焙）由 AI 原生资产锻造子系统 **Heph Forge**（[architecture/14](14-heph-forge-rust-ai-dcc.md)）供给。

---

## 1. 三层渲染架构（Tier 0 → Tier 1 → Tier 2）

| 层 | `render.tier` | 名称 | 目标硬件 / 宿主 | 定位 | 交付阶段 |
|---|---|---|---|---|---|
| **Tier 0** | `"lite"` | Lite（2D / Web / XR 轻量） | 浏览器 WebGL2（经 Three.js）/ 低端 WebGPU / 移动级 XR 头显 / 低端核显 | 2D 通道（精灵、瓦片、2D 光照）、Three.js 网页客户端（[ADR-0008](../adr/0008-xr-spatial-and-threejs-bridge.md)）、无阴影或单级阴影、烘焙光照优先、图集与 Impostor；`web-threejs` 导出与浏览器 XR 的默认档 | P1 起（2D 完整于 P2） |
| **Tier 1** | `"S"` | Standard | 集成显卡 / 2019 年后核显 / 中端独显 / WebGPU | 默认档；PBR 聚类前向 + 阴影 + 天空 + 后处理（§2.1）。**原生与 `web` 导出默认使用 Tier 1** | P0 起 |
| **Tier 2** | `"HD"` | High Definition（3A 档） | 中高端独显（DX12 / Vulkan 优先，Metal 能力探测） | Meshlet 虚拟几何、实时 GI、虚拟阴影贴图（VSM）、大世界流式与 HLOD、虚拟纹理、时域抗锯齿/超分、体积云雾、FFT 海洋、GPU 骨骼动画、布料、破坏、Sequencer（§2.2、§9） | P3 起分批（T2a / T2b） |

- 项目清单字段：`render.tier: "lite" | "S" | "HD"`（默认 `S`；`"S"`/`"HD"` 语义与 v0.2 兼容，`"lite"` 为新增值，Schema 同步见 ADR-0009 待合入项）。三层共享同一套场景组件、`*.material.json`、WGSL 材质库、相机/后处理卷与资产源；**降档只损失效果，不损失玩法与数据**。
- **能力阶梯**：每个特性声明所属最低层与降档替代（见 §9.1 特性矩阵）；运行时能力探测失败时自动降到下一层的等价路径，并在渲染统计中标记 `degraded: true` 与原因（§7）。
- **诚实声明（【设计】）**：3A 是正式目标，不再是非目标；但遵守“**宣称需证据**”——Talos 官网列出的虚拟几何、RT GI、体积云、FFT 海洋、3,072 灯、纹理流送等 HD 特性（见 [research/03](../research/03-talos-capability-inventory.md) §4），Hephaestus 在对应特性具备能力探测、Tier 1 回退、`view.compare` 两档差异报告与基准证据之前**不宣称**具备。Tier 2 的每个特性都必须同时提供 Tier 1 的等价近似与"降档截图差异报告"，避免 Agent 在 Tier 2 调好效果、Tier 1 导出变样。

---

## 2. 渲染器结构（`heph-render`）

```
                     ┌──────────── 帧图 RenderGraph（声明式 pass + 资源依赖）────────────┐
 场景抽取（sim → RenderWorld）→ 可见性（视锥/遮挡/Hi-Z）→ 通道：
   DepthPrepass → GBuffer-less Forward+（聚类光列表）→ 不透明/透明
   → 半透明（水/玻璃/粒子）→ 后处理（HDR 目标）→ UI（在独立 2D 通道合成）
                     └──────────────────────────────────────────────────────────────┘
```

- **后端**：`wgpu`（Vulkan / DX12 / Metal / WebGPU 统一）；无 GPU 或无可用适配器时回落到 `heph-refraster`（见 §6）。
- **帧图**：每个 pass 声明读写的瞬态资源与格式；资源按生命周期别名；所有 pass 有名字与 GPU 计时区间（`profile.capture` 读取，与 [agent/03](../agent/03-verification-stack.md) 的 `perf` 证据对应）。
- **渲染世界抽取**：每个 tick 后从 `sim-core` 复制最小可见集（变换、网格引用、材质引用、蒙皮矩阵、粒子发射器状态、相机）。抽取在单独线程，只读快照（COW），不阻塞模拟。
- **插值**：渲染帧率与 tick 解耦时可对非本地玩家/载具做渲染插值（cosmetic）；本地玩家与回滚场景用预测/回滚后的当前状态。插值策略在项目设置里，不写入哈希。
- **无锁提交**：每帧最多一个 GPU 提交线程；资源上传走独立拷贝队列。

### 2.1 Tier 1（S 档）管线内容

| 模块 | 设计 |
|---|---|
| 着色模型 | 金属度/粗糙度 PBR + 可选 sheen（布料）、clearcoat（车漆）、emission、各向异性（可选）；能量守恒；材质参数来自 `.material.json` |
| 光照 | 聚类前向（clustered forward+）：16×9×24 视锥聚类，单帧上限 1,024 盏局部灯；太阳（方向光）+ 局部灯类型：点/聚光/矩形（面光源近似）/带 IES 轮廓（P2） |
| 阴影 | 太阳级联阴影贴图（4 级，CSM，稳定级联按 texel 对齐防闪烁）；局部灯阴影图集（每帧按重要性挑选 ≤16 盏，其余灯无阴影）；软阴影 PCF；接触阴影（屏幕空间，可选，P2） |
| 天空与环境 | 解析天空（大气散射近似）+ 程序化云层（Tier 1 为 2D 视差云，Tier 2 为体积云）；环境光来自项目烘焙的 IBL（球谐 + 预过滤镜面立方体贴图，导入器生成）或解析天空的实时近似 |
| 曝光与色调 | 自动曝光（直方图/亮度阈值，可配 EV 范围）；色调映射默认 AgX（可配 ACES/Reinhard/中性）；白平衡、对比度、饱和度 |
| 后处理 | Bloom（多级下采样/上采样）、颜色分级查找表（3D LUT，项目可导入）、暗角、胶片颗粒、景深（S 档单平面/深度雾化近似）、运动模糊（可选，相机/物体）、FXAA；超分：关闭 / FSR 类空间上采样（质量档可配） |
| 贴花 | 延迟贴花（屏幕空间投影到深度/法线缓冲）简化版；上限 256/帧，按距离排序 |
| 透明与半透明 | 排序透明；水的折射用屏幕空间颜色 + 法线扰动（受水体与海洋模块驱动，见 [architecture/05](05-world-generation.md)） |
| 粒子/VFX | GPU 粒子（从 `sim-core` 的确定性发射器状态派生）：公告板、拖尾、光束、网格粒子；位移/溶解/发光材质节点 |
| 2D | 独立 2D 通道（精灵、瓦片地图、2D 光源、像素相机）见 [architecture/07](07-audio-ui-2d-input.md) |
| UI | Heph UI 合成层（TSX 渲染为四边形 + 字体图集），永远在场景之后 |
| 抗锯齿 | 默认 MSAA×2 或 FXAA（项目级）；TAA 与时域超分属 Tier 2（需速度缓冲，见 §9.1；不在 Tier 1 承诺） |

### 2.2 Tier 2（HD · 3A 档，P3 起）内容与约束

- 概要：Meshlet 虚拟几何（簇 DAG + GPU 驱动剔除 + 可见性缓冲 + 小三角形软件光栅）、实时 GI（探针 DDGI 类 + 屏幕空间追踪，硬件光线查询可用时增强）、虚拟阴影贴图（VSM）、大世界流式（世界分区 + HLOD + 相机相对渲染）、软件虚拟纹理、TAA 与时域超分、体积云与体积雾、FFT 海面（与物理 ocean 谱共享参数，但分辨率更高）、局部曝光、最多 3,072 灯、GPU 骨骼动画、布料、破坏、Sequencer。详细设计见 **§9**。
- **约束**：每个 Tier 2 特性必须带 `available: true/false` 能力探测与 Tier 1 回退路径；`view.compare {tier:"S", against:"HD"}` 生成两档差异报告（平均像素差、最大区域差、差异热区），由 `view.render` 记入证据。Tier 2 特性不得改变数据语义。

### 2.3 Tier 0（Lite）内容与约束

| 模块 | 设计 |
|---|---|
| 宿主 | ① wgpu 渲染器的 `lite` 质量配置（WebGPU / 低端原生）；② Three.js 网页客户端（`@heph/three-bridge`，WebGL2 基线，ADR-0008）；③ 2D 独立通道（[architecture/07](07-audio-ui-2d-input.md)） |
| 着色 | `heph::pbr` 简化变体（单次 IBL 采样、无 clearcoat 二层）、`heph::unlit`、`heph::toon`（风格化）；Three.js 侧映射到 `MeshStandardMaterial`/`MeshPhysicalMaterial`，近似项入报告 |
| 光照与阴影 | 太阳 + ≤ 8 盏局部灯；单级阴影或烘焙光照贴图（Forge/导入器生成）；无接触阴影 |
| 几何 | Forge 产出的低 LOD + 图集；远景八面体 Impostor；2.5D/2D 项目可用 Forge 精灵烘焙（多角度精灵表） |
| 后处理 | 色调映射 + 可选 FXAA + 轻量 bloom |
| XR | 浏览器 XR（Three.js `renderer.xr`）与移动级头显的默认档；帧预算按 72/90 Hz 设计（[architecture/13](13-xr-spatial-and-web-threejs.md)） |
| 预算 | 1080p 低端核显或 Quest 级设备：≤ 300 draw call、≤ 300k 可见三角形、显存 ≤ 512 MB（【目标】，待基准） |

---

## 3. 着色器与材质

### 3.1 着色器语言（WGSL + Hephaestus 约定）

- 着色器文件：`*.shader.wgsl`（常规）、`*.heph.wgsl`（可被材质/管线引用的函数库，无入口点）。语法为 WGSL 子集 + 少量预处理指令（`#include "…"`、`#pragma heph_stage`）与引擎提供的公共模块（`heph::pbr`、`heph::lighting`、`heph::fog`、`heph::noise`、`heph::motion`）。
- **着色器契约（binding 约定）**：由引擎在 `#include "heph::frame"` 后提供固定结构与绑定组（帧、视图、材质、实例），用户着色器只声明 `Material` 参数块；**禁止**在用户着色器中访问未声明资源。
- **权限**：自定义 WGSL 只能经引擎编译器（`heph shader check`）中的受限前端通过——不允许 `@workgroup_size` 超上限、动态循环上限缺失、任意指针/原子写全局缓冲；失败报 `HEPH-SHDR-*`（带文件、行、列、修复提示）。
- **确定性不适用**：着色器输出是 cosmetic；但 `heph shader check` 必须通过才能写入/导出（契约门禁）。

### 3.2 材质文件（`*.material.json`）

```json
{
  "name": "paint.kart_red",
  "shader": "heph::pbr_clearcoat",
  "params": {
    "baseColor": "#c8202a",
    "metallic": 0.0,
    "roughness": 0.32,
    "clearcoat": 0.85,
    "clearcoatRoughness": 0.08,
    "emission": "#000000"
  },
  "textures": { "baseColorMap": "textures/kart_paint_albedo.ktx2" },
  "renderState": { "cull": "back", "blend": "opaque" }
}
```

- 参数值可以是字面量或**参数引用**（`{"$param":"roughness"}` 指向材质参数，供 `material.write`/`material.measure` 做批量调参与测量）。
- 引擎内置着色器库：`heph::pbr`（标准）、`heph::pbr_clearcoat`、`heph::pbr_cloth`、`heph::unlit`、`heph::emissive_add`、`heph::water`、`heph::terrain`（分层混合）、`heph::foliage`、`heph::decal`、`heph::vfx_additive/alpha/dissolve`、`heph::sky`、`heph::ui`。项目着色器可 `#include` 并覆写函数（`fn heph::surface(...)`）。
- **材质变体**：编译期生成静态变体（如 skinning、instancing、fog、lightmap、alphaTest），变体键显式枚举；运行时不触发隐式重编译（避免卡顿）。

### 3.3 可视化写着色器的闭环

1. `material.write` / `shader.write`：写入并**自动编译校验**；失败返回编译器诊断（行/列/期望值），不产生新修订（或产生带失败的草稿修订，取决于 `dryRun`/策略）。
2. `shader.measure` / `material.measure`：在指定相机与场景条件下渲染 1 帧（可离屏、可离机 headless），返回：GPU 开销估计（相对基准材质的 pass 耗时与像素成本分级）、编译期变体数、纹理采样数、寄存器压力估计、以及一张缩略图与直方图。**所有"测量"都返回结构化数据，不只是一张图。**
3. `shader.preview` / `material.preview`：在一组标准探针（球阵 + 当前选中物体 + 场景内实例）上并排渲染变体对比（多参数值/新旧版本），返回对比图与像素差指标。
4. `vfx.write` / `vfx.patch` / `vfx.measure` / `vfx.preview`：粒子图（emitter/模块栈）的数据写入、局部补丁、测量（活跃粒子数、overdraw 估计、GPU 时间）与预览。

---

## 4. 相机、渲染组件（清单条目）

场景实体上可由渲染读取的组件（`sim-core` 只保存数据，不解释）：`camera`（透视/正交、FOV、近远裁剪、优先级、目标/跟随）、`renderable`（mesh、materials[]、castShadows、receiveShadows、bounds 可覆盖）、`light`（type、color、intensity、range、spotAngle、shadows、IES、temperature）、`decal`、`billboard`、`trail`、`particleEmitter`（仅发射器参数；粒子本身 cosmetic）、`probe`（反射探针）、`fogVolume`、`postVolume`（体积内触发的后处理覆盖：曝光、色调、bloom、分级）、`skybox`/`environment` 单例、`lodGroup`、`occluder`、`instancedScatter`（与植被共享）。组件类型与字段的最终清单在 `specs/schemas/scene.schema.json` 中定义。

**相机与屏外渲染**：`view.render` 工具与 `GET /v1/frame.png` 共享同一个离屏渲染入口，参数：`camera`（实体或显式变换）、`width/height`、`tier`、`quality`（`draft | standard | high`）、`time`（模拟 tick 或插值时刻）、`overlays`（调试叠加：碰撞体、导航网格、灯光范围、性能热图）。输出 PNG 与元数据（tick、相机矩阵、可见实体计数、draw call 数、GPU 毫秒估计）。

---

## 5. 性能预算与可观测性

| 指标 | 目标（S 档，1080p，中端独显） | 采集方式 |
|---|---|---|
| 帧 GPU 时间 | ≤ 16.6 ms（60 fps 预算内，目标 ≤ 11 ms 留余量） | pass 计时（`profile.capture`） |
| 每帧 draw call | ≤ 1,500（静态合批 + GPU 实例化） | 渲染统计 |
| 可见三角形 | ≤ 2M（S 档） | 渲染统计 |
| 灯光 | 聚类前向单帧 1,024 盏；同时带阴影 ≤ 16 | 统计 |
| 显存 | 1080p 场景 ≤ 2 GB（S 档） | 估算 + 查询 |

- `perf` 工具包（见 [agent/02](../agent/02-tool-catalog.md)）：`profile.capture`（一段帧的 GPU/CPU 分层火焰数据）、`profile.blame`（把帧时间归因到 pass/材质/实体/脚本）、`profile.explain`（把热点翻译成可行动建议并附规则码）、`profile.view`（时间线视图截图/数据）、`profile.diff`（两次捕获对比）、`budget.set`（项目性能预算，写入策略）、`bench.run`（可复现基准，固定场景与相机轨迹）。
- **预算门禁**：`budget.set` 保存的预算进入 `check.run`（`full` 档）：超预算命中规则 `budget-frame-exceeded`（生成对应证据项），策略可将其定为失败。

---

## 6. 无头参考光栅器（`heph-refraster`）

**问题（【推断】）**：Agent 与 CI 经常在无 GPU 的容器/服务器上运行；纯 SwiftShader 类 GPU 模拟又慢又不稳定。没有画面，视觉修改就只能"写完走人"。

**设计**：一个用 `DF32`/`HostF32` 实现的**低质量但确定性**的 CPU 光栅器，作为 `heph-render` 的第二个后端：

- 能力：深度缓冲 + 三角形光栅 + 顶点/像素着色子集（只支持引擎内置着色器库的参考实现：PBR 近似、光照、阴影贴图近似（可选关闭）、雾、天空、UI 四边形、2D 精灵、粒子公告板）。**不支持** 自定义 WGSL（此时渲染 fallback 图并标注 `backend: "refraster"`, `customShadersApproximated: true`）。
- 输出：320×180 至 1280×720 可配；每像素带颜色 + 物体 ID + 深度缓冲（供结构差异用）。
- 用途：
  1. **视觉基线**（golden image）：`view.render` 默认在 CI 用 refraster 生成基线，任何像素差异超阈值即失败——GPU 驱动差异不会造成假阳性。
  2. **结构断言**：`.hephspec` 可断言"屏幕中心 10% 区域主色为红"、"物体 X 覆盖 ≥ 5% 像素"、"UI 按钮 B 的可点击区域位于右下象限且对比度 ≥ 4.5:1"（与 UI 批评器共享同一渲染路径）。
  3. **PlayAgent 的"眼睛"**：无 GPU 时 `play.capture` 由 refraster 出图；有 GPU 时用真实渲染器，证据里记录 `backend`。
- **限制（诚实声明）**：refraster 不验证着色器正确性、光照质量与性能——这些必须由 GPU 证据覆盖；所有视觉证据都标注产生它的后端与确定性等级。详见 [agent/03](../agent/03-verification-stack.md) 与 [delivery/02](../delivery/02-engineering-plan.md)。

---

## 7. 平台差异与降级

| 平台 | 后端 | 说明 |
|---|---|---|
| Windows x64 | DX12（默认）/ Vulkan | 主目标；Tier 2 优先平台 |
| Linux x64 | Vulkan | CI 与服务器；Tier 2 次优先 |
| macOS ARM64 | Metal | 后期（P2+）；Tier 2 按能力探测逐项开启 |
| Web（WASM + WebGPU） | WebGPU | 导出的 Web 游戏：Tier 1 feature 子集或 Tier 0；wgpu 路径不提供 WebGL2 回退承诺，WebGL2 由 Three.js 客户端（Tier 0，`web-threejs` 导出）覆盖；Web 导出默认 `quality: medium`；Tier 2 不支持 Web 导出（`export-unsupported-feature`） |
| 浏览器 XR / 移动级头显 | Three.js WebGL2（P2）/ OpenXR + wgpu（P3） | Tier 0 默认；PCVR 可用 Tier 1 |
| 无头 CI | `heph-refraster` | 见 §6；Tier 2 特性在 refraster 中以 Tier 1 参考近似出图并标注 |

降级规则：能力探测失败（缺特性/显存不足/驱动旧）→ 按 `quality` 档位自动降低（阴影级联数、灯数、分辨率缩放、关闭超分等），并在渲染统计中标记 `degraded: true` 与原因；不静默崩溃，不改变模拟。

---

## 8. 测试与验收

- 单元：数学与材质编译、WGSL 前端诊断（行/列/修复提示）、材质变体枚举、RenderGraph 资源生命周期。
- 图像：refraster 的黄金场景（10 个标准测试场景：PBR 球阵、阴影、天空、透明、粒子、UI、2D、地形混合、水、雾）。
- GPU 冒烟（有 GPU 的 CI runner，可选门禁）：与 refraster 的结构指标对齐（物体 ID 覆盖率差 ≤ 5%）。
- 基准场景：`bench.run` 固定 3 个（kart 赛道、城市街区、森林）用于 `profile.*` 与预算回归；Tier 2 追加 3 个（高密度 Meshlet 城市、开放世界流式穿越、室内 GI 动态光照），其资产 100% 由 Heph Forge 产出或经 Forge 游戏化。
- 分层回归：每个基准场景在 Tier 0 / 1 / 2 各渲染一次，`view.compare` 记录相邻层差异热区；Tier 2 特性开关逐项回退测试（关闭任一特性不得崩溃、不得改变 `sceneHash`）。

---

## 9. Tier 2（3A 档）详细设计

> 原则：**GPU 驱动、按需流式、处处可回退**。wgpu 是唯一后端（ADR-0001）；当某项能力在 wgpu 中缺失或仅为实验特性时，提供不依赖该能力的替代路径，必要时以受控原生扩展补充并另立 ADR。下表能力状态均为【推断】，实现前按当时 wgpu 版本复核。

### 9.1 特性矩阵与降档路径

| 特性 | Tier 2 实现 | 依赖的 GPU 能力（wgpu） | 降档到 Tier 1 | Tier 0 | 批次 |
|---|---|---|---|---|---|
| 虚拟几何 | Meshlet 簇 DAG + 两阶段 Hi-Z 遮挡剔除 + 可见性缓冲；大三角形硬件光栅、小三角形计算着色器软件光栅 | 间接绘制、计算着色器；软件光栅最优需 64 位原子（部分后端可用）；网格着色器为可选加速 | 离线 LOD 链（Forge `lod.chain`） | 低 LOD + Impostor | T2a |
| 实时 GI | 探针网格（DDGI 类，辐照度 + 可见性）+ 屏幕空间追踪补细节；光线查询可用时探针更新改用硬件追踪 | 计算着色器；光线查询为可选 | 烘焙 IBL + 球谐探针（静态） | 烘焙光照贴图 / 环境光 | T2a（探针）/ T2b（硬件 RT） |
| 虚拟阴影贴图（VSM） | 16k² 虚拟分辨率、页表 + 物理页池、静态页缓存、仅重绘失效页；与 Meshlet 剔除共用簇数据 | 计算 + 间接绘制；原子 | 4 级 CSM（§2.1） | 单级阴影 / 烘焙 | T2a |
| 大世界流式 | 世界分区网格（cell）+ HLOD 层级（Forge `lod.hlod`）+ 异步 I/O 与 GPU 上传队列；相机相对渲染（render-from-origin）消除大坐标抖动 | 拷贝队列 | 距离裁剪 + 静态分块 | 场景切分 | T2a |
| 虚拟纹理 | 软件虚拟纹理（页表间接 + 反馈缓冲 + 页缓存图集），UDIM 资产来自 Forge | 无需稀疏绑定（wgpu 不提供） | 纹理流送（mip 级驻留） | 低分辨率图集 | T2a |
| 时域抗锯齿 / 超分 | TAA + 时域超分（自研 TSR 类，速度缓冲 + 历史重投影 + 抗鬼影） | 速度缓冲 | FXAA / MSAA / 空间超分 | FXAA | T2a |
| 体积云 / 雾 | 光线步进体积云（天气图 + 噪声体）+ 视锥体素体积雾（froxel） | 3D 纹理、计算 | 2D 视差云 + 高度雾 | 天空盒 | T2a |
| FFT 海洋 | GPU FFT 位移/法线，多级联；谱参数与 sim 侧 `DF32` 波浪同源（[architecture/05](05-world-generation.md)） | 计算 | 顶点位移 + 法线图 | 法线滚动平面 | T2a |
| 灯光规模 | 聚类 + 分块列表扩展到 3,072 盏；阴影由 VSM 统一 | 存储缓冲 | 1,024 盏 / 16 阴影 | ≤ 8 盏 | T2a |
| 反射 | 屏幕空间反射 + 探针回退；光线查询可用时混合追踪反射 | 光线查询可选 | 反射探针 | 环境图 | T2b |
| GPU 骨骼动画 | 计算着色器蒙皮 + 动画压缩解码；大群体实例化动画（动画纹理） | 计算 | CPU/顶点着色器蒙皮 | 顶点着色器蒙皮 | T2a |
| 布料 | cosmetic 布料：GPU XPBD；玩法相关布料（罕见）必须在 sim 域 | 计算 | 骨骼驱动近似 | 静态 | T2b |
| 破坏 | 预切碎块（Forge `gen.fracture`）+ 运行时连接图断裂；影响玩法的大块在 sim 域（`DF32` 刚体），细碎屑为 cosmetic GPU 粒子 | 计算 | 少碎块 + 粒子 | 替换为破损网格 | T2b |
| Sequencer | 时间轴（相机轨、动画轨、事件轨、后处理轨），实时播放与离线高质量帧序列输出；轨道数据为项目 JSON，事件轨在 sim 域确定执行 | — | 同一时间轴，降质量渲染 | 同一时间轴 | T2a（实时）/ T2b（离线累积） |
| 毛发 / 头发 | 卡片式头发 + 各向异性着色；发丝渲染列为研究项 | 计算 | 卡片 | 贴图 | 研究 |

- **T2a**（P3 前半）：虚拟几何、探针 GI、VSM、流式 + HLOD、虚拟纹理、TAA/TSR、体积云雾、FFT 海洋、3,072 灯、GPU 蒙皮、Sequencer 实时。
- **T2b**（P3 后半至 P4）：硬件光线追踪增强（GI/反射/阴影）、cosmetic 布料、破坏、Sequencer 离线累积、头发研究。

### 9.2 Tier 2 帧图（示意）

```
流式与驻留更新（cell / HLOD / 虚拟纹理页 / Meshlet 页）
 → 实例剔除（视锥 + 上帧 Hi-Z）→ 簇剔除与 LOD 切割（屏幕误差，Meshlet DAG）
 → 可见性缓冲光栅（硬件：大三角 / 软件：小三角）→ Hi-Z 重建 → 二次剔除（上帧被遮挡者）
 → 材质分类（按材质分块 tile）→ 材质着色（计算 / 全屏）→ VSM 页标记与阴影光栅
 → GI 探针更新 + 屏幕空间追踪 → 体积雾/云 → 透明（前向，聚类光）→ TAA/TSR → 后处理 → UI
```

- 与 Tier 1 共享：材质参数块、聚类光数据、后处理链、UI 合成与 `view.render` 入口；Tier 2 只替换几何/阴影/GI/抗锯齿阶段，保证同一材质 JSON 两档可用。

### 9.3 Tier 2 预算（【目标】，待基准）

| 指标 | 目标（1440p，中高端独显，含 TSR 内部分辨率 67%） |
|---|---|
| 帧 GPU 时间 | ≤ 16.6 ms（60 fps）；30 fps 电影模式 ≤ 33 ms |
| 场景几何 | 源三角形 ≥ 10 亿（实例化后），每帧光栅 ≤ 2,000 万簇三角形 |
| 显存 | ≤ 8 GB（含虚拟纹理与 Meshlet 页池，可配） |
| 流式 | 穿越速度 ≥ 100 m/s 时无可见空洞（HLOD 保底） |
| 阴影 | VSM 静态页缓存命中 ≥ 90%（静止相机） |

### 9.4 与 Agent 验证闭环

- 新增测量：`render.measure {tier:"HD"}` 返回簇数、软件/硬件光栅占比、VSM 页失效数、GI 探针更新耗时、流式驻留与缺页数、虚拟纹理反馈缺页率。
- 新增规则（命名待 [specs/03](../specs/03-error-codes.md) 登记）：`render-hd-feature-unavailable`、`render-meshlet-missing`（Tier 2 场景使用了无 Meshlet 数据的网格 → 建议 `forge.export` 重新锻造）、`render-streaming-hole`、`render-vt-thrash`。
- 所有 Tier 2 证据标注 `tier`、`backend`、GPU 型号与驱动；GPU 证据与 refraster 证据分开计分（§6）。

---

## 10. 资产供给：Heph Forge 与三层渲染

| 层 | 由 Heph Forge 供给的数据（[architecture/14](14-heph-forge-rust-ai-dcc.md) §16） |
|---|---|
| Tier 0 | 低面数 LOD、贴图图集、八面体 Impostor、多角度精灵表、烘焙光照贴图 UV（第二套 UV） |
| Tier 1 | 3–4 级 LOD 链与 `lodGroup` 数据、KTX2 PBR 贴图、凸分解碰撞 |
| Tier 2 | Meshlet 簇 DAG（glb 扩展 `HEPH_meshlets`）、HLOD 代理、UDIM / 虚拟纹理友好图集、破坏碎块与连接图、高→低模烘焙贴图 |

- 渲染器只消费产物，不运行 Forge；Forge 产物为确定性的 asset 域数据（D-byte），渲染结果仍为 cosmetic。
- 导入的外部网格若缺少 Tier 2 所需数据，`heph cook` 自动调用 Forge 游戏化（LOD/Meshlet/碰撞），并在资产报告中标注 `forgedFrom: <源哈希>`。
