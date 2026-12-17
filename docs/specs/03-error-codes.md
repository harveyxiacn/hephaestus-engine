# 规范 03 · 错误码、规则码与诊断

> 两套标识并存、互相引用：
> - **错误码 `HEPH-<CAT>-<NAME>`**：工具调用 / API / CLI 的失败对象里的 `error.code`（大写连字符）。类别 `<CAT>` 固定七种：`CONTRACT`（数据契约与参数）、`BUILD`（编译/类型/着色器/导出）、`PLAY`（运行期/会话/回放）、`POLICY`（权限/策略/花费/许可/门禁）、`CONFLICT`（并发/修订/租约）、`IO`（文件/进程/连接）、`INTERNAL`（引擎缺陷）。
> - **规则码 `domain-kebab-case`**：可诊断的规则/问题（校验、Critic、lint、世界约束、导出检查、许可、网络…）的 `rule` / `diagnostics[].code`（小写）；每条规则在注册表登记并自动生成 `heph://docs/rules/<rule>`。
> 对照 Talos 0.8.3：文档索引 392 条规则码（`for-ai` 包 373 条）、运行时错误码 525 条（见 [appendix-d](../research/appendix/appendix-d-rule-and-runtime-codes.md)）。Hephaestus 首版核心规则码约 120 条、错误码 82 条（见下），随实现扩充并由注册表计数断言。

---

## 1. 错误对象（所有接口统一）

```json
{
  "ok": false,
  "error": {
    "code": "HEPH-CONTRACT-UNKNOWN-COMPONENT",
    "rule": "schema.unknown-component",
    "category": "contract",
    "message": "未知组件 'vehcle'",
    "pointer": "scenes/main.scene.json#/entities/ent_7k3m9q2a/components/vehcle",
    "hint": "是否想写 'vehicle'？",
    "fix": { "kind": "rename", "from": "vehcle", "to": "vehicle" },
    "docs": ["heph://docs/errors/HEPH-CONTRACT-UNKNOWN-COMPONENT", "heph://docs/rules/schema.unknown-component"],
    "retryable": false
  }
}
```

- `code` 必有；`rule` 可选（当错误由某条规则判定时）；`category` 由 `code` 前缀决定（小写）。`pointer` 是项目相对路径/JSON Pointer 或 `entity:<uid>`；`fix` 是可选的结构化修复建议（`rename`、`add_field`、`use_tool`、`enable_pack`…）；`docs` 是 `heph://` 主题列表；`retryable: true` 时附 `retryAfterMs`。
- **诊断**（非致命）同构：`{severity: "error"|"warning"|"info", code, rule, message, pointer, hint, fix?, docs}`；`diagnostics[].code` 使用规则码（小写）。
- HTTP 映射：`contract`→422（缺少/未知参数 400）、`build`→422、`play`→409/422、`policy`→403（未认证 401、花费 402 可选→统一 403 + code）、`conflict`→409、`io`→404（未找到）/423（锁定）/503（daemon 不可用，可重试）、`internal`→500。
- CLI 退出码映射见 [specs/02-cli.md](02-cli.md) §4。

---

## 2. 错误码表（82 条核心）

### 2.1 CONTRACT（20）

