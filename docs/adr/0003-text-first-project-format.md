# ADR-0003 · 文本优先的规范 JSON 项目格式

- **状态**：已接受（设计基准）
- **日期**：2026-12-17
- **相关**：[architecture/12](../architecture/12-data-and-project-format.md)、[architecture/09](../architecture/09-asset-pipeline.md)、[agent/04](../agent/04-context-memory-knowledge.md)、[delivery/03](../delivery/03-benchmarks-and-evaluation.md) B7

## 背景

- 【观察】Talos 的项目是文件目录 + JSON 场景/配方/清单 + TypeScript 脚本；编辑器与 AI 工具都读写同一批文件（文档称"编辑器或磁盘"两条路径）。官方文档的类型/组件/清单/脚本索引由源码生成。
- Agent 写引擎数据最可靠的方式是**文本 diff**：可读、可审、可回滚、可被语言模型精确生成与修改。二进制场景格式会迫使 Agent 走专用工具、增大上下文、阻碍人类审阅与 Git 工作流。
- 但"随便的 JSON"会导致：键序/空白不定（diff 噪声）、数字表示漂移（`0.1` vs `0.100000001`）、大小写/命名不一致、未知字段静默忽略、多份 schema 漂移（代码/文档/TS 类型各一份）。

## 决策

1. **源码树即项目数据**：场景、世界、材质、VFX、动画状态机、音频事件、NPC、序列、规格、策略、记忆全部是 UTF-8 规范 JSON（`*.scene.json` 等，命名规则见 [architecture/12](../architecture/12-data-and-project-format.md) §1）；行为/系统/UI 是 TypeScript/TSX；资产源文件保留原格式（glTF/PNG/WAV…），二进制只存在于内容寻址的 `.heph/` 缓存。
2. **规范形式**：固定键序、两空格缩进、LF、数字最短往返十进制、`-0 → 0`、四元数规范化 `w ≥ 0`、颜色 sRGB 十六进制；写入器保证、读取器宽容（补默认、拒未知）；往返测试字节一致。
3. **单一类型注册表**（`heph-schema`）：组件、清单段、配方、工具、规则码、错误码、脚本 API、声明类型只在一个地方（Rust 定义）登记；由它生成 JSON Schema、TS `.d.ts`、`heph://schema/*` 资源、`heph explain` 文本、for-ai 包、编辑器检查器、文档页。**禁止手写平行定义**；CI 断言计数与生成物一致。
4. **未知字段默认拒绝**（带 pointer 与"是否想写 X"建议）；大小写敏感；破坏性格式变更靠 `formatVersion` + `heph migrate`（生成迁移修订，不原地改）。
5. **UID 稳定且永不复用**：实体 UID `ent_` + 8 位 Crockford Base32（40 bit）；缺省由内容/命令确定性派生；删除进入墓碑；补丁按 UID 路径寻址而非数组下标。
6. **二进制/大数据的边界**：高度图/散布/世界缓存/导航网格/缩略图/导入产物在 `.heph/` 可重建；源数据（地形编辑日志、散布规则、配方）仍是文本。资产对象内容寻址，哈希进修订快照。
7. **开放解析**：格式规范与 JSON Schema 以 Apache-2.0 公开；提供不依赖引擎代码的开放解析器（`@heph/format` 零依赖 JS/TS 实现 + 参考解析器），保证导出包可被第三方读出（B7）。

## 后果

**正面**
- Agent 用 `scene.read`/`scene.patch`/`entity.*` 或直接文本读写都可行；每步 diff 可读、可审、可回退；Git 历史可读（`.heph/` 之外）。
- 一份注册表消灭"文档说有、引擎没有"和"schema 与实现漂移"的整类问题；文档缺陷率随 CI 下降。
- 第三方工具/CI 可校验项目文件而无需引擎二进制（用 JSON Schema）。
- 数据不锁定：场景/清单/脚本/资产清单开放可读（B7）。

**负面 / 代价**
- 文本性能：大场景（数万实体）读写与 diff 比二进制慢 → 运行时用 `.heph/` 缓存（编译/构建产物），源码文本只做真相来源；场景拆分 + `instances`/`scatter` 压缩表示。
- JSON 的代价：无注释（靠 `$comment` 或不写；说明放 `explain`/文档）、数字精度（用十进制字符串往返与定点域规则约束）、文件体积（压缩交给 Git/导出包）。
- 规范化写出器需要自研（保留键序的 serde 扩展），并有往返测试保障。
- 未知字段拒绝会让"旧引擎打开新项目"报错 → 迁移工具与版本检查在前。

## 备选方案

| 方案 | 为何不选 |
|---|---|
| 二进制场景（如 Godot `.tscn`+`.res`、Unity 场景 YAML/二进制混合） | Agent 难读难写；diff 不可审；与"人类与 Agent 共审"冲突 |
| SQLite/嵌入式数据库存项目 | 单文件不可文本 diff；合并困难；不 Git 友好；与多 Agent 三方合并冲突 |
| YAML/TOML | 缩进/类型歧义多（YAML 的隐式类型）或结构表达力弱（TOML 数组嵌套）；JSON 的严格与工具生态更好 |
| 只保留编辑器内部格式 + 导出 | 双格式漂移；Agent 被锁在专用工具里；违背开放与 B7 |

## 备注

- 规范 JSON 的具体键序规则由 `heph-format` 的 `canonical` 模块定义；Schema 文件见 [specs/schemas/](../specs/schemas/)。
- 如果未来需要二进制源格式（如超大高度图），以新 ADR 记录并保持"文本描述 + 内容寻址二进制"的模式。
