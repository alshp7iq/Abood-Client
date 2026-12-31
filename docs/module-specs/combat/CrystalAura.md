# Meteor Combat / CrystalAura — source specification

Upstream source (pinned revision `d55aa7ab3a5f44d4d2d150abc4af78d5ae8ffda7`):
https://github.com/MeteorDevelopment/meteor-client/blob/d55aa7ab3a5f44d4d2d150abc4af78d5ae8ffda7/src/main/java/meteordevelopment/meteorclient/systems/modules/combat/CrystalAura.java

This is an audit specification, not a claim that CrystalAura is implemented in the Starling build.

## Upstream structure

Meteor CrystalAura is a target-selection, damage-scoring, placement, switching, and crystal-breaking module. Its settings are split into these groups:

- General: target range (10 default), movement prediction (off), minimum target damage (6), maximum self damage (6), anti-suicide (on), ignore naked players (off), rotation (on), yaw-step mode and maximum yaw steps, and entity-type filtering (players, wardens, withers by default).
- Switch: auto-switch mode (Normal), switch delay (0), no-gap-switch (on), no-bow-switch (on), anti-weakness (on).
- Place: place (on), place delay (0), place range (4.5), walls range (4.5), 1.12 placement (off), support mode (Disabled), support delay (1).
- Face Place: face-place (on), health threshold (8), armor durability threshold (2%), missing-armor trigger (off), and force-face-place keybind.
- Break: break (on), break delay (0), smart delay (off), break range (4.5), walls range (4.5), only-own (off), break attempts (2), minimum crystal age (0), attack frequency (25/s), fast-break (on).
- Pause: pause-on-use (Place), pause-on-mine (None), pause-on-lag (on), selected pause modules (BedAura), and pause health (5).
- Render: swing mode (Both), render mode (Normal), placement rendering (on), place render time (10), break rendering (off), break render time (13), smoothness (10), gradient height (0.7), and render duration settings.

The list above records the audited settings visible in the upstream source segment; it is not asserted to be a complete transcription of every render option or helper.

## Required upstream behavior

The original module does substantially more than detect an obsidian block and click use/attack. It searches candidate placement positions and eligible target entities, calculates crystal damage to targets and self, applies anti-suicide and face-place decisions, respects block visibility/ranges, handles inventory switching and weakness, tracks crystal spawn/break timing and ownership, and coordinates pause conditions and render state.

A faithful port must preserve these decisions and their defaults, not just the module name or a subset of toggles.

## Current Starling implementation gap

The current `src/lib.rs` prototype is **not Meteor CrystalAura parity**. It only:
- starts from the obsidian block currently under the crosshair;
- checks whether a player entity overlaps a narrow region above that block;
- attempts to use the selected item to place a crystal;
- searches nearby crystal entities and aims/attacks one.

It does not implement Meteor's candidate-position search, target scoring, crystal damage calculations, anti-suicide, face-place, auto-switch, weakness handling, placement/break ranges and wall checks, timing/ownership logic, pause settings, or full render settings. It also has no in-game validation proving that placement and breaking work reliably on multiplayer servers.

Do not describe this prototype as a complete or reliable CrystalAura. Do not expose settings as implemented unless their behavior is actually wired and tested.

## Porting constraints

- Keep the upstream source revision pinned and retain GPL-3.0 attribution.
- Port and test placement, damage scoring, switching, breaking, and pause behavior as separate verifiable pieces.
- Server-side hit validation and server damage rules remain authoritative; client-side aiming or enlarged visuals cannot bypass them.
