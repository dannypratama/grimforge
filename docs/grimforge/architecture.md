# GrimForge Architecture Blueprint

This document defines GrimForge's **modules**, **interfaces**, **seams**, **adapters**, and **data contracts** using deep-module principles: large domain behavior behind small, pure interfaces where the interface is the test surface.

See [glossary.md](./glossary.md) for canonical domain vocabulary and [adr/](./adr/) for locked architectural trade-offs.

---

## 1. Native Rust Desktop Architecture (`grimforge-client`, Implemented)

GrimForge runs natively inside the Rust/Ruffle/`egui` desktop client (`dannypratama/grimforge-client`, GPL-3.0-or-later) while keeping upstream directories (`ruffle/`, `host/`, `bot/`, `frontend/`) completely untouched:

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

### Historical Stage 1 Reference (`dannypratama/grimforge`)
Sections below also preserve the original Stage 1 TypeScript/Lua design contracts that guided the 1:1 port into `grimforge_core/` and `grimforge_ui/`.

---

## 2. Deep Core Modules (`src/core/`)

Each module owns one cohesive slice of domain complexity behind a minimal interface.

### 2.1 `src/core/telemetry/` — Telemetry Normalizer & Snapshot Differ *(Slice 1)*
- **Dependency Category:** In-process (pure).
- **Interface:**
  - `normalizeTelemetry(raw: RawTelemetryBundle, options: { capturedAt: string; charPageBadges?: string[] }): NormalizedSnapshot`
  - `diffSnapshots(previous: NormalizedSnapshot, current: NormalizedSnapshot): SnapshotDiff`
- **Implementation Depth Hidden Behind the Interface:**
  - Coerces AQW Flash mixed boolean/numeric fields (`true | 1 | "1"`).
  - Maps `sES` slot codes (`Weapon`, `ar`, `he`, `ba`, `co`, `pe`, `am`, `mi`, `None`), marks the 4 Enhanceable Slots (`ar`, `Weapon`, `he`, `ba`), and interprets `iQty` on Classes as Class Points (`302500` = Rank 10).
  - Parses `sMeta` into typed `BoostMap` (`dmgAll`, `Undead`, `Dragonkin`, `Chaos`, `Elemental`, `Human`, `exp`, `cp`, `rep`, `gold`), filtering traps (`chance`, `anim`, bare numeric refs, `NoSell`, `Bank`).
  - Tolerates partial telemetry (`missingSources: TelemetrySource[]`) when `objdata.json`, `factions.json`, or `house_dump.json` has not been captured yet.
  - Computes deterministic diffs between two `NormalizedSnapshot` records (level gain, new/ranked-up classes, new boost items, rep rank-ups, enhancement upgrades).

### 2.2 `src/core/enhancements/` — Enhancement Advisor *(Slice 1)*
- **Dependency Category:** In-process (pure).
- **Interface:**
  - `planEnhancements(input: { snapshot: NormalizedSnapshot; preferences: AccountPreferences; catalog: GameCatalog; targetItemNames?: string[] }): EnhancementPlan`
- **Implementation Depth Hidden Behind the Interface:**
  - Evaluates all 4 Enhanceable Slots (`ar`, `Weapon`, `he`, `ba`); skips non-enhanceable `co` and `pe`.
  - Resolves current `EnhPatternID` (`1..9`), `EnhLvl`, and player-declared `preferences.enhancementOverrides` (e.g., Awe/Forge overrides when Flash `EnhID` mapping is incomplete).
  - Detects unlocked enhancement tiers on the account (Standard always unlocked; Awe if `Blade of Awe` badge/unlock present; Forge entries gated by Blacksmithing Rep + Forge unlock status).
  - Selects the strongest unlocked **Enhancement Recipe** per active/favorite class and produces prioritized `EnhancementStep[]` (`itemName`, `slot`, `currentPattern`, `currentLevel`, `targetEnhancement`, `shopId`, `verified`, `reason`) plus `lockedUpgrades` pointing toward Forge unlocks.

### 2.3 `src/core/loadout/` — Smart Loadout Solver & Manifest Compiler *(Slice 1)*
- **Dependency Category:** In-process (pure).
- **Interface:**
  - `solveLoadouts(input: { snapshot: NormalizedSnapshot; preferences: AccountPreferences; catalog: GameCatalog; enhancementPlan: EnhancementPlan }): LoadoutBundle`
  - `renderLuaManifest(bundle: LoadoutBundle): string`
