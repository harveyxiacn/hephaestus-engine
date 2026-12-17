# 架构 09 · 资产管线

> 所属：`heph-asset`（导入、烹饪、内容寻址存储）、`heph-workspace`（`provenance.jsonl`、许可门禁）、`heph-plugin-host`（生成 Provider、第三方导入器）。
> 【观察】Talos 有资产库（本地/共享）、"先搜后生成"的生成资产（付费步骤明示、含熔断与配额）、来源记录、失败资产生成报告、`.import` 设置与再处理、`asset.*` / `library.*` 工具（见 [research/03](../research/03-talos-capability-inventory.md) §18、[appendix-a](../research/appendix/appendix-a-agent-tools.md)）。
> 【设计】Hephaestus 保留这些能力，但把"资产从哪来、许可是什么、花了多少钱、是不是 AI 生成"做成**每条资产都必须有的结构化元数据**（`provenance.jsonl`），并把外部付费生成做成**带报价、账本、上限与审批令牌的 Provider 接口**——模型/服务可插拔，Agent 不能绕过花费控制。

---

## 1. 内容寻址存储（`.heph/assets/objects/`）

- 每个**导入产物**与**源文件**以内容哈希（Blake3-256）寻址：对象路径 `objects/<aa>/<bb>/<full-hash>`；类型化元数据存于 `objects/<hash>.meta.json`。
- **ID 语法**（在场景/材质/脚本中引用资产）：`asset:<kind>/<logical-path>@<short-hash>`；`logical-path` 是项目内稳定路径（如 `assets/meshes/kart.glb`），`short-hash` 是导入产物哈希前 8 位。实际解析由 `.heph/assets/index.json`（可重建的派生物）完成。
- **不可变**：对象一旦写入不可修改；重新导入产生新哈希；场景引用旧哈希 → 旧资产仍可用（可移出/垃圾回收需显式 `heph assets gc`）。
- **去重**：同内容不同文件名 → 同一对象；同源不同导入设置 → 不同产物（导入设置哈希参与产物哈希）。
- **缓存/重建**：`.heph/` 可删除；`heph assets rebuild` 从 `assets/` 源文件 + `.import.json` 重建全部产物。

---

## 2. 源文件与导入设置（`*.import.json`）

- 源文件放在 `assets/`（或 `library/` 引用的外部源）；每个源可带同名 `.import.json`：

```json
// assets/meshes/kart.glb.import.json
{
  "importer": "gltf",
  "scale": 1.0,
  "upAxis": "y",
  "generateColliders": { "mode": "convexPerMesh", "maxHullsPerMesh": 4, "excludePrefixes": ["wheel_"] },
  "lod": { "auto": true, "screenPercentages": [1.0, 0.5, 0.2] },
  "materials": { "remap": { "kart_body": "paint.kart_red" }, "keepUnknown": true },
  "animations": { "clips": "all", "rootMotion": "detect" },
  "validate": { "maxTriangles": 120000, "maxBones": 120 }
}
```

- **导入器**：

| 类别 | 格式 | 实现 |
|---|---|---|
| 网格/骨骼/动画 | **glTF 2.0**（`.gltf`/`.glb`，含 Draco 可选）；**FBX**（通过可选外部 Blender 或 Autodesk FBX Converter 插件转换——引擎不内置 FBX SDK，文档明示依赖）；OBJ（静态简单几何） | 原生 Rust 解析 glTF/OBJ；FBX 走插件 |
| 纹理 | **PNG / WebP / JPEG / KTX2**（Basis/UASTC 压缩纹理）；EXR/HDR（环境/IBL） | 原生解码 + 压缩（`heph-asset` 内置 KTX2 编码，或外部 `toktx/ktx` 可选） |
| 音频 | **WAV / OGG Vorbis / FLAC**（P2；MP3 仅导入解码不支持流式） | 原生；烘焙目标平台解码格式 |
| 字体 | **TTF / OTF**（含 CJK 子集化） | 原生（`fontdue`/`cosmic-text` 类） |
| 数据 | `.heightmap`（16-bit PNG/R16）、`.road.json`、`.tilemap.json` 等 | 原生 |
| 专用 | `.hephmesh`（引擎中间网格，导入产物，不可手改） | 内部 |

