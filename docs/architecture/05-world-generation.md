# 架构 05 · 世界生成

> 世界生成回答两个问题：**（1）地形、水、植被、道路、城镇是怎么"算"出来的；（2）当 Agent 改了其中一步，哪些结果必须重算、哪些不能悄悄变。**
> 所属：`heph-worldgen`。所有**影响可行走面、碰撞、导航、雾/风等玩法可见量**的输出在 `sim-core`（`DF32`/整数）中求值并进入世界哈希；纯外观（草密度微调、云层、尾迹、材质细节）标为 `cosmetic`。生成过程是**纯函数**：`(算子栈, 参数, 种子, 输入数据哈希) → 输出 + 哈希`，唯一随机的来源是显式命名的 `Rng::stream("worldgen/<layer>", seed)`（见 [architecture/02](02-deterministic-kernel.md) §4）。

---

## 1. 总体模型：世界 = 图层栈 + 配方 + 覆盖

```
heph.project.json
  └─ world: { seed, layers: [ terrain, hydrology, ocean, foliage, roads, parcels, settlements, scatter, … ] }
```

| 概念 | 说明 |
|---|---|
| **图层（layer）** | 有名字、有类型、有依赖的世界数据层。地形图层依赖水文，植被依赖地形+水文+地块，城镇依赖道路+地块……构成 DAG |
| **配方（recipe）** | 一组预置的图层组合与参数（如 `alpine_lake`、`coastal_town`、`desert_canyon`）。配方是普通数据文件（`recipes/*.world.json`），Agent 可复制、改参数、另存为新配方 |
| **覆盖（override）** | 对手工编辑（雕刻、刷植被、挪建筑）的显式记录。覆盖不是"把生成结果改掉"而是以**命名层**参与最终合成：`final = override(recipe(...))`，随时可列出、可回滚、可比较 |
| **溯源（provenance）** | 每个生成实体带 `origin: { layer, op, paramsHash, seed, source? }`；`world.trace`/`terrain.stats` 能回答"这块石头从哪来" |
| **增量重建** | 算子输出带内容哈希；只有输入哈希变化的算子重算；地形按 **tile（64 m × 64 m，高度 129×129 顶点）** 分块，局部编辑只重算受影响 tile 及其下游（例如水文受影响的汇水区） |
| **确定性** | 浮点运算全部 `DF32`；噪声、侵蚀、散布 RNG 都基于名称流 + 坐标；区域化生成时每 tile 用自己的坐标哈希，因此**并行重算与串行结果逐位相同** |

**核心规则（【设计】）**：一个生成步骤的结果**不得**依赖"上一次运行留下的状态"或求值顺序；如果 Agent 改了种子或某层参数，下游图层的变化会在 `check.run` 的 "世界差异报告"里以统计形式呈现（例如"可行走面积变化 −12%"、"道路与地形穿插 3 处"），而不是无声无息。

---

## 2. 地形

### 2.1 数据文件（`*.terrain.json`）

```json
{
  "name": "terrain.valley",
  "size": { "x": 2048, "z": 2048 },
  "tileSize": 64,
  "heightRange": [-40, 420],
  "stack": [
    { "op": "landform",  "params": { "type": "valley", "width": 900, "depth": 120, "orientationDeg": 30 } },
    { "op": "noise",     "params": { "kind": "ridged", "freq": 0.0012, "amp": 60, "octaves": 5, "warp": 0.35, "seed": 11 } },
    { "op": "erosion",   "params": { "kind": "hydraulic", "drops": 120000, "lifetime": 48, "strength": 0.6 } },
    { "op": "pads",      "params": { "from": ["parcels", "roads"], "falloff": 12 } },
    { "op": "shoreline", "params": { "waterLevel": 0, "beachWidth": 18, "beachSlope": 0.08 } },
    { "op": "layers",    "params": { "layers": [
        { "material": "grass",    "rule": { "slopeMaxDeg": 34, "height": [-10, 300] } },
        { "material": "rock",     "rule": { "slopeMinDeg": 34 } },
        { "material": "sand",     "rule": { "nearWater": 20, "height": [-2, 6] } },
        { "material": "snow",     "rule": { "heightMin": 280, "slopeMaxDeg": 45 } }
    ] } }
  ]
}
```

### 2.2 算子（op）目录

