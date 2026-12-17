# 架构 11 · 构建、导出与平台

> 所属：`heph-build`（打包、烹饪编排、导出校验）、`heph-runtime`（导出游戏运行时，比编辑器小得多）、`heph-sim`（WASM 目标）。
> 【观察】Talos 0.8.3 的发布级目标是 Windows 64 位（输出为单个原生可执行程序），Linux 为"测试中"，Web 为 WebGPU 预览（官方称导出游戏不能加入多人），Android 为实验；发布前有校验（文件名合法性等）。见 [research/03](../research/03-talos-capability-inventory.md) §13。
> 【设计】Hephaestus 的目标矩阵从第一天就把 **WASM 与原生放在同等地位**（[ADR-0001](../adr/0001-rust-core-wgpu.md)），导出物是**单一可执行文件 + 数据包**或**静态 Web 目录**；每次导出都在 CI 中被"导出的游戏自己"无头启动并自我验证。

---

## 1. 目标平台矩阵

| 目标 id | 产物形态 | 图形 | 网络入网 | 阶段 | 说明 |
|---|---|---|---|---|---|
| `windows-x64` | `GameName.exe`（单文件，内嵌数据包；可选 `--data` 外置目录） | DX12 / Vulkan（wgpu） | ✅ 原生 UDP | **P0 首发** | 主桌面目标；无安装器（直接运行）；可选 zip 分发 |
| `web` | 静态目录 `dist/web/`：`index.html`、`game.wasm`、`game.js`、资产包 + **COOP/COEP 头配置示例**（`_headers` / `serve.json`） | WebGPU | ✅ WebTransport（回退见 [architecture/08](08-networking.md) §3） | **P1** | 非"预览"：完整游戏（S 档特性子集） |
| `linux-x64` | `GameName`（单文件 ELF，内嵌数据） | Vulkan | ✅ 原生 UDP | **P1** | 服务器/CI 同源 |
| `headless` | `GameName-headless`（无渲染、无窗口；用于专用测试/批处理/服务器模拟） | 无（refraster 可选） | ✅ | **P1** | `simulate`、`bench`、回滚 checker 都用它 |
| `macos-arm64` | `.app` 或单文件 | Metal | ✅ | P2 | 仅签名后分发（用户自签或 Developer ID）；HD 档能力探测 |
| `web-basic`（无 WebGPU 的浏览器） | — | — | — | ❌ 不承诺 | 不提供 WebGL2 回退；不支持时给出明确说明页 |
| 移动 `android` / `ios` | — | — | — | Later | 触摸输入与 UI 适配设计已备（[architecture/07](07-audio-ui-2d-input.md)），不作早期承诺 |
| 主机 | — | — | — | ❌ 不在路线图 | — |

- **`export.info`** 返回目标矩阵、当前宿主可用工具链（交叉编译/签名工具检测）、每个世界的平台预算（包体、内存、显存估计）与已知不支持特性（如某插件仅桌面）。

---

## 2. 导出流水线（`export.run`）

```
export.run { target, outDir, profile: "debug"|"release", bundle?: "single-file"|"folder", sign?, compressions? }
  1. 冻结输入快照（当前修订 / 指定修订或标签）
  2. 导出前静态检查（见 §3）────── 失败即止（或 --keep-going 仅报告）
  3. 内容闭包：从起始场景 + 默认世界 + 规格引用的资产 → 依赖图 → 裁剪
  4. 平台烹饪：纹理/音频/网格/着色器变体/WASM 插件三目标（native/web）/ 导航/遮挡
  5. 打包：数据包（.hephpak，内容寻址 + 压缩 + 可选加密）+ 运行时二进制
  6. 内嵌运行时元数据：projectVersion、buildId、contentHash、simContract、引擎版本
  7. 导出后自检：在沙箱中启动产物（见 §4）
  8. 输出 build 报告 → 修订标签 "export/<name>/<n>" + 证据（buildId、尺寸、哈希、自检结果）
```

- **`profile`**：`debug`（带源码映射、控制台、调试叠加、完整日志）与 `release`（剥离调试信息、优化、错误页）；`export.compose {splits}` 把多段构建组合（P3：大型游戏分包/流式资产业务包）。
- **单文件内嵌**（Windows/Linux/headless）：运行时二进制末尾追加数据包段 + 索引（只读 mmap，不落临时文件）；Web 目标为目录 + 资产包按需 fetch。
- **确定性构建**：相同输入 + 相同工具链 → 相同 `contentHash`（产物哈希允许受链接器/时间戳影响，见 `reproducible` 标志）；`buildId = hash(contentHash + engineVersion + target + profile)`。
- **构建缓存**：烹饪步骤按（资产哈希 × 目标 × 设置）缓存于 `.heph/cache/build/`，二次构建增量。

