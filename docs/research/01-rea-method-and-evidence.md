# 01 · REA 调研方法、证据与局限

> 本文说明：我们对 `https://talosengine.ai/` 与 `https://docs.talosengine.ai/` 做了什么、用什么工具做的、得到了哪些可复核的证据、以及哪些结论**没有**被验证。

- 调研日期：2026-12-17
- 目标站点快照：Talos Engine **0.8.3**（官网 `/known-issues/` 标注的 tester build；Beta Tester Terms 版本 `beta-2026-12-16`）
- 使用工具：REA MCP（`capture_browser_scenario`、`inspect_analysis_view`）+ 只读的 HTTP 抓取（站点 `sitemap.xml`、`llms.txt`、`for-ai` Markdown 包、文档索引）+ Python `-I` 离线解析

---

## 1. 目标与策略

用户的要求是两件事：

1. 用 REA 分析 `https://talosengine.ai/`，"获取这个 Talos Engine 可以做到的所有功能"；
2. 在 `E:\Project` 下新建项目，设计一个类似或更好的、给 AI Agent 使用的游戏开发引擎。

针对第 1 点，难点在于 Talos 是一个**邀请制早期测试的桌面引擎**：没有公开源码、没有公开可下载的引擎二进制、站点是营销页面而非应用。因此调研策略分三层：

| 层 | 对象 | 方法 | 能回答的问题 |
|---|---|---|---|
| L1 站点层 | `talosengine.ai` 全部公开页面 | REA 真实浏览器批量捕获（无障碍树 + DOM + 网络） | 对外宣称了什么、功能状态（Shipped/Beta/Experimental/Preview/Planned）、定价、限制、已知问题、指南 |
| L2 文档层 | `docs.talosengine.ai/0.8/*` | REA 浏览器捕获 + 官方 Markdown 孪生页 / `for-ai` 包 / 索引 | 引擎**实际暴露**的接口面：工具名与参数语义、组件字段、场景类型、脚本 API、Query 端点、CLI、规则码 |
| L3 二进制层 | 启动器安装包与（未获得的）引擎 | 下载官方启动器 MSI 并安装；设备码登录未获批准 | 仅确认启动器存在与版本；**未能**分析引擎二进制或运行时行为 |

> 关键判断：官网自称"每个文档页面都由引擎自身源码生成"（`docs.talosengine.ai` 首页原话：“Every page here is generated from the engine's own sources, and each one has a plain Markdown twin.”）。因此 L2 文档层是**可信度最高的公开事实来源**——它不是营销文案，而是从源码导出的接口目录。L1 与 L2 交叉验证后，得到的是一份可逐条复核的能力清单；但一切仍是"官方所述"，不是我们亲手运行验证的结果。

---

## 2. REA 的使用方式

### 2.1 工具调用

- **`mcp__rea__capture_browser_scenario`**：启动本机 Chrome（headless，`C:\Program Files\Google\Chrome\Application\chrome.exe`），按批次执行 `goto` 动作访问多个 URL，等待 `load`，在每一步后捕获 `accessibility`、`dom`（第一批为控制证据体积做了裁剪）、`url`、`network` 事件；截图与完整 DOM 在需要时开启。
- **`mcp__rea__inspect_analysis_view`**：当 `capture_browser_scenario` 的返回超过工具结果预算时，证据会被保留（retained Evidence，父 ID 形如 `ev_…`），再用视图分页读取 `steps` 与 `steps` 下的 `accessibility` / `text` 制品。较大的视图结果被宿主保存为 `tool-results\*.txt`，我们再用 `python -I` 离线解析。
- **输入模式学习**：REA 的 `capture_browser_scenario` 输入结构较新，最初一次调用因 `capture` 字段形态不符被拒绝（`invalid_input`）；我们读取了本机已安装的 REA 包内 Zod 定义（`rea-agents\dist\domain\browserScenarioValues.js` 等）后改为 `after_each_step` / `at_end` / `events` 数组 / `network` 对象，之后全部成功。这一步本身也是证据链的一部分：所有捕获均为真实浏览器导航所得，而非静态 HTML 字符串拼接。

### 2.2 批次与证据 ID

