# ADR-0009 · 三层渲染演进（Tier 0/1/2，含 3A HD 档）与 AI 原生资产锻造子系统 Heph Forge

- **状态**：已接受（2026-12-17 由总架构师依用户战略决策合入）
- **日期**：2026-12-17
- **相关**：[architecture/14](../architecture/14-heph-forge-rust-ai-dcc.md)（Heph Forge 研究与主设计）、[architecture/04](../architecture/04-rendering.md)（三层渲染）、[product/01](../product/01-vision-prd.md) §1.3、§5.5、§5.15、[architecture/09](../architecture/09-asset-pipeline.md)、[architecture/05](../architecture/05-world-generation.md)、[ADR-0001](0001-rust-core-wgpu.md)、[ADR-0002](0002-determinism-contract.md)、[ADR-0003](0003-text-first-project-format.md)、[ADR-0007](0007-evidence-gated-changes.md)、[ADR-0008](0008-xr-spatial-and-threejs-bridge.md)

## 背景

- v0.2 PRD 把“照片级 3A 画质”列为非目标，渲染只承诺 S 档 + P3 可选 HD 档。用户已正式决定把引擎愿景升级为 **“上至 3A 高质量游戏，下至普通 2D / Web / XR 游戏”全覆盖**。
- 3A 档的瓶颈不只在运行时渲染器，更在**资产供给**：虚拟几何需要 Meshlet 簇 DAG，大世界需要 HLOD 与流式分块，破坏需要预切碎块，物理需要凸分解碰撞，PBR 需要高→低模烘焙。现行资产管线（[architecture/09](../architecture/09-asset-pipeline.md)）依赖外部 DCC（Blender）与导入器，无法以 Agent 可调用、可复现、可并发、可 diff 的方式批量生产这些数据。
- Blender 作为 Agent 后端存在结构性摩擦（重进程、全局状态 + GIL、`.blend` 二进制不可 diff、无字节复现、Python 全权限、GPL 不可链接），详见 [architecture/14](../architecture/14-heph-forge-rust-ai-dcc.md) §2–§4；但其雕刻、绑定、动画、路径追踪能力不可替代。

## 决策

1. **三层渲染架构取代“两档 + 非目标”表述**（详见 [architecture/04](../architecture/04-rendering.md)）：
   - **Tier 0 · Lite**（2D / Web / Three.js / WebGL2 / 移动级 XR）：2D 通道、Three.js 网页客户端（ADR-0008）、低端 WebGPU；P1 起。
   - **Tier 1 · S**（原生 wgpu 标准档，WebGPU 子集）：现行 S 档，所有导出目标的默认质量基线；P0/P1 起。
   - **Tier 2 · HD**（原生 3A 档）：Meshlet 虚拟几何、实时 GI、虚拟阴影贴图（VSM）、大世界流式与 HLOD、虚拟纹理、TAA/时域超分、体积云/雾、FFT 海洋、骨骼动画 GPU 管线、布料、破坏、Sequencer；P3 起分批交付（T2a / T2b）。
   - 项目字段 `render.tier: "lite" | "S" | "HD"`（默认 `S`；既有 `"S" | "HD"` 值语义不变）。三层共享同一场景组件、材质 JSON 与资产源；**降档只损失效果，不损失玩法与数据**。
