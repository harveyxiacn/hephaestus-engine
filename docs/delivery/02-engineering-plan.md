# 交付 02 · 工程计划

> 实现期的仓库结构、技术选型、测试金字塔、CI 与确定性农场、人力与估算。与 [delivery/01](01-roadmap-milestones.md) 的里程碑 M0–M3 对应。
> 说明：本仓库当前**只有设计文档**；本文描述的是"开始实现时仓库应长什么样"。仓库布局是建议性的，可按团队习惯调整，但 crate/包边界与依赖方向应与 [architecture/01](../architecture/01-system-overview.md) 一致。

---

## 1. 仓库布局（单仓 monorepo）

```
hephaestus-engine/
├─ Cargo.toml                    # workspace
├─ rust-toolchain.toml           # 固定工具链版本
├─ crates/
│  ├─ heph-math/                 # DF32、Fix32、向量/四元数、确定性超越函数（forbid(unsafe_code)）
│  ├─ heph-core/                 # 时间、tick 循环、命令总线、事件、调度基础
│  ├─ heph-schema/               # 类型注册表 → JSON Schema / TS .d.ts / heph:// 资源 / 文档
│  ├─ heph-format/               # 规范 JSON 读写、JSON Patch、UID、迁移
│  ├─ heph-workspace/            # 目录、清单、修订日志、快照、租约、策略、审计、provenance
│  ├─ heph-sim/                  # ECS、系统、物理、角色、载具、浮力、导航、动画求值、回滚快照、digest
│  ├─ heph-worldgen/             # 地形算子栈、水文、海洋、散布、路网、地块、聚落、套件、配方
│  ├─ heph-script/               # SWC 编译、类型检查驱动、确定性 lint、QuickJS-ng 宿主、ctx 注入
│  ├─ heph-render/               # wgpu 渲染器（S/HD 档）、RenderGraph、材质/着色器编译（naga）
│  ├─ heph-refraster/            # 无头参考光栅器（确定性 CPU）
│  ├─ heph-asset/                # 内容寻址、导入器、缩略图、烹饪、provenance
│  ├─ heph-audio/                # 混音器、事件、合成器、音乐层、Null 后端
│  ├─ heph-ui/                   # 屏幕状态机、布局、文本、TSX 转换、批评器支撑
│  ├─ heph-net/                  # NetPacket、回滚协议、Relay、房间、MatchPass、net-test
│  ├─ heph-verify/               # Critic、规格运行器、PlayAgent、PlaySense、证据包、影响图、门禁
│  ├─ heph-build/                # 导出预检、烹饪编排、打包、自检调用
│  ├─ heph-runtime/              # 导出游戏运行时外壳（窗口、输入、存档、崩溃）
│  ├─ heph-plugin-host/          # WASM 组件宿主、权限、Provider/GIS 接口
│  ├─ heph-daemon/               # heph serve：本地协议、会话、play 会话管理
│  ├─ heph-agent/                # MCP stdio 网关（核心 30 + 工具包代理）
│  ├─ heph-cli/                  # heph 命令行
│  ├─ heph-wasm/                 # wasm32 目标门面（sim + runtime，供 Web 导出）
│  └─ xtask/                     # 构建自动化（生成产物、schema、for-ai 包、selftest）
├─ apps/
│  ├─ heph-studio/               # Tauri v2 应用（Rust 壳 + 前端）
│  └─ heph-agent-bin/            # heph-agent / heph 可执行入口（薄壳）
├─ packages/
│  ├─ @heph/api/                 # 生成的 d.ts + 手写便捷类型（defineBehaviour/defineSystem）
│  ├─ @heph/gameplay/            # 玩法积木（TS）
│  ├─ @heph/verify/              # .hephspec.ts 的沙箱 API 与类型
│  ├─ @heph/studio-ui/           # Studio 前端组件与设计 token
│  └─ @heph/tsx-compiler/        # （可选）UI TSX 的 JS 转换，供 Studio 预览与编译器一致性测试
├─ plugins/                      # 官方插件（WASM）：heph-procgen、heph-gis、heph-blender-bridge
├─ docs/                         # 本设计文档集（实现期新增 guides/、reference/ 生成物、decisions-log.md）
├─ examples/                     # kart-demo 等示例项目（实现后可运行）
├─ tests/                        # 跨 crate 集成测试、fixture 项目、确定性语料库（replays/）
└─ tools/                        # CI 脚本、农场客户端、基准工具
```

