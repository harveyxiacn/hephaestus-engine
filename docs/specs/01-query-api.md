# 规范 01 · Query API v1（运行中引擎的 HTTP 接口）

> **定位**：Query API 是 daemon/play 会话的**低层 HTTP 接口**，供编辑器视口、外部工具、脚本化测试驱动、以及不走 MCP 的自动化使用。Agent 的 MCP 工具（[agent/02](../agent/02-tool-catalog.md)）在内部调用与这里相同的实现；通过 Query API 能做的事，MCP 工具都能做，反之亦然（证据/修订类工具由 MCP/CLI 暴露）。
> 对照：Talos 0.8.3 的 Query API 有 28 个已索引端点（`/v1/frame`、`/v1/entities`、`/v1/step`、`/v1/feel`、`/v1/world/*` 等，见 [appendix-b](../research/appendix/appendix-b-query-api-cli.md)）。Hephaestus v1 定义 **37 个端点（按路径计：20 个 GET + 16 个 POST + 1 个 WebSocket Upgrade）**。
> 版本演进：首版 29 个（16 GET + 13 POST，§2.1–§2.16、§3.1–§3.13）；2026-12-17 按 [ADR-0008](../adr/0008-xr-spatial-and-threejs-bridge.md)（已接受）合入 [agent/06](../agent/06-xr-2d-threejs-agent-tools.md) §5 的 **8 个 Web / Three.js / XR 实时桥接端点**（§2.17–§2.20、§3.14–§3.17）。本文给出契约摘要；新端点的逐字段规范以 agent/06 §5 为准。

---

## 1. 约定

| 项 | 规则 |
|---|---|
| 基地址 | `http://127.0.0.1:<port>`（端口由 `heph serve` 写入 `.heph/daemon.json`；默认 47610，冲突时顺延） |
| 鉴权 | `Authorization: Bearer <token>`（`daemon.json` 的 `token`，同用户可读；缺失/错误 → 401 `HEPH-POLICY-UNAUTHENTICATED`）。**WebSocket 例外**：浏览器无法设置 `Authorization` 头，`GET /v1/ws/bridge` 接受 `?ticket=htk_…` 一次性票据（由 `POST /v1/bridge/ticket` 以 Bearer 签发，§3.14）；带 `Origin` 头的请求必须命中策略 `permissions.bridge.origins` 白名单（默认仅 `http://localhost:*` / `http://127.0.0.1:*`），否则 403 `HEPH-POLICY-ORIGIN-DENIED`；**Bearer 令牌永不下发到浏览器** |
| 会话选择 | 头部 `Heph-Play: <playId>` 指定 play 会话；缺省 = 最近活跃会话；无会话 → 409 `HEPH-PLAY-NO-SESSION` |
| 内容类型 | 请求 `application/json`；响应 `application/json; charset=utf-8`（`/v1/frame.png` 与 `capture format=png` 为 `image/png`） |
| 错误 | 与 MCP 同构：HTTP 状态 + `{ok:false, error:{code, rule, category, message, pointer, hint, fix?, docs}}`；400 schema、401 鉴权、403 权限、404 不存在、409 状态冲突、422 语义/契约、429 预算、500 内部 |
| 列表分页 | 查询参数 `limit`（默认 50，最大 200）、`cursor`；响应 `{items, total, nextCursor}`；**同时**设置响应头 `Heph-Total: <total>` 与 `Heph-Next-Cursor: <cursor>` |
| 数据形态 | 实体 id 用 `uid`（`ent_…`）；数值为 `DF32` 的十进制最短表示（与项目文件一致）；只读端点不改世界、不改修订、不产生哈希变化 |
| 版本 | 路径 `/v1/`；响应头 `Heph-Api: 1`、`Heph-Engine`、`Heph-Tick`、`Heph-Digest`（会话世界当前 tick 摘要前 16 hex） |
| 未知字段 | 请求体中的未知字段 → 422 `HEPH-CONTRACT-UNKNOWN-FIELD`（带 pointer 与建议） |
| 时间 | 所有 `POST` 端点串行化执行（同一会话世界单线程命令队列）；`GET` 读取最近提交的一致快照 |
| 条件请求 | `GET /v1/scene/snapshot` 返回 `ETag: "<sceneHash>"`；`If-None-Match` 命中 → 304（空体）。响应头 `Heph-Revision`、`Heph-Scene-Hash` 用于场景同步类端点 |
| 坐标约定 | 米、Y 上、右手系、前向 −Z，四元数 `[x,y,z,w]`（与 glTF / Three.js / WebXR / OpenXR 一致，零轴向转换；快照的 `coord` 字段显式声明） |

