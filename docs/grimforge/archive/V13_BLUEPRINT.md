# GrimForge v0.13 Blueprint — GrimForge-Pack Manager & Book of Lore Overhaul

**Status:** Active Blueprint (`v0.13.0`)
**Last Updated:** 2026-12-31
**Scope:** Strictly inside `grimforge_core/`, `grimforge_ui/`, `data/`, `scripts/`, `android/app/build.gradle.kts`, `docs/grimforge/`. Zero edits to upstream `ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`.

---

## Locked Product Decisions (`grill-me` Sessions)

### Track A — GrimForge-Pack Optimizer & 1-Click In-App Pack Manager
1. **Retire `10. GrimForge Originals`:** Remove `bots/GrimForge-Pack/10. GrimForge Originals/` and stale references (e.g. `data/bot-links.json`) so `GrimForge-Pack` is the single unified standard pack.
2. **Decoupled Distribution + 1-Click In-App Install/Update:** Keep `GrimForge-Pack` outside the main binary/APK/Git history; users on **Windows & Android** install and update the full pack (~1,367 bots, ~5 MB zip) with 1 click directly inside GrimForge.
3. **Hosting (`dannypratama/grimforge` Release Tag `bot-pack-latest`):** Host `GrimForge-Pack.zip` and `pack-manifest.json` (version, bot count, size, SHA-256, changelog) under the dedicated `bot-pack-latest` GitHub Release tag so pack updates never bloat Git or interfere with app binary releases (`v*`).
4. **Safe Speedup Optimizer (Mass `.gbot` Optimization):** Run a deterministic, non-destructive optimizer across all ~1,367 `.gbot` files before packaging:
   - `ExitCombatBeforeQuest: false` (non-story) & `InfiniteAttackRange: true`
   - Cap `BotDelay <= 250ms` & `SkillDelay <= 150ms`
   - Trim excessive `CmdDelay >= 1500ms` down to `600ms` (preserving `1000ms` right after `CmdJoin` / `CmdCompleteQuest` / `CmdAcceptQuest` and in `01. Storylines` to prevent AQW packet-spam disconnects)
   - Prune noisy Skua-conversion `CmdLog` boilerplate & exclude dev reports (`CURATION_SUMMARY.md`, etc.) from the distribution zip
   - Validate 100% of `.gbot` files (0 errors)
5. **Storage & UX (Windows & Android Parity):**
   - Extract automatically into `StorageRoot` (`packs/grimforge-pack/`), scanned seamlessly by `BotPackScanner` alongside local `bots/GrimForge-Pack/` for dev workflows.
   - Surface a compact **GrimForge-Pack Manager** bar at the top of **Smart Bot Library** (`Bot -> Bot Manager`): 1-click **Install**, live download/verify/extract progress, installed version + **Update** / **Remove**, and a lightweight non-blocking startup manifest check (~300 bytes, never auto-downloads).

### Track B — Book of Lore & Account Value Overhaul
6. **3-Sub-Tab Structure inside `Audit -> Book of Lore`:**
   - **`Badges & Years`:** Expanded Years Played milestones (1–18 years, including 12–14 & 16–18 years) + **Badge Vault & Unclaimed Shop Scanner** grouping live CharPage badges by official category (`HeroMart`, `LQS`, `Bonus Pack`, `Support`, `Epic`, `Other`) with search, filter pills (`All`, `Unclaimed`, category filters), and 1-click **`Load CharPage Badges`** on-demand button (critical on Android where login skips auto-CharPage HTTP).
   - **`Account Value`:**
     - **Wheel of Doom -> WIoDA Tracker:** Live `Treasure Potion` count (`X / 1,000` progress bar) + `/join doom` button.
     - **Bonus Package Advisor:** Detects owned high-value `$9.95+` packs (*Infinity Titan*, *FireLord Summoner*, *Bank Pet* packs, *Collection Chests*) and recommends the best next pick.
     - **Free 1,500 AC/Year & Honourable Hero Tracker:** Detects *Honourable Hero* badges + yearly free 500 AC calendar (Oct Anniversary, Dec Frostval, Jan Honourable Hero).
     - **Free Valencia Codes Checklist (`/join museum`):** Curated public free codes with automatic owned-item detection in Inventory/Bank/House.
     - **Membership & Total AC Milestone Scanner:** Detects *Total Months Upgraded* & *Total ACs Purchased* tier badges (*MindBreaker*, *Upgrade Bonus Shops*, *50k/100k+ AC* tiers).
   - **`IoDA Advisor`:** Dedicated clean sub-tab for Anti-Regret Rules & Filtered IoDA Picks.
