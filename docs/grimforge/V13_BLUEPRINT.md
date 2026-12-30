# GrimForge v0.13 Blueprint — GrimForge-Pack Optimizer & 1-Click In-App Pack Manager

**Status:** Active Blueprint (`v0.13.0`)
**Last Updated:** 2026-12-31
**Scope:** Strictly inside `grimforge_core/`, `grimforge_ui/`, `data/`, `scripts/`, `docs/grimforge/`. Zero edits to upstream `ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`.

---

## Locked Product Decisions (`grill-me` Session)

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

---

## Implementation Checklist

- [x] **Pack Cleanup & Safe Speedup Optimizer (`scripts/optimize_bot_pack.py`, `scripts/build-bot-pack.ps1`):** Remove `10. GrimForge Originals/`, optimize all ~1,367 `.gbot` files in `bots/GrimForge-Pack/`, validate 0 errors, and build `dist/GrimForge-Pack.zip` + `dist/pack-manifest.json`.
- [x] **Clean `data/bot-links.json`:** Remove `10_GrimForge_Originals` reference.
- [x] **Pure Core Pack Manifest (`grimforge_core/src/bot_pack.rs`):** Add `BotPackManifest`, `PackUpdateStatus`, `parse_bot_pack_manifest`, `evaluate_bot_pack_update`, and canonical URL constants (`GRIMFORGE_PACK_MANIFEST_URL`, `GRIMFORGE_PACK_ZIP_URL`).
- [x] **Storage & Scanner (`grimforge_ui/src/storage.rs`, `grimforge_ui/src/bot_pack_index.rs`):** Add `managed_bot_pack_dir()` (`packs/grimforge-pack/`) and installed manifest persistence (`packs/installed_manifest.json`), and include it in `default_scan_roots`.
- [x] **Background Pack Downloader & Extractor (`grimforge_ui/src/bot_pack_downloader.rs`):** Non-blocking manifest check, streaming zip download with progress, SHA-256 verification, safe zip-slip-guarded atomic extraction (using existing workspace `zip` + `sha2` + `reqwest`), and clean Remove action.
- [x] **1-Click Pack Manager UI & i18n (`grimforge_ui/src/panels/bot_panel.rs`, `grimforge_ui/src/i18n.rs`, `grimforge_ui/src/panels/codex.rs`):** Bilingual EN/ID controls + startup lightweight manifest check + auto-rescan after install/update/remove.
- [x] **Validation Gates:** `cargo fmt --check`, `cargo clippy --no-deps ... -- -D warnings`, `cargo test`, 0 upstream changes.