---

## 2. GET 端点（20）

### 2.1 `GET /v1/status`

会话与引擎状态。响应：`{ok, session:{playId, scene, tick, paused, timeScale, simContract, engine, determinism, backend:{render, audio}}, revision, digest, counts:{entities, contacts, events, consoleErrors}, uptimeS}`。存在活动 XR 会话时附加 `xr:{active, xrSessionId, mode, backend, profile, refreshHz, tracking, halfRate}`，否则省略该字段。

### 2.2 `GET /v1/entities`

列表查询。参数：`tag`, `component`（含该组件的实体）, `within=<uid>`（子树）, `bbox=minx,miny,minz,maxx,maxy,maxz`, `where=<expr>`（白名单表达式，如 `health < 50`）, `detail=summary|full`, `limit`, `cursor`。
`summary` 项：`{uid, name, parent, tags, components:[names], pos:[x,y,z], rot:[x,y,z,w], prefab?}`；`full` 加完整组件对象与 `active`、`layer`。

### 2.3 `GET /v1/entities/{id}`

单实体。`include`（逗号分隔）：`components`（默认）、`ai`（当前规则、规则求值、感知目标）、`animator`（状态、参数、层权重、事件）、`physics`（速度、接触、岛屿、睡眠）、`nav`（当前路径、目标）、`behaviour`（挂载脚本、参数、state）、`all`。不存在 → 404 `HEPH-IO-NOT-FOUND`（`pointer: entity:<id>`）。

### 2.4 `GET /v1/world/area`

区域摘要。参数：`min=x,y,z`, `max=x,y,z`（必填），`layers=terrain,water,navmesh`（默认全部）。响应：`{bbox, terrain:{minY, maxY, materialMix:{grass:0.62,…}, walkableAreaM2, slopeHistogram:[…]}, water:{surfaceY, bodies:[{name, type, depth}], flowAt?}, navmesh:{coveredM2, polyCount}}`。

### 2.5 `GET /v1/world/environment`

当前环境解析结果：`{preset, timeOfDayS, sun:{azimuthDeg, elevationDeg, color, intensity}, moon?, sky, fog:{density, color, heightFalloff}, wind:{dirDeg, speedMs, gust}, weather, ocean:{beaufort, significantHeightM}, exposure:{ev, tonemap, whitePoint}}`。

### 2.6 `GET /v1/world/navmesh`

参数：`bbox`（可选）, `format=summary|polygons`。`summary`：`{tiles, polygons, links:[{kind, count}], coveredM2}`；`polygons`：`{polys:[{id, verts:[[x,y,z]…], area, tile, links:[…]}]}`（大区域请用 bbox 分块，或使用 MCP `play.query {query:"nav"}`）。

### 2.7 `GET /v1/world/contacts`

参数：`entity=<uid>`（可选，过滤与该实体相关的接触）, `limit`, `cursor`。响应：`{items:[{a, b, normal:[x,y,z], point:[x,y,z], depth, impulse, material}], total, nextCursor}`。

### 2.8 `GET /v1/feel`

正在测量的手感指标（来自 `feel.report`/`play.measure` 的当前会话样本）。参数：`metrics=lapTime,topSpeed`（可选）。响应：`{samples:[{metric, value, unit, tick, conditions}], active:[names]}`。

### 2.9 `GET /v1/perf`

性能快照。响应：`{frame:{p50Ms, p95Ms, p99Ms, fps}, gpu:{p50Ms, passes:[{name, ms}]}, tick:{p50Ms, p95Ms, systems:[{name, ms, calls}]}, memory:{rssMb, heapJsMb, assetsMb}, draws, triangles, lights}`。数值为最近 120 帧/秒的滚动统计；无渲染会话（`simulate`）时 `frame/gpu` 为 `null`。

