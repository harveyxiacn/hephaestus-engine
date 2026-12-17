# 架构 12 · 数据与项目格式

> 所属：`heph-format`（规范 JSON 读写、补丁）、`heph-schema`（单一类型注册表）、`heph-workspace`（目录、清单、修订、迁移）。
> 【观察】Talos 的项目是文件目录 + JSON 场景/配方/清单（Agent 写文件，编辑器也可读；官方文档称文档页由"源码生成的类型"驱动，有 173 个场景类型、47 个组件、72 个清单条目），见 [appendix-c](../research/appendix/appendix-c-components-types-manifest-script.md)。
> 【设计】Hephaestus 保持**文本优先、Git 友好、人类可读、Agent 可解析**：项目由规范 JSON 文件构成，二进制只存在于内容寻址的 `.heph/` 缓存；同一份类型注册表同时生成 JSON Schema、TS 类型、Rust 类型、文档与 `heph://schema/*` 资源——**契约只有一个来源**。

---

## 1. 项目目录

```
my-game/
├─ heph.project.json            # 清单（唯一必需文件）
├─ heph.policy.json             # 可选：验证/权限/预算/花费/导出策略（见 agent/05）
├─ .hephignore                  # 可选：不进修订/扫描的路径
├─ scenes/
│  ├─ main.scene.json
│  └─ race/
│     ├─ track.scene.json
│     └─ track.scene.revisions/ # 否——历史在 .heph/history/，不散落在源码树
├─ world/
│  ├─ terrain.valley.terrain.json
│  ├─ ocean.coast.ocean.json
│  ├─ roads.kart_track.road.json
│  ├─ parcels.town.parcels.json
│  └─ main.world.json            # 世界配方
├─ behaviours/                   # 行为脚本 *.ts
├─ systems/                      # 系统脚本 *.ts
├─ ui/                           # *.tsx、*.css.json、tokens.json、themes/
├─ audio/                        # *.audioevent.json、*.synth.json、mixer.json、music/*.json
├─ anim/                         # *.animfsm.json、blendtrees、retarget maps
├─ npcs/                         # *.npc.json
├─ materials/                    # *.material.json
├─ shaders/                      # *.shader.wgsl、*.heph.wgsl
├─ vfx/                          # *.vfx.json
├─ prefabs/                      # *.prefab.json
├─ sequences/                    # *.sequence.json
├─ input/actions.json
├─ locales/{en,zh-CN,…}.json
├─ recipes/                      # 世界/聚落/建筑配方 *.world.json、*.settlement.json、*.kit.json
├─ assets/                       # 源资产 + *.import.json + provenance.jsonl
├─ tests/                        # *.hephspec.json、*.hephspec.ts、baselines/
├─ memory/                       # 项目记忆（agent/04）
│  ├─ notes.jsonl
│  ├─ decisions.jsonl
│  └─ failures.jsonl
├─ docs/                         # 项目自己的设计文档（可选）
└─ .heph/                        # 派生数据（可删除重建；不进 Git）
```

- **规范命名**：文件名小写 `snake_case`，扩展名如上行（`<name>.<primary-ext>.<type-ext>.json`）；目录名小写复数。实体/schema 的 `$id` 为 `<type>/<snake_name>`（如 `material/paint_kart_red`、`behaviour/door_locked`）。
- **`.heph/` 布局**：

```
.heph/
├─ work/            # 工作文件（活动修订指针、锁）
├─ history/         # 修订日志：rev-000123.json（不可变）+ index.jsonl（追加，链式哈希）
├─ snapshots/       # 修订对应的文件树快照（内容寻址）
├─ state/           # 当前工作区状态（从最近修订物化；可直接复制为项目文件）
├─ assets/          # 内容寻址资产对象 + index.json + thumbs/
├─ world/           # 世界构建缓存（按配方哈希分目录）
├─ script-cache/    # 编译后的 JS
├─ cache/build/     # 导出烹饪缓存
├─ evidence/        # 证据包：ev_<64hex>.json + 附属截图/回放 .hreplay/日志
├─ replays/         # 回放与录制（.hreplay、.hephrec、.heph.inputs.jsonl）
├─ leases.json      # 租约表（agent/01）
├─ spend/ledger.jsonl
├─ audit/           # 审计日志（链式，agent/05）
├─ tags.json        # export/<name>/<n> 等标签
└─ daemon.json      # 运行中 daemon 的端口/令牌（权限 0600）
```