7. **Zero-Extra-HTTP Rich CharPage Badges + Accurate Claim Detection:**
   - Extend `parse_charpage_badges_json` to retain `sTitle`, `sCategory`, and `sDesc` in `NormalizedSnapshot.char_page_badge_details` while keeping `char_page_badges: Vec<String>` backwards-compatible.
   - Curated badge-to-item mapping in `data/book-of-lore.json` for `CLAIMED` vs `UNCLAIMED` detection on mapped badges; unmapped cosmetic/LQS badges display neutral **`BADGE`** status with `Open Book of Lore` + optional manual `Mark Claimed` (`AccountPreferences.claimed_badges`).
   - Recorded `ShopID` integration: if the player recorded a badge shop in Protocol Recorder or a milestone has `shopVerified: true`, expose 1-click `Open Shop`.

---

## Implementation Checklist

### Track A — GrimForge-Pack Optimizer & 1-Click Manager
- [x] **Pack Cleanup & Safe Speedup Optimizer (`scripts/optimize_bot_pack.py`, `scripts/build-bot-pack.ps1`):** Remove `10. GrimForge Originals/`, optimize all ~1,367 `.gbot` files in `bots/GrimForge-Pack/`, validate 0 errors, and build `dist/GrimForge-Pack.zip` + `dist/pack-manifest.json`.
- [x] **Clean `data/bot-links.json`:** Remove `10_GrimForge_Originals` reference.
- [x] **Pure Core Pack Manifest (`grimforge_core/src/bot_pack.rs`):** Add `BotPackManifest`, `PackUpdateStatus`, `parse_bot_pack_manifest`, `evaluate_bot_pack_update`, and canonical URL constants (`GRIMFORGE_PACK_MANIFEST_URL`, `GRIMFORGE_PACK_ZIP_URL`).
- [x] **Storage & Scanner (`grimforge_ui/src/storage.rs`, `grimforge_ui/src/bot_pack_index.rs`):** Add `managed_bot_pack_dir()` (`packs/grimforge-pack/`) and installed manifest persistence (`packs/installed_manifest.json`), and include it in `default_scan_roots`.
- [x] **Background Pack Downloader & Extractor (`grimforge_ui/src/bot_pack_downloader.rs`):** Non-blocking manifest check, streaming zip download with progress, SHA-256 verification, safe zip-slip-guarded atomic extraction (using existing workspace `zip` + `sha2` + `reqwest`), and clean Remove action.
- [x] **1-Click Pack Manager UI & i18n (`grimforge_ui/src/panels/bot_panel.rs`, `grimforge_ui/src/i18n.rs`, `grimforge_ui/src/panels/codex.rs`):** Bilingual EN/ID controls + startup lightweight manifest check + auto-rescan after install/update/remove.

### Track B — Book of Lore & Account Value Overhaul
- [x] **Curated Knowledge Data (`data/milestones.json`, `data/book-of-lore.json`):** Expand Years Played milestones (12–14 & 16–18 years) and add curated badge claim mappings (Upholder, HeroMart Chronos, Bonus Packages, Support/AC Milestones, LQS), Bonus Package Advisor picks, Free Valencia Codes, and Membership/AC tiers.
- [x] **Pure Core Book of Lore Engine (`grimforge_core/src/types.rs`, `grimforge_core/src/catalog.rs`, `grimforge_core/src/book_of_lore.rs`):** Add `CharPageBadge` (`title`, `category`, `description`), `AccountPreferences.claimed_badges`, `BookOfLoreCatalog`, and pure evaluator returning Badge Vault entries, Wheel of Doom tracker (`Treasure Potion` count / 1,000), Bonus Package Advisor, Free 1,500 AC & Honourable Hero tracker, Valencia Codes checklist, and Membership/AC milestone summary.
- [x] **Rich CharPage Parser & On-Demand Fetch (`grimforge_ui/src/bridge.rs`, `grimforge_ui/src/actions.rs`):** Parse `sTitle` + `sCategory` + `sDesc` from `CharPage/Badges?ccid={id}` and add non-blocking 1-click `Load CharPage Badges` action (especially for Android Light Mode).
- [x] **3-Sub-Tab Book of Lore UI & Bilingual i18n (`grimforge_ui/src/panels/audit.rs`, `grimforge_ui/src/panels/mod.rs`, `grimforge_ui/src/i18n.rs`):** Implement `Badges & Years`, `Account Value`, and `IoDA Advisor` sub-tabs with Compact/Wide parity, vector AQW widgets, category filter pills, search, and manual claim toggles.
- [x] **v0.13.0 Release & Docs Sync:** Update `GRIMFORGE_RELEASE_VERSION = "0.13.0"`, `android/app/build.gradle.kts`, `grimforge_ui/src/panels/codex.rs` (EN/ID), `docs/grimforge/README.md`, and `docs/grimforge/LANDING_PAGE_BRIEF.md`.
- [x] **Validation Gates & Unit Tests:** Add comprehensive unit tests for Book of Lore evaluator & rich CharPage parser; run `cargo fmt --check`, `cargo clippy --no-deps ... -- -D warnings`, `cargo test`, and verify 0 upstream changes.
