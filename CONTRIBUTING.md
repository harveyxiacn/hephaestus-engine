# 参与贡献 · Hephaestus Engine

欢迎参与 **Hephaestus Engine**（面向 AI Agent 的确定性 2D / 3D / VR / AR / MR 与 Three.js 开源游戏引擎及程序化资产锻造生态）的共建！

## 开源许可

本项目采用 Rust 生态通用的 **MIT OR Apache-2.0** 双重开源许可。向本仓库提交的任何代码、文档或示例均视为同意在此双许可下发布。

## 开发环境要求

- Rust stable（edition 2024，`cargo` / `rustfmt` / `clippy`；可选 `wasm32-unknown-unknown` target）
- Node.js ≥ 20 与 npm

## 提交前必跑门禁

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p heph-cli -- selftest
npm run typecheck
npm test
npm run build
```

## 架构红线

1. `sim-core`（`heph-math`、`heph-core`、`heph-sim`、`heph-spatial`）严禁引入非确定性 I/O、系统时钟、硬件 FMA 依赖，且全工作区默认 `#![forbid(unsafe_code)]`。
2. 渲染（`wgpu` / Three.js / WebXR 透视）属于 `cosmetic` 域，不得反向污染模拟状态哈希。
3. 重大架构或协议变更请附带对应 `docs/adr/` 记录与单元测试。