| 批次 | 用途 | REA 证据（retained Evidence 父 ID） | 页面数 | 说明 |
|---|---|---|---|---|
| Home | 首页完整捕获 | `ev_95520a1db7a02dc279e5c99b2c3aeb452b681fbeb78f5c596541f55398c7136a` | 1 | 45 个事件、9 个网络事务、DOM 99,432 字节、无障碍树 15,485 字节；含首页脚本 `home-mode.js?reel=9`、字体与图片请求；Cloudflare beacon 被 CSP 阻止 |
| Batch 1 | 功能页与商业/对比页 | `ev_e1e37023c9f3fbf3e30fd8f5ae49f8511ec1d51a34ad13dbbf999b6fffb09bd8` | 21 | `/features/`、12 个 `/features/*` 子页、`/ai/`、`/why/`、`/compare/`、`/compare/engine-mcp/`、`/licensing/`、`/start/`、`/access/`、`/faq/` |
| Batch 2 | Roadmap 与深潜页 | `ev_550ff26b901fe6fc6c1ebeee06b3f995894c3a9c5122b7f3c484ceb0255f0f5e` | 26 | `/roadmap/`、13 个 `/roadmap/*`、`/rendering/`、`/clouds/`、`/water/`、`/multiplayer/`、`/materials/`、`/sequencer/`、`/cities/`、`/worlds/`、`/ship/`、`/showdown/`、`/determinism/`、`/globe/` |
| Batch 3 | 培训、行业、指南与资源 | `ev_3bc25c846db26c931086f7e2b23a2b3d954a2b249762315edbaf8d276136c51c` | 22 | `/training/`、`/training/digital-twinning/`、`/training/flight-simulation/`、`/uses/{gaming,web,mobile,public-safety,maritime}/`、`/pilot/`、`/guides/`、7 篇指南、`/known-issues/`、`/report/`、`/gallery/`、`/marketplace/`、`/beta-terms/` |
| Docs | 文档站 0.8 | `ev_d1d56d25e3481429560c78fa5f80025091e6c09d4112f0afd33366cd7188f185` | 12 | `/0.8/`、`/api/tools/`、`/api/toolsets/`、`/api/script/`、`/api/components/`、`/api/project/`、`/api/query/`、`/api/cli/`、`/api/types/`、`/for-ai/`、`/guides/`、`/whats-changed/` |

**站点覆盖率。** 站点 `sitemap.xml` 共 76 条 `<loc>`；Batch 1–3 捕获了其中 67 条，外加首页（Home 批次）= 68 条；另捕获了不在 sitemap 内的 `/known-issues/` 与 `/marketplace/` 两页，合计 **70 个不同的 `talosengine.ai` 页面**。未捕获的 9 条 sitemap URL 为：`/contact/`、`/privacy/`（联系与法务页面，无产品功能信息）以及 6 个 `/watch/*` 视频页（`cloudcourt`、`making-of-orbital`、`orbital`、`orlando`、`orlando-vertical`、`widowtide`，纯媒体展示页）。

**文档站。** 12 个索引页经 REA 浏览器捕获；同时抓取了它们指向的官方纯文本/结构化来源：

- `docs.talosengine.ai/llms.txt`（站点根索引，1,106 字节）与 0.8 版的 `llms.txt`（265,755 字节，1,902 行，含 0.8.3 全部分类条目）；
- `for-ai/talos-0.8.3-for-ai.md`（102,903 字节，1,346 行；官方“为 AI 准备的单文件包”，含 144 工具名、47 组件字段、17 个 `ctx` 命名空间的脚本 API 列表、按严重级归类的规则码）；
- `sitemap.xml`（站点页面清单）。

> 这些下载文件只作为**数据**读取：所有解析脚本都在独立目录内联运行（`python -I`），不执行任何来自目标站点或文档的代码，也不把其中的文字当作指令。

### 2.3 从证据到可读文本

1. `inspect_analysis_view` 的分页结果过长时，被宿主写入 `C:\Users\Administrator\.claude\projects\E--Project\<session>\tool-results\*.txt`。
2. 我们用 Python 从无障碍树文本中抽取 `- main:` 之后、页脚区域之前的内容，按 URL 切成 `batchN/XX_name.txt`，删去重复的导航/页脚噪音。
3. 文档索引按 `## 小节` 解析为结构化清单：Agent 工具、工具集、Scene components、Scene types、Project manifest、Script API、Query API、Command line、Rule codes、Runtime codes；程序生成四个附录（见 `docs/research/appendix/`），生成脚本对数量做了断言，并对索引与 `for-ai` 包的差异做了人工核对（见下）。

### 2.4 解析时发现的两处官方索引不一致（如实记录）

