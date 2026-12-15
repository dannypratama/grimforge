# GrimForge Architecture Blueprint

This document defines GrimForge's **modules**, **interfaces**, **seams**, **adapters**, and **data contracts** using deep-module principles: rich AQW progression intelligence behind small, pure Rust interfaces where the public API is the test surface.

See [glossary.md](./glossary.md) for canonical domain vocabulary, [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) for UI/branding rules, and [adr/](./adr/) for architectural decision history.

---

## 1. Native Rust Desktop Architecture (`grimforge-client`)

GrimForge runs natively inside the Rust / Ruffle (`ruffle-aqw`) / `egui` desktop client (`dannypratama/grimforge-client`, `GPL-3.0-or-later`, Windows x64 Tier-1) while keeping upstream directories (`ruffle/`, `host/`, `bot/`, `frontend/`, `android/`, `headless/`) untouched:

```mermaid
flowchart LR
    subgraph Desktop["app/src/gui.rs & egui_ui (Thin Seam)"]
        NAV["Top Tab Bar & AQW Command Bar (show_nav_bar)"]
        SHELL["grimforge_ui::GrimForgeShell (64px Left Rail + Slide-Over Dock)"]
        TOOLS["Native Inline Tool Hosting (show_tool_windows, 0-frame lag)"]
        DLG["Tokio AsyncFileDialog (.gbot pick/save) -> mpsc::Sender"]
    end

    subgraph Bridge["grimforge_ui::bridge (1 Dedicated Worker per Tab)"]
        W["grimforge-worker (BridgeCommand + generation + RAII BusyGuard + wait_until)"]
        TR["FlashTransport trait (BotTransport prod / MockTransport tests)"]
        ST["grimforge_ui::storage::StorageRoot (atomic preferences.json, last_snapshot.json.gz, 12h CharPage cache, reports/)"]
    end

    subgraph Core["grimforge_core (Pure Rust — JSON in -> Data out, Zero I/O)"]
        CAT["Embedded data/*.json (OnceLock)"]
        PIPE["telemetry -> enhancements -> loadout -> auditor"]
        GBOT["gbot (patch_gbot / compile_mission_spec / validate_gbot)"]
        SYN["synergy (Multi-Tab -> MaidRemakeConfig)"]
    end

    FLASH["Arc<grimlite_bot::Bot> -> Ruffle Flash Host"]

    NAV --> SHELL --> TOOLS
    SHELL <--> W
    W <--> TR <--> FLASH
    W <--> ST
    W --> PIPE & GBOT & SYN
    CAT --> PIPE & GBOT & SYN
    SHELL -. GbotDialogRequest .-> DLG -. GbotDialogEvent .-> SHELL
```

---

## 2. Pure Domain Core (`grimforge_core/src/`)

`grimforge_core` is 100% pure Rust (zero UI, zero Ruffle, zero filesystem or network I/O). Each module owns one cohesive slice of AQW domain complexity behind a minimal interface.

### 2.1 `catalog.rs` — Embedded Validated Knowledge Catalog
- **Interface:** `embedded_catalog() -> &'static GameCatalog`, `parse_game_catalog(...) -> Result<GameCatalog, CatalogError>`
- **Depth:** Embeds all curated `data/*.json` catalogs via `OnceLock`, validates schema & referential integrity (class recipe references, enhancement shop IDs, mission targets), and enforces `verified: bool` provenance metadata.

### 2.2 `telemetry.rs` — Telemetry Normalizer & Snapshot Differ
- **Interface:** `normalize_telemetry(raw: &RawTelemetryBundle, options: &NormalizeOptions) -> NormalizedSnapshot`, `diff_snapshots(previous: &NormalizedSnapshot, current: &NormalizedSnapshot) -> SnapshotDiff`
- **Depth:**
  - Coerces AQW Flash mixed boolean/numeric fields (`true | 1 | "1"`), `bCoins`, `bUpg` (`is_member_only`), and `ProcID`.
  - Maps `sES` slot codes (`Weapon`, `ar`, `he`, `ba`, `co`, `pe`, `am`, `mi`, `None`), marks the 4 Enhanceable Slots (`ar`, `Weapon`, `he`, `ba`), and interprets `iQty` on Classes as Class Points (`302500` = Rank 10).
  - Parses `sMeta` into typed `BoostMap` (`dmgAll`, `Undead`, `Dragonkin`, `Chaos`, `Elemental`, `Human`, `exp`, `cp`, `rep`, `gold`), filtering traps (`chance`, `anim`, bare numeric refs, `NoSell`, `Bank`).
  - Tolerates partial telemetry (`missing_sources`) and computes deterministic diffs between snapshots (level gain, new/ranked-up classes, new boost items, rep rank-ups, enhancement upgrades).

