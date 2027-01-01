# GrimForge Android — Native Full-Suite Mobile Blueprint

**Status:** `COMPLETED — Full v1.0.0 Suite Integrated (Cloud APK CI & In-App Updater Ready)`
**Tanggal:** 2027-01-01
**Target:** Menghadirkan **100% fitur GrimForge v1.0.0** secara native di Android (`arm64-v8a`, `com.grimforge.client`, Android 8.0+ / API 26+) dengan seam tipis di atas runtime upstream `android/` (`GameActivity` + `wgpu` + `Ruffle AQW` + `GrimliteService` Foreground Keep-Alive).

---

## 1. Arsitektur Native Android (Zero WebView, Zero Feature Compromises)

```text
Kotlin Shell (MainActivity / GameActivity + GrimliteService Keep-Alive + SAF File Picker)
        │  JNI / android-activity
        ▼
libgrimlite_android.so (Rust ARM64 cdylib, applicationId = com.grimforge.client)
  ├── Ruffle AQW + wgpu (Vulkan / OpenGL ES, 64MB texture cap, thermal/battery guard)
  ├── grimlite_bot + GuardedFlashHost (Options Guard + Tiered Auto-Relogin)
  ├── grimforge_core (100% Pure Rust — zero changes for ARM64)
  └── grimforge_ui::GrimForgeShell::show_mobile (74dp collapsible Left Rail + Touch Dock)
```

### Fitur Lengkap yang Tersedia di GrimForge Android (`v1.0.0`)
- **Quick Command Deck (`RailPanel::Quick`) + Semua 8 Panel GrimForge:**
  0. **Quick Deck (Eksklusif Android):** Tombol sentuh 2×2 (*Bot, Auto Attack, Maid, Open Bank*), toggle **Floating Keys**, Cell/Pad Jump, dan 1-tap Hot Maps.
  1. **Audit:** 1-Click Sync + Silent Bank, **Book of Lore & Account Value 3-Sub-Tab** (`Badges & Years` 1–18 th + on-demand `Load CharPage Badges`, `Account Value` WIoDA/Bonus Pack/1,500 AC/Valencia Codes/Membership, `IoDA Advisor`), Today in AQW (EST Reset + Live Server Boosts 4x Stacker), Daily Hub, Tri-State Dependency Tree (21 target), **Hard-Farm Material Calculator (32 target)**, **47 Factions**, Builder v2 (26 misi + AI Bridge).
  2. **Loadout:** Full-5-Slot Multiplicative Boost Stack Solver, Prepare & Equip, Safe AC-Only Sweep, 19 Forge BiS Advisor (66 class) + Auto-Detect + **1-Click Enhance All**.
  3. **Ultra & Party:** Standalone Ultra War Room (13 boss, multi-comp) + Taunt Rotation Charts + LFG Callout + Multi-Tab Maid Remake Push (dengan mobile tab switcher `+ Tab` / `Eco` / `Close`).
  4. **Bot:** **1-Click GrimForge-Pack Manager** (**1,367** `.gbot` teroptimasi, ~3.1 MB, SHA-256 verified), Smart Bot Library (terhubung langsung ke Android SAF folder picker `DOC_PICK_BOTS_FOLDER`), Universal `.gbot` Patcher, Validator 2.0 + Normalizer, Smart Story Resume, Options Guard, Tiered Auto-Relogin, Server Sniper, Live Farm Monitor, + inline Bot Manager.
  5. **Packets:** Sniffer, Spammer, Tamperer, dan sub-tab **Presets** (`OSS-20`).
  6. **Tools:** Categorized Tool Launcher, Precision Fast Travel + Private Room, Live Protocol Recorder, **Quest & Shop ID Lookup** (137 akronim AQW), Loaders (`-/+` stepper), Floating Keys, Accounts, Plugins, Cosmetics, Smart Combat, Logs.
  7. **Maid:** Kontrol penuh Maid Remake.
  8. **Options:** 3 tab bersih (`Gameplay & Render`, `GrimForge` + **Android Light Mode** + **In-App Verified APK Updater**, `Guide` / **GrimForge Codex 14 bab EN/ID**).

---