---

## 3. 导出前静态检查（`check.run` 的 `export` 档，全部为阻断级或按策略升级）

| 类别 | 检查 | 示例规则码 |
|---|---|---|
| 文件名与路径 | 跨平台文件名合法性（禁止 `<>:"|?*`、保留名 `CON/PRN/AUX/NUL/COM1…`、尾随点/空格、超长路径）；**大小写冲突**（同一目录下 `Tree.png` 与 `tree.png`）；Unicode 规范化冲突（NFC/NFD） | `export-filename-illegal`、`export-case-collision`、`export-unicode-collision` |
| 引用完整性 | 缺失资产/材质/脚本/着色器/字体/场景引用；悬空实体引用；缺失行为；缺失本地化 key（默认 locale） | `export-missing-ref` |
| 契约与脚本 | 所有脚本通过类型检查与确定性 lint；无 `debug` 专用入口；无禁止 API；着色器全部编译通过且目标变体可用 | `export-script-error` |
| 许可与来源 | [architecture/09](09-asset-pipeline.md) §4 的许可门禁、署名文件 | `license-missing` |
| 平台能力 | 使用了目标不支持的组件/插件/渲染特性（如 HD 档专属特性在 Web 导出）→ 阻断或降级并写入报告 | `export-unsupported-feature` |
| 预算 | 包体、纹理内存、三角形总量超平台预算 | `export-budget-exceeded` |
| 场景 | 无起始场景/起始场景缺失出生点；世界未构建或过期（哈希不匹配）；导航未烘焙（Web 目标禁止运行时烘焙） | `export-no-start-scene` |
| 确定性 | 项目包含非确定插件而启用了回滚模式 | `export-nondet-plugin` |

---

## 4. 导出后自检（导出物"自己"跑一遍）

- `export.run` 最后一步：以 `--verify` 模式启动产物（原生：子进程；Web：无头浏览器 + WebGPU 若可用，否则 WASM 无头节点；headless：直接运行），在离屏/无窗口模式下：
  1. 加载起始场景；
  2. 按项目 `export.smoke`（默认：跑 120 tick、使用脚本化输入 `smoke.inputs.json`）；断言无错误/无断言失败、digest 与编辑器内同版本运行的 digest 一致（**导出物与编辑器同一内核的直接证明**）；
  3. 渲染一帧（refraster 或 GPU）并存档为 `build/smoke.png`；
  4. 输出 `smoke.json` 写入证据。
- 失败 → 导出标记为"失败构建"并保留产物与日志供诊断；**不产生可发布的标签**。
- 可选 `export.run {verify: "full"}`：对导出物运行用户指定的 `.hephspec` 套件（PlayAgent 在导出物内运行）。

---

## 5. 运行时（`heph-runtime`）

- **组成**：`heph-core`（时间、命令循环、事件）、`heph-sim`（含 `heph-math`）、`heph-worldgen` 运行时部分（ocean、navmesh 采样、地形查询——不含编辑器算子）、`heph-script`（QuickJS-ng）、`heph-render`（S 档；HD 特性按平台裁剪）、`heph-refraster`（可选，headless/诊断）、`heph-audio`、`heph-ui`、`heph-net`、`heph-asset` 运行时加载器、`heph-runtime` 外壳（窗口、输入、存档、设置、崩溃报告）。
- **比编辑器少什么**：无编辑器工具、无验证栈、无资产导入器、无世界生成算子（除非游戏运行时需要，如动态生成——P3 可选裁剪）、无 MCP 网关。**但保留**：回放与 digest（`--replay`/`--digest` 调试开关，release 也可编译进）、`--verify` 自检模式、视频/基准记录（可选）。
- **启动参数**（对导出的游戏）：`--windowed/--fullscreen`、`--resolution WxH`、`--quality low|medium|high`、`--audio null`、`--headless`、`--tick N`（调试限制）、`--replay file`、`--verify`、`--seed N`（若游戏支持）。参数解析库共享。
- **存档**：`ctx.save` 写到用户数据目录（Windows `%APPDATA%/<GameId>/`、Linux `~/.local/share/<GameId>/`、Web IndexedDB）；带版本与迁移函数；存档损坏 → 备份 `.bak` 并提示。
- **设置**：分辨率、画质、音量/总线、语言、输入绑定、无障碍开关（[architecture/07](07-audio-ui-2d-input.md) §5）；存于用户配置，不进项目。

