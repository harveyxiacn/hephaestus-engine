# 附录 B · Talos Engine 0.8.3 Query API 与命令行条目

> 来源同附录 A。Query API 是运行中引擎经本地 HTTP 提供给 Agent 的读取与步进接口；命令行是 `argus` 与 `argus-agent` 两个可执行文件的公开条目。

## B.1 Query API（索引逐条列出 28 条）

| # | 端点 | 官方说明 |
|---|---|---|
| 1 | `GET /console` | The console's commands and its scrollback. |
| 2 | `GET /contacts` |  |
| 3 | `GET /entities` | Still a bare array however it is narrowed; how many matched and where the next page starts are the `x-argus-total` and `x-argus-next-cursor… |
| 4 | `GET /entity/{id}` |  |
| 5 | `GET /environment` | The sky as it resolved, for an agent that wants to know what it is looking at before it decides whether to change it. |
| 6 | `GET /events` |  |
| 7 | `GET /feel` | What an agent that cannot look or listen needs to judge how the game feels: animator state and pose, whether the camera's near plane is ins… |
| 8 | `GET /frame.png` | The cached frame, or `?fresh=1` for one rendered now. |
| 9 | `GET /input` | Where a press goes. |
| 10 | `GET /navmesh` | `GET /navmesh` — `?bounds=` and `?limit=` window it; see `crate::types::NavMeshQuery`. |
| 11 | `GET /perf` |  |
| 12 | `GET /snapshot` |  |
| 13 | `GET /state` | The committed state this server is serving, and what it will take on. |
| 14 | `GET /trace` | The body is the frozen `Vec<FrameDelta>`. |
| 15 | `GET /ui` | An exact read, like `GET /entities`: it takes `?at=` and reports the state it answered at, so an agent that pressed something, waited for t… |
| 16 | `GET /ui/schema` | The machine-readable support table (§3). |
| 17 | `GET /ui/stats` | The UI's cost on the last frame (time, draw calls, quads, texts) and, per screen, layout passes and what last dirtied layout. |
| 18 | `POST /capture` |  |
| 19 | `POST /console` | One line for the developer console. |
| 20 | `POST /entity/{id}/teleport` | Move one entity outright: the same path as a behaviour's `ctx.entity.teleport`, answered after the move is published. |
| 21 | `POST /environment` | A partial sky merged onto the live one. |
| 22 | `POST /input` |  |
| 23 | `POST /path` |  |
| 24 | `POST /raycast` | One ray `{ from, dir, … }`, or several under `{ "rays": ... |
| 25 | `POST /scene` | Switch the running world to another scene of the project. |
| 26 | `POST /snapshot` | Put the world back into a previously captured state. |
| 27 | `POST /step` | : inputs, ticks and an entity read in one call. |
| 28 | `POST /time` |  |

> 官方 Query API 文档页写明共 96 页：上表 28 个端点 + 合集页 `api/query/index.md`（“68 short entries in one file”）。

## B.2 命令行（索引逐条列出 51 条）

| # | 命令 | 官方说明 |
|---|---|---|
| 1 | `argus` | Talos engine: run a game project or scene, and make, check and bake its files. |
| 2 | `argus cook` | Cook a project's textures ahead of time, so a player's machine never compresses one: every model's images (each `.glb`/`.gltf` under the pr… |
| 3 | `argus direct` | Direct a running game's piloted seats with a model: on a slow cadence, read the seats (`GET /pilots`), ask ONE model call for goals for all… |
| 4 | `argus material check` | Check a material's albedo and roughness against measured real surfaces |
| 5 | `argus minimap-bake` | Draw a scene's roads from above into a PNG for a HUD minimap, and write the ground area it shows (`minX`, `minZ`, `maxX`, `maxZ`, the `boun… |
| 6 | `argus nav-bake` | Bake a scene's navmesh to `.navbake` bytes (`World::bake_navmesh`): what a web export writes beside the scene, because the browser build ha… |
| 7 | `argus net-bot` | Load-test bots for a netplay relay: each takes a seat and sends a neutral input every tick, simulating nothing. |
| 8 | `argus net-bridge` | Foreign entities into a netplay session: each stdin line `{"seat": N, "axes": {...}, "held": ...}` becomes seat N's input from the next uns… |
| 9 | `argus net-test` | Test a networked game on this machine in one command: a relay, simulating peers, and every seat's input sent by tick, so a run gives the sa… |
| 10 | `argus plugin` | List, inspect, add and remove the plugins a project loads, attach their behaviours, and run their scripts |
| 11 | `argus plugin add` | Add a plugin to the project, or change its settings when the project already lists it |
| 12 | `argus plugin attach` | Attach one of a listed plugin's behaviours to an entity of a scene (the project's startup scene unless --scene names another). |
| 13 | `argus plugin info` | What a plugin carries, what it may do and the settings it takes |
| 14 | `argus plugin key list` | The plugins and hosts keys are stored for. |
| 15 | `argus plugin key set` | Store a key for a plugin and a host, from a file that holds it. |
| 16 | `argus plugin list` | The installed plugins, and which of them the project lists |
| 17 | `argus plugin pack` | Write a plugin's package: the files its descriptor names, in a new folder, as it is published and installed |
| 18 | `argus plugin remove` | Remove a plugin from the project. |
| 19 | `argus plugin run` | Run one of a plugin's scripts on the Node the engine's tools use, from the working directory, with every argument after the script's name (… |
| 20 | `argus project init` | Make a new project from a template |
| 21 | `argus project migrate` | Report, apply or undo upgrading a project to this engine |
| 22 | `argus relay` | Run a rollback netplay relay (docs/NETCODE.md, "Relay"): it seats peers, keeps the clock and sends every tick's inputs to everyone. |
| 23 | `argus relay-host` | Host worlds: one relay for many rooms, each with its own checker (docs/NETCODE.md, "Hosting worlds"). |
| 24 | `argus relay-pass keygen` | Make a signing key in a file only you can read, and print its public key: the line a relay's --pass-keys file lists. |
| 25 | `argus relay-pass sign` | Sign one pass and write it to a file only you can read, for `run --net-join ... |
| 26 | `argus replay` | Check a `--save-replay` file against its scene, or two recordings against each other, by the per-system state hashes it carries (the desync… |
| 27 | `argus replay diff` | Play recordings A and B (two peers, or one thread count and another) and report where they part: the tick, system, entity and field, with b… |
| 28 | `argus replay inputs` | Turn recordings into an `argus net-test --inputs` file, so every seat of a networked test plays what was recorded: a line only where a seat… |
| 29 | `argus room-host` | Host one room of a game on this machine, for playing it with somebody: `relay-host` for the one world, with a checker and room passes, and… |
| 30 | `argus room-play` | Play a game as several players on this one machine: hosts a room that listens on this machine alone and opens a window a player, side by si… |
| 31 | `argus run` | Load a project or a scene, run it, render a PNG, and optionally keep serving and watching. |
| 32 | `argus scene instance` | Turn groups of identical static mesh entities into instanced meshes |
| 33 | `argus validate` | Validate a scene against the contract and report every violation |
| 34 | `argus vfx` | argus vfx: the subcommands are `report`, `sheet`, `clip`, `diff`, `baseline`, `bake` and `check`; each takes --help |
| 35 | `argus vfx bake` | An effect's gas field run offline to a looping flipbook, a PNG that plays on every renderer as one sprite |
| 36 | `argus vfx baseline` | Store what an effect does now, for `vfx check` to hold it to. |
| 37 | `argus vfx check` | Exit 1 when an effect has moved past --tolerance from its stored baseline, printing each field that moved. |
| 38 | `argus vfx clip` | The effect moving, filmed from a camera that can circle or dolly: frames, and an MP4 when ffmpeg is on the path |
| 39 | `argus vfx diff` | What changed from one effect to another, field by field and in what each does; with --out, a page and pictures |
| 40 | `argus vfx report` | What an effect does, measured with no GPU and no project: its life, sizes on screen, live counts, memory and warnings |
| 41 | `argus vfx sheet` | The effect drawn on a fixed stage at set moments and distances, laid out as one labelled image |
| 42 | `argus-agent` | The Talos agent interface (MCP over stdio) |
| 43 | `argus-agent foliage-preset` | Plant a scene's terrain over an area with a foliage preset: the `foliage.preset` tool, run once. |
| 44 | `argus-agent mcp` | Connect AI tools: `mcp install --for <tool>` |
| 45 | `argus-agent mcp install` | Connect an AI tool to a project in one step: write this agent server into the tool's own MCP config, in its own shape (docs/CONNECT-ANY-AI.… |
| 46 | `argus-agent replay` | Play a recorded assistant session again against a project: the same engine calls that landed a change, as an agent of the same name, with i… |
| 47 | `argus-agent self-info` | Print the Talos export payload appended to this executable, as the launcher's `--info` does. |
| 48 | `argus-agent setup` | Connect a person's own AI client to a project in one step: write the project's `.mcp.json` (what Claude Code reads) with this `argus-agent`… |
| 49 | `argus-agent tool-arguments` | Print what each tool argument means, for the arguments the tool list leaves bare, as JSON by tool and argument. |
| 50 | `argus-agent tools` | Print the tool list as `tools/list` returns it, and stop. |
| 51 | `argus-agent world-new` | Make a world into a playable project (docs/WORLDGEN.md): its terrain from a world spec, the layer materials, a scene with a sun, the player… |

> 另有合集页 `api/cli/index.md`（“10 short entries in one file”）。

