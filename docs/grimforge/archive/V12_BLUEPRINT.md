# GrimForge v0.12 Blueprint — Stability, Mobile Parity, Multi-Slot Solver & UX Overhaul

**Status:** Active Blueprint (`v0.12.0`)
**Last Updated:** 2026-12-31
**Scope:** Strictly inside `grimforge_core/`, `grimforge_ui/`, `data/`, thin seams (`app/`, `egui_ui/`, `android/`), `docs/grimforge/`. Zero edits to upstream `ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`.

---

## Locked Product Decisions (`grill-me` Round 1)

1. **Login Title (`#24`):** Replace hardcoded `"New Release: Grimlite Ri"` via runtime SWF constant-pool patch in `app/src/grimlite.rs` & `android/src/lib.rs` (zero upstream `host/`/`bot/` changes) — display live AQW release title from `api/data/gameversion` (`sTitle`), falling back to gold `GrimForge`.
2. **Full-Server Join (`#25`):** Build **Server Sniper (Auto-Retry Full Server)** bypassing Flash's client-side `iMax` UI lock via `connectServer` with a safe 2.5s retry cadence, attempt counter, and instant Stop control.
3. **Android Performance & Parity (`#17`, `#20`):** Memoize Hard-Farm / Prerequisite / ID Lookup evaluators in `PanelState` (0ms idle per-frame overhead), sync `has_open_overlay()` + touch hit-testing in `android/src/lib.rs`, defer Android post-login Auto-Sync by 4s after map load + skip auto-CharPage HTTP on Android login + add **Manual Sync Only (Android Light Mode)** toggle, and wire `AndroidNavigator::navigate_to_website` → `jni_open_url` + `<queries>` in `AndroidManifest.xml`.
4. **Navigation & Panel Architecture (`#9`, `#11`, `#12`, `#22`):**
   - Merge Options `Gameplay` + `Advanced` into one unified **`Gameplay & Render`** tab (Options becomes 3 clean tabs: `Gameplay & Render`, `GrimForge`, `Guide`) with full `GuardedFlashHost` live sync.
   - Bot tab opens **`Bot Manager`** first (`[Bot Manager, Smart Bot]`); move **`.gbot` Patcher** into `Bot → Smart Bot`.
   - Rename `Party` → **`Ultra & Party`** (`Ultra Boss Guide` & `Multi-Acc Maid`) with a clear purpose banner.
   - Redesign `Tools` into a categorized **Tool Launcher** with 1-line descriptions per tool and a dedicated **Developer / Advanced** section for `Live Protocol Recorder`.
5. **Core Gameplay Engines (`#10`, `#13`, `#14`, `#16`, `#21`):**
   - **Full-5-Slot Loadout Solver:** Maximize primary Target Goal first, then fill remaining slots (Weapon, Armor, Helm, Cape, Pet) with highest complementary boost stack (`dmgAll`, racial, XP, CP, Rep, Gold) respecting EnhLvl safety.
   - **Enhance All (1-Click Batch):** Add `Enhance All (N)` with total Gold estimate, safe out-of-combat worker queue, and Forge Protection Guard for *Classes Behind on Enhancement* and *Blocked Boost Gear*.
   - **Researched Forge BiS Catalog:** Update `data/enhancements.json` & `data/classes.json` with verified 2025/2026 AQW community BiS Forge recipes per class & mode (VHL Anima+Dauntless/Ravenous+Vainglory, LR Valiance/Arcana+Pneuma+Vainglory/Avarice, AM Elysium/Acheron+Pneuma+Avarice/Vainglory, DoT Elysium+Healer+Pneuma+Vainglory, CAv Dauntless/Ravenous+Anima+Vainglory/Penitence, VDK Dauntless/Ravenous+Anima+Vainglory, LOO/AP Penitence/Absolution, CSS Valiance/Dauntless+Vim+Lament, etc.).
   - **Builder v2 & AI Strategy Total Multi-Stage:** Upgrade `MissionSpec` (`schemaVersion: 2`, backwards-compatible with v1) with multi-stage workflows (`unbank`, `autoQuest`, `killFor`, `buyShop`, `turnInLoop`, `stopWhenOwned`, `exitCombatBeforeQuest: false`) and rewrite AI prompt + parser so AI generates complete end-to-end farming plans rather than 1-step snippets.
6. **Workspace Hygiene & Docs (`#18`, `#27`):** Remove stale untracked zips (`dist/grimforge-v0.5.2-*.zip`, `dist/grimforge-v0.7.2-*.zip`) and `references/`, archive `V07`–`V10` blueprints into `docs/grimforge/archive/`, preserve upstream folders (`website/`, upstream `bots/`), and sync About, Codex (EN/ID), README, Landing Page Brief, and `GRIMFORGE_RELEASE_VERSION = "0.12.0"`.

---

## Implementation Checklist

