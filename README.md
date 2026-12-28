# Abood Client — Horizon 26.3

This repository is a **project scaffold** pinned to the Horizon Minecraft 26.3 SDK.

## Current status

The repository structure, metadata, tests, and GitHub Actions workflow are included.
The following requested gameplay features are **not implemented** in this archive:

- KillAura / automatic attacking
- AutoTotem
- Hitbox expansion

The pinned public template establishes the project format, but it does not establish
that the required client-side combat and entity-collision APIs are available. The
source intentionally does not pretend these features work. Do not treat this ZIP
as a finished cheat or an installable, tested HMOD.

## Files

- `Cargo.toml` — Rust package and Horizon API dependency
- `horizon-mod.toml` — Horizon 26.3 SDK pins
- `src/lib.rs` — project entry point and metadata tests
- `.github/workflows/build.yml` — validation and native HMOD build workflow

## Build

Push these files to the `main` branch. GitHub Actions runs formatting/tests,
installs the builder matching the pinned Horizon revision, fetches the SDK,
and attempts to build the HMOD. The artifact is available only if that build
succeeds.

## Safety

Use gameplay modifications only in worlds/servers where you have permission.
This project contains no anti-cheat bypass, stealth, or evasion functionality.
