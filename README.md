# GrimForge

**GrimForge** (`github.com/dannypratama/grimforge-client`) is a native **Rust**, **Ruffle (`ruffle-aqw`)**, and **`egui`** *AdventureQuest Worlds* (AQW) desktop client and deterministic progression companion built as a downstream fork of [**Grimlite Ri**](https://github.com/Froztt13/Grimlite-Ri).

It runs **offline and deterministically** (zero AI API keys, zero Node.js, zero manual Lua plugin setup), combining Grimlite Ri's full `.gbot` / Maid Remake / Packet / Plugin runtime with an integrated AQW-styled **Left Rail** companion for account auditing, boost-stack solving, enhancement planning, Ultra War Room coordination, and account-aware `.gbot` automation.

---

## Highlights

- **Native AQW Companion Shell (`grimforge_ui`):** 64px **Left Rail** + unified per-panel **Compact (`480px`) / Wide (`760px`)** slide-over dock across all 8 panels (`Audit`, `Loadout`, `Party`, `Bot`, `Packets`, `Tools`, `Maid`, `Options`), **Zen Mode (`Ctrl+F12`)**, responsive 2-column Wide layouts, and complete live **`en-US` / `id-ID`** localization.
- **1-Click Account Audit & Live Telemetry:** Captures live Flash telemetry (`objData`, `factions`, `items`, `bankinfo.items`, `houseitems`) plus cached CharPage badges to audit Book of Lore Years Played milestones, `EnhLvl` gaps, Tri-State Endgame Dependency Trees, IoDA anti-regret picks, Account-Aware Secrets, EST Daily/Weekly reset countdowns, Artix Server Boosts (4x Stacker), and real-time Farm Monitor / Near-Cap alerts.
- **Smart Loadout Solver & Safe Auto-Bank:** Solves optimal boost stacks across Inventory and Bank under AQW's multiplicative `dmgAll × racial` stacking rules, protects favorite classes/pets/reagents/pinned items when sweeping AC bag slots, and supports Auto-Match Map Race.
- **Enhancement Advisor & Verified Auto-Enhance:** Recommends Standard → Awe → 19 Forge enhancement recipes per class/combat mode and executes verified enhancement shops safely with live room, Gold, and non-combat guards.
- **Account-Aware Smart Bot Library & Engine Reliability:** Indexes local/community `.gbot` packs (with atomic cache & crash recovery), compiles 26 built-in missions or patches any `.gbot` with your owned classes & Pre-Flight Block, enforces a strict `.gbot` validator/normalizer load gate, protects user gameplay options, supports Story Resume, and provides disconnect-only tiered Auto-Relogin.
- **Ultra War Room & Multi-Tab Party Synergy:** Tracks 4-player Ultra comps, consumable/taunt stock, taunt rotation charts, 1-click LFG callouts, and direct **Maid Remake** pushes across open account tabs.
- **Full Upstream Grimlite Ri Engine:** Preserves `.gbot` execution, Smart Combat, Maid Remake, Packet Sniffer/Spammer/Tamperer, Precision Fast Travel, Protocol Recorder, Lua 5.4 plugins (`docs/PLUGINS.md`), and multi-tab `ruffle-aqw` playback with zero Adobe Flash Player required.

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
3. **Click `Sync`:** GrimForge captures your character, inventory, bank, and factions into local `%APPDATA%/GrimForge` storage (never uploaded or committed to Git).
4. **Use the Left Rail (Compact `480px` or Wide `760px`, or `Ctrl+F12` for Zen Mode):**
   - **`Audit`** — Check Today in AQW boosts/resets, Live Farm Monitor, Book of Lore rewards, Tri-State Dependency Trees, IoDA picks, or compile an account-tailored `.gbot`.
   - **`Loadout`** — Equip optimal boost stacks (`All`, racial presets, `XP/CP`, `Rep`, `Gold`, or `Farm`/`Solo`/`Support` roles), Sweep AC gear, and run verified Auto-Enhance.
   - **`Party`** — Use the Ultra War Room, patch community `.gbot` scripts for your account, or push Maid Remake configs to follower tabs.
   - **`Bot` / `Packets` / `Tools` / `Maid` / `Options`** — Smart Bot Library, Protocol Recorder, Precision Fast Travel, Maid Remake, and unified Account Settings.

See [docs/grimforge/guides/grimlite-quickstart.md](docs/grimforge/guides/grimlite-quickstart.md) for a full walkthrough.

---

## Build from Source

Requires **Rust (`1.99.1`, via `rust-toolchain.toml`)**, MSVC Build Tools + LLVM/Clang (`LIBCLANG_PATH`) on Windows, and Git with submodules enabled.

```powershell
# Clone with the ruffle-aqw submodule
git clone --recursive https://github.com/dannypratama/grimforge-client.git
cd grimforge-client

# Build & package Windows x64 release (outputs dist/windows/release/GrimForge.exe + zip)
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
  - `grimforge_core/` — 100% pure Rust domain engine (telemetry, enhancements, loadout solver, auditor, prerequisites, war room, events/4x boost stacker, session monitor, protocol recorder, `.gbot` validator/compiler/patcher, bot pack resolver, story resume, relogin planner, AI bridge, synergy — zero UI, zero Ruffle, zero I/O)
  - `grimforge_ui/` — Native AQW-styled `egui` shell (`GrimForgeShell`), per-tab async `FlashBridge`, atomic `storage.rs` & `bot_pack_index.rs`, `gbot_gate.rs` & `guarded_host.rs`, complete `en-US` / `id-ID` localization, and 8 responsive Left Rail panels
  - `data/` — Curated, provenance-tracked AQW knowledge catalogs (`classes.json`, `enhancements.json`, `shops.json`, `milestones.json`, `secrets.json`, `ioda-picks.json`, `prerequisites.json`, `ultras.json`, `dailies-weeklies.json`, `boost-ladder.json`, `drop-rates.json`, `factions.json`, `bot-links.json`, `missions/*.json`)
- **Thin Integration Seam:** `app/src/gui.rs` & `egui_ui/src/`
- **Upstream Crates (Read-Only):** `ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`, `android/`

---

## Documentation

- [docs/grimforge/README.md](docs/grimforge/README.md) — Complete GrimForge documentation hub
- [docs/grimforge/architecture.md](docs/grimforge/architecture.md) — Native Rust module map, seams, and data contracts
- [docs/grimforge/DESIGN_SYSTEM.md](docs/grimforge/DESIGN_SYSTEM.md) — AQW visual tokens, Compact/Wide Left Rail layout, typography, and bilingual copy standards
- [docs/grimforge/guides/grimlite-quickstart.md](docs/grimforge/guides/grimlite-quickstart.md) — Quickstart guide for `GrimForge.exe`
- Blueprints: [v0.7](docs/grimforge/V07_BLUEPRINT.md) · [v0.8](docs/grimforge/V08_BLUEPRINT.md) · [v0.9](docs/grimforge/V09_BLUEPRINT.md)
- Upstream Reference: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) · [docs/PLUGINS.md](docs/PLUGINS.md)

---

## Attribution & Credits

GrimForge is created and maintained by **Danny Pratama (`@dannypratama` / `dansverine`)** and builds directly upon these open-source projects:

- **[Grimlite Ri](https://github.com/Froztt13/Grimlite-Ri)** by `Froztt13` — Upstream Rust/Ruffle/`egui` client and bot engine.
- **[Grimlite-Li](https://github.com/Grimlite-Li)** & **[grimlite-li-swf](https://github.com/grimlite-li-swf)** — Base bot architecture and ActionScript 3 host SWF.
- **[ruffle-aqw](https://github.com/muktiarafi/ruffle-aqw)** (incorporating **Mugetsu** and **Turu** patches) — AQW-compatible Ruffle runtime and socket capture/injection hooks.
- **[Ruffle](https://github.com/ruffle-rs/ruffle)** — Open-source Flash Player emulator in Rust (MIT / Apache-2.0).
- **[egui](https://github.com/emilk/egui)** & **[wgpu](https://github.com/gfx-rs/wgpu)** — Immediate-mode GUI and GPU rendering stack (MIT / Apache-2.0).

## License & Disclaimer

- **GrimForge** is licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**, see [LICENSE](LICENSE).
- Third-party components retain their respective copyrights and licenses (see `ruffle/LICENSE.md` for Ruffle's MIT / Apache-2.0 notices).
- *AdventureQuest Worlds* (AQW) and its assets are trademarks and copyrights of **Artix Entertainment, LLC**. GrimForge is an independent, unofficial open-source project and is not affiliated with, endorsed by, or supported by Artix Entertainment, LLC.