**依赖方向（禁止环）**：`heph-math ← heph-core ← heph-sim ← {worldgen, script, verify, render(只读快照)}`；`heph-schema ← 所有需要类型的 crate`；`heph-workspace` 不依赖 `heph-sim`/`heph-render`；`heph-agent`/`heph-cli` 只依赖 `heph-daemon` 的客户端协议；`heph-runtime` 不依赖 `heph-daemon`/`heph-verify`/`heph-build`。用 `cargo-deny` + 自定义 `xtask deps-check` 在 CI 强制。

---

## 2. 技术选型

| 领域 | 选择 | 理由 / 备注 |
|---|---|---|
| 语言 | Rust（stable，固定工具链；edition 2024） | 性能、内存安全、WASM 同源、单一语言覆盖核心 |
| 数学 | 自研 `heph-math`（`DF32`/`Fix32`/向量/四元数/`dtrig`） | 确定性核心；`#![forbid(unsafe_code)]`；无 FMA |
| ECS | 自研稀疏集/原型混合（确定性顺序、COW 页） | 需要"按 EntityId 稳定迭代 + 快照/回滚"；不直接套用 Bevy ECS（其调度与变更检测假设不同） |
| 序列化 | `serde` + `serde_json`（保留键序的规范写出器自写） | 生态成熟；规范形式由 `heph-format` 控制 |
| 哈希/签名 | `blake3`、`ed25519-dalek` | 内容寻址、证据签名、审计链 |
| 脚本 | `swc_ecma_parser`（TS→JS）+ `rquickjs`（QuickJS-ng） | 编译期类型/lint 静态；运行期轻量隔离 |
| 类型检查 | 外部 `tsc`（检测到即用）+ 内置最小检查器 | 不内嵌 TypeScript 编译器（体积/性能）；`@heph/api` 的 `.d.ts` 生成 |
| 渲染 | `wgpu`（DX12/Vulkan/Metal/WebGPU）+ `naga`（WGSL 校验/转换） | 跨平台与 Web 同 API；校验诊断的行列来自 naga |
| 窗口/输入 | `winit` | 桌面三平台 + 导出运行时 |
| 文本 | `cosmic-text`（或 `fontdue`+`swash` 组合） | UI/世界文本、CJK、字体回退 |
| 音频 | `cpal`（输出）+ `symphonia`/自定义解码（WAV/OGG/FLAC）；DSP 自研 | Null 后端优先完成（验证先于出声） |
| 图像 | `image`（PNG/WebP/JPEG）、`ktx2`/`basis` 编码（`intel_tex_2` 或 `basis-universal` 绑定） | 纹理导入与压缩 |
| WASM 宿主 | `wasmtime`（组件模型 / WASI Preview 2） | 插件沙箱；燃料计量与内存限制成熟 |
| 异步/网络 | `tokio`（daemon 本地协议、Relay、net-test 回环）+ 自研 UDP 可靠层 | 仅 daemon/工具使用；sim 核心单线程确定性 |
| 编辑器 | Tauri v2 + TypeScript（轻量 signals 视图层，不绑重型框架） | 与 daemon 同一本地协议；跨平台系统 WebView |
| 内置地理数据 | 自研 GeoTIFF/GeoJSON/OSM-PBF 子集解析（或 `gdal` 可选） | 插件形式，离线优先 |
| CLI | `clap` | 帮助文本/补全 |
| 测试 | 内置测试框架 + `proptest` + `insta`（快照） | 属性测试对格式/补丁/撤销尤其重要 |
| 许可合规 | `cargo-deny`（允许 Apache-2.0/MIT/BSD-2/3/Zlib/MPL-2.0 有限） | 依赖许可白名单；SBOM（CycloneDX）随发布 |

