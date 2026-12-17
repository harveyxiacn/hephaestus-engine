# 架构 07 · 音频、UI、2D、输入与无障碍

> 四个子系统在"模拟 / 表现"边界上的位置各不相同，先给结论：

| 子系统 | 属于 sim-core（进哈希） | 属于 cosmetic / 视图层 |
|---|---|---|
| 音频 | 音频**事件**（何时、何地、何参数触发）由脚本/动画事件确定性产生，写入 `EventLog` | 混音、DSP、3D 衰减、实际出声（无音频设备的 CI 上用 **Null 后端**记录"本应播放什么"） |
| UI | UI **状态**（当前屏幕栈、焦点、输入值、选中项）由 `heph-ui` 状态机确定性推进并哈希 | 布局/绘制/动画/字体光栅化 |
| 2D | 2D 变换、碰撞（物理世界可直接在 XY 平面跑）、瓦片碰撞、2D 触发器 | 精灵排序绘制、光照、后处理 |
| 输入 | 输入设备 → 动作映射的**采样**（每 tick 的 `InputFrame`）进入哈希与回放 | 设备热插拔、震动、光标绘制 |

实现 crate：`heph-audio`、`heph-ui`、`heph-asset`（字体/图片导入）、`heph-sim`（2D 物理复用 3D 求解器 + 平面约束）。

---

## 1. 音频

### 1.1 总线与混音器（`audio.mixer.set`）

- **默认总线图**：`Master → { Music, SFX → { SFX_World, SFX_UI, SFX_Vehicle }, Voice, Ambience }`。项目可在 `audio/mixer.json` 增删总线、改父子关系。
- **效果**：每条总线可挂效果链：增益、声像/平衡、低通/高通、混响（预置算法：房间/大厅/户外/洞穴/水下；可配干湿比与衰减）、延迟、压缩/限制器、失真（用于收音机/坏喇叭）、合唱（可选）。**预置** `presets` 可被事件引用。
- **快照（snapshot）**：一组总线参数的目标值；切换带过渡时间；由脚本 `ctx.audio.setState(name, v)`、游戏状态（暂停/菜单/死亡/水下/失焦）或触发器驱动。内置快照：`default`、`paused`、`menu`、`underwater`、`vehicle_interior`、`deafened`。
- **限幅与响度**：Master 末端真峰值限制器；`audio.measure` 返回总线峰值/RMS/响度（LUFS 近似）与削波计数。

### 1.2 音频事件（`*.audioevent.json`，`audio.event.write`）

一个事件是一张**变化表**，不是单个文件：

```json
{
  "name": "sfx/footstep_grass",
  "bus": "SFX_World",
  "variants": ["sfx/fs_grass_01", "sfx/fs_grass_02", "sfx/fs_grass_03", "sfx/fs_grass_04"],
  "selection": "randomNoRepeat",
  "pitch": { "base": 1.0, "random": [-0.06, 0.06] },
  "gain": { "base": 0.7, "randomDb": [-1.5, 0.0] },
  "maxInstances": 6,
  "cooldownMs": 40,
  "params": ["speed", "surface"],
  "switch": { "param": "surface", "default": "grass", "cases": { "sand": { "variants": ["sfx/fs_sand_01", "sfx/fs_sand_02"] }, "metal": { "variants": ["sfx/fs_metal_01"] } } },
  "curves": { "pitch": [ { "param": "speed", "points": [[0, 0.85], [1, 1.15]] } ] },
  "attenuation": { "minDist": 1.0, "maxDist": 24.0, "curve": "inverse", "spreadDeg": 60 },
  "loop": false
}
```

