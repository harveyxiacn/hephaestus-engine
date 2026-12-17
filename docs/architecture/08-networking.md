# 架构 08 · 网络与回滚多人

> 所属：`heph-net`（协议与房间/Relay）、`heph-sim`（回滚与预测）、`heph-verify`（网络验证与证据）。
> 【观察】Talos 的多人以**回滚网络**为主：固定 tick、输入 + 校验和、LNA/直连/tailnet 类局域网连接、房间与 relay、`net-test`、bot、回放输入、`net.*` 工具；官方称 Web 预览导出的游戏"不能联机"，并承认回滚网络有版本/场景限制（见 [research/03](../research/03-talos-capability-inventory.md) §12、[research/04](../research/04-talos-agent-surface.md)）。
> 【设计】Hephaestus 沿用"回滚优先 + 固定 tick"的路线，并把三件事做成硬约束：**（1）同一内核编译到原生与 WASM，导出的游戏（含 Web 导出）与编辑器/服务器同协议入网；（2）每一局都可被独立 checker 验证，不依赖任何一方自证；（3）没有实测过的容量数字不写进文档。**

---

## 1. 同步模型：输入锁步 + 回滚

- **权威**：无服务器权威模拟（确定性点对点/房间中继）；每个参与者本地模拟同一个 `sim-core` 世界。**世界状态不通过网络传输**，只传**输入**与**校验和**。
- **tick 率**：项目 `net.tickRate: 30 | 60`（默认 60；必须与 `sim.fixedHz` 一致或为其整数分频；不一致 → 契约错误 `HEPH-NET-TICKRATE`）。
- **输入延迟与窗口**：每 tick 每个玩家发送 `InputFrame`（动作值、按下边沿、本地预测标记）；每帧携带最近 `R` 个 tick 的输入（冗余发送，默认 `R = 8`）以抗丢包。收到的远端输入按 `(player, tick)` 放入环形缓冲；缺失输入用"上次输入重复"占位（`repeat` 策略）或预测（默认 repeat，项目可配 `predict`）。
- **本地预测**：本地玩家输入立即应用（0 延迟手感）；远端玩家用"预测输入 = 最近收到输入"向前推算。
- **回滚**：当第 `t` tick 的远端输入到达且与先前用于预测的值不同 → 回滚到 `t` 之前最近快照 → 重放 `[t, current]` 的输入 → 若重放后的本地预测与之前不一致，则修正本地玩家表现（通常不回滚本地输入本身，只回滚世界）。
- **快照环**：每 tick 结束时（若启用回滚）保存 COW 快照（见 [architecture/02](02-deterministic-kernel.md) §7）；环深 `maxRollbackTicks`（默认 8 tick = 133 ms@60；上限 32）。超窗输入的远端被"冻结"在该 tick 直到输入到达（不静默丢弃）。
- **校验和**：每 tick 计算 `stateDigest`（Blake3-256，算法与单机一致）；每 30 tick 或每帧附带"最近已确认 tick"的 digest 摘要（`DigestBeacon {tick, digest}`）。收到不匹配 → 进入差异定位流程（§4）。

### 1.1 确定性要求与服务端"签名通行证"（signed passes）

- 回滚正确的前提是**跨架构确定性**（[architecture/02](02-deterministic-kernel.md) §8）：不同玩家机器（Win/Linux/macOS/WASM）运行同一 `simContract` 版本必须逐 tick 同摘要。`simContract` 版本不一致的双方在握手时被拒（`HEPH-NET-CONTRACT-MISMATCH`，并给出双方版本）。
- **signed passes（签名通行证）**：房间/Relay 服务在每局开始前签发 `MatchPass`（Ed25519 签名）：包含房间 id、参与者公钥、`simContract` 哈希、项目内容哈希（场景 + 脚本 + 资产 manifest）、tick 率、规则/模式哈希、开始时间、过期时间。所有客户端与 checker 验证签名后才开局——防止"改了脚本/资产的一方"混入造成隐性 desync（这比只比对摘要更早、更明确地失败）。
- 每局结束（或定期 checkpoint），每个参与者生成 `MatchReceipt`：最终 tick、最终 digest、输入日志哈希、回执签名。**checker** 用所有输入日志在干净环境重放整个对局，验证最终 digest 与每个 checkpoint 摘要；不一致则输出分歧 tick 与分歧系统（见 §4）。