- **Implementation Depth Hidden Behind the Interface:**
  - Optimizes **Boost Stacks** across Inventory + Bank under AQW's exact stacking math: highest single item per Boost Category, multiplicative `max(dmgAll) × max(racial)` for damage targets, and slot-economy packing so resource boosts (`exp`/`cp`/`rep`/`gold`) prefer non-enhanceable slots (`co`, `pe`) when available.
  - Enforces **Strict Enhancement Safety**: `Weapon`, `he`, and `ba` are eligible for auto-equip only when `playerLevel - EnhLvl <= maxEnhLevelDelta` (default `5`) and no protected Forge/Awe override is broken. Higher-boost low-`EnhLvl` gear is emitted into `needsEnhancementFirst[]` rather than blindly equipped.
  - Produces Boost-Gear-only presets (`all`, `undead`, `dragonkin`, `chaos`, `elemental`, `human`, `exp_cp`, `rep`, `gold`) leaving active Class untouched, plus optional **Role Presets** (`farm`, `solo`, `support`) pairing Class + Boost Stack.
  - Compiles the concrete **Protection Policy** (protecting favorite classes, utility pets, `ServerUse` boosts, quest/reagent items, and `preferences.pinnedItems`) so Lua only auto-banks unprotected non-equipped AC (`bCoins == true`) gear.
  - Serializes deterministic Lua 5.4 syntax (`accounts/<user>/loadouts.lua`), gating `autoEnhanceSteps` on `verified === true`.

### 2.4 `src/core/auditor/` — Account Auditor & Account-Aware Secrets *(Slice 1)*
- **Dependency Category:** In-process (pure).
- **Interface:**
  - `auditAccount(input: { snapshot: NormalizedSnapshot; previousSnapshot?: NormalizedSnapshot; preferences: AccountPreferences; catalog: GameCatalog; loadouts: LoadoutBundle; enhancements: EnhancementPlan }): AuditReport`
  - `renderAuditMarkdown(report: AuditReport): string`
- **Implementation Depth Hidden Behind the Interface:**
  - Estimates account age from `objData.dCreated` or veteran badges (e.g., Upholder year) and flags unclaimed Book of Lore Years Played milestones (6–15 years).
  - Summarizes owned meta classes, utility pets, crafting resources, enhancement level gaps across all 4 Enhanceable Slots, boost gear flagged `needsEnhancementFirst`, and Forge/Reputation gaps.
  - Evaluates declarative **Account-Aware Secret** & **IoDA** predicates from `data/secrets.json` and `data/ioda-picks.json` against actual ownership (suppressing tips for items already owned and warning against `(IoDA)` unlock traps).
  - Renders 100% auto-generated `accounts/<user>/audit.md` including snapshot progress diffs when a previous snapshot exists.

### 2.5 `src/core/gbot/` — Dual-Mode `.gbot` Compiler, Patcher & Validator *(Slice 2)*
- **Dependency Category:** In-process (pure).
- **Interface:**
  - `patchGbot(rawGbot: unknown, context: BotCompileContext): CompiledBotResult`
  - `compileMissionSpec(spec: MissionSpec, context: BotCompileContext): CompiledBotResult`
  - `validateGbot(rawGbot: unknown): ValidationResult`
- **Implementation Depth Hidden Behind the Interface:**
  - Accepts any upstream (`runtime/grimlite-ri/bots/`) or external community `.gbot` file, preserving Grimlite Ri C# `$type` serialization.
  - Injects a **Pre-Flight Block** (`CmdBankTransfer`, `CmdEquip`, `Boosts`) from `LoadoutBundle`, swaps `Skills` to the account's best owned class rotation from `data/classes.json`, and sets `Server` from `preferences.preferredServer`.
  - Compiles declarative `MissionSpec` files (`data/missions/*.json`) into full validated `.gbot` payloads.

### 2.6 `src/core/synergy/` — Multi-Account Synergy Planner *(Slice 3)*
- **Dependency Category:** In-process (pure).
- **Interface:**
  - `planSynergy(accounts: NormalizedSnapshot[], catalog: GameCatalog): SynergyPlan`
- **Implementation Depth Hidden Behind the Interface:**
  - Compares `N >= 2` accounts across support/DPS roles (`AP`, `LOO`, `SC`, `LR`, `VHL`, etc.), Forge readiness, and Ultra insignias, producing complementary progression priorities and Maid Remake role configs.

---

## 3. Seams & Adapters (Only Where Two Adapters Exist)

Per seam discipline, ports exist strictly where production and test adapters genuinely diverge:

| Seam | Dependency Category | Production Adapter | Test Adapter |
| :--- | :--- | :--- | :--- |
| **`WorkspaceStore`** (`src/adapters/workspace-store.ts`) | Local-substitutable | Node `fs/promises` reading `data/` & `accounts/<user>/` (auto-scaffolds `config.json`, never overwrites `roadmap.md`) | In-memory or temp-dir fixture store |
| **`CharPageFetcher`** (`src/adapters/charpage-fetcher.ts`) | True external (HTTP) | `fetch()` against `account.aq.com/CharPage` with local cache & graceful `--offline` skip | Deterministic fake returning fixture badges |

