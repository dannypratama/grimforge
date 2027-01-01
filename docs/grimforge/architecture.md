# GrimForge Architecture Blueprint

This document defines GrimForge's **modules**, **interfaces**, **seams**, **adapters**, and **data contracts** using deep-module principles: rich AQW progression intelligence behind small, pure Rust interfaces where the public API is the test surface.

See [README.md](./README.md) for the documentation index, [glossary.md](./glossary.md) for canonical domain vocabulary, [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) for UI/branding rules, and [adr/](./adr/) for architectural decision history.

---

## 1. Native Rust Desktop & Android Architecture (`grimforge`)

GrimForge runs natively inside the Rust / Ruffle (`ruffle-aqw`) / `egui` client (`dannypratama/grimforge`, `GPL-3.0-or-later`, Windows x64 Desktop & Android `arm64-v8a`) while keeping core upstream engines (`ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`) strictly read-only:

```mermaid
flowchart LR
    subgraph Desktop["app/src/gui.rs & egui_ui (Thin Seam)"]
        NAV["Top Tab Bar & AQW Command Bar (show_nav_bar)"]
        SHELL["grimforge_ui::GrimForgeShell (64px Left Rail + 480px/760px Dock)"]
        TOOLS["Native Inline Tool Hosting (show_tool_windows, 0-frame lag)"]
        DLG["Tokio AsyncFileDialog (.gbot pick/save) -> mpsc::Sender"]
    end

    subgraph Bridge["grimforge_ui::bridge & Guards (1 Worker per Tab)"]
        W["grimforge-worker (BridgeCommand + generation + RAII BusyGuard + bounded HTTP)"]
        TR["FlashTransport trait (BotTransport prod / MockTransport tests)"]
        GH["guarded_host & gbot_gate (Options Guard, Story Skip, Tiered Relogin, Load Gate)"]
        ST["storage.rs & bot_pack_index.rs (atomic NamedTempFile persistence)"]
    end

    subgraph Core["grimforge_core (100% Pure Rust — Zero UI, Zero I/O)"]
        CAT["Embedded data/*.json (OnceLock)"]
        PIPE["telemetry -> enhancements -> loadout -> auditor -> prerequisites -> war_room"]
        LIVE["events (EST/4x Boosts) + session (Farm Monitor/Near-Cap) + protocol_recorder"]
        BOT["gbot + bot_pack + bot_resolver + story_resume + relogin + ai_bridge + synergy"]
    end

    FLASH["Arc<grimlite_bot::Bot> -> Ruffle Flash Host"]

    NAV --> SHELL --> TOOLS
    SHELL <--> W
    SHELL <--> GH
    W <--> TR <--> FLASH
    W <--> ST
    W --> PIPE & LIVE & BOT
    CAT --> PIPE & LIVE & BOT
    SHELL -. GbotDialogRequest .-> DLG -. GbotDialogEvent .-> SHELL
```

---

## 2. Pure Domain Core (`grimforge_core/src/`)

`grimforge_core` is 100% pure Rust (zero UI, zero Ruffle, zero filesystem or network I/O). Each module owns one cohesive slice of AQW domain complexity behind a minimal interface.