| code | 含义 | 可重试 |
|---|---|---|
| `HEPH-CONTRACT-SCHEMA-INVALID` | 通用 schema 校验失败（`pointer` 指出字段） | 否 |
| `HEPH-CONTRACT-UNKNOWN-FIELD` | 出现未知字段（附"是否想写 X"） | 否 |
| `HEPH-CONTRACT-MISSING-FIELD` | 缺少必填字段 | 否 |
| `HEPH-CONTRACT-TYPE-MISMATCH` | 类型不符（如枚举大小写错误、数字/字符串） | 否 |
| `HEPH-CONTRACT-RANGE` | 数值/长度超出范围 | 否 |
| `HEPH-CONTRACT-UNKNOWN-COMPONENT` | 组件未注册 | 否 |
| `HEPH-CONTRACT-UNKNOWN-ACTION` | 输入动作未在 `input/actions.json` 注册 | 否 |
| `HEPH-CONTRACT-UNKNOWN-COMMAND` | 控制台/工具子命令未知 | 否 |
| `HEPH-CONTRACT-UNKNOWN-TOPIC` | `explain.get`/资源 topic 不存在（附 `suggestions`） | 否 |
| `HEPH-CONTRACT-UNKNOWN-TOOL` | 工具名不存在或未启用 | 否 |
| `HEPH-CONTRACT-PACK-UNKNOWN` | `tools.enable` 的包名未知 | 否 |
| `HEPH-CONTRACT-BAD-UID` | UID 不符合 `ent_[0-9a-hjkmnp-tv-z]{8}` 或非法 | 否 |
| `HEPH-CONTRACT-DUPLICATE-UID` | UID 已存在 | 否 |
| `HEPH-CONTRACT-UID-TOMBSTONED` | UID 已被删除且不可复用 | 否 |
| `HEPH-CONTRACT-MISSING-REF` | 引用的资产/材质/脚本/实体/预制体不存在 | 否 |
| `HEPH-CONTRACT-CYCLE` | 父子关系或依赖成环 | 否 |
| `HEPH-CONTRACT-OPID-REUSE` | `clientOpId` 被不同请求复用 | 否 |
| `HEPH-CONTRACT-PATCH-FAILED` | JSON Patch 路径不存在/操作非法 | 否 |
| `HEPH-CONTRACT-INVALID-POINTER` | pointer/UID 路径语法错误 | 否 |
| `HEPH-CONTRACT-BAD-SELECTOR` | 选择器/表达式语法错误 | 否 |

### 2.2 BUILD（18）

| code | 含义 | 可重试 |
|---|---|---|
| `HEPH-BUILD-SYNTAX` | TS/TSX/WGSL 语法错误（附 file:line:col） | 否 |
| `HEPH-BUILD-TYPECHECK` | TypeScript 类型检查失败 | 否 |
| `HEPH-BUILD-DETERMINISM` | 确定性 lint 失败（非确定全局/浮点进入模拟状态/模块级可变状态） | 否 |
| `HEPH-BUILD-FORBIDDEN-API` | 使用被禁止的 API（`eval`、`new Function`、`fetch`、`Date.now`…） | 否 |
| `HEPH-BUILD-SCRIPT-OWNERSHIP` | 脚本写入非自己拥有的实体字段（`full` 档） | 否 |
| `HEPH-BUILD-SHADER-COMPILE` | 着色器编译错误（文件:行:列） | 否 |
| `HEPH-BUILD-SHADER-UNSUPPORTED` | 着色器使用受限前端不支持的特性 | 否 |
| `HEPH-BUILD-MATERIAL-COMPILE` | 材质引用的着色器/参数无效 | 否 |
| `HEPH-BUILD-WORLD-STALE` | 世界缓存过期（配方/地形已改未重建） | 是（重建后） |
| `HEPH-BUILD-NAV-UNBAKED` | 目标需要已烘焙导航网格 | 是 |
| `HEPH-BUILD-BUDGET-EXCEEDED` | 资源预算超限（包体/纹理内存/三角形） | 否 |
| `HEPH-BUILD-EXPORT-PRECHECK` | 导出前检查有阻断项（通用） | 否 |
| `HEPH-BUILD-EXPORT-FILENAME` | 文件名不合法（保留名/非法字符/超长） | 否 |
| `HEPH-BUILD-EXPORT-CASE-COLLISION` | 跨平台大小写/Unicode 规范化冲突 | 否 |
| `HEPH-BUILD-EXPORT-MISSING-REF` | 导出闭包内缺失引用 | 否 |
| `HEPH-BUILD-EXPORT-UNSUPPORTED` | 目标平台不支持某特性/插件 | 否 |
| `HEPH-BUILD-EXPORT-SECRET` | 导出内容命中密钥/敏感模式 | 否 |
| `HEPH-BUILD-EXPORT-SMOKE-FAILED` | 导出物自检失败（含 digest 不一致） | 否 |

### 2.3 PLAY（14）

