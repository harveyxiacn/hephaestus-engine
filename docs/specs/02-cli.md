# 规范 02 · 命令行（`heph` 与 `heph-agent`）

> 两个可执行文件：**`heph`**（面向人类与脚本：项目、校验、运行、回放、构建、世界、基准、管理）与 **`heph-agent`**（MCP stdio 网关，见 [agent/01](../agent/01-agent-protocol.md) §1）。
> 所有命令支持 `--json`（机器可读输出，含 `{ok, …}` 或错误对象）、`--quiet`、`--verbose`、`--no-color`、`--project <dir>`（默认当前目录向上查找 `heph.project.json`）。退出码统一见 §4。
> 对照：Talos 0.8.3 文档索引有 51 条 CLI 条目（见 [appendix-b](../research/appendix/appendix-b-query-api-cli.md)）。

---

## 1. `heph-agent`

```
heph-agent [--project <dir>] [--transport stdio] [--print-tools [--pack <name>] [--tokens]] [--allow <role>] [--version]
```

| 选项 | 说明 |
|---|---|
| `--project <dir>` | 启动时绑定工作区（否则客户端需先调 `project.open`） |
| `--transport stdio` | 默认且唯一支持的传输（MCP over stdio） |
| `--print-tools [--pack <name>] [--tokens]` | 打印将暴露的工具 JSON Schema（默认核心 30；`--pack` 指定包或 `all`）及估算 token；不连接 daemon，用于调试与文档生成 |
| `--allow <role>` | 覆盖本进程的默认角色上限（不能超过 `heph.policy.json` 中为该主体配置的角色；供 CLI 启动的临时会话用） |

- `heph-agent` 启动时：定位/拉起 daemon（`heph serve --idle-exit 0`），连接后把 MCP `tools/list`、`tools/call`、`resources/list`、`resources/read`、`resources/subscribe` 代理到 daemon 本地协议（WebSocket over 127.0.0.1，令牌来自 `.heph/daemon.json`）。
- 日志只写 stderr；stdout 仅 JSON-RPC 帧。
- 退出码：0 正常；1 配置/连接错误；2 用法错误。

---

## 2. `heph` 命令面

### 2.1 项目与守护进程

| 命令 | 说明 |
|---|---|
| `heph new <dir> [--template empty\|platformer_2d\|kart\|fps\|third_person\|topdown\|ui_app\|multiplayer_kart] [--name "…"] [--id com.example.x] [--seed N]` | 创建项目（同 `project.create`） |
| `heph status [--verbose]` | 同 `project.status`（修订、声明、租约、play 会话、session 统计） |
| `heph serve [--port 47610] [--studio] [--idle-exit <sec>] [--headless]` | 启动 daemon（单实例/工作区）；`--studio` 允许 `editor.*` 工具；`--idle-exit` 无客户端 N 秒后退出（`heph-agent` 自动使用时为 0=不退出，由网关退出时关闭） |
| `heph studio [--project <dir>]` | 启动 Heph Studio（等价于运行 `heph-studio` 并在无 daemon 时拉起） |
| `heph mcp [--project <dir>]` | `heph-agent` 的别名（便于 `heph mcp` 配置 MCP 客户端） |
| `heph doctor [--json]` | 环境自检：GPU/后端、Vulkan/Metal、`tsc` 是否存在、可用的目标工具链、WASM 目标、磁盘、权限、daemon 健康 |
| `heph version` / `heph completion <shell>` | 版本（含 `simContract`、引擎构建号）/ 补全脚本 |

### 2.2 校验与测试

| 命令 | 说明 |
|---|---|
| `heph check [--profile fast\|standard\|full\|world\|export] [--rev <n>] [--path <p>]… [--json]` | 运行静态验证（同 `check.run`）；有 error 级问题 → 退出码 3 |
| `heph test [spec…] [--all] [--tag <t>] [--seed N] [--render auto\|refraster\|gpu] [--update-baselines] [--playagent <goal>] [--timeout <s>] [--rev <n>] [--json]` | 运行规格（默认运行影响图选出的集合；`--all` 全部）；失败 → 退出码 10；`--update-baselines` 需人类角色（非 Agent 会话） |
| `heph explain <topic> [--summary] [--json]` | 同 `explain.get`（离线时读本地知识包） |
| `heph search <query> [--kind <k>]` | 同 `explain.search` |
| `heph schema <kind> [name] [--json]` | 打印注册表生成的 schema：`component`, `type`, `tool`, `rule`, `error`, `claim`, `ui`, `script` |
| `heph docs [--for-ai] [--llms] [--all] [--out <dir>]` | 生成知识产物：`--for-ai` 打印 `heph-for-ai.md` 到 stdout；`--llms` 生成 `llms.txt`；`--all` 写到 `--out` |

