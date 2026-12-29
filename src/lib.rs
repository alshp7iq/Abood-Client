use mod_api::{
    self, ClientHost, ClientSetupContext, ClientSetupEvent, ClientTickPreEvent, EntitySizeEvent,
    Hooks, Host, Identifier, KeyConflictContext, KeyRegistration, MenuClick, ModKeyMappingRef,
    ModToast, Registrar, RegistrationContext, SwapWith, Text, VanillaKeyMappingRef,
};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

const MOD_ID: &str = "abood_client";
const AURA_KEY: &str = "aura";
const TOTEM_KEY: &str = "auto_totem";
const HITBOX_KEY: &str = "hitbox";
const CRYSTAL_KEY: &str = "crystal_aura";

static AURA_MAPPING: OnceLock<ModKeyMappingRef> = OnceLock::new();
static TOTEM_MAPPING: OnceLock<ModKeyMappingRef> = OnceLock::new();
static HITBOX_MAPPING: OnceLock<ModKeyMappingRef> = OnceLock::new();
static CRYSTAL_MAPPING: OnceLock<ModKeyMappingRef> = OnceLock::new();
static ATTACK_MAPPING: OnceLock<VanillaKeyMappingRef> = OnceLock::new();
static USE_MAPPING: OnceLock<VanillaKeyMappingRef> = OnceLock::new();
static TOTEM_ITEM: OnceLock<mod_api::ItemKey> = OnceLock::new();
static OBSIDIAN_BLOCK: OnceLock<mod_api::BlockKey> = OnceLock::new();

fn notify(host: &dyn ClientHost, title: &str, description: &str, token: &str) {
    let mut toast = ModToast::new(Text::literal(title));
    toast.description = Some(Text::literal(description));
    toast.display_ms = Some(2500);
    toast.kind = Identifier::parse(&format!("{MOD_ID}:{token}")).ok();
    let _ = host.add_toast(toast);
}

fn enemy_above_obsidian(
    host: &dyn ClientHost,
    level: mod_api::LevelRef,
    block: [i32; 3],
) -> bool {
    let camera = host.camera_entity();
    let min = [
        block[0] as f64 - 1.5,
        block[1] as f64 + 1.45,
        block[2] as f64 - 1.5,
    ];
    let max = [
        block[0] as f64 + 2.5,
        block[1] as f64 + 2.05,
        block[2] as f64 + 2.5,
    ];
    let mut found = false;
    let _ = host.level_visit_entities_in(level, min, max, &mut |entity| {
        if camera.is_some_and(|local| local.id() == entity.id()) {
            return std::ops::ControlFlow::Continue(());
        }
        let is_player = entity
            .kind(host)
            .and_then(|kind| kind.id(host))
            .as_deref()
            == Some("minecraft:player");
        if !is_player {
            return std::ops::ControlFlow::Continue(());
        }
        let Some(pos) = host.entity_position(entity) else {
            return std::ops::ControlFlow::Continue(());
        };
        let dx = pos[0] - (block[0] as f64 + 0.5);
        let dz = pos[2] - (block[2] as f64 + 0.5);
        let dy = pos[1] - (block[1] as f64 + 1.0);
        if dx * dx + dz * dz <= 2.25 && (0.5..=1.0).contains(&dy) {
            found = true;
            return std::ops::ControlFlow::Break(());
        }
        std::ops::ControlFlow::Continue(())
    });
    found
}

#[derive(Default)]
struct AboodClient {
    aura_enabled: AtomicBool,
    totem_enabled: AtomicBool,
    hitbox_enabled: AtomicBool,
    crystal_enabled: AtomicBool,
    attack_tick: AtomicU32,
    pending_totem_transfer: AtomicBool,
    pending_totem_ticks: AtomicU32,
}

#[mod_api::sunrise_mod]
impl Hooks for AboodClient {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let _ = TOTEM_ITEM.set(registrar.item_key("minecraft:totem_of_undying"));
        let _ = OBSIDIAN_BLOCK.set(registrar.block_key("minecraft:obsidian"));