| Module | Primary Entry Points | Responsibility |
| :--- | :--- | :--- |
| **`types.rs`** | `NormalizedSnapshot`, `AccountPreferences`, `BoostMap`, `EnhanceableSlot` | Canonical typed domain structs and serde v1 contracts. |
| **`catalog.rs`** | `embedded_catalog()`, `parse_game_catalog()` | Embeds and validates all curated `data/*.json` catalogs via `OnceLock`, checking referential integrity, prerequisite DAG acyclicity, and `verified: bool` provenance. |
| **`telemetry.rs`** | `normalize_telemetry()`, `diff_snapshots()` | Coerces AQW Flash mixed boolean/numeric fields, parses `sMeta` boosts (filtering traps), maps `sES` slots, and computes deterministic snapshot diffs. |
| **`enhancements.rs`** | `plan_enhancements()` | Evaluates all 4 Enhanceable Slots (`ar`, `Weapon`, `he`, `ba`), protects active Forge procs, selects Standard → Awe → Forge recipes per class/combat mode, and gates Auto-Enhance strictly on `verified: true`. |
| **`acronyms.rs`** | `embedded_acronyms()`, `matches_with_acronyms()` | Expands 137 curated AQW community shorthand aliases across lookup, hard-farms, and Codex search. |
| **`book_of_lore.rs`** | `evaluate_book_of_lore()` | Pure Book of Lore & Account Value evaluator: Badge Vault (category/unclaimed matching), Wheel of Doom WIoDA tracker (`Treasure Potion / 1,000`), Bonus Package Advisor, Free 1,500 AC/yr & Honourable Hero tracker, Valencia Codes checklist, and Membership/AC milestones. |
| **`swf_patch.rs`** | `patch_host_swf_title()` | Runtime in-place SWF constant-pool login title patcher (live AQW release title with gold `GrimForge` fallback). |
| **`loadout.rs`** | `solve_loadouts()` | Full-5-Slot multi-objective solver (`Weapon`, `Armor`, `Helm`, `Cape`, `Pet`) maximizing multiplicative `max(dmgAll) × max(racial)` boost stacks across Inventory + Bank with Pareto pruning, slot-economy packing, and AC-only protection policies. |
| **`auditor.rs`** | `audit_account()`, `render_audit_markdown()` | Estimates account age, audits Book of Lore Years Played milestones (6–15 years), enhancement gaps, missing meta classes, IoDA anti-regret picks, and Account-Aware Secrets. |
| **`prerequisites.rs`** | `evaluate_prerequisites()` | Evaluates Endgame Tri-State Dependency Trees (`Satisfied`, `Missing`, `ManualCheck`) across levels, classes, items, reps, Legion, and story overrides. |
| **`hard_farms.rs`** | `evaluate_hard_farms()`, `HardFarmFilter` | Hard-Farm Material Calculator (32 iconic recipes) summing Inv + Bank with OSS-05 Wiki suffix normalization and OSS-04 collection filters. |
| **`lookup.rs`** | `build_unified_lookup()`, `render_packet_preset()` | Merges verified shops, mission quests, curated advisory IDs, and live `ProtocolRecordLog` captures (`Live-Verified` vs `Advisory`) + safe `%xt%zm%` packet presets. |
| **`updater.rs`** | `GRIMFORGE_RELEASE_VERSION`, `parse_github_release_json()`, `parse_sha256_for_asset()` | Single Source of Truth release version, semver comparison, and `SHA256SUMS.txt` verification parser for GitHub Releases. |
| **`war_room.rs`** | `evaluate_ultra_consumables()`, `format_lfg_callout()` | Powers the Ultra War Room: 4-player comps, consumable stock status (`Ready`, `Low`, `InBank`, `Missing`), Scroll of Enrage warnings, and 1-click LFG callouts. |
| **`events.rs`** | `compute_est_resets()`, `parse_artix_calendar_html()`, `active_seasonal_reminders()`, `evaluate_boost_stacker()` | Deterministic AQW EST (UTC-5) Daily/Weekly reset countdowns, Artix calendar boost parser, Server × Personal 4x Boost Stacker, and monthly seasonal reminders. |
| **`session.rs`** | `SessionMonitor`, `parse_live_packet_event()`, `evaluate_near_cap_alerts()` | AFK-aware live Gold/XP/Rep/Drop-rate telemetry, geometric CDF ETA calculations, and Gold/stack Near-Cap alerts (excluding Rank 10 classes & bank). |
| **`protocol_recorder.rs`** | `ProtocolRecorderLog` | Parses live `world.shopinfo`, `world.questTree`, and `world.myAvatar.items` payloads to collect verified protocol IDs without guesswork. |
| **`gbot.rs`** | `patch_gbot()`, `compile_mission_spec()`, `validate_gbot()`, `normalize_gbot()` | Strict `.gbot` validator & normalizer, idempotent `GRIMFORGE_PREFLIGHT` injection, class rotation patching, and declarative `MissionSpec` compilation. |
| **`bot_pack.rs`** | `extract_bot_pack_metadata()`, `parse_conversion_report_csv()`, `BotPackManifest`, `evaluate_bot_pack_update()` | Extracts metadata, categories, quest IDs, runner notes, and completion tags from local/community `.gbot` packs, plus `GrimForge-Pack` (`bot-pack-latest`, 1,367 `.gbot` scripts) manifest parsing and update checks. |
| **`bot_resolver.rs`** | `resolve_recommended_bots()` | Matches audit gaps and prerequisite nodes to curated `bot-links.json` or indexed local `.gbot` files (prioritizing quest IDs over map names). |
| **`story_resume.rs`** | `prune_completed_story_segments()` | Safely prunes already-completed story quest segments while preserving external jump targets. |
| **`relogin.rs`** | `ReloginGuard`, `build_relogin_server_tiers()` | Disconnect-only tiered Auto-Relogin planner (never fires while InGame or manually stopped). |
| **`ai_bridge.rs`** | `build_account_context_prompt()`, `parse_and_compile_ai_plan()` | Zero-API-key clipboard AI strategy bridge: exports visible account context and compiles validated JSON plans into safe `.gbot` scripts. |
| **`synergy.rs`** | `plan_synergy()`, `render_synergy_markdown()` | Multi-account (`N >= 2`) synergy analyzer and `MaidRemakeConfig` generator. |

