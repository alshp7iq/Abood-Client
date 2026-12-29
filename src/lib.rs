use mod_api::prelude::*;
use mod_api::{self, Hooks, ModToast, Text};
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering},
};

const MOD_ID: &str = "abood_client";
const AURA_KEY: &str = "aura";
const TOTEM_KEY: &str = "auto_totem";
const HITBOX_KEY: &str = "hitbox";

fn notify(host: &dyn mod_api::ClientHost, title: &str, description: &str, token: &str) {
    let toast = ModToast::new(Text::literal(title))
        .description(Text::literal(description))
        .display_time(2500)
        .token(token);
    let _ = host.add_toast(toast);
}

static TOTEM_ITEM: OnceLock<mod_api::ItemKey> = OnceLock::new();

/// Abood Client: client-side combat helpers and player hitbox sizing.
struct AboodClient {
    aura_enabled: AtomicBool,
    totem_enabled: AtomicBool,
    hitbox_enabled: AtomicBool,
    attack_tick: AtomicU32,
    restore_hotbar_slot: AtomicU8,
}

impl Default for AboodClient {
    fn default() -> Self {
        Self {
            aura_enabled: AtomicBool::new(false),
            totem_enabled: AtomicBool::new(false),
            hitbox_enabled: AtomicBool::new(false),
            attack_tick: AtomicU32::new(0),
            restore_hotbar_slot: AtomicU8::new(u8::MAX),
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for AboodClient {
    fn register(&self, registrar: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        let _ = TOTEM_ITEM.set(registrar.item_key("minecraft:totem_of_undying"));

        registrar.register_key_mapping(
            mod_api::KeyRegistration::new(AURA_KEY, "key.keyboard.r")
                .label("Abood Client: Aura"),
        );
        registrar.register_key_mapping(
            mod_api::KeyRegistration::new(TOTEM_KEY, "key.keyboard.g")
                .label("Abood Client: Auto Totem"),
        );
        registrar.register_key_mapping(
            mod_api::KeyRegistration::new(HITBOX_KEY, "key.keyboard.h")
                .label("Abood Client: Hitbox"),
        );
    }

    fn client_tick_pre(
        &self,
        host: &mut dyn mod_api::ClientHost,
        _: &mut mod_api::ClientTickPreEvent,
    ) {
        if host.consume_click(MOD_ID, AURA_KEY) {
            let enabled = !self.aura_enabled.fetch_xor(true, Ordering::Relaxed);
            notify(host, "Abood Client", if enabled { "Aura Enabled" } else { "Aura Disabled" }, "aura-status");
        }
        if host.consume_click(MOD_ID, TOTEM_KEY) {
            let enabled = !self.totem_enabled.fetch_xor(true, Ordering::Relaxed);
            notify(host, "Abood Client", if enabled { "Auto Totem Enabled" } else { "Auto Totem Disabled" }, "totem-status");
        }
        if host.consume_click(MOD_ID, HITBOX_KEY) {
            let enabled = !self.hitbox_enabled.fetch_xor(true, Ordering::Relaxed);
            notify(host, "Abood Client", if enabled { "Hitbox Enabled" } else { "Hitbox Disabled" }, "hitbox-status");
        }

        if !host.playing() {
            return;
        }

        // Auto-attack uses the ordinary attack mapping and only acts on the current
        // crosshair entity. Vanilla reach, cooldown, occlusion and server checks remain.
        if self.aura_enabled.load(Ordering::Relaxed)
            && matches!(
                host.crosshair_target(),
                Some(mod_api::CrosshairTarget::Entity { .. })
            )
            && self.attack_tick.fetch_add(1, Ordering::Relaxed) % 2 == 0
        {
            let _ = host.click_mapping("key.attack");
        }

        if !self.totem_enabled.load(Ordering::Relaxed) {
            return;
        }

        let Some(totem) = TOTEM_ITEM.get().copied() else {
            return;
        };

        // Move a totem from any of the 36 main inventory slots straight to the
        // offhand through the player's normal inventory menu click path. This does
        // not open the inventory screen or temporarily change the selected hotbar slot.
        if host
            .local_held_stack(mod_api::Hand::Off)
            .is_some_and(|stack| stack.item() == totem)
        {
            return;
        }

        let Some(menu) = host
            .local_player()
            .and_then(|player| player.container_menu(host))
        else {
            return;
        };

        // InventoryMenu order: 9..=35 main inventory, 36..=44 hotbar,
        // and 45 offhand. The first matching totem is swapped directly to offhand.
        let Some(slot) = (9..45).find(|&slot| {
            menu.slot(host, slot)
                .flatten()
                .is_some_and(|stack| stack.item() == totem)
        }) else {
            return;
        };

        if menu.click(
            host,
            &[mod_api::MenuClick::Swap {
                slot,
                with: mod_api::SwapWith::Offhand,
            }],
        ).is_ok() {
            notify(host, "Auto Totem Completed", "Totem moved to offhand", "totem-completed");
        }
    }

    fn entity_size(&self, host: &dyn mod_api::Host, event: &mut mod_api::EntitySizeEvent<'_>) {
        if !self.hitbox_enabled.load(Ordering::Relaxed) {
            return;
        }

        let Some(kind) = host
            .entity(event.entity.id())
            .and_then(|entity| entity.kind(host))
        else {
            return;
        };
        if kind.id(host) != "minecraft:player" {
            return;
        }

        // Width, height and eye height are in blocks. Preserve vanilla eye height.
        event.size[0] = 1.2;
        event.size[1] = 2.0;
    }
}

/// Project name.
pub const CLIENT_NAME: &str = "Abood Client";

/// Target Minecraft game version.
pub const TARGET_GAME: &str = "26.3";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_metadata_is_present() {
        assert_eq!(CLIENT_NAME, "Abood Client");
        assert_eq!(TARGET_GAME, "26.3");
    }

    #[test]
    fn feature_ids_are_stable() {
        assert_eq!(MOD_ID, "abood_client");
        assert_eq!(AURA_KEY, "aura");
        assert_eq!(TOTEM_KEY, "auto_totem");
        assert_eq!(HITBOX_KEY, "hitbox");
    }
}