**`unsafe` 政策**：`heph-math`、`heph-core`、`heph-sim`、`heph-format`、`heph-workspace`、`heph-verify` 禁止 `unsafe`（`#![forbid(unsafe_code)]`）；其他 crate 需要时集中封装并评审。

---

## 3. 测试金字塔

| 层 | 范围 | 数量级（M2 时） | 运行时机 | 目标 |
|---|---|---|---|---|
| L1 单元测试 | 每个 crate 的纯函数与模块 | 3,000+ | 每次提交 | `sim`/`verify`/`format` 行覆盖 ≥ 85% |
| L2 属性测试 | 格式往返、Patch 逆、撤销/重做、UID、规范 JSON、三方合并、`DF32` 运算与软浮点一致性 | 60+ 属性 | 每次提交（缩短版）/ nightly（完整版） | 无失败反例；发现的反例进回归 |
| L3 黄金/fixture | 导入器、材质/着色器编译、refraster 场景、规则触发正反例、错误码触发 | 400+ | 每次提交 | 每条规则码至少 1 正例 1 反例 |
| L4 集成测试 | daemon 协议（MCP 客户端模拟）、CLI 契约、导出流程、插件沙箱、账本/审批 | 150+ | 每次提交 | 错误码全覆盖（[specs/03](../specs/03-error-codes.md)） |
| L5 端到端 | 模板项目 `check + test + playagent + export + verify`（`heph selftest`） | 6 模板 + 4 目标 | PR（smoke）/ 主干（full） | 全绿 |
| L6 确定性 | 标准语料库（20+ 回放/规格：堆叠、角色、载具、船、导航群、脚本 RNG、网络回滚）在各目标/线程数上摘要一致 | 20 语料 × 4 目标 | PR（2 目标）/ 每日/发布（全矩阵） | 0 不一致 |
| L7 性能 | `bench` 场景（物理、渲染、世界构建、加载、导出包体）趋势 | 15 场景 | 每日 + 发布 | 回归 > 10% 告警、> 25% 阻断 |
| L8 对抗/安全 | 提示注入样例、恶意插件、篡改证据、密钥泄露、路径穿越、资源耗尽 | 40+ | 每次提交（快）/ 每周（全） | 全部被拒/标记 |

**缺陷注入测试（mutation-lite）**：对 `heph-verify` 自身定期注入已知错误（错误的条件判断、漏掉的断言、被放宽的阈值），确认验证器能检出；`forbidWeakeningTests` 的检测用专门 fixture。

**规格测试的"自测"**：`heph-verify` 的每个判定分支（passed/failed/error/inconclusive、证据继承/过期/削弱）必须有单元 fixture，防止"验证器本身总是通过"。

---

## 4. CI 与确定性农场

### 4.1 流水线

| 阶段 | 触发 | 内容 |
|---|---|---|
| **PR-fast**（≤ 8 分钟，目标） | 每个 PR | `fmt --check`、`clippy -D warnings`、`deps-check`、L1（受影响 crate）、L2（缩短）、`heph-docs-check`（文档/注册表/计数/链接）、L3 受影响、确定性冒烟（win-x64 + wasm32-headless，3 个语料） |
| **PR-standard** | PR 标注 `full` 或合并队列 | 上述 + L4 全量 + L5 smoke（2 模板 × 2 目标）+ 暴露面检查（工具清单 30/114、错误码 82、规则计数） |
| **Nightly** | 每日 | L2 完整属性、L6 全语料 × 4 目标（win-x64、linux-x64、macos-arm64、wasm32-headless）+ 线程数矩阵（1/4/16）、L7 性能趋势、L8 全量、refraster 黄金图全量、`net.test` 矩阵 |
| **Release** | 标签 | 全矩阵 L5 full（全部模板 × 全部图目标 `--verify full`）、导出包体/冷启动基准、SBOM、签名（证据签名公钥随发布）、EngineBench 报告生成 |

