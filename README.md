# GrimForge

**GrimForge** (`github.com/dannypratama/grimforge-client`) is a native **Rust**, **Ruffle (`ruffle-aqw`)**, and **`egui`** *AdventureQuest Worlds* (AQW) desktop client and deterministic progression companion built as a downstream fork of [**Grimlite Ri**](https://github.com/Froztt13/Grimlite-Ri).

It runs **offline and deterministically** (zero AI API keys, zero Node.js, zero manual Lua plugin setup), combining Grimlite Ri's full `.gbot` / Maid Remake / Packet / Plugin runtime with an integrated AQW-styled **Left Rail** companion for account auditing, boost-stack solving, enhancement planning, and account-adapted `.gbot` generation.

---

## Highlights

- **Native AQW Companion Shell (`grimforge_ui`):** 64px **Left Rail** + collapsible slide-over dock with 8 one-click panels (`Audit`, `Loadout`, `Party`, `Bot`, `Packets`, `Tools`, `Maid`, `Options`), zero modal clutter, and live `en-US` / `id-ID` switching.
- **1-Click Account Audit:** Captures live Flash telemetry (`objData`, `factions`, `items`, `bankinfo.items`, `houseitems`) plus cached CharPage badges to audit Book of Lore Years Played milestones, `EnhLvl` gaps, IoDA anti-regret picks, and Account-Aware Secrets.
- **Smart Loadout Solver & Safe Auto-Bank:** Solves optimal boost stacks across Inventory and Bank under AQW's multiplicative `dmgAll × racial` stacking rules, protects favorite classes/pets/reagents/pinned items when freeing AC bag slots, and supports Auto-Match Map Race.
- **Enhancement Advisor & Verified Auto-Enhance:** Recommends Standard → Awe → Forge enhancement recipes per class/role and executes verified enhancement shops safely with live Gold and non-combat guards.
- **Dual-Mode `.gbot` Generator & Patcher:** Compiles declarative built-in missions or patches any upstream/community `.gbot` with your account's owned classes, optimal gear Pre-Flight Block, and preferred server, plus 1-click **Load into Bot**.
- **Multi-Tab Party Synergy:** Coordinates multiple open account tabs into Ultra Boss comps and pushes **Maid Remake** configs directly to follower tabs.
- **Full Upstream Grimlite Ri Engine:** Preserves `.gbot` execution, Smart Combat, Maid Remake, Packet Sniffer/Spammer/Tamperer, Lua 5.4 plugins (`docs/PLUGINS.md`), and multi-tab `ruffle-aqw` playback with zero Adobe Flash Player required.

---

## Platform Support Policy (Windows-First)

| Platform | Support Tier | Notes |
| :--- | :---: | :--- |
| **Windows (x64 Desktop)** | **Tier-1 (Official)** | Primary target and default GitHub Releases artifact (`GrimForge.exe`). |
| **macOS / Linux (Desktop)** | **Experimental** | Build from source (or opt-in via manual GitHub Actions dispatch). |
| **Android & Headless** | **Upstream-Only** | Retained unmodified from `Froztt13/Grimlite-Ri` for clean upstream merges; GrimForge UI is not integrated. |

---

## Quick Start (Windows x64)

1. **Download or Build:** Grab `grimforge-*-windows-x64.zip` from **Releases** (or build from source below) and extract it.
2. **Launch `GrimForge.exe`:** Log in to your AQW account (or save multiple accounts and click **`+`** in the top tab bar for multi-tab play).
3. **Click `Sync`:** GrimForge reads your character, inventory, bank, and factions into local storage (`accounts/`, gitignored).
4. **Use the Left Rail:**
   - **`Audit`** — Review unclaimed Book of Lore rewards, enhancement gaps, IoDA picks, or build & load an account-tailored `.gbot`.
   - **`Loadout`** — Equip optimal boost stacks (`All`, racial presets, `XP/CP`, `Rep`, `Gold`, or `Farm`/`Solo`/`Support` roles) and run verified Auto-Enhance.
   - **`Party`** — Patch community `.gbot` scripts for your account or sync Maid Remake across open tabs.
   - **`Bot` / `Packets` / `Tools` / `Maid` / `Options`** — Full native Grimlite Ri automation suite.

See [docs/grimforge/guides/grimlite-quickstart.md](docs/grimforge/guides/grimlite-quickstart.md) for a step-by-step walkthrough.

---

## Build from Source

Requires **Rust (`1.99.1`, via `rust-toolchain.toml`)**, MSVC Build Tools + LLVM/Clang (`LIBCLANG_PATH`) on Windows, and Git with submodules enabled.

```powershell
# Clone with the ruffle-aqw submodule
git clone --recursive https://github.com/dannypratama/grimforge-client.git
cd grimforge-client

# Build & package Windows x64 release (outputs dist/windows/release/GrimForge.exe)
./scripts/build-windows-exe.ps1 -Profile release -Target app -Zip

# Or build directly with Cargo
cargo build --release -p grimlite-ri --no-default-features --features software_video,external_video,lzma,jpegxr
```

### Development Checks

```powershell
cargo fmt --check -p grimforge_core -p grimforge_ui
cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings
cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot -p grimlite_egui
```

<details>
<summary>Experimental macOS / Linux Build Commands</summary>

- **macOS (Apple Silicon):** `./scripts/build-macos-app.sh --release` (produces `target/release/bundle/GrimForge.app`)
- **Linux (x64):** Install dependencies from `.github/linux-dependencies.txt`, then run `./scripts/build-linux.sh --release --target app`

</details>

---

## Workspace Architecture

GrimForge keeps upstream Grimlite Ri crates strictly isolated for clean upstream merges:

- **GrimForge Crates & Data:**
  - `grimforge_core/` — Pure Rust domain engine (telemetry normalizer, enhancement advisor, boost-stack loadout solver, account auditor, `.gbot` compiler/patcher, multi-account synergy planner — zero UI, zero Ruffle, zero I/O)
  - `grimforge_ui/` — Native AQW-styled `egui` shell (`GrimForgeShell`), dedicated per-tab async `FlashBridge`, atomic local `storage.rs`, bilingual `i18n.rs`, and 8 Left Rail panels
  - `data/` — Curated, provenance-tracked AQW knowledge catalogs (`classes.json`, `enhancements.json`, `shops.json`, `milestones.json`, `secrets.json`, `ioda-picks.json`, `missions/*.json`)
- **Thin Integration Seam:** `app/src/gui.rs` & `egui_ui/src/lib.rs`
- **Upstream Crates (Read-Only):** `ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`, `android/`

---

## Documentation

- [docs/grimforge/V07_BLUEPRINT.md](docs/grimforge/V07_BLUEPRINT.md) — Current v0.7 roadmap and feature checklist
- [docs/grimforge/architecture.md](docs/grimforge/architecture.md) — Native Rust module map, seams, and data contracts
- [docs/grimforge/DESIGN_SYSTEM.md](docs/grimforge/DESIGN_SYSTEM.md) — AQW visual tokens, Left Rail layout, typography, and copy standards
- [docs/grimforge/guides/grimlite-quickstart.md](docs/grimforge/guides/grimlite-quickstart.md) — Quickstart guide for `GrimForge.exe`
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Upstream Grimlite Ri workspace architecture
- [docs/PLUGINS.md](docs/PLUGINS.md) — Upstream Lua 5.4 plugin development guide

---

## Attribution & Credits

GrimForge is created and maintained by **Danny Pratama (`@dannypratama` / `dansverine`)** and builds directly upon these open-source projects:

- **[Grimlite Ri](https://github.com/Froztt13/Grimlite-Ri)** by `Froztt13` — Upstream Rust/Ruffle/`egui` client and bot engine.
- **[Grimlite-Li](https://github.com/Froztt13/Grimlite-Li)** & **[grimlite-li-swf](https://github.com/Froztt13/grimlite-li-swf)** — Base bot architecture and ActionScript 3 host SWF.
- **[ruffle-aqw](https://github.com/muktiarafi/ruffle-aqw)** (incorporating **Mugetsu** and **Turu** patches) — AQW-compatible Ruffle runtime and socket capture/injection hooks.
- **[Ruffle](https://github.com/ruffle-rs/ruffle)** — Open-source Flash Player emulator in Rust (MIT / Apache-2.0).
- **[egui](https://github.com/emilk/egui)** & **[wgpu](https://github.com/gfx-rs/wgpu)** — Immediate-mode GUI and GPU rendering stack (MIT / Apache-2.0).

## License & Disclaimer

- **GrimForge** is licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**, see [LICENSE](LICENSE).
- Third-party components retain their respective copyrights and licenses (see `ruffle/LICENSE.md` for Ruffle's MIT / Apache-2.0 notices).
- *AdventureQuest Worlds* (AQW) and its assets are trademarks and copyrights of **Artix Entertainment, LLC**. GrimForge is an independent, unofficial open-source project and is not affiliated with, endorsed by, or supported by Artix Entertainment, LLC.