### 2.3 `enhancements.rs` — Enhancement Advisor
- **Interface:** `plan_enhancements(input: &EnhancementPlanInput) -> EnhancementPlan`
- **Depth:**
  - Evaluates all 4 Enhanceable Slots (`ar`, `Weapon`, `he`, `ba`); skips non-enhanceable `co` and `pe`.
  - Resolves current `EnhPatternID` (`1..9`), `EnhLvl`, `ProcID`, and player-declared `AccountPreferences::enhancement_overrides`.
  - Detects unlocked tiers (Standard always unlocked; Awe via `Blade of Awe` badge/unlock; Forge via Blacksmithing Rep + player unlock flags).
  - Selects the strongest unlocked Enhancement Recipe per class/role and emits prioritized `EnhancementStep` items gated by `verified: true` for safe Auto-Enhance, plus `locked_upgrades` pointing toward Forge unlocks.

### 2.4 `loadout.rs` — Smart Loadout Solver
- **Interface:** `solve_loadouts(input: &LoadoutSolverInput) -> LoadoutBundle`
- **Depth:**
  - Optimizes Boost Stacks across Inventory + Bank under AQW's stacking math: highest single item per Boost Category, multiplicative `max(dmgAll) × max(racial)` for damage targets, Pareto pruning, member-only filtering (`is_member`), and slot-economy packing so resource boosts prefer non-enhanceable slots (`co`, `pe`).
  - Enforces enhancement-level safety guards and protects active Forge/Awe procs.
  - Produces 9 Boost-Gear presets (`all`, `undead`, `dragonkin`, `chaos`, `elemental`, `human`, `exp_cp`, `rep`, `gold`) leaving active Class untouched, plus optional Role Presets (`farm`, `solo`, `support`) pairing Class + Boost Stack.
  - Compiles the Protection Policy (protecting favorite classes, utility pets, `ServerUse` boosts, quest/reagent items, and `pinned_items`) so Auto-Bank only moves unprotected unequipped AC (`bCoins == true`) gear.

### 2.5 `auditor.rs` — Account Auditor & Account-Aware Secrets
- **Interface:** `audit_account(input: &AuditInput) -> AuditReport`, `render_audit_markdown(report: &AuditReport) -> String`
- **Depth:**
  - Estimates account age from `objData.dCreated` or veteran badges (e.g., Upholder year) and flags unclaimed Book of Lore Years Played milestones (6–15 years).
  - Summarizes owned meta classes, utility pets, crafting resources, enhancement level gaps across all 4 Enhanceable Slots, boost gear needing enhancement, and Forge/Reputation gaps.
  - Evaluates declarative Account-Aware Secrets & IoDA rules from `data/secrets.json` and `data/ioda-picks.json` against real ownership, suppressing owned items and warning against `(IoDA)` unlock traps.

### 2.6 `gbot.rs` — Dual-Mode `.gbot` Compiler, Patcher & Validator
- **Interface:** `patch_gbot(raw: &Value, ctx: &BotCompileContext) -> Result<CompiledBotResult, GbotError>`, `compile_mission_spec(spec: &MissionSpec, ctx: &BotCompileContext) -> Result<CompiledBotResult, GbotError>`, `validate_gbot(raw: &Value) -> ValidationResult`
- **Depth:**
  - Accepts any upstream (`bots/`) or community `.gbot` file while preserving Grimlite Ri C# `$type` serialization and upstream `sName`-only `Server` contracts.
  - Injects an idempotent `GRIMFORGE_PREFLIGHT` block (`CmdBankTransfer`, `CmdEquip`, `Boosts`), handles banked-class preflight, swaps `Skills` to the account's best owned class rotation from `data/classes.json`, and sets `Server` from `AccountPreferences::preferred_server`.
  - Compiles declarative `MissionSpec` JSON files (`data/missions/*.json`) into validated `.gbot` payloads ready for 1-click **Load into Bot** or disk save.

### 2.7 `synergy.rs` — Multi-Account Synergy Planner
- **Interface:** `plan_synergy(accounts: &[NormalizedSnapshot], catalog: &GameCatalog) -> SynergyPlan`, `render_synergy_markdown(plan: &SynergyPlan) -> String`
- **Depth:**
  - Compares `N >= 2` open account tabs across support/DPS roles (`AP`, `LOO`, `SC`, `LR`, `VHL`, etc.), Forge readiness, and Ultra roles, producing complementary progression priorities and ready-to-push `MaidRemakeConfig` assignments.

---

## 3. Native UI Shell & Async Bridge (`grimforge_ui/src/`)