2. **3A 是正式目标，不再是非目标**；但遵守“**宣称需证据**”：任何 Tier 2 特性只有在能力探测、降档路径（→ Tier 1）、`view.compare` 两档差异报告与基准证据齐备后才可对外宣称（延续 ADR-0007）。
3. **渲染仍是 cosmetic 域**（ADR-0002 不变）：Tier 2 的 GI、VSM、布料（cosmetic 档）、碎屑等不进入状态哈希；影响玩法的破坏碎块、布料碰撞（若玩法依赖）必须在 sim 域以 `DF32`/`Fix32` 求值。
4. **新增 AI 原生资产锻造子系统 Heph Forge（`heph-forge`）**：纯 Rust 内核，声明式配方 IR（`*.forge.json`，规范 JSON，ADR-0003）→ 游戏就绪产物（网格 + UV + LOD + Meshlet + 碰撞 + PBR + 来源基因）；能力含 CSG 布尔、SDF/等值面、半边网格编辑、参数化建筑/道具/岩石/载具/破坏生成器、程序化材质图与烘焙、glb 原生输出、USDA 原生写出；对外提供 MCP 工具包 `forge.*`、`forge` CLI、Forge Studio（Tauri）与 Forge Web（WASM + Three.js）。
5. **Forge 的确定性域为新的 asset 域**，契约 **D-byte**：同配方 + 同输入哈希 + 同 `forgeContract` → 跨 x86-64 / AArch64 / WASM、任意线程数字节一致。允许硬件 `f32`，但禁止 FMA 合成、近似倒数指令、平台 libm 超越函数、非确定归约与 HashMap 迭代序进入输出；GPU 仅用于预览（D-perceptual）。碰撞等进入 sim 的数据在引擎导入时量化到 sim 域。
6. **格式与工具边界**：glTF 2.0（`.glb`）是唯一运行时交付网格格式；OpenUSD 是交换/合成格式（Forge 原生写 USDA，USDC 与组合引擎经可选旁路进程，不自研完整组合引擎）；Blender 是人类精修工位，产出以**密封源资产**进入 Forge 配方。Forge **不链接** Blender 代码，不读写 `.blend`；雕刻、重拓扑、绑定、关键帧动画、离线路径追踪为 Forge 非目标。
7. **许可**：Forge 内核、CLI、MCP 服务器以 **Apache-2.0 OR MIT** 开源并可独立于引擎使用；可选 Blender 插件（GPL）独立仓库、进程隔离。
8. **`heph-procgen` 的网格/纹理生成器并入 Forge** 作为预设配方库；天空与音效预设保留在 `heph-procgen`。
9. **Forge 是 Tier 2 的前置依赖**：Tier 2 基准场景的资产必须 100% 由 Forge 产出或经 Forge 游戏化（Meshlet DAG / HLOD / 碰撞 / 纹素密度统一）。

## 不变量（CI / 规则强制）

| # | 不变量 | 强制方式 |
|---|---|---|
| F1 | `heph-forge*` 不依赖 `tokio`、`std::fs`、`std::time`、`rand`；`wgpu` 仅在 `forge-mat` 的 `gpu` 可选特性中 | `cargo-deny` + `heph-lint` |
| F2 | 黄金配方在 `{x86_64-windows, x86_64-linux, aarch64-macos, aarch64-linux, wasm32} × {1,2,8,64 线程}` 产物哈希一致 | D-byte 矩阵 |
| F3 | 改变规范产物字节的算法变更必须提升 `forgeContract` 并附迁移报告 | 发布检查 |
| F4 | 配方 IR 有界：无递归、`repeat/array` 静态上限、无 I/O、带预算 | Schema + 求值器 |
| F5 | 外部导入内容标记 `untrusted`，永不被解释为指令 | 红队用例 |
| F6 | 每个 Tier 2 特性具备 `available` 能力探测与 Tier 1 回退；回退不改变数据语义 | 渲染测试 + `view.compare` |
| F7 | Tier 2 渲染结果不进入状态哈希 | 依赖规则 + 设计审查 |
| F8 | Forge 内核不链接 GPL/LGPL 代码 | `cargo-deny licenses` |

## 后果

**正面**
- 产品定位覆盖从 2D/Web 小游戏到 3A 级原生游戏，同一项目可通过 `render.tier` 与导出目标切换档位。
- Agent 获得可调用、可复现、可并发、可 diff、可度量的建模能力，资产变更进入证据门禁；无外部 Provider 也能产出游戏就绪资产。
- 3A 档所需的离线数据（Meshlet DAG、HLOD、碎块、凸分解）有统一、确定的来源。
- Forge 作为独立开源项目可服务其他引擎，扩大社区与生态入口。

