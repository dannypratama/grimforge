---
status: superseded
---

> **Superseded:** The pure TypeScript core was ported 1:1 into native Rust (`grimforge_core` + `grimforge_ui`) inside `dannypratama/grimforge-client` with upstream directories isolated for clean merges.

# Two-Repo Strategy and Port-Ready Core for Phase 4 Branded Client

`dannypratama/grimforge` (MIT) stays focused on the standalone TypeScript core engine, verified `data/` catalogs, CLI, and Lua plugin, while the future branded desktop client (`dannypratama/grimforge-client`, GPL-3.0 fork of Grimlite Ri) will live in a separate Phase 4 repository.

## Considered Options

- **Immediate Rust fork of Grimlite Ri:** Delivers a single `.exe` upfront, but slows feature iteration behind heavy Ruffle/Rust builds, cross-platform binary maintenance, and continuous upstream rebases before GrimForge's UX and solver stabilize.
- **Single monorepo (GPL-3.0):** Mixes a massive upstream Rust/Ruffle git history with TypeScript tooling and complicates clean upstream Grimlite Ri syncing.

## Consequences

- Core modules under `src/` must remain pure (`JSON in → JSON out`), decoupled from CLI and filesystem I/O, and verified with golden test fixtures so they can be embedded or ported cleanly to a Rust crate in Phase 4 with guaranteed behavioral parity.
- MIT licensing on `dannypratama/grimforge` remains legally compatible with embedding into a GPL-3.0 downstream client while keeping the standalone engine maximally reusable.