### 2.10 `GET /v1/trace`

飞行记录仪查询。参数：`sinceTick`, `untilTick`, `kind=system|script|event|write|spawn|destroy`, `entity`, `system`, `limit`, `cursor`。响应：`{items:[{tick, kind, source, entity?, name, durUs?, data?}], total, nextCursor}`。

### 2.11 `GET /v1/events`

逻辑事件日志（sim-core `EventLog`，与哈希一致）。参数：`sinceTick`, `type`（可重复/逗号）, `entity`, `limit`, `cursor`。响应：`{items:[{tick, seq, type, source, target, data}], total, nextCursor}`。

### 2.12 `GET /v1/ui/tree`

当前 UI 渲染/无障碍树。参数：`screen`（可选，默认全部可见）, `include=stats`（加 `{stats:{nodes, layoutMs, dirtyRebuilds}}`）。响应：`{tree:{id, role, name, text?, bounds:[x,y,w,h], visible, enabled, focused, focusedWithin, states:[…], actions:[…], children:[…]}, stack:[{screen, input}], focus:{id}, stats?}`。

### 2.13 `GET /v1/ui/schema`

UI schema。参数：`component`（可选，单个组件）、`section=components|style|tokens|breakpoints`。响应：`{components:{[name]:{props, events, role}}, styleProperties, tokens, breakpoints}`。

### 2.14 `GET /v1/frame.png`

渲染当前帧为 PNG。参数：`camera=player|free|<uid>|x,y,z:lx,ly,lz:fov`（默认 `player`）, `width`（默认 960，≤ 3840）, `height`, `overlays=colliders,navmesh,triggers,lightRanges,perfHeat,grid`, `backend=auto|gpu|refraster`, `t`（可选：回放到指定 tick 的帧，只读）. 响应：`image/png`；响应头 `Heph-Capture-Id`、`Heph-Backend`、`Heph-Tick`、`Heph-Digest`、`Heph-Capture-Meta`（URL 编码 JSON：`{visible, draws, gpuEstimateMs, camera}`）。

### 2.15 `GET /v1/console`

控制台日志。参数：`since`（序号）, `level=info|warn|error`, `source=script|engine|audio|network`, `limit`, `cursor`。响应：`{items:[{seq, tick, level, source, script?, entity?, file?, line?, col?, message, count?}], total, nextCursor, errorCount}`。重复消息合并计数。

### 2.16 `GET /v1/digests`

摘要查询。参数：`sinceTick`（默认当前−120）, `untilTick`, `system`（可选：带逐系统摘要）, `include=systems`。响应：`{items:[{tick, digest, systems?:{"physics":"ab12…", …}}], current:{tick, digest}}`。

> §2.17–§2.20 为 Web / Three.js / XR 桥接端点（ADR-0008），完整字段与示例见 [agent/06](../agent/06-xr-2d-threejs-agent-tools.md) §5.2–§5.7。

### 2.17 `GET /v1/scene/snapshot`

**项目场景图快照**（按修订寻址，只读）。参数：`scene`（默认起始场景）、`revision`（默认 head）、`include=scene,environment,assets,ui,meta`（默认前三项）、`expand=instances|none`（默认 `instances`）、`format=canonical|flat`、`limit`（默认 5000，最大 20000）、`cursor`。支持 `If-None-Match` → 304。响应：`{ok, schemaVersion, snapshotId, scene, revision, treeHash, sceneHash, coord, doc, assets:[{ref, kind, sha256, bytes, mediaType, url}], meta:{entityCount, truncated, nextCursor}}`。`sceneHash` = blake3(规范 coord ‖ 展开后的规范 doc ‖ 有序 assets)；同一修订必得同一哈希。不含运行态。**与 `POST /v1/snapshot`（§3.4，运行世界状态快照）同名不同物。** 错误：场景/修订不存在 404 `HEPH-IO-NOT-FOUND`；游标跨修订 409 `HEPH-CONFLICT-CURSOR-STALE`。

### 2.18 `GET /v1/scene/delta`

