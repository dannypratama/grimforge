# GrimForge v0.10 — Hard-Farm Calculator, Release Notifier & Power-User Lookup/Presets

**Status:** `COMPLETED — v0.10`
**Tanggal:** 2026-12-26
**Cakupan:** Menutup 6 item high-impact backlog v0.10 (`OSS-03`, `OSS-04`, `OSS-05`, `OSS-16`, `OSS-19`, `OSS-20`) agar GrimForge Desktop benar-benar lengkap & siap dipublikasikan sebelum melangkah ke **GrimForge Android**. (`OSS-08` Remote Catalog Update sengaja tetap ditunda pasca-rilis publik stabil.)

---

## 1. Keputusan Final Grill-me (Q1–Q4) — LOCKED 2026-12-26

| # | Keputusan |
| :---: | :--- |
| **Q1** | **Penempatan Material Calculator (`OSS-03`/`04`/`05`):** Di dalam `Audit -> Gaps` sebagai sub-bagian **"Hard-Farm Material Calculator"** bersama Dependency Tree (tetap 4 sub-tab rapi), dilengkapi filter `OSS-04` (`Non-Legend`, `AC-Only`, `Non-Rare`, `Non-Seasonal`) yang otomatis menyalakan `Non-Legend` saat `!snapshot.is_member`. |
| **Q2** | **Cakupan Resep (`data/hard-farms.json`):** 14 target ikonik endgame AQW (*NSoD*, *BLoD*, *VHL*, *LR*, *ArchMage*, *VDK*, *RGoW*, *Exalted Apotheosis*, *Dragon of Time*, *Chaos Avenger*, *SDKA*, *Forge: Valiance*, *Forge: Dauntless*, *Forge: Elysium*) dengan hitungan `owned` (Inv + Bank) vs `needed`, progress bar, serta tombol 1-klik `/join` & Load/Adapt Bot terkait. |
| **Q3** | **GitHub Release Update Notifier (`OSS-16`):** Notify-only + info SHA-256 — cek otomatis non-blocking 1×/24 jam ke `dannypratama/grimforge-client` (GitHub Releases API), tampilkan badge dot di Left Rail (`Options`) + kartu detail versi, changelog ringkas, hash SHA-256, tombol *Open Release Page*, *Check Now*, dan *Skip Version* di `Options -> GrimForge` (tanpa self-replace `.exe` agar bebas false-positive antivirus). |
| **Q4** | **Lookup & Packet Presets (`OSS-19`/`OSS-20`):** Searchable Quest & Shop ID Lookup (`OSS-19`) ditempatkan di panel `Tools` (bagian `ID Lookup` berdampingan dengan Quick Jumps, menggabungkan katalog bawaan + live `ProtocolRecordLog` dengan badge `Live-Verified` vs `Advisory` + 1-klik *Load Shop / Accept Quest / Copy ID*). User-Friendly Packet Presets (`OSS-20`) menjadi sub-tab ke-4 **`Presets`** di panel `Packets` (`Sniffer | Spammer | Tamperer | Presets`). |

---

## 2. Checklist Implementasi

### Phase 1 — Pure Rust Core & Data Catalogs (`data/`, `grimforge_core`)
- [x] `data/hard-farms.json`: 14 resep hard-farm ikonik lengkap dengan bahan (`name`, `needed`, `map`, `dropHint`), flag koleksi (`ac`, `requiresMember`, `rare`, `seasonal`), dan link `missionId`/`targetId`.
- [x] `data/packet-presets.json`: Preset paket QoL & crafting aman (Load Shop, Toggle Bank, Accept/Turn-in Quest, Spellcraft, Alchemy) dengan deskripsi & placeholder parameter yang ramah pemula.
- [x] `data/lookup-index.json`: Indeks kurasi Quest & Shop populer dengan provenance jelas (`verified: false` kecuali sudah live-dump).
- [x] `grimforge_core::hard_farms` (`OSS-03`, `OSS-04`, `OSS-05`):
  - Konsolidasi normalisasi nama Wiki (`normalize_item_lookup_key` / `strip_wiki_suffixes`) untuk pencocokan Inv + Bank yang akurat.
  - Hitung `owned_inv`, `owned_bank`, `missing`, `completion_pct`, dan filter `HardFarmFilter` (`non_legend`, `ac_only`, `non_rare`, `non_seasonal`, `hide_completed`, `search`).
