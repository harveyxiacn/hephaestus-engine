# kart-demo（3D 载具竞速 · 最小可运行示例 / Tier-0）

本目录是 Hephaestus Engine 的 3D 载具竞速标准示例项目，用来配合阅读：

- [architecture/12-data-and-project-format.md](../../docs/architecture/12-data-and-project-format.md)
- [architecture/06-gameplay-scripting-animation-ai.md](../../docs/architecture/06-gameplay-scripting-animation-ai.md)
- [product/04-multimodal-2d-3d-xr-threejs-scenarios.md](../../docs/product/04-multimodal-2d-3d-xr-threejs-scenarios.md)
- [agent/03-verification-stack.md](../../docs/agent/03-verification-stack.md)

> 所有资产为随仓库的程序化 / 占位数据（Tier-0）：`world/main.world.json` 为平地 + 样条赛道配方，`prefabs/player_kart.prefab.json` 与场景内 `PlayerKart` 同构。schema 以 `docs/specs/schemas/*.json` 为准；`heph.project.json`、`heph.policy.json`、`scenes/main.scene.json`、`tests/*.hephspec.json` 均通过对应的 Draft 2020-12 Schema 校验。

## 文件

| 路径 | 演示内容 |
|---|---|
| `heph.project.json` | 项目清单：模拟参数、渲染档位、网络、层、导出目标与冒烟输入 |
| `heph.policy.json` | 策略：角色、验证门禁、预算、花费上限 |
| `scenes/main.scene.json` | 场景：玩家卡丁车（刚体 + 载具 + 4 车轮）、起点门与终点门（触发器 + 行为） |
| `world/main.world.json` | 最小世界配方：平地 + 约 200 m 样条赛道（z=-20 → z=180）+ 护栏碰撞 |
| `prefabs/player_kart.prefab.json` | 玩家卡丁车预制体：刚体/载具/四轮/行为 + `ChaseCam` 摄像机子实体 |
| `input/actions.json` | 输入动作：`accelerate`、`brake`、`steer`、`drift`、`reset`、`pause` 与三套绑定预设 |
| `behaviours/course_timer.ts` | 行为脚本：`defineBehaviour`、`params`、`state`、`handlers.trigger`、`ctx.debug.watch` |
| `behaviours/player_drive.ts` | 行为脚本：读取输入动作并驱动载具（`ctx.entity.pilot`） |
| `tests/course_timer.hephspec.json` | 可执行规格：输入 → 等待事件 → 断言 → 截图（起点计时、终点停表） |
| `tests/smoke.hephspec.json` | 无头引擎冒烟规格：120 tick 加速 → 过起点门 → 制动 → 断言车速变化 |
| `tests/smoke.inputs.json` | `export.smoke` 引用的 120 tick 满油门输入脚本 |

## 规格要点

- `tests/course_timer.hephspec.json`：沿赛道驶向终点门，断言 `race.state` 与 `race.started` / `race.finished` 事件、成绩落在 8–30 s。
- `tests/smoke.hephspec.json`：`accelerate` 120 tick → `query` 保存 `speed_after_accel` → 等待 `race.state == 'running'` → 断言事件与起点门组件参数 → `brake` 90 tick → 断言 `speed_after_brake < speed_after_accel`。

## 一次完整的 Agent 交互（对应 [agent/01](../../docs/agent/01-agent-protocol.md) §11）

```
project.open
lease {action:"acquire", scopes:["scene:main#ent_f1n2s3h4","file:behaviours/course_timer.ts"], note:"给终点门加计时"}
entity.set {uid:"ent_f1n2s3h4", component:"collider", path:"isTrigger", value:true, ifRevision:N, claims:[c1 spec.passes, c2 check.clean]}
test.run {spec:"tests/course_timer.hephspec.json"}
test.run {spec:"tests/smoke.hephspec.json"}
check.run {profile:"standard"}
export.run {target:"web", verify:"smoke"}
```
