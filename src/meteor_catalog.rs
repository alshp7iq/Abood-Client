//! Upstream Meteor module identity catalogue for the Starling port.
//!
//! This catalogue preserves upstream module class names and categories. It is metadata only:
//! a catalogue entry is not proof that its behavior has been ported.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeteorModuleDescriptor {
    pub category: &'static str,
    pub name: &'static str,
}

pub const METEOR_MODULES: &[MeteorModuleDescriptor] = &[
    MeteorModuleDescriptor { category: "Combat", name: "AnchorAura" },
    MeteorModuleDescriptor { category: "Combat", name: "AntiAnchor" },
    MeteorModuleDescriptor { category: "Combat", name: "AntiAnvil" },
    MeteorModuleDescriptor { category: "Combat", name: "AntiBed" },
    MeteorModuleDescriptor { category: "Combat", name: "ArrowDodge" },
    MeteorModuleDescriptor { category: "Combat", name: "AttributeSwap" },
    MeteorModuleDescriptor { category: "Combat", name: "AutoAnvil" },
    MeteorModuleDescriptor { category: "Combat", name: "AutoArmor" },
    MeteorModuleDescriptor { category: "Combat", name: "AutoCity" },
    MeteorModuleDescriptor { category: "Combat", name: "AutoEXP" },
    MeteorModuleDescriptor { category: "Combat", name: "AutoLog" },
    MeteorModuleDescriptor { category: "Combat", name: "AutoTotem" },
    MeteorModuleDescriptor { category: "Combat", name: "AutoTrap" },
    MeteorModuleDescriptor { category: "Combat", name: "AutoWeapon" },
    MeteorModuleDescriptor { category: "Combat", name: "AutoWeb" },
    MeteorModuleDescriptor { category: "Combat", name: "BedAura" },
    MeteorModuleDescriptor { category: "Combat", name: "BowAimbot" },
    MeteorModuleDescriptor { category: "Combat", name: "BowSpam" },
    MeteorModuleDescriptor { category: "Combat", name: "Burrow" },
    MeteorModuleDescriptor { category: "Combat", name: "Criticals" },
    MeteorModuleDescriptor { category: "Combat", name: "CrystalAura" },
    MeteorModuleDescriptor { category: "Combat", name: "Hitboxes" },
    MeteorModuleDescriptor { category: "Combat", name: "HoleFiller" },
    MeteorModuleDescriptor { category: "Combat", name: "KillAura" },
    MeteorModuleDescriptor { category: "Combat", name: "Offhand" },
    MeteorModuleDescriptor { category: "Combat", name: "Quiver" },
    MeteorModuleDescriptor { category: "Combat", name: "SelfAnvil" },
    MeteorModuleDescriptor { category: "Combat", name: "SelfTrap" },
    MeteorModuleDescriptor { category: "Combat", name: "SelfWeb" },
    MeteorModuleDescriptor { category: "Combat", name: "Surround" },
    MeteorModuleDescriptor { category: "Misc", name: "AntiPacketKick" },
    MeteorModuleDescriptor { category: "Misc", name: "AutoReconnect" },
    MeteorModuleDescriptor { category: "Misc", name: "BetterBeacons" },
    MeteorModuleDescriptor { category: "Misc", name: "BetterChat" },
    MeteorModuleDescriptor { category: "Misc", name: "BookBot" },
    MeteorModuleDescriptor { category: "Misc", name: "DiscordPresence" },
    MeteorModuleDescriptor { category: "Misc", name: "InventoryTweaks" },
    MeteorModuleDescriptor { category: "Misc", name: "MessageAura" },
    MeteorModuleDescriptor { category: "Misc", name: "Notebot" },
    MeteorModuleDescriptor { category: "Misc", name: "Notifier" },
    MeteorModuleDescriptor { category: "Misc", name: "PacketCanceller" },
    MeteorModuleDescriptor { category: "Misc", name: "PacketLogger" },
    MeteorModuleDescriptor { category: "Misc", name: "ServerSpoof" },
    MeteorModuleDescriptor { category: "Misc", name: "SoundBlocker" },
    MeteorModuleDescriptor { category: "Misc", name: "Spam" },
    MeteorModuleDescriptor { category: "Movement", name: "AirJump" },
    MeteorModuleDescriptor { category: "Movement", name: "Anchor" },
    MeteorModuleDescriptor { category: "Movement", name: "AntiVoid" },
    MeteorModuleDescriptor { category: "Movement", name: "AutoJump" },
    MeteorModuleDescriptor { category: "Movement", name: "AutoWalk" },
    MeteorModuleDescriptor { category: "Movement", name: "AutoWasp" },
    MeteorModuleDescriptor { category: "Movement", name: "Blink" },
    MeteorModuleDescriptor { category: "Movement", name: "ClickTP" },
    MeteorModuleDescriptor { category: "Movement", name: "ElytraBoost" },
    MeteorModuleDescriptor { category: "Movement", name: "EntityControl" },
    MeteorModuleDescriptor { category: "Movement", name: "FastClimb" },
    MeteorModuleDescriptor { category: "Movement", name: "Flight" },
    MeteorModuleDescriptor { category: "Movement", name: "GUIMove" },
    MeteorModuleDescriptor { category: "Movement", name: "HighJump" },
    MeteorModuleDescriptor { category: "Movement", name: "Jesus" },
    MeteorModuleDescriptor { category: "Movement", name: "LongJump" },
    MeteorModuleDescriptor { category: "Movement", name: "NoFall" },
    MeteorModuleDescriptor { category: "Movement", name: "NoSlow" },
    MeteorModuleDescriptor { category: "Movement", name: "Parkour" },
    MeteorModuleDescriptor { category: "Movement", name: "ReverseStep" },
    MeteorModuleDescriptor { category: "Movement", name: "SafeWalk" },
    MeteorModuleDescriptor { category: "Movement", name: "Scaffold" },
    MeteorModuleDescriptor { category: "Movement", name: "Slippy" },
    MeteorModuleDescriptor { category: "Movement", name: "Sneak" },
    MeteorModuleDescriptor { category: "Movement", name: "Spider" },
    MeteorModuleDescriptor { category: "Movement", name: "Sprint" },
    MeteorModuleDescriptor { category: "Movement", name: "Step" },
    MeteorModuleDescriptor { category: "Movement", name: "TridentBoost" },
    MeteorModuleDescriptor { category: "Movement", name: "Velocity" },
    MeteorModuleDescriptor { category: "Player", name: "AirPlace" },
    MeteorModuleDescriptor { category: "Player", name: "AntiAFK" },
    MeteorModuleDescriptor { category: "Player", name: "AntiHunger" },
    MeteorModuleDescriptor { category: "Player", name: "AutoClicker" },
    MeteorModuleDescriptor { category: "Player", name: "AutoEat" },
    MeteorModuleDescriptor { category: "Player", name: "AutoFish" },
    MeteorModuleDescriptor { category: "Player", name: "AutoGap" },
    MeteorModuleDescriptor { category: "Player", name: "AutoMend" },
    MeteorModuleDescriptor { category: "Player", name: "AutoReplenish" },
    MeteorModuleDescriptor { category: "Player", name: "AutoRespawn" },
    MeteorModuleDescriptor { category: "Player", name: "AutoTool" },
    MeteorModuleDescriptor { category: "Player", name: "BreakDelay" },
    MeteorModuleDescriptor { category: "Player", name: "ChestSwap" },
    MeteorModuleDescriptor { category: "Player", name: "EXPThrower" },
    MeteorModuleDescriptor { category: "Player", name: "FakePlayer" },
    MeteorModuleDescriptor { category: "Player", name: "FastUse" },
    MeteorModuleDescriptor { category: "Player", name: "GhostHand" },
    MeteorModuleDescriptor { category: "Player", name: "InstantRebreak" },
    MeteorModuleDescriptor { category: "Player", name: "LiquidInteract" },
    MeteorModuleDescriptor { category: "Player", name: "MiddleClickExtra" },
    MeteorModuleDescriptor { category: "Player", name: "Multitask" },
    MeteorModuleDescriptor { category: "Player", name: "NameProtect" },
    MeteorModuleDescriptor { category: "Player", name: "NoInteract" },
    MeteorModuleDescriptor { category: "Player", name: "NoMiningTrace" },
    MeteorModuleDescriptor { category: "Player", name: "NoRotate" },
    MeteorModuleDescriptor { category: "Player", name: "NoStatusEffects" },
    MeteorModuleDescriptor { category: "Player", name: "Portals" },
    MeteorModuleDescriptor { category: "Player", name: "PotionSaver" },
    MeteorModuleDescriptor { category: "Player", name: "Reach" },
    MeteorModuleDescriptor { category: "Player", name: "Rotation" },
    MeteorModuleDescriptor { category: "Player", name: "SpeedMine" },
    MeteorModuleDescriptor { category: "Render", name: "BetterTab" },
    MeteorModuleDescriptor { category: "Render", name: "BetterTooltips" },
    MeteorModuleDescriptor { category: "Render", name: "BlockSelection" },
    MeteorModuleDescriptor { category: "Render", name: "Blur" },
    MeteorModuleDescriptor { category: "Render", name: "BossStack" },
    MeteorModuleDescriptor { category: "Render", name: "Breadcrumbs" },
    MeteorModuleDescriptor { category: "Render", name: "BreakIndicators" },
    MeteorModuleDescriptor { category: "Render", name: "CameraTweaks" },
    MeteorModuleDescriptor { category: "Render", name: "Chams" },
    MeteorModuleDescriptor { category: "Render", name: "CityESP" },
    MeteorModuleDescriptor { category: "Render", name: "ESP" },
    MeteorModuleDescriptor { category: "Render", name: "EntityOwner" },
    MeteorModuleDescriptor { category: "Render", name: "FreeLook" },
    MeteorModuleDescriptor { category: "Render", name: "Freecam" },
    MeteorModuleDescriptor { category: "Render", name: "Fullbright" },
    MeteorModuleDescriptor { category: "Render", name: "HandView" },
    MeteorModuleDescriptor { category: "Render", name: "HoleESP" },
    MeteorModuleDescriptor { category: "Render", name: "ItemHighlight" },
    MeteorModuleDescriptor { category: "Render", name: "ItemPhysics" },
    MeteorModuleDescriptor { category: "Render", name: "LightOverlay" },
    MeteorModuleDescriptor { category: "Render", name: "LogoutSpots" },
    MeteorModuleDescriptor { category: "Render", name: "Nametags" },
    MeteorModuleDescriptor { category: "Render", name: "NoRender" },
    MeteorModuleDescriptor { category: "Render", name: "PopChams" },
    MeteorModuleDescriptor { category: "Render", name: "StorageESP" },
    MeteorModuleDescriptor { category: "Render", name: "TimeChanger" },
    MeteorModuleDescriptor { category: "Render", name: "Tracers" },
    MeteorModuleDescriptor { category: "Render", name: "Trail" },
    MeteorModuleDescriptor { category: "Render", name: "Trajectories" },
    MeteorModuleDescriptor { category: "Render", name: "TunnelESP" },
    MeteorModuleDescriptor { category: "Render", name: "VoidESP" },
    MeteorModuleDescriptor { category: "Render", name: "WallHack" },
    MeteorModuleDescriptor { category: "Render", name: "WaypointsModule" },
    MeteorModuleDescriptor { category: "Render", name: "WeatherChanger" },
    MeteorModuleDescriptor { category: "Render", name: "Xray" },
    MeteorModuleDescriptor { category: "Render", name: "Zoom" },
    MeteorModuleDescriptor { category: "World", name: "Ambience" },
    MeteorModuleDescriptor { category: "World", name: "AutoBreed" },
    MeteorModuleDescriptor { category: "World", name: "AutoBrewer" },
    MeteorModuleDescriptor { category: "World", name: "AutoMount" },
    MeteorModuleDescriptor { category: "World", name: "AutoNametag" },
    MeteorModuleDescriptor { category: "World", name: "AutoShearer" },
    MeteorModuleDescriptor { category: "World", name: "AutoSign" },
    MeteorModuleDescriptor { category: "World", name: "AutoSmelter" },
    MeteorModuleDescriptor { category: "World", name: "BuildHeight" },
    MeteorModuleDescriptor { category: "World", name: "Collisions" },
    MeteorModuleDescriptor { category: "World", name: "EChestFarmer" },
    MeteorModuleDescriptor { category: "World", name: "EndermanLook" },
    MeteorModuleDescriptor { category: "World", name: "Excavator" },
    MeteorModuleDescriptor { category: "World", name: "Flamethrower" },
    MeteorModuleDescriptor { category: "World", name: "HighwayBuilder" },
    MeteorModuleDescriptor { category: "World", name: "InfinityMiner" },
    MeteorModuleDescriptor { category: "World", name: "LiquidFiller" },
    MeteorModuleDescriptor { category: "World", name: "NoGhostBlocks" },
    MeteorModuleDescriptor { category: "World", name: "Nuker" },
    MeteorModuleDescriptor { category: "World", name: "PacketMine" },
    MeteorModuleDescriptor { category: "World", name: "SpawnProofer" },
    MeteorModuleDescriptor { category: "World", name: "StashFinder" },
    MeteorModuleDescriptor { category: "World", name: "Timer" },
    MeteorModuleDescriptor { category: "World", name: "VeinMiner" },
];

pub fn modules_in_category(category: &str) -> impl Iterator<Item = &'static MeteorModuleDescriptor> {
    METEOR_MODULES.iter().filter(move |module| module.category == category)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upstream_module_catalogue_has_all_six_categories() {
        for category in ["Combat", "Misc", "Movement", "Player", "Render", "World"] {
            assert!(modules_in_category(category).next().is_some(), "missing {category}");
        }
    }

    #[test]
    fn module_catalogue_contains_165_top_level_modules() {
        assert_eq!(METEOR_MODULES.len(), 165);
    }

    #[test]
    fn module_names_are_unique_within_each_category() {
        for category in ["Combat", "Misc", "Movement", "Player", "Render", "World"] {
            let mut names: Vec<_> = modules_in_category(category).map(|module| module.name).collect();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), modules_in_category(category).count(), "duplicate in {category}");
        }
    }
}
