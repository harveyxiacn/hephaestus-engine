# 架构 03 · 模拟：物理、角色、载具与导航

> 所有内容属于 `sim-core`（`DF32`/`Fix32`/整数，见 [architecture/02](02-deterministic-kernel.md)），除非标注 `cosmetic`。单位：米、千克、秒；Y 向上、右手系、前向 −Z；角度在数据文件中默认弧度（字段名带 `Deg` 的除外）。

---

## 1. 世界与碰撞

### 1.1 形状（`ColliderShape`）

| 形状 | 用途 | 备注 |
|---|---|---|
| `sphere` | 弹丸、道具、关节端点 | 半径 `Fix32` |
| `capsule` | 角色、载具简化、NPC | 轴向 Y；半径 + 高度 |
| `box` | 建筑、道具、触发器 | 半/全尺寸 + 中心偏移 + 旋转 |
| `convexHull` | 动态凸体、石块 | 从网格烘焙，顶点按规范顺序（先排序去重） |
| `trimesh` | 静态场景、地形补片、载具精细外壳（静态） | 仅静态或运动学；BVH 确定性构建 |
| `heightfield` | 地形 | 与 `terrain` 组件共享高度数据；按块采样 |
| `compound` | 多形状刚体 | 子形状固定顺序 |

- **碰撞层**：32 个命名层 + 每实体 `layers: bitmask`、`mask: bitmask`（项目清单 `layers` 映射名称→位）。宽相/窄相只考虑 `(a.layers & b.mask) != 0`。
- **物理材质**：`friction`、`restitution`、`density`（或显式质量）、摩擦/弹性混合模式（默认几何平均）；`PhysicsMaterial` 可被 `collider.material` 覆盖。
- **触发体** `isTrigger`：不产生求解冲量，只产生 `TriggerEnter/Stay/Exit` 事件（事件进入 `EventLog` 并进哈希）。

### 1.2 宽相与窄相

- **宽相**：确定性动态 AABB 树（BVH，静态体集中构建一次）或 sweep-and-prune（按 `EntityId` 排序的轴）。选择由项目 `physics.broadphase` 固定；任何情况下候选对按 `(min(idA,idB), max(idA,idB))` 规范排序后进入窄相。
- **窄相**：球/胶囊/盒/凸包用 GJK + EPA（`DF32`，固定迭代上限），三角网格用双层级 BVH（静态三角的遍历顺序确定）；所有迭代上限固定，不依赖时间预算。
- **接触点**：每次调用产生规范排序的 `Contact { a, b, normal, point, depth, material }` 列表（按 `(a,b)` 然后按规范化的特征 ID 排序）；接触缓存用于热启动，缓存键为特征 ID（不依赖指针）。

### 1.3 查询（对脚本与 Query API 暴露）

| 查询 | 说明 |
|---|---|
| `raycast {from, dir, maxToi, mask, filter}` | 返回最近命中（距离相等时按 `EntityId` 最小）或全部命中；`/v1/raycast` 支持 `{rays:[…]}` 批查询 |
| `shapeCast` / `overlap`（球/盒/胶囊） | 返回按 `EntityId` 排序的命中列表 |
| `contacts {entity}` | 当前接触/重叠列表（`/v1/contacts`） |
| `pointInside`、`support`（结构支撑查询，P2：哪些连接体已失支撑） | 见下 |

查询是**只读函数**，不改变状态，不参与哈希；但同输入必同输出。

### 1.4 触发器与事件

`TriggerEnter/Exit`、`ContactStart/End`（可按冲量阈值过滤）、`JointBreak`（P2）等事件写入 `EventLog`；脚本经 `ctx.events` 订阅；`POST /v1/step` 可在返回里带 `events`。

---

## 2. 刚体求解器

| 项 | 设计 |
|---|---|
| 积分 | 半隐式欧拉：`v += a·dt`（重力 + 力/冲量），`x += v·dt`；旋转用四元数指数映射（`heph-math::quat::integrate`，DF32，规范化） |
| 求解 | 顺序冲量 + 热启动 + Baumgarte/位置修正（split impulse 可选，项目级固定）；每步固定 `velocityIterations = 8`、`positionIterations = 4`（可配上限 16，写进项目 `physics` 并进契约） |
| 岛屿与休眠 | 岛屿按 `EntityId` 升序发现（BFS 邻居按 `EntityId` 排序）；休眠判据基于 `Fix32` 阈值与连续 tick 计数；休眠/唤醒是确定性事件 |
| 关节 | `fixed`、`hinge`（轴、限位、马达）、`slider`、`ball`（锥限位）、`distance`（绳索/弹簧，P2）；anchor 在各自局部坐标；每关节固定迭代顺序（按实体对排序） |
| CCD | 可选（子弹/高速小物体）：保守推进或投机接触，按项目开关；固定子步数 |
| 约束稳定性 | 大量堆叠/链条场景是基准套件的一部分；迭代次数不足导致穿透时给规则警告（`physics-stack-unstable`）而非静默 |
| 确定性要点 | 接触对排序、约束行排序（`(contactIndex, axis)`）、岛屿求解顺序（最小 `EntityId`）、热启动缓存键、浮点运算全部 `DF32` + 显式顺序 |

