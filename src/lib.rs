use mod_api::{self, Hooks};
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering},
};

const MOD_ID: &str = "abood_client";
const AURA_KEY: &str = "aura";
const TOTEM_KEY: &str = "auto_totem";
const HITBOX_KEY: &str = "hitbox";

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
            mod_api::KeyRegistration::new(TOTEM_KEY, "key.keyboard.t")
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
            self.aura_enabled.fetch_xor(true, Ordering::Relaxed);
        }
        if host.consume_click(MOD_ID, TOTEM_KEY) {
            self.totem_enabled.fetch_xor(true, Ordering::Relaxed);
        }
        if host.consume_click(MOD_ID, HITBOX_KEY) {
            self.hitbox_enabled.fetch_xor(true, Ordering::Relaxed);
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

        // The swap key is queued for the game's next normal input drain. Restore the
        // previous hotbar selection on a later tick, after the offhand confirms the swap.
        let pending = self.restore_hotbar_slot.load(Ordering::Relaxed);
        if pending != u8::MAX {
            if host
                .local_held_stack(mod_api::Hand::Off)
                .is_some_and(|stack| stack.item() == totem)
            {
                let _ = host.select_hotbar_slot(pending);
                self.restore_hotbar_slot.store(u8::MAX, Ordering::Relaxed);
            }
            return;
        }

        if host
            .local_held_stack(mod_api::Hand::Off)
            .is_some_and(|stack| stack.item() == totem)
        {
            return;
        }

        let Some(inventory) = host.local_inventory() else {
            return;
        };
        let Some(slot) = inventory
            .iter()
            .take(9)
            .position(|stack| stack.as_ref().is_some_and(|stack| stack.item() == totem))
        else {
            return;
        };
        let Some(previous) = host.local_selected_slot() else {
            return;
        };

        if host.select_hotbar_slot(slot as u8).is_ok()
            && host.click_mapping("key.swapOffhand").is_ok()
        {
            self.restore_hotbar_slot.store(previous, Ordering::Relaxed);
        } else {
            let _ = host.select_hotbar_slot(previous);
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