| 类 | 算子 | 说明 |
|---|---|---|
| 地貌 | `landform`（`plain/hills/valley/mountain/plateau/basin/canyon/island/coast/archipelago/dunes/river_valley`） | 解析或有理函数式的大尺度形状；可用控制点/方向参数化；可叠加 |
| 噪声 | `noise`（`fbm/ridged/billow/warped/voronoi`） | 确定性梯度噪声 + 域扭曲；参数含频率、振幅、八度、增益、种子；坐标用 `DF32` |
| 侵蚀 | `erosion`（`hydraulic`、`thermal`、`wind`） | 水力侵蚀用固定滴数粒子模拟（与 [architecture/02](02-deterministic-kernel.md) 的固定迭代原则一致；每滴用名称流 RNG）；`wind` 用于沙丘/雪脊 |
| 塑形 | `curve`（高度重映射曲线）、`terrace`、`flatten`、`mask`（按坡度/高度/距离/图层混合）、`smooth` | 数据驱动 |
| 结构 | `pads`、`roads`（沿路网做平整/放坡）、`shoreline`、`river_carve`、`crater`、`cave_entrance`（洞口标记，不做真洞穴网格） | 依赖上游图层 |
| 手工 | `sculpt`（raise/lower/smooth/flatten/ridge/erode 笔刷，带半径/强度/遮罩） | 来自 `terrain.edit`；以覆盖层形式记录编辑序列（`.terrain.edits.jsonl`），可重放、可撤销 |
| 材质 | `layers`（材质层叠加：高度/坡度/曲率/邻近/噪声扰动/遮罩）；输出 4 层 splat 权重 | 渲染与物理表面（脚步声、轮胎摩擦、粒子）共用同一权重 |

- **算子栈编辑**：`terrain.stack {action: "list" | "add" | "set" | "remove" | "move" | "rewrite"}`，每次改动生成新的内容哈希，返回每步耗时与输出摘要（高度范围、坡度直方图、各 tile 哈希）。
- **采样**：`terrain.sample {points: [[x,z]…]}` → 高度、法线、主导材质、坡度、水面距离。`terrain.preview` 返回指定相机/俯视的渲染或高度图缩略图 + 统计。
- **统计**：`terrain.stats` → 高度直方图、坡度分布、材质面积占比、可行走面积、tile 哈希、与上一修订的差异。
- **碰撞与导航**：`heightfield` 碰撞形状直接引用 tile 高度数据；导航烘焙读同一数据 + `water`/`slope` 规则，不另生成一套地形。

### 2.3 与渲染的边界

渲染可以用更高精度的法线/曲面细分与宏观法线贴图，但几何高度、材质权重与玩法查询来自同一份 `sim-core` 数据；不允许渲染侧"打磨"高度导致脚底悬空或陷入（`view.compare` 的"贴地误差"探针会抓这一类问题：在 64 个随机点比较渲染表面与物理高度，差 > 2 cm 报 `visual-ground-mismatch`）。

---

## 3. 水文、水体与海洋

### 3.1 内陆水（`hydrology` 图层）

- **水流累积**：在高度场上做确定性流向计算（D8/多流向），累积汇水 → 河网（Strahler 级别）→ 河谷下切；湖泊 = 洼地填平后的水位面。
- **输出**：`waterBody`（湖泊/水库：水位面多边形 + 深度）、`river`（中心线 + 宽度/流量/流速曲线）、`waterfalls`（落差标记）、`flowMap`（流向/速度场，供浮力、泡沫、鱼群路径、导航"可游泳"区使用）。
- **动态**：水位可随时间/脚本变化（`waterLevel` 参数、闸门/潮汐）；每条河有 `flowSpeed`。
- **`waterways` 图层**：运河/渠道/管道——由样条 + 截面定义的**人工**水道，水面沿路径线性插值水位、流速与方向；`waterways.configure` 批量设水位/流速/颜色/泡沫/材质。
- **物理**：`water` 组件（盒/形状体积，带 `surfaceY`、`flowVelocity`、`density`、`frictionDrag`、`killZoneBelowY`）驱动浮力探针（见 [architecture/03](03-simulation-physics-vehicles.md) §4.2）与"入水/出水/溺水"事件；`swimVolume` 标记可游泳区域。

### 3.2 海洋（`ocean` 图层）