---

## 3. Native UI Shell, Async Bridge & Runtime Guards (`grimforge_ui/src/`)

- **`lib.rs` (`GrimForgeShell`), `rail.rs` & `panels/mobile_quick.rs`:** Desktop (`64px`) & collapsible notch-safe Android (`74dp`) Left Rail + per-panel Compact (`480px`) / Wide (`760px`) slide-over dock hosting all 8 panels (`Audit`, `Loadout`, `Ultra & Party`, `Bot`, `Packets`, `Tools`, `Maid`, `Options`), Android-exclusive **Quick Command Deck** (`RailPanel::Quick`), Zen Mode (`Ctrl+F12`), live session packet interceptor (auto-unregistered on `Drop`), and zero-clone 60 FPS cached rendering.
- **`release_checker.rs`:** Non-blocking 24h TTL GitHub Release update checker with SHA-256 verification and Left Rail badge indicator (Desktop notify-only + Android verified in-app APK updater for signed zero-uninstall updates).
- **`bot_pack_downloader.rs` & `host_swf.rs`:** Non-blocking `GrimForge-Pack` manifest check, streaming zip download with progress, SHA-256 verification, safe zip-slip-guarded atomic extraction (1,367 `.gbot` scripts), and runtime SWF login title patch loader.
- **`bridge.rs` (`FlashBridge`):**
  - One dedicated `grimforge-worker` thread per account tab with `generation` cancellation, RAII `BusyGuard` / `WorkerSlotGuard`, non-blocking `Drop`, and `wait_until` polling.
  - Hardened blocking HTTP client (`timeout(6s)`, `Policy::limited(5)`, versioned User-Agent, `2 MiB` response body cap) for optional Artix Calendar and CharPage badge fetches.
  - Executes live telemetry capture, silent bank sync, AC-only safe Auto-Bank & Sweep, `world.monsters` race matching, Precision Fast Travel, and fail-closed verified Auto-Enhance (`live_room_id`, live Gold check, non-combat guard).
- **`gbot_gate.rs` & `guarded_host.rs`:** Central load gate validating/normalizing `.gbot` scripts before handing them to `grimlite_bot`, preserving user gameplay options against noisy script overrides, managing story `SkipCutscenes`, and supervising disconnect-only tiered Auto-Relogin.
- **`storage.rs` (`StorageRoot`) & `bot_pack_index.rs`:**
  - Per-account isolation under `%APPDATA%/GrimForge/accounts/<sanitized>_<8hex>/` (never committed to Git).
  - All disk writes (`preferences.json`, `last_snapshot.json.gz`, 12h CharPage & Calendar caches, `bot_recovery.json`, `bot_pack_index.json`, and Markdown exports) use atomic `tempfile::NamedTempFile::new_in(parent)` + `persist()` so Windows overwrites never fail or leave corrupt files.
- **`theme.rs`, `brand.rs`, `i18n.rs`, `panels/`:** Authentic AQW obsidian/gold/crimson widgets (`aqw_primary_btn`, `aqw_secondary_btn`, `aqw_pill`, `responsive_two_columns`, pixel-measured `kv_row`), `OnceLock` `BlackChancery` font loader, embedded brand artwork, complete `en-US` / `id-ID` localization, and 8 modular panels + Android Quick Command Deck + inline 14-chapter categorized Codex.

---

## 4. Seams & Adapters (Only Where Two Adapters Exist)

| Seam | Dependency Category | Production Adapter | Test Adapter |
| :--- | :--- | :--- | :--- |
| **`FlashTransport`** (`grimforge_ui/src/bridge.rs`) | Live Flash / Ruffle bridge | `BotTransport` wrapping `Arc<grimlite_bot::Bot>` | `MockTransport` for deterministic worker/guard tests |
| **`StorageRoot`** (`grimforge_ui/src/storage.rs`) | Local filesystem persistence | OS app-data directory (`%APPDATA%/GrimForge`) | Isolated `tempfile::TempDir` per test |
| **External HTTP Fetchers** (`grimforge_ui/src/bridge.rs`) | `account.aq.com/CharPage` & `artix.com/calendar/` | Bounded HTTPS fetch (12h TTL cache, offline-safe fallback) | Fixture payload injection |

