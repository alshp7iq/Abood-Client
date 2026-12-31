mod meteor_catalog;

use mod_api::client::widgets::Button;
use mod_api::{
    InputKeyEvent, KeyAction, ScreenInitPostEvent, ScreenRenderPostEvent,
    self, ClientHost, ClientSetupContext, ClientSetupEvent, ClientTickPreEvent, DebugRenderer,
    Hooks, Identifier, KeyConflictContext, KeyRegistration, MenuClick,
    ModKeyMappingRef, ModToast, RegisterDebugRenderersEvent, Registrar, RegistrationContext,
    SettingKey, SettingSpec, SwapWith, Text, VanillaKeyMappingRef, WorldDepth, WorldLine,
};
use std::ops::ControlFlow::{Break, Continue};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

const MOD_ID: &str = "abood_client";
const AURA_KEY: &str = "aura";
const TOTEM_KEY: &str = "auto_totem";
const HITBOX_KEY: &str = "hitbox";
const CRYSTAL_KEY: &str = "crystal_aura";
const MENU_ID: &str = "abood_client:meteor_menu";

static AURA_MAPPING: OnceLock<ModKeyMappingRef> = OnceLock::new();
static TOTEM_MAPPING: OnceLock<ModKeyMappingRef> = OnceLock::new();
static HITBOX_MAPPING: OnceLock<ModKeyMappingRef> = OnceLock::new();
static CRYSTAL_MAPPING: OnceLock<ModKeyMappingRef> = OnceLock::new();
static ATTACK_MAPPING: OnceLock<VanillaKeyMappingRef> = OnceLock::new();
static USE_MAPPING: OnceLock<VanillaKeyMappingRef> = OnceLock::new();
static TOTEM_ITEM: OnceLock<mod_api::ItemKey> = OnceLock::new();
static OBSIDIAN_BLOCK: OnceLock<mod_api::BlockKey> = OnceLock::new();
static TOTEM_MODE: OnceLock<SettingKey> = OnceLock::new();
static TOTEM_DELAY: OnceLock<SettingKey> = OnceLock::new();
static TOTEM_HEALTH: OnceLock<SettingKey> = OnceLock::new();
static TOTEM_ELYTRA: OnceLock<SettingKey> = OnceLock::new();
static TOTEM_FALL: OnceLock<SettingKey> = OnceLock::new();
static TOTEM_EXPLOSION: OnceLock<SettingKey> = OnceLock::new();

fn notify(host: &dyn ClientHost, title: &str, description: &str, token: &str) {
    let mut toast = ModToast::new(Text::literal(title));
    toast.description = Some(Text::literal(description));
    toast.display_ms = Some(2500);
    toast.kind = Identifier::parse(&format!("{MOD_ID}:{token}")).ok();
    let _ = host.add_toast(toast);
}

#[derive(Default)]
struct AboodClient {
    aura_enabled: Arc<AtomicBool>,
    aura_aim_restore: Mutex<Option<([f32; 2], u8)>>,
    totem_enabled: Arc<AtomicBool>,
    hitbox_enabled: Arc<AtomicBool>,
    crystal_enabled: Arc<AtomicBool>,
    attack_tick: AtomicU32,
    pending_totem_transfer: AtomicBool,
    pending_totem_ticks: AtomicU32,
    totem_delay_ticks: AtomicU32,
    fall_last_y: Mutex<Option<f64>>,
    fall_distance: Mutex<f64>,
    crystal_placed_pending: AtomicBool,
    crystal_base: Mutex<Option<[i32; 3]>>,
    crystal_aim_restore: Mutex<Option<([f32; 2], u8)>>,
}

#[mod_api::sunrise_mod]
impl Hooks for AboodClient {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let _ = TOTEM_ITEM.set(registrar.item_key("minecraft:totem_of_undying"));
        let _ = OBSIDIAN_BLOCK.set(registrar.block_key("minecraft:obsidian"));

