# GrimForge Session Handoff

Read this file first before proposing plans or writing code. It captures locked product decisions, finalized Prototype v2.2 approval, and the exact starting point for Step 3 (Rust Implementation).

---

## 1. Completed Milestones (Ready for Step 3)

- **Step 1 (Audit Real AQW UI Screenshots):** Done. All 12 reference screenshots (now organized under `D:\Apps\Game\GrimForge\references\aqw-ui\`, gitignored) plus custom brand assets (`assets/brand/grimforge-emblem.png`, `assets/brand/grimforge-wordmark.svg`) were audited and pixel-sampled into concrete tokens (`C:\Users\Danny\.gemini\antigravity\brain\d95282c3-b9d7-4fcb-aaa0-213afc6d3294\aqw_visual_audit.md`).
- **Step 2 (UI Prototype v2.2):** Done & verified live in browser (`0` console errors at `1440x900` and `390x844`). Artifact: `C:\Users\Danny\.gemini\antigravity\brain\d95282c3-b9d7-4fcb-aaa0-213afc6d3294\grimforge_prototype_v2.html`.
- **Step 3 — Milestone 1 (Asset Cleanup, Migration & Walking Skeleton):** Done & verified.
- **Step 3 — Milestone 2 (Port `grimforge_core` via TDD — 100% Fixture Parity):** Done & verified (`24/24` tests).
- **Step 3 — Milestone 3 (Live Flash Bridge & Native `egui` UI):** Done & verified (`grimforge_ui` 8/8, `grimforge_core` 24/24, `grimlite_bot` 52/52, `clippy` 0 warnings, `target/debug/grimlite-ri.exe` compiled and startup smoke-tested cleanly).
- **Step 3 — Milestone 4 (Full Rebrand, Packaging & Release):** Done & verified.
- **v0.6 Hardening — Waves 1–4:** Done & verified:
  - **Wave 1 (Legal, Account Safety & Core Correctness):** Official GNU GPL-3.0 `LICENSE` at repo root + enforced in packaging; `is_member_only`/`proc_id`/`is_member` telemetry + catalog referential integrity + `embedded_catalog()` singleton; Pareto pruning, member filter, class readiness, `.gbot` banked-class preflight & upstream `sName`-only Server contract; `bridge.rs` fail-closed `live_room_id`, live Gold & combat (`intState == 2`) guards, and verified Auto-Bank/Equip.
  - **Wave 2 (Concurrency, Zero-Clone 60 FPS & Dock UX):** Single dedicated `grimforge-worker` per tab + `FlashTransport` mockable trait + `generation` cancellation + RAII `BusyGuard` & `WorkerSlotGuard` + non-blocking `Drop` + `wait_until` polling; `Arc<AccountAnalysis>`/`Arc<NormalizedSnapshot>`, lazy Party snapshots, cached `SynergyPlan`/`pretty_json`/`NavLabels`, `OnceLock` display font; Tokio `AsyncFileDialog` for `.gbot` pick/save; fixed `open_accounts_panel`, top-bar click-outside hit-test, 0-frame-lag inline tool hosting (`show_nav_bar` + `show_tool_windows`), and `auto_match_map_race` guards.
  - **Wave 3 (Local Persistence, Account Settings & Maid Feedback):** `grimforge_ui/src/storage.rs` (`StorageRoot`, `<sanitized>_<8hex>` account isolation, atomic `preferences.json`, gzipped `last_snapshot.json.gz`, 12h TTL CharPage cache, safe `<StorageRoot>/reports/` export); Account Settings UI (`en-US`/`id-ID`); accurate multi-tab `MaidPushReport`.
  - **Wave 4 (CI Automation, Cross-Platform Packaging & Docs Sync):** Automated `push`/`pull_request` CI workflow (`.github/workflows/ci.yml`), macOS (`GrimForge.app`) & Linux (`grimforge-*.tar.gz`) branding + `LICENSE` bundling, Android APK relabeling guard, legacy `auditor.rs` copy cleanup, and docs sync.

---

## 2. Locked UI, Branding & Typography Decisions (From Prototype v2.2)

- **Native AQW Visual Language (Zero Tailwind / AI Slop):**
  - Neutral obsidian/charcoal chrome (`#333333`, `#262626`, `#1C1C1C`, `#151515`, `#0D0D0D`, `#000000`), zero blue-slate tint.
  - Metallic AQW gold frames & section headers (`#FFF2A6`, `#FCDB5D`, `#DBA730`, `#C8962E`, `#9F6915`, `#5D3218`).
  - Authentic AQW glossy crimson primary buttons (`#B81A14` -> `#8A0000` -> `#D41818` -> `#EF463E`, gold border `#C8962E`, black-outlined white text), obsidian-gold secondary buttons, gunmetal steel `OFF` buttons, square ruby-gold checkboxes, bronze-gold active tabs (`#634020` -> `#34200E`), and ruby-gold scrollbars (`#CE0000` thumb with gold rim).
- **Layout & Navigation (Split Left Rail, Zero Modals, Zero `PRO`/`CORE` Badges):**
  - **Row 1:** Compact multi-account tab bar (`28px`).
  - **Row 2:** Single-row AQW command bar (`38px`) with Emblem + metallic gold wordmark, GrimForge quick actions (`Sync`, `Enhance`, `Loadout`), live character status + ping, `Start Bot`/`Botting`, `Auto Attack`, `Maid` checkbox, `Cell`/`Pad` quick-jump + refresh, and `Bank`.
  - **Main Split:** `64px` left navigation rail (`LEFT_RAIL_WIDTH`) beside an auto-closing collapsible slide-over dock (`455px` default, `760px` wide on `Bot`/`Packets`/`Tools`/`Maid`/`Options`) with unobstructed AQW Flash viewport on the right.
  - **8 Split 1-Click Left Rail Panels (No `PRO`/`CORE` labels/badges anywhere, separated only by a subtle thin gold divider):**
    1. `Audit` — Account Telemetry, Enhancement Level Audit, Tier 0 Book of Lore checks, Progression Gaps & Milestones (each with a direct `Build .gbot` action), plus the inline **Account-Tailored `.gbot` Generator** (`Steps` / `.gbot JSON` preview, `EnhLvl` warning, `Save .gbot`, and 1-click `Load into Bot`).
    2. `Loadout` — Target Goal & Role Preset (`Farm`, `Solo`, `Support`), AC-only safe Auto-Bank, Auto-Match Map Race, Inventory & Bank Boost Stack Solver (with `EnhLvl` safety guard), Enhancement Advisor (`Standard` / `Awe` / `Forge`), and 1-click `Auto-Enhance All 4 Slots`.
    3. `Party` — Universal `.gbot` Patcher & Multi-Account Synergy Maid coordinator.
    4. *(thin gold divider)* `Bot` — Dedicated Bot Manager (`.gbot` loader/saver, runner controls, `Commands` / `Skills` / `Quests` / `Drops` / `Items` explorer, Command Builder).
    5. `Packets` — Dedicated Packet Suite (Sniffer with click-to-copy, Spammer & Raw Sender, Tamperer & Interceptor).
    6. `Tools` — Loaders & Grabbers (`Shop`, `Quest`, `SWF`, `Grab Map`, `Grab Quests`, `Grab Inventory & Bank`), Fast Travel, Lua Plugins, Hotkeys, Floating Keys toggle.
    7. `Maid` — Maid Remake controller, safety rules, Smart Combat & Aura triggers.
    8. `Options` — Searchable Gameplay toggles, Walk Speed & Stage FPS sliders, Low Resource Mode, Set Spawn Point, Staff Alert test, Live Logs.
- **Language & Copy Rules:**
  - **Default Language:** English (`en-US`), with live switching to Indonesian (`id-ID`). Hook `grimforge_ui` into the existing Fluent locale setting in `app/src/gui/locale.rs` (`app/assets/texts/` already has 37 locales including `en-US` and `id-ID`; `egui_ui/` is hardcoded English).
  - **No Random Abbreviations:** Always use full clear labels (`Packets`, `Options`, `Commands`, `Loadout`, `Disconnect`, `Effects & Animations`, `All Damage`, `Years`, `Inventory`, `Reputation`). Only standard AQW/tech abbreviations are allowed (`Lv`, `HP`, `MP`, `XP`, `AC`, `FPS`, `ID`, `.gbot`, `SWF`, `ms`).
  - Vet all English copy against `humanizer` and Indonesian copy against `humanizer-indonesia`.
- **Brand Assets & Typography:**
  - **Emblem:** `assets/brand/grimforge-emblem.png` (32-bit transparent ARGB, 1254x1254).
  - **Wordmark SVG:** `assets/brand/grimforge-wordmark.svg` (recolored with metallic gold gradient `#FFF2A6` -> `#FCDB5D` -> `#DBA730` -> `#9F6915` + dark bronze outline `#261404`, never plain white).
  - **Author Branding (About Dialog):** `Danny Pratama (@dannypratama / dansverine)`, `github.com/dannypratama/grimforge-client`, upstream attribution `Froztt13/Grimlite-Ri (GPL-3.0-or-later)`.
  - **Fonts:**
    - Panel & dialog titles: `BlackChancery` (installed locally at `C:\Users\Danny\AppData\Local\Microsoft\Windows\Fonts\BlackChancery.TTF`; verify font license before bundling into public repo; fallback `Palatino Linotype, Georgia, serif`).
    - UI body / controls / tabular numbers: clean sans-serif (`Segoe UI` / `egui` proportional sans).
    - Packets / `.gbot` / logs / JSON: `Consolas` / `egui` monospace.

---

## 3. Next Steps: Step 3 Rust Build Roadmap

### Milestone 1: Walking Skeleton & Asset Migration *(Completed)*
1. Split and renamed `SCREENSHOT GAME AQW/` into tracked `assets/brand/` (`grimforge-emblem.png`, `grimforge-wordmark.svg`) and gitignored `references/aqw-ui/` (`aqw-dragon-emblem.png`, `01-game-menu.png`..`11-advanced-options-drops-off.png`).
2. Migrated `data/*.json` (plus `data/missions/*.json`), `tests/fixtures/` (`veteran-mid.raw.json`, `partial-telemetry.raw.json`), and `docs/grimforge/` (plus `glossary.md`, preserving upstream `docs/ARCHITECTURE.md`) from `D:\Apps\Game\AQWorlds`.
3. Updated `.gitignore` to keep `/accounts/` and `/references/` untracked.
4. Added workspace crates `grimforge_core/` (pure Rust domain types + validated embedded catalog loader) and `grimforge_ui/` (AQW-native `egui` theme tokens, bilingual `en-US`/`id-ID` strings, split 8-panel Right Rail + collapsible dock shell).
5. Wired the thin integration seam in `app/src/gui.rs` and `egui_ui/src/lib.rs` while leaving `ruffle/`, `host/`, `bot/`, and `frontend/` untouched.
6. **Gate:** `cargo check --workspace`, `cargo test -p grimlite_bot` (52/52), `cargo test -p grimforge_core` (3/3), `cargo test -p grimforge_ui` (4/4), and `cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings` all pass cleanly.

### Milestone 2: Port `grimforge_core` via TDD (100% Fixture Parity) *(Completed)*
1. Ported all 7 pure-Rust modules from `D:\Apps\Game\AQWorlds\src\core\` via TDD vertical slices:
   - `catalog` (`grimforge_core/src/catalog.rs` — embeds & validates all 6 `data/*.json` catalogs + all 3 `data/missions/*.json` specs)
   - `telemetry` (`grimforge_core/src/telemetry.rs` — `normalize_telemetry` + `diff_snapshots`)
   - `enhancements` (`grimforge_core/src/enhancements.rs` — `plan_enhancements` Standard -> Awe -> Forge recipe planner & `EnhLvl` gap detector)
   - `loadout` (`grimforge_core/src/loadout.rs` — `solve_loadouts` Inventory + Bank Pareto boost stack solver with `maxEnhLevelDelta` safety guard & AC-only auto-bank + `render_lua_manifest`)
   - `auditor` (`grimforge_core/src/auditor.rs` — `audit_account` Book of Lore Years Played, milestones, Account-Aware Secrets, IoDA anti-regret + `render_audit_markdown`)
   - `gbot` (`grimforge_core/src/gbot.rs` — `validate_gbot`, idempotent `patch_gbot` with `GRIMFORGE_PREFLIGHT`, and `compile_mission_spec`)
   - `synergy` (`grimforge_core/src/synergy.rs` — `plan_synergy` / `plan_synergy_at` multi-account Ultra Quartet + Maid Remake planner & `render_synergy_markdown`)
2. **Gate:** `cargo test -p grimforge_core` passes 24/24 (3 unit + 21 integration tests matching Stage 1 TypeScript expectations on `veteran-mid.raw.json` & `partial-telemetry.raw.json`), `cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings` passes with 0 warnings, and `cargo check --workspace` passes cleanly.

### Milestone 3: Live Flash Bridge & Native `egui` UI *(Completed)*
1. Built full AQW-styled `grimforge_ui/` matching Prototype v2.2:
   - `theme.rs`: local `BlackChancery.TTF` display font registration (Palatino/Georgia fallback), neutral obsidian/charcoal chrome, metallic gold frames/rules, glossy crimson primary & obsidian-gold secondary buttons, ruby-gold checkboxes, metric tiles, and inset inputs.
   - `bridge.rs`: strictly non-blocking background worker threads (`grimforge-sync`, `grimforge-loadout`, `grimforge-race`, `grimforge-enhance`) executing `openBank` + `getGameObject` telemetry capture, AC-only safe Auto-Bank + `equipItem`, `world.monsters` dominant race matcher, and verified `%xt%zm%enhanceItemShop%...%` Auto-Enhance with gold-saving guard.
   - `panels/` (`audit.rs`, `loadout.rs`, `party.rs`, `bot_panel.rs`, `packets.rs`, `tools.rs`, `maid.rs`, `options.rs`, `mod.rs`): all 8 split 1-click Right Rail panels including inline Account-Tailored `.gbot` Generator with `Save .gbot` & 1-click `Load into Bot`, Loadout + 4-slot Auto-Enhance, Universal `.gbot` Patcher + Multi-Tab Party Synergy (applying Maid Remake configs directly to follower tabs), Live Sniffer + Raw Sender, Loaders + Quick Fast Travel, Maid controller, Searchable Options + Sliders + Live Logs, and live `en-US`/`id-ID` switching.
2. Wired thin integration seam in `app/src/gui.rs` (native `.gbot` file dialogs, multi-tab snapshot collection for `Party` synergy, follower Maid config sync) while keeping `ruffle/`, `host/`, `bot/`, and `frontend/` untouched.
3. **Gate:** `cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot` (84/84), `cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings` (0 warnings), `cargo build -p grimlite-ri`, and startup smoke test of `target/debug/grimlite-ri.exe` all passed cleanly.

### Milestone 4: Full Rebrand, Packaging & Release *(Completed)*
1. Generated and embedded GrimForge brand assets from `assets/brand/grimforge-emblem.png` and `assets/brand/grimforge-wordmark.svg` (recolored with `#FFF2A6` -> `#FCDB5D` -> `#DBA730` -> `#9F6915` metallic gold gradient + `#261404` dark bronze outline):
   - `assets/brand/grimforge.ico` (multi-size 16..256px Windows icon wired in `app/build.rs`)
   - `assets/brand/grimforge-emblem-64.rgba` (64x64 RGBA window/taskbar icon wired in `app/src/app.rs`)
   - `assets/brand/grimforge-emblem-256.png` & `assets/brand/grimforge-wordmark-gold.png` (embedded in `grimforge_ui/src/brand.rs`, top command bar via `egui_ui::ExternalBrand`, AQW About modal, and `app/src/gui/dialogs/about_dialog.rs`).
2. Updated window titles (`GrimForge`), Win32 `winresource` metadata (`ProductName = "GrimForge"`, `CompanyName = "Danny Pratama"`, `OriginalFilename = "GrimForge.exe"`, GPL-3.0-or-later + Ruffle/Grimlite Ri attribution), right-click/menu/prompt strings, bilingual AQW About modal (`Danny Pratama (@dannypratama / dansverine)`, `github.com/dannypratama/grimforge-client`, `Froztt13/Grimlite-Ri (GPL-3.0-or-later)`), `scripts/build-windows-exe.ps1` (stages `GrimForge.exe` + `bots/` and creates `dist/grimforge-v<ver>-windows-x64.zip`), `.github/workflows/build.yml`, and `.gitignore` (`/dist/`).
3. **Gate:** `cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings` (0 warnings), `cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot -p grimlite_egui` (108/108) + `prompt::tests` (3/3), `.\scripts\build-windows-exe.ps1 -Profile release -Target app -Zip` (`dist/windows/release/GrimForge.exe` 38.7 MB, `dist/grimforge-v0.5.2-windows-x64.zip` 16.6 MB, Win32 `VersionInfo` + DX12 startup smoke test verified), and git remote `origin` connected to `https://github.com/dannypratama/grimforge-client.git` while `ruffle/`, `host/`, `bot/`, and `frontend/` remain untouched.

---

## 4. Environment & Verified Baseline

- **Workspace:** `D:\Apps\Game\GrimForge` (`upstream` = `https://github.com/Froztt13/Grimlite-Ri.git`, shallow `ruffle/` submodule).
- **Stage 1 Reference Engine:** `D:\Apps\Game\AQWorlds` (`src/core/`, `data/`, `tests/fixtures/`, `docs/`).
- **Toolchain:** `rustc 1.99.1`, MSVC 2022 C++ Build Tools, LLVM 23.1.7 (`LIBCLANG_PATH=C:\Program Files\LLVM\bin`).
- **Baseline:** `cargo test -p grimlite_bot` (52/52), `cargo test -p grimlite_egui` (24/24), `cargo test -p grimforge_core` (28/28), `cargo test -p grimforge_ui` (32/32), `prompt::tests` (3/3), `cargo fmt --check -p grimforge_core -p grimforge_ui`, and `cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings` (0 warnings) all pass cleanly.
- **Privacy Rule:** Keep `accounts/`, `dist/`, and `references/` gitignored; automated tests use synthetic fixtures only.