| code | 含义 | 可重试 |
|---|---|---|
| `HEPH-PLAY-NO-SESSION` | 当前没有 play 会话 | 否（先 `play.start`） |
| `HEPH-PLAY-UNKNOWN-SESSION` | `playId` 不存在/已结束 | 否 |
| `HEPH-PLAY-SCENE-MISSING` | 场景不存在或未指定起始场景 | 否 |
| `HEPH-PLAY-LOAD-FAILED` | 世界加载失败（汇总诊断在 `details`） | 否 |
| `HEPH-PLAY-EXPR` | `play.query`/`waitUntil` 表达式求值错误 | 否 |
| `HEPH-PLAY-ENTITY-NOT-FOUND` | 会话世界中无此实体 | 否 |
| `HEPH-PLAY-SCRIPT-ERROR` | 脚本运行时异常（附映射到 `.ts` 的栈） | 否 |
| `HEPH-PLAY-SCRIPT-BUDGET` | 脚本超出指令/内存预算被中止 | 否 |
| `HEPH-PLAY-TICK-LIMIT` | 超过 `maxTicks`/步进上限 | 否 |
| `HEPH-PLAY-SNAPSHOT-NOT-FOUND` | 快照不存在或已过期 | 否 |
| `HEPH-PLAY-CAPTURE-FAILED` | 渲染捕获失败（无后端/尺寸超限） | 否 |
| `HEPH-PLAY-REPLAY-FORMAT` | 回放/录制/输入日志格式或版本不兼容 | 否 |
| `HEPH-PLAY-DESYNC` | 重放/对比发现摘要不一致（附首个分歧 tick） | 否 |
| `HEPH-PLAY-CONTRACT-MISMATCH` | 回放或网络的 `simContract` 与当前引擎不一致 | 否 |

### 2.4 POLICY（15）

| code | 含义 | 可重试 |
|---|---|---|
| `HEPH-POLICY-DENIED` | 角色/策略不允许此调用 | 否 |
| `HEPH-POLICY-UNAUTHENTICATED` | 缺少/错误令牌（Query API/daemon） | 否 |
| `HEPH-POLICY-ROLE` | 角色不足（需 `maintainer`/`admin`） | 否 |
| `HEPH-POLICY-READONLY` | 该主体为只读（`observer`/`playtester` 写操作） | 否 |
| `HEPH-POLICY-SPEND-LIMIT` | 超过单次/单日/项目累计上限或 Provider 未允许 | 否 |
| `HEPH-POLICY-SPEND-APPROVAL` | 需要审批令牌（超阈值） | 是（人类批准后） |
| `HEPH-POLICY-APPROVAL-INVALID` | 审批令牌过期/已用/范围或请求哈希不符 | 否 |
| `HEPH-POLICY-SANDBOX` | 脚本/插件沙箱限制（路径、域、未授予权限） | 否 |
| `HEPH-POLICY-PLUGIN-PERMISSION` | 插件缺少所请求的权限授予 | 否 |
| `HEPH-POLICY-LICENSE` | 许可门禁阻断（缺来源/受限/不可再分发/缺署名） | 否 |
| `HEPH-POLICY-AI-REVIEW` | AI 生成资产未审核，策略禁止发布 | 是（审核后） |
| `HEPH-POLICY-CLAIMS-REQUIRED` | 完成/发布所需的声明未解除（附缺失列表） | 是（验证后） |
| `HEPH-POLICY-TEST-WEAKENED` | 检测到测试被削弱/放宽，需人工审批 | 是（审批后） |
| `HEPH-POLICY-RELEASE-BLOCKED` | 发布门禁未通过（汇总） | 否 |
| `HEPH-POLICY-BUDGET-CONTEXT` | 单次响应超过 `context.budgetTokens` 且无法截断 | 否 |

### 2.5 CONFLICT（5）

