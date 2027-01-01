# GrimForge — Agent Operating Rules (`AGENTS.md`)

Dokumen ini adalah panduan permanen untuk **Antigravity** agar dapat bekerja secara mandiri, hemat token, hemat waktu kompilasi Rust, dan rapi tanpa perlu bolak-balik validasi ke AI eksternal.

---

## 1. Workflow Wajib: Matt Pocock `grill-me` Skill

Sebelum mulai menulis kode pada **Phase baru** atau fitur yang masih punya ruang interpretasi:
1. **Jalankan skill `grill-me` (Matt Pocock):** Wawancarai user secara tajam, terstruktur, dan **satu pertanyaan per giliran** untuk mengunci seluruh detail desain, edge case, dan perilaku UI/UX sampai tidak ada asumsi yang menggantung.
2. **Jangan tanyakan hal yang bisa dijawab dari kode:** Gunakan `rg` untuk memeriksa kode/data di repo terlebih dahulu. Hanya tanyakan keputusan produk/UX ke user.
3. **Selalu sertakan rekomendasi default:** Di setiap pertanyaan, berikan 1 opsi rekomendasi yang paling masuk akal agar user cukup menjawab singkat (mis. "oke default" atau pilih opsi).
4. **Setelah seluruh pertanyaan terkunci:** Rangkum keputusan final dalam 5–8 poin singkat, catat ke blueprint aktif di `docs/grimforge/`, lalu langsung eksekusi implementasi.

---

## 2. Hard Guardrails (Tidak Boleh Dilanggar)

* **Upstream Isolation (Read-Only):** JANGAN memodifikasi `ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`, `LICENSE`, atau dokumentasi upstream (`docs/ARCHITECTURE.md`, `docs/PLUGINS.md`, `docs/screenshots/`). Perubahan hanya diperbolehkan di `grimforge_core/`, `grimforge_ui/`, `data/`, seam tipis di `app/`, `egui_ui/`, & `android/` (tanpa mengubah engine Ruffle/Vulkan/GPU/audio upstream di `android/`), `scripts/`, `.github/`, dan `docs/grimforge/`.
* **Platform Policy (Windows x64 & Android arm64):** **Windows x64 Desktop** (`GrimForge.exe`) dan **Android arm64** (`com.grimforge.client`, full suite via thin seam + GitHub Actions APK build) didukung resmi. macOS & Linux bersifat experimental build-from-source; `headless/` dipertahankan utuh sebagai upstream-only demi clean upstream merge dari `Froztt13/Grimlite-Ri`.
* **Pure Core Mandate:** `grimforge_core` wajib tetap 100% pure Rust (zero UI, zero Ruffle, zero filesystem/network I/O).
* **No Guessed Protocol IDs:** Data dari Wiki/AQW Hub hanya untuk advisory/progresi. Angka protokol server (`ShopID`, `ProcID`, `EnhPatternID`) wajib `verified: true` hanya jika terbukti dari live-dump/fixture repo; jika belum, tandai `verified: false` dan jangan dipakai Auto-Enhance.
* **No Release Panics:** `[profile.release]` memakai `panic = "abort"`. Hindari `.unwrap()` / `.expect()` pada jalur runtime Flash/JSON/file I/O.
* **Zero Unnecessary Dependencies:** Gunakan crate yang sudah ada di `[workspace.dependencies]` (`Cargo.toml`) sebelum mempertimbangkan crate baru.
* **Strict Clippy Lints:** Patuhi seluruh lint workspace (`redundant_clone = "deny"`, `enum_glob_use = "deny"`, `trivially_copy_pass_by_ref = "deny"`, `unused_async = "deny"`, `used_underscore_items = "deny"`).

---

## 3. Peta Ringkas Repository (Hindari Full-Repo Scan)

* `grimforge_core/src/` — Pure domain engine (zero UI/Ruffle/I/O):
  * `types.rs`, `catalog.rs`, `acronyms.rs`, `telemetry.rs`, `enhancements.rs`, `loadout.rs`, `auditor.rs`, `book_of_lore.rs`, `prerequisites.rs`, `hard_farms.rs`, `lookup.rs`, `war_room.rs`, `events.rs`, `session.rs`, `protocol_recorder.rs`, `gbot.rs`, `bot_pack.rs`, `bot_resolver.rs`, `story_resume.rs`, `relogin.rs`, `swf_patch.rs`, `updater.rs`, `ai_bridge.rs`, `synergy.rs`, `lib.rs`
