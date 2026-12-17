# 架构决策记录（ADR）

> 记录对 Hephaestus Engine 的边界、契约和数据有长期影响的决定。格式：标题 / 状态 / 背景 / 决策 / 后果 / 备选方案 / 相关文档。
> 状态取值：**提议**（Proposed）｜**已接受**（Accepted，设计阶段即"接受为设计基准"）｜**已取代**（Superseded by NNNN）｜**已废弃**（Deprecated）。
> 实现期新增决定从 0008 起编号；修改已接受的决定需新 ADR 并在此表把旧条目标为"已取代"。

| 编号 | 标题 | 状态 | 一句话 |
|---|---|---|---|
| [0001](0001-rust-core-wgpu.md) | Rust 核心 + wgpu，一套代码编译原生与 WASM | 已接受 | 同一内核既要高性能桌面，也要导出 Web 与无头 CI |
| [0002](0002-determinism-contract.md) | 确定性契约：`DF32`/`Fix32`/整数数学域 + 逐 tick 摘要 | 已接受 | 跨架构、可回滚、可验证的模拟必须与硬件浮点解耦 |
| [0003](0003-text-first-project-format.md) | 文本优先的规范 JSON 项目格式 | 已接受 | Git 友好、Agent 可解析、单一注册表生成全部契约 |
| [0004](0004-agent-gateway-and-revisions.md) | Agent 网关与不可变修订：一切皆命令 | 已接受 | 人类与 Agent 同通道，写入可并发、可审计、可撤销 |
| [0005](0005-typescript-quickjs-behaviours.md) | TypeScript 行为脚本运行在 QuickJS-ng，编译期门禁 | 已接受 | 用 Agent 最擅长的语言写玩法，同时保证确定性与隔离 |
| [0006](0006-tauri-editor-same-protocol.md) | Heph Studio = Tauri + TS 前端 + 同协议客户端 | 已接受 | 编辑器不是第二套系统，而是协议的第一个人类客户端 |
| [0007](0007-evidence-gated-changes.md) | 证据门禁的变更：Claim → Evidence → Gate | 已接受 | "完成"必须由可验证的证据解除声明，而不是自报 |
| [0008](0008-xr-spatial-and-threejs-bridge.md) | 统一 2D/3D/VR/AR/MR 空间输入边界与 Three.js 网页桥接 | 已接受 | XR 输入量化进入确定性模拟；Three.js 作为网页一等 cosmetic 渲染客户端与 WebXR 承载层 |
| [0009](0009-heph-forge-and-aaa-tier.md) | 三层渲染演进（Tier 0/1/2，含 3A HD 档）与 AI 原生资产锻造子系统 Heph Forge | 已接受 | 愿景升级为“上至 3A、下至 2D/Web/XR”；3A 的瓶颈在资产供给，故以纯 Rust、确定性、配方驱动的 `heph-forge` 供给游戏就绪资产，Blender 经 glTF/OpenUSD 桥接 |