```json
{
  "name": "ocean.coast",
  "spectrum": {
    "layers": [
      { "kind": "swell",  "dirDeg": 20,  "wavelength": 120, "amplitude": 0.9,  "steepness": 0.6, "speed": 1.4 },
      { "kind": "swell",  "dirDeg": 55,  "wavelength": 47,  "amplitude": 0.35, "steepness": 0.7, "speed": 1.1 },
      { "kind": "chop",   "dirDeg": 10,  "wavelength": 9,   "amplitude": 0.08, "steepness": 0.8, "speed": 0.9 }
    ]
  },
  "beaufort": { "now": 4, "schedule": [ { "atS": 0, "level": 4 }, { "atS": 180, "level": 6 } ] },
  "beach": { "foamWidth": 3.0, "shallowColor": "#2f7f8f", "deepColor": "#0b2b45" },
  "cpuResolution": 2.0
}
```

- **两层实现共享定义**：物理侧用 `DF32` 正弦波叠加（Gerstner 近似，参数来自 `spectrum.layers`，在 `cpuResolution` 网格上按 tick 求值后双线性插值，供浮力/船/角色涉水判定/轮胎打滑/摄像机入水）；渲染侧同一谱生成更高分辨率位移（S 档：顶点位移 + 法线图；HD 档：FFT 海面）。**物理与渲染采样同一谱、同一时钟**（`time` 来自 tick 数 × dt，回滚时自动重算）。
- **蒲福风级时间线（beaufort）**：按模拟秒数切换风级，驱动振幅缩放、泡沫、风噪声、粒子与（渲染）云速；风级突变产生平滑过渡（固定 3 s 斜坡）。
- **海岸交互**：以到岸线的距离（来自水文/地形 `shoreline`）调浅水颜色、浪高衰减（浅水系数）、拍岸泡沫带；船体吃水与浪的交互由物理侧探针决定。
- **`hullMask`**：渲染可选把船体浸没部分内部的水面压下去，避免"船舱进水"的视觉瑕疵；按船体包围形状 + 当前 `surfaceY` 在着色器里求。不影响物理。
- **`water.configure`**：写入/修改水体参数（颜色、透明度、泡沫、折射强度、流动速度、水位、风暴等级）；所有字段经 schema 校验，未知字段拒绝（对比 Talos 0.8.3 的 `waterAttenuation`/`waterSpecular` 无效字段）。

---

## 4. 植被与散布

- **植被预设**（`foliage.preset`）：`tree_oak_a`、`pine_a`、`palm_a`、`bush_a`、`grass_a`、`fern_a`、`cactus_a`……每个预设 = 网格 + 材质 + 生理参数（高度范围、倾斜、LOD 距离、风摆参数、季节色）+ 规则默认值（坡度上限、海拔范围、距水距离、密度、与路/建筑的退距）。
- **散布**（`foliage.scatter` / `scatter.props`）：基于**遮罩场**（坡度/海拔/材质层/湿度/自定义权重图）+ 每 cell 的泊松盘/抖动网格采样 + 名称流 RNG；输出为**实例列表**（位置、朝向、缩放、变体），存于 `.scatter.json`（可重算，但作为缓存带哈希写入图层）。规则："同一 (preset, maskHash, seed) 必得同一实例集合"。
- **手工编辑**（编辑器植被笔刷）：结果作为覆盖记录写入 `.scatter.json` 的 `overrides`（增/删单个实例），不重跑散布。
- **性能结构**：实例按 tile 分块；渲染用 GPU 实例化 + 分层 LOD（0–40 m 全模、40–120 m 简模、远处公告板/无）；草在 S 档用 tile 网格实例化 + 距离淡出。物理侧：树木有简化胶囊/圆柱碰撞体（可被载具撞断——破坏属 Later，先做"撞树减速+树摇晃"与"可移除道具"）；草无碰撞。
- **风**：全局风场（方向、强度、阵风噪声）与 `ocean.beaufort` 关联；树干弯曲、叶片摆动、草浪在着色器中由风参数驱动（cosmetic）。
- **规模目标**：单 tile ≤ 50,000 草实例 + ≤ 3,000 树实例；全图 > 200 万实例时自动启用更粗的散布 LOD（远处实例只参与渲染统计，不生成实体；进入玩法范围才实例化为实体，或用 `instancedScatter` 仅渲染）。

---

## 5. 道路、网络、地块、聚落与建筑

### 5.1 道路（`.road.json`）

