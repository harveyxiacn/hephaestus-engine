# 附录 A · Talos Engine 0.8.3 Agent 工具全目录（144 个工具 / 20 个工具集）

> 来源：`docs.talosengine.ai` 0.8.3 文档索引（`/llms.txt` 的 0.8 版）与 `for-ai/talos-0.8.3-for-ai.md`，抓取于 2026-12-17。工具名保留原文；说明文字来自官方索引原文（英文），个别被索引截断处以 `…` 标注。分析见 [04-talos-agent-surface.md](../04-talos-agent-surface.md)。

**工具总数：144** = 默认清单 42 个 + 通过 `tools.enable` 按需加载的 20 个工具集共 102 个。官方索引的“Agent tools”小节实际只列了 143 个工具（缺 `project.settings.get`，它只出现在 `for-ai` 包与 `release` 工具集里）；本表按 `for-ai` 包的 144 个名称补齐。

## A.1 默认工具清单（42）

| # | 工具 | 官方一句话说明 |
|---|---|---|
| 1 | `activity` | Who works here: the roster (agents, the human, what each does), holds (a human's wins), changes since a cursor, yours. |
| 2 | `behaviour.list` | This project's behaviour modules, with what each says it does. |
| 3 | `behaviour.read` | One project behaviour's source, by name or module name. |
| 4 | `behaviour.write` | editor or disk Write a TypeScript behaviour to scenes/behaviors/<name>.ts beside the scene, landed only if the build's type checker passes… |
| 5 | `build.apply` | Commit external disk edits into a revision and wait for its build (ready/failed). |
| 6 | `build.status` | editor or service Newest revision's build state (editing, building, checking, ready, failed, superseded), lastReady, pendingExternal, and u… |
| 7 | `build.wait` | Block until revisionId (or head) reaches ready, failed, or superseded. |
| 8 | `critic.check` | Deterministic checks of the scene FILE (save editor edits first): unreachable goals, dangling script modules, geometry that cannot be stood… |
| 9 | `critic.check_ui` | UI critic over every screen on the stack across themes, UI scales and locales: text overflow, off-screen or overlapping controls, contrast,… |
| 10 | `critic.play` | The playtester walks each goal entity in order with the real controller: per goal reached, stuck, fell-out, softlock, navmesh coverage. |
| 11 | `editor.click` | Press a control by drawn name: cursor move, press, release over three frames, as a person does. |
| 12 | `editor.controls` | Every control the editor drew last frame, by name, with its rectangle: the names editor.click takes. |
| 13 | `editor.start` | disk (starts an editor) Start an editor on this project and wait for its control endpoint and first build (editor, build.*, play.*, ui.* to… |
| 14 | `entity.add` | editor or disk A new entity in the scene, as one undo step. |
| 15 | `entity.add_behaviour` | editor or disk Attach a behaviour: a script component with module and props, one undo step. |
| 16 | `entity.reparent` | editor or disk Reparent (null: root), keeping world transform unless keepWorld=false; one undo step. |
| 17 | `entity.set_component` | editor or disk Put this component on this entity, replacing any of its type, one undo step. |
| 18 | `example.behaviour` | The smallest compiling behaviour module doing what you describe, from tested fixtures: door, collect, rotate, move, trigger, timer, hud, ca… |
| 19 | `explain.api` | One @argus/api symbol or @argus/gameplay helper: its declaration, doc, import line and the examples that use it. |
| 20 | `explain.component` | A component kind's fields (type, default, values), nested types, rules refusing it, a valid fragment. |
| 21 | `explain.rule` | What a refusal's or finding's code means: severity, trigger, where it points, whether a check offers a fix patch. |
| 22 | `explain.search` | Find what the explain tools and argus:// resources hold, by words: rule and runtime codes, components, API, examples, recipes, docs, UI. |
| 23 | `export.compose` | disk (with a Ready build) Compose the player's native executable from a Ready build (build.status names it). |
| 24 | `notes.append` | Record one thing about THIS project for the next session: a decision, a name, what failed, what a refusal meant. |
| 25 | `notes.read` | What earlier sessions recorded about this project. |
| 26 | `play.capture` | Render a frame of the running game, overlays optional (colliders, navmesh, paths), to out or a temp file, shown to you (max 1024 px) unless… |
| 27 | `play.input` | Press input-map actions through their bound keys, as the player's keyboard does. |
| 28 | `play.query` | Request Play's query API: /entities, /entity/{id}, /world/area, /contacts, /perf, /events, /trace, /frame, /navmesh, /feel, POST /raycast,… |
| 29 | `play.start` | Start Play on the newest ready build (settling recent edits). |
| 30 | `play.step` | Pause Play and advance exactly this many fixed ticks, to reason about a frame rather than watch it. |
| 31 | `play.stop` | End Play; back to authoring, scene and camera as they were. |
| 32 | `play.wait_event` | Block until a matching Play event arrives on /events or timeoutSeconds elapses. |
| 33 | `project.create` | Make a project from a template and take it as this session's: argus.project.json and scenes/main.scene.json only, no editor or service. |
| 34 | `project.open` | Take this project as the session's, which every other tool works on; reports its editor, workspace service, scenes and startup scene. |
| 35 | `revert` | Undo one of your changes as a new revert change. |
| 36 | `scene.list` | Every scene in the project, the open one, and the one a packaged build boots. |
| 37 | `scene.open` | editor or disk Make this the open scene: the editor's Open scene (an unsaved-work prompt may appear; the answer says so), or with no editor… |
| 38 | `scene.patch` | editor or disk An RFC 6902 JSON Patch on the scene, ONE undo step, all or nothing; an invalid result is refused with its contract violation… |
| 39 | `scene.read` | editor or disk The scene as canonical JSON (argus://contract/scene): the workspace service's when one runs (an open editor's unsaved edits… |
| 40 | `tools.enable` | Add toolsets to this session's list. |
| 41 | `ui.screens` | editor or disk The stack bottom-first with each screen's modality, dismissibility, click-through, input context, focus and props; every reg… |
| 42 | `ui.tree` | The live UI tree across the screen stack: per node its stable id (the one to press), role, classes, bounds (logical and device px), state,… |

## A.2 工具集（20）

`tools.enable` 把工具集加入当前会话后，其中的工具才会出现在工具清单里。

| 工具集 | 工具数 | 包含工具 |
|---|---|---|
| `assets` | 11 | `asset.derived`, `asset.fidelity`, `asset.import`, `asset.live`, `asset.place`, `asset.reprocess`, `asset.ruler`, `entity.align`, `entity.fit_proxies`, `project.files`, `rig.inspect` |
| `audio` | 1 | `audio.synth` |
| `buildings` | 8 | `bridge.generate`, `building.generate`, `building.kit`, `dress`, `network.grow`, `parcels.subdivide`, `settlement.generate`, `wall.generate` |
| `dressing` | 2 | `scatter.place`, `spline.mesh` |
| `editor` | 8 | `editor.capture`, `editor.hover`, `editor.key`, `editor.set`, `editor.state`, `editor.type`, `entity.copy`, `entity.paste` |
| `foliage` | 5 | `foliage.generate`, `foliage.preset`, `foliage.preview`, `foliage.species`, `foliage.stats` |
| `kit` | 4 | `kit.check`, `kit.piece`, `kit.sheet`, `kit.validate` |
| `library` | 6 | `library.gate`, `library.generate`, `library.import`, `library.process`, `library.search`, `library.share` |
| `materials` | 4 | `material.compare`, `material.measure`, `material.preview`, `material.write` |
| `measure` | 5 | `play.measure`, `play.roads`, `play.save`, `road.edit`, `road.sample` |
| `music` | 1 | `music.add` |
| `prefabs` | 2 | `prefab`, `prefab.place` |
| `profile` | 7 | `play.desync`, `profile.blame`, `profile.capture`, `profile.diff`, `profile.explain`, `profile.view`, `replay.verify` |
| `release` | 5 | `export.info`, `export.run`, `plugin`, `project.settings.get`, `project.settings.set` |
| `selftest` | 1 | `critic.selftest` |
| `shaders` | 4 | `shader.library`, `shader.measure`, `shader.preview`, `shader.write` |
| `terrain` | 8 | `terrain.apply`, `terrain.create`, `terrain.edit`, `terrain.ops`, `terrain.preview`, `terrain.sample`, `terrain.stack`, `terrain.stats` |
| `ui` | 10 | `ui.activate`, `ui.focus`, `ui.input`, `ui.locale`, `ui.pop`, `ui.push`, `ui.scale`, `ui.schema`, `ui.theme`, `ui.viewport` |
| `vfx` | 6 | `vfx.describe`, `vfx.explain`, `vfx.patch`, `vfx.read`, `vfx.report`, `vfx.sheet` |
| `view` | 4 | `look.apply`, `view.compare`, `view.inspect`, `view.render` |

> 官方 `api/toolsets/` 页给出的启用后 token 估算（14 个工具集）：assets≈1836、buildings≈1017、editor≈1029、foliage≈742、kit≈412、library≈1343、materials≈646、measure≈894、profile≈1079、release≈676、shaders≈499、terrain≈1028、ui≈1396、vfx≈838。其余 6 个（audio、dressing、music、prefabs、selftest、view）只在 `for-ai` 包的工具集列表中列出。

## A.3 全部 144 个工具（按名称排序）

| # | 工具 | 所属 | 官方一句话说明 |
|---|---|---|---|
| 1 | `activity` | default | Who works here: the roster (agents, the human, what each does), holds (a human's wins), changes since a cursor, yours. |
| 2 | `asset.derived` | assets | List project files derived from a scan source SHA-256 (8+ hex prefix): cooked GLBs, kept source, copies in .argus, thumbnail. |
| 3 | `asset.fidelity` | assets | Render a GLB natively against a cutout reference PNG: silhouette IoU, 5-band width error %, saturation/dark-metal check, and red/cyan diff… |
| 4 | `asset.import` | assets | editor or disk Import GLB/FBX (Blender converts FBX), audio (.ogg/.wav/.flac/.mp3), or font (.ttf/.otf) into the project and open scene. |
| 5 | `asset.live` | assets | editor or disk Push a .glb live as live-<name> in the scene (added on first push); a running engine or editor reloads it immediately. |
| 6 | `asset.place` | assets | editor or disk Put a project model into the open scene at the origin, one revision (or undo step): the Content browser's Place, no re-impor… |
| 7 | `asset.reprocess` | assets | Re-cook a scan asset from its kept source with updated scan settings (triangles, levels, texture size, hulls, cuts), one undo step. |
| 8 | `asset.ruler` | assets | Set an imported model's unit scale from two points on it (file space) and their real distance in metres, one undo step. |
| 9 | `audio.synth` | audio | editor or disk Synthesise a WAV audio asset into the project (as asset.import does) with the make-your-own-sounds recipe's synthesiser: a p… |
| 10 | `behaviour.list` | default | This project's behaviour modules, with what each says it does. |
| 11 | `behaviour.read` | default | One project behaviour's source, by name or module name. |
| 12 | `behaviour.write` | default | editor or disk Write a TypeScript behaviour to scenes/behaviors/<name>.ts beside the scene, landed only if the build's type checker passes… |
| 13 | `bridge.generate` | buildings | editor or disk Stone bridge between two points: arches, parapets, end towers. |
| 14 | `build.apply` | default | Commit external disk edits into a revision and wait for its build (ready/failed). |
| 15 | `build.status` | default | editor or service Newest revision's build state (editing, building, checking, ready, failed, superseded), lastReady, pendingExternal, and u… |
| 16 | `build.wait` | default | Block until revisionId (or head) reaches ready, failed, or superseded. |
| 17 | `building.generate` | buildings | editor or disk One building of kit pieces, metres. |
| 18 | `building.kit` | buildings | Read a kit folder, or with none the engine's own (styles, roles, unit); later calls reuse it. |
| 19 | `critic.check` | default | Deterministic checks of the scene FILE (save editor edits first): unreachable goals, dangling script modules, geometry that cannot be stood… |
| 20 | `critic.check_ui` | default | UI critic over every screen on the stack across themes, UI scales and locales: text overflow, off-screen or overlapping controls, contrast,… |
| 21 | `critic.play` | default | The playtester walks each goal entity in order with the real controller: per goal reached, stuck, fell-out, softlock, navmesh coverage. |
| 22 | `critic.selftest` | selftest | Play scripted scenarios headless (argus://docs/agent#self-test-scenarios): press, hold actions, wait for a screen, text or goals. |
| 23 | `dress` | buildings | editor or disk Place kit objects by rule on the terrain: in polygons, along paths, around points; targets may name network or parcels ids. |
| 24 | `editor.capture` | editor | A PNG of the viewport (the game while playing), to a file, shown unless image is false. |
| 25 | `editor.click` | default | Press a control by drawn name: cursor move, press, release over three frames, as a person does. |
| 26 | `editor.controls` | default | Every control the editor drew last frame, by name, with its rectangle: the names editor.click takes. |
| 27 | `editor.hover` | editor | Rest the pointer on a control for some frames, which opens a submenu. |
| 28 | `editor.key` | editor | A key down and up, or one half with "down". |
| 29 | `editor.set` | editor | Set the selection and the hidden, isolated (only these drawn) and locked id lists, as the Outliner does. |
| 30 | `editor.start` | default | disk (starts an editor) Start an editor on this project and wait for its control endpoint and first build (editor, build.*, play.*, ui.* to… |
| 31 | `editor.state` | editor | editor or disk What a person set by hand outside the scene: selection, hidden, isolated, locked ids, camera, prefs; unsaved files, autosave… |
| 32 | `editor.type` | editor | Type text a character at a time, through the keyboard's boundary. |
| 33 | `entity.add` | default | editor or disk A new entity in the scene, as one undo step. |
| 34 | `entity.add_behaviour` | default | editor or disk Attach a behaviour: a script component with module and props, one undo step. |
| 35 | `entity.align` | assets | Align an entity onto 3+ world-space point pairs (rigid or similarity; apply:false measures). |
| 36 | `entity.copy` | editor | editor or disk Entities and descendants as Ctrl+C's clipboard JSON {argusEntities, assets}. |
| 37 | `entity.fit_proxies` | assets | Fit static collision boxes to a mesh entity (floor, walls, world-space regions min, max); adds meshless box-collider entities, one undo ste… |
| 38 | `entity.paste` | editor | editor or disk Add a clip (entity.copy's answer or its clip, or copied text) with fresh ids where it was copied; one undo step. |
| 39 | `entity.reparent` | default | editor or disk Reparent (null: root), keeping world transform unless keepWorld=false; one undo step. |
| 40 | `entity.set_component` | default | editor or disk Put this component on this entity, replacing any of its type, one undo step. |
| 41 | `example.behaviour` | default | The smallest compiling behaviour module doing what you describe, from tested fixtures: door, collect, rotate, move, trigger, timer, hud, ca… |
| 42 | `explain.api` | default | One @argus/api symbol or @argus/gameplay helper: its declaration, doc, import line and the examples that use it. |
| 43 | `explain.component` | default | A component kind's fields (type, default, values), nested types, rules refusing it, a valid fragment. |
| 44 | `explain.rule` | default | What a refusal's or finding's code means: severity, trigger, where it points, whether a check offers a fix patch. |
| 45 | `explain.search` | default | Find what the explain tools and argus:// resources hold, by words: rule and runtime codes, components, API, examples, recipes, docs, UI. |
| 46 | `export.compose` | default | disk (with a Ready build) Compose the player's native executable from a Ready build (build.status names it). |
| 47 | `export.info` | release | A composed executable's payload: scene, engine, source revision, branding, as the launcher's --info prints. |
| 48 | `export.run` | release | disk (starts the game, no window) Start a composed executable offscreen as a player would; answers its screen stack, a first-frame PNG (unl… |
| 49 | `foliage.generate` | foliage | Write or edit a .foliage.json from recipe or template and cook it into .argus/flora/. |
| 50 | `foliage.preset` | foliage | Plant a scene's terrain over an area with a preset as instancedMesh entities; a re-run replaces it. |
| 51 | `foliage.preview` | foliage | PNG contact sheet: a row per variant and age, a column per view. |
| 52 | `foliage.species` | foliage | Species and templates, scored first. |
| 53 | `foliage.stats` | foliage | Triangles per submesh, bounds, collider, cook ms, whether the bake is fresh. |
| 54 | `kit.check` | kit | What a kit can build (houses by roof, wall, fence, bridge) and the roles each still needs; pieces that do not sit in their cell, in metres;… |
| 55 | `kit.piece` | kit | Declare kit pieces from models (the kit file is made on the first call): yaw, offset, scale and size are fitted from each model's bounds an… |
| 56 | `kit.sheet` | kit | What a folder of models holds, 12 a page, pictured with each origin and axes: size, bounds, material names, and the materials a scene puts… |
| 57 | `kit.validate` | kit | A folder of modular models against the kit's grid: sizes off the grid or in the wrong unit, origins off the pivot, open seams, texel densit… |
| 58 | `library.gate` | library | Gate a GLB the user already has and save it. |
| 59 | `library.generate` | library | Answers library candidates first (no provider call): accept:"<id>" takes one; accept:"none" or force:true generates. |
| 60 | `library.import` | library | Copy a gated asset into the project (failed-gate ones are refused); then asset.place. |
| 61 | `library.process` | library | Paid Tripo step on a GLB path or taskId: smart_uv, auto_rig (preset, default mixamo), retopo (faceLimit). |
| 62 | `library.search` | library | Search saved, gated assets before generating; then library.import. |
| 63 | `library.share` | library | publish: gate-passed, attest:true, CC0-1.0 default; a service's assets need policy clearance, then tier and consent:true. |
| 64 | `look.apply` | view | Apply a named look (e.g. |
| 65 | `material.compare` | materials | Draw a material headless on a 4 m panel under key, backlit or dusk light (or take an image) and compare with a reference picture: colour di… |
| 66 | `material.measure` | materials | Mean linear albedo, roughness, metallic, emission in nits, checked against a class (grass, rock, plaster, brick, clay-tile, timber, stone,… |
| 67 | `material.preview` | materials | editor or disk Draw a material on a shape: contact sheet PNG (4 angles x 3 rigs, or contextScene lighting) via editor or warm preview worke… |
| 68 | `material.write` | materials | Check a *.material.json, then save it. |
| 69 | `music.add` | music | editor or disk A paid song on the user's key (music must be on), or with file their Suno download (free), as an audio asset; scene loops it… |
| 70 | `network.grow` | buildings | editor or disk Grow a street network from seeds over the terrain (metres, XZ): a carved road per edge; answers blocks for parcels.subdivide. |
| 71 | `notes.append` | default | Record one thing about THIS project for the next session: a decision, a name, what failed, what a refusal meant. |
| 72 | `notes.read` | default | What earlier sessions recorded about this project. |
| 73 | `parcels.subdivide` | buildings | editor or disk Split a network's blocks (or polygons) into plots and fit kit archetype buildings on the terrain. |
| 74 | `play.capture` | default | Render a frame of the running game, overlays optional (colliders, navmesh, paths), to out or a temp file, shown to you (max 1024 px) unless… |
| 75 | `play.desync` | profile | Where two runs part: on {every} hashes each sim system per tick; compare {ticks} (another run's read with leaves) names the first tick, sys… |
| 76 | `play.input` | default | Press input-map actions through their bound keys, as the player's keyboard does. |
| 77 | `play.measure` | measure | Step Play tick by tick with actions held over chosen ticks, reading entity fields after each: per field first, final, min and max with the… |
| 78 | `play.query` | default | Request Play's query API: /entities, /entity/{id}, /world/area, /contacts, /perf, /events, /trace, /frame, /navmesh, /feel, POST /raycast,… |
| 79 | `play.roads` | measure | Each road entity's centre line in WORLD space: samples {s, pos, tangent, halfWidth, curvature, bankRad}, length, closed, gates in lap order. |
| 80 | `play.save` | measure | Read or change the running game's ctx.save store: set {key: value}, remove keys; answers the store after. |
| 81 | `play.start` | default | Start Play on the newest ready build (settling recent edits). |
| 82 | `play.step` | default | Pause Play and advance exactly this many fixed ticks, to reason about a frame rather than watch it. |
| 83 | `play.stop` | default | End Play; back to authoring, scene and camera as they were. |
| 84 | `play.wait_event` | default | Block until a matching Play event arrives on /events or timeoutSeconds elapses. |
| 85 | `plugin` | release | service, or disk Plugins (argus://docs/plugins): list; info, tools {id}; add {id, set: "k=v", dryRun}; remove {id}; run {id: a tool's name,… |
| 86 | `prefab` | prefabs | editor or disk create {entity, path}: subtree -> prefab file + instance. |
| 87 | `prefab.place` | prefabs | editor or disk Many prefab instances as ONE undo step and revision. |
| 88 | `profile.blame` | profile | Cost by script behaviour, phase, entity, draw group, physics, asset memory or load phase. |
| 89 | `profile.capture` | profile | save the flight recorder's last seconds (action save, reason), list, read one, or export a Perfetto trace (redact hashes script and scene n… |
| 90 | `profile.diff` | profile | Replay a saved capture's run on the edited project (or compare with another capture or the live ring): per-span deltas with a noise band, a… |
| 91 | `profile.explain` | profile | What the running game is bound by, with ranked fixes, each with evidence, a suggested change and estimated saving. |
| 92 | `profile.view` | profile | Profile picture by kind: strip (frame times, spikes marked), timeline (one frame's spans by track), flame (where time went), heat (viewport… |
| 93 | `project.create` | default | Make a project from a template and take it as this session's: argus.project.json and scenes/main.scene.json only, no editor or service. |
| 94 | `project.files` | assets | Every file a revision of this project would hold, with role (scene, behavior, asset, data, settings) and size, 100 a page; prefix and role… |
| 95 | `project.open` | default | Take this project as the session's, which every other tool works on; reports its editor, workspace service, scenes and startup scene. |
| 96 | `project.settings.get` | release | 读取项目清单字段（release 工具集；索引未单列该工具说明，名称取自 for-ai 包） |
| 97 | `project.settings.set` | release | Field edits three-way merged onto the manifest into a revision by the workspace service (needs it running): each {field, expect: the value… |
| 98 | `replay.verify` | profile | Play a --save-replay file on its scene and check its per-system state hashes: ok, or the first tick window and system where the playback pa… |
| 99 | `revert` | default | Undo one of your changes as a new revert change. |
| 100 | `rig.inspect` | assets | editor or disk Measure attached prop bone-to-mesh distance (mm), flag 0.01 cm-scale rigs, and render a 3-view skeleton turnaround PNG. |
| 101 | `road.edit` | measure | Set or remove .road.json fields by dotted path (null removes), e.g. |
| 102 | `road.sample` | measure | Points ON a road's surface from its file, no Play: each s, offset (metres along, metres right) gives WORLD position, normal, bankDeg, strip… |
| 103 | `scatter.place` | dressing | Props, clutter and debris placed by rules over an area, polygon or along paths, on the scene's terrain and meshes, as instancedMesh entitie… |
| 104 | `scene.list` | default | Every scene in the project, the open one, and the one a packaged build boots. |
| 105 | `scene.open` | default | editor or disk Make this the open scene: the editor's Open scene (an unsaved-work prompt may appear; the answer says so), or with no editor… |
| 106 | `scene.patch` | default | editor or disk An RFC 6902 JSON Patch on the scene, ONE undo step, all or nothing; an invalid result is refused with its contract violation… |
| 107 | `scene.read` | default | editor or disk The scene as canonical JSON (argus://contract/scene): the workspace service's when one runs (an open editor's unsaved edits… |
| 108 | `settlement.generate` | buildings | editor or disk A settlement from a recipe (inline or a .settlement.json): network.grow, parcels.subdivide, dress in turn under <id>-net/-pl… |
| 109 | `shader.library` | shaders | What a shader may use: models, functions (the prelude), glsl (a cheat sheet), examples (six shaders). |
| 110 | `shader.measure` | shaders | Static cost, caps met (desktop, web, hd: uncalibrated), derived metadata (usesDerivatives, usesScreenInputs), what HD would downgrade, hd (… |
| 111 | `shader.preview` | shaders | Material contact sheet PNG: 4 angles x 3 times x day/backlit/night. |
| 112 | `shader.write` | shaders | editor or disk Check a *.shader.wgsl, then save it: errors come back as {code, line, col, message, hint}, nothing written. |
| 113 | `spline.mesh` | dressing | A profile (tube, box, ribbon or polygon) swept along paths as one model and mesh entity: cables hung between points, pipes, rails, kerbs, n… |
| 114 | `terrain.apply` | terrain | editor or disk Add ops as ONE change, a whole recipe a call; later ops read earlier ones. |
| 115 | `terrain.create` | terrain | editor or disk A terrain file: empty, a landform (see terrain.ops) or a world (docs/WORLDGEN.md); entity adds its scene entity. |
| 116 | `terrain.edit` | terrain | editor or disk Change one op (set, enabled) or the surface; answers as terrain.apply. |
| 117 | `terrain.ops` | terrain | Stack ops; op: <name> gives fields, defaults, reach, a runnable example. |
| 118 | `terrain.preview` | terrain | A PNG and legend of the terrain; upTo an op id; grid draws coordinates. |
| 119 | `terrain.sample` | terrain | Height, normal, slope, layer and channels at points, in metres. |
| 120 | `terrain.stack` | terrain | editor or disk The stack with each op's cost, layers, channels. |
| 121 | `terrain.stats` | terrain | Heights, land and sea, bands, slopes, walkable %, layers, look. |
| 122 | `tools.enable` | default | Add toolsets to this session's list. |
| 123 | `ui.activate` | ui | editor (test session) Press a node by its ui.tree id, as a click would. |
| 124 | `ui.focus` | ui | editor (test session) Focus a node by id, or move focus one step up, down, left or right: test gamepad and keyboard navigation without eith… |
| 125 | `ui.input` | ui | editor (test session) Pointer, key and navigation events straight into the UI, in the logical pixels of ui.tree's bounds.logical (a node's… |
| 126 | `ui.locale` | ui | Switch the language text keys resolve in, for a screenshot matrix. |
| 127 | `ui.pop` | ui | editor (test session) Pop the top screen, as ctx.ui.pop and the player's Escape do. |
| 128 | `ui.push` | ui | editor (test session) Push a registered screen (ui.screens lists them) with optional props, as ctx.ui.push does, to look at it without a be… |
| 129 | `ui.scale` | ui | Set the player's UI-scale multiplier, 0.5 to 4, for a screenshot matrix. |
| 130 | `ui.schema` | ui | editor or disk Every style property, unit, selector, pseudo-class, role, design token, binding and refusal code the UI supports, from the p… |
| 131 | `ui.screens` | default | editor or disk The stack bottom-first with each screen's modality, dismissibility, click-through, input context, focus and props; every reg… |
| 132 | `ui.theme` | ui | Switch the UI to a theme the project's stylesheets declare, for a screenshot matrix. |
| 133 | `ui.tree` | default | The live UI tree across the screen stack: per node its stable id (the one to press), role, classes, bounds (logical and device px), state,… |
| 134 | `ui.viewport` | ui | Size the engine's surface in device pixels, 64 to 8192 a side, and lay the UI out at it: a screenshot matrix's resolution axis, on one engi… |
| 135 | `vfx.describe` | vfx | Every setting of a *.vfx.json: unit, range, default and what it does to the look. |
| 136 | `vfx.explain` | vfx | Plain reasons from the measurements, each with a fix: nothing alive and why, a short pool, no lift, too faint, under a pixel. |
| 137 | `vfx.patch` | vfx | RFC 6902 ops on a project *.vfx.json, all or nothing; emitters by name (/emitters/@smoke/init/life). |
| 138 | `vfx.read` | vfx | An effect file as written, or a preset's source to copy from; a preset is read-only. |
| 139 | `vfx.report` | vfx | What an effect does, measured with no GPU: live against capacity, dropped spawns, rise and spread, pixel width at distances, lints. |
| 140 | `vfx.sheet` | vfx | Draws an effect on a stage (or contextScene lighting) at set moments and distances into one PNG, with optional param sweep. |
| 141 | `view.compare` | view | Compare a view (image, or eye and target) against a reference picture: SSIM, colour, tone, detail, layout scores and hints. |
| 142 | `view.inspect` | view | editor or disk Live spatial audit via POST /inspect: camera sanity, focus occlusion/ground-gap, filtered topVisible, and tone stats. |
| 143 | `view.render` | view | Offscreen PNG of the scene from eye to target, or with shots a sheet of meta.shots; shown to you, never edits. |
| 144 | `wall.generate` | buildings | editor or disk Town wall (towers, gates) or fence along a path, metres, on terrain. |