- **再处理**（`asset.reprocess {path, settings}`）：改 `.import.json` → 重导入 → 新哈希；返回差异（三角形数、材质数、包围盒、碰撞体数、LOD 数）；会列出引用旧哈希的场景（`affectedScenes`），可选择迁移或保留。
- **校验**：网格退化三角形、非流形（警告）、法线缺失（自动生成）、超预算（规则码 `asset-poly-budget-exceeded`）、骨骼数超限、贴图分辨率/通道异常；拒绝或警告带修复建议。

---

## 3. 烹饪（cook）与平台产物

- **编辑期产物**（`.heph/assets/`）：解压、可直接加载的中间格式（`.hephmesh` + 元数据 + 缩略图）。
- **平台烹饪**（`export.run` 时按目标）：纹理压缩格式（桌面 BC7/BC5/BC4 + BC1；Web ASTC/ETC2/BC 依探测）、音频解码（OGG/ADPCM/未压缩 PCM 视平台）、网格量化/顶点布局、着色器变体预编译（WGSL 针对目标的预验证）、LOD 生成、碰撞/导航/遮挡预计算、依赖闭包裁剪（只打包被场景/预制体/规格引用的资产）。
- **缩略图**：每个资产渲染 256×256 缩略图（refraster 或 GPU）存于 `.heph/assets/thumbs/`，供 `library.search`、编辑器资产浏览器与 `asset.live` 使用；缩略图是派生物，可重建。
- **增量**：烹饪缓存键 = 产物哈希 + 目标平台 + 烹饪设置；未变者复用。

### 3.1 静态实例化与合批

- 场景里重复的静态资产（树、路灯、围栏段、碎石）由 `instancedScatter` / `scene.instance_static` 标记，导出时合批为实例化绘制调用；在 sim 侧仍是静态碰撞体（树碰撞体可被烘焙为共享凸包）。
- 大世界场景支持"分区加载"（P2+）：场景按 tile 切分，导出包按需加载，资产按引用计数常驻。

---

## 4. 来源、AI 生成与许可（`provenance.jsonl`）

`assets/provenance.jsonl`（追加式；每条记录 = 一个资产的来源事件）：

```json
{"ts":"2026-12-10T09:12:44Z","asset":"asset:mesh/kart_body@3fa9c1d2","source":"file","origin":"assets/meshes/kart.glb","author":"studio","license":"CC-BY-4.0","attribution":"Kart model by Studio Example","ai":null,"hash":"3fa9c1d2…"}
{"ts":"2026-12-11T15:02:10Z","asset":"asset:tex/barrel_rust@a1b2c3d4","source":"generated","origin":null,"provider":"local-sd-xl","model":"sdxl-base+rust-lora","promptHash":"9c…","seed":771,"license":"provider-terms:local-sd-xl","attribution":null,"ai":true,"review":{"status":"approved","by":"human:mei","at":"2026-12-11T15:05:00Z"},"cost":{"usd":0.0,"credits":0},"hash":"a1b2c3d4…"}
```

- **字段**：`source: file | library | generated | remote | engine-builtin`；`license` 必须是 `licenses.json` 已知标识（SPDX 标识如 `CC0-1.0`、`CC-BY-4.0`、`MIT`，或 `provider-terms:<id>`、`proprietary:user`）；`attribution` 文本；`ai`（是否 AI 生成、模型、提示哈希、种子）；`review`（生成资产的审核状态）；`cost`（外部花费）；`hash`。
- **许可门禁**（`library.gate` 与导出前检查）：
  - 缺来源记录或缺失许可 → `license-missing`（警告，导出门禁失败）；
  - `license: "unknown"` 或受限许可而项目策略禁止 → `license-restricted`；
  - 需要署名的资产（CC-BY 等）→ 导出自动生成 `ATTRIBUTION.txt` 并纳入游戏内 credits 屏幕（项目可提供模板）；
  - AI 生成且策略要求人工审核 → 未审核禁止进入发布导出（`ai-review-required`）。