- **Git 友好**：`.heph/` 进 `.gitignore`；源码树中是物化后的规范 JSON，所以 `git diff` 可读。团队协作推荐把 `.heph/history` 之外的一切纳入 Git；修订日志可选导出为 Git 提交（`heph export-git`，P2）。

---

## 2. 清单（`heph.project.json`）

```json
{
  "formatVersion": 1,
  "id": "com.example.kartdemo",
  "name": "Kart Demo",
  "version": "0.1.0",
  "displayName": "Kart Demo",
  "startScene": "scenes/main.scene.json",
  "sim": {
    "fixedHz": 60,
    "determinism": "strict",
    "simContract": "1",
    "maxTicksPerFrame": 4,
    "physics": { "velocityIterations": 8, "positionIterations": 4, "broadphase": "bvh", "ccd": false }
  },
  "render": { "tier": "S", "antiAliasing": "fxaa", "tonemap": "agx", "shadowCascades": 4, "maxLights": 1024 },
  "net": { "enabled": false, "tickRate": 60, "maxPlayers": 8, "maxRollbackTicks": 8, "messages": [] },
  "player": { "prefab": "prefabs/player_kart.prefab.json", "controller": "vehicle" },
  "layers": { "world": 1, "player": 2, "enemy": 4, "prop": 8, "trigger": 16, "vehicle": 32, "debris": 64, "ghost": 128 },
  "input": "input/actions.json",
  "locales": { "default": "en", "list": ["en", "zh-CN"] },
  "accessibility": { "assists": [] },
  "export": { "targets": ["windows-x64", "web"], "smoke": { "ticks": 120, "inputs": "tests/smoke.inputs.json" } },
  "telemetry": { "crashUpload": "off" },
  "plugins": [],
  "contentHashAlgorithm": "blake3-256"
}
```

- 未知字段：默认**拒绝**（`HEPH-SCHEMA-UNKNOWN-FIELD`，带 pointer 与"是否想写 X"的提示），可用 `$schemaVersion` 做迁移。所有枚举大小写敏感（小写 kebab / camelCase 按 schema）。
- **类型注册表**（`heph-schema`）：每个类型（组件、清单段、配方、材质、行为参数…）在 Rust 中定义一次，带：字段名、类型、默认值、范围、单位、文档、规则码、稳定性标签（`stable | beta | experimental | deprecated`）、是否影响模拟（`sim: true/false`）、权限类别。由它生成：JSON Schema（`specs/schemas/`）、`.d.ts`、`heph://schema/*`、`explain.*` 文本、编辑器检查器 UI。**新增一个组件的 PR 必须同时通过"注册表一致性"CI**（文档、schema、TS 桩全部从注册表生成，不允许手写漂移）。

---

## 3. 场景文件（`*.scene.json`）

