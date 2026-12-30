# GrimForge — Panduan Versioning & Release (`RELEASE_GUIDE.md`)

Panduan standar untuk penamaan versi, strategi *clean public launch*, aturan `versionCode` Android, alur GitHub Actions Release, dan kepatuhan open-source (`GPL-3.0`) pada repositori `dannypratama/grimforge`.

---

## 1. Aturan Penamaan Versi (Semantic Versioning)

GrimForge mengikuti standar **Semantic Versioning (`vMAJOR.MINOR.PATCH`)**:

| Format | Kapan Dipakai | Contoh |
| :--- | :--- | :--- |
| **`v1.0.0`** | Rilis stabil perdana untuk publik | `v1.0.0` |
| **`vMAJOR.MINOR.PATCH`** (naik `PATCH`) | Perbaikan bug / hotfix kecil tanpa fitur baru | `v1.0.1`, `v1.0.2` |
| **`vMAJOR.MINOR.0`** (naik `MINOR`) | Penambahan fitur baru (tetap kompatibel dengan data lama) | `v1.1.0`, `v1.2.0` |
| **`vMAJOR.0.0`** (naik `MAJOR`) | Perubahan arsitektur besar / *breaking change* | `v2.0.0` |
| **`v1.0.0-beta.N` / `v1.0.0-rc.N`** | Pre-release untuk testing sebelum rilis stabil | `v1.0.0-beta.1`, `v1.0.0-rc.1` |

> **Catatan Update Notifier:** `grimforge_core/src/updater.rs` secara sengaja mengabaikan rilis berstatus `draft` atau `prerelease` agar user versi stabil tidak terganggu oleh rilis uji coba.

---

## 2. Dua Nomor Versi di Repo (Jangan Sampai Tertukar)

1. **`Cargo.toml` (`version = "0.7.x"`):**
   Ini adalah versi crate bawaan upstream `Froztt13/Grimlite-Ri`. **Biarkan sinkron dengan upstream** agar proses `git merge upstream/main` tetap bersih.
2. **Versi Resmi GrimForge (Single Source of Truth):**
   - **Core & Desktop:** `GRIMFORGE_RELEASE_VERSION` di `grimforge_core/src/updater.rs` (dipakai oleh modal About, Codex, dan GitHub Release Notifier).
   - **Android:** `versionName` dan `versionCode` di `android/app/build.gradle.kts`.

Setiap kali akan merilis versi baru, **dua tempat di atas wajib disinkronkan** dengan `release_tag` GitHub.

---

## 3. Strategi "Mulai Bersih & Profesional" Saat Siap Publik

Karena pengembangan awal dilakukan di repo **Private** (belum disebar ke publik), ada dua cara rapi untuk memulai rilis resmi setelah seluruh bug selesai diperbaiki:

### Opsi A (Rekomendasi Utama): Mulai Bersih di `v1.0.0` (atau `v1.0.0-beta.1` -> `v1.0.0`)
Ini opsi paling aman dan paling profesional:
- **Nol bentrok tag Git:** Repo ini mewarisi tag upstream `v0.3.0` s/d `v0.7.2`. Mulai dari `v1.0.0` menjamin tidak akan pernah tabrakan dengan tag lama upstream.
- **Android aman tanpa uninstall:** `versionCode` tinggal naik dari angka pengembangan (misal `1100` -> `10000`), sehingga APK lama bisa langsung ditimpa tanpa error *downgrade*.
- **Update Notifier bekerja otomatis:** Versi percobaan lama (`0.11.0`, `0.12.0`, dst.) akan otomatis mendeteksi `v1.0.0` sebagai versi yang lebih baru (`1.0.0 > 0.12.0`).
- **Tampilan halaman Releases bersih:** Hapus seluruh rilis uji coba lama di halaman GitHub Releases sebelum menerbitkan `v1.0.0`.

### Opsi B (Alternatif): Reset Mulai dari `v0.1.0`
Hanya disarankan jika **belum ada user eksternal sama sekali**:
1. Hapus semua rilis uji coba lama di halaman GitHub Releases.
2. Bersihkan tag upstream (`v0.3.0`–`v0.7.2`) di remote `origin` jika tidak ingin bentrok saat nanti mencapai `v0.3.0`.
3. Set `GRIMFORGE_RELEASE_VERSION = "0.1.0"` dan `versionName = "0.1.0"`.
4. Untuk Android, **uninstall APK versi percobaan lama** di perangkat pribadi sekali (atau pertahankan `versionCode` tetap naik di atas angka sebelumnya agar tidak ditolak Android).