### 4.2 确定性农场（Determinism Farm）

- **目标**：在**不同 OS/CPU 架构/编译器/线程数**上执行同一组输入（规格或回放），比对逐 tick digest。
- **组成**：
  - `tests/determinism/corpus/`：语料清单（`corpus.json`：名称、场景、输入/replay 或规格、期望摘要版本、`simContract`、tick 数）；
  - **farm runner**（`heph determinism run --farm --out results.json`）：在任意机器上运行语料并输出 `DigestManifest {corpusHash, engineBuild, simContract, target, host{os,arch,cpu}, results:[{name, digests: {tick: hex} 或 "sha256-of-stream"}]}`；
  - **aggregator**：收集各 runner 的 manifest，按（corpus, simContract）分组，断言全组 digest 相同；不一致时输出首个分歧 tick 与逐系统摘要定位，并把该语料组标红；
  - **农场机器**：至少 1 台 Windows x64（真机或 VM，非虚拟化浮点差异无影响但 CPU 指令集不同）、1 台 Linux x64、1 台 macOS ARM64、1 个 WASM 运行时（Node/Deno/wasmtime，任意平台）。CI 托管 runner 可承担 Linux/WASM；Windows/macOS 用自托管或 GitHub 托管 runner（硬件信息写入 manifest）。
- **摘要流的紧凑表示**：语料记录每 tick digest 的**哈希链**（`h_t = blake3(h_{t-1} ‖ digest_t)`）作为整体值，分歧时再从回放逐 tick 重算定位。
- **回填**：`digest.stable` 声明里需要跨架构目标的证据由农场回填到 `.heph/evidence/`（`pendingFarm: true → false`），证据记录农场的 manifest 哈希与机器列表。
- **防 flaky**：同一目标重跑 2 次必须一致（否则是环境问题，隔离该 runner）；农场结果按（corpusHash, engineBuild）缓存。
- **发布门禁**：任何公开版本必须附一份全绿的 farm 报告；失败或缺失 → 不发版。

### 4.3 其它 CI 检查

- `heph-docs-check`：注册表 → 生成物一致；工具/错误码/规则计数；文档链接；代码块中的工具名/组件名存在性。
- `exposure-check`：`heph-agent --print-tools --tokens` 快照对比（核心 token 预算 ≤ 2,400 告警、> 2,800 失败）。
- `dep-check`：依赖方向；`cargo-deny`；SBOM 生成。
- 二进制体积预算：`heph-agent` ≤ 25 MB、`heph` ≤ 40 MB（release，剥离调试）；超出告警。

---

## 5. 团队、估算与节奏

### 5.1 角色（最小 3–5 人）

| 角色 | 人数 | 主责 |
|---|---|---|
| 内核工程师（Rust） | 1–2 | `heph-math/core/sim/script`：确定性、物理、载具、回滚 |
| 工具/平台工程师（Rust） | 1 | `heph-workspace/format/schema/verify/daemon/agent/cli`：协议、修订、验证栈、证据、CLI |
| 图形/世界工程师（Rust/wgpu） | 1 | `heph-render/refraster/worldgen/asset`（+ 中期 `heph-build/runtime`） |
| 编辑器/前端工程师（TS + Tauri） | 0.5–1 | `apps/heph-studio`、`@heph/studio-ui`、`@heph/gameplay`、`@heph/api` 体验 |
| 设计/技术写作 | 0.5–1 | 设计文档、指南、配方、for-ai 知识包质量、EngineBench 任务与评分 |
| 美术/技术美术（按阶段引入） | 0.5（M1 起） | 模板与基准的场景/资产/UI 主题；HD 档参考画面 |

### 5.2 阶段估算（人月，含测试与文档；不含缓冲）

