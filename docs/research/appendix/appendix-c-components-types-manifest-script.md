# 附录 C · Talos Engine 0.8.3 场景组件、场景类型、项目清单条目与脚本 API 条目

> 来源同附录 A。组件字段清单来自 `for-ai` 包（`*` 表示必填，字段表按原文照录）；类型 / 清单 / 脚本条目为索引中列出的公开名称与一句话说明。文档页的页面数（如项目清单 89 页）大于索引条目数，是因为包含分组页与索引页。

## C.1 场景组件（47）

| # | 组件 | 字段（`*` 必填） |
|---|---|---|
| 1 | `animator` | `asset*:string, states*:AnimState[], initial*:string, parameters:AnimParam[], events:AnimEvent[], ik:AnimIk[], pelvis:AnimPelvis, footLock:AnimFootLock, lookAt:AnimLookAt, retarget:AnimRetarget, layers:AnimLayer[], rootMotionFrom:string, feet:string[]` |
| 2 | `attach` | `to*:string, bone:string, socket:GripSocket, position:Vec3, rotation:Quat, activeWhile:string, space:AttachSpace` |
| 3 | `audio` | `asset*:string, spatial*:boolean, loop*:boolean, volume*:number, autoplay:boolean, range:number` |
| 4 | `buoyancy` | `probes:BuoyancyProbe[], resolution:number, volumeScale:number, linearDrag:number, quadraticDrag:number, waterVelocity:boolean, angularDrag:number` |
| 5 | `camera` | `kind*:CameraKind, fov*:number, primary:boolean, target:string, distance:number, far:number, projection:CameraProjection, orthoSize:number, pixelsPerUnit:number, pixelSnap:boolean, referenceResolution:unknown[], pixelPerfect:boolean, priority:number, layers:string[], hideLayers:string[], output:CameraOutput, sensor:CameraSensor, viewport:unknown[], texture:CameraTexture, order:number, blendIn:CameraBlend, rig:CameraRigSettings` |
| 6 | `cloud` | `kind:CloudKind, offsetM:Vec2, radiusM:number, heightM:number, anvil:number, seed:number` |
| 7 | `collider` | `shape*:ColliderShape, size:Vec3, radius:number, height:number, center:Vec3, isTrigger:boolean, material:PhysicsMaterial, detail:PhysicsColliderDetail` |
| 8 | `controller` | `kind*:ControllerKind, speed*:number, jump*:number, crouch:boolean, input:ControllerInputMode, inputBasis:ControllerInputBasis, gravity:number, maxFallSpeed:number, accel:number, decel:number, turnRate:number, step:number, ground:ControllerGround, far:ControllerFar, passThrough:string[]` |
| 9 | `decal` | `material*:string, size:Vec3, opacity:number, blend:DecalBlend, priority:integer, angleFadeDeg:Vec2, distanceFadeM:Vec2` |
| 10 | `face` | `blink:number, gaze:number, expression:number, headMotion:number, head:string, eyes:string[], seed:number` |
| 11 | `fixedWing` | `aircraft:string, input:ControllerInputMode, throttle:number, gearDown:boolean, airspeed:number, datum:number` |
| 12 | `foliage` | `prototypes*:FoliagePrototype[], density:number, seed:integer, collisionLayout:InstanceCollisionLayout` |
| 13 | `giVolume` | `size*:Vec3, indirectIntensity*:number, blend:number, mode:GiVolumeMode, probeSpacing:number` |
| 14 | `goal` | `id*:string, labelKey*:string, order:number` |
| 15 | `gradeVolume` | `size:Vec3, unbound:boolean, look*:RenderLook, blend:number, priority:number, weight:number` |
| 16 | `hud` | `element*:HudElement, textKey:string` |
| 17 | `hullMask` | `center:Vec3, halfLength*:number, halfWidth*:number, bowLength:number, bowWidth:number, edgeSoftness:number, capHeight:number, skirtWidth:number, skirtCap:number` |
| 18 | `instancedMesh` | `asset*:string, material:string, materials:object, color:string, castShadow:boolean, receiveShadow:boolean, source*:string, colliderMode:ColliderMode, collisionLayout:InstanceCollisionLayout, customData:string[], cullDistance:number, cellSize:number` |
| 19 | `joint` | `kind*:JointKind, connectedTo:string, anchor:Vec3, connectedAnchor:Vec3, axis:Vec3, limits:Vec2, motor:JointMotor, collideConnected:boolean` |
| 20 | `junction` | `arms*:JunctionArm[], cornerRadiusM:number, stopLines:boolean, keepLeft:boolean, material:PhysicsMaterial` |
| 21 | `label` | `textKey*:string, size*:number, billboard*:boolean` |
| 22 | `light` | `kind*:LightKind, color*:string, intensity*:number, castShadow:boolean, range:number, angle:number, shadowTint:LightShadowTint, indirectIntensity:number` |
| 23 | `lipsync` | `track:string, gain:number` |
| 24 | `mesh` | `asset*:string, material:string, materials:object, color:string, castShadow:boolean, receiveShadow:boolean, colliderMode:ColliderMode, collide:boolean, skeletonOf:string` |
| 25 | `multirotor` | `preset:MultirotorPreset, rotors:MultirotorRotor[], thrustToWeight:number, motorTime:number, dragArea:number, maxTilt:number, maxRate:number, maxYawRate:number, maxSpeed:number, maxClimb:number, maxDescent:number, endurance:number, mode:MultirotorMode, input:ControllerInputMode, propellers:string[]` |
| 26 | `navagent` | `radius*:number, speed*:number` |
| 27 | `navarea` | `walkable*:boolean` |
| 28 | `navlink` | `to*:Vec3, kind*:NavLinkKind, bidirectional:boolean, action:string, radius:number, hold:number` |
| 29 | `particles` | `preset:ParticlePreset, rate:number, color:string, material:string, class:string, effect:string, params:object` |
| 30 | `rigidbody` | `kind*:BodyKind, mass:number, friction:number, restitution:number, ccd:boolean, lockAxes:LockAxes, planar:boolean, dragAreaM2:number` |
| 31 | `road` | `source*:string, material:PhysicsMaterial, barrierMaterial:PhysicsMaterial` |
| 32 | `script` | `module*:string, props:object` |
| 33 | `spawn` | `for*:string, player:integer, dormantUntilSeated:boolean` |
| 34 | `splat` | `asset*:string, radianceNits:number, visible:boolean, axes:SplatAxes` |
| 35 | `springBones` | `chains*:SpringChain[], colliders:SpringCollider[]` |
| 36 | `sprite` | `frames*:SpriteFrame[], animations:SpriteAnimation[], animation:string, pixelsPerMetre:number, billboard:SpriteBillboard, anchor:Vec2, sortLayer:number, order:number, flipX:boolean, flipY:boolean, color:string, opacity:number, alphaCutoff:number, filter:SpriteFilter, lit:boolean, emissive:string, visible:boolean, groundShadow:SpriteGroundShadow` |
| 37 | `terrain` | `source*:string, render:TerrainRenderMode, collision:TerrainCollisionMode, nav:boolean, groundCover:TerrainGroundCover, horizon:boolean` |
| 38 | `terrainmod` | `terrain:string, priority:integer, op*:TerrainOp` |
| 39 | `tilemap` | `tileset*:TilemapTileset, legend*:object, layers*:TilemapLayer[], cellSize:Vec2, alphaCutoff:number, filter:SpriteFilter, lit:boolean` |
| 40 | `trigger` | `event*:string, once:boolean` |
| 41 | `uiPanel` | `screen*:string, props:object, size*:Vec2, pixels:Vec2, lit:boolean, input:boolean` |
| 42 | `vehicle` | `preset:string, model:VehicleModel, chassis:VehicleChassis, wheels:string[], drivetrain:VehicleDrivetrain, brakes:VehicleBrakes, tyres:VehicleTyres, aero:VehicleAero, assists:VehicleAssists, steering:VehicleSteering, drift:VehicleDrift, handling:VehicleHandling, recovery:VehicleRecovery, contact:VehicleContact, offRoad:VehicleOffRoad, water:VehicleWater, input:ControllerInputMode` |
| 43 | `water` | `size*:Vec2, shape:WaterShape, windMps:number, windDirectionRad:number, seed:number, priority:number, look:LakeLook` |
| 44 | `waterWake` | `strength:number, halfLength:number, halfWidth:number, draft:number, armFoam:number, trailFoam:number, fillFoam:number, trailWidth:number, trailGrowth:number, trailMaxWidth:number, armLife:number, trailLife:number, fillLife:number, solve:WaterWakeSolve` |
| 45 | `waterways` | `terrain:string, rivers:boolean, waterfalls:boolean, lakes:boolean, look:WaterwaysLook, roughness:number, flowScale:number, foam:number, mist:number, overrides:WaterwaysOverride[]` |
| 46 | `wheel` | `radius:number, width:number, suspension:VehicleSuspension, tyre:VehicleTyres, inertia:number, steerable:number, driven:number, braked:number, handbrake:boolean, visuals:string[]` |
| 47 | `xrOrigin` | `mode:XrTrackingMode, eyeHeight:number` |