```json
{
  "formatVersion": 1,
  "id": "scene/main",
  "name": "Main",
  "entities": [
    {
      "uid": "ent_7k3m9q2a",
      "name": "PlayerKart",
      "parent": null,
      "tags": ["player", "vehicle"],
      "transform": { "pos": [0, 0.35, 12], "rot": [0, 0, 0, 1], "scale": [1, 1, 1] },
      "components": {
        "rigidBody": { "kind": "dynamic", "mass": 180, "lockRot": [false, false, false], "gravityScale": 1.0 },
        "vehicle": { "preset": "kart_drift", "assists": { "abs": 0.6, "traction": 0.5, "stability": 0.4, "steering": 0.5 }, "recovery": { "to": "road", "afterS": 3 } },
        "wheel": { "frontLeft": { "radius": 0.22, "suspensionTravel": 0.18 } }
      }
    },
    {
      "uid": "ent_d00r7a2b",
      "name": "StartGate",
      "parent": null,
      "tags": ["gate"],
      "transform": { "pos": [0, 0, -20], "rot": [0, 0, 0, 1], "scale": [1, 1, 1] },
      "components": {
        "mesh": { "asset": "asset:mesh/gate_arch@9a1b2c3d" },
        "collider": { "shape": "box", "size": [8, 4, 1], "isTrigger": true, "layers": ["trigger"], "mask": ["player", "vehicle"] },
        "behaviour": { "script": "behaviour/course_timer", "params": { "gate": "start" } }
      }
    }
  ],
  "environment": { "preset": "clear_noon", "sun": { "azimuthDeg": 140, "elevationDeg": 48 }, "fog": { "density": 0.0012 } },
  "instances": [ { "prefab": "prefab/tree_pine_a", "at": [[12, 0, -30], [14.5, 0.2, -33]] } ],
  "scatter": [ { "file": "world/foliage.forest.scatter.json", "enabled": true } ],
  "world": "world/main.world.json"
}
```

**规范形式（canonical form）**——写入器保证，读取器宽容（缺省补默认、未知字段报错、多余空白忽略）：

- UTF-8（无 BOM）、LF 换行、两空格缩进、对象键**按固定顺序**输出（`uid`、`name`、`parent`、`tags`、`transform`、`components` 按组件名 ASCII 升序，其余按注册表声明顺序）；数组保持语义顺序；**不重排实体数组**（插入顺序即文件顺序；查询类输出另按 UID 排序）。
- 数值：整数不写小数点；`DF32` 字段写最短十进制往返表示（`-0` 规范化为 `0`）；角度字段名以 `Deg` 结尾（存度，模拟内转弧度——转换在加载时一次完成，确定）。
- 颜色：`"#rrggbb"` 或 `"#rrggbbaa"`（sRGB；线性化在加载时）；引用：资产 `asset:<kind>/<path>@<hash8>`、脚本 `behaviour/<name>`（到 `behaviours/<name>.ts`）、实体 `ent_…`、预制体 `prefab/<name>`、材质 `material/<name>`。
- 缺失的 `parent` = `null`；无组件 = `{}`（不省略空对象，也不写 `null` 组件）。
- **UID 规则**：`ent_` + 8 个 Crockford Base32 小写字符（`0123456789abcdefghjkmnpqrstvwxyz`，40 bit）。`entity.add` 未给 UID 时由 `blake3("uid" ‖ revisionSeq ‖ clientOpId ‖ counter)` 前 5 字节生成——**确定性且与调用顺序无关**；客户端可自带 UID（必须匹配正则且项目内唯一，否则 `HEPH-ENTITY-DUPLICATE-UID` / `HEPH-ENTITY-BAD-UID`）。**UID 永不复用**：删除后的 UID 进入墓碑集（`revision.tombstones`），再添加相同 UID 被拒。`prefab.create` 等可读名字（首字符小写字母，`[a-z][a-z0-9_]*`）。
- **`transform`**：`rot` 是四元数 `[x, y, z, w]`（单位四元数，写入时规范化；`q` 与 `−q` 规范化到 `w ≥ 0`）；缩放限制为非零正数（负缩放用 `flip` 标记，P2）。
- 场景级 `instances`（静态批量实例）与 `scatter`（生成散布引用）是压缩表示；加载时铺开为实体（实例的 UID 由 `blake3(instanceListPath ‖ index)` 确定）。
- **补丁语义**：`scene.patch {ops}` 接受 RFC 6902 JSON Patch 子集（`add/replace/remove/move/copy/test`），路径为 JSON Pointer，根是场景文档；**组件级快捷路径**：`/entities/ent_7k3m9q2a/components/vehicle/assists/abs`（按 UID 寻址，不依赖数组下标——写入器把 UID 路径解析为实际下标后再应用）。`test` 失败 → 整个补丁不应用（`conflict.value`）。`replace` 目标不存在 → 失败（除非 `add`）。禁止修改 `uid`；`remove` 实体时递归删除子实体。