| code | rule | 含义 |
|---|---|---|
| `HEPH-CONFLICT-LEASE-HELD` | `conflict.lease-held` | 写入范围被其他会话租约持有 |
| `HEPH-CONFLICT-STALE` | `conflict.stale` | `ifRevision`/`ifHash` 落后且无法自动合并 |
| `HEPH-CONFLICT-VALUE` | `conflict.value` | 条件写入（`expect`/`test`）不满足 |
| `HEPH-CONFLICT-AMBIGUOUS` | `conflict.ambiguous` | 三方合并同字段两侧都改 |
| `HEPH-CONFLICT-CURSOR-STALE` | `conflict.cursor-stale` | 分页游标对应的修订已变化 |

### 2.6 IO（6）

| code | 含义 | 可重试 |
|---|---|---|
| `HEPH-IO-NOT-FOUND` | 项目/文件/修订/目录不存在 | 否 |
| `HEPH-IO-PERMISSION` | 文件系统权限不足 | 否 |
| `HEPH-IO-LOCKED` | 工作区/文件被其他进程或租约锁定 | 是 |
| `HEPH-IO-DISK-FULL` | 磁盘空间不足 | 否 |
| `HEPH-IO-DAEMON-DOWN` | daemon 未运行或连接中断 | 是 |
| `HEPH-IO-PROTOCOL` | 客户端与 daemon/引擎版本协议不兼容（附双方版本） | 否 |

### 2.7 INTERNAL（4）

| code | 含义 | 可重试 |
|---|---|---|
| `HEPH-INTERNAL-PANIC` | 引擎内部 panic（附 `incidentId`、崩溃报告路径） | 否 |
| `HEPH-INTERNAL-INVARIANT` | 内部不变量被破坏（缺陷） | 否 |
| `HEPH-INTERNAL-NOT-IMPLEMENTED` | 已声明但未实现的能力（附跟踪项） | 否 |
| `HEPH-INTERNAL-RESOURCE` | 线程/内存/句柄耗尽（附当前上限） | 是（释放后） |

> 另：可重试的暂时性错误（`HEPH-IO-LOCKED`、`HEPH-IO-DAEMON-DOWN`、`HEPH-BUILD-WORLD-STALE`、`HEPH-POLICY-SPEND-APPROVAL`、`HEPH-POLICY-CLAIMS-REQUIRED`、`HEPH-POLICY-TEST-WEAKENED`、`HEPH-POLICY-AI-REVIEW`、`HEPH-INTERNAL-RESOURCE`）带 `retryable: true` 与 `retryAfterMs`（如适用）。

---

## 3. 规则码命名与核心规则表

**命名**：`<域>-<对象/问题>[-<限定>]`，全小写 kebab；域前缀固定：