场景增量。参数：`from`（必填：`sceneHash` 或修订）、`to`（默认 head）、`scene`、`format=json|ndjson`、`waitMs`（0–25000，长轮询）、`maxOps`（默认 10000）、`limit`/`cursor`。响应：`{ok, from:{revision, sceneHash}, to:{revision, sceneHash, treeHash}, upToDate, revisionSpan, coalesced, ops:[RFC 6902…], semantic:[…], tombstones, assets:{added, removed, changed}, truncated, nextCursor}`。**不变量**：对 `from` 文档按序应用 `ops` 必得 `to.sceneHash`。`truncated:true` 时客户端必须重拉 §2.17；`from` 超出历史窗口 → 409 `HEPH-CONFLICT-STALE`。

### 2.19 `GET /v1/xr/pose`

读取最近 XR 姿态帧。参数：`xrSessionId?`、`sinceTick?`、`limit?`（默认 1，最大 600）、`detail=summary|full`。响应：`{ok, active, xrSessionId, tick, inputSeq, tracking:{state, sinceTick}, originPose, items:[{tick, head, left, right, hands}], nextCursor}`。无活动会话时返回 `{ok:true, active:false, items:[]}`（不报错，与 `play.query {query:"xr"}` 一致）。

### 2.20 `GET /v1/export/threejs/{jobId}`

查询 Three.js 导出任务（§3.16）。响应：`{ok, jobId, status:"queued"|"running"|"succeeded"|"failed"|"cancelled", progress:{phase:"precheck"|"cook"|"pack"|"verify", pct}, result?:{outDir, files:[{path, bytes, sha256}], manifest:{sceneHash, revision, threeVersion, unsupported, contentHash}, verify?}, error?}`。任务结果保留至 daemon 退出或 1 小时；不存在 → 404 `HEPH-IO-NOT-FOUND`。v1 不提供 `DELETE`。

---

## 3. POST 端点（16）与 WebSocket 端点（1）

### 3.1 `POST /v1/step`

推进模拟。请求：`{ticks?: 1, until?: {expr, maxTicks}, inputs?: [{tick, actions}], emit?: ["events","digests","contacts"], digest?: true}`。响应：`{ok, tick, digest, elapsedMs, stepped, stoppedBy?: "until"|"maxTicks"|"error", events?, digests?, contacts?}`。`until` 的表达式每 tick 求值；`maxTicks` 默认 3600。暂停态或运行态均可调用（运行态下等价于"立即推进 ticks 并暂停"）。

### 3.2 `POST /v1/input`

注入输入帧。请求：`{actions?: {name: value | {value, pressed?}}, key?: "space"|"enter"|…, axis?: [x, y], mouse?: {dx, dy, buttons}, touch?: {id, x, y, down}, xr?: {head?, left?, right?, hands?, buttons?}, holdTicks?: 1, player?: "local"}`。响应：`{ok, tick, inputFrame:{actions, pressed, released, axes}}`。输入进入回放流。动作名未注册 → 422 `HEPH-CONTRACT-UNKNOWN-ACTION`。`xr` 字段等价于 `POST /v1/xr/pose`（§3.15）的单帧注入；无活动 XR 会话 → 409 `HEPH-PLAY-XR-NO-SESSION`。

### 3.3 `POST /v1/capture`

带元数据的捕获。请求：`{camera?, width?, height?, overlays?, backend?, label?, format?: "json"|"png", attachTo?: "evidence"|null, stereo?: "left"|"right"|"sideBySide"|"topBottom"}`（`camera` 另接受 `"xrHead"`）。`format:"json"`（默认）：`{ok, captureId, width, height, tick, digest, backend, stats:{visible, draws, triangles, gpuMs, lights, stereo?:{eye, ipdM, fovDeg:[h,v]}}, pngBase64}`；`format:"png"`：直接返回 PNG 二进制（头同 `/v1/frame.png`）。

### 3.4 `POST /v1/snapshot`

保存快照。请求：`{label?}`。响应：`{ok, snapshotId:"snap_…", tick, digest, bytes, label}`。快照属于当前 play 会话，会话结束即释放。

> 注意：本端点是**运行世界状态快照**（时间旅行/回滚用）；**项目场景图快照**是 `GET /v1/scene/snapshot`（§2.17，按修订寻址、跨会话可读）。v2 可考虑将本端点别名化为 `/v1/world/snapshot`。