```json
{
  "name": "roads.kart_track",
  "kind": "track",
  "closed": true,
  "surface": "asphalt",
  "lanes": [{ "width": 7.0, "surface": "asphalt", "markings": ["edge", "center_dashed"] }],
  "points": [
    { "pos": [0, 0, 0], "width": 8.0, "bankDeg": 0, "curvatureHint": 0.1 },
    { "pos": [40, 3, -80] }
  ],
  "junctions": [ { "at": 0.42, "with": "roads.service", "type": "t_junction" } ],
  "checkpoints": [ { "at": 0.10, "gateWidth": 10 }, { "at": 0.35 }, { "at": 0.60 }, { "at": 0.85 } ],
  "gates": [ { "at": 0.20, "kind": "boost" } ]
}
```

- **样条**：Catmull-Rom / 三次 Hermite（张力可配）；参数化按弧长；高程由 `pads` 贴合地形并局部放坡（`bankDeg` 可选倾斜）。
- **横截面**：车道 + 路肩 + 排水沟 + 护栏；`kind: track | road | path | dirt | rail | boardwalk`。
- **路面采样**：`road.sample {at}` → 位置、切线、法线、宽度、表面类型、摩擦系数、曲率、里程。供：载具轮胎表面、AI 路线跟随（`drive_along_road`）、检查点、摄像机、导航（道路代价更低）。
- **`road.edit`**：增删改控制点、宽度、材质、检查点、闸门；自动重算样条并求与地形/建筑/水体的穿插（穿插 → 警告 `road-terrain-clip`，需 `pads` 或手动整平）。
- **`spline.mesh`**：把样条 + 截面放样为网格并自动 UV（沿弧长 + 环绕），用于护栏、河流驳岸、管道、赛道边墙、赛道网格化本身。

### 5.2 路网生成与地块

- **`network.grow`**（程序化街网）：输入边界/主干/密度图/风格（`grid | organic | radial | hillside | riverside`），生长出分叉/环路路网；输出 `roads` 图层 + 图结构（节点、边、长度、等级、通行方向）。
- **`parcels.subdivide`**：把路网围合的街区细分为地块（面积极值、临街面宽、退线、朝向、可建性评分）；每个地块带 `use`（`residential | commercial | industrial | park | civic | empty`）与 `buildable` 标志；输出 `.parcels.json`。
- **`settlement.generate`**：按配方（密度、功能配比、高度带、风格：`village | town | city | coastal | mountain | industrial | old_town`）+ 地块生成建筑体量、街道家具、广场、绿地；输出建筑实例 + 轻量语义标签。**它与地块、路网是"约束传播"**：改动一处地块用途会重生成其建筑，改动路网会重算受影响地块，其他保持哈希不变。
- **`building.generate`**：单体或批量从**建筑套件（kit）**生成；kit 定义：模块（墙/角/门窗/屋顶/楼梯/檐口/招牌）、规则（层高、开间、屋顶形式 `gable | hip | flat | mansard | shed`）、风格（材料/色彩/细节密度）、变体数。输出：实体树（根 + 子部件）或单一网格 + 碰撞体（简化凸包）+ 可选室内（P3，先做门廊/可进入的壳）。
- **`wall.generate`**：沿样条生成城墙/围墙/护栏，带门洞、垛口、拐角柱，自动在地形上放坡。
- **`bridge.generate`**：跨越河流/沟谷/道路：`arch | beam | suspension | truss`，自动取两端高程与跨径，输出桥面（可行走碰撞体）、桥墩、栏杆；与道路样条自动衔接。
- **`kit.validate` / `kit.describe` / `kit.sheet` / `kit.piece`**（content 工具包）：校验套件模块完整性（连接点、材质引用、碰撞体），描述模块清单，渲染套件总览图（sheet），写入/替换单个模块。
- **`prefab.create` / `prefab.place` / `entity.copy` / `entity.paste` / `entity.fit_proxies` / `entity.align` / `scene.instance_static`**：把生成结果转为可复用的预制体、复制粘贴、给任意网格生成代理碰撞/导航/遮挡体、对齐、批量静态实例化。

### 5.3 "静态生成 vs 实体"分层

| 层 | 内容 | 是否进模拟 |
|---|---|---|
| 地壳 | 地形高度/材质、水面、导航 | 是（sim-core 数据） |
| 静态实体 | 建筑、桥、墙、道路碰撞片、树碰撞体 | 是（静态刚体/触发器，随场景加载） |
| 实例化外观 | 草、远景树、装饰、招牌布条、灯 | 否（渲染实例；被交互的灯/门才升级为实体） |

Agent 写入默认只动数据层；生成物由配方派生，可通过 `provenance` 追到配方；手工覆盖是独立记录，可 `revert`。