- **篡改防护**：`provenance.jsonl` 每条带前一条哈希（链式）；`heph assets verify` 校验链完整性与资产对象存在性。

---

## 5. 资产库（本地优先）

### 5.1 本地库

- 位置：`<workspace>/library/`（用户级，跨项目共享）或项目内 `assets/`；引擎内置 starter 包（原语网格、默认材质、程序纹理、示例天空、UI 图标、字体 Noto Sans 子集，均为 CC0/内置）。
- **检索**（`library.search`）：按文本（名称/标签/描述）、类别、三角形预算、是否带碰撞体/动画/LOD、许可类型、来源过滤；返回带缩略图、摘要与"导入代价"的条目。
- **处理**（`library.process {asset, ops}`）：缩略图、减面/LOD、碰撞生成、贴图压缩、重命名与打标签、转 KTX2——每步生成派生资产（内容寻址），不改原条目。
- **导入**（`library.import {source}`）：从本地库/URL（带许可元数据）/压缩包导入项目；网络获取需策略允许且写审计。
- **共享**（`library.share {asset, target}`）：导出为 `.hephasset` 包（资产 + 元数据 + 许可 + 来源链 + 预览）；或推送到团队库（后续企业版功能；P0 仅本地包交换）。**共享前自动检查许可是否允许再分发**（`license-non-redistributable`）。

### 5.2 生成资产（`library.generate`）与 Provider 接口

```ts
// 概念接口（Rust trait：heph-plugin-host::AssetProvider）
interface AssetProvider {
  id(): string;
  capabilities(): Array<"text-to-image" | "image-to-texture" | "text-to-mesh" | "image-to-3d" | "text-to-audio" | "text-to-sky" | "local">;
  quote(req: GenerateRequest): Promise<Quote>;        // {costUsd, etaSec, steps?, providerTermsId}
  generate(req: GenerateRequest, onProgress: (p: Progress) => void): Promise<GeneratedAsset[]>; // 产出：文件 + 元数据
  cancel(jobId: string): Promise<void>;
}
```

- **流程（强制顺序）**：`library.search`（先搜！）→ 若无合适资产 → `library.generate {brief, kinds, budget?, provider?}`：
  1. **报价**：调用所有可用 Provider（本地优先：内置程序化/本地模型 Provider，如本地 SD/纹理合成器；远程 Provider 如云端图像/网格生成，需用户配置密钥并以 OS keychain 引用存储）。返回 `{quotes: [...]}`，不自动花费；
  2. **策展**：Agent/用户选定 provider 与报价 → **账本**检查（`heph.policy.json` 的 `spend {currency, perCallMax, perDayMax, perProjectMax, requireApprovalAbove}`）；超限 → 返回 `HEPH-POLICY-SPEND-LIMIT`，需审批令牌（`approvalToken` 由人类在 Studio 或 CLI 批准后签发，带范围与过期）；
  3. **生成**：任务可取消、可重试（指数退避、熔断：同一 Provider 连续失败 N 次进入冷却）、进度回报；输出文件进入本地库并带完整 `provenance`（`ai: true`, provider, model, promptHash, seed, cost）；
  4. **审核**（如策略要求）：进入 `pending_review`，在 Studio 的审核面板做通过/拒绝/再生成；
  5. **落盘**：`library.import` 到项目并记入 `provenance.jsonl`。