* `grimforge_ui/src/` — Native AQW `egui` shell, async Flash bridge & runtime guards:
  * `lib.rs` (`GrimForgeShell`), `bridge.rs` (`FlashBridge`), `actions.rs`, `storage.rs`, `bot_pack_index.rs` & `bot_pack_downloader.rs` (atomic persistence & 1-click pack installer), `release_checker.rs`, `host_swf.rs`, `gbot_gate.rs`, `guarded_host.rs`, `rail.rs`, `theme.rs`, `brand.rs`, `i18n.rs`, `panels/` (`mod.rs`, `audit.rs`, `loadout.rs`, `party.rs`, `options.rs`, `tools.rs`, `bot_panel.rs`, `maid.rs`, `packets.rs`, `codex.rs`, `mobile_quick.rs`)
* `data/` — Embedded curated AQW knowledge JSON (`acronyms.json`, `book-of-lore.json`, `classes.json`, `enhancements.json`, `shops.json`, `milestones.json`, `secrets.json`, `ioda-picks.json`, `prerequisites.json`, `hard-farms.json`, `lookup-index.json`, `packet-presets.json`, `ultras.json`, `dailies-weeklies.json`, `boost-ladder.json`, `drop-rates.json`, `factions.json`, `bot-links.json`, `missions/*.json`).
* `app/src/gui.rs`, `egui_ui/src/` & `android/src/lib.rs` — Seam integrasi tipis ke desktop & Android client.
* `docs/grimforge/README.md` — Indeks dokumentasi lengkap (termasuk `RELEASE_GUIDE.md`, `ANDROID_BLUEPRINT.md`, `LANDING_PAGE_BRIEF.md`, dan `archive/V07`–`V13_BLUEPRINT.md`).
* `docs/grimforge/DESIGN_SYSTEM.md` — Token warna AQW, layout Left Rail Compact (`480px`) / Wide (`760px`), tipografi, dan aturan bahasa/copy `en-US`/`id-ID`.
* `docs/grimforge/research/aqw-mechanics.md` — Referensi mekanisme AQW, paket `%xt%`, dan aturan boost/enhancement.
* `docs/grimforge/research/grimlite-ri-api.md` — Referensi API internal `grimlite_bot` & jembatan Flash Ruffle.

**Aturan Hemat Token:** Selalu gunakan `rg` untuk mencari simbol/struct/fungsi secara spesifik. Jangan membaca seluruh direktori atau file yang tidak relevan dengan task aktif.

---

## 4. Standar Build & Test Rust (Hemat Cache Cargo)

Agar incremental compilation tidak rusak dan build tetap cepat:
1. **Iterasi cepat:** Gunakan `cargo check -p grimforge_core -p grimforge_ui` saat mengedit.
2. **Test terarah:** Jalankan `cargo test -p grimforge_core` atau `cargo test -p grimforge_ui` (bisa tambah filter nama test) selama pengerjaan.
3. **Validasi akhir Phase:**
   ```bash
   cargo fmt --check -p grimforge_core -p grimforge_ui
   cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings
   cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot -p grimlite_egui
   ```
4. **Jangan rusak cache Cargo:** Hindari `cargo clean` dan jangan gonta-ganti kombinasi `--features` di luar kebutuhan build rilis Windows (`--no-default-features --features software_video,external_video,lzma,jpegxr`).

---

## 5. Self-Review, UI Craft & Auto-Advance Protocol

Setiap menyelesaikan satu Phase atau sub-fitur baru:
1. **UI Craft Guardrail (Wajib):** Dilarang menggunakan tag ASCII seperti `[OK]`, `[W:n]`, `[ERR]`, `[X]`, `[?]`, `[-]`, atau prefix teks `v ` / `> ` sebagai tombol dropdown. Wajib pakai widget vektor di `grimforge_ui/src/theme.rs` (`aqw_status_badge`, `aqw_status_icon`, `aqw_collapsible_header`, `aqw_collapsible_toggle`, `aqw_dropdown`, `aqw_map_jump_btn`).
2. **Release, Guide & Branding Sync (Anti-Drift):** Setiap merilis versi atau fitur user-facing baru:
   * Perbarui `GRIMFORGE_RELEASE_VERSION` di `grimforge_core/src/updater.rs` (Single Source of Truth untuk About modal, Codex, dan Update Notifier).
   * Perbarui bab panduan di `grimforge_ui/src/panels/codex.rs` (`en-US` & `id-ID`) dan `docs/grimforge/LANDING_PAGE_BRIEF.md`.
3. Jalankan seluruh perintah **Validasi akhir Phase** di atas (`fmt`, `clippy`, `test`).
4. Cek `git diff --stat` untuk memastikan `ruffle/`, `host/`, `bot/`, dan `frontend/` memiliki **0 perubahan**.
5. Jika semua hijau:
   * Centang item yang selesai di blueprint aktif (`docs/grimforge/V*_BLUEPRINT.md`).
   * Laporkan hasil ringkas ke user (apa yang berubah, cara coba langsung di `GrimForge.exe`), lalu tawarkan untuk masuk ke Phase berikutnya dengan `grill-me`.