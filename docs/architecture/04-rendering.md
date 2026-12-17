# 架构 04 · 渲染

> 渲染属于 **cosmetic 域**：不进入状态哈希，不参与回滚；但它的**输入**（场景、材质、灯光、相机、环境）是项目数据，受修订与证据管辖。目标不是复刻 Talos 的 HD 渲染器全部特性，而是：**一档可靠、好看、可测的主渲染器（S 档），一档可选的进阶档（HD），再加一个无 GPU 也能跑的无头参考光栅器，让"看得见的东西"进入 Agent 的验证闭环。**

---

## 1. 两档渲染策略

| 档 | 名称 | 目标硬件 | 定位 | 交付阶段 |
|---|---|---|---|---|
| **S** | Standard | 集成显卡 / 2019 年后核显 / 中端独显 / WebGPU | 默认档；PBR 前向 + 聚类光照 + 阴影 + 天空 + 后处理。**所有导出目标默认使用 S 档** | P0 起 |
| **HD** | High Definition（P3 起） | 中高端独显 | 可选增强：虚拟几何、软件/硬件混合 GI、光线追踪反射与阴影、体积云、FFT 海洋、局部曝光、超大规模灯光 | P3 |

- 项目清单字段：`render.tier: "S" | "HD"`（默认 `S`）；两档共享同一套材质 JSON、WGSL 材质库、场景组件、相机/后处理卷。降档只损失效果，不损失玩法与数据。
- **诚实声明（【设计】）**：Talos 官网列出了虚拟几何、RT GI、体积云、FFT 海洋、3,072 灯、纹理流送等 HD 特性（见 [research/03](../research/03-talos-capability-inventory.md) §4）。Hephaestus 在 P3 之前**不宣称**具备这些；S 档对标的是"稳定、可验证、够用"。HD 档的每个特性都必须同时提供 S 档的等价近似与"降档截图差异报告"，避免 Agent 在 HD 档调好效果、S 档导出变样。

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

### 2.1 S 档管线内容

| 模块 | 设计 |
|---|---|
| 着色模型 | 金属度/粗糙度 PBR + 可选 sheen（布料）、clearcoat（车漆）、emission、各向异性（可选）；能量守恒；材质参数来自 `.material.json` |
| 光照 | 聚类前向（clustered forward+）：16×9×24 视锥聚类，单帧上限 1,024 盏局部灯；太阳（方向光）+ 局部灯类型：点/聚光/矩形（面光源近似）/带 IES 轮廓（P2） |
| 阴影 | 太阳级联阴影贴图（4 级，CSM，稳定级联按 texel 对齐防闪烁）；局部灯阴影图集（每帧按重要性挑选 ≤16 盏，其余灯无阴影）；软阴影 PCF；接触阴影（屏幕空间，可选，P2） |
| 天空与环境 | 解析天空（大气散射近似）+ 程序化云层（S 档 2D 视差云，HD 档体积云）；环境光来自项目烘焙的 IBL（球谐 + 预过滤镜面立方体贴图，导入器生成）或解析天空的实时近似 |
| 曝光与色调 | 自动曝光（直方图/亮度阈值，可配 EV 范围）；色调映射默认 AgX（可配 ACES/Reinhard/中性）；白平衡、对比度、饱和度 |
| 后处理 | Bloom（多级下采样/上采样）、颜色分级查找表（3D LUT，项目可导入）、暗角、胶片颗粒、景深（S 档单平面/深度雾化近似）、运动模糊（可选，相机/物体）、FXAA；超分：关闭 / FSR 类空间上采样（质量档可配） |
| 贴花 | 延迟贴花（屏幕空间投影到深度/法线缓冲）简化版；上限 256/帧，按距离排序 |
| 透明与半透明 | 排序透明；水的折射用屏幕空间颜色 + 法线扰动（受水体与海洋模块驱动，见 [architecture/05](05-world-generation.md)） |
| 粒子/VFX | GPU 粒子（从 `sim-core` 的确定性发射器状态派生）：公告板、拖尾、光束、网格粒子；位移/溶解/发光材质节点 |
| 2D | 独立 2D 通道（精灵、瓦片地图、2D 光源、像素相机）见 [architecture/07](07-audio-ui-2d-input.md) |
| UI | Heph UI 合成层（TSX 渲染为四边形 + 字体图集），永远在场景之后 |
| 抗锯齿 | 默认 MSAA×2 或 FXAA（项目级）；TAA 作为 HD 档实验项（需速度缓冲，不在 S 档承诺） |

### 2.2 HD 档（P3）内容与约束

- 虚拟几何（网格簇 + 软件光栅可见性）、屏幕空间/世界空间 GI（探针或软件混合）、光线追踪反射与阴影（`wgpu` 支持时；不支持则自动回退 S 档路径）、体积云、FFT 海面（与物理 ocean 谱共享参数，但分辨率更高）、局部曝光（亮度分区）、纹理流送、最多 3,072 灯。
- **约束**：每个 HD 特性必须带 `available: true/false` 能力探测与 S 档回退路径；`view.compare {tier:"S", against:"HD"}` 生成两档差异报告（平均像素差、最大区域差、差异热区），由 `view.render` 记入证据。HD 特性不得改变数据语义。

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
| Windows x64 | DX12（默认）/ Vulkan | 主目标；HD 档仅此平台优先 |
| Linux x64 | Vulkan | CI 与服务器 |
| macOS ARM64 | Metal | 后期（P2+）；HD 档能力探测 |
| Web（WASM + WebGPU） | WebGPU | 导出的 Web 游戏：S 档 feature 子集；无 WebGPU 则提示（不提供 WebGL2 回退承诺）；Web 导出默认 `quality: medium` |
| 无头 CI | `heph-refraster` | 见 §6 |

降级规则：能力探测失败（缺特性/显存不足/驱动旧）→ 按 `quality` 档位自动降低（阴影级联数、灯数、分辨率缩放、关闭超分等），并在渲染统计中标记 `degraded: true` 与原因；不静默崩溃，不改变模拟。

---

## 8. 测试与验收

- 单元：数学与材质编译、WGSL 前端诊断（行/列/修复提示）、材质变体枚举、RenderGraph 资源生命周期。
- 图像：refraster 的黄金场景（10 个标准测试场景：PBR 球阵、阴影、天空、透明、粒子、UI、2D、地形混合、水、雾）。
- GPU 冒烟（有 GPU 的 CI runner，可选门禁）：与 refraster 的结构指标对齐（物体 ID 覆盖率差 ≤ 5%）。
- 基准场景：`bench.run` 固定 3 个（kart 赛道、城市街区、森林）用于 `profile.*` 与预算回归。