---

## 4. 其他数据文件（摘要）

| 文件 | 根字段 | 说明 |
|---|---|---|
| `*.prefab.json` | `id, name, root: {transform, components, children: [...]}` | 子实体在此为局部 UID（`$0`, `$1`…或 `ent_`），放置时重映射为新 UID 并记录 `prefabRef {asset, localUid}`（实例覆写存于场景实体 `overrides`，或物化为普通实体） |
| `*.material.json` / `*.vfx.json` / `*.animfsm.json` / `*.audioevent.json` / `*.synth.json` / `*.npc.json` / `*.sequence.json` | `id, name, …` | 见各架构文档；均由注册表提供 schema |
| `*.world.json` | `id, seed, layers[], overrides[], tags` | [architecture/05](05-world-generation.md) §6 |
| `*.terrain.json` / `*.ocean.json` / `*.road.json` / `*.parcels.json` / `*.scatter.json` | 见 [architecture/05](05-world-generation.md) | 手工编辑覆盖存于 `*.edits.jsonl`（追加式，可重放） |
| `*.hephspec.json` | `name, scene, setup, steps[], asserts[], artifacts[]` | [agent/03](../agent/03-verification-stack.md) §5 |
| `heph.policy.json` | `permissions, verification, budgets, spend, export, redact` | [agent/05](../agent/05-safety-security-governance.md) |
| `memory/*.jsonl` | 每行一条 `{ts, kind, text, refs, author}` | [agent/04](../agent/04-context-memory-knowledge.md) |
| `locales/*.json` | 扁平 key → 字符串（`{name}` 占位符） | [architecture/07](07-audio-ui-2d-input.md) |

- **配方/数据版本**：每个文件可选 `formatVersion`（整数）；缺省为 `1`；迁移由 `heph migrate` 按 `(type, fromVersion → toVersion)` 的迁移表执行。

---

## 5. 修订模型（与格式的关系）

- 一次成功的写命令产生一个**修订**（`rev-000123.json`）：`{seq, parent, ts, actor, intent, ops, inverseOps, snapshot: treeHash, changedFiles: [{path, before, after}], tombstones, evidence?: ev_id, tags?}`。修订文件包含完整的逆命令（undo 只需读取它）。`index.jsonl` 每行 `{seq, hash, parentHash, prevIndexHash, summary}` 构成链。
- **工作树物化**：最近修订的 `snapshot` 是文件路径 → 内容哈希的映射；`.heph/state/` 是其物化，源码树根目录（项目文件夹本身）也是物化——当 Agent 直接写文件（不在协议内）时，daemon 通过文件监听发现"外部修改"，创建 `kind: "external"` 修订（内容即磁盘结果），保证历史不丢步。
- 二进制资产不进入修订快照文本，只有其哈希进入；对象在 `.heph/assets/objects/`。

---

## 6. 迁移与兼容

- `formatVersion` 只在破坏性变更时递增；新增**可选**字段不递增（默认值补齐）。重命名字段走"读旧名、写新名 + 迁移"两步。
- `heph migrate [--dry-run]` 输出每文件变更并生成迁移修订（`kind: "migrate"`）。
- 向后兼容承诺：引擎 N 能打开 `formatVersion ≤ N` 的项目；`simContract` 变化（[architecture/02](02-deterministic-kernel.md) §9）另有一套语义版本与 `heph replay verify --upgrade` 说明。

---

## 7. 测试与验收

- 往返性质：任意合法场景 → 写出 → 再读 → 规范写出，字节相同（快速检查：200 个 fixture）。
- 属性：JSON Patch 应用后逆补丁恢复原状态哈希；UID 路径解析与数组下标无关（在实体顺序被打乱的等价场景上结果相同）。
- Schema 一致性：注册表 → 生成的 JSON Schema 校验全部 fixture；文档中出现的字段名在注册表中存在（CI grep 检查文档中的反引号标识符，P2）。
- 迁移：每个 `formatVersion` 升级的 fixture 迁移后再校验。