- **变化表能力**：多随机变体（去重/轮换）、随机音高/增益、曲线（按参数映射音高/增益/低通/音量）、开关（按参数选变体）、序列（按顺序播放，交错随机）、散射（scatter：在音源周围随机位置放置多个音源，用于环境音/鸟鸣/人群）、实例上限与抢占（按优先级 + 距离）。
- **3D 定位**：`at`（实体或坐标）；衰减曲线 + 距离滤波 + 立体/环绕声像；混响区（`reverbZone` 组件或 `audioZone` 体积）；速度多普勒（可选，载具/飞行器）。载具引擎声额外有"转速 → 音高/混合层"预设。
- **循环声**：淡入淡出、相位随机化、交叉淡化防止重叠。
- **参数存储**：全局参数 `ctx.audio.setParam("wetness", 0.8)` 可供所有事件曲线引用（如涉水时脚步变湿声）。

### 1.3 合成与程序化（`audio.synth`）

- 内置单音合成器定义（`*.synth.json`）：振荡器（正弦/方波/锯齿/三角/噪声）→ ADSR 包络 → 滤波（低通/高通/带通 + 包络）→ LFO → 失真/回声 → 输出；用于 8-bit 音效、UI 提示音、程序化车辆引擎声底、门铃等。
- **引擎声合成**：`engineSynth {cylinders, baseFreqRpmCurve, harmonics[], noiseMix}` 由载具转速实时驱动（音频线程），免去录制逐转速循环的资产。
- 合成器在音频线程按实际采样率实时求值；**离线渲染**（`heph audio render`）用于测试并导出 WAV 烘焙到资产库。

### 1.4 音乐层（`audio.music.add`）

- 音乐 = 多条同步循环**层**（`stem`：如 `base`、`perc`、`lead`、`tension`），对齐到**小节/拍**（由 `bpm` 与 `beatsPerBar` 定义，时钟来自模拟时间）；层按参数/状态淡入淡出（探索→战斗→高潮）；支持并列桥段（水平重排）与过渡小节。
- `audio.music.add {name, layers, bpm, beatsPerBar, syncTo: "simTime"}`；脚本 `ctx.audio.setState("music.combat", 1)`。

### 1.5 验证：Null 后端与音频事件日志

- 引擎始终暴露 **Null 音频后端**（`--audio=null` 或 CI 默认）：不输出声音，但把每个 tick 的音频触发（事件名、实体、位置、参数、预估增益）写入 `AudioLog`（与 `EventLog` 同构），可被 `.hephspec` 断言：`expect audio event "sfx/door_open" fired within 0.5s of interact`、`expect no "sfx/footstep" while airborne`、`expect bus "Music" peak ≤ -1 dB`（离线渲染估计）。
- `audio.measure`：离线渲染一段模拟 → 返回各总线响度/峰值、削波、同时发声数峰值、是否存在"静默缺口"（如过场中超过 2 s 无任何声音）、鼠标点击类 UI 事件是否有声音等报告。
- **默认静音策略**：`play.start` 的自动化会话默认静音（`audio: "null"`），避免 CI/服务器噪声；人类交互运行时出声。

---

## 2. UI（Heph UI）

### 2.1 声明方式：TSX + 受限样式

```tsx
// ui/hud.tsx
import { Screen, Panel, Label, Bar, Button, Show } from "@heph/ui";

export default defineScreen("hud", ({ bind }) => (
  <Screen name="hud" layer="hud" input="passive">
    <Panel class="hud-top" safeArea>
      <Label text={bind.string("hud.lap", { lap: "race.lap", total: "race.total" })} />
      <Bar value={bind.expr("player.health / player.maxHealth")} class="hp-bar" />
      <Show when={bind.expr("race.state == 'countdown'")}>
        <Label class="countdown" text={bind.string("hud.countdown")} />
      </Show>
    </Panel>
    <Button id="btn-pause" label={bind.string("hud.pause")} onPress="ui.pause" gamepadFocusable />
  </Screen>
));
```

