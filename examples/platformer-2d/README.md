# platformer-2d（2D 平台跳跃 · 最小可运行示例 / Tier-0）

Hephaestus Engine 的 2D 平台跳跃标准示例项目：演示 2D 物理（`rigidBody2d` / `collider2d`，XY 平面）、触发器等，以及像素完美正交相机（`camera2d` + Three.js 正交预览）。对应剧本 S2（[product/04](../../docs/product/04-multimodal-2d-3d-xr-threejs-scenarios.md) §1.2、§2.2）。

## 快速了解

- 项目清单：`mode: "2d"`、`dimensions: ["2d"]`、`render.backend: "threejs"`、`sim.fixedHz: 60`、确定性 `strict`。
- 逻辑分辨率 320×180，`pixelsPerUnit: 16`，相机 `orthoHeight: 5.625`、`zoom: 1`、`pixelPerfect: true`（整数缩放，无亚像素抖动）。
- 所有资产为随仓库的 Tier-0 程序化 / 占位引用（`asset:texture/...@hash8`）。

## 文件

| 路径 | 演示内容 |
|---|---|
| `heph.project.json` | 2D 项目清单：`mode:"2d"`、`render.backend:"threejs"`、Three.js 导出与冒烟输入 |
| `heph.policy.json` | 策略：角色、验证门禁、预算（`frameMs: 8`、`packageMb.web: 10`） |
| `scenes/main.scene.json` | 场景：`tilemap2d`、`camera2d`、`sprite2d`、静态地面（`rigidBody2d` static + `collider2d` box）、玩家（dynamic + box）、3 枚触发器硬币（circle + `isTrigger`）与门（静态 + 行为计数） |
| `tilemaps/main.tilemap.json` | 瓦片地图：background / ground（碰撞层）/ objects 三层，16 px 瓦片与最近邻采样 |
| `input/actions.json` | 输入动作：`move_x`、`move_y`、`jump`、`interact`、`pause` 与键盘/手柄/触摸预设 |
| `behaviours/coin_collector.ts` | 行为脚本：`role:"coin"` 触发 `coin.collected`；`role:"door"` 累计计数并在集满后发出 `door.opened` |
| `tests/drop_and_collect.hephspec.json` | 可执行规格：下落着地 → 向右移动 → 触发硬币 → 断言事件/组件/相机配置 |
| `tests/smoke.inputs.json` | `export.smoke` 引用的 120 tick 输入脚本（60 tick 下落 + 60 tick 右移） |

## 场景实体

| 实体 | UID | 关键组件 |
|---|---|---|
| `LevelTilemap` | `ent_t2m4p0a1` | `tilemap2d`（引用 `tilemaps/main.tilemap.json`，`collision: true`） |
| `Ground` | `ent_g2r0n5d7` | `rigidBody2d`（static）+ `collider2d`（box 20×1，layers `world`，mask `player`/`prop`） |
| `Player` | `ent_p2a4y7d1` | `sprite2d` + `rigidBody2d`（dynamic，1 kg，fixedRotation）+ `collider2d`（box 0.75×1） |
| `Camera2D` | `ent_c2am3r4a` | `camera2d`（orthoHeight 5.625，zoom 1，pixelPerfect，pixelsPerUnit 16） |
| `Coin_1..3` | `ent_c0n5m3a1..3` | `sprite2d` + `collider2d`（circle r=0.25，`isTrigger`）+ `behaviour/coin_collector`（role `coin`） |
| `Door` | `ent_d4a6g8e1` | `sprite2d` + `rigidBody2d`（static）+ `collider2d`（box 1×2）+ `behaviour/coin_collector`（role `door`，`requiredCoins: 3`） |

## 输入说明

`input/actions.json` 将水平/垂直移动定义为两个 `axis1` 动作 `move_x` / `move_y`（而非 axis2 数组），这样 `.hephspec` 的 `input` 步骤可以用标量 `hold` 直接驱动：例如 `{ "do": "input", "hold": { "move_x": 1.0 }, "ticks": 90 }`。

## 规格要点

`tests/drop_and_collect.hephspec.json`：

1. `waitUntil player.grounded == true`（最多 240 tick）；
2. 断言地面 `rigidBody2d.kind == "static"`、玩家碰撞体为 `box`；
3. 向右移动 90 tick；
4. `waitUntil coins.collected >= 1`，断言 `coin.collected` 事件与 `Coin_1` 的 `isTrigger == true`；
5. 断言硬币计数在 1–3 之间、`camera2d` 像素完美参数、无控制台 error；
6. `capture` 标签 `after_collect` 保留在证据中。

## 常用命令（设计约定）

```
heph test --project examples/platformer-2d
heph test --project examples/platformer-2d --spec tests/drop_and_collect.hephspec.json
heph check --project examples/platformer-2d --profile standard
heph export --project examples/platformer-2d --target threejs
```
