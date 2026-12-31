# Meteor upstream source pin

This project tracks the upstream Meteor Client source at an immutable revision so
ports can be audited against the original implementation rather than recreated
from module names.

- Repository: https://github.com/MeteorDevelopment/meteor-client
- Revision: `d55aa7ab3a5f44d4d2d150abc4af78d5ae8ffda7`
- Revision date: 2026-12-25
- Upstream module source root:
  `src/main/java/meteordevelopment/meteorclient/systems/modules`
- Upstream module source tree: 196 Java source files (includes module base,
  category definitions, mode helpers, and nested module helpers; this is not a
  count of independently registered modules).
- Local module inventory: `docs/meteor-module-inventory.md`
- Local native implementation: `src/lib.rs`

## Porting rule

Meteor's JAR is a Fabric/Java mod and is not a Sunrise native mod archive.
Changing the extension or placing the JAR inside an SMOD does not translate its
runtime, mixins, event bus, Minecraft mappings, or Fabric dependencies.

Use the pinned Java source as the behavior reference. Each module must be
ported to Sunrise APIs and tested independently before it is marked complete.
Do not mark a module complete merely because its name or settings appear in the
local catalog.

## Upstream files used for the current audit

- Combat AutoTotem:
  `src/main/java/meteordevelopment/meteorclient/systems/modules/combat/AutoTotem.java`
- Combat CrystalAura:
  `src/main/java/meteordevelopment/meteorclient/systems/modules/combat/CrystalAura.java`
- Player damage prediction:
  `src/main/java/meteordevelopment/meteorclient/utils/player/PlayerUtils.java`
- Damage calculations:
  `src/main/java/meteordevelopment/meteorclient/utils/entity/DamageUtils.java`

Upstream license and attribution are retained under the repository's GPL-3.0
license. Keep the upstream copyright notices when copying or adapting source.