---

## 5. Thin Desktop & Android Integration Seams (`app/`, `egui_ui/`, `android/`)

- `app/src/gui.rs` mounts `GrimForgeShell`, syncs localized `NavLabels`, handles native Tokio `AsyncFileDialog` requests via `mpsc`, collects multi-tab snapshots for `Party`, and pushes follower `MaidRemakeConfig` updates across tabs.
- `android/src/lib.rs` mounts `GrimForgeShell::show_mobile` + `GuardedFlashHost` + Android SAF `.gbot` / folder pickers on top of upstream's untouched `GameActivity` / Ruffle / Vulkan / `GrimliteService` runtime (`com.grimforge.client`).
- `egui_ui/src/lib.rs` & `egui_ui/src/bot_managers/mod.rs` expose thin inline hosting hooks (`show_nav_bar`, `show_tool_windows`, `ExternalBrand`) plus narrow-dock responsive `Explorer | Builder` and horizontal scroll fallbacks so upstream tools render cleanly in both Compact (`480px`) and Wide (`760px`) dock modes.

---

## 6. Knowledge Catalog Schemas (`data/`)

All catalog files carry explicit provenance metadata (`source`, `verified`, `verifiedAt`, `notes`):

| File | Contents |
| :--- | :--- |
| `data/milestones.json` | Book of Lore Years Played (6–15 years), badges, free ACs, boost rewards |
| `data/enhancements.json` | `EnhPatternID` map (`1..9`), Standard/Awe/Forge tiers, unlock prereqs, `verified`-gated shop IDs, and Class/Role Enhancement Recipes |
| `data/classes.json` | Curated Early/Mid/Endgame classes, roles, prerequisites, default Enhancement Recipe refs, and verified skill rotations |
| `data/shops.json` | Enhancement, Forge, Rep, and Merge Shop IDs (`verified: true` only when proven by live dump/fixture) |
| `data/secrets.json` | Account-Aware Secrets & high-ROI shortcuts with declarative ownership predicates |
| `data/ioda-picks.json` | IoDA anti-regret rules & curated high-ROI picks filtered against owned items |
| `data/prerequisites.json` | Tri-State Endgame Dependency Trees (Forge, Endgame Classes, +51% Weapons, Ultras) |
| `data/acronyms.json` | 137 AQW community shorthand aliases for lookup, hard-farms, and Codex search |
| `data/book-of-lore.json` | 28 badge claim mappings, 27 farmable badges, 4 Bonus Package picks, 5 Valencia Codes, and 3 Free AC calendar events |
| `data/hard-farms.json` | 32 iconic AQW hard-farm & merge material recipes (`OSS-03`/`04`) |
| `data/lookup-index.json` & `data/packet-presets.json` | Curated Quest/Shop advisory lookup index (`OSS-19`) and safe QoL/crafting packet presets (`OSS-20`) |
| `data/ultras.json` | Ultra Boss War Room 4-player comps, consumable requirements, and taunt rotation charts |
| `data/dailies-weeklies.json` | Actionable daily/weekly checklists and one-click mission links |
| `data/boost-ladder.json` | Damage/resource boost progression ladder |
| `data/drop-rates.json` & `data/factions.json` | Curated drop-rate references (for Session Monitor ETA) and faction metadata |
| `data/bot-links.json` | Curated mapping from audit/prerequisite gaps to recommended bot targets |
| `data/missions/*.json` | 26 declarative verified Mission Specs compiled into runnable `.gbot` scripts |

---

## 7. Verification Strategy

- **Test Surface = Module Interface + Headless UI Geometry:** Unit and integration tests cover all `grimforge_core` public entry points, `grimforge_ui` `MockTransport` worker & safety guards, atomic Windows `StorageRoot` & `bot_pack_index` persistence, `i18n` copy hygiene, and headless `egui` layout/width/footer-bounds checks across all 8 panels in Compact (`480px`) & Wide (`760px`) modes for both `en-US` and `id-ID`.
- **Synthetic Fixtures (`tests/fixtures/`):** Anonymized fixtures modeled on real AQW Flash JSON quirks (`veteran-mid.raw.json`, `partial-telemetry.raw.json`). Never commit real user dumps or credentials.
- **Mandatory Release Verification Gate:**
  ```powershell
  cargo fmt --check -p grimforge_core -p grimforge_ui
  cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings
  cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot -p grimlite_egui
  ```