- **组件集（内置，约 30 个）**：`Screen`、`Panel`、`Label`、`RichText`（子集）、`Image`、`NineSlice`、`Bar`、`Button`、`Toggle`、`Slider`、`Stepper`、`RadioGroup`、`Checkbox`、`Dropdown`、`TextInput`、`List`/`ScrollView`（虚拟化）、`Grid`、`Tabs`、`Dialog`、`Toast`、`Tooltip`、`Crosshair`、`RadialMenu`、`Minimap`（绑定相机/世界）、`WorldLabel` 容器、`Spacer`、`Repeater`（列表数据绑定）、`ScreenStack`。
- **样式子集**：CSS 风格但显式限定——Flexbox（`row/column`、`justify`、`align`、`gap`、`grow`、`wrap`）、尺寸（`px/%/rem/vw/vh`）、`position: relative|absolute` + inset、边距/内边距、边框/圆角/阴影、背景色/图/渐变、文字样式（字体、字号、字重、行高、对齐、截断）、opacity、transform（2D 平移/缩放/旋转）、**容器查询与 `@media` 等价物为内置断点**（`sm/md/lg/xl` + 安全区）、`hover/active/focus/disabled/selected` 状态样式、过渡动画（仅 transform/opacity/颜色；时长与缓动由 token 给定）。**不支持**任意 CSS：解析器拒绝未知属性（报 `HEPH-UI-CSS`，带行/列与建议）。
- **Token 与主题（`ui.theme`）**：`tokens.json`（颜色语义名 `color.bg.surface`、`color.text.primary`、`color.accent`、间距刻度、圆角、字号阶、阴影、时长）；主题 = token 值集合（`theme: "default" | "high_contrast" | "colorblind_deuteranopia" | …`）；组件样式只允许引用 token 或字面量，**禁止硬编码颜色**在 lint 中警告（`ui-hardcoded-color`）。
- **响应式布局**：断点 + 安全区（刘海/手柄提示条）+ `ui.scale`（DPI/字号缩放）+ `ui.viewport`（在指定分辨率/设备姿态下渲染 UI 预览）。

### 2.2 状态与交互模型

- **屏幕栈**：`ScreenStack` 管理 `push/pop/replace`；屏幕属性 `input: "capture" | "passive" | "modal"` 决定是否阻断下层与游戏输入。
- **绑定**：`bind.string(key, vars)`、`bind.expr(expr)`（对实体/游戏状态的只读表达式，白名单函数）、`bind.list(...)`；表达式由 `@heph/expr` 求值，**UI 不直接改游戏状态**，只发事件/意图（`onPress: "ui.pause"` → 行为/系统处理）。
- **焦点与导航**：焦点模型确定（树序 + `focusOrder` + `focusGroup`）；方向键/左摇杆/十字键移动焦点（按几何 + 顺序），确认/取消映射到 `ui.submit`/`ui.cancel`；鼠标/触摸/手柄指针（虚拟光标可选）；焦点环始终可见（token 可配）；**键盘可达性**：所有可交互元素都能用键盘/手柄到达。
- **输入控件**：`TextInput` 弹出系统软键盘（触摸设备）或接收键盘事件；支持 IME（提交/组合态，P2）。
- **驱动**：`heph-ui` 状态机在 tick 内确定性推进（屏幕栈、焦点、文本、滑块值、列表选中）；布局在每帧或状态变化时于视图层计算。

### 2.3 UI 工具（`ui` 包，11 个）

