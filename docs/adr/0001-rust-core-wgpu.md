# ADR-0001 · Rust 核心 + wgpu，一套代码编译原生与 WASM

- **状态**：已接受（设计基准）
- **日期**：2026-12-17
- **相关**：[architecture/01](../architecture/01-system-overview.md)、[architecture/04](../architecture/04-rendering.md)、[architecture/11](../architecture/11-build-export-platforms.md)、[delivery/02](../delivery/02-engineering-plan.md)

## 背景

- 【观察】Talos Engine 的公开文档与错误信息表明其核心是 Rust（`argus-agent` 等命名、运行时错误码带 Rust/QuickJS 字样），Windows 桌面为主，Linux 测试中，Web 为 WebGPU 预览（官方称导出游戏不能联机）。
- 我们需要的引擎要同时满足：桌面性能（物理/渲染/加载）、无 GPU 的 CI（规格测试与 PlayAgent 要在服务器上跑）、导出 Web、以及**导出物与编辑器运行同一套模拟**（回滚多人、回放 digest 一致、导出物自检）。
- 如果模拟核心与渲染/导出是两套实现（如原生一套 C++、Web 再移植一套），"跨架构确定性"与"导出即可联机"从根上就无法成立。

## 决策

1. 核心用 **Rust**（stable，固定工具链）实现，按 crate 分层（见 [architecture/01](../architecture/01-system-overview.md) §5）。
2. 模拟内核 `heph-sim` 只依赖 `heph-math`/`heph-core`（无 `std` 文件/网络/时间依赖，可在 `wasm32` 上无修改运行）；它编译到 `x86_64`、`aarch64` 与 `wasm32`，三者为**同一份源码**。
3. 渲染统一用 **`wgpu`**（DX12 / Vulkan / Metal / WebGPU 后端），着色器为 WGSL；无 GPU 时回落到 `heph-refraster`（CPU 参考光栅器）。
4. 导出运行时 `heph-runtime` 是 `heph-sim` + 精简渲染/音频/UI/网络 + 外壳的**原生或 WASM 构建**，与编辑器/daemon 共享核心 crate；Web 导出即 `wasm32` 构建 + 静态站点。
5. 不引入 C++ 引擎依赖、不嵌入现有引擎（Bevy/Godot 等）作为核心。

## 后果

**正面**
- 一个 `simContract`、一份确定性代码：导出物与编辑器逐 tick 同摘要可被 CI 直接验证（[architecture/11](../architecture/11-build-export-platforms.md) §4）。
- 原生导出的桌面游戏与 Web 导出页面可以运行同一 `heph-net` 回滚协议（B6）。
- Rust 的所有权/类型系统降低内核与沙箱边界的内存安全风险；WASM 插件宿主（wasmtime）天然同语言。

**负面 / 代价**
- Rust + wgpu 生态中**没有现成的高端渲染全套**（虚拟几何、RT GI、体积云等需自研或长期投入）→ 用 S/HD 两档策略与"不追平"的诚实定位（[architecture/04](../architecture/04-rendering.md) §1）。
- 软件 `DF32` 数学域比硬件 `f32` 慢（估算 5–30 倍，取决于操作）→ 只用于 sim-core；表现层用硬件浮点；提供 `local` 档作为性能逃生口（[architecture/02](../architecture/02-deterministic-kernel.md) §9）。
- WASM 目标的线程、内存与 WebTransport 能力受浏览器限制 → Web 导出默认单线程/较小 `maxRollbackTicks`；能力探测与降级。
- Rust 编译时间与团队学习成本 → 固定工具链、增量构建、crate 边界严格。

## 备选方案

| 方案 | 为何不选 |
|---|---|
| C++/自研渲染（Unreal/自研路线） | WASM 目标与内存安全代价大；团队规模不支持；与"开放格式/协议"理念冲突 |
| 基于 Bevy（Rust） | ECS 调度与变更检测假设与"确定性顺序 + 回滚快照 + 逐系统摘要"需求不一致，改造成本高于自研薄 ECS；编辑器/资产/导出仍需自建 |
| 嵌入 Godot/Unity 作为后端 | 格式与运行时不可控；确定性、回放、证据无法贯穿；导出物的行为不由我们决定 |
| 核心用 C#/TypeScript | 无 GPU 的 CI 与 WASM 可行，但性能（物理/世界生成）与单二进制导出困难；TS 脚本层仍保留（ADR-0005） |

## 备注

- 第三方依赖许可白名单（Apache-2.0/MIT/BSD/Zlib/MPL-2.0 有限）与 SBOM 见 [delivery/02](../delivery/02-engineering-plan.md) §2。
- 本 ADR 不规定 wgpu 版本；实现期在首次集成时以新 ADR 记录主版本与后端优先级。
