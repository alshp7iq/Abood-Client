# Meteor Combat / AutoTotem — source specification

Upstream source (pinned revision `d55aa7ab3a5f44d4d2d150abc4af78d5ae8ffda7`): https://github.com/MeteorDevelopment/meteor-client/blob/d55aa7ab3a5f44d4d2d150abc4af78d5ae8ffda7/src/main/java/meteordevelopment/meteorclient/systems/modules/combat/AutoTotem.java

Related upstream damage logic:
- `PlayerUtils.possibleHealthReductions`: https://github.com/MeteorDevelopment/meteor-client/blob/d55aa7ab3a5f44d4d2d150abc4af78d5ae8ffda7/src/main/java/meteordevelopment/meteorclient/utils/player/PlayerUtils.java
- `DamageUtils`: https://github.com/MeteorDevelopment/meteor-client/blob/d55aa7ab3a5f44d4d2d150abc4af78d5ae8ffda7/src/main/java/meteordevelopment/meteorclient/utils/entity/DamageUtils.java

This is a source-audit specification, not a claim that the module is implemented in the Starling build.

## Identity

- Category: Combat
- Module name: `auto-totem`
- Description: Automatically equips a totem in your offhand.
- Upstream default mode: `Smart`

## Settings (upstream names, defaults and visibility)

| Setting | Type | Default | Range / choices | Visibility |
|---|---|---:|---|---|
| `mode` | Choice | `Smart` | `Smart`, `Strict` | Always |
| `delay` | Integer | 0 | Minimum 0; no upper bound in source | Always |
| `health` | Integer | 10 | 0–36; slider maximum 36 | Smart only |
| `elytra` | Boolean | true | — | Smart only |
| `fall` | Boolean | true | — | Smart only |
| `explosion` | Boolean | true | — | Smart only |

Original descriptions:
- `mode`: Determines when to hold a totem, strict will always hold.
- `delay`: The ticks between slot movements.
- `health`: The health to hold a totem at.
- `elytra`: Will always hold a totem when flying with elytra.
- `fall`: Will hold a totem when fall damage could kill you.
- `explosion`: Will hold a totem when explosion damage could kill you.

## Upstream behavior that must be preserved

1. Find totems in the player's inventory and count them for the module info string.
2. If no totems remain, clear the `locked` state.
3. Once the configured tick delay has elapsed, Meteor calculates the maximum possible health reduction from nearby end crystals, hostile players within five blocks, beds in dimensions where beds explode, and fall damage. It subtracts that maximum from health plus absorption and compares the result with the configured threshold.
4. In Smart mode, lock when low-health or when the player is actively flying with an Elytra and the Elytra option is enabled. In Strict mode, lock unconditionally.
5. When locked and the offhand does not already contain a totem, move one from the found inventory slot to the offhand.
6. Reset the tick counter after the movement check.
7. On the local player's protected-from-death entity event, reset the tick counter.
8. Expose the lock state only while the module is active; expose the totem count as its info string.

## Exact damage-prediction requirements from upstream

- Explosion prediction is not a simple distance/radius check. Crystal and bed damage use exposure raycasts through block collision shapes, explosion power, distance, armor, resistance and other damage reductions.
- Nearby player threat uses the attacker's actual attack attributes, weapon/enchantment effects, target reductions, friend exclusion, and a five-block range.
- Fall prediction uses the game's accumulated `fallDistance`, Meteor's fall-damage calculation, a water-above check, and respects whether `NoFall` is active.
- `possibleHealthReductions` chooses the largest single possible reduction; it does not add all candidate damages together.

## Current Starling implementation gap

The current native code implements the Smart/Strict decision, inventory transfer, Elytra check, health threshold and a local downward-distance estimate. It does **not** yet implement Meteor-equivalent explosion prediction, hostile-player damage prediction, bed prediction, exact vanilla fall-distance/damage calculation, water checks, or the NoFall integration. The `explosion` setting is currently **not exposed in the Starling UI** because its behavior is not implemented; this avoids presenting a non-functional control. Therefore this module is partial and must not be marked complete or advertised as full Meteor parity.

## Porting constraints

- Preserve the six settings above and the Smart-only visibility rules.
- Sunrise's native settings API supports Toggle, Choice and Range. The port exposes delay from 0 through `u32::MAX` ticks because its tick counter is `u32`; this is the implementation's representational ceiling, whereas Meteor's integer setting has no declared maximum.
- The port must use the supported native inventory/offhand and player-state APIs. Do not report a successful equip until the offhand state confirms it.
- The damage prediction helper and protected-from-death packet/event need explicit Sunrise equivalents. If either is unavailable, mark that part blocked rather than silently approximating it.
- This specification does not authorize changing server-side reach or hitbox behavior.