| 工具 | 作用 |
|---|---|
| `ui.schema` | 返回内置组件/属性/样式属性/token 键/断点的机器可读 schema（与 `heph://schema/ui/*` 同源） |
| `ui.screens` | 列出屏幕（文件、名称、层、输入模式、绑定与事件），并管理屏幕级元数据（`action: "list" | "setMeta" | "remove"`）；TSX 源码本身通过统一的文件写入通道写入（见本节末注） |
| `ui.tree` | 返回当前或指定状态下 UI 的渲染树/无障碍树（角色、名称、边界框、状态、焦点） |
| `ui.input` | 向 UI 注入输入（文本、点击坐标、按键、导航方向）；确定性输入帧 |
| `ui.activate` | 激活指定 id/角色的控件（如点击）；`ui.hover`、`ui.focus`（`focus {id}`） |
| `ui.focus` | 查询/设置焦点（当前焦点、可达列表） |
| `ui.theme` | 读取/写入 token 与主题（对比度自动检查） |
| `ui.locale` | 读取/写入翻译表条目（`ui.locale {locale, key, value}`）；列出缺失 key |
| `ui.scale` | 设置模拟的 DPI/字号缩放与断点做布局预览 |
| `ui.viewport` | 以指定分辨率/设备（`desktop_1080p`、`handheld_7in`、`phone_landscape`、`safe_area_inset`）渲染截图 |
| `ui.check` | 运行 UI 批评器，返回结构化问题与证据（见 §2.4） |

> 写入通道说明：UI 的 TSX 源码与样式文件同属"源文件修订"，由 `behaviour.write` 写入（该工具接受 `behaviours/**/*.ts`、`systems/**/*.ts` 与 `ui/**/*.tsx`、`ui/**/*.css.json` 等源码路径），也经由 CLI `heph write`；`ui.*` 工具负责查询、注入输入与验证。

### 2.4 UI 批评器（静态 + 运行时，`ui.check`）

检查项（每条产生带位置的问题对象 + 规则码）：

- **对比度**：文本/背景按 token 计算的 WCAG 对比度（AA 4.5:1，大字/图形 3:1），在所有主题下；
- **可达性**：无标签控件、不可键盘到达、焦点顺序循环/陷阱、仅靠颜色传达信息；
- **布局**：溢出/截断（在 320×180 至 4K 的断点矩阵 + 最长文案 + 200% 字号下）、重叠、安全区侵入、触摸目标 < 44 pt；
- **本地化**：缺失 key、硬编码用户可见文本、文案长度膨胀（伪本地化：加长 40% 的模拟翻译）；
- **文本**：占位符变量缺失、数字/日期格式、超长截断；
- **一致性**：未使用 token 的硬编码颜色、字号不在阶梯上；
- **状态**：空状态/加载状态未定义（列表为空时）、错误状态缺失。

`ui.check {screens?, viewports?, themes?, locales?}` 默认跑完整矩阵并把结果写入证据（`evidence.get` 可取每个问题对应的截图与 DOM 路径）。

---

## 3. 2D 与混合 2D/3D

- **渲染**：独立 2D 通道（在世界之后、UI 之前，或按项目设置全 2D 模式）：精灵（双线性/最近邻像素采样，FFP 像素相机：整数缩放 + 像素对齐）、九宫格、序列帧动画、瓦片地图（方形/等距/六边形，多图层、自动瓦片/地形过渡位掩码）、法线贴图 2D 光照（点/方向灯、阴影投射、可选 2D 全局光照的简化）、Y-sort、视差背景、粒子、拖尾、屏幕震动、逐像素调色板偏移/扫描线/CRT 后处理（token 化的 2D 后处理栈）。
- **物理**：同一 `sim-core` 求解器在平面约束下运行（`planar` 刚体、`Planar` 轴映射到 XY）；2D 碰撞形状 = 同形状的 2D 投影（圆/胶囊/盒/多边形）；`side_scroll` 角色控制器。
- **数据**：`*.tilemap.json`（瓦片集引用、层、碰撞层、规则瓦片/自动瓦片定义、对象层）；瓦片集 = 图集 + 每瓦片碰撞/导航/标签。
- **与 3D 的关系**：2D 游戏与 3D 游戏使用相同项目结构、行为脚本、UI、音频、网络与验证栈；区别只是相机正交、2D 渲染通道与平面物理。

---

## 4. 输入