| 工作块 | M0（0–3 月） | M1（3–9 月） | M2（9–18 月） | M3（18–30 月） |
|---|---|---|---|---|
| 内核（math/core/sim/物理/载具/导航/回滚） | 5 | 6 | 8 | 6 |
| 工作区/格式/修订/策略/审计 | 4 | 2 | 2 | 1 |
| 脚本（SWC/QuickJS/ctx/确定性 lint） | 2.5 | 2 | 2 | 1 |
| 验证栈（check/spec/PlayAgent/PlaySense/证据/门禁） | 3 | 8 | 9 | 5 |
| Agent 网关/工具包/知识包/explain | 2 | 4 | 4 | 2 |
| 渲染（S 档/HD/refraster） | 0.5 | 10 | 6 | 14 |
| 世界生成（地形/水/植被/城镇/GIS） | 0 | 4 | 8 | 6 |
| 资产管线/库/Provider | 0 | 3 | 6 | 3 |
| 音频/UI/2D/输入/无障碍 | 0 | 5 | 8 | 3 |
| 动画/NPC | 0 | 2 | 6 | 3 |
| 网络（回滚/Relay/WebTransport/测试） | 0 | 1 | 5 | 10 |
| 编辑器 Studio + 前端包 | 0 | 8 | 8 | 5 |
| 构建/导出/运行时 | 0 | 4 | 6 | 5 |
| 插件宿主/官方插件 | 0 | 1 | 3 | 6 |
| 文档/指南/基准/社区 | 1 | 4 | 6 | 6 |
| **合计（人月）** | **~18** | **~64** | **~81** | **~76** |

- 折算：M0 约 6 人月/月（3–5 人 + 缓冲）；M1/M2 约 6–7 人月/月；M3 约 6 人月/月。**这是 5–6 人团队 30 个月的量级**；3 人团队需将 M1–M3 各延长约 50–70%，或按 [delivery/01](01-roadmap-milestones.md) §6 在里程碑处裁剪范围（优先保：M0 全部、M1 的渲染 S 档 + 规格 + PlayAgent、M2 的证据门禁 + 导出 + 载具 + UI/音频；可延后：城镇生成、动画重定向、HD 档、GIS）。
- **估算不确定性**：渲染 S 档与 PlayAgent 的估算最不可靠（±40%）；建议 M1 中期以已完成的 slice 重新估算一次。

### 5.3 节奏与工程实践

- **迭代**：2 周一个迭代；每个迭代至少交付一个可演示的端到端切片（`heph selftest` 新增一条覆盖）。
- **分支**：主干开发 + 短生命周期分支 + 合并队列；发布分支 `release/0.x`。版本：引擎 0.x.y（semver 0.x 语义：minor 可破坏，但 `simContract` 单独版本化并在变更时发公告）；`simContract` 变更必须附跨版本回放迁移说明。
- **ADR**：影响边界/契约/数据的决定写 ADR（`docs/adr/`）；实现期新增 ADR 从 0008 起编号。
- **Issue 模板**：每个功能 issue 必须列"五件套"清单（实现/注册表/文档/fixture/规格）。
- **安全**：`SECURITY.md` 披露渠道；依赖审计每周；`unsafe` 与插件宿主变更需二人评审。

---

## 6. 完成定义（Definition of Done，适用于每个功能）

1. 代码合入 + 单元/属性/集成测试 + 至少一个规格或 fixture 覆盖；
2. 注册表登记（类型/工具/规则/错误码），生成物更新（`heph-docs-check` 通过）；
3. `explain.get` 条目（含示例与常见错误）；
4. 文档：对应设计文档章节已更新；用户指南/配方如适用；
5. 证据链：相关声明类型可由该功能解除（如适用）；
6. 性能：有预算声明并被 `bench`/`profile` 覆盖（如适用）；
7. 确定性：若触及 sim-core，进入确定性语料库并通过农场；
8. 安全：触及沙箱/权限/花费/外部输入，安全测试通过。
