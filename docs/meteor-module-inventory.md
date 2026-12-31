# Meteor → Starling port inventory

This document tracks the upstream Meteor module surface being ported to the Sunrise/Starling native API.

- Upstream: https://github.com/MeteorDevelopment/meteor-client
- Upstream branch audited: `master` at immutable revision `d55aa7ab3a5f44d4d2d150abc4af78d5ae8ffda7` (2026-12-25); see [pinned source notes](meteor-upstream.md).
- Target: Starling 0.9.3 / Minecraft 26.3 / Sunrise SDK pinned in `sunrise-mod.toml`
- Upstream license: GNU GPL v3. Any derivative implementation must remain GPL-3.0 and include source and attribution.
- Inventory scope: top-level module classes under `systems/modules`; helper classes and nested mode implementations are not counted as standalone modules.
- Total top-level modules found: **165**.

## Porting rule

Preserve upstream module names, categories, settings, defaults, descriptions, and behavior wherever the Starling API permits. Replace only Fabric/Minecraft integration points with supported Sunrise APIs. If a feature depends on an unavailable client hook or server-side behavior, record it as blocked rather than shipping a fake or visual-only substitute.

## Module inventory

### Combat (30)

- [ ] AnchorAura
- [ ] AntiAnchor
- [ ] AntiAnvil
- [ ] AntiBed
- [ ] ArrowDodge
- [ ] AttributeSwap
- [ ] AutoAnvil
- [ ] AutoArmor
- [ ] AutoCity
- [ ] AutoEXP
- [ ] AutoLog
- [ ] AutoTotem
- [ ] AutoTrap
- [ ] AutoWeapon
- [ ] AutoWeb
- [ ] BedAura
- [ ] BowAimbot
- [ ] BowSpam
- [ ] Burrow
- [ ] Criticals
- [ ] CrystalAura
- [ ] Hitboxes
- [ ] HoleFiller
- [ ] KillAura
- [ ] Offhand
- [ ] Quiver
- [ ] SelfAnvil
- [ ] SelfTrap
- [ ] SelfWeb
- [ ] Surround

### Misc (15)

- [ ] AntiPacketKick
- [ ] AutoReconnect
- [ ] BetterBeacons
- [ ] BetterChat
- [ ] BookBot
- [ ] DiscordPresence
- [ ] InventoryTweaks
- [ ] MessageAura
- [ ] Notebot
- [ ] Notifier
- [ ] PacketCanceller
- [ ] PacketLogger
- [ ] ServerSpoof
- [ ] SoundBlocker
- [ ] Spam

### Movement (29)

- [ ] AirJump
- [ ] Anchor
- [ ] AntiVoid
- [ ] AutoJump
- [ ] AutoWalk
- [ ] AutoWasp
- [ ] Blink
- [ ] ClickTP
- [ ] ElytraBoost
- [ ] EntityControl
- [ ] FastClimb
- [ ] Flight
- [ ] GUIMove
- [ ] HighJump
- [ ] Jesus
- [ ] LongJump
- [ ] NoFall
- [ ] NoSlow
- [ ] Parkour
- [ ] ReverseStep
- [ ] SafeWalk
- [ ] Scaffold
- [ ] Slippy
- [ ] Sneak
- [ ] Spider
- [ ] Sprint
- [ ] Step
- [ ] TridentBoost
- [ ] Velocity

### Player (31)

- [ ] AirPlace
- [ ] AntiAFK
- [ ] AntiHunger
- [ ] AutoClicker
- [ ] AutoEat
- [ ] AutoFish
- [ ] AutoGap
- [ ] AutoMend
- [ ] AutoReplenish
- [ ] AutoRespawn
- [ ] AutoTool
- [ ] BreakDelay
- [ ] ChestSwap
- [ ] EXPThrower
- [ ] FakePlayer
- [ ] FastUse
- [ ] GhostHand
- [ ] InstantRebreak
- [ ] LiquidInteract
- [ ] MiddleClickExtra
- [ ] Multitask
- [ ] NameProtect
- [ ] NoInteract
- [ ] NoMiningTrace
- [ ] NoRotate
- [ ] NoStatusEffects
- [ ] Portals
- [ ] PotionSaver
- [ ] Reach
- [ ] Rotation
- [ ] SpeedMine