- **动作（action）**：项目定义 `input/actions.json`：`move`（axis2：WASD/左摇杆）、`look`（axis2：鼠标/右摇杆）、`jump`、`interact`、`fire`、`sprint`、`crouch`、`pause`、UI 导航由系统内置动作提供；动作可带 `deadzone`、`curve`、`holdToSprint` 等修饰。
- **绑定**：每个动作绑定多个来源：键盘键、鼠标键、鼠标轴、手柄按钮/轴/扳机、触摸区域、任意自定义控制器。**`input.configure`** 写绑定；默认预设 `keyboard_mouse`、`gamepad_xbox`、`gamepad_playstation`、`touch_landscape`。
- **采样**：每 tick 开始时引擎把设备状态采样为 `InputFrame`（当前 tick 各动作值 + 按下/释放边沿 + 每玩家绑定）；`InputFrame` 记录进回放/回滚输入；`ctx.input` 读取的是当前帧。
- **重映射与配置档案**：运行时重映射 UI 由内置屏幕提供（P2）；配置存于用户档案（`settings`），不写入项目。
- **触摸**：多个命名触摸区（`ui.touchRegion`：虚拟摇杆、按钮、滑动区、双击区）+ 屏幕控件；按 pointer id 跟踪多指；安全区与左右手布局变体。
- **辅助**：`input.autoAim`（可选）、输入缓冲（`bufferMs` 在角色控制器/积木层实现）、死区、按键重复。
- **回放确定性**：回放文件记录每个 tick 的 `InputFrame`（对设备采样后的结果），所以设备差异不影响回放。

---

## 5. 无障碍

| 能力 | 设计 | 工具/字段 |
|---|---|---|
| 字幕/说明文字 | 音频事件可声明 `caption`（说话人、文本 key、时长）；字幕屏幕内置（位置、字号、背景不透明度、行数） | 音频事件字段 `caption`；`ui.check` 检查缺失字幕的开关键对话 |
| 文本缩放与重排 | `ui.scale` 字号 100–200%；布局在放大后仍无溢出（批评器矩阵覆盖） | `tokens.scale` |
| 色盲/高对比主题 | 内置主题：`high_contrast`、`colorblind_deuteranopia`、`colorblind_protanopia`、`colorblind_tritanopia`；渲染后处理滤色（可选）+ 主题 token 同时调整，确保非仅靠颜色传达 | `ui.theme` |
| 输入重映射/单手/仅键盘 | 全部动作可重映射；UI 全键盘可达；"仅键盘完成游戏"的规格测试模板 | `input.configure` |
| 减少动态 | `reduceMotion` 设置：关闭相机震动、屏幕闪烁、部分过渡动画（token 驱动的过渡时长→0）；**闪烁安全**：任何闪烁频率 > 3 Hz 的视觉效果在 `ui.check`/`check.run` 报 `photosensitivity-risk` | 设置 + `vfx` 检查 |
| 难度/辅助选项 | 项目可声明辅助参数（自动瞄准、无限时间、慢速），由积木/行为读取 `ctx.session.assist("slow_time")` | `heph.project.json` `accessibility.assists[]` |
| 本地化 | `locales/<lang>.json` + 默认 locale；`ui.locale` 增改；伪本地化测试；字体回退（CJK/阿拉伯/西里尔等）与 RTL 布局为 P2（先 LTR + CJK） | `ctx.strings.t` |

---

## 6. 测试与验收

- Null 音频后端事件断言（§1.5）纳入 `test.run` 默认能力；`audio.measure` 的响度/削波/静默缺口进入 `check.run`（`full` 档）。
- UI 批评器矩阵（3 断点 × 3 主题 × 2 locale × 2 缩放）是 `ui.check` 默认；任何 `error` 级问题阻断"完成"声明。
- 输入映射：`test.run` 可模拟 `InputFrame`（按键/轴/触摸）驱动 `play.step`，无需真实设备。
- 2D：refraster 黄金图 + 瓦片碰撞规格 + 像素相机整数缩放断言。
- 性能：UI 每帧布局耗时 ≤ 1 ms（1,000 元素）、音频 CPU ≤ 实时 10%（64 声源 + 8 总线效果）。