**质量与惯量**：密度默认 1000 kg/m³（水）；惯量张量由形状解析计算（盒/球/胶囊/凸包标准公式）；`lockAxes` 把对应自由度清零；`planar` 把运动限制在 XZ 平面（2D 玩法与俯视角）。

---

## 3. 角色控制器

- **形状**：竖直胶囊（半径、高度可配）；`kind: first_person | third_person | top_down | side_scroll` 只是默认参数/朝向约定，不改变求解。
- **运动**：`move_and_slide`：期望位移 → 沿接触面滑动（最多 4 次迭代）→ 台阶抬升（`stepHeight`）→ 地面吸附（`snapDistance`）→ 斜面限制（`maxSlopeDeg`，超过则下滑/不可站立）→ 天花板停止。
- **状态**：`grounded`、`groundNormal`、`groundEntity`（随移动平台：记录平台速度补偿）、`velocity`、`crouched`。
- **输入**：`controller.input = script | action_map`；脚本通过 `ctx.controller.move(dir)`/`jump()` 下发意图（意图在 tick 的预更新阶段写入，控制器系统在物理阶段消费）。
- **不包含**：跳跃次数、二段跳、体力、动画——由 `@heph/gameplay` 或项目行为实现（保持内核小而确定）。
- **查询**：脚下探测射线、头顶净空（蹲起检查）走射线/形状查询。

---

## 4. 载具

### 4.1 轮式载具（`vehicle` + `wheel` 组件）

| 子系统 | 设计 |
|---|---|
| 悬挂 | 每个车轮沿车身局部 −Y 射线探测地面：弹簧（刚度 `k`、压缩/回弹阻尼）+ 限位；轮荷 = 弹簧力 + 阻尼力；落地/离地判定 |
| 轮胎 | 简化 Pacejka 类：纵向力随滑移率、侧向力随侧偏角（`tyres.muLong`, `tyres.muLat`，载荷敏感系数、峰值滑移角、刚度、松弛长度可选）；摩擦圆/椭圆合成；表面依赖（`surface` 查询：路面/草地/沙地/冰面/水面 → 摩擦与滚阻系数表，项目可配） |
| 传动 | 发动机扭矩曲线（`rpm → torque`）+ 变速箱档位表（齿比、终传比、换挡转速）+ 差速器（开式/限滑/锁止）；自动或手动离合 |
| 刹车与转向 | 四轮制动扭矩分配、手刹（后轮锁死）；转向角 `maxAngle` 随速度衰减（可配）、阿克曼近似、转向速率限制 |
| 空气动力 | 阻力（`dragArea`）、下压力/升力（前后系数）、空气动力学中心高度 |
| 辅助 | `assists { abs, traction, stability, steering }`：**从第一天实现并由规格测试覆盖**（TCS 降低驱动扭矩、ABS 防抱死、ESC 横摆率修正、转向辅助回正）；未知/无效字段在契约层被拒（对比 Talos 0.8.3 的"文档列了但不生效"） |
| 恢复 | `recovery {to: "road" \| "spawn", afterS: 3}`：翻车/卡住计时后复位到最近路面采样点或出生点；内置行为 `drive_along_road`（0.7 等价的路线跟随）在 `@heph/gameplay` 中 |
| 预设 | `kart_drift`、`kart_grip`、`sedan`、`van`、`truck`（6×4 简化）、`buggy`；预设是普通数据文件，可被项目覆盖 |
| 里程/读表 | 轮速、转速、档位、手刹/倒车、轮胎打滑量 → 供 HUD 与音效（`ctx.entity.vehicle()`，仅读） |

### 4.2 水面与浮力（船）

- **水面采样**：`heph-worldgen::ocean` 的谱参数（若干 `DF32` 正弦/FFT 分量近似，CPU 侧与渲染共享同一谱定义；渲染可以更高分辨率求值但物理只读 CPU 采样）提供 `height(x,z,t)`、`normal(x,z,t)`、`velocity(x,z,t)`；湖泊/河流用 `waterways` 的水位与流向场。
- **`buoyancy` 组件**：一组探针（局部位置 + 半径/体积），每个探针按浸没深度产生浮力（阿基米德 + 阻尼线性/二次 + 角阻尼 + 可选水速耦合）；密度来自 `fluidDensity`。
- **船体推进**：`thruster {pos, dir, maxThrust}` × N、`rudder {pos, bladeArea, maxAngle}`；水中阻力（各向异性 drag：纵向/横向）。
- **`hullMask`**：渲染侧把船体表面以内的水体压低的蒙版（`cosmetic`，但参数在项目文件中）。
- **尾迹/泡沫/飞沫**：`waterWake`/粒子（`cosmetic`）；其"强度"读数可由 `/v1/feel` 与测试断言。
- **性能**：每船 8–16 探针；水采样用缓存网格 + 双线性插值；基准：32 条船 + 16 探针 ≤ 0.5 ms/tick。