- [x] `grimforge_core::lookup` (`OSS-19`, `OSS-20`):
  - Bangun indeks terpadu Quest & Shop dari `shops.json`, `dailies-weeklies.json`, `missions/*.json`, `lookup-index.json`, dan live `ProtocolRecordLog` (entri live selalu naik menjadi `Live-Verified`).
  - Helper format paket preset `render_packet_preset()` dengan sanitasi input (tanpa newline/delimiter injection).
- [x] `grimforge_core::updater` (`OSS-16`):
  - Parser GitHub Release JSON (`tag_name`, `html_url`, `body`, asset + `SHA256SUMS.txt` matcher) dan komparator semver pure Rust + guard `should_show_update(current, latest, skipped)`.
- [x] Validasi katalog & unit test menyeluruh di `grimforge_core`.

### Phase 2 — Release Checker, Storage Cache & UI Integration (`grimforge_ui`)
- [x] `storage.rs`: Persistensi atomik cache pengecekan rilis (`release_check_cache.json`: `checked_at`, `skipped_version`, `latest_release`) dengan TTL 24 jam.
- [x] `release_checker.rs` (atau worker terisolasi di `grimforge_ui`): Pengecekan non-blocking ke `https://api.github.com/repos/dannypratama/grimforge-client/releases/latest` (+ fetch optional `SHA256SUMS.txt` jika ada di assets) dengan timeout ketat & batas body.
- [x] `rail.rs` & `options.rs` (`OSS-16`): Badge dot emas/hijau di tombol `Options` pada Left Rail saat update tersedia + kartu Release Update di `Options -> GrimForge` (`Check Now`, `Open Release`, `Skip Version`, salin SHA-256).
- [x] `panels/audit.rs` (`OSS-03`/`04`/`05`): Sub-bagian **Hard-Farm Material Calculator** di `Audit -> Gaps` dengan filter `OSS-04` (auto `Non-Legend` saat `!is_member`), daftar bahan kurang Inv+Bank, progress bar, dan tombol 1-klik `/join` + `Load Bot`.
- [x] `panels/tools.rs` (`OSS-19`): Bagian collapsible **Quest & Shop ID Lookup** dengan search instan, filter `All | Shops | Quests | Live-Verified`, badge `Live-Verified` / `Advisory`, dan tombol 1-klik `Load Shop` / `Accept Quest` / `Copy ID`.
- [x] `panels/packets.rs` (`OSS-20`): Sub-tab ke-4 **`Presets`** berisi daftar preset QoL/crafting manusiawi dengan input parameter cepat, pratinjau paket, tombol `Send` (dengan guard login/in-game) & `Copy`.
- [x] `i18n.rs`: Seluruh label baru lengkap `en-US` & `id-ID` tanpa slang/calque/em-dash.

### Phase 3 — Verification Gate & Release Hygiene
- [x] `cargo fmt --check -p grimforge_core -p grimforge_ui`
- [x] `cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings`
- [x] `cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot -p grimlite_egui`
- [x] Cek `git diff --stat` (0 perubahan di `ruffle/`, `host/`, `bot/`, `frontend/`, `android/`, `headless/`).
- [x] Update status `OSS-03`, `OSS-04`, `OSS-05`, `OSS-16`, `OSS-19`, `OSS-20` di `docs/grimforge/research/oss-ecosystem-research.md` menjadi `Done (v0.10)`.

---

## 3. Guardrail Permanen
- Tidak memodifikasi folder upstream (`ruffle/`, `host/`, `bot/`, `frontend/`, `android/`, `headless/`).
- `grimforge_core` tetap 100% pure Rust tanpa UI/I/O/network.
- Tidak ada guessed `verified: true` untuk ShopID/QuestID — `Live-Verified` hanya untuk ID terbukti dari `shops.json` terverifikasi, misi terverifikasi, atau tangkapan live `ProtocolRecordLog`.
- Tidak ada `.unwrap()` / `.expect()` di jalur runtime.