## C.2 场景类型（173）

| # | 类型 | 官方一句话说明 |
|---|---|---|
| 1 | `Aabb` |  |
| 2 | `AnimEvent` |  |
| 3 | `AnimFootLock` | Planted feet stay where they land. |
| 4 | `AnimIk` |  |
| 5 | `AnimLayer` | A playback layer over the animator's state machine, on the masked bones: an upper-body action over locomotion, or an additive lean. |
| 6 | `AnimLookAt` |  |
| 7 | `AnimLookAtLimits` |  |
| 8 | `AnimOnce` |  |
| 9 | `AnimParam` |  |
| 10 | `AnimParamSource` | A fact the engine already has, written into this parameter every tick before the animator samples. |
| 11 | `AnimPelvis` |  |
| 12 | `AnimRetarget` |  |
| 13 | `AnimSpeedParam` |  |
| 14 | `AnimState` |  |
| 15 | `AnimTransition` |  |
| 16 | `AssetImport` |  |
| 17 | `AssetProvenance` |  |
| 18 | `AssetRef` |  |
| 19 | `AssetSkeleton` |  |
| 20 | `AudioAsset` |  |
| 21 | `AudioBus` |  |
| 22 | `AudioBusState` |  |
| 23 | `AudioEffects` |  |
| 24 | `AudioEvent` | A sound event: what a script starts by name with `ctx.audio.event`, and what it sounds like as data (layers, containers, parameters, limits… |
| 25 | `AudioEventCase` | One case of a `switch` layer: the clip from `from` up to the next case's `from`. |
| 26 | `AudioEventChoice` | One clip a `random` layer may pick, with its share of the picks. |
| 27 | `AudioEventCurve` | Volume or pitch along one event parameter: piecewise-linear between `value, output` points. |
| 28 | `AudioEventLayer` | One layer of a sound event: exactly one of `asset`, `random`, `sequence` or `switch`, with its volume, pitch, curves and variation. |
| 29 | `AudioEventParam` | A sound event's named input, which scripts move with `ctx.audio.setParam` and curves and switches read. |
| 30 | `AudioEventScatter` | Plays a layer again and again at random times and places around the instance: rain, birds, distant gunfire. |
| 31 | `AudioEventSwitch` | A layer that plays the case for a parameter's value when it starts: footsteps by surface. |
| 32 | `AudioLayer` |  |
| 33 | `AudioMusic` |  |
| 34 | `AudioSnapshot` |  |
| 35 | `BlendPoint` |  |
| 36 | `BlendTree` |  |
| 37 | `BuoyancyProbe` | One cell of a floating body's hull: its centre in the body's local space, its volume and its height. |
| 38 | `CameraBlend` |  |
| 39 | `CameraRigSettings` |  |
| 40 | `CameraSensor` | A sensor look: a thermal camera (hot-tagged entities bright or dark, the rest from the scene's brightness, with contrast and noise; `hotTag… |
| 41 | `CameraSensorIr` | A thermal camera's band, detector, lens, noise, AGC, detail enhancement and polarity. |
| 42 | `CameraSensorNight` | A night-vision tube's gain, IR illuminator, eyepiece, halos, scintillation and blur. |
| 43 | `CameraTexture` | What an `output: "texture"` camera draws into: its size in pixels, how many pictures a second, whether it is mirrored, and how near the scr… |
| 44 | `CloudForms` | What a sculpted cloud layer is built of: how much deck, how many cumulus and towers, how tall, how many anvils, how lumpy, and the seed tha… |
| 45 | `ControllerFar` | Crowd level of detail for a controller: with no player within `beyond` metres it moves and animates only every `every` ticks, each step as… |
| 46 | `ControllerGround` | A controller's ground rules: the steepest slope it walks, how far a floor may drop away before it falls, and how much a climb up steep grou… |
| 47 | `DecalBlend` | How much of each surface channel a decal writes, 0..1; 0 keeps the surface's own. |
| 48 | `Entity` |  |
| 49 | `FoliagePrototype` | One kind of plant in a foliage layer: the `instancedMesh` child that holds its instances and how a brush places them. |
| 50 | `GeoPoint` | A latitude and longitude in degrees on the WGS84 ellipsoid. |
| 51 | `Georeference` | Where the scene is on the earth. |
| 52 | `HudLayout` |  |
| 53 | `InputAction` |  |
| 54 | `JointMotor` |  |
| 55 | `JunctionArm` | One road meeting a junction: `{ road, end }` for a road that ends there, `{ road, atS }` for one that passes through. |
| 56 | `LakeLook` | A lake or pond's look: render only, never part of a replay or a physics hash. |
| 57 | `LayerDef` |  |
| 58 | `LightShadowTint` | A directional light's shadow tint: the share of the sun, in a colour of its own, that a surface in its shadow still receives, so shadows li… |
| 59 | `LockAxes` |  |
| 60 | `MultirotorRotor` | One rotor of a multirotor: its hub in the body's local space and its spin direction. |
| 61 | `NavAgentBody` | The body a scene's navmesh is built for (`meta.nav.agent`): radius, height, step and slope limit, each one left out taken from the player's… |
| 62 | `NavAutoLinks` |  |
| 63 | `OceanBathymetry` | The ground under the sea, as a 16-bit height raster. |
| 64 | `OceanLook` | The sea's look: render only, never part of a replay or a physics hash. |
| 65 | `OceanShore` | Shoreline controls: shoaling and the breaker index shape the waves the CPU sea sees; the rest are render only. |
| 66 | `OceanWaveLayer` | One layer of the sea: a fully developed wind sea or a swell train, with a direction and a spread. |
| 67 | `OceanWaveMask` | A painted scale on the waves over a world rectangle (a calm harbour, a rough patch). |
| 68 | `OceanWeatherKey` | A sea state at a moment of simulation time, as a Beaufort force or explicit layers. |
| 69 | `PhysicsMaterial` | What a collider is made of: its friction, its bounce and, for a character standing on it, how steep it may be before it is slid down. |
| 70 | `PhysicsQualityOverrides` |  |
| 71 | `PhysicsSleep` |  |
| 72 | `PrefabInstance` |  |
| 73 | `RenderAo` | Optional contact ambient occlusion on the standard renderer: darkens the scene where surfaces meet (a prop on the ground, a wall's foot, a… |
| 74 | `RenderBloom` | Optional bloom on the standard renderer: a soft glow around bright pixels (emissive surfaces, the sun on metal). |
| 75 | `RenderDepthOfField` | Optional depth of field on the standard renderer: what is nearer or farther than the focus blurs, as through a real lens (a tilted camera o… |
| 76 | `RenderExposureAdaptation` | Partial adaptation of HD's auto exposure: how far a dark scene is brightened. |
| 77 | `RenderLens` | HD's lens flare: ghosts and a halo from the frame's bright sources, and a streak through the sun. |
| 78 | `RenderLocalExposure` | HD's local exposure: pulls bright regions and lifts dark ones so a sky and a room read in one view. |
| 79 | `RenderLook` | The scene's colour grade: a look preset and overrides on top of it. |
| 80 | `RenderLookHueSaturation` | Saturation by hue (a hue-versus-saturation curve): each field multiplies the colour of pixels of that hue, 0..2 (0 greys it out, 1 leaves i… |
| 81 | `RenderLookLut` | A 3D colour LUT (.cube) with its blend and the space it maps. |
| 82 | `RenderLookRange` | Contrast and saturation for one tonal range, multipliers of the look's own contrast and saturation. |
| 83 | `RenderLookRanges` | Contrast and saturation per tonal range (shadows, midtones and highlights colour correction): a pixel's range comes from its exposed scene-… |
| 84 | `RenderLookWheel` | A colour wheel: a hue, how far toward it (amount) and a brightness (luminance). |
| 85 | `RenderScreenEffect` | One full-screen effect of a scene: a `kind: post` shader and the values for its params and textures. |
| 86 | `RenderSunShafts` | HD's sun shafts: the frame's bright pixels near the sun on screen, smeared away from the sun, so leaves or a roof's edge in front of the br… |
| 87 | `ScanCut` |  |
| 88 | `ScanRuler` |  |
| 89 | `ScanSettings` |  |
| 90 | `Scene` |  |
| 91 | `Scene types (small pages)` | 114 short entries in one file. |
| 92 | `SceneAir` | The scene's air: its density (the buoyancy of bodies out of the water) and its wind (what their dry probes are dragged against). |
| 93 | `SceneAudio` |  |
| 94 | `SceneBackdrop` | A stylised backdrop drawn in the standard renderer's sky pass: cel clouds and distant ridges, no geometry. |
| 95 | `SceneBackdropClouds` | Flat cel clouds on the sky: one lit tone, one shadow tone, a hard edge. |
| 96 | `SceneBackdropRidge` | One distant silhouette layer around the whole horizon, drawn on the sky (never in front of the world). |
| 97 | `SceneBudgets` |  |
| 98 | `SceneEnvironment` |  |
| 99 | `SceneFog` |  |
| 100 | `SceneFogHd` |  |
| 101 | `SceneFogHdVolumetric` | HD's volumetric fog: how many lamps it sees through their shadows, how far it reaches, how much of the previous frame it keeps and its sun… |
| 102 | `SceneGi` | The scene's global controls of HD's ray-traced GI (`meta.environment.gi`). |
| 103 | `SceneInput` |  |
| 104 | `SceneMeta` |  |
| 105 | `SceneNav` |  |
| 106 | `SceneNetplay` | How a networked session draws other players and the corrections a rollback makes, and which NPCs a machine predicts. |
| 107 | `SceneOcean` | The scene's sea: one unbounded ocean at `seaLevel`. |
| 108 | `SceneOutliner` |  |
| 109 | `ScenePhysics` | Physics quality: a preset plus per-field overrides. |
| 110 | `ScenePlayers` | Local players: how many seats, how devices take them, and who the keyboard belongs to. |
| 111 | `SceneRender` |  |
| 112 | `SceneRipples` | Small waves on the water around the camera (HD): rings run out where a floating body, a splash, an effect or a script (`ctx.water.poke`) to… |
| 113 | `SceneSky` |  |
| 114 | `SceneThermal` | Air, sky and every material's surface temperature and emissivity in the infrared. |
| 115 | `SceneTurbulence` | The wind's continuous turbulence: a von Kármán or Dryden field carried with the wind, scaled by height as MIL-F-8785C. |
| 116 | `SceneUi` | The game UI this scene asks for. |
| 117 | `SceneWeather` | How hard it is raining and how wet that has left the ground, for a vehicle's tyres: the wetness follows the rain over wetTime and dryTime (… |
| 118 | `SceneWind` | The scene's wind: a steady speed along a bearing with a height profile, seeded gusts and turbulence, optionally shaped by the ground; a pur… |
| 119 | `Shot` | One shot of a timeline: a move, where it looks, a field of view, and how it blends in from the previous shot. |
| 120 | `ShotKey` | One keyframe of a path shot: a time, an eye position, and optionally a field of view and an ease. |
| 121 | `ShotPoint` | Where a shot looks, or what an orbit circles: a world point or an entity (read every sample), plus an offset. |
| 122 | `ShotTimeline` | Cinematic camera shots as data, played on sim time so recordings are reproducible. |
| 123 | `SkyAtmosphere` |  |
| 124 | `SkyAurora` | Northern lights of an atmosphere sky (HD): brightness, colours, drift, direction and spread. |
| 125 | `SkyBackground` | What the sky looks like behind the scene, apart from what it lights: the standard renderer draws these colours in place of the sky's own dr… |
| 126 | `SkyClouds` |  |
| 127 | `SkyFill` | The sky's light on the scene, as other engines' sky light intensity and colour: an intensity and a tint on the fill and reflections the sce… |
| 128 | `SkyMoon` | The night moon of an atmosphere sky (HD): how large it is drawn and how high it stands. |
| 129 | `SkySun` |  |
| 130 | `SpringChain` | One chain of bones swung by springs. |
| 131 | `SpringCollider` | A sphere or capsule that follows a bone and keeps spring tails out of it. |
| 132 | `SpriteAnimation` |  |
| 133 | `SpriteAnimationEvent` | A bus event a sprite animation raises each time it reaches one of its frames. |
| 134 | `SpriteFrame` |  |
| 135 | `SpriteGroundShadow` | A soft round shadow on the ground under a sprite, at its entity's origin (its feet): what keeps a 2D figure standing in a 3D world rather t… |
| 136 | `SpriteView` |  |
| 137 | `TerrainGroundCover` | Grass, flowers and forest-floor cover a terrain grows near the camera in HD, dense where the terrain's channels or layers say and coloured… |
| 138 | `TerrainMaterialRule` | One rule of `material.rules`: a layer to weight, and where. |
| 139 | `TerrainTileRef` | A sculpt or paint op's reference to one cell's delta tile, named by the SHA-256 of its bytes. |
| 140 | `TerrainVolumePart` | One solid of a volume.shape op and how it combines with the parts before it, in order. |
| 141 | `TerrainWhere` | A filter on height, slope and named channels, with a soft edge, choosing where a material rule applies. |
| 142 | `ThermalSurface` | A surface in the infrared: emissivity, temperature and mirror. |
| 143 | `TilemapLayer` |  |
| 144 | `TilemapLegendCell` | A tilemap legend entry that draws a tile mirrored and turned, not as cut. |
| 145 | `TilemapTileset` |  |
| 146 | `TouchBinding` | The touch source an action reads: a screen region and what a finger in it does. |
| 147 | `TouchRegion` | A rectangle of the screen in normalised coordinates (0..1 on each axis, origin top left), so one region fits every resolution and orientati… |
| 148 | `Transform` |  |
| 149 | `VehicleAero` |  |
| 150 | `VehicleArticulation` | A vehicle's articulated frame (`steering.articulation`). |
| 151 | `VehicleAssists` |  |
| 152 | `VehicleBrakes` |  |
| 153 | `VehicleChassis` |  |
| 154 | `VehicleContact` | Contact handling: a wall hit at a glance slides along it keeping its speed, a head-on one keeps some, with no yaw kick and the nose turned… |
| 155 | `VehicleDrift` | Arcade drift: with this block, holding the `handbrake` input while steering above `minSpeed` drops the rear lateral grip and a yaw assist h… |
| 156 | `VehicleDriftBoostTier` | One mini-boost tier: the longest tier whose `time` the drift charge reached is the one earned on release. |
| 157 | `VehicleDrivetrain` |  |
| 158 | `VehicleEngine` |  |
| 159 | `VehicleHandling` | Arcade handling guard: no spins from steering, no pivoting at low speed, a reverse speed limit. |
| 160 | `VehicleOffRoad` | Off road is slower, not a spin: with wheels on an off-road surface the vehicle is dragged back toward a lower top speed, its handling guard… |
| 161 | `VehicleRecovery` | Automatic recovery: a vehicle flipped, stuck, fallen out of the world or drowned is put back where it can go on, and `vehicle-recovered` {… |
| 162 | `VehicleSkid` | A vehicle's skid steering (`steering.skid`). |
| 163 | `VehicleSteering` | Steering geometry and feel. |
| 164 | `VehicleSuspension` |  |
| 165 | `VehicleTyres` |  |
| 166 | `VehicleWater` | Water handling: the vehicle floats by the `buoyancy` component on its body and is pushed and steered through the water by the same `throttl… |
| 167 | `VehicleWaterKeel` | A keel: resistance to sliding sideways through the water, so the hull carves a turn instead of skidding, and optionally to heaving up and d… |
| 168 | `VehicleWaterPlaning` | Planing: hydrodynamic lift on the hull's bottom rising with speed, so a fast hull rises out of the water and the water's drag on it (the `b… |
| 169 | `VehicleWaterRudder` | A rudder: a side force at its point, growing with the square of the speed through the water. |
| 170 | `VehicleWaterThruster` | One thruster of a vehicle's `water` handling. |
| 171 | `WaterWakeSolve` | The hull's real wake (HD, visual only): a wave equation stepped 60 times a second in a window that trails its course, with the hull a movin… |
| 172 | `WaterwaysLook` | Render only; never part of a replay or a physics hash. |
| 173 | `WaterwaysOverride` | A per-id override of one river, waterfall or lake of the terrain's hydrology: its look, its flow speed, or hiding it. |

## C.3 项目清单（Project manifest）条目（72，索引列出）

| # | 条目 | 官方一句话说明 |
|---|---|---|
| 1 | `AudioBus` |  |
| 2 | `AudioEffects` |  |
| 3 | `AudioEvent` | A sound event: what a script starts by name with `ctx.audio.event`, and what it sounds like as data (layers, containers, parameters, limits… |
| 4 | `AudioEventCase` | One case of a `switch` layer: the clip from `from` up to the next case's `from`. |
| 5 | `AudioEventChoice` | One clip a `random` layer may pick, with its share of the picks. |
| 6 | `AudioEventCurve` | Volume or pitch along one event parameter: piecewise-linear between `value, output` points. |
| 7 | `AudioEventLayer` | One layer of a sound event: exactly one of `asset`, `random`, `sequence` or `switch`, with its volume, pitch, curves and variation. |
| 8 | `AudioEventParam` | A sound event's named input, which scripts move with `ctx.audio.setParam` and curves and switches read. |
| 9 | `AudioEventScatter` | Plays a layer again and again at random times and places around the instance: rain, birds, distant gunfire. |
| 10 | `AudioEventSwitch` | A layer that plays the case for a parameter's value when it starts: footsteps by surface. |
| 11 | `InputAction` |  |
| 12 | `LayerDef` |  |
| 13 | `PhysicsQualityOverrides` |  |
| 14 | `PhysicsSleep` |  |
| 15 | `Project manifest (small pages)` | 18 short entries in one file. |
| 16 | `ProjectAnimationPresentBudget` | How often a character is posed, by its distance from the camera (`settings.animation.presentBudget`). |
| 17 | `ProjectAnimationSettings` | Animation settings for the whole project. |
| 18 | `ProjectApplication` | Application identity: what the player's operating system sees. |
| 19 | `ProjectAssets` | Asset generation, off unless the project opts in. |
| 20 | `ProjectAssetsConcept` | The concept step (2D concept images), opt in. |
| 21 | `ProjectAssetsGeneration` | The model generator (3D generation), opt in. |
| 22 | `ProjectAssetsMusic` | The music generator, opt in. |
| 23 | `ProjectAssetsSpend` | Spend controls for generation. |
| 24 | `ProjectAssetsStyle` | The project's art style for generated assets. |
| 25 | `ProjectAudio` | Project audio defaults: the shape of a scene's meta.audio mixer fields. |
| 26 | `ProjectBuild` | How the project is built for the people who get it. |
| 27 | `ProjectEffectClass` | How one class of effect gives way under load. |
| 28 | `ProjectEffects` | How a project's effects give way under load: its classes and its budget. |
| 29 | `ProjectEffectTiers` | One value per quality tier. |
| 30 | `ProjectExport` | Export settings shared by every platform. |
| 31 | `ProjectGraphics` | Project graphics defaults. |
| 32 | `ProjectManifest` | `argus.project.json`: versioned project settings, separate from any scene. |
| 33 | `ProjectNpcSettings` | NPC settings for the whole project. |
| 34 | `ProjectNpcSwim` | How NPCs swim (`settings.npc.swim`). |
| 35 | `ProjectPhysics` | Project physics defaults: the shape of a scene's meta.gravity and meta.physics. |
| 36 | `ProjectPlugin` | A plugin this project loads, with its settings. |
| 37 | `ProjectRender` | Renderer settings for the whole project. |
| 38 | `ProjectRenderQuality` | HD quality: a preset plus per-knob overrides (docs/status/hd-quality.md). |
| 39 | `ProjectRenderQualityCustom` | A named set of HD quality knobs: the Custom preset, a base preset plus the knobs it changes. |
| 40 | `ProjectRenderQualityPlatform` | One platform's layer over render.quality (D19): what a game exported for, or run on, that platform starts from. |
| 41 | `ProjectRenderShaders` | User shader settings of the project. |
| 42 | `ProjectRenderXr` | Rendering in VR, for every renderer. |
| 43 | `ProjectScriptingSettings` | Script settings for the whole project. |
| 44 | `ProjectSettings` | Settings that are about the game rather than about the application. |
| 45 | `ProjectUiSettings` | Game UI settings for the whole project. |
| 46 | `ProjectUiSounds` | The game's button sounds, for every screen of every scene: a node with its own `hoverSound` or `pressSound` plays that instead. |
| 47 | `ProjectWindow` | Initial game window. |
| 48 | `ProjectWindowLoading` | A loading screen: the window draws this image while the game loads, where it would otherwise show nothing until the first frame. |
| 49 | `ProjectWindowLoadingAnimation` | An animation drawn over the loading screen (a loading icon). |
| 50 | `ProjectWindowLoadingMusic` | Music for the loading screen: one track, played on the player's output device from the start of a load, so it keeps playing however long th… |
| 51 | `ProjectWindowLoadingProgress` | A progress bar drawn over the loading screen: how far the load has got, by its steps. |
| 52 | `ProjectWindowLoadingScene` | One scene's own loading screen: its picture (or none, the background colour alone) in place of the loading screen's, and the loading screen… |
| 53 | `ProjectWindowSplash` | Splash pages the game shows once as it starts, before its loading screen: an engine's logo, a studio's. |
| 54 | `ProjectWindowSplashPage` | One splash page: a picture held on the window for a few seconds, with a sound as it comes up. |
| 55 | `RenderAo` | Optional contact ambient occlusion on the standard renderer: darkens the scene where surfaces meet (a prop on the ground, a wall's foot, a… |
| 56 | `RenderBloom` | Optional bloom on the standard renderer: a soft glow around bright pixels (emissive surfaces, the sun on metal). |
| 57 | `RenderDepthOfField` | Optional depth of field on the standard renderer: what is nearer or farther than the focus blurs, as through a real lens (a tilted camera o… |
| 58 | `RenderExposureAdaptation` | Partial adaptation of HD's auto exposure: how far a dark scene is brightened. |
| 59 | `RenderLens` | HD's lens flare: ghosts and a halo from the frame's bright sources, and a streak through the sun. |
| 60 | `RenderLocalExposure` | HD's local exposure: pulls bright regions and lifts dark ones so a sky and a room read in one view. |
| 61 | `RenderLook` | The scene's colour grade: a look preset and overrides on top of it. |
| 62 | `RenderLookHueSaturation` | Saturation by hue (a hue-versus-saturation curve): each field multiplies the colour of pixels of that hue, 0..2 (0 greys it out, 1 leaves i… |
| 63 | `RenderLookLut` | A 3D colour LUT (.cube) with its blend and the space it maps. |
| 64 | `RenderLookRange` | Contrast and saturation for one tonal range, multipliers of the look's own contrast and saturation. |
| 65 | `RenderLookRanges` | Contrast and saturation per tonal range (shadows, midtones and highlights colour correction): a pixel's range comes from its exposed scene-… |
| 66 | `RenderLookWheel` | A colour wheel: a hue, how far toward it (amount) and a brightness (luminance). |
| 67 | `RenderScreenEffect` | One full-screen effect of a scene: a `kind: post` shader and the values for its params and textures. |
| 68 | `RenderSunShafts` | HD's sun shafts: the frame's bright pixels near the sun on screen, smeared away from the sun, so leaves or a roof's edge in front of the br… |
| 69 | `SceneInput` |  |
| 70 | `SceneRender` |  |
| 71 | `TouchBinding` | The touch source an action reads: a screen region and what a finger in it does. |
| 72 | `TouchRegion` | A rectangle of the screen in normalised coordinates (0..1 on each axis, origin top left), so one region fits every resolution and orientati… |

## C.4 脚本 API 条目（363）

| # | 名称 | 官方一句话说明 |
|---|---|---|
| 1 | `ActionBinding` | What one action is bound to right now, in the shape `meta.input` writes it. |
| 2 | `ActionState` | One frame of an action button. |
| 3 | `AfterOptions` | Options of {@link TimeInfo.after}. |
| 4 | `AircraftControls` | What {@link EntityHandle.pilot} asks of an aircraft. |
| 5 | `AircraftState` | What an aircraft did on the last tick ({@link EntityHandle.aircraft}). |
| 6 | `AnimationEndEvent` | `data` of the event a one-shot raises when it ends: `"animation-end"` unless it names its own. |
| 7 | `Animator` | Present on `ctx.animator` when the entity has an animator component. |
| 8 | `AnimatorComponent` |  |
| 9 | `AnimatorError` | Thrown at load for an animator that cannot be run. |
| 10 | `AnimatorMachine` |  |
| 11 | `AnimatorOptions` |  |
| 12 | `AnimatorPlayOptions` | How a one-shot started by {@link Animator.play} leaves. |
| 13 | `AnimatorProps` |  |
| 14 | `AnimatorWarpOptions` | What {@link Animator.warp} aims the playing state's root motion at. |
| 15 | `AnimEvent` |  |
| 16 | `AnimFootLock` | Planted feet stay where they land while the world moves the body (presentation only). |
| 17 | `AnimIk` | One two-bone IK chain: a leg or an arm, solved so its end bone sits on a point. |
| 18 | `AnimLayer` | A second playback over the base animator's, on some of the bones. |
| 19 | `AnimLookAt` | A head-and-spine aim. |
| 20 | `AnimLookAtLimits` | How far a look-at may turn a head away from where the clip put it, in degrees. |
| 21 | `AnimOnce` | How a one-shot state leaves: `once` on a state. |
| 22 | `AnimParam` |  |
| 23 | `AnimPelvis` | Lower the hips so a foot out of reach can still be planted. |
| 24 | `AnimRetarget` | A map from the canonical humanoid's bone names onto this rig's. |
| 25 | `AnimSpeedParam` | `speedParam` on a state: the rate follows `max(0, parameter × scale)`. |
| 26 | `AnimState` |  |
| 27 | `AnimTransition` |  |
| 28 | `AudioBusHandle` | One bus of the mixer graph, by name. |
| 29 | `AudioComponent` |  |
| 30 | `AudioDirector` |  |
| 31 | `AudioDirectorOptions` |  |
| 32 | `AudioEventOptions` | Options of {@link AudioHandle.event}. |
| 33 | `AudioHandle` | Mixer control: the bus graph, its snapshots, the music layers, and one-shot cues. |
| 34 | `AudioMusicHandle` | The score. |
| 35 | `AudioOptions` |  |
| 36 | `AudioProps` |  |
| 37 | `AudioRampOptions` | Options of {@link AudioHandle.setPitch} and {@link AudioHandle.setVolume}. |
| 38 | `Author` | The one capability an authoring script has. |
| 39 | `AuthorEntitySpec` | A plain entity: {@link AuthorPlacement}, its tags and its components. |
| 40 | `AuthorHandle` | What a.entity and a.instance hand back: pass it as another entity's `parent`. |
| 41 | `AuthorImportSettings` | How a model is brought in: `asset.import`'s settings. |
| 42 | `AuthorInstanceSpec` | A prefab instance: {@link AuthorPlacement} and its overrides, as `prefab.place` takes them. |
| 43 | `AuthorPlacement` | Where an entity goes, relative to its parent. |
| 44 | `AxisParts` | One axis action this tick, split by the kind of motion that produced it (`ctx.input.axisParts`). |
| 45 | `BannerShow` | How one showing of a banner goes. |
| 46 | `Batch` | The instances an `updateAll` steps: index `k` is one instance, the same `k` in each list. |
| 47 | `Behavior` | What a behavior module exports as `default`. |
| 48 | `BEHAVIOR_CATALOGUE` |  |
| 49 | `BehaviorEntry` | The behavior catalogue: the modules a scene can name in `script.module`. |
| 50 | `Behaviour` | The base of a behaviour written as a class. |
| 51 | `Bindings` | This behavior's name → the `ctx.input` action name(s) it reads. |
| 52 | `BlendInfo` |  |
| 53 | `BlendPoint` |  |
| 54 | `BlendTree` |  |
| 55 | `BobConfig` | The walk bob: a cycle that advances with the distance the target walks, at an amplitude that grows with its speed. |
| 56 | `BobState` | The bob this tick, for a view-model to apply in its own units. |
| 57 | `BonePose` | Where a bone is, as {@link Animator.bone} reports it. |
| 58 | `BreakAnswer` | What {@link ParticlesHandle.breakApart} threw. |
| 59 | `BreakBlock` | One block for {@link ParticlesHandle.breakApart}: instance `inst` of instanced mesh `set`, thrown from `from`. |
| 60 | `BreakOptions` | {@link ParticlesHandle.breakApart}'s options: how the blocks come apart, and the pieces' debris options. |
| 61 | `BusCharacterSqueezed` | Payload of the engine-published `"character-squeezed"` event: a moving body is closing on a character ({@link Controller.squeezedBy}) — a d… |
| 62 | `BusCollision` | Payload of the engine-published `"collision"` bus event. |
| 63 | `BusCue` | Ramp one bus of `meta.audio.buses`. |
| 64 | `BusEventMap` | The bus names the engine itself publishes, and what each one's `data` is. |
| 65 | `BusHoldBroken` | Payload of the engine-published `"hold-broken"` event: a hold made with {@link WorldQuery.hold \| ctx.world.hold} has ended, for any reason. |
| 66 | `BusTeleported` | Payload of the engine-published `"teleported"` event: a tool moved an entity outright with `POST /entity/{id}/teleport` — a bench putting t… |
| 67 | `BusTriggerEvent` | Payload of the engine-published `"trigger"` bus event: {@link TriggerEvent} plus both scene ids. |
| 68 | `BusUiActivated` | Payload of the engine-published `"ui-activated"` event: a node on a screen was activated — a click, a tap, Return or Space on the focused n… |
| 69 | `BusUiFocused` | Payload of the engine-published `"ui-focused"` event: focus moved on a screen — the arrow keys or the pad, Tab, a click on a focusable node… |
| 70 | `BusVehicleRecovered` | Payload of the engine-published `"vehicle-recovered"` event: a vehicle with a `recovery` block was flipped, stuck, fell out of the world, d… |
| 71 | `CameraArm` | {@link CameraHandle.arm}: what the engine rig's boom is doing this frame. |
| 72 | `CameraBlend` |  |
| 73 | `CameraComponent` |  |
| 74 | `CameraDirector` |  |
| 75 | `CameraDirectorInit` |  |
| 76 | `CameraHandle` | The active camera rig. |
| 77 | `CameraParams` | Settings for {@link CameraHandle.set}. |
| 78 | `CameraPickOptions` | Options for `ctx.camera.pick`: the raycast options, plus the view, a range and a ground plane. |
| 79 | `CameraProps` |  |
| 80 | `CameraRig` |  |
| 81 | `CameraRigSettings` |  |
| 82 | `CameraSensor` | A sensor look over a camera's view: a thermal camera (hot-tagged entities bright or dark, the rest from the scene's brightness, with contra… |
| 83 | `CameraSensorIr` | A thermal camera's band, detector, lens, noise, AGC, detail enhancement and polarity (`sensor.mode` thermal-ir). |
| 84 | `CameraSensorNight` | A night-vision tube's gain, IR illuminator, eyepiece, halos, scintillation and blur (`sensor.mode` night-green or night-white). |
| 85 | `CastOptions` | Options for {@link WorldQuery.raycast} and {@link WorldQuery.shapeCast}. |
| 86 | `CellRect` | Where a view's cell sits in the window, as fractions: `ctx.views.rect(view)`'s answer. |
| 87 | `CharacterReply` | The reply body the service sends. |
| 88 | `Characters` | Asks the service for a character's reply and applies, checked, what comes back. |
| 89 | `CharactersCtx` | The structural part of `ctx` this module uses. |
| 90 | `CharactersSpec` | Everything a `Characters` needs: where to ask, the relationship model, memory sizes, favors and actions. |
| 91 | `CharactersState` | Every character's acquaintances and the requests on their way: plain data, kept in `ctx.state`. |
| 92 | `Collision` | Payload of {@link Behavior.onCollision} and {@link Behavior.onCollisionStay}: one point of the contact, the one that carried the most impul… |
| 93 | `CombatShow` | What `CombatTextRun.show` shows and where. |
| 94 | `CombatTextOptions` | Which `CombatText` a `combatText` controller writes, how many slots it has, and how long a number stays up. |
| 95 | `CombatTextRun` | Floats numbers up from the units they happen to: damage, a critical, a heal, a miss. |
| 96 | `ConsoleCall` | What a console handler is told about the line that called it. |
| 97 | `ConsoleCommandInfo` | One entry of `ctx.console.commands()`. |
| 98 | `ConsoleCommandOptions` | The options of `ctx.console.register`. |
| 99 | `ConsoleHandle` | The developer console: commands a game adds to the engine's (docs/CONSOLE.md). |
| 100 | `Controller` | Present on `ctx.controller` when the entity has a character-controller component (kinematic capsule). |
| 101 | `ControllerComponent` |  |
| 102 | `Ctx` | Everything a behavior can reach. |
| 103 | `Cue` |  |
| 104 | `DataHandle` | `ctx.data`: values a behaviour publishes for a data recording (`argus run --record-data`) — the signals a test-and-evaluation run or an eng… |
| 105 | `DebrisBatch` | Many {@link DebrisPiece}s as flat arrays, for {@link ParticlesHandle.debris} (docs/VFX.md "Many pieces at once"): piece `i` is `meshesmeshi… |
| 106 | `DebrisOptions` | How the pieces of one {@link ParticlesHandle.debris} call move and go. |
| 107 | `DebrisPiece` | One piece for {@link ParticlesHandle.debris}. |
| 108 | `DebrisTemplate` | One block kind's pieces for {@link ParticlesHandle.debrisTemplate}. |
| 109 | `DebugHandle` | `ctx.debug`: diagnostics a behavior reads for itself, never for gameplay. |
| 110 | `distance` | Straight-line distance between two points (three.js `distanceTo`). |
| 111 | `EmitEvent` | A behavior called `events.emit`. |
| 112 | `EntityHandle` | The entity a behavior is attached to, or any entity returned by a query. |
| 113 | `EnvironmentAuroraOverride` | Fields of `meta.environment.sky.aurora`: northern lights an atmosphere sky draws at night (HD), held to the scene file's ranges. |
| 114 | `EnvironmentCloudForms` | `meta.environment.sky.clouds.forms`: what a `"style": "sculpted"` layer is built of (docs/CLOUDS.md, "Forms"). |
| 115 | `EnvironmentCloudsOverride` | Fields of `meta.environment.sky.clouds` (an atmosphere sky's layer), each spelled and held to its range as the scene file's (docs/CLOUDS.md… |
| 116 | `EnvironmentFogOverride` | Fields of `meta.environment.fog`, the ones a weather change reaches for named; any other may be written too. |
| 117 | `EnvironmentInfo` | The sky the scene is lit by, as it is drawn, and a behaviour's override of it. |
| 118 | `EnvironmentMoonOverride` | Fields of `meta.environment.sky.moon`: the moon an atmosphere sky draws at night (HD), held to the scene file's ranges. |
| 119 | `EnvironmentOverride` | A behaviour's override of the scene's environment ({@link EnvironmentInfo.override}), each field spelled and checked as the scene file's: `… |
| 120 | `EnvironmentSkyOverride` | Fields of `meta.environment.sky`, the ones a weather change reaches for named; any other may be written too. |
| 121 | `EventBus` | The global event bus. |
| 122 | `Favor` | Something a character of a role can do for a player once the relationship allows it. |
| 123 | `FilesHandle` | The project's own data files, read-only: a table of enemy stats, a level list, a drop table as CSV. |
| 124 | `FirstPersonConfig` |  |
| 125 | `FirstPersonRig` |  |
| 126 | `FixedConfig` |  |
| 127 | `FixedRig` |  |
| 128 | `FlightCommand` | What {@link EntityHandle.fly} asks of a multirotor. |
| 129 | `FlightState` | What a multirotor did on the last tick ({@link EntityHandle.flight}). |
| 130 | `FocusOptions` | {@link RenderHandle.setFocus}'s options. |
| 131 | `FocusTarget` | One instance of an `instancedMesh` for {@link RenderHandle.setFocus}; without `instance`, all of them. |
| 132 | `Follow2DConfig` |  |
| 133 | `Follow2DRig` |  |
| 134 | `followGround` | Keep this entity on the ground: cast from above its own position, put it on what the cast found and return what was decided (`position` in… |
| 135 | `FollowGroundOptions` |  |
| 136 | `FootProp` | One foot: the IK chain it drives, its end bone, and where it sits in the character's own frame. |
| 137 | `FrameAccel` | The carrier's acceleration along its own axes, m/s²: forward (its -Z), right (+X), up (+Y). |
| 138 | `FrameParams` | {@link ViewsHandle.frame}'s options. |
| 139 | `GameEvent` | A game event as delivered to `onEvent` and to `events.on` handlers. |
| 140 | `GoalComponent` |  |
| 141 | `GoalSpec` |  |
| 142 | `GraphicsAvailability` | Whether this machine and this engine offer a graphics feature, and why not when they do not. |
| 143 | `GraphicsKnob` | One HD quality knob of the catalogue ({@link GraphicsReport.knobs}). |
| 144 | `GraphicsReport` | What {@link SettingsHandle.graphics} reports: the machine, the HD quality in effect, and everything a preset or a player can change. |
| 145 | `GroundFollow` | What one tick of ground-following decided. |
| 146 | `GroundingProps` |  |
| 147 | `GroundingState` |  |
| 148 | `Heard` | What a reply came to, once heard. |
| 149 | `Hit` | Result of a raycast or shape cast. |
| 150 | `HoldOptions` | Options for {@link WorldQuery.hold}. |
| 151 | `HudComponent` |  |
| 152 | `HudController` |  |
| 153 | `HudFieldOptions` | How one stock-HUD field reads (`ctx.hud.set(field, value, options)`). |
| 154 | `HudHandle` | HUD overlay. |
| 155 | `HudOptions` |  |
| 156 | `HudProps` |  |
| 157 | `InputActionDoc` | One action's bindings, as `meta.input.contexts.<context>.<action>` spells them. |
| 158 | `InputConfig` |  |
| 159 | `InputMap` | A logical action map over `ctx.input`; rebinding is a data edit, not a code edit. |
| 160 | `InputMapInit` |  |
| 161 | `InputPointer` | `ctx.input.pointer`: the mouse in one view's cell. |
| 162 | `InputState` | Present on `ctx.input` only for the player entity. |
| 163 | `InstanceInput` | An instance to add, or the fields to change in {@link Instances.update}. |
| 164 | `InstanceRecord` | One instance of an instanced mesh, as {@link Instances.get} returns it. |
| 165 | `InstanceRef` | One instance of an instanced mesh: the mesh's entity id and the instance's id. |
| 166 | `Instances` | The instances of an `instancedMesh` entity: what `ctx.world.instances(entity)` returns. |
| 167 | `InstanceStore` |  |
| 168 | `IntegerLens` | The box a {@link PixelScaleConfig} asks for in a view `pixelHeight` tall (the reference view's 1080). |
| 169 | `JOIN_STRINGS` | The default text. |
| 170 | `JoinScreen` | The join screen's controller: owns the readiness, choices and start of one lobby over `ctx.players`. |
| 171 | `JoinScreenOptions` | The join screen's settings: the `join-screen` behavior's props. |
| 172 | `JoinSlotProps` | The `join-slot` behavior's props. |
| 173 | `JoinStart` | What `join-start` carries. |
| 174 | `Joint` | Present on `ctx.joint` while the entity's `joint` component is in force: a hinge, a slide or a weld from this entity's body to another's or… |
| 175 | `JointMotorOptions` | {@link Joint.setMotor}'s options. |
| 176 | `JointMotorState` | {@link Joint.motor}, as it stands. |
| 177 | `Junction` | What {@link World.junction} reads: where roads meet, as the load built it. |
| 178 | `LabelComponent` |  |
| 179 | `LabelDirector` |  |
| 180 | `LabelDirectorOptions` |  |
| 181 | `LabelProps` |  |
| 182 | `LabelsHandle` | World-space text labels. |
| 183 | `LabelView` | How a world label shows from the camera. |
| 184 | `layoutPlates` | Plates that do not cover each other or leave the window. |
| 185 | `ListenOptions` | Options of {@link EventBus.on} and {@link EventBus.once}. |
| 186 | `LocalPlayer` | One local player, as `ctx.players.list()` reports them. |
| 187 | `LocalSaveFile` | What {@link LocalSaveHandle.read} answers: the version the file was last written with (0: no file) and its data. |
| 188 | `LocalSaveHandle` | Small named JSON files kept on this machine for the person playing: the game's own settings, a window layout, the last server joined. |
| 189 | `LocomotionProps` |  |
| 190 | `LocomotionState` |  |
| 191 | `MemoryFact` | A fact in session memory. |
| 192 | `MemoryLine` | One line of the conversation in working memory. |
| 193 | `MemorySpec` | How much each tier holds and how long it lasts, in ticks. |
| 194 | `MemoryState` | What a character remembers of one player: plain data, kept in `ctx.state`. |
| 195 | `MinimapBounds` | The world area a minimap image shows, on the ground plane (x and z, metres). |
| 196 | `MinimapOptions` | The minimap controller's settings. |
| 197 | `MinimapRun` | The marker mover `minimap` hands back. |
| 198 | `MusicCue` | Change music layer at the next bar line. |
| 199 | `MusicOptions` |  |
| 200 | `NavAgent` | Present on `ctx.nav` when the entity has a nav-agent component. |
| 201 | `OrbitConfig` |  |
| 202 | `OrbitRig` |  |
| 203 | `OrbitShotSpec` | What {@link orbitShot} builds a shot from. |
| 204 | `PairState` | One character's side of its acquaintance with one player. |
| 205 | `PARTICLE_PARAMS` | The preset table. |
| 206 | `ParticleDirector` |  |
| 207 | `ParticleParams` |  |
| 208 | `ParticlesComponent` |  |
| 209 | `ParticlesHandle` |  |
| 210 | `ParticlesProps` |  |
| 211 | `PathProps` |  |
| 212 | `PathState` |  |
| 213 | `Pedals` | Throttle and brake, 0..1, as `ctx.vehicle.drive` takes them. |
| 214 | `Persona` | Who a character is: what the service is told about it. |
| 215 | `PickHit` | What `ctx.camera.pick` answers: a {@link Hit}, whose `entity` is `null` for the ground-plane fallback. |
| 216 | `PickOptions` | Options for {@link WorldQuery.pick}. |
| 217 | `pickToward` | The candidate an arrow key means from `from`: the nearest one drawn in that direction on screen, whatever the battlefield's own rows and co… |
| 218 | `PixelScaleConfig` | A whole-number pixel scale: see {@link Follow2DConfig.pixelScale}. |
| 219 | `PlateAnchor` | One unit's anchor for `layoutPlates`: where its plate's bottom centre wants to be, as window fractions. |
| 220 | `PlatedUnit` | One unit for `UnitPlatesRun.place`: its id and the world point its plate sits above. |
| 221 | `PlateLayoutOptions` | A plate's size and spacing for `layoutPlates`, in `ui` units (a screen is 1920 x 1080 `ui` at 16:9). |
| 222 | `PlateSpot` | Where `layoutPlates` put one plate: its bottom centre, as window fractions. |
| 223 | `PlayerProps` |  |
| 224 | `PlayerSettings` | The player's settings as {@link SettingsHandle.get} reports them: every one, defaults filled in. |
| 225 | `PlayerSettingsPatch` | What {@link SettingsHandle.set} takes: any of the settings, `null` putting one back to the game's default. |
| 226 | `PlayersHandle` | The local players on the couch (`meta.players`) and the entity each drives. |
| 227 | `PlayerState` |  |
| 228 | `QueryFilter` | Filter for {@link WorldQuery.query}; every given field must match. |
| 229 | `QueueOrderOptions` | What `TurnQueueRun.order` draws besides the order. |
| 230 | `RaceBannerRun` | The banner controller `banner` hands back. |
| 231 | `Ray` | A world ray: `dir` is unit length. |
| 232 | `Rect2` | An axis-aligned rectangle in the XY plane, world units. |
| 233 | `Relationship` | Reads and changes a character's meters for one player under a `RelationshipSpec`. |
| 234 | `RelationshipAxis` | One meter: where it starts and the range it stays in. |
| 235 | `RelationshipSpec` | The game's relationship model: its meters, its tiers and how far one change may move a meter. |
| 236 | `RelationshipTier` | A tier and the lowest score that reaches it. |
| 237 | `ReleaseOptions` | Options for {@link WorldQuery.release}. |
| 238 | `RenderHandle` | Data-only writes to the parameters of shaders (`*.shader.wgsl`, docs/SHADERS.md). |
| 239 | `RigidBody` | Present on `ctx.body` when the entity has a physics body — a `rigidbody` component, or a `collider`, which makes a static one. |
| 240 | `RigInput` | The per-tick input a rig consumes. |
| 241 | `RoadBarrier` | A road's wall as its file asked for it: `RoadLine.barrier`. |
| 242 | `RoadClosest` | Where a position is relative to a road's centre line: what {@link RoadLine.closest} returns. |
| 243 | `RoadDriverProps` | The built-in `road-driver` behaviour's props: which road it follows and how it takes it. |
| 244 | `RoadDriverState` | What the `road-driver` behaviour keeps in `ctx.state` between ticks (read it, do not set it). |
| 245 | `RoadEdge` | The road's edges at one distance: what {@link RoadLine.edge} returns. |
| 246 | `RoadLine` | A road's centre line, from `ctx.world.road(id)`. |
| 247 | `RoadPose` | A road entity's pose in the world: what its samples are relative to. |
| 248 | `RoadProgress` | One entity's progress along a road, from {@link RoadLine.progress}. |
| 249 | `RoadSample` | One point on a road's centre line: what {@link RoadLine.at} returns. |
| 250 | `RoadStanding` | One row of {@link RoadLine.standings}. |
| 251 | `Roll` |  |
| 252 | `rollFromMotion` | The spin a sphere of `radius` needs to roll along `displacement` without slipping. |
| 253 | `rollRotation` | `rotation` after rolling along `displacement`: {@link rollFromMotion}'s `delta` applied in the world frame, renormalised. |
| 254 | `RouletteFrame` | What an item roulette shows at one moment: `rouletteItem`'s answer. |
| 255 | `RouletteOptions` | How long a spin lasts and how fast it starts. |
| 256 | `SaveHandle` | A small JSON store that outlives the run: a best score, an unlocked level, a chosen setting. |
| 257 | `Say` | What a player says: a topic (a button, a menu pick) and, where the game has it, their own words. |
| 258 | `SayOptions` | Options of {@link AudioHandle.say}. |
| 259 | `SceneInputDoc` | A whole `meta.input` document. |
| 260 | `ScreenEffectsHandle` | The params of the scene's `kind: post` screen effects (`meta.render.screenEffects`), set from a behaviour: a rain streak's strength, a vign… |
| 261 | `ScreenSpot` | One candidate for `pickToward`: an id and where it is drawn, in any one screen unit (pixels, fractions). |
| 262 | `Script API (small pages)` | 246 short entries in one file. |
| 263 | `ScriptErrorEvent` | A behavior threw, blew its budget, or was interrupted; it is disabled from `frame` on — unless `disabled` is false (a stale handle in a per… |
| 264 | `ServiceReply` | Payload of the engine's `"service-reply"` event, sent to the entity that asked. |
| 265 | `ServiceRequestOptions` | The optional fourth argument of `ctx.services.request`. |
| 266 | `ServiceSession` | What `ctx.services.session` answers, and the payload of the engine's `"service-session"` event. |
| 267 | `ServicesHandle` | Requests to the services the project declares in `services.json` at its root: the game's own backend (an account, an inventory, a leaderboa… |
| 268 | `SessionHandle` | The run itself, rather than anything in the world. |
| 269 | `SessionInvite` | One entry of `ctx.session.invites()`: an invite to a room, without its pass. |
| 270 | `SessionSeats` | Payload of the engine's `"session-seats"` event: who sits where in a networked session whose relay asks for room passes. |
| 271 | `SettingsHandle` | The player's own settings, for a game's settings screen: how the window shows the game (window mode, vsync, a frame cap, the HD renderer's… |
| 272 | `SharedParams` | {@link ViewsHandle.shared}'s options: the framing camera's, and when to split. |
| 273 | `SharedSplit` | {@link ViewsHandle.shared}'s `split` options: when the shared camera splits into one view per target, and when it merges back. |
| 274 | `Shot` | One shot: its keys, how long it lasts, and how it begins. |
| 275 | `ShotKey` | One keyframe of a shot. |
| 276 | `ShotList` | A shot list, sampled by time. |
| 277 | `ShotListOptions` |  |
| 278 | `ShotSample` | What a shot list says the camera is doing at one time. |
| 279 | `ShotsProps` |  |
| 280 | `ShotsState` |  |
| 281 | `SlotView` | One slot as the screen shows it. |
| 282 | `SnapshotCue` | Cross-fade every bus to a named `meta.audio.snapshots` entry. |
| 283 | `SpawnerOptions` | A project's say in each copy, for `makeSpawner`. |
| 284 | `SpawnerProps` | The spawner's props, as a scene gives them. |
| 285 | `SpawnerSlot` | One copy slot: what lives in it now, or when it may be filled again. |
| 286 | `SpawnerState` | What a spawner keeps in `ctx.state`: plain data, so a rollback or a save puts it back. |
| 287 | `SpawnLikeOptions` | {@link SpawnOptions} that copy a live entity. |
| 288 | `SpawnPlacement` | What both forms of {@link SpawnOptions} take. |
| 289 | `SpawnPrefabOptions` | {@link SpawnOptions} that spawn a copy of a prefab file (docs/SPEC.md, "Prefabs"). |
| 290 | `Sprite` | Present on `ctx.sprite` when the entity has a `sprite` component: a 2D picture in the world that turns to the camera, shows the view of its… |
| 291 | `SpriteAnimationEndEvent` | `data` of the event a non-looping sprite animation raises when it ends. |
| 292 | `SpriteFrameEvent` | `data` of a bus event an animation's `events` entry raises. |
| 293 | `SpritePlayOptions` | How an animation started by {@link Sprite.play} ends. |
| 294 | `StartCountdownOptions` | The start countdown's settings. |
| 295 | `StartCountdownRun` | The 3-2-1-GO! |
| 296 | `stepWedge` | One tick of noticing a wedge, given the metres `progress` it made along the road this tick (in the way it drives; `NaN` when it is not on a… |
| 297 | `StickSettings` | One stick's part of {@link PlayerSettings}, over every action bound to that stick. |
| 298 | `Strings` | A read-only string table. |
| 299 | `StringsHandle` |  |
| 300 | `StringTable` |  |
| 301 | `StringTableOptions` |  |
| 302 | `Subtitle` | One line being said, as {@link AudioHandle.subtitles} lists it. |
| 303 | `SupportAnswer` | What {@link WorldQuery.support} answers. |
| 304 | `SupportQuery` | What {@link WorldQuery.support} is asked. |
| 305 | `SwayChannel` | One spring-damped channel: where it is and how fast it moves. |
| 306 | `SwayKick` | A shove to the springs: how fast each channel is set moving, on top of whatever it was doing. |
| 307 | `SwayKickProps` | One entry of {@link SwayProps.kicks}: the shove, and what in the event steers and scales it. |
| 308 | `SwayPose` | The three channels: radians of pitch (nose up positive), radians of roll, metres of bob (up positive). |
| 309 | `SwayProps` | The `sway` behavior's props: any {@link SwayTuning} field, plus where it tips and what counts as a teleport. |
| 310 | `SwayState` | What the `sway` behavior keeps in `ctx.state` (it survives a hot reload, so the rest pose is never re-read from a swayed body). |
| 311 | `SwayTuning` | How a body sways: a gain and a limit per channel, and the spring they share. |
| 312 | `SwitchWorldOptions` | Options for {@link SessionHandle.switchWorld}. |
| 313 | `ThirdPersonConfig` |  |
| 314 | `ThirdPersonRig` |  |
| 315 | `Tilemap` | Present on `ctx.tilemap` when the entity has a `tilemap` component: a grid of tiles in the entity's XY plane. |
| 316 | `TimeInfo` | Simulation clock. |
| 317 | `TouchBindingDoc` | A touch source: a screen region (normalised 0..1, origin top left) and what a finger in it does. |
| 318 | `TransitionOptions` |  |
| 319 | `TriggerEvent` | Payload of {@link Behavior.onTrigger}. |
| 320 | `TurnQueueOptions` | Which `TurnQueue` a `turnQueue` controller writes, and how wide its slots are. |
| 321 | `TurnQueueRun` | Keeps a `TurnQueue` in turn order: each entry slides to its place, the first is the one acting now. |
| 322 | `UiHandle` | `ctx.ui` — the game UI's screen stack (`docs/PLAN-UI.md` §3). |
| 323 | `UiNode` | One node of a screen description. |
| 324 | `UiPanelHit` | One pointer ray's hit on a world-space UI panel, as of the last UI frame ({@link UiHandle.panelHits}). |
| 325 | `UiProp` | What `ctx.ui.set` can write. |
| 326 | `UiRect` | Computed layout rectangle returned by `ctx.ui.get(id, "rect")` in logical pixels. |
| 327 | `UiScreenDescription` | A whole screen, as `ctx.ui.screen` takes it. |
| 328 | `UiScreenOptions` | Screen-level options, carried in the root node's `props`. |
| 329 | `UnitPlatesOptions` | How `unitPlates` finds and places the plates; the layout options are `layoutPlates`'. |
| 330 | `UnitPlatesRun` | Keeps a `UnitPlates` layer on its units: where each plate is, and what it says. |
| 331 | `UnitPlateState` | What a unit plate shows. |
| 332 | `Vec3` | `x, y, z` in metres, Y up, right-handed, forward is -Z. |
| 333 | `Vehicle` | Present on `ctx.vehicle` while the entity is a running vehicle: a `vehicle` component on a dynamic body with a collider. |
| 334 | `VehicleDrive` | {@link Vehicle.drive}: what a behaviour asks of a vehicle; every field 0 when left out. |
| 335 | `VehicleLanding` | {@link Vehicle.landing}: the last touchdown. |
| 336 | `VehicleWater` | {@link Vehicle.water}: a watercraft's or an amphibious vehicle's water handling, as of the last tick. |
| 337 | `ViewModel` |  |
| 338 | `ViewModelConfig` |  |
| 339 | `ViewModelFrame` | One frame: an image of the project and where its pivot is. |
| 340 | `ViewRect` | A view's rectangle, fractions of the window from its top-left corner. |
| 341 | `ViewsHandle` | `ctx.views`: split screen for local multiplayer. |
| 342 | `ViewSize` | `ctx.camera.viewSize`: the box an orthographic lens frames in the reference view, world units and pixels. |
| 343 | `ViewsMergedEvent` | `views-merged`'s `data`: the shared camera went back to one view. |
| 344 | `ViewsSplitEvent` | `views-split`'s `data`: the shared camera ({@link ViewsHandle.shared}) split the window. |
| 345 | `VoiceLine` | What {@link AudioHandle.say} says: its text, and the clip that voices it when it has one. |
| 346 | `WaterHandle` | The scene's water: the sea, its lakes and rivers, exactly as the engine floats `buoyancy` bodies on them, at `ctx.time.now`. |
| 347 | `WaterSample` | The water at one point, as {@link WaterHandle.sample} reads it. |
| 348 | `WaterSea` | The argument of `ctx.water.setSea`. |
| 349 | `WaterWakeFeed` | What a script tells the water effects about its hull ({@link EntityHandle.setWaterWake}). |
| 350 | `WedgeOptions` | How {@link stepWedge} judges a wedge; every field has a default. |
| 351 | `WedgeState` | {@link stepWedge}'s memory: keep it in `ctx.state`. |
| 352 | `WedgeStep` | What {@link stepWedge} says to do this tick. |
| 353 | `Wheel` | Present on `ctx.wheel` while the entity is a running wheel: a `wheel` component on an entity with a dynamic body above it in the hierarchy. |
| 354 | `WheelContact` | {@link Wheel.contact}: where the tyre touches the ground. |
| 355 | `WindHandle` | The scene's wind (`meta.environment.air.wind`) at `ctx.time.now`: the air the dry probes of `buoyancy` bodies are dragged against. |
| 356 | `WindSettings` | What {@link WindHandle.set} changes: the keys of the scene's `meta.environment.air.wind`, each optional and kept as it was when absent. |
| 357 | `WindTurbulence` | The turbulence keys {@link WindSettings.turbulence} takes. |
| 358 | `WorldQuery` | Read access to every entity plus the physics and navigation queries. |
| 359 | `WritableComponents` | The component types {@link EntityHandle.set} can write, and the fields each one takes. |
| 360 | `XrHand` | One hand this tick: its controller and, where the headset tracks hands, its joints. |
| 361 | `XrHandle` | `ctx.xr`: the headset, or the desktop simulator (`argus run --xr-sim`), this tick. |
| 362 | `XrJoint` | One joint of a tracked hand. |
| 363 | `XrPose` | A pose in metres: a position and a unit quaternion `x, y, z, w`. |
