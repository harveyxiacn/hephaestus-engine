# Hephaestus Engine（赫淮斯托斯引擎）

> **一个为 AI Agent 而生的开源确定性游戏引擎与资产锻造平台。**
> 覆盖 **2D / 3D / VR / AR / MR**，架构上支持从轻量网页（Three.js / WebXR）一路演进至原生 **3A 级高质量游戏**；每一次修改都是一条命令，每一条命令都可证明正确。

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

- **语言**：Rust（Edition 2024，`#![forbid(unsafe_code)]`）+ TypeScript / Three.js
- **开源许可**：[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)
- **短名**：**Heph**（`/hef/`），贯穿命令行、MCP 网关、项目格式与开发包

---

## 1. 核心定位与设计主张

Hephaestus（希腊神话中的工匠与锻造之神）旨在打造一座**让人类开发者与 AI Agent 共同锻造游戏的引擎**：不仅让 Agent "能调用"，更让 Agent 的每一次修改具备**不可变修订、跨平台确定性与密码学证据门禁**。

| # | 设计主张 | 对应文档 |
|---|---|---|
| 1 | **证明随行（Proof-carrying changes）**：修改不是裸 patch，而是带声明（Claim）的变更；验证栈逐条解除声明，BLAKE3 + Ed25519 签名的证据包挂到不可变修订上 | [agent/01](docs/agent/01-agent-protocol.md) · [agent/03](docs/agent/03-verification-stack.md) · [ADR-0007](docs/adr/0007-evidence-gated-changes.md) |
| 2 | **跨架构、可复现的确定性**：模拟内核采用软件定义的 `DF32` + Q32.32 `Fix32` 数学域与 ChaCha8 RNG，与硬件浮点、线程数、编译器优化解耦，输出逐 tick 逐系统 Blake3 摘要 | [architecture/02](docs/architecture/02-deterministic-kernel.md) · [ADR-0002](docs/adr/0002-determinism-contract.md) |
| 3 | **一切皆命令，修订不可变**：编辑器、CLI、AI Agent 网关与插件走同一命令通道；支持 `dryRun`、`ifRevision`、幂等 `clientOpId`、作用域租约与三方语义合并 | [architecture/10](docs/architecture/10-editor-workflow.md) · [architecture/12](docs/architecture/12-data-and-project-format.md) · [ADR-0004](docs/adr/0004-agent-gateway-and-revisions.md) |
| 4 | **为 AI Agent 省上下文**：MCP 网关默认只暴露精简核心工具集（≤ 2,400 tokens），其余领域工具（`xr` / `2d` / `web` 等）按需动态启用；通过 `heph://` 资源按名获取 Schema 与文档 | [agent/01](docs/agent/01-agent-protocol.md) · [agent/02](docs/agent/02-tool-catalog.md) · [agent/06](docs/agent/06-xr-2d-threejs-agent-tools.md) |
| 5 | **测试即资产、缺陷可冻结**：试玩与回放可固化为可执行规格 `*.hephspec.json`，配合 `heph-verify` 实现确定性回归、首个分叉 tick/字段定位与策略门禁 | [agent/03](docs/agent/03-verification-stack.md) · [delivery/03](docs/delivery/03-benchmarks-and-evaluation.md) |
| 6 | **默认本地、最小权限**：项目与数据留在本地；策略文件 `heph.policy.json` 控制角色权限、拒绝列表、导出目标与预算上限 | [agent/05](docs/agent/05-safety-security-governance.md) |
| 7 | **全模态统一与三层渲染演进**：同一确定性世界支持 **2D / 3D / VR / AR / MR** 五种呈现，渲染层解耦为 **Tier 0（2D / Web / Three.js + WebXR）→ Tier 1（原生 `wgpu` S 档 PBR）→ Tier 2（原生 3A HD 档：虚拟几何 / GI / 大世界流式）** | [architecture/04](docs/architecture/04-rendering.md) · [architecture/13](docs/architecture/13-xr-spatial-and-web-threejs.md) · [ADR-0008](docs/adr/0008-xr-spatial-and-threejs-bridge.md) |
| 8 | **原生对接 Three.js 与网页生态**：提供 `@heph/three-bridge`、同源 `heph-wasm` 与 Vite + Three.js **Heph Web Studio**，支持 WebSocket 实时推流、浏览器内确定性回放与独立 `web-threejs` 网页导出 | [architecture/13](docs/architecture/13-xr-spatial-and-web-threejs.md) · [guides/quickstart](docs/guides/quickstart-ai-agent-and-threejs.md) |
| 9 | **Rust AI-Native 程序化建模（Heph Forge）**：内置低占用、毫秒级无头并发的确定性程序化建模与 `.glb` 资产锻造内核（CSG / SDF / 自动 UV / LOD / 碰撞体），并与 Blender / glTF 2.0 / OpenUSD 生态无缝互补 | [architecture/14](docs/architecture/14-heph-forge-rust-ai-dcc.md) · [ADR-0009](docs/adr/0009-heph-forge-and-aaa-tier.md) |

---

## 2. 标识符与仓库结构