## 2. Keputusan Desain Mobile Khusus
- **Collapsible Punch-Hole-Safe Left Rail (`74dp` + `safe_left_dp`):** Ketika dilipat (`<`), hanya menyisakan handle kecil `24×74dp` di tepi layar (dengan indikator hijau saat Bot/Maid/AA aktif) sehingga canvas AQW 100% fullscreen.
- **Side-by-Side Install Safety:** `applicationId = "com.grimforge.client"` sementara `namespace = "com.grimlite.ri"` dipertahankan agar seluruh binding JNI upstream tetap 100% utuh dan GrimForge bisa terpasang berdampingan dengan Grimlite Ri di HP yang sama.
- **Android-Safe Persistence & TLS:**
  - Storage akun & cache memakai `StorageRoot::from_path(internal_data_dir.join("grimforge"))`.
  - HTTPS memakai `reqwest` (`rustls-no-provider`) + `rustls-platform-verifier` agar CharPage, Artix Calendar, dan GitHub Release Checker bebas error SSL di Android.
- **Zero-Setup Cloud APK Build (`.github/workflows/build.yml`):**
  - Tidak perlu install Android Studio / NDK 1.5 GB di PC lokal. Cukup push ke GitHub lalu klik **Run workflow** pada `Build GrimForge (macOS, Windows, Linux & Android)` di tab *Actions* (`build_android: true`) → download langsung `grimforge-v1.0.0-android-arm64-v8a.apk` + `SHA256SUMS.txt` + `ANDROID-SIGNING-SHA256.txt`.
  - Script lokal opsional tetap tersedia di [scripts/build-android-apk.ps1](../../scripts/build-android-apk.ps1).

---

## 3. Checklist Verifikasi
- [x] `grimforge_ui/Cargo.toml`: Android `reqwest` `rustls-no-provider` target dependency.
- [x] `grimforge_ui/src/bridge.rs` & `lib.rs`: `for_bot_with_storage`, `new_with_storage`, `set_custom_bot_pack_path`, `show_mobile`, `MobileTabInfo`, `MobileShellOutput`.
- [x] `grimforge_ui/src/rail.rs`: `MOBILE_RAIL_WIDTH`, `show_mobile_collapsed_handle`, `show_mobile_left_rail`.
- [x] `grimforge_ui/src/panels/mod.rs`: Notch-safe `max_dock_w` calculation.
- [x] `android/Cargo.toml` & `android/src/lib.rs`: Thin seam wiring `GrimForgeShell::show_mobile`, `GuardedFlashHost`, `set_gbot_preparer`, Android SAF (`DOC_PICK_BOTS_FOLDER`, `DOC_PICK_GBOT_PATCH`, `DOC_SAVE_COMPILED_GBOT`), and multi-tab Maid Push.
- [x] Branding Android: `com.grimforge.client`, `versionName = "1.0.0"` (`versionCode = 10000`), label `GrimForge`, `GrimliteService` notification, dan 10 launcher icon PNG dari emblem resmi.
- [x] Integrasi `v1.0.0` Mobile Parity: `AndroidNavigator::navigate_to_website` → `jni_open_url`, Android Light Mode (jeda 4s auto-sync + skip auto-CharPage), `panels/mobile_quick.rs` (`RailPanel::Quick`), 1-Click `GrimForge-Pack` downloader, dan **verified in-app APK updater** (`release_checker.rs` + Android `PackageInstaller`).
- [x] CI Workflow: `.github/workflows/build.yml` (Windows x64 + Android arm64-v8a defaults + SHA-256) + local scripts `scripts/build-android-apk.ps1` & `scripts/build-android-apk.sh`.
- [x] Stabilitas UI Mobile v0.11: responsive `aqw_tab_bar`, clamped `max_dock_w` (portrait & landscape aman tanpa overflow), adaptif dock header `<390dp`/`<340dp`, scrollable mobile tab popover, clamped toast `max_width`, safe rail scroll reservation (`BOTTOM_UTILITY_H = 58dp`), horizontal scroll `grimlite_bot_manager` pada dock sempit, `mobile_panel_wide_modes` + `request_wide_mode` support.
- [x] Unit test viewport lintas ukuran (`740×360dp`, `844×390dp`, `390×844dp` portrait + `1280×720dp` desktop, semua 8 panel di `en-US` & `id-ID`) lulus di `grimforge_ui`.