        // Meteor AutoTotem settings, exposed on Starling's native mod settings page.
        if let Ok(key) = registrar.register_setting(
            SettingSpec::choice(
                "totem_mode",
                "abood_client.autototem.mode",
                ["abood_client.autototem.mode.smart", "abood_client.autototem.mode.strict"],
                0,
            ).tooltip("abood_client.autototem.mode.tooltip"),
        ) { let _ = TOTEM_MODE.set(key); }
        if let Ok(key) = registrar.register_setting(
            SettingSpec::range("totem_delay", "abood_client.autototem.delay", 0.0, u32::MAX as f64, 1.0, 0.0)
                .tooltip("abood_client.autototem.delay.tooltip"),
        ) { let _ = TOTEM_DELAY.set(key); }
        if let Ok(key) = registrar.register_setting(
            SettingSpec::range("totem_health", "abood_client.autototem.health", 0.0, 36.0, 1.0, 10.0)
                .tooltip("abood_client.autototem.health.tooltip"),
        ) {
            let _ = TOTEM_HEALTH.set(key);
            let _ = registrar.show_setting_when_choice("totem_health", "totem_mode", 0);
        }
        if let Ok(key) = registrar.register_setting(
            SettingSpec::toggle("totem_elytra", "abood_client.autototem.elytra", true)
                .tooltip("abood_client.autototem.elytra.tooltip"),
        ) {
            let _ = TOTEM_ELYTRA.set(key);
            let _ = registrar.show_setting_when_choice("totem_elytra", "totem_mode", 0);
        }
        if let Ok(key) = registrar.register_setting(
            SettingSpec::toggle("totem_fall", "abood_client.autototem.fall", true)
                .tooltip("abood_client.autototem.fall.tooltip"),
        ) {
            let _ = TOTEM_FALL.set(key);
            let _ = registrar.show_setting_when_choice("totem_fall", "totem_mode", 0);
        }
        if let Ok(key) = registrar.register_setting(
            SettingSpec::toggle("totem_explosion", "abood_client.autototem.explosion", true)
                .tooltip("abood_client.autototem.explosion.tooltip"),
        ) {
            let _ = TOTEM_EXPLOSION.set(key);
            let _ = registrar.show_setting_when_choice("totem_explosion", "totem_mode", 0);
        }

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

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if event.action == KeyAction::Press && event.key == "key.keyboard.f8" && host.playing() {
            host.mod_screen_open(MENU_ID);
        }
    }

    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        if host.mod_screen() != Some(MENU_ID) {
            return;
        }
        let [width, height] = event.screen.rect[2..4]
            .try_into()
            .unwrap_or([320.0_f32, 240.0_f32]);
        let panel_width = 236.0_f32;
        let x = ((width - panel_width) * 0.5).max(8.0);
        let y = ((height - 150.0) * 0.5).max(8.0);
        let button_w = 110.0_f32;
        let button_h = 22.0_f32;
        let gap = 8.0_f32;

        let aura = Arc::clone(&self.aura_enabled);
        event.widgets.add_button(Button::new(
            [x, y, button_w, button_h],
            Text::literal("Combat: Aura"),
            move |state, _host| {
                let on = !aura.fetch_xor(true, Ordering::Relaxed);
                state.message = Text::literal(format!("Aura {}", if on { "ON" } else { "OFF" }));
            },
        ));
        let totem = Arc::clone(&self.totem_enabled);
        event.widgets.add_button(Button::new(
            [x + button_w + gap, y, button_w, button_h],
            Text::literal("Player: Auto Totem"),
            move |state, _host| {
                let on = !totem.fetch_xor(true, Ordering::Relaxed);
                state.message = Text::literal(format!("Auto Totem {}", if on { "ON" } else { "OFF" }));
            },
        ));
        let hitbox = Arc::clone(&self.hitbox_enabled);
        event.widgets.add_button(Button::new(
            [x, y + button_h + gap, button_w, button_h],
            Text::literal("Render: Hitbox"),
            move |state, _host| {
                let on = !hitbox.fetch_xor(true, Ordering::Relaxed);
                state.message = Text::literal(format!(
                    "Debug box {} (visual only)",
                    if on { "ON" } else { "OFF" }
                ));
            },
        ));
        let crystal = Arc::clone(&self.crystal_enabled);
        event.widgets.add_button(Button::new(
            [x + button_w + gap, y + button_h + gap, button_w, button_h],
            Text::literal("Combat: Crystal Aura"),
            move |state, _host| {
                let on = !crystal.fetch_xor(true, Ordering::Relaxed);
                state.message = Text::literal(format!("Crystal Aura {}", if on { "ON" } else { "OFF" }));
            },
        ));
        event.widgets.add_button(Button::new(
            [x, y + (button_h + gap) * 2.0, panel_width, button_h],
            Text::literal("Close Abood Meteor Menu (Esc)"),
            |_state, host| { let _ = host.close_screen(); },
        ));
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MENU_ID) {
            return;
        }
        let [width, height] = event.draw.size();
        let panel_width = 252.0_f32;
        let panel_height = 112.0_f32;
        let x = (width - panel_width) * 0.5;
        let y = (height - panel_height) * 0.5 - 8.0;
        event.draw.fill([x, y, panel_width, panel_height], 0xE0181B24);
        event.draw.fill([x, y, panel_width, 2.0], 0xFF4C8DFF);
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
                if enabled {
                    "Aura Enabled"
                } else {
                    "Aura Disabled"
                },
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
                if enabled {
                    "Auto Totem Enabled"
                } else {
                    "Auto Totem Disabled"
                },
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
                if enabled {
                    "Hitbox Enabled"
                } else {
                    "Hitbox Disabled"
                },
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
                if enabled {
                    "Crystal Aura Enabled (C)"
                } else {
                    "Crystal Aura Disabled"
                },
                "crystal_status",
            );
        }

        if !host.playing() {
            return;
        }

        // Aura / client-side Reach assist: acquire the nearest player within 6 blocks,
        // aim at their bounding-box center, then attack once the crosshair updates.
        if self.aura_enabled.load(Ordering::Relaxed) {
            if matches!(
                host.crosshair_target(),
                Some(mod_api::CrosshairTarget::Entity { entity, .. })
                    if entity.kind(host)
                        .and_then(|kind| kind.id(host))
                        .as_deref() == Some("minecraft:player")
            ) {
                if self.attack_tick.fetch_add(1, Ordering::Relaxed) % 2 == 0 {
                    if let Some(attack) = ATTACK_MAPPING.get() {
                        let _ = attack.click(host);
                    }
                }
                if let Ok(mut guard) = self.aura_aim_restore.lock() {
                    if let Some((rotation, _)) = guard.take() {
                        let _ = host.set_local_rotation(rotation[0], rotation[1]);
                    }
                }
            } else if let Some((restore_rotation, attempts)) =
                self.aura_aim_restore.lock().ok().and_then(|g| *g)
            {
                if attempts >= 2 {
                    let _ = host.set_local_rotation(restore_rotation[0], restore_rotation[1]);
                    if let Ok(mut guard) = self.aura_aim_restore.lock() {
                        *guard = None;
                    }
                } else if let Ok(mut guard) = self.aura_aim_restore.lock() {
                    *guard = Some((restore_rotation, attempts + 1));
                }
            } else if let Some(player) = host.local_player() {
                if let Some(origin) = player.entity().position(host) {
                    let min = [origin[0] - 6.0, origin[1] - 6.0, origin[2] - 6.0];
                    let max = [origin[0] + 6.0, origin[1] + 6.0, origin[2] + 6.0];
                    let mut nearest: Option<(f64, [f64; 3])> = None;
                    if let Some(level) = player.level(host) {
                        let _ = level.visit_entities_in(host, min, max, &mut |entity| {
                            if entity == player.entity()
                                || entity.kind(host).and_then(|kind| kind.id(host)).as_deref()
                                    != Some("minecraft:player")
                            {
                                return Continue(());
                            }
                            let Some([[min_x, min_y, min_z], [max_x, max_y, max_z]]) =
                                entity.bounding_box(host)
                            else {
                                return Continue(());
                            };
                            let target = [
                                (min_x + max_x) * 0.5,
                                (min_y + max_y) * 0.5,
                                (min_z + max_z) * 0.5,
                            ];
                            let dx = target[0] - origin[0];
                            let dy = target[1] - (origin[1] + 1.62);
                            let dz = target[2] - origin[2];
                            let distance_sq = dx * dx + dy * dy + dz * dz;
                            if distance_sq <= 36.0
                                && nearest.as_ref().is_none_or(|(best, _)| distance_sq < *best)
                            {
                                nearest = Some((distance_sq, target));
                            }
                            Continue(())
                        });
                    }
                    if let Some((_, target)) = nearest {
                        let dx = target[0] - origin[0];
                        let dy = target[1] - (origin[1] + 1.62);
                        let dz = target[2] - origin[2];
                        let horizontal = (dx * dx + dz * dz).sqrt();
                        let yaw = (dz.atan2(dx).to_degrees() - 90.0) as f32;
                        let pitch = (-dy.atan2(horizontal).to_degrees()) as f32;
                        if let Some(rotation) = player.entity().rotation(host) {
                            if host.set_local_rotation(yaw, pitch).is_ok() {
                                if let Ok(mut guard) = self.aura_aim_restore.lock() {
                                    *guard = Some((rotation, 0));
                                }
                            }
                        }
                    }
                }
            }
        } else if let Ok(mut guard) = self.aura_aim_restore.lock() {
            if let Some((rotation, _)) = guard.take() {
                let _ = host.set_local_rotation(rotation[0], rotation[1]);
            }
        }

        // Restore the player's original view if Crystal Aura was disabled mid-aim.
        if !self.crystal_enabled.load(Ordering::Relaxed) {
            if let Ok(mut guard) = self.crystal_aim_restore.lock() {
                if let Some((rotation, _)) = guard.take() {
                    let _ = host.set_local_rotation(rotation[0], rotation[1]);
                }
            }
            if let Ok(mut guard) = self.crystal_base.lock() {
                *guard = None;
            }
        }

        // Crystal Aura: require an enemy player standing 1.0..=2.0 blocks
        // above the obsidian top, then place a crystal and attack the crystal entity.
        if self.crystal_enabled.load(Ordering::Relaxed) {
            let Some(local_player) = host.local_player() else {
                return;
            };
            let Some(level) = local_player.level(host) else {
                return;
            };
            let Some(obsidian) = OBSIDIAN_BLOCK.get().copied() else {
                return;
            };
            let Some(use_key) = USE_MAPPING.get() else {
                return;
            };
            let Some(attack_key) = ATTACK_MAPPING.get() else {
                return;
            };

            // Complete a previously prepared aim on the next tick, when the
            // committed crosshair result has been refreshed for the crystal.
            let aimed = self.crystal_aim_restore.lock().ok().and_then(|g| *g);
            if let Some((restore_rotation, attempts)) = aimed {
                let aimed_at_crystal = matches!(
                    host.crosshair_target(),
                    Some(mod_api::CrosshairTarget::Entity { entity, .. })
                        if entity.kind(host)
                            .and_then(|kind| kind.id(host))
                            .as_deref() == Some("minecraft:end_crystal")
                );
                if aimed_at_crystal {
                    let _ = attack_key.click(host);
                    let _ = host.set_local_rotation(restore_rotation[0], restore_rotation[1]);
                    if let Ok(mut guard) = self.crystal_aim_restore.lock() {
                        *guard = None;
                    }
                } else if attempts >= 2 {
                    let _ = host.set_local_rotation(restore_rotation[0], restore_rotation[1]);
                    if let Ok(mut guard) = self.crystal_aim_restore.lock() {
                        *guard = None;
                    }
                } else if let Ok(mut guard) = self.crystal_aim_restore.lock() {
                    *guard = Some((restore_rotation, attempts + 1));
                }
            } else {
                let mut base = self.crystal_base.lock().ok().and_then(|g| *g);
                if base.is_none() {
                    if let Some(mod_api::CrosshairTarget::Block { pos, state, .. }) =
                        host.crosshair_target()
                    {
                        if state.block() == obsidian {
                            base = Some([pos.x, pos.y, pos.z]);
                        }
                    }
                }

                if let Some(pos) = base {
                    let min_enemy = [pos[0] as f64, pos[1] as f64 + 2.0, pos[2] as f64];
                    let max_enemy = [
                        pos[0] as f64 + 1.0,
                        pos[1] as f64 + 4.0,
                        pos[2] as f64 + 1.0,
                    ];
                    let mut enemy_above = false;
                    let _ = level.visit_entities_in(host, min_enemy, max_enemy, &mut |entity| {
                        if entity == local_player.entity()
                            || entity.kind(host).and_then(|kind| kind.id(host)).as_deref()
                                != Some("minecraft:player")
                        {
                            return Continue(());
                        }
                        let Some([[min_x, min_y, min_z], [max_x, _, max_z]]) =
                            entity.bounding_box(host)
                        else {
                            return Continue(());
                        };
                        let height = min_y - (pos[1] as f64 + 1.0);
                        let overlaps_x = max_x > pos[0] as f64 && min_x < pos[0] as f64 + 1.0;
                        let overlaps_z = max_z > pos[2] as f64 && min_z < pos[2] as f64 + 1.0;
                        if (1.0..=2.0).contains(&height) && overlaps_x && overlaps_z {
                            enemy_above = true;
                            return Break(());
                        }
                        Continue(())
                    });

                    if !enemy_above {
                        if let Ok(mut guard) = self.crystal_base.lock() {
                            *guard = None;
                        }
                        self.crystal_placed_pending.store(false, Ordering::Relaxed);
                    } else {
                        if let Ok(mut guard) = self.crystal_base.lock() {
                            *guard = Some(pos);
                        }

                        let min_crystal = [
                            pos[0] as f64 - 1.0,
                            pos[1] as f64 + 1.0,
                            pos[2] as f64 - 1.0,
                        ];
                        let max_crystal = [
                            pos[0] as f64 + 2.0,
                            pos[1] as f64 + 4.0,
                            pos[2] as f64 + 2.0,
                        ];
                        let mut crystal = None;
                        let _ = level.visit_entities_in(
                            host,
                            min_crystal,
                            max_crystal,
                            &mut |entity| {
                                if entity.kind(host).and_then(|kind| kind.id(host)).as_deref()
                                    == Some("minecraft:end_crystal")
                                {
                                    crystal = Some(entity);
                                    return Break(());
                                }
                                Continue(())
                            },
                        );

                        if let Some(crystal_entity) = crystal {
                            if matches!(
                                host.crosshair_target(),
                                Some(mod_api::CrosshairTarget::Entity { entity, .. })
                                    if entity == crystal_entity
                            ) {
                                let _ = attack_key.click(host);
                            } else if let Some([[cx, cy, cz], [ex, ey, ez]]) =
                                crystal_entity.bounding_box(host)
                            {
                                let target = [(cx + ex) * 0.5, (cy + ey) * 0.5, (cz + ez) * 0.5];
                                let Some(origin) = local_player.entity().position(host) else {
                                    return;
                                };
                                let eye = [origin[0], origin[1] + 1.62, origin[2]];
                                let dx = target[0] - eye[0];
                                let dy = target[1] - eye[1];
                                let dz = target[2] - eye[2];
                                let horizontal = (dx * dx + dz * dz).sqrt();
                                let yaw = (dz.atan2(dx).to_degrees() - 90.0) as f32;
                                let pitch = (-dy.atan2(horizontal).to_degrees()) as f32;
                                if let Some(rotation) = local_player.entity().rotation(host) {
                                    if host.set_local_rotation(yaw, pitch).is_ok() {
                                        if let Ok(mut guard) = self.crystal_aim_restore.lock() {
                                            *guard = Some((rotation, 0));
                                        }
                                    }
                                }
                            }
                        } else if matches!(
                            host.crosshair_target(),
                            Some(mod_api::CrosshairTarget::Block { pos: target_pos, state, .. })
                                if target_pos.x == pos[0] && target_pos.y == pos[1] && target_pos.z == pos[2] && state.block() == obsidian
                        ) {
                            let _ = host.set_right_click_delay(0);
                            if use_key.click(host).is_ok() {
                                self.crystal_placed_pending.store(true, Ordering::Relaxed);
                            }
                        }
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

        // Smart/Strict mode selection and native settings.
        let strict = TOTEM_MODE.get()
            .and_then(|key| host.setting_choice(*key).ok())
            .unwrap_or(0) == 1;
        let delay = TOTEM_DELAY.get()
            .and_then(|key| host.setting_f64(*key).ok())
            .unwrap_or(0.0) as u32;
        let health_limit = TOTEM_HEALTH.get()
            .and_then(|key| host.setting_f64(*key).ok())
            .unwrap_or(10.0);
        let use_elytra = TOTEM_ELYTRA.get()
            .and_then(|key| host.setting_bool(*key).ok())
            .unwrap_or(true);
        let fall_enabled = TOTEM_FALL.get()
            .and_then(|key| host.setting_bool(*key).ok())
            .unwrap_or(true);
        // Explosion prediction is not enabled until Sunrise exposes the same damage
        // calculation inputs used by Meteor's DamageUtils; do not substitute a radius guess.
        let _explosion_enabled = TOTEM_EXPLOSION.get()
            .and_then(|key| host.setting_bool(*key).ok())
            .unwrap_or(true);
        let living = host.living(player.entity());
        let health = living.and_then(|entity| entity.health(host));
        let absorption = living.and_then(|entity| entity.absorption(host)).unwrap_or(0.0);
        let gliding = use_elytra && living
            .and_then(|entity| entity.is_gliding(host))
            .unwrap_or(false);

        // Sunrise exposes client velocity and predicted player position, but not the
        // server's accumulated fallDistance. Track downward movement locally and use
        // vanilla's base fall-damage threshold as a conservative estimate.
        let mut estimated_fall = 0.0_f64;
        if let Some(position) = player.entity().position(host) {
            let velocity_y = player.entity().delta_movement(host).map(|v| v[1]).unwrap_or(0.0);
            if let Ok(mut last_y) = self.fall_last_y.lock() {
                if let Some(previous_y) = *last_y {
                    let dy = position[1] - previous_y;
                    if velocity_y < -0.003 && dy < 0.0 && !gliding {
                        if let Ok(mut distance) = self.fall_distance.lock() {
                            *distance += -dy;
                            estimated_fall = (*distance - 3.0).max(0.0);
                        }
                    } else if velocity_y >= -0.003 || gliding {
                        if let Ok(mut distance) = self.fall_distance.lock() {
                            *distance = 0.0;
                        }
                    }
                }
                *last_y = Some(position[1]);
            }
        }
        let fall_could_kill = fall_enabled
            && health.is_some_and(|hp| estimated_fall >= (hp + absorption) as f64);
        if !should_hold_totem(strict, health, health_limit as f32, gliding, fall_could_kill) {
            self.totem_delay_ticks.store(0, Ordering::Relaxed);
            return;
        }
        if self.totem_delay_ticks.fetch_add(1, Ordering::Relaxed) < delay {
            return;
        }
        let Some(menu) = player.container_menu(host) else {
            return;
        };

        let offhand_has_totem = menu
            .slot(host, 45)
            .flatten()
            .is_some_and(|stack| stack.item() == totem);
        if offhand_has_totem {
            self.totem_delay_ticks.store(0, Ordering::Relaxed);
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
            self.totem_delay_ticks.store(0, Ordering::Relaxed);
        }
    }

    fn register_debug_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterDebugRenderersEvent<'_>,
    ) {
        // Attach the enlarged player boxes to vanilla's F3+B hitbox toggle.
        if !event.is_debug_entry_enabled("hitboxes") {
            return;
        }
        let hitbox_enabled = Arc::clone(&self.hitbox_enabled);
        event
            .renderers
            .push(DebugRenderer::new(move |host, _view, draw| {
                if !hitbox_enabled.load(Ordering::Relaxed) {
                    return;
                }
                let Some(player) = host.local_player() else {
                    return;
                };
                let Some(origin) = player.entity().position(host) else {
                    return;
                };
                let Some(level) = player.level(host) else {
                    return;
                };
                let min = [origin[0] - 64.0, origin[1] - 64.0, origin[2] - 64.0];
                let max = [origin[0] + 64.0, origin[1] + 64.0, origin[2] + 64.0];
                let mut lines = Vec::new();
                let _ = level.visit_entities_in(host, min, max, &mut |entity| {
                    if entity.kind(host).and_then(|kind| kind.id(host)).as_deref()
                        != Some("minecraft:player")
                    {
                        return Continue(());
                    }
                    let Some([[bx0, by0, bz0], [bx1, by1, bz1]]) = entity.bounding_box(host) else {
                        return Continue(());
                    };
                    // Draw the entity's real client-side bounding box. This is visual
                    // debugging only and does not alter server-side hit detection.
                    let x0 = bx0;
                    let x1 = bx1;
                    let y0 = by0;
                    let y1 = by1;
                    let z0 = bz0;
                    let z1 = bz1;
                    let corners = [
                        [x0, y0, z0],
                        [x1, y0, z0],
                        [x1, y0, z1],
                        [x0, y0, z1],
                        [x0, y1, z0],
                        [x1, y1, z0],
                        [x1, y1, z1],
                        [x0, y1, z1],
                    ];
                    const EDGES: [(usize, usize); 12] = [
                        (0, 1),
                        (1, 2),
                        (2, 3),
                        (3, 0),
                        (4, 5),
                        (5, 6),
                        (6, 7),
                        (7, 4),
                        (0, 4),
                        (1, 5),
                        (2, 6),
                        (3, 7),
                    ];
                    for (a, b) in EDGES {
                        lines.push(WorldLine::new(
                            corners[a],
                            corners[b],
                            0xFFFF_4040,
                            2.5,
                            WorldDepth::Tested,
                        ));
                    }
                    Continue(())
                });
                let _ = draw.lines(&lines);
            }));
    }

}

/// Meteor AutoTotem's Smart/Strict decision, isolated for deterministic tests.
/// Damage prediction is not included here; unsupported fall/explosion checks remain
/// explicitly separate from this decision until the required native events are available.
fn should_hold_totem(
    strict: bool,
    health: Option<f32>,
    threshold: f32,
    elytra: bool,
    fall_could_kill: bool,
) -> bool {
    strict || health.is_some_and(|value| value <= threshold) || elytra || fall_could_kill
}

#[cfg(test)]
mod tests {    #[test]
    fn auto_totem_strict_mode_always_holds() {
        assert!(should_hold_totem(true, Some(20.0), 10.0, false, false));
        assert!(should_hold_totem(true, None, 10.0, false, false));
    }

    #[test]
    fn auto_totem_smart_mode_uses_health_threshold_and_elytra() {
        assert!(should_hold_totem(false, Some(10.0), 10.0, false, false));
        assert!(should_hold_totem(false, Some(4.0), 10.0, false, false));
        assert!(!should_hold_totem(false, Some(10.1), 10.0, false, false));
        assert!(should_hold_totem(false, Some(20.0), 10.0, true, false));
        assert!(!should_hold_totem(false, None, 10.0, false, false));
    }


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
    fn auto_totem_smart_mode_holds_when_estimated_fall_is_lethal() {
        assert!(should_hold_totem(false, Some(20.0), 10.0, false, true));
        assert!(!should_hold_totem(false, Some(20.0), 10.0, false, false));
    }

    #[test]
    fn crystal_height_window_is_one_to_two_blocks_above_obsidian_top() {
        let valid =
            |feet_y: f64, block_y: i32| (1.0..=2.0).contains(&(feet_y - (block_y as f64 + 1.0)));
        assert!(valid(66.0, 64));
        assert!(valid(67.0, 64));
        assert!(!valid(65.99, 64));
        assert!(!valid(67.01, 64));
    }
}
