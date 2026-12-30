<div align="center">

<img src="assets/brand/grimforge-emblem-256.png" alt="Logo GrimForge" width="112" />

<br />

<img src="assets/brand/grimforge-wordmark-gold.png" alt="GrimForge" width="320" />

<p>
  <strong>Client AdventureQuest Worlds Native (Rust + Ruffle <code>ruffle-aqw</code> + <code>egui</code>) &amp; Companion Progresi Offline</strong><br />
  Dukungan resmi untuk <strong>Windows (x64)</strong> dan <strong>Android (<code>arm64-v8a</code>)</strong> — tanpa Adobe Flash Player, tanpa AI API key, dan tanpa server backend.
</p>

<p>
  <a href="README.md">🇬🇧 English</a> &nbsp;·&nbsp; <strong>🇮🇩 Bahasa Indonesia</strong>
</p>

<p>
  <a href="https://github.com/dannypratama/grimforge/releases/latest">
    <img src="https://img.shields.io/github/v/release/dannypratama/grimforge?display_name=tag&style=for-the-badge&color=C99A3B&labelColor=14161D" alt="Rilis Terbaru" />
  </a>
  <a href="https://github.com/dannypratama/grimforge/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/dannypratama/grimforge/ci.yml?branch=main&style=for-the-badge&label=CI&labelColor=14161D" alt="Status CI" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/Lisensi-GPL--3.0-C99A3B?style=for-the-badge&labelColor=14161D" alt="Lisensi GPL-3.0" />
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%20x64%20%7C%20Android%20arm64-2B5B84?style=for-the-badge&labelColor=14161D" alt="Platform" />
</p>

<p>
  <a href="https://github.com/dannypratama/grimforge/releases/latest">Download Rilis Terbaru</a> &nbsp;·&nbsp;
  <a href="docs/grimforge/guides/grimlite-quickstart.md">Panduan Cepat</a> &nbsp;·&nbsp;
  <a href="docs/grimforge/README.md">Dokumentasi</a> &nbsp;·&nbsp;
  <a href="SECURITY.md">Keamanan &amp; Verifikasi</a> &nbsp;·&nbsp;
  <a href="https://github.com/dannypratama/grimforge/issues">Lapor Bug</a>
</p>

</div>

---

## Apa Itu GrimForge?