- **`lib.rs` (`GrimForgeShell`) & `rail.rs`:** 64px Left Rail + collapsible slide-over dock hosting 8 panels (`Audit`, `Loadout`, `Party`, `Bot`, `Packets`, `Tools`, `Maid`, `Options`), using `Arc<AccountAnalysis>` / `Arc<NormalizedSnapshot>` and cached render structures for zero-clone 60 FPS redraws.
- **`bridge.rs` (`FlashBridge`):**
  - One dedicated `grimforge-worker` thread per account tab with `generation` cancellation, RAII `BusyGuard` / `WorkerSlotGuard`, non-blocking `Drop`, and `wait_until` polling.
  - Executes live telemetry capture (`getGameObject` + bank loading), AC-only safe Auto-Bank + `transferToInv` + `equipItem`, `world.monsters` dominant race matching, and verified `%xt%zm%enhanceItemShop%...%` Auto-Enhance gated by fail-closed `live_room_id`, live Gold check, and non-combat (`intState != 2`) safety guards.
- **`storage.rs` (`StorageRoot`):**
  - Per-account isolation under `accounts/<sanitized>_<8hex>/` (gitignored).
  - Atomic writes via `tempfile` for `preferences.json`, gzipped `last_snapshot.json.gz`, 12-hour TTL CharPage badge cache, and Markdown report exports under `<StorageRoot>/reports/`.
- **`theme.rs`, `brand.rs`, `i18n.rs`:** Authentic AQW obsidian/gold/crimson theme, `OnceLock` `BlackChancery` display font loader, embedded brand artwork, and live `en-US` / `id-ID` localization.

---

## 4. Seams & Adapters (Only Where Two Adapters Exist)

| Seam | Dependency Category | Production Adapter | Test Adapter |
| :--- | :--- | :--- | :--- |
| **`FlashTransport`** (`grimforge_ui/src/bridge.rs`) | Live Flash / Ruffle bridge | `BotTransport` wrapping `Arc<grimlite_bot::Bot>` | `MockTransport` for deterministic worker/guard tests |
| **`StorageRoot`** (`grimforge_ui/src/storage.rs`) | Local filesystem persistence | Real workspace `accounts/` directory | Isolated `tempfile::TempDir` per test |
| **CharPage Fetcher** (`grimforge_ui/src/bridge.rs`) | External HTTP (`account.aq.com/CharPage`) | Cached HTTPS fetch (12h TTL, graceful offline fallback) | Cached/fixture badge injection |

---

## 5. Thin Desktop Integration Seam (`app/` & `egui_ui/`)

- `app/src/gui.rs` mounts `GrimForgeShell`, handles native Tokio `AsyncFileDialog` requests for `.gbot` open/save via `mpsc`, collects multi-tab snapshots for the `Party` panel, and applies follower `MaidRemakeConfig` updates across tabs.
- `egui_ui/src/lib.rs` exposes thin inline hosting hooks (`show_nav_bar`, `show_tool_windows`, `ExternalBrand`) so upstream Bot, Packets, Tools, Maid, and Options panels render inside the GrimForge slide-over dock with 0-frame lag.

---

## 6. Knowledge Catalog Schemas (`data/`)

All catalog files carry explicit provenance metadata (`source`, `verified`, `verifiedAt`, `notes`):

| File | Contents |
| :--- | :--- |
| `data/milestones.json` | Book of Lore Years Played (6–15 years), badges, free ACs, boost rewards |
| `data/enhancements.json` | `EnhPatternID` map (`1..9`), Standard/Awe/Forge tiers, unlock prereqs, shop IDs (`verified` gated), and Class/Role Enhancement Recipes |
| `data/classes.json` | Curated Early/Mid/Endgame classes, roles, prerequisites, default Enhancement Recipe refs, and verified skill rotations |
| `data/shops.json` | Enhancement, Forge, Rep, and Merge Shop IDs (`verified: true` only when proven by live dump/fixture) |
| `data/secrets.json` | Account-Aware Secrets & high-ROI shortcuts with declarative ownership predicates |
| `data/ioda-picks.json` | IoDA anti-regret rules & curated high-ROI picks filtered against owned items |
| `data/missions/*.json` | Declarative verified Mission Specs compiled into runnable `.gbot` scripts |

---

## 7. Verification Strategy

- **Test Surface = Module Interface:** Unit and integration tests target `grimforge_core` public entry points (`normalize_telemetry`, `plan_enhancements`, `solve_loadouts`, `audit_account`, `patch_gbot`, `compile_mission_spec`, `plan_synergy`) plus `grimforge_ui` `MockTransport` worker, safety guard, and `StorageRoot` persistence tests.
- **Synthetic Fixtures (`tests/fixtures/`):** Anonymized fixtures modeled on real AQW Flash JSON quirks (`veteran-mid.raw.json`, `partial-telemetry.raw.json`). Never commit real user dumps or credentials.
- **Phase Verification Gate:**
  - `cargo fmt --check -p grimforge_core -p grimforge_ui`
  - `cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings`
  - `cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot -p grimlite_egui`
