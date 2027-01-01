# GrimForge v0.11 — Community Knowledge Expansion, Acronym Search, Multi-Comp Ultra War Room & Mobile UI Stability

**Status:** `COMPLETED — v0.11.0 (Desktop & Android Ready)`
**Tanggal:** 2026-12-28
**Cakupan:** Integrasi kurasi *clean-room* dari **AQW Hub** (`aqwhub.com` / `Shell1010/AQW-md`, update s.d. Okt 2026) dan dataset evergreen **AQWG** (`sites.google.com/view/aqwg-net`) ke dalam katalog data, pencarian singkatan lintas panel, Multi-Comp Ultra War Room, stabilitas UI/UX Android & Desktop, serta panduan Codex dwibahasa (`en-US` & `id-ID`). Seluruh perubahan berada di `data/`, `grimforge_core/`, `grimforge_ui/`, `egui_ui/` (seam scroll tipis), `android/app/build.gradle.kts`, dan `docs/grimforge/`.

---

## 1. Keputusan Final Grill-me (Q1–Q9) — LOCKED 2026-12-28

| # | Keputusan |
| :---: | :--- |
| **Q1** | **Versioning & Blueprint:** Catat sebagai rilis baru di `docs/grimforge/V11_BLUEPRINT.md` dan naikkan `GRIMFORGE_RELEASE_VERSION` ke `"0.11.0"` (serta sinkronkan `versionName` Android). |
| **Q2** | **Penempatan Riset:** Simpan seluruh temuan audit AQW Hub & AQWG langsung di file riset yang sudah ada ([research/aqw-mechanics.md](research/aqw-mechanics.md) & [research/oss-ecosystem-research.md](research/oss-ecosystem-research.md)) tanpa membuat file riset baru. |
| **Q3** | **Cakupan Hard-Farm (`data/hard-farms.json`):** Ekspansi penuh 18 target baru (14 → **32 target**) + tambah kategori baru `HardFarmCategory::UtilitySet` (`"Utility / Set"`) untuk *ENNH*, *Awescended*, *HotLB*, *ArchDoomKnight*, *Drakath's Armor*, *Sepulchure's Helm*. |
| **Q4** | **UI Multi-Comp Ultra War Room (`panels/party.rs`):** Selector pill **Strategy Variant** (default comp paling aman; ganti varian otomatis memperbarui 4 slot class, enhancement, status consumables, taunt chart, dan teks *Copy LFG*). |
| **Q5** | **Kamus Singkatan AQW (`data/acronyms.json`):** Tambah modul pure Rust `grimforge_core::acronyms` (137 singkatan), pasang alias pencarian di **3 tempat** (`Audit -> Hard-Farm`, `Tools -> ID Lookup`, dan `Codex`), serta upgrade kamus Acronyms interaktif di Codex. |
| **Q6** | **Nation Reagent Library & Tips Membership/AC/WoD:** Data + Live Advisory + Codex — masukkan Nation reagents ke `data/drop-rates.json`, tips Membership-active (`requiresMember: true`) & Free AC/WoD ke `data/secrets.json`, plus bab Codex baru (*Choosing a Chronomancer & TCM Modes*, *Combat Stat Models & Consumables*, *Nation Reagent Farming Matrix*, *Membership, Free ACs & Wheel of Doom*) dan perbarui [guides/hidden-secrets.md](guides/hidden-secrets.md). |
| **Q7** | **Scope AQWDex / DPS Simulator:** Fokus v0.11 pada Paket A + B + C + stabilitas UI Desktop/Mobile + riset & dokumentasi penuh; rumus AQWDex disimpan di [research/aqw-mechanics.md](research/aqw-mechanics.md) dan *In-App Build / DPS Estimator* dicatat sebagai backlog v0.12 (`OSS-27`). |
| **Q8** | **UX 47 Faction di Audit:** 27 faction tambahan non-meta/kosmetik ditandai `priority: "low"` agar ringkasan Audit tetap fokus pada faction `critical/high/medium`, sementara seluruh 47 faction tetap tersedia lewat toggle *Show Low-Priority Factions* & pencarian. |
| **Q9** | **Multi-Comp + Maid Push & Sinkronisasi Android:** Maid Remake Multi-Tab Push ikut memakai 4 slot dari *Strategy Variant* yang aktif (`plan_synergy_for_ultra_slots`), dan `android/app/build.gradle.kts` disinkronkan ke `versionName = "0.11.0"` (`versionCode = 1100`). |