### 4.3 飞行器

- **`fixedWing`**：刚体 + 升力/阻力/侧力模型（迎角、侧滑角、动压、舵面效率：副翼/升降舵/方向舵）；失速模型简化；起落架（接地摩擦、弹簧）；推力曲线；`ctx.entity.pilot(controls)` 下发杆量/油门/舵。用于飞行仿真演示（P2/P3）。
- **`multirotor`**：刚体 + N 旋翼（位置、方向、推力系数、电机时间常数）+ 简化飞控（姿态角速率 PID 内环 + 速度/位置外环）；预设 `quad_small`、`hex_cargo`；`ctx.entity.pilot(controls)` 下发油门/横滚/俯仰/偏航（与 fixedWing 同一下发接口）。

### 4.4 次级运动（P2）

- `springBones`：动画后处理，弹簧-阻尼跟随，可选与碰撞体碰撞；确定性（`DF32`，在动画求值阶段，属 sim-core 若影响外观判定/碰撞则入哈希，否则标注 sim-derived）。
- 布料（旗/披风）：简化质点-约束布（P2）；完整布料/软体、破坏、布娃娃按路线图后置（Later）。
- **结构支撑查询**（`ctx.world.support`）：从一组连接边出发，返回已失去通往固定锚点路径的部件（用于"拆支撑→倒塌"脚本），P2。

---

## 5. 导航

| 项 | 设计 |
|---|---|
| 烘焙 | 体素化碰撞几何 + 地形 → 可行走面、区域划分、轮廓简化、凸多边形导航网格；输出 tiled navmesh（块大小可配，块间边缘连接）；`heph nav-bake` 离线烘焙写 `.navbake`（Web 导出必需） |
| 动态障碍 | `navarea { walkable: bool }` 可标记不可行走区域；可移动障碍用局部重烘或"障碍代理"（P2） |
| 链接 | `navlink { to, kind: jump \| drop \| door \| ladder \| swim, bidirectional, radius, hold }`：跳下/跃过/开门/爬梯/游泳（P2 起逐步支持） |
| 寻路 | A* on 多边形图 + 漏斗算法拉直；代价含坡度/表面（路面更快、草地更慢）；查询 `POST /v1/path {from, to, agent:{radius, height, maxSlope, areaMask}}`；返回路径点、总长、部分可达标志 |
| 路径跟随 | `navagent { radius, speed }` 组件：脚本 `ctx.nav.moveTo(point)` / `ctx.nav.stop()`；到达/受阻事件；确定性避障（RVO/ORCA 类，按 `EntityId` 顺序迭代，固定次数） |
| 非玩家运动 | 游泳/飞行导航 P3；飞行单位可直接用转向行为 |

**导航与 PlayAgent 的关系**：`critic.check` 用导航网格做静态可达性（出生点 → 每个 goal 是否有路径）；`critic.play` 用真实控制器走；两者都基于同一 `.navbake`，避免"静态说能到、实际走不到"的分歧（Talos 的 `navmesh coverage` 思路 + 我们的差异：可达性结果写入证据）。

---

## 6. 动画中属于模拟的部分

- 状态机推进（当前状态、时间、过渡权重、参数、事件触发 tick、根运动位移）在 `sim-core` 求值并哈希；关节最终姿势的采样/混合/IK 若影响碰撞或被脚本读取（如命中判定骨骼挂点）也在 sim-core，否则可放 cosmetic。
- 规则：`AnimationSim` 系统写 `AnimState` 与可选 `BoneAttach` 世界变换（`attach` 组件跟随骨骼的挂点，如武器命中盒）；采样姿势不进入哈希（除非项目声明 `anim.hashPose = true`，用于动作游戏回放严格校验）。

---

## 7. 预算、限制与测试

| 项 | 目标/设计上限 |
|---|---|
| tick 预算（strict） | 典型动作场景（200 动态体 + 50 角色 + 2 载具 + 1,000 导航代理）≤ 8 ms（目标硬件：4 核桌面 CPU） |
| 确定性套件场景 | 刚体堆、布娃娃链、角色跑酷、载具碰撞与漂移、船浪、导航群、混合大场景 |
| 规格测试 | `.hephspec` 可断言：实体字段、接触事件、路径结果、触发器事件、载具遥测、`digest` 与 `replay` 一致性 |
| 后续（Later） | 布料/软体、预破碎可回放破坏、布娃娃、运动匹配（Mecanim 式动作库筛选） |

**反模式**：用 `cosmetic` 粒子或音效去"掩盖"物理不一致；在求解器内按时间预算提前退出迭代；让避障/查询依赖哈希表顺序；把可玩逻辑写进动画通知回调以外的地方（通知必须在 sim tick 内确定触发）。