---

## 4. Application Orchestrator & CLI (`src/app/` & `src/cli/`)

- **`src/app/sync-account.ts`:** `syncAccount(username, options, deps)` coordinates `WorkspaceStore` + optional `CharPageFetcher` + pure core pipeline (`normalizeTelemetry` → `planEnhancements` → `solveLoadouts` → `auditAccount`), archives `snapshots/YYYY-MM-DD.json`, writes `audit.md` and `loadouts.lua`, and returns a compact status object.
- **CLI Entry Point (`npm run grimforge -- <command>`):**
  - `grimforge sync <user> [--offline]` — All-in-one daily sync (also invoked automatically by `plugins/grimforge.lua`).
  - `grimforge sync-all [--offline]` — Syncs all local workspaces under `accounts/` (excluding `_example`).
  - `grimforge audit <user> [--offline]` — Runs audit & prints concise gap summary.
  - `grimforge loadout <user>` — Recompiles `accounts/<user>/loadouts.lua`.
  - `grimforge bot patch <user> <gbotPath> [--role farm|solo|support] [--race ...]` *(Slice 2)*
  - `grimforge bot compile <user> <missionId>` *(Slice 2)*
  - `grimforge synergy <user1> <user2> [...userN]` *(Slice 3)*

---

## 5. Thin In-Game Executor (`plugins/grimforge.lua`)

Replaces separate prototype plugins with a single all-in-one Grimlite Ri Lua 5.4 plugin:

1. **Sync Account (1-Click):** Auto-loads Bank if empty → writes `raw/*.json` → invokes `grimforge sync <user>` via background shell command (graceful notice if Node/CLI unavailable) → hot-reloads `accounts/<user>/loadouts.lua`.
2. **Smart Loadout Panel:**
   - Preset buttons (`All`, `Undead`, `Dragonkin`, `Chaos`, `Elemental`, `Human`, `XP/CP`, `Rep`, `Gold`) — Boost Gear only, preserving active Class.
   - Optional Role Preset buttons (`Farm`, `Solo`, `Support`) — switches Class + Boost Stack together.
   - Optional toggle **Auto-Match Map Race** — detects active monster `sRace` from `world.monsters` on map change.
   - Safe inventory management: moves ONLY unprotected, unequipped AC (`bCoins == 1`) items to Bank when bag slots are needed before `transferToInv` + `equipItem`.
3. **Auto-Enhance Active Set (Explicit 1-Click):**
   - Executes only steps present in `loadouts.lua` where `verified == true`.
   - Loads target enhancement shop (`loadShop` → `isShopLoaded`), logs every action, supports a dry-run preview mode, and never overwrites Forge/Awe tags silently.

---

## 6. Knowledge Catalog Schemas (`data/`)

All catalog files share a common provenance contract:
```json
{
  "verified": true,
  "source": "live-dump | wiki | upstream-gbot",
  "verifiedAt": "2026-12-15"
}
```

| File | Contents | Slice |
| :--- | :--- | :---: |
| `data/milestones.json` | Book of Lore Years Played (6–15 years), badges, free ACs, boost rewards | Slice 1 |
| `data/enhancements.json` | `EnhPatternID` map (`1..9`), Standard/Awe/Forge tiers, unlock prereqs, shop IDs (`verified` gated), and Class/Role Enhancement Recipes | Slice 1 |
| `data/classes.json` | Core Early/Mid/Endgame classes, roles, prerequisites, default Enhancement Recipe refs, and verified skill rotations | Slice 1 |
| `data/shops.json` | Verified Enhancement, Forge, Rep, and Merge Shop IDs | Slice 1 |
| `data/secrets.json` | Account-Aware Secrets & high-ROI shortcuts with declarative ownership predicates | Slice 1 |
| `data/ioda-picks.json` | IoDA anti-regret rules & curated high-ROI picks filtered against owned items | Slice 1 |
| `data/missions/*.json` | Declarative verified Mission Specs compiled into `.gbot` scripts | Slice 2 |

---

## 7. Verification Strategy (TDD)

- **Test Surface = Module Interface:** Tests target `normalizeTelemetry`, `planEnhancements`, `solveLoadouts`, `renderLuaManifest`, `auditAccount`, and `syncAccount`—never internal private helpers.
- **Synthetic Fixtures (`tests/fixtures/`):** Anonymized fixtures modeled on real AQW Flash JSON quirks (mixed `bCoins`/`bEquip`, `sMeta` traps like `chance:.3`, low-`EnhLvl` boost items in Bank, partial telemetry dumps, veteran badges, 50+ AC classes in inventory).
- **Golden Tests:** Snapshot/golden expectations for `LoadoutBundle`, `EnhancementPlan`, `AuditReport`, and compiled `loadouts.lua` output so Phase 4 Rust porting can reuse the exact same verification suite.