---

## 2. Active File Ownership / Multi-Chat Collision Guard

> **Aturan koordinasi lintas chat:** File di bawah ini **dipesan (reserved)** untuk pengerjaan **GrimForge v0.11**. Jika ada chat paralel yang sedang berjalan, jangan mengedit file yang sama sebelum v0.11 selesai di-merge/commit.

| Layer | Reserved Paths | Tujuan Utama di v0.11 |
| :--- | :--- | :--- |
| **Catalogs (`data/`)** | `data/acronyms.json` *(baru)*, `data/hard-farms.json`, `data/factions.json`, `data/dailies-weeklies.json`, `data/drop-rates.json`, `data/secrets.json`, `data/ultras.json` | Ekspansi clean-room advisory (`verified: false`, zero guessed protocol IDs) |
| **Pure Core (`grimforge_core/src/`)** | `catalog.rs`, `auditor.rs`, `acronyms.rs` *(baru)*, `hard_farms.rs`, `lookup.rs`, `war_room.rs`, `updater.rs`, `lib.rs` | `ProvenanceSource::Aqwg`, `requires_member`, `UltraCompVariant`, `HardFarmCategory::UtilitySet`, alias search, bump `"0.11.0"` |
| **Native UI (`grimforge_ui/src/`)** | `i18n.rs`, `panels/party.rs`, `panels/audit.rs`, `panels/tools.rs`, `panels/codex.rs` | Selector Strategy Variant, chip `Utility / Set`, acronym search wiring, 3 bab Codex baru + upgrade bab Acronyms |
| **Docs (`docs/grimforge/`)** | `V11_BLUEPRINT.md`, `README.md`, `LANDING_PAGE_BRIEF.md`, `guides/hidden-secrets.md`, `research/aqw-mechanics.md`, `research/oss-ecosystem-research.md` | Roadmap lock, collision guard, riset AQW Hub/AQWG/AQWDex, panduan pemain & brief rilis |

*(Folder upstream `ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`, dan engine upstream `android/` **tidak disentuh**.)*

---

## 3. Checklist Implementasi

### Phase 0 — Roadmap Lock, Collision Guard & Riset (`docs/grimforge/`)
- [x] Buat `docs/grimforge/V11_BLUEPRINT.md` (keputusan Q1–Q9, Active File Ownership, checklist).
- [x] Daftarkan `V11_BLUEPRINT.md` & catatan collision guard di `docs/grimforge/README.md`.
- [x] Perbarui `docs/grimforge/research/oss-ecosystem-research.md` (`OSS-27` backlog v0.12, `OSS-28` Done v0.11, addendum audit `AQW Hub` Okt 2026, entri baru `AQWG` evergreen reference).
- [x] Perbarui `docs/grimforge/research/aqw-mechanics.md` (seksi 8: 8 Class Stat Models, AP/SP/DoT scaling, Forge summary, 31 Consumable Buff Presets).
- [x] Perbarui `docs/grimforge/guides/hidden-secrets.md` & `enhancement-handbook.md`, plus tambah `guides/chrono-and-combat-guide.md` & `guides/nation-and-reputation-guide.md`.
- [x] Sinkronkan `docs/grimforge/LANDING_PAGE_BRIEF.md` & `ANDROID_BLUEPRINT.md` ke `v0.11.0`.