---

## 2. 房间、Relay 与连接

| 组件 | 职责 |
|---|---|
| **Relay（中继）** | 转发输入包的最小化 UDP/WebTransport 服务（无状态转发按房间路由；不做模拟）；`heph relay` 可自托管（单二进制），托管服务仅作便利 |
| **房间（Room）** | 由一名参与者充当 `room-host`（协调加入、tick 开始、输入中继、顺序分配座位）；room-host 迁移（P2）与失败处理（超时踢出、暂停） |
| **发现/连接** | 直连（局域网 IP:port、公网打洞 / 端口映射说明）、Relay 房间码、Tailnet/VPN 地址；**中心匹配/大厅服务为 Later**；`heph net host/join` 与游戏内 UI 都由 `@heph/net` 封装 |
| **传输** | 原生：UDP（可靠层自实现：序号、ACK 位图、重传）；Web：WebTransport（QUIC 数据报/流）优先，WebRTC DataChannel（`RTCDataChannel` unreliable，P2）作为无 WebTransport 时的备选；全部传输只承载同一套 `NetPacket` 编码 |
| **消息类型** | `hello/welcome`（座位、MatchPass、contract）、`inputs`（冗余输入批）、`beacon`（digest 摘要）、`ack`、`ready`、`start`、`checkpoint`、`receipt`、`session`（游戏级可靠消息：`ctx.net.send(kind, payload)` 仅限项目声明并注册的类型，带序号与可靠重传）、`ping/pong` |
| **序列化** | 位级紧凑编码（`NetPacket` 手写 encoder/decoder，无反射）；输入帧每 tick 每玩家 ≤ 16 字节（典型）；包带 CRC32 校验与 `simContract` 短哈希 |

**连接与 NAT**：不承诺"任何网络零配置可连"——文档诚实说明：局域网/同一 tailnet 直连最简单；跨 NAT 需自托管 Relay 或端口映射；托管 Relay 为可选云服务（见 [product/01](../product/01-vision-prd.md) 定价）。

---

## 3. 导出游戏与 Web 入网

- **同一内核两份目标**：`heph-sim` 编译到原生（`x86_64`/`aarch64`）与 `wasm32`；`sim-core` 的 `DF32`/`Fix32`/整数运算保证同一结果（[architecture/02](02-deterministic-kernel.md)）。
- **导出的游戏客户端内置 `heph-net` 客户端核心**（非完整引擎）：输入采样、回滚、房间加入、渲染；因此 `windows-x64` 导出的 exe、编辑器内运行、Web 导出的页面可以在同一房间内对局（前提：相同 `simContract` 与项目内容哈希，且平台在 [architecture/11](11-build-export-platforms.md) 的支持矩阵内）。
- **Web 端限制（诚实声明）**：WebTransport 可用性依赖浏览器/服务器；跨源隔离（COOP/COEP）需托管方配置；无 WebTransport 时退化为 WebRTC 或仅"主机权威转发"模式（P2）；Web 端不承诺 60 fps 下的输入延迟上限，只承诺**正确性**（desync 检测与回滚窗口）。
- **版本兼容**：回滚要求严格同版本。项目可发布"兼容性声明"（`net.compat: "exact"` 仅此一档，P0 不做跨版本同局）。

---

## 4. Desync 检测、定位与修复

1. **检测**：`DigestBeacon` 不匹配，或 checker 重放不一致。
2. **定位**：双方在分歧 tick 附近已有逐系统摘要（[architecture/02](02-deterministic-kernel.md) §6 的第二指纹：`systemDigests`）；比较后定位到第一个分歧的系统与实体。
3. **冻结**：`replay.freeze` 把该局（或最小化的输入序列）固化为 `.hreplay` + 规格；`net.replay_inputs` 导出参与者输入日志。
4. **最小化**：`play.desync`（measure 包）在离线环境中二分/裁剪输入与时长，找最小复现（保留确定性）。
5. **常见根因的静态检查**：`check.run` 的确定性 lint 检查第三方脚本/WASM 插件是否使用非确定 API、哈希遍历、本地时间等。
6. **证据**：desync 报告进入证据包（双方 digest、分歧系统、最小回放、硬件/架构/OS/`simContract`），作为"跨架构确定性"回归测试的输入（进入 CI 确定性农场，见 [delivery/02](../delivery/02-engineering-plan.md)）。