| 域前缀 | 来源 | 示例 |
|---|---|---|
| `schema.*`（规则）/`schema-*`（诊断） | L0 契约 | `schema.unknown-component`、`schema-unknown-field`、`schema-missing-ref`、`schema-duplicate-uid`、`schema-range`、`schema-bad-enum` |
| `script-*` | L1 脚本 | `script-forbidden-api`、`script-float-in-sim`、`script-module-state`、`script-type-error`、`script-unused-param` |
| `critic-*` | L2 Critic 静态 | `critic-no-camera`、`critic-no-light`、`critic-no-spawn`、`critic-spawn-in-collider`、`critic-spawn-floating`、`critic-goal-unreachable`、`critic-interact-out-of-reach`、`critic-trigger-no-mask`、`critic-behaviour-unattached`、`critic-vehicle-no-wheels`、`critic-companion-missing`、`critic-no-fail-state`、`critic-no-reset`、`critic-empty-scene` |
| `ui-*` | L3 UI 批评器 | `ui-contrast-low`、`ui-missing-label`、`ui-focus-trap`、`ui-overflow`、`ui-overlap`、`ui-touch-target-small`、`ui-safe-area`、`ui-missing-locale-key`、`ui-hardcoded-text`、`ui-hardcoded-color`、`ui-unknown-property`、`ui-photosensitivity` |
| `anim-*` | 动画 | `anim-state-unreachable`、`anim-no-exit`、`anim-missing-clip`、`anim-foot-slide`、`anim-unused-param` |
| `nav-*` | 导航 | `nav-coverage-low`、`nav-link-dangling`、`nav-corridor-too-narrow` |
| `physics-*` | 物理/载具 | `physics-stack-unstable`、`physics-no-collider`、`physics-invalid-mass`、`physics-wheel-no-ground` |
| `road-*` / `water-*` / `parcel-*` / `world-*` | 世界 | `road-grade-exceeded`、`road-terrain-clip`、`water-basin-sealed`、`parcel-no-frontage`、`world-stale`、`settlement-building-overlap` |
| `visual-*` | 外观 | `visual-ground-mismatch`、`visual-exposure-clipped`、`visual-camera-blocked`、`visual-look-not-compared` |
| `perf-*` | 性能 | `perf-budget-exceeded`、`perf-pass-regression`、`perf-tick-over-budget` |
| `budget-*` | 预算 | `budget-frame-exceeded`、`budget-triangles-exceeded`、`budget-texture-memory` |
| `audio-*` | 音频 | `audio-silent-gap`、`audio-clipping`、`audio-missing-caption`、`audio-missing-ui-sound`、`audio-event-undefined` |
| `export-*` | 导出 | `export-filename-illegal`、`export-case-collision`、`export-unicode-collision`、`export-missing-ref`、`export-unsupported-feature`、`export-budget-exceeded`、`export-no-start-scene`、`export-secret-leak`、`export-script-error`、`export-nondet-plugin` |
| `license-*` | 许可/来源 | `license-missing`、`license-restricted`、`license-non-redistributable`、`license-missing-attribution`、`ai-review-required`、`provenance-chain-broken` |
| `asset-*` | 资产 | `asset-poly-budget-exceeded`、`asset-non-manifold`、`asset-no-normals`、`asset-bones-exceeded`、`asset-degenerate-uv`、`asset-scale-outlier`、`asset-texel-density-low`、`asset-weights-exceeded` |
| `net-*` | 网络 | `net-contract-mismatch`、`net-tickrate-mismatch`、`net-nondet-plugin`、`net-desync`、`net-rollback-window-exceeded` |
| `claim-*` | 声明/证据 | `claim-refuted`、`claim-stale`、`claim-weakened`、`claim-evidence-unsigned`、`claim-scope-mismatch` |
| `lease-*` | 租约 | `lease-held`、`lease-expired`、`lease-override-used` |
| `test-*` | 规格 | `test-step-timeout`、`test-assert-failed`、`test-expr-error`、`test-baseline-missing`、`test-visual-diff` |
| `playagent-*` | 自动试玩 | `playagent-goal-not-reached`、`playagent-stuck`、`playagent-softlock`、`playagent-console-error`、`playagent-goal-unparsed` |
| `measure-*` | 测量 | `measure-out-of-tolerance`、`measure-insufficient-samples`、`measure-hardware-tier` |
| `digest-*` | 确定性 | `digest-mismatch`、`digest-across-target`、`digest-farm-pending` |

- 规则码的**严重度默认值**（`error`/`warning`/`info`）由注册表给定，项目可在 `heph.policy.json` 的 `rules` 段逐条覆写（例如把 `ui-hardcoded-text` 从 warning 提升为 error）；策略只能升级不能把 `error` 降级为 `info`（除非 `admin`）。
- 新增规则码 = 注册表一条目 + `explain` 文档 + 正反 fixture（[agent/04](../agent/04-context-memory-knowledge.md) §1.2）。
- 运行期脚本/引擎错误在控制台与证据里同时带 `HEPH-PLAY-*` 错误码与（若适用）规则码；`play.query {query:"console"}` 的 error 条目即含二者。

---

## 4. 计数与验收

- 本文档错误码表由注册表生成核对：`heph docs check` 断言表内数量与注册表一致（当前：CONTRACT 20、BUILD 18、PLAY 14、POLICY 15、CONFLICT 5、IO 6、INTERNAL 4，合计 **82**）。
- 每个错误码至少一个触发它的测试（CLI 或 daemon 集成测试），断言 `code`、`category`、HTTP 状态或退出码。
- 文档中引用的每个 `HEPH-*` 与规则码都能在注册表中找到。