### Render (36)

- [ ] BetterTab
- [ ] BetterTooltips
- [ ] BlockSelection
- [ ] Blur
- [ ] BossStack
- [ ] Breadcrumbs
- [ ] BreakIndicators
- [ ] CameraTweaks
- [ ] Chams
- [ ] CityESP
- [ ] ESP
- [ ] EntityOwner
- [ ] FreeLook
- [ ] Freecam
- [ ] Fullbright
- [ ] HandView
- [ ] HoleESP
- [ ] ItemHighlight
- [ ] ItemPhysics
- [ ] LightOverlay
- [ ] LogoutSpots
- [ ] Nametags
- [ ] NoRender
- [ ] PopChams
- [ ] StorageESP
- [ ] TimeChanger
- [ ] Tracers
- [ ] Trail
- [ ] Trajectories
- [ ] TunnelESP
- [ ] VoidESP
- [ ] WallHack
- [ ] WaypointsModule
- [ ] WeatherChanger
- [ ] Xray
- [ ] Zoom

### World (24)

- [ ] Ambience
- [ ] AutoBreed
- [ ] AutoBrewer
- [ ] AutoMount
- [ ] AutoNametag
- [ ] AutoShearer
- [ ] AutoSign
- [ ] AutoSmelter
- [ ] BuildHeight
- [ ] Collisions
- [ ] EChestFarmer
- [ ] EndermanLook
- [ ] Excavator
- [ ] Flamethrower
- [ ] HighwayBuilder
- [ ] InfinityMiner
- [ ] LiquidFiller
- [ ] NoGhostBlocks
- [ ] Nuker
- [ ] PacketMine
- [ ] SpawnProofer
- [ ] StashFinder
- [ ] Timer
- [ ] VeinMiner

## Status

- [x] Audit upstream module inventory.
- [x] Pin the audited upstream Meteor revision and target Sunrise SDK.
- [x] Audit the upstream AutoTotem source and compare it with the current native implementation.
- [ ] Map Meteor settings and dependencies for every module.
- [ ] Implement shared module registry, settings model, and category navigation.
- [ ] Port modules in dependency order.
- [ ] Verify each module in Starling runtime; CI compilation alone is not runtime verification.

### Implemented prototype status (not Meteor parity)

| Feature in the native prototype | What exists now | Missing before it can count as a Meteor port |
|---|---|---|
| Aura | Nearest-player acquisition, local aim adjustment, player-only crosshair guard, periodic attack input | Meteor target filters, rotation modes, cooldown/weapon logic, range/visibility checks, full settings and in-game validation |
| AutoTotem | Strict/Smart selection, health threshold, Elytra check, approximate falling-distance estimate | Meteor-equivalent explosion, hostile-player and bed damage prediction; exact fall model; complete settings behavior and runtime validation |
| CrystalAura | Experimental obsidian scan, placement and crystal attack sequence | Meteor placement/target logic, damage calculation, safety checks, inventory and rotation settings, multiplayer validation |
| Hitboxes | Debug rendering of the real client-side entity bounding box | Meteor's actual hitbox expansion behavior; the current renderer is visual only |

The AutoTotem explosion toggle is currently only registered as a setting; it does not activate a working explosion predictor. It must not be represented as functional. CI can verify compilation and unit tests, but it cannot prove that combat behavior works in a live Starling session.

### Current implementation truth

The native project currently contains a small set of prototype features, not a full Meteor port. `AutoTotem` is partial; `Aura`, `CrystalAura`, and the hitbox debug renderer are not parity implementations of Meteor's modules. The 165 entries in `src/meteor_catalog.rs` are identity metadata only. No other inventory entry should be described as implemented until its behavior is ported and tested.
