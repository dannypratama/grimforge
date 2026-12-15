---
status: superseded
---

> **Superseded:** Replaced by the native Rust `grimforge_core` + `grimforge_ui::bridge` architecture embedded directly inside `GrimForge.exe` (no external Lua manifest executor required).

# Hybrid Offline Loadout Manifest and Thin Lua Executor

GrimForge runs loadout optimization, enhancement planning, and protection-policy resolution offline in the core engine, compiling a per-account `loadouts.lua` Loadout Manifest that a single thin in-game plugin (`plugins/grimforge.lua`) executes inside Grimlite Ri.

## Considered Options

- **Standalone live solver in Lua:** Reads live Flash inventory and computes boost stacks on every click. Sees brand-new drops immediately, but duplicates complex solver logic outside the tested core and is difficult to unit-test without an embedded Grimlite Ri runtime.
- **Pre-Flight `.gbot` only:** Avoids a live Lua plugin altogether, but leaves manual play, bossing, and map-hopping without 1-click loadout or auto-enhance support.

## Consequences

- Single source of truth for boost math, strict `EnhLvl` safety, and auto-bank protection—100% unit-testable against fixtures and directly portable to Phase 4 Rust.
- Newly acquired drops appear in optimized loadouts after clicking **Sync Account** (which dumps telemetry, runs `grimforge sync` automatically in the background, and reloads `loadouts.lua` without opening a terminal).