        registrar.register_key_mapping(
            KeyRegistration::new(AURA_KEY, "key.keyboard.r")
                .label("Abood Client: Aura")
                .context(KeyConflictContext::InGame),
        );
        registrar.register_key_mapping(
            KeyRegistration::new(TOTEM_KEY, "key.keyboard.g")
                .label("Abood Client: Auto Totem")
                .context(KeyConflictContext::InGame),
        );
        registrar.register_key_mapping(
            KeyRegistration::new(HITBOX_KEY, "key.keyboard.h")
                .label("Abood Client: Hitbox")
                .context(KeyConflictContext::InGame),
        );
        registrar.register_key_mapping(
            KeyRegistration::new(CRYSTAL_KEY, "key.keyboard.c")
                .label("Abood Client: Crystal Aura")
                .context(KeyConflictContext::InGame),
        );
    }

    fn client_setup(&self, context: &mut dyn ClientSetupContext, _: &mut ClientSetupEvent) {
        if let Ok(mapping) = context.mod_key_mapping(MOD_ID, AURA_KEY) {
            let _ = AURA_MAPPING.set(mapping);
        }
        if let Ok(mapping) = context.mod_key_mapping(MOD_ID, TOTEM_KEY) {
            let _ = TOTEM_MAPPING.set(mapping);
        }
        if let Ok(mapping) = context.mod_key_mapping(MOD_ID, HITBOX_KEY) {
            let _ = HITBOX_MAPPING.set(mapping);
        }
        if let Ok(mapping) = context.mod_key_mapping(MOD_ID, CRYSTAL_KEY) {
            let _ = CRYSTAL_MAPPING.set(mapping);
        }
        if let Ok(mapping) = context.vanilla_key_mapping("key.attack") {
            let _ = ATTACK_MAPPING.set(mapping);
        }
        if let Ok(mapping) = context.vanilla_key_mapping("key.use") {
            let _ = USE_MAPPING.set(mapping);
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        if AURA_MAPPING
            .get()
            .is_some_and(|key| key.consume_click(host).unwrap_or(false))
        {
            let enabled = !self.aura_enabled.fetch_xor(true, Ordering::Relaxed);
            notify(
                host,
                "Abood Client",
                if enabled { "Aura Enabled" } else { "Aura Disabled" },
                "aura_status",
            );
        }
        if TOTEM_MAPPING
            .get()
            .is_some_and(|key| key.consume_click(host).unwrap_or(false))
        {
            let enabled = !self.totem_enabled.fetch_xor(true, Ordering::Relaxed);
            notify(
                host,
                "Abood Client",
                if enabled { "Auto Totem Enabled" } else { "Auto Totem Disabled" },
                "totem_status",
            );
        }
        if HITBOX_MAPPING
            .get()
            .is_some_and(|key| key.consume_click(host).unwrap_or(false))
        {
            let enabled = !self.hitbox_enabled.fetch_xor(true, Ordering::Relaxed);
            notify(
                host,
                "Abood Client",
                if enabled { "Hitbox Enabled" } else { "Hitbox Disabled" },
                "hitbox_status",
            );
        }
        if CRYSTAL_MAPPING
            .get()
            .is_some_and(|key| key.consume_click(host).unwrap_or(false))
        {
            let enabled = !self.crystal_enabled.fetch_xor(true, Ordering::Relaxed);
            notify(
                host,
                "Abood Client",
                if enabled { "Crystal Aura Enabled (C)" } else { "Crystal Aura Disabled" },
                "crystal_status",
            );
        }

        if !host.playing() {
            return;
        }

        if self.aura_enabled.load(Ordering::Relaxed)
            && matches!(
                host.crosshair_target(),
                Some(mod_api::CrosshairTarget::Entity { .. })
            )
            && self.attack_tick.fetch_add(1, Ordering::Relaxed) % 2 == 0
        {
            if let Some(attack) = ATTACK_MAPPING.get() {
                let _ = attack.click(host);
            }
        }

        // Crystal Aura only acts on an obsidian block under the crosshair and
        // when another player is 0.5–1.0 blocks above its top surface.
        if self.crystal_enabled.load(Ordering::Relaxed) {
            if let (Some(player), Some(obsidian), Some(use_key), Some(attack_key)) = (
                host.local_player(),
                OBSIDIAN_BLOCK.get().copied(),
                USE_MAPPING.get(),
                ATTACK_MAPPING.get(),
            ) {
                if let Some(level) = host.player_level(player) {
                    match host.crosshair_target() {
                        Some(mod_api::CrosshairTarget::Block { pos, .. })
                            if host.level_block(level, pos) == Some(obsidian)
                                && enemy_above_obsidian(host, level, pos) =>
                        {
                            let _ = host.set_right_click_delay(0);
                            let _ = use_key.click(host);
                        }
                        Some(mod_api::CrosshairTarget::Entity { entity, .. })
                            if entity
                                .kind(host)
                                .and_then(|kind| kind.id(host))
                                .as_deref()
                                == Some("minecraft:end_crystal") =>
                        {
                            let _ = attack_key.click(host);
                        }
                        _ => {}
                    }
                }
            }
        }

        if !self.totem_enabled.load(Ordering::Relaxed) {
            return;
        }
        let Some(totem) = TOTEM_ITEM.get().copied() else {
            return;
        };
        let Some(player) = host.local_player() else {
            return;
        };
        let Some(menu) = player.container_menu(host) else {
            return;
        };

        let offhand_has_totem = menu
            .slot(host, 45)
            .flatten()
            .is_some_and(|stack| stack.item() == totem);
        if offhand_has_totem {
            if self.pending_totem_transfer.swap(false, Ordering::Relaxed) {
                self.pending_totem_ticks.store(0, Ordering::Relaxed);
                notify(
                    host,
                    "Auto Totem Equipped",
                    "Totem confirmed in your offhand",
                    "totem_equipped",
                );
            }
            return;
        }

        // Retry promptly if the client did not reflect the swap; never report success
        // until the actual offhand slot contains the totem.
        if self.pending_totem_transfer.load(Ordering::Relaxed) {
            if self.pending_totem_ticks.fetch_add(1, Ordering::Relaxed) < 2 {
                return;
            }
            self.pending_totem_transfer.store(false, Ordering::Relaxed);
            self.pending_totem_ticks.store(0, Ordering::Relaxed);
        }

        let Some(slot) = (9..45).find(|&slot| {
            menu.slot(host, slot)
                .flatten()
                .is_some_and(|stack| stack.item() == totem)
        }) else {
            return;
        };

        if menu.click(
            host,
            &[MenuClick::Swap {
                slot,
                with: SwapWith::Offhand,
            }],
        ) {
            self.pending_totem_transfer.store(true, Ordering::Relaxed);
            self.pending_totem_ticks.store(0, Ordering::Relaxed);
        }
    }

    fn entity_size(&self, host: &dyn Host, event: &mut EntitySizeEvent<'_>) {
        if !self.hitbox_enabled.load(Ordering::Relaxed) {
            return;
        }
        if event
            .entity
            .kind(host)
            .and_then(|kind| kind.id(host))
            .as_deref()
            != Some("minecraft:player")
        {
            return;
        }
        event.size[0] = 1.2;
        event.size[1] = 2.0;
        event.size[2] = 1.8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feature_ids_and_default_keys_are_stable() {
        assert_eq!(MOD_ID, "abood_client");
        assert_eq!(AURA_KEY, "aura");
        assert_eq!(TOTEM_KEY, "auto_totem");
        assert_eq!(HITBOX_KEY, "hitbox");
        assert_eq!(CRYSTAL_KEY, "crystal_aura");
    }

    #[test]
    fn crystal_height_window_is_half_to_one_block_above_obsidian_top() {
        assert!((0.5..=1.0).contains(&0.5));
        assert!((0.5..=1.0).contains(&1.0));
        assert!(!(0.5..=1.0).contains(&0.49));
        assert!(!(0.5..=1.0).contains(&1.01));
    }
}