---

## 4. Rumus `versionCode` Android & Aturan Signing

Android menentukan versi lebih baru berdasarkan bilangan bulat **`versionCode`** (bukan teks `versionName`). Gunakan rumus baku ini agar selalu naik secara teratur:

```text
versionCode = MAJOR * 10000 + MINOR * 100 + PATCH
```

| `versionName` | `versionCode` |
| :--- | :---: |
| `1.0.0` | `10000` |
| `1.0.1` | `10001` |
| `1.1.0` | `10100` |
| `1.2.5` | `10205` |
| `2.0.0` | `20000` |

**Aturan Keystore Signing:**
- Keystore rilis disimpan terenkripsi di **GitHub Secrets** (`ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`) dan **tidak pernah di-commit ke Git**.
- Jangan pernah mengganti atau menghilangkan keystore tersebut setelah rilis publik pertama, agar user selalu bisa update lewat **in-app APK updater** tanpa harus uninstall.

---

## 5. Checklist Rilis Step-by-Step (Publik & Profesional)

Jalankan urutan ini setiap kali menerbitkan rilis resmi:

1. **Sinkronkan Versi & Dokumentasi**
   - Update `GRIMFORGE_RELEASE_VERSION` di `grimforge_core/src/updater.rs`.
   - Update `versionName` dan `versionCode` di `android/app/build.gradle.kts`.
   - Pastikan ringkasan versi di `README.md`, `grimforge_ui/src/panels/codex.rs`, dan `docs/grimforge/LANDING_PAGE_BRIEF.md` sudah sesuai.

2. **Loloskan Quality Gate Lokal**
   ```powershell
   cargo fmt --check -p grimforge_core -p grimforge_ui
   cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings
   cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot -p grimlite_egui
   ```
   Cek juga `git diff --stat` untuk memastikan folder upstream (`ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`) tetap bersih (0 perubahan).

3. **Persiapan Repo (Khusus Launching Publik Pertama)**
   - Hapus rilis percobaan lama di GitHub -> **Releases** (jika ingin halaman rilis bersih dari awal).
   - Ubah visibilitas repositori `dannypratama/grimforge` dari **Private** menjadi **Public**.
     - *Wajib untuk kepatuhan lisensi `GPL-3.0`* sebelum membagikan binary `.exe`/`.apk` ke publik.
     - Otomatis mengaktifkan **Sigstore Build Provenance Attestation** di `.github/workflows/build.yml`.

4. **Jalankan Pabrik Build di GitHub Actions**
   - Push seluruh perubahan ke branch `main` dan pastikan workflow **CI — GrimForge Lint & Tests** hijau.
   - Buka tab **Actions** -> **Build GrimForge (macOS, Windows, Linux & Android)** -> klik **Run workflow**.
   - Atur input:
     - `build_windows`: `true`
     - `build_android`: `true`
     - `build_macos` / `build_linux`: `false` (kecuali memang ingin merilis build eksperimental)
     - `publish_release`: `true`
     - `release_tag`: misal `v1.0.0` (wajib sama dengan `GRIMFORGE_RELEASE_VERSION` dengan awalan `v`).

5. **Verifikasi Halaman GitHub Release**
   Pastikan seluruh aset berikut terbit dengan benar:
   - `grimforge-vX.Y.Z-windows-x64.zip`
   - `grimforge-vX.Y.Z-android-arm64-v8a.apk`
   - `SHA256SUMS.txt`
   - `ANDROID-SIGNING-SHA256.txt`
   - Edit *Release Notes* bila perlu agar ringkas, jelas, dan mudah dibaca user.

---

## 6. Checklist Kepatuhan Open-Source (`GPL-3.0`)

- Pertahankan file `LICENSE` (`GPL-3.0-or-later`) dan `THIRD-PARTY-NOTICES.md` di root repo dan di dalam arsip rilis.
- Pertahankan kredit ke proyek upstream (`Froztt13/Grimlite-Ri`, `ruffle-aqw`, `Ruffle`, `egui`) beserta riwayat commit aslinya.
- Arahkan laporan bug fitur GrimForge ke `dannypratama/grimforge/issues`, bukan ke repo upstream.