---

## 6. 崩溃与错误报告

- **本地崩溃转储**：信号/异常处理写 `crash/<timestamp>.hepcrash`（最小寄存/回溯（符号化用嵌入的符号表或 buildId 映射）、最后 30 s 飞行记录仪环形缓冲、最近日志、系统信息）；**只写本地**，默认不上传。
- **错误页**：release 运行期脚本/资产错误显示友好错误屏（错误码 + 请求用户复制诊断编号），不暴露堆栈细节。
- **可选上传**：项目设置 `telemetry.crashUpload: "off" | "prompt" | "auto"`（默认 `off`）；`prompt` 时询问用户；上传前**自动脱敏**（绝对路径→占位符、用户名、主机名、可能像密钥的字符串），并在界面展示"将发送什么"；服务端地址由项目方提供（Hephaestus 本身不运营默认收集服务）。
- **符号化**：`heph crash symbolize <file> <build-dir>` 用构建时生成的符号映射还原堆栈。
- **Agent 侧**：`export.run` 的自检失败、构建后运行失败的 crash 文件路径写入证据；`profile.*` 支持读取 `.hepcrash` 的 recorder 部分。

---

## 7. 版本、标签与迁移

- **项目版本**（`projectVersion`，semver，如 `0.3.0`）与**引擎/simContract 版本**分开。每次导出在 `.heph/tags.json` 记录 `export/<name>/<n> → {revision, projectVersion, buildId, contentHash, simContract, target}`；`changes.log` 可显示"此修订已导出为 win/3"。
- **发布检查**：`export.run {release: true}` 额外要求：`projectVersion` 相对上次发布递增、无未解除声明的策略阻断项、所有策略规定的规格通过、`ATTRIBUTION.txt` 已生成、`CHANGELOG.md` 有本版本条目（若项目声明需要）。
- **数据迁移**（`heph migrate`）：引擎升级时对项目文件做确定性迁移（格式版本 `formatVersion` 单调递增；迁移脚本只读旧 → 写新修订，不原地改）；迁移报告列出每个文件的变化；旧引擎版本可打开高两个小版本以内的项目（超出则提示升级工具）。存档迁移由游戏代码负责（`save.migrate` 约定）。
- **内容哈希**：`contentHash = hash(canonical manifest + 场景/脚本/资产产物哈希的有序列表)`；用于 MatchPass、导出报告、缓存键。

---

## 8. 平台特定注意事项

- **Windows**：长路径（>260）自动处理（`\\?\` 或清单）；杀毒误报缓解（签名可选）；单文件内嵌数据包只读内存映射；无控制台窗口（调试构建可选附加控制台）。
- **Web**：资产包分块与 HTTP Range；首帧加载进度屏（内置模板）；WebGPU 适配器缺失时的能力报告；`COOP/COEP` 头用于多线程 WASM 与 WebTransport（单线程也能运行）；浏览器存储配额提示；**不把密钥或 Provider 凭据打进 Web 包**（导出前扫描 → `export-secret-leak`）。
- **Linux**：ELF 动态链接尽量静态化（glibc 最低版本声明、或 musl 目标可选）；需要 `libvulkan`/`libxkbcommon`/Wayland 或 X11 运行库，`export.info` 列出。
- **macOS（P2）**：通用二进制（arm64 + x64 可选）；Metal；公证流程由用户执行（文档给出命令）。
- **无头**：无窗口、无音频设备、无 GPU；tick 驱动按"尽可能快"或固定实时；适合服务器与 CI。

---

## 9. 测试与验收

- 矩阵 CI：每个 `target` 在每次主干合并后构建一次 smoke 项目并跑 `--verify`，断言 digest 跨四个目标一致（这是 [delivery/03](../delivery/03-benchmarks-and-evaluation.md) 的 B1/B6 证据来源之一）。
- 负例：文件名大小写冲突、缺失引用、非法文件名、未烘焙导航、许可缺失、secret 扫描——全部应在导出前被阻断（fixture 项目）。
- 包体回归：`bench` 的导出包大小/冷启动时间记录为趋势。
- 冷启动目标：`windows-x64` release 空场景 ≤ 1.5 s 到首帧；`web` 本地服务 ≤ 3 s（宽带）；`headless` 空场景启动 ≤ 200 ms。