### 3.5 `POST /v1/restore`

恢复快照（时间旅行）。请求：`{snapshotId}`。响应：`{ok, tick, digest, entities}`。之后 `step` 从该 tick 继续（回放/回滚缓冲相应重置；`replayDigest` 记录分支点）。

### 3.6 `POST /v1/fork`

把当前世界分叉为一个新 play 会话。请求：`{label?, fromSnapshotId?}`。响应：`{ok, playId, tick, digest, parent:{playId, tick}}`。新会话独立；原会话不受影响。

### 3.7 `POST /v1/scene`

场景操作。请求：`{action: "load"|"unload"|"reset"|"reload", scene?, position?}`。响应：`{ok, tick, digest, scene, entities}`。`reset` 重载起始场景到 tick 0（清空世界与输入队列）；`reload` 从磁盘修订重新读取当前场景（编辑器保存后热重载）。

### 3.8 `POST /v1/entity/{id}/teleport`

瞬移实体。请求：`{pos:[x,y,z], rot?:[x,y,z,w], keepVelocity?: false}`。响应：`{ok, tick, digest, uid, from:[x,y,z]}`。用于调试与场景搭建；记录进 trace（`kind:"write"`）。

### 3.9 `POST /v1/environment`

修改运行中环境（确定性、进哈希）：`{patch:{timeOfDayS?, weather?, wind?:{speedMs, dirDeg}, ocean?:{beaufort}, sun?:{elevationDeg, azimuthDeg}, fog?:{density}}}`。响应：`{ok, tick, digest, environment}`（同 `/v1/world/environment`）。运行时不能改的字段（如 `render.tier`）→ 422。

### 3.10 `POST /v1/time`

时间控制。请求：`{paused?: bool, timeScale?: 0…8}`。响应：`{ok, tick, paused, timeScale}`。`timeScale` 只影响实时播放的推进速度，不改变 `dt` 与确定性；`simulate` 会话忽略。

### 3.11 `POST /v1/raycast`

批量射线查询。请求：`{rays:[{from:[x,y,z], dir:[x,y,z], maxToi?: 100, mask?: ["world","prop"], filter?: "static"|"dynamic"|"all"}]}`（最多 256 条）。响应：`{hits:[[{entity, toi, point:[x,y,z], normal:[x,y,z], surface?}…]…]}`（与 `rays` 等长；无命中为空数组；等距按 `uid` 升序）。

### 3.12 `POST /v1/path`

寻路查询。请求：`{from:[x,y,z] | uid, to:[x,y,z] | uid, agent?:{radius?, height?, maxSlopeDeg?, areaMask?}}`。响应：`{reachable, partial, path:[{x,y,z}…], lengthM, navCost, nearestStart?, nearestEnd?}`。`partial: true` 表示目标不可达但返回了最近的到达点。

### 3.13 `POST /v1/console`

调试控制台命令（仅 play 会话；记录 trace；`release` 导出物中默认不可用）。请求：`{command: "give"|"spawn"|"tp"|"set"|"call"|"god"|"kill", args:[…]}`。示例：`{command:"spawn", args:["prefab/barrel", [3,0,-10]]}`、`{command:"call", args:["ent_d00r7a2b", "interact"]}`、`{command:"set", args:["player.health", 100]}`。响应：`{ok, tick, result}`；未知命令 → 422 `HEPH-CONTRACT-UNKNOWN-COMMAND`。

> §3.14–§3.17 为 Web / Three.js / XR 桥接端点（ADR-0008）。§3.17 是 WebSocket Upgrade（`GET`），为保持与 [agent/06](../agent/06-xr-2d-threejs-agent-tools.md) §8.2 合并清单的编号一致而放在本节；计数时单列为"1 个 WS"。

### 3.14 `POST /v1/bridge/ticket`