---

## 5. 网络工具（`net` 包，5 个 + measure 包配合）

| 工具 | 作用 |
|---|---|
| `net.test` | 在本机启动 N 个无头模拟客户端（不同进程或同进程多世界），以注入的网络条件（延迟、抖动、丢包、乱序、重复：`latencyMs`, `jitterMs`, `lossPct`, `reorderPct`, `duplicatePct`）运行一局脚本化对局，返回：desync 数、回滚次数/深度直方图、最大回滚深度、输入延迟估计、预测错误率、每 tick 字节数、是否在窗口内恢复。**默认在 CI 跑标准矩阵**（0 ms/0%；80 ms/1%；160 ms/3%；250 ms/5% + 抖动） |
| `net.relay` | 启动/停止本地 Relay 与可选房间；查询房间状态；生成连接配置（含 `MatchPass` 公钥） |
| `net.bot` | 以脚本或规则 AI 驱动一个玩家输入源（对接 `play.input` 的同一输入注入），用于 1 人对多 bot 的测试与回滚压力 |
| `net.inspect` | 读取正在运行或录制的一局网络会话：每玩家输入缓冲状态、已确认 tick、rollback 深度时间线、beacon 摘要、丢包/重传统计、触发过的回滚区间 |
| `net.replay_inputs` | 导出/导入输入日志（`.heph.inputs.jsonl`），供 checker 重放或 `replay.verify` 对比 |

配合工具：`replay.verify {a, against}` 支持对比两份录制（两人各自的视角回放是否同摘要）；`replay.freeze` 冻结分歧；`play.desync` 最小化。

---

## 6. 游戏层网络 API（`@heph/net` 与 `ctx.net`）

- **同步状态 vs 本地表现**：所有影响玩法的状态在 sim-core（自动同步）；表现层（粒子、音效、UI 动画）本地触发，不回滚。
- **可靠事件**：`ctx.net.send(kind, payload)`（仅房主或授权玩家可发；经可靠通道到达所有端；在接收端的**指定 tick**（发送者标注的 `applyTick`，或到达后的下一个 tick）注入模拟，保证各端顺序一致）；仅允许项目在 `net.messages` 注册的 `kind` 与 schema。
- **本地玩家**：`ctx.session.localPlayer`、`ctx.input.actor`（当前本地控制实体）；`ctx.net.isAuthority()` 判断是否为房主（用于选关、开始、结算等房间级决定）。
- **回滚钩子**：本地表现代码（相机震动、音效）不应在 `system` 中直接触发副作用；引擎在"非回滚重放"模式下才派发表现事件（回滚重放期间抑制 `cosmetic` 事件，避免重复播放）。脚本无需关心。
- **可回滚的数据**：`ctx.rng`（按 tick 派生，自动回滚）、`ctx.state`、组件、`EventLog`；**不可回滚**的是 `ctx.save`、`ctx.debug.log`、网络发送队列（引擎在重放时暂停发送）。

---

## 7. 容量、限制与诚实声明

- **已验证目标（【目标】，由 `net.test` 在基准矩阵上度量后公布）**：8 玩家、60 tick、5% 丢包、160 ms RTT 下稳定对局；回滚深度 P99 ≤ 6 tick。
- **不宣称未经测量的数字**：文档与营销材料不得写"支持 5,000 单位同步"之类未经 `net.test` 基准验证的容量；`net.test` 的输出是唯一可引用的数据来源。
- **已知边界**：
  - 回滚窗口外的高延迟（> 250 ms）→ 对手冻结/减慢（不静默 desync）；
  - 非确定性硬件/驱动不影响模拟（数学域是软件的），但**插件**（WASM 插件必须声明确定性等级；非确定插件不能用于回滚玩法，运行时报 `HEPH-NET-NONDET-PLUGIN`）；
  - 模式包含 `physics` 高迭代或大量动态刚体时回滚成本线性上升，`net.inspect` 给出每 tick 回滚耗时估计；项目性能预算需留出 `maxRollbackTicks × tickCost` 余量；
  - 专用服务器（server-authoritative）、匹配、排行榜、反作弊为 Later（不在 P0–P3 范围）。
- **测试**：`net.test` 的确定性模式：注入网络条件用固定种子；任何"desync"在相同输入与种子下必可复现（CI 门禁）。