### Phase 1 — Pure Rust Core & Data Catalogs (`data/`, `grimforge_core/`)
- [x] `catalog.rs` & `auditor.rs`: tambah `ProvenanceSource::Aqwg`, `SecretPredicate::requires_member: Option<bool>`, dan `UltraCompVariant` (`#[serde(default)] pub variants: Vec<UltraCompVariant>`) pada `UltraBossEntry`.
- [x] `data/acronyms.json` + `grimforge_core/src/acronyms.rs` + `lib.rs`: kamus clean-room 137 singkatan AQW dan helper pure Rust `matches_with_acronyms` & `search_acronyms`.
- [x] `data/hard-farms.json` + `hard_farms.rs`: tambah `HardFarmCategory::UtilitySet` (`"Utility / Set"`), perluas 14 → 32 target, dan hubungkan alias search singkatan.
- [x] `lookup.rs`: hubungkan alias search singkatan pada `Quest & Shop ID Lookup`.
- [x] `data/factions.json`: perluas 20 → 47 faction (27 faction evergreen AQWG bertanda `priority: "low"` per Q8).
- [x] `data/dailies-weeklies.json`: tambah 5 challenge modern (*Ultra Gramiel*, *GrimChallenge*, *TempleShrine*, *AstralShrine*, *KathoolDepths*) → 27 tugas.
- [x] `data/drop-rates.json`: tambah *Nation Reagent Library* dan drop boss penting.
- [x] `data/secrets.json`: tambah tips Membership-active (`requiresMember: true`), Free 1,500 ACs/tahun, Wheel of Doom, dan Chrono spending.
- [x] `data/ultras.json` + `war_room.rs` + `synergy.rs`: tambah `variants` multi-comp (*Ultra Speaker*: 4/3/2/1.5 Taunt, *Ultra Darkon*, *Ultra Dage*, *Ultra Nulgath*, *Champion Drakath*), `resolve_ultra_variant()`, `format_lfg_callout_for_comp()`, dan `plan_synergy_for_ultra_slots()`.
- [x] `updater.rs` & `android/app/build.gradle.kts`: naikkan `GRIMFORGE_RELEASE_VERSION` & `versionName` ke `"0.11.0"` (`versionCode = 1100`).
- [x] Unit test lengkap di `grimforge_core`.

### Phase 2 — Native UI, Mobile/Desktop Stability & Bilingual Codex (`grimforge_ui/`, `egui_ui/`)
- [x] Stabilitas UI Mobile & Desktop: `aqw_tab_bar` responsif (auto-wrap di layar sempit/portrait), clamped `aqw_pill` & `aqw_collapsible_toggle`, clamped `max_dock_w` tanpa overflow kanan, adaptif dock header (`<390dp`/`<340dp`), safe rail scroll reservation (`BOTTOM_UTILITY_H = 58dp`), scrollable mobile tab popover, clamped toast `max_width`, `mobile_panel_wide_modes` + `request_wide_mode` support, serta horizontal scroll `grimlite_bot_manager` di dock sempit (`egui_ui/src/lib.rs`).
- [x] `panels/party.rs`: selector pill *Strategy Variant* + sinkronisasi Maid Remake Multi-Tab Push (`Match Active Ultra Strategy`).
- [x] `panels/audit.rs`: chip filter `Utility / Set` di `Hard-Farm Material Calculator`, alias search aktif, badge kategori `Membership`, dan **Faction Reputation Roadmap (47 Factions)** collapsible dengan toggle *Show Low-Priority Factions*.
- [x] `panels/tools.rs`: alias search singkatan aktif pada `Quest & Shop ID Lookup`.
- [x] `panels/codex.rs`: upgrade menjadi **6 kategori, 14 bab bilingual `en-US`/`id-ID`** collapsible accordion + **Live Searchable AQW Acronyms Directory** (0 em-dash).
- [x] `i18n.rs`: seluruh string baru `en-US` & `id-ID` lengkap tanpa slang/em-dash.

### Phase 3 — Verification Gate & Release Hygiene
- [x] `cargo fmt --check -p grimforge_core -p grimforge_ui`
- [x] `cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings`
- [x] `cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot -p grimlite_egui` (termasuk stress test 4 viewport `740×360`, `844×390`, `390×844` portrait, `1280×720` desktop).
- [x] Cek `git diff --stat` (0 perubahan di `ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`, `android/src/`).
- [x] Tandai `OSS-28` menjadi `Done (v0.11)` di `oss-ecosystem-research.md`.

---

## 4. Guardrail Permanen
- Tidak memodifikasi folder upstream (`ruffle/`, `host/`, `bot/`, `frontend/`, `headless/`).
- `grimforge_core` tetap 100% pure Rust tanpa UI/Ruffle/I/O/network.
- Tidak ada guessed `verified: true` untuk `ShopID`/`QuestID`/`ProcID`/`EnhPatternID` — seluruh entri baru AQW Hub & AQWG bersifat *clean-room advisory* (`verified: false`).
- Tidak ada `.unwrap()` / `.expect()` di jalur runtime.
- Wajib memakai widget vektor di `grimforge_ui/src/theme.rs` (dilarang tag ASCII atau prefix teks dropdown).