### Phase 1 — Critical Runtime & Performance Fixes
- [x] **#1:** Prevent `on_metadata` from resizing/un-maximizing/re-centering window when opening 2nd+ account tabs (`app/src/app.rs`).
- [x] **#5 & #9:** Sync all live Gameplay/Render toggles with `GuardedFlashHost` (fixing `LagKiller`, `HidePlayers`, `DisableAnimations`, `WalkSpeed`, `SkipCutscenes`, `Provoke`, `InfiniteRange`) and merge `Gameplay` + `Advanced` into `Gameplay & Render`.
- [x] **#17:** Memoize Hard-Farm / Prereq / Lookup evaluations, sync Android `has_open_overlay()` + touch hit-testing, defer Android post-login bank sync & add `Manual Sync Only` toggle.
- [x] **#20:** Implement `AndroidNavigator::navigate_to_website` → `jni_open_url` + `<queries>` in `AndroidManifest.xml` so Flash CharPage/links open Android browser.
- [x] **#24:** Runtime SWF login title patch (live AQW release title with gold `GrimForge` fallback) in `app/src/grimlite.rs` & `android/src/lib.rs`.
- [x] **#25:** Add **Server Sniper (Auto-Retry Full Server)** in `grimforge_ui` with 2.5s safe retry, attempt count, and Stop button.

### Phase 2 — Core Engine & AQW Meta Research
- [x] **#21:** Deep research & update `data/enhancements.json` + `data/classes.json` with accurate per-class / per-mode Forge BiS recipes.
- [x] **#10:** Upgrade `solve_loadouts` to Full-5-Slot Multi-Objective Stacking across Weapon, Armor, Helm, Cape, Pet.
- [x] **#16:** Add `Enhance All (N)` batch action in `Loadout` (Classes Behind + Boost Gear Needs Enhancement) with Gold estimate & Forge Guard.
- [x] **#13 & #14:** Upgrade `MissionSpec` + compiler to v2 Multi-Stage Total + upgrade AI Strategy Prompt & Parser for complete end-to-end farming bots.

### Phase 3 — UI Polish, Compact/Wide & UX Clarity
- [x] **#2:** Make `aqw_checkbox` atomic inside `horizontal_wrapped` (no vertical 1-char-per-line clipping).
- [x] **#3 & #4:** Fix Loader `Clear` (clears filter + grabbed list/status) and add `-` / `+` sequential ID stepper beside Quest/Shop ID input (`egui_ui/src/tools/loaders.rs`).
- [x] **#6:** Adapt `Bot Manager` & `Smart Combat` for Compact mode (`< 620px`) with clean vertical stacking / scrolling.
- [x] **#7 & #23:** Shorten `Owned / Done` → `Owned` and replace `2 Met · 1 Need · 1 Check` → `2/4` with descriptive hover tooltip.
- [x] **#8:** Redesign `Today in AQW` strip for instant readability by new & veteran players.
- [x] **#11:** Make `Bot Manager` the default first sub-tab in `Bot` (`[Bot Manager, Smart Bot]`).
- [x] **#12:** Rename `Party` → `Ultra & Party`, add plain-language intro banner, move `.gbot` Patcher to `Bot → Smart Bot`.
- [x] **#15:** Fix Builder Wide layout (responsive dropdowns, `kv_row` wrapping, drop-rate badge clipping) & audit all 8 panels in Compact & Wide.
- [x] **#19:** Add auto-detection of unlocked Forge from equipped/inventory/bank items + explanation text + instant toast feedback in `Unlocked Forge`.
- [x] **#22:** Redesign `Tools` into categorized Tool Launcher cards with 1-line descriptions & Developer section.

### Phase 4 — Docs, Release Sync, Cleanup & Final Build
- [x] **#27:** Remove stale release zips & `references/`; archive `V07`–`V10` blueprints into `docs/grimforge/archive/`.
- [x] **#18:** Update `GRIMFORGE_RELEASE_VERSION = "0.12.0"`, Codex (EN/ID), About, `README.md`, `master-plan.md`, `LANDING_PAGE_BRIEF.md`, `android/app/build.gradle.kts`.
- [x] Run full validation gates (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`) + verify 0 upstream changes + rebuild Windows `GrimForge.exe`.

---

## Future Roadmap (v0.13+)

- **v0.13 — Live Forge Quest Verification & Shop Recorder Sync:** Automatically verify Forge Enhancement `ShopID`/`ProcID` mappings from recorded sessions so unlocked Forge enhancements become eligible for 1-click Auto-Enhance.
- **v0.14 — Visual Mission Flow Editor:** Drag-and-drop visual multi-stage editor on top of `MissionSpec` v2 (reusing the same pure-Rust deterministic compiler).
- **v0.15 — Cloud-Free Local Backup & Profile Sync:** Encrypted local backup/export of `AccountPreferences`, loadouts, custom Smart Combat profiles, and custom bots across Windows ↔ Android.