### 2.3 运行、回放与冻结

| 命令 | 说明 |
|---|---|
| `heph play [scene] [--simulate] [--headless] [--seed N] [--ticks N] [--render auto\|gpu\|refraster] [--audio null\|device] [--replay <file>] [--stop-at <tick>]` | 启动一个前台 play 会话（人类可玩；`--headless`/`--simulate` 无窗口）；`--replay` 回放录制 |
| `heph replay verify <file.hreplay> [--against <other>] [--ticks N] [--json]` | 重放并校验摘要；或对比两份录制（同 `replay.verify`）；不一致 → 退出码 3 |
| `heph replay inspect <file.hreplay> [--json]` | 展示录制头：场景、修订、simContract、seed、输入源、tick 数、记录摘要 |
| `heph freeze <file.hreplay> [--from <tick>] [--to <tick>] [--out <spec.hephspec.json>] [--name "…"]` | 把失败录制（区间）冻结为规格草稿（同 `replay.freeze` 的离线形式） |
| `heph desync <a.inputs.jsonl> <b.inputs.jsonl> [--out min.hreplay]` | 离线最小化分歧输入（同 `play.desync`） |
| `heph feel <report.json> [--baseline <b>] [--json]` | 汇总/对比手感报告（批量模式；交互式用 `feel.report` 工具） |

### 2.4 世界

| 命令 | 说明 |
|---|---|
| `heph world build [--recipe <name>] [--force] [--json]` | 全量/增量构建世界缓存（`.heph/world/<hash>/`）；输出各异构图层耗时与哈希 |
| `heph world diff <recipeA> <recipeB> [--json]` | 两份配方/两个修订的世界统计差异（可行走面积、散布数量、聚落建筑数、道路长度……） |
| `heph world trace <entityUid\|x,z> [--json]` | 生成物溯源：图层、算子、参数哈希、seed、数据来源 |
| `heph world recipe list` / `heph world recipe show <name>` | 内置/项目配方列表与详情 |
| `heph world sample <file> --at x,z[,x,z…] [--json]` | 地形/道路采样（`terrain.sample`/`road.sample` 的离线形式） |
| `heph nav-bake [--scene <id>] [--agent-radius 0.4] [--json]` | 离线烘焙导航网格到 `.navbake`（Web 导出必需） |
| `heph geodata list` / `heph geodata fetch <pack-id> [--dir <d>]` | 列出/获取离线地理数据包（需策略允许网络；也可手工放入数据目录） |

### 2.5 构建与导出

| 命令 | 说明 |
|---|---|
| `heph export info [--target <t>] [--json]` | 目标矩阵、工具链检测、包体估计、不支持特性 |
| `heph export run --target windows-x64\|web\|linux-x64\|headless\|macos-arm64 [--out <dir>] [--profile debug\|release] [--verify smoke\|full\|off] [--release] [--rev <n>] [--no-verify] [--json]` | 导出（同 `export.run`）；`--release` 需发布门禁通过；`--no-verify` 仅 debug 允许 |
| `heph export compose <manifest.json> [--out <dir>]` | 组合/分包构建（P3） |
| `heph build [--target <t>] [--profile debug\|release] [--out <dir>]` | `export run` 的简写（默认宿主平台） |
| `heph crash symbolize <file.hepcrash> [--build <dir>]` | 符号化崩溃转储 |

### 2.6 性能与基准

| 命令 | 说明 |
|---|---|
| `heph profile capture [--scene <id>] [--camera <spec>] [--frames 120] [--out <file>]` / `heph profile blame <capture>` / `heph profile diff <a> <b> [--json]` | 性能捕获、归因、对比（`profile.*` 工具的命令行对应物，适合 CI） |
| `heph bench list` / `heph bench run [name…] [--baseline] [--diff <baseline>] [--json]` | 运行基准场景（同 `bench.run`）；结果写入 `bench-results/` |
| `heph determinism run [--spec <path>] [--targets all] [--out <dir>]` | 本地可用的确定性矩阵（原生 + WASM-headless 双目标重放同输入比对摘要）；供 CI/本地复现 |

### 2.7 协作、历史与管理