| 标识 / 目录 | 含义 |
|---|---|
| `crates/heph-math` | 软件 IEEE-754 `DF32`、Q32.32 `Fix32`、确定性向量/四元数/三角函数、ChaCha8 RNG |
| `crates/heph-schema` | 项目清单、场景、2D/3D/XR/Three.js 组件、`XRInputFrame`、`HephSpec`、修订/证据/策略强类型契约 |
| `crates/heph-core` | `EntityId`、UID 双向表、`InputFrame`、`EventBus`、Blake3 状态哈希、COW 快照 |
| `crates/heph-sim` | 确定性 `World`、2D/3D 物理与触发器、四轮载具动力学、Raycast、回滚与分叉定位 |
| `crates/heph-spatial` & `heph-xr` | 确定性 XR 空间交互（射线选取、抓取/释放、锚点）与无头合成 XR 设备 |
| `crates/heph-format` | 规范 JSON 读写、JSON/UID Pointer、RFC 6902 Patch、逆补丁与三方语义合并 |
| `crates/heph-workspace` | 单写者工作区、不可变修订哈希链、租约、幂等 `clientOpId`、策略门禁与崩溃恢复 |
| `crates/heph-verify` | 静态契约检查、Critic、`.hephspec.json` 执行器、回放比对与 Ed25519 证据包 |
| `crates/heph-script` | TypeScript/JS 行为脚本确定性沙箱运行时（`defineBehaviour`） |
| `crates/heph-forge` | Rust AI-Native 程序化建模与标准二进制 `.glb` (glTF 2.0) 锻造内核 |
| `crates/heph-wasm` | 同源浏览器 WASM 门面（`WasmWorld`，`wasm32-unknown-unknown`） |
| `crates/heph-daemon` | Axum HTTP Query API + `/v1/ws/bridge` WebSocket 推流 + Web Studio 静态托管 |
| `crates/heph-cli` (`heph`) | 命令行入口：`new` / `check` / `test` / `replay` / `serve` / `export` / `selftest` / `mcp` |
| `crates/heph-agent` (`heph-agent`) | 面向 AI 助手的 MCP over stdio 网关 |
| `packages/@heph/api` & `@heph/three-bridge` | TypeScript 引擎契约与 Three.js 2D/3D/WebXR 桥接库 |
| `apps/web-studio` | Vite + Three.js 实时可视化预览与 AI Agent 调试台 |
| `examples/` | 3 套自包含标准示例：`kart-demo`（3D）、`platformer-2d`（2D）、`xr-spatial-lab`（VR/AR/MR） |

---

## 3. 快速开始

### 环境要求

- Rust stable（Edition 2024，`cargo`）
- Node.js ≥ 20（`npm`）

### 常用命令

```bash
# 1. 运行引擎全链路无头自检（2D / 3D / XR 确定性 + 修订 + 签名验证）
cargo run -p heph-cli -- selftest

# 2. 运行 Rust 全工作区测试与代码检查
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# 3. 创建并校验一个新项目（支持 kart | platformer-2d | xr-spatial）
cargo run -p heph-cli -- new my-game --template xr-spatial
cargo run -p heph-cli -- check my-game --json
cargo run -p heph-cli -- replay my-game --ticks 120 --verify

# 4. 安装前端依赖、运行测试并构建 Web Studio
npm install
npm test
npm run build

# 5. 一键启动引擎 Daemon 并同端口托管 Three.js Web Studio
cargo run -p heph-cli -- serve my-game --port 47610 --studio apps/web-studio/dist

# 6. 启动面向 AI Agent 的 MCP 网关（stdio）
cargo run -p heph-cli -- mcp my-game

# 7. 导出脱离 daemon 可独立运行的 Three.js 网页包
cargo run -p heph-cli -- export my-game --target web-threejs --out dist-web

# 8. 或直接以离线演示模式启动 Web Studio（无需 daemon，即时预览 2D/3D/VR/AR/MR）
npm run dev
```

更多 Claude Code / Codex / Cursor / Antigravity MCP 配置及 Three.js 嵌入示例，请参阅 [docs/guides/quickstart-ai-agent-and-threejs.md](docs/guides/quickstart-ai-agent-and-threejs.md)。

---

## 4. 文档导航

### 4.1 指南与产品
- [guides/quickstart-ai-agent-and-threejs.md](docs/guides/quickstart-ai-agent-and-threejs.md) — AI Agent MCP 接入与 Three.js 网页集成快速上手
- [product/01-vision-prd.md](docs/product/01-vision-prd.md) — 产品愿景、需求矩阵（FR/NFR）与分阶段目标
- [product/03-personas-and-scenarios.md](docs/product/03-personas-and-scenarios.md) — 核心用户画像与端到端剧本
- [product/04-multimodal-2d-3d-xr-threejs-scenarios.md](docs/product/04-multimodal-2d-3d-xr-threejs-scenarios.md) — 2D / 3D / VR / AR / MR 与 Three.js 协作剧本及示例规格