**GrimForge** adalah proyek *fork* open-source dari [**Grimlite Ri**](https://github.com/Froztt13/Grimlite-Ri) yang menggabungkan client multi-tab + engine bot native Rust/Ruffle (`.gbot`, Maid Remake, Packet tools, plugin Lua 5.4) dengan **Left Rail Companion** bawaan bergaya AQW untuk memantau dan mempercepat progres akunmu.

Semuanya berjalan **native, offline, dan deterministik**:
- **Tanpa Adobe Flash Player** — ditenagai emulator `ruffle-aqw` dan rendering GPU `wgpu`.
- **Tanpa AI API Key / Tanpa Server Pelacak** — seluruh audit akun, kalkulator boost, rekomendasi enhancement, dan kalkulator hard-farm dihitung langsung di perangkatmu dari katalog AQW bawaan.
- **Data Akun 100% Lokal** — snapshot karakter dan pengaturan hanya disimpan di perangkatmu (`%APPDATA%/GrimForge` di Windows, penyimpanan privat aplikasi di Android) dan tidak pernah dikirim ke server mana pun.
- **Antarmuka Bilingual Penuh** — ganti bahasa **Indonesia (`id-ID`)** dan **Inggris (`en-US`)** secara langsung di seluruh panel termasuk panduan **GrimForge Codex**.

---

## Fitur Utama

| Panel / Modul | Kegunaan |
| :--- | :--- |
| **Audit Akun & Daily Hub** | 1 klik sinkronisasi langsung (`Inventory`, `Bank`, `House`, `Factions`, `CharPage`) untuk cek milestone Book of Lore, celah `EnhLvl`, Dependency Tree Endgame, **Kalkulator Material 32 Hard-Farm** (hitung gabungan Inv + Bank + filter koleksi), **roadmap 47 Faction**, rekomendasi IoDA anti-nyesel, hitung mundur reset EST, dan Artix 4x Boost Stacker. |
| **Smart Loadout & Auto-Bank** | Menghitung tumpukan boost paling optimal (`max(dmgAll) × max(racial)`) dari Inventory & Bank, melindungi class/pet/reagent favorit saat merapikan item AC ke bank, serta Auto-Match ras monster di map aktif. |
| **Enhancement Advisor** | Merekomendasikan resep Standard → Awe → 19 Forge per class & peran tempur, serta Auto-Enhance khusus shop terverifikasi dengan pengaman room aktif, Gold, dan status non-combat. |
| **Smart Bot Library & Pengaman** | Mengindeks koleksi `.gbot` lokal/komunitas (termasuk folder SAF Android), mengompilasi misi bawaan atau menambal `.gbot` sesuai class yang kamu miliki, validasi/normalisasi `.gbot` sebelum dijalankan, Story Resume, Live Farm Monitor (ETA 90% CDF & peringatan Near-Cap), serta Auto-Relogin bertingkat khusus saat disconnect. |
| **Ultra War Room & Party Multi-Tab** | Strategi multi-comp 4 pemain untuk Ultra Boss, pelacak stok consumable & Scroll of Enrage, jadwal rotasi taunt, 1-klik LFG callout, dan kirim konfigurasi **Maid Remake** langsung ke tab akun lain. |
| **Power Tools & Engine Grimlite Ri** | Pencarian Quest & Shop ID yang paham akronim (`Live-Verified` vs `Advisory`), Preset Packet `%xt%` aman, Precision Fast Travel, Live Protocol Recorder, Packet Sniffer/Spammer/Tamperer, plugin Lua 5.4, **Zen Mode (`Ctrl+F12`)**, dan **GrimForge Codex**. |
| **Update Terverifikasi (Desktop & Android)** | Notifikasi rilis GitHub otomatis lengkap dengan verifikasi `SHA256SUMS.txt` — plus **in-app APK updater** di Android untuk update langsung tanpa perlu uninstall. |

---

## Dukungan Platform

| Platform | Tingkat Dukungan | File Rilis |
| :--- | :---: | :--- |
| **Windows (x64 Desktop)** | **Resmi (Tier-1)** | `grimforge-v*-windows-x64.zip` (`GrimForge.exe` + `bots/` + lisensi) |
| **Android (`arm64-v8a`)** | **Resmi (Full Suite)** | `grimforge-v*-android-arm64-v8a.apk` (`com.grimforge.client`, bisa dipasang berdampingan) |
| **macOS / Linux (Desktop)** | **Eksperimental** | Build dari source code (atau lewat manual dispatch GitHub Actions) |
| **Headless** | **Khusus Upstream** | Dipertahankan utuh dari `Froztt13/Grimlite-Ri` demi clean upstream merge |

---

## Cara Mulai Cepat

### Windows (x64)
1. Unduh `grimforge-*-windows-x64.zip` dan `SHA256SUMS.txt` dari halaman [**Releases**](https://github.com/dannypratama/grimforge/releases/latest).
2. *(Disarankan)* Verifikasi keaslian file lewat PowerShell:
   ```powershell
   Get-FileHash .\grimforge-*-windows-x64.zip -Algorithm SHA256
   ```
   Pastikan nilai hash cocok dengan yang tertera di `SHA256SUMS.txt`.
3. Ekstrak file `.zip` lalu jalankan **`GrimForge.exe`**.
4. Login ke akun AQW kamu, lalu klik **`Sync`** di Left Rail untuk menjalankan Audit Akun & Loadout pertamamu.

### Android (`arm64-v8a`)
1. Unduh `grimforge-*-android-arm64-v8a.apk` dari halaman [**Releases**](https://github.com/dannypratama/grimforge/releases/latest).
2. Pasang APK (aktifkan izin *"Pasang aplikasi tidak dikenal"* pada browser/file manager jika diminta).
3. Ketuk tombol Left Rail untuk membuka 8 panel GrimForge, memilih folder `.gbot` via SAF, dan kontrol sentuh.
4. Versi berikutnya yang ditandatangani dengan keystore resmi bisa langsung diperbarui lewat **in-app APK updater** (dengan verifikasi SHA-256 otomatis) tanpa perlu uninstall aplikasi lama.

> Lihat [docs/grimforge/guides/grimlite-quickstart.md](docs/grimforge/guides/grimlite-quickstart.md) untuk panduan lengkapnya.

---

## Keamanan & Privasi

- **100% Open Source (`GPL-3.0-or-later`)** — seluruh source code terbuka untuk diperiksa siapa saja.
- **Dibuild Otomatis di Cloud** — rilis resmi Windows dan Android dikompilasi langsung oleh server GitHub Actions ([`.github/workflows/build.yml`](.github/workflows/build.yml)) lengkap dengan `SHA256SUMS.txt`, `ANDROID-SIGNING-SHA256.txt`, dan *Sigstore Build Provenance Attestation* pada rilis publik.
- **Tanpa Telemetri / Tanpa Upload Akun** — kredensial login AQW dan data snapshot akun tidak pernah keluar dari perangkatmu.

Baca [SECURITY.md](SECURITY.md) untuk langkah verifikasi lengkap dan cara melaporkan celah keamanan.

---

<details>
<summary><strong>Build dari Source Code &amp; Cek Pengembangan</strong></summary>

<br />

Membutuhkan **Rust** (versi terkunci di [`rust-toolchain.toml`](rust-toolchain.toml)), **Git dengan submodule**, serta **MSVC Build Tools + LLVM/Clang (`LIBCLANG_PATH`)** di Windows.

```powershell
# Clone beserta submodule ruffle-aqw
git clone --recursive https://github.com/dannypratama/grimforge.git
cd grimforge

# Build & bungkus rilis Windows x64
./scripts/build-windows-exe.ps1 -Profile release -Target app -Zip

# Atau build langsung memakai Cargo
cargo build --release -p grimlite-ri --no-default-features --features software_video,external_video,lzma,jpegxr
```

**Validasi Kualitas (Format, Clippy & Unit Test):**

```powershell
cargo fmt --check -p grimforge_core -p grimforge_ui
cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings
cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot -p grimlite_egui
```

</details>

<details>
<summary><strong>Arsitektur Workspace</strong></summary>

<br />

GrimForge memisahkan kode sendiri dari crate upstream Grimlite Ri agar update Ruffle & perbaikan bug upstream mudah digabungkan:

- **`grimforge_core/`** — Engine domain 100% pure Rust (tanpa UI, tanpa Ruffle, tanpa I/O): audit akun, enhancement, loadout solver, dependency tree, hard-farm calculator, war room, boost stacker, session monitor, protocol recorder, lookup/packet presets, release updater, `.gbot` validator/compiler/patcher, bot resolver, story resume, relogin planner, dan multi-tab synergy.
- **`grimforge_ui/`** — Shell UI `egui` bergaya AQW (Desktop & Mobile), async `FlashBridge`, penyimpanan atomik, update checker, load gate `.gbot`, lokalisasi `en-US`/`id-ID`, 8 panel Left Rail, dan Codex.
- **`data/`** — Katalog pengetahuan AQW tersemat (`classes.json`, `enhancements.json`, `shops.json`, `milestones.json`, `secrets.json`, `ioda-picks.json`, `prerequisites.json`, `hard-farms.json`, `ultras.json`, `factions.json`, `acronyms.json`, `missions/*.json`, dll.).
- **Seam Integrasi Tipis:** `app/src/gui.rs`, `egui_ui/src/`, dan `android/src/lib.rs`.
- **Crate Upstream (Read-Only):** `ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`.

Lihat [docs/grimforge/architecture.md](docs/grimforge/architecture.md) dan [docs/grimforge/RELEASE_GUIDE.md](docs/grimforge/RELEASE_GUIDE.md) untuk dokumentasi teknis lengkap.

</details>

---

## Kredit & Atribusi

GrimForge dibuat dan dikelola oleh **Danny Pratama (`@dannypratama`)** dan dibangun langsung di atas proyek open-source berikut:

- [**Grimlite Ri**](https://github.com/Froztt13/Grimlite-Ri) oleh `Froztt13` — Client dan engine bot Rust / Ruffle / `egui` upstream.
- [**Grimlite-Li**](https://github.com/Grimlite-Li) & **grimlite-li-swf** — Arsitektur dasar bot dan host SWF ActionScript 3.
- [**ruffle-aqw**](https://github.com/muktiarafi/ruffle-aqw) (dengan patch **Mugetsu** dan **Turu**) — Runtime Ruffle khusus AQW dan hook socket.
- [**Ruffle**](https://github.com/ruffle-rs/ruffle) — Emulator Flash Player open-source berbasis Rust (MIT / Apache-2.0).
- [**egui**](https://github.com/emilk/egui) & [**wgpu**](https://github.com/gfx-rs/wgpu) — Stack GUI dan rendering GPU (MIT / Apache-2.0).

## Lisensi & Penafian

- **GrimForge** dirilis di bawah lisensi **GNU General Public License v3.0 atau lebih baru (`GPL-3.0-or-later`)** — lihat [LICENSE](LICENSE) dan [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
- *AdventureQuest Worlds* (AQW) beserta seluruh asetnya adalah merek dagang dan hak cipta **Artix Entertainment, LLC**. GrimForge adalah proyek komunitas open-source independen yang tidak berafiliasi dengan, didukung oleh, atau disponsori oleh Artix Entertainment, LLC.
