# Meteor Client for Starling (Abood port)

A native Starling/Sunrise porting project for the upstream [Meteor Client](https://github.com/MeteorDevelopment/meteor-client).

## Target

- Starling 0.9.3
- Minecraft 26.3
- Sunrise SDK pinned in `sunrise-mod.toml`
- Native Rust mod package: `.smod`

## Compatibility goal

The goal is to preserve Meteor's original module structure and behavior: categories, module names, settings, defaults, descriptions, and controls. Fabric integration is replaced with supported Sunrise native APIs so the package can load through Starling's normal mod system and use the logged-in game session.

This is a port, not a menu-only imitation. The existing Abood prototype is not yet a complete Meteor port. A successful native build only proves that the current source compiles and packages; it does not prove that all Meteor modules have been ported or tested in-game.

## Port inventory

The upstream audit found **165 top-level modules** across Combat, Misc, Movement, Player, Render, and World. The tracked checklist is in [docs/meteor-module-inventory.md](docs/meteor-module-inventory.md).

Implementation must preserve upstream settings and behavior wherever the target API allows it. Features that depend on unavailable hooks or server-side authority must be marked as blocked rather than represented by nonfunctional placeholders.

## Build

The pinned Sunrise SDK and build workflow are configured in this repository. GitHub Actions runs the native SDK check, formatting, tests, and `cargo sunrise-mod build`. A downloadable `.smod` is produced only when that workflow succeeds.

## License and attribution

Meteor Client is licensed under GNU GPL v3. This derivative port is therefore licensed under **GPL-3.0-only**. See [LICENSE](LICENSE) and the upstream [Meteor Client repository](https://github.com/MeteorDevelopment/meteor-client). Source changes and the corresponding source code must remain available under GPL-3.0.