- **内建程序化 Provider `heph-procgen`（本地、免费、确定）**：噪声纹理（锈迹/石材/木纹/布料/草地）、网格（岩块、树、栏杆、灯具、管道、箱子、地形笔刷）、天空预设、简单音效合成——覆盖常见需求，**不产生外部花费**；这样"无外部 Provider 也能完整做游戏"。
- **账本**：`.heph/spend/ledger.jsonl`（时间、provider、项目、报价、实际、任务 id、审批令牌引用、资产哈希）；`heph spend report` 汇总；远程调用记录请求 id 与计费回执（如 Provider 提供）。
- **隐私**：发送给远程 Provider 的提示词由用户显式触发（不能因 Agent 自发调用而越过审批阈值）；提示中可能出现的项目文本先经 `heph.policy.json` 的 `redact` 规则处理；无默认遥测。
- **失败资产**：生成失败/被拒/超预算的条目记入 `provenance.jsonl`（`status: "failed"`, 原因）并从库中软删除；报告在 `library.generate` 的返回与 Studio 资产面板可见。

---

## 6. 资产质量测量工具（`assets` 包）

| 工具 | 作用 |
|---|---|
| `asset.import` | 导入源文件（glTF/PNG/WAV/…）到 `assets/` 并生成产物；返回资产 ID、哈希、统计、缩略图 |
| `asset.place` | 把资产放入场景（生成实体：网格 + `renderable` + 自动碰撞/刚体选项 + 材质槽）|
| `asset.reprocess` | 改导入设置并重导入；列受影响引用 |
| `asset.live` | 在运行中的 `play` 会话或编辑器里热替换某资产的产物（观察外观/动画），不改变数据修订 |
| `asset.fidelity` | 资产保真度/一致性测量：贴图实际分辨率与覆盖率、texel 密度（每米像素）、网格三角形预算、UV 拉伸、LOD 跳变、缩放后是否穿模；返回逐项指标与阈值判定 |
| `asset.ruler` | 尺寸标尺：把资产与参照物（角色 1.8 m、门 2.1 m、车 4.5 m、台阶 0.18 m）在视口中并排渲染，报告世界尺度错误（鞋盒比车大等） |
| `rig.inspect` | 检查骨架：骨骼数、层级、命名、蒙皮权重异常（未绑定顶点、>4 权重）、缺失绑定、动画片段覆盖、根运动；输出报告与规则码 |
| `library.search` | 检索本地/共享库（见 §5.1） |
| `library.generate` | 生成资产（见 §5.2） |
| `library.process` | 派生处理（见 §5.1） |
| `library.import` | 导入库条目到项目并写来源 |
| `library.share` | 导出 `.hephasset` 包（许可检查） |
| `library.gate` | 许可/来源/审核门禁检查（项目级或单资产）；返回通过/阻断列表 |

> 为什么单列 `asset.fidelity` 与 `asset.ruler`（【设计】）：Agent 生成/导入的资产最常见的低级错误不是"报错"而是**比例错、像素质感错、朝向错**——这些不会让引擎崩溃，却让人一眼看出"AI 做的"。把尺度与保真度变成可测量的工具输出，Critic 与 PlayAgent 就能把它们当作断言。

---

## 7. 测试与验收

- 导入器黄金文件：每类格式至少 3 个样本（正常/含警告/拒绝），断言产物哈希稳定。
- 内容寻址：同文件两次导入 → 同哈希；改 `.import.json` → 新哈希且旧引用仍解析。
- 许可门禁：构造缺失/受限/需署名/AI 未审核四类资产，断言导出门禁行为与 `ATTRIBUTION.txt` 内容。
- Provider：mock Provider 的报价→账本→审批→生成→审核全流程（含超限拒绝、熔断、取消、失败重试）。
- 确定性：`heph-procgen` 生成物在不同机器上哈希一致（使用 `DF32` 噪声，种子入哈希）。
- 性能：导入 50 MB 的 glTF（≤ 20 万三角形）≤ 5 s；`.heph/` 清空后全量重建 200 资产项目 ≤ 60 s。