### 4.2 架构设计
- [architecture/01-system-overview.md](docs/architecture/01-system-overview.md) — 系统总览、Crate 依赖边界与确定性域划分
- [architecture/02-deterministic-kernel.md](docs/architecture/02-deterministic-kernel.md) — 确定性内核、ECS、数学域与回滚快照
- [architecture/03-simulation-physics-vehicles.md](docs/architecture/03-simulation-physics-vehicles.md) — 刚体物理、角色、四轮载具与导航
- [architecture/04-rendering.md](docs/architecture/04-rendering.md) — 三层渲染策略（Tier 0 Web / Tier 1 S 档 / Tier 2 3A HD 档）与无头参考光栅器
- [architecture/05-world-generation.md](docs/architecture/05-world-generation.md) — 地形算子栈、水文、植被、聚落与 GIS
- [architecture/06-gameplay-scripting-animation-ai.md](docs/architecture/06-gameplay-scripting-animation-ai.md) — TypeScript 行为脚本、动画与 NPC
- [architecture/07-audio-ui-2d-input.md](docs/architecture/07-audio-ui-2d-input.md) — 音频、UI、2D 与输入映射
- [architecture/08-networking.md](docs/architecture/08-networking.md) — 回滚多人联机与 Web/原生互通
- [architecture/09-asset-pipeline.md](docs/architecture/09-asset-pipeline.md) — 内容寻址资产管线、烹饪与来源许可
- [architecture/10-editor-workflow.md](docs/architecture/10-editor-workflow.md) — 编辑器协议、热重载与多 Agent 协作
- [architecture/11-build-export-platforms.md](docs/architecture/11-build-export-platforms.md) — 构建、跨平台导出与崩溃报告
- [architecture/12-data-and-project-format.md](docs/architecture/12-data-and-project-format.md) — 文本优先的项目与场景格式
- [architecture/13-xr-spatial-and-web-threejs.md](docs/architecture/13-xr-spatial-and-web-threejs.md) — 2D / 3D / VR / AR / MR 统一空间架构与 Three.js 桥接
- [architecture/14-heph-forge-rust-ai-dcc.md](docs/architecture/14-heph-forge-rust-ai-dcc.md) — Rust AI-Native 建模软件（Heph Forge）可行性研究与架构设计

### 4.3 Agent 协议、规范与交付
- [agent/01-agent-protocol.md](docs/agent/01-agent-protocol.md) — MCP 协议、命令信封、修订、租约与并发合并
- [agent/02-tool-catalog.md](docs/agent/02-tool-catalog.md) — 完整工具目录（核心工具 + 15 个按需工具包）
- [agent/03-verification-stack.md](docs/agent/03-verification-stack.md) — 静态检查、Critic、PlayAgent、规格测试与证据包
- [agent/04-context-memory-knowledge.md](docs/agent/04-context-memory-knowledge.md) — 知识包、`heph://` 资源与上下文预算
- [agent/05-safety-security-governance.md](docs/agent/05-safety-security-governance.md) — 沙箱、权限、支出账本与安全治理
- [agent/06-xr-2d-threejs-agent-tools.md](docs/agent/06-xr-2d-threejs-agent-tools.md) — `xr`/`2d`/`web` 工具包、WebSocket 桥接与 MCP 实现契约
- [specs/01-query-api.md](docs/specs/01-query-api.md) · [specs/02-cli.md](docs/specs/02-cli.md) · [specs/03-error-codes.md](docs/specs/03-error-codes.md) · [specs/schemas/](docs/specs/schemas/)
- [delivery/01-roadmap-milestones.md](docs/delivery/01-roadmap-milestones.md) · [delivery/02-engineering-plan.md](docs/delivery/02-engineering-plan.md) · [delivery/03-benchmarks-and-evaluation.md](docs/delivery/03-benchmarks-and-evaluation.md) · [delivery/04-mvp-implementation-blueprint.md](docs/delivery/04-mvp-implementation-blueprint.md)
- [adr/](docs/adr/README.md) — 架构决策记录（ADR-0001 至 ADR-0009）
- [glossary.md](docs/glossary.md) — 中英术语表

---

## 5. 贡献者与开源许可

Hephaestus Engine 是一个 **Human + Multi-Agent Vibe Coding** 协同开源项目，完整团队与分工见 [CONTRIBUTORS.md](CONTRIBUTORS.md)：

- **Project Creator**：Harvey Xia ([@harveyxiacn](https://github.com/harveyxiacn))
- **AI Agent Core Team**：**Gemini 4 Neon**（总编排主控）· **Claude Opus 5.5**（总架构 / Workspace & Verify）· **GPT-6.3 Astra**（Rust 确定性内核 / Daemon / CLI / MCP / Script）· **DeepSeek V4.1**（Agent 契约 / WASM / Forge 建模内核 / 示例）· **Claude Sonnet 5.5**（Three.js 桥接 / Web Studio）

欢迎提交 Issue 与 Pull Request，贡献规范请参阅 [CONTRIBUTING.md](CONTRIBUTING.md)。
本项目采用 **MIT** 或 **Apache-2.0** 双重开源许可，你可以任选其一使用。