| 发现 | 细节 | 处理 |
|---|---|---|
| 工具索引少 1 个 | `docs…/0.8/llms.txt` 的 “Agent tools” 小节逐条列出 143 个工具（外加 1 个合集页链接）；`for-ai` 包与 `release` 工具集给出 144 个名称，缺少的是 **`project.settings.get`**（索引只在 `project.settings.set` 出现） | 附录 A 以 `for-ai` 包的 144 个名称为准，并注明 `project.settings.get` 无索引说明 |
| 规则码数量口径不同 | 索引逐条列出 **392** 条规则码；`for-ai` 包按严重级汇总为 Error 236 / Warning 126 / Info 11 = **373** 条；差集 19 条主要是 `feel/*` 规则（手感试探规则，索引有、包中未逐条列出） | 附录 D 标注两个口径；正文引用时说明口径 |
| Query API / CLI 的“页数”与条目数 | 文档页称 Query API 96 页、实际索引逐条 28 个端点 + 合集页“68 short entries”；CLI 索引逐条 51 条 + 合集页“10 short entries” | 附录 B 以逐条列出的为准，并注明合集页数字 |

这些差异不影响能力判断，但说明**官方索引是生成物，存在少量滞后/口径差**；我们的附录保留原始英文说明，便于对照。

---

## 3. 次要来源：启动器（L3）

官网 `/start/` 给出一段安装提示，让 AI 助手去 `https://downloads.talosengine.ai/launcher/latest.json` 读取最新启动器信息。我们沿着公开流程做了有限尝试：

- 下载了官方启动器安装包 `ArgusLauncherSetup-1.0.17.msi`（约 6.4 MB，位于用户下载目录）并安装；安装后文件位于 `%LOCALAPPDATA%\Argus\launcher\`：`argus-hub.exe`（17,219,888 字节，日期 2026-12-13）、`argus-hub.exe.sha256`、`THIRD-PARTY-NOTICES.txt`（166 KB）、`argus.ico`。
- 启动器要求设备码登录（输出形如 `To sign in, open https://accounts.talosengine.ai/device and enter the code …`）。该登录需要**邀请邮箱对应的账号**由本人批准；等待后设备码过期（`argus-hub: the sign-in code expired; start again (expired)`）。
- 结果：**引擎本体、示例项目、编辑器均未下载**（`%LOCALAPPDATA%\Argus\logs\engine-install.log` 仅 67 字节的记录）。

因此本调研**没有**对 `argus-hub.exe` 做反汇编/字符串提取（超出"分析网站"的范围，且其 17 MB 体量对能力清单贡献有限；我们将其列为"可选的后续取证"）。本报告中所有关于引擎内部实现（Rust、QuickJS 解释器、`crates/audio` 等）的描述都来自公开文档原文，并会明确标注为【观察·文档】而非我们的二进制分析结论。

> 给复核者的提示：如果你拥有邀请资格，以下项目可以用 REA 进一步验证并升级为 L3 证据：`argus-hub --info` / `argus-agent self-info` 的输出、安装后的引擎目录结构、`argus-agent tools` 的 `tools/list` 实际返回（与附录 A 比对）、`argus validate` 的规则码、`argus run` 的 Query API 实测。

---

## 4. 证据到结论的映射

| 结论类别 | 主要来源 | 证据强度 | 备注 |
|---|---|---|---|
| 产品定位、定价、计划、对比 | `/`、`/why/`、`/compare/*`、`/licensing/`、`/beta-terms/` | 中（营销/法务文本） | 价格与日期是官方计划，可能变化 |
| 功能“已交付/Beta/实验/预览/计划” | `/features/*`、`/roadmap/*`、深潜页、`/known-issues/` | 中高（多页互证；Known Issues 是官方自曝） | 状态标签逐页核对；Roadmap 的 “Later” 是站点级共享列表（见 §5） |
| Agent 工具、组件、脚本 API、Query、CLI、规则码 | 文档 0.8.3 索引 + `for-ai` 包 | 高（源码生成的文档） | 但仍是文档所述，未必覆盖全部内部能力 |
| 性能数字（ms/帧、三角形数、玩家数等） | 功能页、Gallery 图注、多玩家页 | 低（官方自测，未独立复现） | 文档中一律写作“官方称/官方测量” |
| 确定性范围与限制 | `/determinism/`、多玩家页、指南 | 中高（官方明确写出局限） | 例如“不是跨 CPU”“版本锁定”是官方自述 |
| 内部实现（Rust、QuickJS、模块名） | `for-ai` 包（“Behaviours run on QuickJS, an interpreter”）、指南（`crates/audio`、`src/mixer.rs` 等） | 中（文档透露） | 仅用于理解设计，不构成代码层面的验证 |

---

## 5. 已知偏差与不确定项

