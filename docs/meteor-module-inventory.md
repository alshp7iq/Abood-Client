# Meteor → Starling port inventory

This document tracks the upstream Meteor module surface being ported to the Sunrise/Starling native API.

- Upstream: https://github.com/MeteorDevelopment/meteor-client
- Upstream branch audited: `master`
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
- [x] Confirm target project and pinned native SDK.
- [ ] Map Meteor settings and dependencies for every module.
- [ ] Implement shared module registry, settings model, and category navigation.
- [ ] Port modules in dependency order.
- [ ] Verify each module in Starling runtime; CI compilation alone is not runtime verification.