**负面 / 代价**
- 研发范围显著扩大：Tier 2 渲染与 Forge 均为长期投入，需新增图形与几何方向人力；路线图 P3 被拉长并拆分 T2a/T2b。
- wgpu 的能力缺口（网格着色器、稀疏纹理、64 位原子、光线查询在各后端支持不一）要求 Tier 2 维持软件光栅/软件虚拟纹理等替代路径与多套回退。
- 鲁棒布尔、UV 参数化等需自研或绑定 C++ 库，存在稳定性与确定性风险。
- Forge 生成物的美术质量存在“程序化味”风险，需要风格预设与人类精修通道。

## 备选方案

| 方案 | 为何不选 |
|---|---|
| 维持“不做 3A”，只做 S 档 | 与用户战略决策冲突；限制目标市场 |
| 直接以 Blender（`bpy`）作为 Agent 建模后端 | 结构性摩擦（§背景）；GPL 不可嵌入；无字节复现；安全面大。保留为人类精修与桥接 |
| 嵌入 Houdini Engine 等商业程序化引擎 | 闭源、授权费、不可 WASM、不可开源分发 |
| 把 Forge 能力分散进 `heph-worldgen` 与导入器 | 失去统一 IR、缓存与工具面；Meshlet/碰撞/烘焙重复实现 |
| 自研完整 OpenUSD 组合引擎 | 体量巨大且非差异化；以 USDA 写出 + 旁路进程覆盖互通需求 |
| Tier 2 依赖原生 API（直接 Vulkan/DX12）而非 wgpu | 违背 ADR-0001 的单一代码库；仅在 wgpu 能力不足处以受控原生扩展补充（另立 ADR） |

## 备注与同步状态

- 合入同步状态（2026-12-17）：
  - ✅ [architecture/14](../architecture/14-heph-forge-rust-ai-dcc.md) 新建（研究 + 主设计）
  - ✅ [architecture/04](../architecture/04-rendering.md) 升级为三层渲染（Tier 0/1/2），新增 Tier 2 特性矩阵与 Forge 资产供给
  - ✅ [product/01](../product/01-vision-prd.md) v0.3：移除“不做 3A”非目标，新增 §1.3、FR-E9～E16、§5.15 FR-O1～O12、Forge NFR
  - ✅ [adr/README](README.md) 索引登记
  - ⏳ 待后续合入（不在本轮文件边界内）：[architecture/01](../architecture/01-system-overview.md) crate 地图与确定性边界表（新增 asset 域与 `heph-forge*`）、[architecture/09](../architecture/09-asset-pipeline.md)（`importer:"forge"`、`heph-procgen` 迁移）、[architecture/05](../architecture/05-world-generation.md)（聚落调用 `gen.arch.*`）、[architecture/03](../architecture/03-simulation-physics-vehicles.md)/[06](../architecture/06-gameplay-scripting-animation-ai.md)（破坏、布料、Sequencer 的 sim/cosmetic 划分）、[agent/02](../agent/02-tool-catalog.md)（第 16 包 `forge`，工具计数断言）、[specs/03](../specs/03-error-codes.md)（`HEPH-*-FORGE-*` 错误码与 `forge-*` 规则码）、`project.schema.json`（`render.tier` 增加 `"lite"`）、新增 `forge.recipe.schema.json`、[glossary.md](../glossary.md)（Tier 0/1/2、Forge 术语）、[product/02](../product/02-competitive-positioning.md)（定位升级）、[delivery/01](../delivery/01-roadmap-milestones.md)/[02](../delivery/02-engineering-plan.md)/[03](../delivery/03-benchmarks-and-evaluation.md)（T2a/T2b、F0–F4 里程碑、人力、ForgeBench）、根 `README.md`。