| 命令 | 说明 |
|---|---|
| `heph changes [--since <n>] [--actor <a>] [--path <p>] [--limit 20] [--json]` | 修订日志（同 `changes.log`） |
| `heph show <seq> [--ops] [--diff]` | 查看某修订 |
| `heph revert <seq> [--path <p>]… [--reason "…"] [--dry-run]` | 回退（同 `revert`，产生新修订） |
| `heph approve <requestId> [--note "…"]` / `heph approvals list` | 人类审批：列出待批请求（手动审批声明、花费、放宽测试、基线更新），签发一次性令牌 |
| `heph lease list` / `heph lease acquire <scope>… [--ttl 300] [--note "…"]` / `heph lease release [scope…]` | 租约管理（人类会话主体 `human:<os-user>`） |
| `heph tools [list]` / `heph tools enable <pack>…` | 查看/设置工作区默认启用的工具包（写入用户偏好，不写项目） |
| `heph spend report [--since 7d] [--json]` | 花费账本汇总 |
| `heph audit verify` / `heph audit tail [-n 50]` / `heph audit export [--redacted] --out <file>` | 审计链校验/查看/导出 |
| `heph secrets set <name> [--stdin]` / `heph secrets list` / `heph secrets rm <name>` | 管理 OS keychain 中的凭据引用 |
| `heph plugin list` / `heph plugin info <id>` / `heph plugin install <file-or-id> [--allow-unsigned]` / `heph plugin enable\|disable <id>` / `heph plugin grant <id> <perm>…` / `heph plugin revoke <id> <perm>…` | 插件管理（`plugin` 工具的命令行对应；`install/enable/grant` 需 `maintainer`+ 人类） |
| `heph settings get [key]` / `heph settings set <key> <value>` | 项目/用户设置（`settings.get/set`） |
| `heph assets import <file>… [--place]` / `heph assets rebuild` / `heph assets verify` / `heph assets gc [--dry-run]` | 资产维护（重建 `.heph/assets`、校验 provenance 链、垃圾回收未被引用的对象） |
| `heph library search <query>` / `heph library import <entry>` | 本地资产库（`library.search/import`） |
| `heph migrate [--dry-run] [--to <formatVersion>]` | 项目格式迁移（生成 `migrate` 修订） |
| `heph net relay [--port 47700]` / `heph net host <scene> [--players 4] [--port …]` / `heph net join <addr\|room-code>` / `heph net test [--matrix default] [--json]` / `heph net bot` | 网络：本地 Relay、主持、加入、回环测试矩阵、bot 客户端（`net.*` 工具的命令行对应） |
| `heph selftest [--quick]` | 引擎安装自检：运行内置冒烟规格（refraster 像素基线 + 确定性摘要 + 一局 net.test），验证安装完整 |

---

## 3. 常用工作流（CLI）

```bash
heph new my-kart --template kart && cd my-kart
heph check --profile standard          # 静态验证
heph test --all                         # 跑全部规格（含 PlayAgent 冒烟）
heph play --simulate --ticks 600 --json # 无头快进 600 tick 并打印摘要
heph export run --target web --out dist/web --verify smoke
heph export run --target windows-x64 --release --out dist/win   # 需门禁 + 审批
heph replay verify .heph/replays/lap.hreplay
heph freeze .heph/replays/lap.hreplay --from 120 --out tests/lap_140.hephspec.json
heph bench run kart_circuit --diff baseline.json
```

---

## 4. 退出码（`heph`）

| 码 | 含义 |
|---|---|
| 0 | 成功 |
| 1 | 一般错误（未分类） |
| 2 | 用法/参数错误 |
| 3 | 验证未通过（`check`/`replay verify`/`export` 门禁失败） |
| 4 | 冲突（修订过期、租约被占、值不匹配） |
| 5 | 权限/策略/沙箱拒绝（含花费超限、未审批） |
| 6 | 未找到（项目、文件、实体、修订） |
| 7 | 超时 |
| 8 | 内部错误（附 `incidentId`） |
| 10 | 测试失败（`test`/`bench` 回归/`net test` 有 desync） |
| 11 | 部分成功（`--keep-going` 下仍有失败项） |

- `--json` 输出时，错误对象结构与 MCP 相同（[agent/01](../agent/01-agent-protocol.md) §8）；退出码与 `error.code` 的类别一致（`contract/build → 3/4`，`policy → 5`，`io → 6`，`conflict → 4`，`play → 10`）。
- 破坏性命令（`revert` 非 `--dry-run`、`assets gc` 不带 `--dry-run`、`plugin install`、`secrets rm`）在交互终端要求确认（`--yes` 跳过；非交互终端无 `--yes` 则拒绝）。
- 所有命令在人类终端输出彩色摘要 + 下一步提示；在 CI 中建议 `--json` 或 `--no-color`。

---

## 5. 验收

- 每条命令有 `--help` 文本（由 clap 定义生成，与本文档同步由 CI 检查命令名一致）。
- 脚本化集成测试：`heph selftest --quick` 在干净容器（无 GPU、无网络）通过。
- 退出码：对每个命令构造至少一个失败用例并断言退出码与 `--json` 错误类别。
- `--project` 发现规则：从当前目录向上查找 `heph.project.json`，找不到则退出码 6 并提示 `heph new`。