为浏览器 WebSocket 签发一次性短时票据（替代把长期 token 放进 URL）。请求：`{bridgeId, origins:[…], topics:["scene"|"runtime"|"xr"|"perf"], mode:"sync"|"interactive"|"mirror", ttlS?: 30}`。响应：`{ok, ticket:"htk_<32hex>", bridgeId, expiresAt, wsUrl:"ws://127.0.0.1:<port>/v1/ws/bridge?ticket=…", protocol:"heph.bridge.v1", topics, singleUse:true}`。规则：`ttlS` 默认 30、最大 120；服务端只存哈希；`hello` 成功即作废；`origins` 必须 ⊆ 桥/策略允许列表（否则 403 `HEPH-POLICY-ORIGIN-DENIED`）；桥未启动 → 409 `HEPH-IO-BRIDGE-DISCONNECTED`（桥生命周期由 MCP `bridge.start`/`bridge.stop` 管理，HTTP 侧只签票与连接）；每桥每 10 s 最多 20 张，超出 429 `HEPH-POLICY-DENIED`。

### 3.15 `POST /v1/xr/pose`

向 XR 会话注入位姿/控制器/手部/按钮帧。请求：`{xrSessionId?, mode?: "inject"|"replace", atTick?, frame? | frames?:[{atTick?, frame}…] | script?:[…]}`（三者互斥；`frames` ≤ 3600 且 `atTick` 严格递增）。`frame = {tracking, head:{pos, rot}, left?/right?:{pose, aim?, input:{trigger, grip, thumbstick, primary, secondary, menu}}, hands?:{left?/right?:{gesture, confidence, joints}}}`。帧在目标 tick 采样前并入该 tick 的 `XRInputFrame`（**进入 digest 与回放**）。响应：`{ok, tick, xrSessionId, inputSeq, appliedFrames, scheduledFrames, tracking, digest}`。错误：无 XR 会话 409 `HEPH-PLAY-XR-NO-SESSION`；会话不匹配/已结束 409 `HEPH-PLAY-XR-SESSION-ENDED`；`atTick` 早于下一 tick、NaN/Inf、外部驱动会话禁止注入 → 422 `HEPH-PLAY-XR-POSE-REJECTED`；未知关节名 422 `HEPH-CONTRACT-UNKNOWN-FIELD`。

### 3.16 `POST /v1/export/threejs`

导出 Three.js 场景包（等价 MCP `threejs.export` 的 HTTP 形态；目标 id `web-threejs`）。请求：`{scenes?:[…], outDir?, format?: "esm"|"umd", include?:["scene","materials","env","lights","animations","behaviours","textures","audioMeta"], embedAssets?: "inline"|"files", threeVersion?, revision?, verify?: "smoke"|"off"}`。响应：10 s 内完成 → 200 `{ok, status:"succeeded", jobId, result}`；否则 202 `{ok, status:"queued"|"running", jobId, statusUrl:"/v1/export/threejs/<jobId>"}`（轮询 §2.20）。`outDir` 越界 → 403 `HEPH-POLICY-DENIED`；与 `export.run` 共享导出预检，不支持特性记入 `unsupported`。确定性构建：同输入同 `sceneHash`/`contentHash`，清单不含时间戳。

### 3.17 `GET /v1/ws/bridge`（WebSocket Upgrade）

实时桥（子协议 `Sec-WebSocket-Protocol: heph.bridge.v1`）。握手校验顺序：① 子协议 ② 认证（`?ticket=` 或非浏览器 Bearer）③ `Origin` 白名单 ④ 桥状态（`maxClients` 默认 4）；失败以 HTTP 401/403/409 在升级前拒绝。消息信封 `{v:1, type, id?, seq?, ack?, ts?, payload}`；四个主题各自独立 `seq`：

| 主题 | 服务端 → 客户端 | 可否合并/丢弃 |
|---|---|---|
| `scene` | `scene.snapshot`（同 §2.17）、`scene.delta`（同 §2.18）、`scene.unchanged` | 否：必须连续，缺口 → 客户端 `resync` |
| `runtime` | `runtime.keyframe`、`runtime.delta`（仅存在 play 会话时） | 是：积压时只保留最新 |
| `xr` | `xr.pose`、`xr.session` | 是：`poseSeq` 可跳号 |
| `perf` | `perf.frame`（≤ 4 Hz） | 是 |