---

## 6. 配方（world recipe）

- 文件：`world/<name>.world.json`；内容：seed、图层启用与参数、引用（terrain/roads/ocean/… 文件）、手工覆盖引用、标签（`tags: ["kart","coastal"]`）。
- `world.build`（CLI `heph world build`）按 DAG 顺序求值并输出缓存到 `.heph/world/<hash>/`（tile 数据、navmesh 输入、散布缓存、溯源表）；`world.diff {a, b}` 输出两份配方的统计差异；`world.trace {entity|point}` 返回来源算子/参数/seed。
- **模板**：`world.recipe.list` 列出内置配方（`flat_ground`、`hilly_meadow`、`coastal_town`、`alpine_lake`、`desert_canyon`、`archipelago`、`urban_block`、`race_track`）。

---

## 7. GIS / 地理数据导入

【观察】Talos 有 Globe 分页、地理数据引用与 `gis.*` 插件（见 [research/03](../research/03-talos-capability-inventory.md) §15–16）。

【设计】Hephaestus 把真实地理数据做成**可选插件 + 离线数据包**：

- **插件 `heph-gis`**（WASM 沙箱，权限：仅读导入目录）：解析 **GeoTIFF / DEM**（高程栅格 → 高度图）、**GeoJSON / Shapefile / GeoPackage 子集**（道路/水系/建筑轮廓/土地利用）、**OSM PBF 子集**（道路、水体、建筑、绿地）为世界图层输入。
- **坐标**：本地投影（UTM/Web Mercator 可选），原点 `origin {lat, lon}`；图层带 `crs` 与分辨率；高度单位与垂直基准显式声明。
- **离线数据包**：`*.hephgeodata`（内容寻址 zip：瓦片栅格 + 矢量 + 元数据 + 许可文本）；由 `heph geodata fetch --pack <id>` 获取或用户自备；**不联网也能构建**，`heph geodata list` 显示本地已有包。
- **流派映射**：真实道路/建筑轮廓 → `roads`/`parcels` 图层（`import.mode: "as_is" | "simplify" | "inspire"`）；真实地形 → `landform` 的 `dem` 算子输入。
- **署名与许可**：导入数据必须带 `attribution` 与 `license` 字段（例如 OSM 的 ODbL 署名）；缺失 → 导出门禁失败（`license-missing-attribution`）；导出进程自动生成 `ATTRIBUTION.txt`。生成物溯源中记录数据包哈希与许可。
- **规模**：tile 化加载；大于 4 km × 4 km 的 DEM 走流式地形（P3）；小球面/全球视图（Globe 类）不在 P0–P3 承诺范围，列为 Later。

---

## 8. 工具与 CLI 对照

| 工具（world 包） | 对应 CLI / 内部 API |
|---|---|
| `terrain.create` / `terrain.apply` / `terrain.edit` / `terrain.stack` / `terrain.sample` / `terrain.preview` / `terrain.stats` | `heph world terrain …` |
| `water.configure` / `waterways.configure` | `heph world water …` |
| `foliage.preset` / `foliage.scatter` / `scatter.props` | `heph world scatter …` |
| `network.grow` / `parcels.subdivide` / `settlement.generate` / `building.generate` / `wall.generate` / `bridge.generate` | `heph world settlement …` |
| `spline.mesh` / `road.edit` | `heph world road …` |
| `road.sample`（measure 包）/ `scatter.props` 的测量部分 | `heph world sample …` |

---

## 9. 测试与验收

- **确定性**：同一配方在两个线程数、两个架构上构建 → 所有 sim 相关 tile 哈希与实例列表逐位相同；cosmetic 噪声允许不同但必须写入 `cosmeticDiff`。
- **增量正确性**：改动 `terrain.edit` 一处 → 只有受影响 tile 哈希改变；`world.diff` 报告与全量重算一致。
- **约束检查**（`check.run`）：道路坡度超限（`road-grade-exceeded`）、建筑与道路/水穿插、桥未落脚、树长在路面上、水体无出口（`water-basin-sealed`）、地块无临街面（`parcel-no-frontage`）。
- **视觉/结构**：refraster 俯视高度图与导航网格覆盖叠加图；植被越界、建筑悬空的结构断言。
- **性能**：2 km × 2 km 地形 + 4 层噪声 + 水力侵蚀（12 万滴）在 4 核上 ≤ 20 s 构建；单 tile 局部重算 ≤ 150 ms。