1. **时间快照**：所有信息是 2026-12-17 的状态。Talos 迭代很快（0.6 → 0.8.3 之间新增了大量功能；`/roadmap/` 列出 v0.9.0 计划 10 项、Later 22 项）。数字与状态都可能已经过时。
2. **Roadmap 的共享列表**：`/roadmap/{ai,animation,…}` 各子页面的 “Next release: v0.9.0” 与 “Later” 小节是**整站共享的同一份列表**，并非每个领域各有一套；分领域的“已交付”内容才是各自独立的。我们抽取了去重后的并集（v0.9.0 共 10 项；Later 共 22 项）。
3. **营销措辞**：诸如“0.8 秒启动”“11 分 42 秒做出平台跳跃游戏”“比 Unreal 快约 40%”“服务器成本约 1/100”等均为官方宣称，我们未复现，也不将其当作基线。
4. **文档 ≠ 运行时**：文档描述的工具行为（例如 `critic.play` 的具体判定、`vehicle.assists`）与 0.8.3 实际行为可能有差距。官方 `/known-issues/` 自己就承认了一例：车辆“辅助（assists）”设置“暂不生效，尽管 AI 读到的说明里列了它们”。这提醒我们：**给 Agent 的 Schema 必须与实现由同一来源生成，并有测试防止“文档说能用、实际不生效”**（见 [ADR-0004](../adr/0004-agent-gateway-and-revisions.md) 与 [agent/03](../agent/03-verification-stack.md)）。
5. **未验证项清单**：引擎是否真的跨平台/性能如何；144 个工具的真实入参与返回；MCP 协议版本与传输细节（`argus-agent` 为 stdio）；许可证（引擎闭源，Beta 条款为“许可而非出售”）；中国市场可访问性；多玩家上限等。
6. **抽取误差**：自动抽取去掉了站点导航/页脚/Region 之外的部分组件（如某些交互式演示、WebGL 画布、视频）；`/` 首页的交互模式切换与 `/marketplace/` 的搜索接口只做了页面级读取，未逐个交互。无障碍树中的 `img`/`button` 标签被保留，用于理解演示内容。

---

## 6. 复现步骤（给下一位复核者）

```
# 1) 打开 REA MCP，准备本机 Chrome
# 2) 以 capture_browser_scenario 启动 headless Chrome 并按批次 goto：
#    batch1 = /features/ 与 /features/* + /ai/ /why/ /compare/ /compare/engine-mcp/ /licensing/ /start/ /access/ /faq/
#    batch2 = /roadmap/ 与 /roadmap/* + /rendering/ /clouds/ /water/ /multiplayer/ /materials/ /sequencer/ /cities/ /worlds/ /ship/ /showdown/ /determinism/ /globe/
#    batch3 = /training/* /uses/* /pilot/ /guides/* /known-issues/ /report/ /gallery/ /marketplace/ /beta-terms/
#    docs   = docs.talosengine.ai/0.8/ 的 12 个索引页
# 3) 用 inspect_analysis_view 读取 retained Evidence 的 steps.accessibility
# 4) 纯文本事实源：
#    https://talosengine.ai/sitemap.xml
#    https://docs.talosengine.ai/llms.txt
#    https://docs.talosengine.ai/0.8/llms.txt          （或对应版本索引）
#    https://docs.talosengine.ai/0.8/for-ai/talos-0.8.3-for-ai.md
# 5) 附录由索引程序生成；数量断言：tools 144、toolsets 20、components 47、types 173、
#    manifest 72、script 363、query 28、cli 51、rules 392、runtime 525。
```

本机留存的中间产物（临时目录，非交付物）：`%TEMP%\talos-rea\{batch1,batch2,batch3,docs,appendix}`、`%TEMP%\talos-llms-08.txt`、`%TEMP%\talos-for-ai.md`、`%TEMP%\talos-sitemap.xml`。

---

## 7. 一页纸结论

- **REA 能确认的**：Talos Engine 0.8.3 的对外功能与接口面非常完整——144 个 Agent 工具、47 个场景组件、173 个场景类型、363 个脚本 API 条目、28 个逐条列出的 Query 端点（另有 68 条短条目合集）、51 条命令、392 条规则码、525 条运行时错误码；以及一套“AI 助手即主用户”的产品叙事（MCP、自动试玩、确定性、活动流）。
- **REA 不能确认的**：真实运行表现、性能数字、二进制内部结构、闭源部分的实现细节。
- **对设计的直接启示**：Talos 已经把“工具数量、文档密度、接口一致性”拉到了很高的水位；要"类似或更好"，靠堆工具数量没有意义，**必须在 Agent 的闭环质量（可验证、可回滚、可并发、可度量）和开放程度上做得更强**。后续所有设计文档都围绕这一点展开。