客户端 → 服务端：`hello`、`subscribe`、`ack`、`resync`、`input.frame`（**仅 `interactive` 模式**，等价 §3.2，限 120 帧/s，进入回放并标注 `source:"bridge:<clientId>"`）、`probe.report`（回应 `bridge.verify`）、`ping`。心跳 15 s；关闭码 `1000/1001/1008/1009/1011/1013` 与应用码 `4409`（需重新同步，带新票据重连）。仅回环明文 `ws://`；不解析/执行客户端发来的任何脚本或 HTML。完整消息表见 [agent/06](../agent/06-xr-2d-threejs-agent-tools.md) §5.5。

> 桥接模式与 ADR-0008 令牌范围的对应：`sync`/`mirror` ≙ `stream:read`（只读）；`interactive` ≙ `play:input`（可回传输入帧）。任何模式均无项目写能力。

### 3.18 端点计数总表

| 类别 | 首版 | 新增（ADR-0008） | 合计 |
|---|---|---|---|
| GET | 16（§2.1–§2.16） | 4（§2.17–§2.20） | 20 |
| POST | 13（§3.1–§3.13） | 3（§3.14–§3.16） | 16 |
| WebSocket Upgrade | 0 | 1（§3.17） | 1 |
| **合计（按路径）** | **29** | **8** | **37** |

---

## 4. 非目标（不在 v1 中）

- 不提供项目文件写接口（写走 MCP 工具/CLI 的命令信封；HTTP 的 `/v1/scene {action:"reload"}` 只重读不落盘）。桥接端点同样只读：`/v1/ws/bridge` 只同步已提交的场景/运行态，并在 `interactive` 模式下回传**输入帧**（只影响 play 会话，不产生修订）。
- 不提供证据/修订/租约的 HTTP 端点（由 daemon 本地协议与 MCP/CLI 承担；Phase 2 视需求评估只读的 `/v2/evidence`）。
- 不提供桥生命周期的 HTTP 端点（`bridge.start/stop` 仅 MCP；非 MCP 宿主所需的 `POST /v1/bridge` 留待 v1.1 评估）。
- 不做公网暴露/多租户鉴权；仅回环地址。
- **待定**：快照 `assets[].url` 的资产下载路径（`/v1/assets/{ref}`）尚未计入 37 个端点；实现前二选一——计入 Query API（→ 38），或由 `heph serve` 静态挂载内容寻址目录（不计入端点）。见 [ADR-0008](../adr/0008-xr-spatial-and-threejs-bridge.md) R8。

---

## 5. 验收

- 契约测试：对每个端点做参数化请求（正常/边界/未知字段/无会话/坏 token），断言状态码与错误码。
- 一致性：`GET /v1/entities` 的结果与 `play.query {query:"entities"}` 一致；`POST /v1/step {ticks: 10}` 与 `play.step {ticks: 10}` 后 digest 一致。
- 只读性：任意 GET 后 `digest` 不变。
- 分页头：`Heph-Total`/`Heph-Next-Cursor` 与响应体一致；游标跨修订失效返回 409 `conflict.stale`。
- 场景同步不变量：对随机 100 对修订 `(a,b)`，`snapshot(a)` 应用 `delta(from=a,to=b)` 的规范 JSON 哈希 == `snapshot(b).sceneHash`；`If-None-Match` 命中返回 304 空体。
- 只读性（扩展）：`GET /v1/scene/snapshot`、`/v1/scene/delta`、`/v1/xr/pose` 后会话 digest 与修订号不变。
- WebSocket：握手失败码、票据一次性与过期、Origin 拒绝、`scene.delta` 连续性、`runtime.delta` 合并后 `bridge.verify` 仍收敛、`ack` 流控、`1013` 过慢断开、`4409` 重同步、`input.frame` 仅 `interactive` 生效且被限流。
- XR：注入后下一 tick `GET /v1/xr/pose` 可见且 digest 与未注入时不同（姿态进哈希）；同一 `frames` 批重放两次 digest 相同。
- 导出：`POST /v1/export/threejs` → 轮询至 `succeeded`，产出哈希与 `threejs.export` 工具结果一致。
- 计数断言：`heph-docs-check` 校验本文端点数 = 37（20 GET + 16 POST + 1 WS），与注册表一致。
