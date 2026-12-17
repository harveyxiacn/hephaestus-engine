# xr-spatial-lab（VR / AR / MR 空间实验室 · 最小可运行示例 / Tier-0）

Hephaestus Engine 的 XR 空间实验室标准示例项目：演示 `xrRig`（头显 + 双手位姿槽）、`xrAnchor` 空间锚点、`xrInteractable` 抓取交互、MR 透视 `passthroughLayer`，以及桌面模拟模式（无头显时用脚本化 pose 确定性回放）。对应剧本 S3（[product/04](../../docs/product/04-multimodal-2d-3d-xr-threejs-scenarios.md) §1.3、§2.3）。

## 快速了解

- 项目清单：`mode: "mr"`、`dimensions: ["3d","vr","ar","mr"]`、`xr: { runtime:"webxr", referenceSpace:"local-floor", passthrough:true, handTracking:true }`、`render.backend: "threejs"`。
- 导出：`targets: ["web","threejs","headless"]`；`export.threejs` 输出 `dist/threejs`（`externalThree: true`，由宿主提供 `three` 避免多实例）。
- 场景单位米、右手系 Y-up、前向 -Z（与 Three.js / WebXR 一致，无轴翻转）；`sim.fixedHz: 60`，`determinism: "strict"`。

## 文件

| 路径 | 演示内容 |
|---|---|
| `heph.project.json` | XR 项目清单：MR 启动模式、多维度、WebXR 配置、Three.js 导出配置与冒烟输入 |
| `heph.policy.json` | 策略：验证门禁（release 含 `xr.comfort`）、XR 预算（90 Hz：`frameMs: 11.1`）、规则覆盖 |
| `scenes/main.scene.json` | 场景：`xrRig` + 头/双手位姿子实体、`xrAnchor`（WallAnchor）、3 个可抓取方块（`xrInteractable` + `primitiveMesh` + `rigidBody` + `collider`）、`passthroughLayer`、`light`、`camera`、桌面/虚拟房间回退几何体 |
| `input/actions.json` | XR 输入动作：`select`、`squeeze`、`teleport`、`turn`、`menu`，含 `xr_controller` / `keyboard_mouse_xr` / `gamepad_xr` 预设 |
| `behaviours/spatial_grab.ts` | 行为脚本：抓取状态机 hover → hold → release(throw)，命中锚点吸附半径时发出 `anchor.placed` |
| `tests/grab_and_release.hephspec.json` | 可执行规格：`xrPose` 注入右手轨迹 → 抓取 → 移动到锚点 → 释放 → 断言事件、组件与舒适度预算 |
| `tests/xr_grab.inputs.json` | 桌面模拟输入脚本（头显/双手轨道 + select 按下/释放事件），同时作为 `export.smoke.inputs` |

## 场景实体

| 实体 | UID | 关键组件 |
|---|---|---|
| `XRRig` | `ent_x2r1g3a5` | `xrRig`（space `localFloor`；head/leftHand/rightHand 指向位姿子实体） |
| `HeadPose` / `LeftHandPose` / `RightHandPose` | `ent_h2a4d6h8` / `ent_w5e4s6t8` / `ent_e7a4s6t8` | 无组件位姿目标，作为 `xrRig` 的 head/leftHand/rightHand |
| `XRCamera` | `ent_c2a4m6e8` | `camera`（perspective，fov 80，active，priority 10） |
| `LabLight` | `ent_k2e4y6a8` | `light`（point，range 10，castsShadow，5600 K） |
| `Table` | `ent_t2a4b6e8` | `primitiveMesh`（box）+ 静态 `rigidBody` + `collider` |
| `Cube_A` / `Cube_B` / `Cube_C` | `ent_c2b4e6a8` / `ent_c2b4e6b8` / `ent_c2b4e6c8` | `primitiveMesh`（0.1 m 方块）+ dynamic `rigidBody`（0.4 kg，CCD）+ `collider` + `xrInteractable`（`actions: ["grab","select"]`，`maxDistance: 0.6`）+ `behaviour/spatial_grab` |
| `WallAnchor` | `ent_a2n4c6h8` | `xrAnchor`（space `world`，`persistent: true`）+ 可见标记 `primitiveMesh` |
| `Passthrough` | `ent_p2a4s6s8` | `passthroughLayer`（underlay / alphaBlend / opacity 0.85） |
| `RoomFloor` / `RoomWall` | `ent_r2m4f6a8` / `ent_r2m4w6a8` | 虚拟房间几何体，VR 与 MR 透视降级时使用 |

## 规格要点

`tests/grab_and_release.hephspec.json`（在桌面模拟 `sim` 下确定性运行）：

1. `xrPose` 移动右手到 `Cube_A` 附近（45 tick）；
2. `input` 按下 `select`，断言 `xr.grab.start` 事件；
3. `xrPose` 移动到 `WallAnchor`（90 tick），释放 `select`；
4. `waitUntil cube.phase == 'release'`，断言 `anchor.placed` 事件、`Cube_A` 的 `xrInteractable.actions` 与 `WallAnchor` 的 `persistent`；
5. `feel` 断言角加速度预算 `peakAngularAccelDegS2 <= 600`，无控制台 error；
6. `capture` 标签 `after_release`（相机 `xrHead`）保留在证据中。

## 真机验证清单（仅 release 档 / 人工验收）

默认 `check.run` 只依赖桌面模拟，不需要头显。真机差异备注：

- **Meta Quest 3**：WebXR `immersive-vr` / `immersive-ar` 均支持；MR 使用 `immersive-ar` + passthrough（可选 `anchors` / `plane-detection` / `hand-tracking`），需 HTTPS 或 localhost。
- **Pico 4 / Pico 4 Ultra**：浏览器对 `anchors` / `plane-detection` 支持因系统版本而异；不可用时 `xrAnchor` 回落为 `world-fixed` 并发出 `xr.passthrough.fallback` 类事件。
- **Apple Vision Pro（Safari）**：WebXR 以 `immersive-ar` 为主（无 `immersive-vr`），空间锚点能力随 visionOS 版本变化；不支持时使用 `RoomFloor`/`RoomWall` 虚拟房间回退。

## 常用命令（设计约定）

```
heph test --project examples/xr-spatial-lab --spec tests/grab_and_release.hephspec.json
heph check --project examples/xr-spatial-lab --profile standard
heph export --project examples/xr-spatial-lab --target threejs
```
