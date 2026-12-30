# GrimForge v0.8 — Endgame Mastery, Live Telemetry & Zero-Friction Companion Blueprint

**Status:** `COMPLETED — v0.8 Final`  
**Visi v0.8:** Setelah v0.7 menjadikan GrimForge sebagai *Intelligent AQW Companion*, **v0.8** memfokuskan rilis pada 4 pilar berdampak tertinggi yang realistis tanpa *scope creep*: **2026 Meta Core + Live Protocol Recorder + Precision Fast Travel**, **Live Farm Monitor & Near-Cap Alerts**, **Endgame Tri-State Dependency Tree & Ultra War Room**, serta **Actionable Dailies & Automation 3.0**.

**Sumber Riset:** Dikurasi dari audit 16 sumber ekosistem AQW (`OSS-01` s.d. `OSS-26`) di [oss-ecosystem-research.md](research/oss-ecosystem-research.md) dan telah melalui tinjauan arsitektur silang dengan kepatuhan penuh pada [AGENTS.md](../../AGENTS.md).

**Cara Eksekusi (Antigravity):**
Ikuti aturan di [AGENTS.md](../../AGENTS.md). Sebelum menulis kode di setiap Phase, jalankan skill **`grill-me` (satu pertanyaan per giliran)** untuk mengunci seluruh detail UX & edge case bersama user, lalu eksekusi hingga seluruh Verification Gate Rust (`fmt`, `clippy`, `test`, `0 upstream diff`) hijau dan centang progresnya di bawah ini.

---

## Ringkasan 4 Phase v0.8

| Phase | Fokus Utama | Backlog Terkait | Dampak Harian |
| :---: | :--- | :--- | :--- |
| **1** | **2026 Meta Core, Live Boosts & 4x Stacker, Protocol Recorder, Fast Travel, & Toast** | `OSS-01`, `OSS-09`, `OSS-10`, `OSS-14`, `OSS-17`, `OSS-21`, `OSS-24`, `OSS-26` + *AC Sweep* | Katalog akurat Des 2026, boost 4x stacker, bukti `verified: true` mandiri sejak awal, jump Map+Cell+Pad+Private, & fondasi Toast untuk semua fase. |
| **2** | **Live Farm Monitor & Near-Cap / Bag Alerts** | `OSS-02`, `OSS-12`, `OSS-13` + *Near-Cap Alert* | Gold/XP/Drop-rate ETA real-time (dengan spike read-only `bot/src/capture` + fallback Snapshot-Delta) + alarm Gold >= 90M & stack >= 95%. |
| **3** | **Tri-State Endgame Dependency Tree & Ultra War Room** | `OSS-06`, `OSS-07`, `OSS-11`, `OSS-25` | Pohon syarat `[✓]/[✗]/[?]` live (Forge/Class/+51%/Ultra), chart taunt Ultra di `Party`, cek stok consumables Ultra, & 1-klik Copy LFG. |
| **4** | **Actionable Dailies, Bot 3.0 (Quick-Load/Recovery/Sanitizer 2.0) & Zen Mode** | `OSS-15`, `OSS-18`, `OSS-22`, `OSS-23` *(ringan)* | 1-klik Daily `.gbot`, 20 misi terkelompok + 5–8 misi prioritas baru, Quick-Load & crash recovery aman, Sanitizer 2.0, & Zen Mode (`Ctrl+F12`). |

---

## 3 Guardrail Teknis Wajib v0.8

1. **`OSS-12` Mandatory Read-Only Spike (`bot/src/capture`):** Sebelum menulis kode Phase 2, lakukan inspeksi read-only pada `bot/src/capture` untuk memastikan apakah stream paket masuk (`addGoldExp`/`dropItem`) sudah terekspos bersih dengan cursor/buffer aman tanpa memodifikasi `bot/`. Jika tidak terekspos aman, **wajib fallback bersih ke Snapshot-Delta Mode** — jangan pernah memodifikasi folder upstream `bot/`.
2. **`OSS-21` Protocol Recorder Safety (`world.shopinfo` & `world.questTree`):** Verifikasi path read-only `bot/src/game/grabber.rs` menunjukkan path Flash sah adalah **`world.shopinfo`** (shop) dan **`world.questTree`** (quest, bukan `world.quests`). Polling perekam **hanya** berjalan di background worker saat toggle opt-in aktif dan langsung berhenti saat dimatikan/logout.
3. **`OSS-25` Tri-State Storyline Dependency:** Status setiap simpul prasyarat wajib memakai **Tri-State**:
   - **`[✓] Terpenuhi`** (terbukti dari live snapshot: Level, Class, Item Inv+Bank, Rep Rank, Legion)
   - **`[✗] Belum`** (terbukti belum terpenuhi dari live snapshot)
   - **`[?] Perlu Cek Manual`** (untuk `requiredStories` yang belum memiliki pemetaan bitstring/quest ID live agar tidak pernah memunculkan silang merah palsu).

---

## Phase 1 — 2026 Meta Core, Live Boosts, Protocol Recorder, Fast Travel & Toast

**Target:** Memperbarui otak katalog ke meta Desember 2026, membangun infrastruktur Toast/Status Pill & Live Protocol Recorder sejak awal agar seluruh fase berikutnya berdiri di atas fondasi yang solid, plus quick win harian terbesar (*Fast Travel Presisi*, *Boost 4x Stacker*, *EST Reset*, & *Sweep Unprotected AC*).

> **Keputusan Desain Final Phase 1 (Terkunci via `grill-me`):**
> 1. **Today in AQW (`Audit`):** Strip kompak di atas panel `Audit` berisi countdown EST Daily/Weekly Reset, pill Active Server Boosts + badge **4x Stack Ready**, dan Seasonal Reminder bulan berjalan; fetcher `artix.com/calendar/` auto-fetch non-blocking (cache 12 jam, offline-safe, toggle opt-out di `Options -> GrimForge`).
> 2. **Live Protocol Recorder (`Tools -> Loaders` + shortcut `Packets`):** Card *collapsible* ringkas; polling pasif ~1.5 detik berjalan senyap **tanpa** mengubah `BridgeStatus` menjadi `Busy`; menangkap dari `world.shopinfo`, `world.questTree`, dan `world.myAvatar.items` (`ProcID`/`EnhPatternID`); tombol *Copy Verified JSON* + *Save to File* (`recorded_protocol.json`); auto-stop saat OFF/logout.
> 3. **Precision Fast Travel (`Tools -> Quick Jumps`):** Toggle *Private Room* default OFF + input room `9999` + tombol `Rand` (teks biasa, tanpa emoji); alur `/join` → `moveToCell(cell, pad)` wajib cek non-combat dan `wait_until` map pindah sebelum `moveToCell` (batal + Toast error jika join gagal).
> 4. **Toast, Status Pill & 1-Click AC Bag Sweep:** Toast Queue (`VecDeque<Toast>`, maks 3, ~3.5s) di **pojok kanan-bawah viewport/jendela**; Status Pill (`map · cell / pad`) di **footer dock**; *Sweep Unprotected AC* di `Audit` & `Loadout` cek non-combat, berhenti aman jika masuk combat/logout di tengah jalan, laporkan `Moved X/Y AC items` di Toast, lalu jalankan lightweight inventory re-sync.
> 5. **2026 Meta (`OSS-09`):** `Acheron` masuk 19-Forge checklist di `Options -> GrimForge` + tooltip proc resmi AE Lorepedia; tag `Orc`/`Drakath` masuk parser `telemetry.rs` & Audit tanpa memperpanjang dropdown 9 preset Loadout.

- [x] **Clean-Room Meta Catch-Up 2025–2026 (`OSS-09`, `OSS-10`, `OSS-26`):**
  - `data/classes.json`: Tambahkan class meta terlewat (*Hollowborn Vindicator*, *Sovereign of Storms*, *Lich*, *Debris HighLord*, *King's Echo*, *Scion of Flames*, *Phantom Chronomancer*, *Master Martial Artist*, *Glaceran Warlord / Dark Glaceran Warlord*, *Kathool Adept*, *CardClasher*) + alias *Chrono ShadowSlayer* ↔ *Chrono ShadowHunter*.
  - `data/enhancements.json`: Lengkapi Forge Weapon #19 (**Acheron**) + ringkasan proc/CD/tradeoff resmi AE Lorepedia untuk tooltip UI.
  - `data/ultras.json`: Tambahkan **Ultra Gramiel** & **GrimChallenge** (8 Ultra Weeklies lengkap) + Ultra Dailies utama (*TempleShrine*, *AstralShrine*, *KathoolDepths*).
  - `data/factions.json`: Tambahkan 7 reputasi endgame kritis (*Grimskull Trolling*, *Hollowborn*, *Yew Mountains*, *Loremaster*, *Chronospan*, *Somnia*, *Monster Hunter*).
  - `data/boost-ladder.json`: Lengkapi *Celestial of Mysteries*, *Eclipse Ascension*, *Malgor's ShadowFlame Blade*, *Head of the Legion Beast*, *Fire Champion Armor*, *Empowered Ultra Weapons* (*Caladbolg/Bloodletter/Higure/Prismatic Manslayers*), *Sin of the Underworld*, *Starlight of the Empyrean*.
  - `grimforge_core/src/telemetry.rs` & `types.rs`: Tambahkan dukungan tag damage rasial resmi tersisa (`Orc`, `Drakath`).
  - `data/secrets.json` & `panels/codex.rs`: Tambahkan kode gratis Valencia (`/join museum`), bab mini **AQW Acronyms Glossary**, & catatan resmi AE (*DoT/HoT unaffected by damage boosts*, *Gold Cap 100M*).
- [x] **EST Reset Countdown, Seasonal Reminders & Live Boost 4x Stacker (`OSS-01`, `OSS-24`, `OSS-26`):**
  - **EST Reset Countdown (0 API):** Kalkulasi murni di `grimforge_core` untuk **Daily Reset (`00:00 EST`)** & **Weekly Reset (`Jumat 00:00 EST`)** di sebelah Dailies/Weeklies pada `Audit`.
  - **Month-Aware Seasonal Reminders (0 API):** Pengingat otomatis di `Audit` saat item/class musiman belum dimiliki di bulan aktifnya (*Mar:* Shogun Paragon Pet; *Mei:* Dark Lord; *Jun:* Burning Sword of Doom; *Sep:* Polly Roger & Celestial Pirate Commander; *Des:* Frostval Barbarian).
  - **Live Artix Calendar Boost Detector + Server × Personal 4x Stacker:** Fetcher async non-blocking di `grimforge_ui` (`reqwest` blocking di worker + cache disk 12 jam, *offline-safe*) untuk **5 Core Boosts** (*2x XP/Class/Rep/Gold/All*) + **8 Resource Boosts** (*Void Auras, Spirit Orbs, Dark Spirit Orbs, Blood Gems, Essences+Totems, Legion Tokens, Unid 34/35, TempleShrine*). Hubungkan 2x Server Boost aktif dengan stok `ServerUse` Boost milik akun di Inv/Bank untuk menampilkan notifikasi **4x Stack Opportunity** & mengangkat prioritas misi terkait.
- [x] **Live Protocol Recorder (`OSS-21` — Unblocker `verified: true`):**
  - Toggle opt-in *Record Live IDs* di `Tools` / `Packets` yang polling `world.shopinfo` & `world.questTree` secara aman hanya di background worker saat aktif.
  - Menangkap `ShopID`, `ItemID`, `ShopItemID`, `EnhPatternID`, `ProcID`, dan `QuestID` dari sesi live + tombol **Copy Verified JSON Snippet** (dengan stamp `verified: true` & timestamp) untuk memverifikasi shop Forge (`#2142–#2144`) dan shop lainnya secara sah.
- [x] **Precision Fast Travel: Map + Cell + Pad + Private Room (`OSS-14`):**
  - Upgrade **Quick Jumps** di `panels/tools.rs` dengan preset presisi (`tercessuinotlim` → *Twins/Taro/Swindle/Makais/Nulgath*, `icestormarena` → `r3c`, `timeinn` → `r3`, `escherion` → `Boss`, `doomvault`/`doomvaultb`, `underworld` → `s1`, dll.) + toggle **Private Room** (`-9999` / custom room) yang mengeksekusi `/join` → `moveToCell(cell, pad)`.
- [x] **Non-Blocking Toast Queue, Runtime Status Pill & 1-Click AC Bag Sweep (`OSS-17` + UX Blind Spot):**
  - Tambahkan `VecDeque<Toast>` non-blocking di `GrimForgeShell` (0 crate baru) untuk feedback aksi Equip/Enhance/Sync/Fast Travel/Sweep/Bot + status pill ringkas `map · cell / pad` aktif.
  - Tambahkan **Bag Breakdown** (*AC Free-Bankable* vs *Non-AC*) + tombol mandiri **1-Click "Sweep Unprotected AC to Bank"** memakai `ProtectionPolicySummary::auto_bank_candidates` yang sudah ada (aman: hanya item `bCoins == true` yang tidak dilindungi).

**Acceptance Criteria:**
- `parse_game_catalog` & unit test hijau untuk seluruh entri meta 2026 baru + tag `Orc`/`Drakath`.
- EST reset countdown, seasonal reminder, & 4x Boost Stacker terverifikasi lewat unit test deterministik di `grimforge_core`.
- Protocol Recorder hanya polling saat opt-in aktif, tidak pernah panic pada JSON Flash parsial, dan berhenti saat toggle OFF / logout.
- Fast Travel mengeksekusi `/join` → `moveToCell` dengan hormat terhadap toggle Private; AC Sweep tidak pernah mem-bank item Non-AC atau item terproteksi.

---

## Phase 2 — Live Session Farm Monitor & Near-Cap / Bag Alerts

**Target:** Menghadirkan telemetri sesi farming real-time (Gold/XP/Rep/Drops per jam + estimasi 90% CDF drop berikutnya) serta perlindungan *Near-Cap* agar hasil farming tidak terbuang sia-sia.

> **Keputusan Desain Final Phase 2 (Terkunci via `grill-me` + Spike `bot/src/capture`):**
> 1. **Live Packet Mode Terbukti Native (0 Perubahan `bot/`):** `Bot::new()` sudah memanggil `capture.start()`, dan `CaptureProxy` mengekspos `add_interceptor` / `remove_interceptor` secara publik (sudah inflate zlib). Callback `SessionPacketInterceptor` melewati `outbound == true`, melakukan fast substring pre-filter (`"addGoldExp"` / `"dropItem"`) sebelum JSON parse, mengirim via non-blocking `try_send`, dan otomatis di-unregister via `remove_interceptor` di `Drop`.
> 2. **Layout Live Farm Monitor (`Bot` + `Audit`):** Kartu di panel `Bot` default **collapsed** menjadi 1 baris (`Active | Kills/m | Gold/hr | XP/hr`); saat expanded, daftar drop dibatasi `ScrollArea` (`max_height ~140px`). Ringkasan 1 baris juga muncul di `Audit -> Overview` saat ada aktivitas sesi.
> 3. **Active-Time Clock & Guard CDF:** `active_secs` hanya menambah delta antar event `<= 60s` (jeda AFK > 60s tidak dihitung), warm-up `< 10s` menampilkan total mentah / `"warming up..."`, dan guard `Kills-to-90%`: `drops == 0 -> "-"`, `p >= 1.0 -> 1` (bebas `NaN`/`inf`).
> 4. **Verified Drop-Rate Badges (`OSS-02`):** `data/drop-rates.json` (52 item terverifikasi AE/Wiki, atribusi MIT `R41CY/AQWikiTools`) tampil di Live Farm Monitor & daftar Target Items `Audit -> Bot Builder` dengan pencocokan case-insensitive + normalisasi.
> 5. **Near-Cap Anti-False-Positive:** Wajib mengecualikan `EquipmentSlot::Class` / `sType == "Class"` (`iQty` menyimpan Class Points `302,500`). Toast Warning deduplikasi 1× per sesi hanya untuk **Gold >= 90M** & item di **`Inventory`** (`max_stack >= 10`, `>= 95%`); item Bank ditampilkan sekunder di kartu Audit saja. Warna: `95–99%` kuning vs `100% FULL` merah.

- [x] **Mandatory Read-Only Spike `bot/src/capture` (`OSS-12` Guardrail):**
  - Audit read-only `bot/src/capture` untuk memverifikasi eksposur buffer/cursor paket masuk (`addGoldExp`/`dropItem`).
  - Dokumentasikan hasil spike & skema paket/Flash AS3 terverifikasi (`OSS-13`) di [aqw-mechanics.md](research/aqw-mechanics.md).
  - Tentukan mode sumber data `SessionMonitor`: **Live Packet Mode** (bila terekspos aman tanpa mengubah `bot/`) atau **Snapshot-Delta Fallback Mode** (100% deterministik via diff snapshot berkala).
- [x] **Live Session Farming Monitor & Verified Drop-Rate Badges (`OSS-12`, `OSS-02`):**
  - Modul murni `grimforge_core::session` (`SessionMonitor`) menghitung durasi sesi, **Gold/jam, XP/jam, Rep/jam, Kills/menit**, **Drops/jam**, *empirical drop rate* (`drops/kills`), **estimasi kill ke 90% CDF next drop** ($\lceil \ln(0.1) / \ln(1 - p) \rceil$ dengan guard `p <= 0` / `p >= 1`), serta jendela *inactivity expiry* agar AFK tidak membiasakan laju.
  - Kurasi `data/drop-rates.json` (52 item terverifikasi AE/Wiki dari `R41CY/AQWikiTools`, lisensi MIT + atribusi provenance) untuk badge *verified drop rate* di samping laju empiris.
- [x] **Near-Cap Alert (0 API, Data Sudah Ada di Snapshot):**
  - Peringatan otomatis di `Audit` + Toast non-blocking saat **Gold >= 90,000,000** (mendekati cap resmi `100M`) atau saat item farming/reagent mendekati `max_stack` (`iQty / iStk >= 95%`, mis. *Void Aura*, *Tainted Gem*, *Diamond of Nulgath*, *Legion Token*).
  - Terintegrasi dengan tombol **Bag Breakdown & Sweep AC** (dari Phase 1) jika slot Inventory hampir penuh.

**Acceptance Criteria:**
- Hasil spike `bot/src/capture` terdokumentasi jelas dan `git diff --stat` memastikan **0 perubahan** di `bot/`/`host/`.
- Unit test `grimforge_core::session` memverifikasi rumus Gold/XP/Rep/hr, 90% CDF tanpa `NaN`/`inf`, reset inactivity window, dan threshold Near-Cap (`Gold >= 90M`, `iQty / iStk >= 95%`).

---

## Phase 3 — Tri-State Endgame Dependency Tree & Ultra War Room

**Target:** Mengubah `Audit` menjadi perencana prasyarat endgame yang jujur (tanpa false-negative storyline) dan mengubah `Party` menjadi **Ultra War Room** lengkap (taunt chart + cek stok consumables + 1-klik LFG).

> **Keputusan Desain Final Phase 3 (Terkunci via `grill-me`):**
> 1. **Penempatan & UX Dependency Tree (`Audit -> Gaps`, `OSS-25`):** Ditempatkan di bagian atas sub-tab `Gaps` dengan filter kategori (*All / Forge / Classes / Boost Gear / Ultras*) + toggle **`Hide Completed`**. Semua root target **default collapsed** (1 baris ringkas `[OK]/[X]/[?]`) agar tidak menenggelamkan *Missing Core Classes* & *Tips*. Node storyline `[?] Perlu Cek Manual` memiliki checkbox manual persisten di `AccountPreferences.completed_stories` (`#[serde(default)]`) sehingga dapat ditandai `[OK] (Manual)`.
> 2. **Skema `data/prerequisites.json` (`allOf`/`anyOf` + ~21 Target):** Mendukung node kondisi rekursif `allOf` (AND) & `anyOf` (OR) dengan pencocokan nama case-insensitive, mencakup Forge (termasuk Helm inti `Vim` & `Pneuma`), Endgame Classes (termasuk `Arcana Invoker`), Boost Gear (`+51% Weapon` & `RGoW`), dan Ultra Unlocks (`Ultra First Speaker`, `Ultra Gramiel`), dengan deteksi siklus DFS & validasi referensial di `parse_game_catalog`.
> 3. **Ultra War Room (`Party`, `OSS-06`):** Panel `Party` dipecah menjadi 2 sub-tab (**`Ultra War Room`** | **`Synergy & Patcher`**) dan `RailPanel::Party.supports_wide_dock() = true`. Sub-tab `Ultra War Room` berjalan penuh untuk **1 akun tunggal** (tidak terblokir syarat `>= 2` tab milik Synergy). Tabel Taunt Chart berwarna (Ultra Speaker 2-Taunt & 3/4-Taunt, Ultra Gramiel, Ultra Dage, Ultra Darkon, Ultra Nulgath) dibungkus `ScrollArea::horizontal()` + tombol pintas `Expand Wide (760px)` saat `!wide_mode`.
> 4. **Actionable Consumables & Smart LFG (`OSS-07`, `OSS-11`):** Cek stok live Inv + Bank dengan 4 status: **Ready (Hijau)**, **Low Stock (Kuning: `< 10` Scroll/Potion, `< 3` Elixir/Tonic)**, **Bank Only (Kuning + tombol 1-klik `Unbank` non-combat + Toast)**, dan **Missing (Merah + banner tegas jika boss butuh `taunt: true` & `Scroll of Enrage == 0`)**. 1-Click Copy LFG auto-centang role class aktif user dan fallback server ke `preferences.preferred_server` bila server live kosong.

- [x] **Tri-State Endgame Prerequisite Dependency Tree Resolver (`OSS-25`):**
  - Buat `data/prerequisites.json` memetakan pohon syarat (`minLevel`, `requiredClasses`, `requiredItems`, `requiredFactions`, `requiresLegion`, `requiredStories` beserta jalur `/join` resmi seperti *13 Chaos Lords* & *Shadows of War / Malgor Saga*) untuk target Forge, Class Endgame, +51%/RGoW, dan Ultra Boss unlocks.
  - Engine murni di `grimforge_core` mengevaluasi setiap simpul terhadap `AccountSnapshot` dengan status **Tri-State**:
    - **`[✓] Terpenuhi`** (terbukti di snapshot)
    - **`[✗] Belum`** (terbukti kurang di snapshot)
    - **`[?] Perlu Cek Manual`** (untuk `requiredStories` yang belum punya pemetaan bitstring/quest live)
  - Render pohon interaktif di panel `Audit` dengan tombol aksi langsung (`/join`, `Open Mission`, `Open Forge`).
- [x] **Ultra Boss Attack Pattern & Taunt Chart (`OSS-06`):**
  - Perluas `data/ultras.json` dengan jadwal loop serangan multi-kolom (*Warning / Taunt / Zone / Decay / Truth / Listen*) untuk Ultra tersulit (**Ultra Speaker 2-man & 3-man**, **Ultra Gramiel**, **Ultra Dage**, **Ultra Darkon**), terinspirasi format MIT `aqw-lodestar`.
  - Render tabel berwarna di `panels/party.rs` di samping komposisi 4-class & Maid Synergy (tanpa jendela overlay eksternal).
- [x] **Boss-Specific Consumables Advisor & 1-Click Copy LFG (`OSS-07`, `OSS-11`):**
  - Tambahkan field opsional `consumables` (`elixir`, `tonic`, `potion`) pada recipe mode `Ultra` / `Solo` di `data/classes.json` & `data/ultras.json` (*Scroll of Enrage*, *Fate Tonic*, *Potent Malevolence Elixir*, *Felicitous Philtre*).
  - Cek stok consumables secara live di Inventory + Bank → tampilkan peringatan tegas jika *Scroll of Enrage* atau potion inti kosong sebelum masuk Ultra!
  - Tambahkan tombol **1-Click Copy SOS / LFG Callout** (`OSS-11`) di `panels/party.rs` (100% lokal, otomatis terisi server, `/join map-roomId`, class aktif, dan role Ultra yang masih kosong).

**Acceptance Criteria:**
- Unit test memverifikasi evaluasi Tri-State (`Satisfied`, `Missing`, `ManualCheck`) termasuk deteksi siklus/referential integrity di `parse_game_catalog`.
- Unit test memverifikasi pengecekan stok consumables Ultra (Inv + Bank) dan format LFG callout.

---

## Phase 4 — Actionable Dailies, Bot 3.0 & Zen Mode

**Target:** Menutup alur otomasi harian agar bebas friksi — 1-klik Daily `.gbot`, pustaka misi terkelompok rapi, `.gbot` Quick-Load + Crash Recovery + Sanitizer 2.0, serta Zen Mode untuk layar bersih.

> **Keputusan Desain Final Phase 4 (Terkunci via `grill-me`):**
> 1. **Actionable Daily Hub & Categorized Missions (`OSS-22`, `OSS-23`):** Card collapsible **Daily Hub** (default collapsed 1 baris) di `Audit -> Overview` tepat di bawah `TODAY IN AQW` dengan checkbox per daily dan tombol **1-Click Build Daily `.gbot`** yang **tidak looping** (berhenti rapi setelah selesai). Hanya daily ber-`QuestID`/step terverifikasi repo yang ikut kompilasi `.gbot`; daily manual/interaktif tetap tampil dengan `/join` dan otomatis dilewati. Auto-skip wajib mengecek **`requires_member && !snapshot.is_member`**, `completed_if_any_item`, dan **`owned >= max_stack`**. 20 misi lama dikelompokkan per `category` + ditambah **6 misi endgame/daily terverifikasi 100% dari `bots/`** (total 26 misi, zero guessed IDs).
> 2. **Quick-Load `.gbot` & Per-Account Crash Recovery (`OSS-15`):** Strip collapsible **Quick-Load Bots** di panel `Bot` memindai `bots/` lokal + folder `.gbot` tersimpan di `StorageRoot` (dedup, maks kedalaman 2, `ScrollArea` max_height `~150px`, graceful bila folder kosong). Metadata recovery `bot_recovery.json` disimpan **per akun** di `StorageRoot` (tidak mengubah file `.gbot` asli); `clean_shutdown = true` diset saat `Drop` maupun saat bot berhenti normal; recovery banner hanya menawarkan `Reload for Review` & `Dismiss` (0% auto-start, aman bila file dihapus/dipindah).
> 3. **Sanitizer 2.0 (`OSS-15`):** `patch_gbot` melakukan deduplikasi `Quests` (by `QuestID`) dan `Drops` (case-insensitive, preserve first order), membersihkan entri `Skills` kosong/whitespace/tidak valid saja (**dilarang** menghapus skill duplikat berurutan demi menjaga rotasi class AQW!), dan menjalankan **Raw `CmdPacket` Safety Inspector** (warning-only di `validation.warnings`, idempoten).
> 4. **Zen Mode (`Ctrl+F12`, `OSS-18`):** Menyembunyikan Left Rail (`64px`) & Dock sementara (Top Tab Bar tetap dipertahankan), memperluas kanvas Flash ke kiri lewat helper tunggal `GrimForgeShell::effective_left_rail_width()`, menangkap `Ctrl+F12` bahkan saat fokus di kanvas Flash/Ruffle, merender pill `Exit Zen (Ctrl+F12)` di `Order::Foreground`, dan memulihkan state dock sebelumnya saat keluar.

- [x] **Actionable Daily Hub & Categorized Mission Library Ringan (`OSS-22`, `OSS-23`):**
  - Perluas `data/dailies-weeklies.json` (*Elders' Blood*, *Dage's Scroll Fragment*, *Shadow Shroud*, *Crypto Token*, *C-Armor Token*, *Friendship NPCs*) + tombol **1-Click Build Daily `.gbot`** yang otomatis melewati daily yang item-nya sudah dimiliki/max.
  - Kelompokkan 20 misi yang sudah ada di `data/missions/*.json` ke dalam kategori jelas (*Classes, Endgame/Nulgath/Legion, Reputation, Storylines, Ultras, Dailies, Seasonal*) + tambah **5–8 misi Daily/Endgame prioritas tertinggi** (fokus kualitas & keterpeliharaan, bukan mengejar kuota massal).
- [x] **Searchable `.gbot` Quick-Load, Crash Recovery & Sanitizer 2.0 (`OSS-15`):**
  - Panel `Bot` memindai folder `.gbot` lokal user dalam 1 daftar *searchable* cepat tanpa membuka File Explorer berulang kali.
  - Simpan metadata recovery bot terakhir secara terpisah di `storage.rs` (tidak mengubah file `.gbot`) — bila aplikasi tertutup tidak bersih, tawarkan *"Reload last bot for review"* (tidak pernah auto-start).
  - **Community `.gbot` Sanitizer 2.0:** Auto-deduplikasi `Quests` (by `QuestID`) & `Drops` (case-insensitive), membersihkan entri `Skills` kosong/invalid saja (mempertahankan pengulangan skill berurutan untuk rotasi class AQW), plus **Raw `CmdPacket` Safety Inspector** yang memperingatkan jika skrip komunitas memuat raw `%xt%` packet ber-room ID hardcoded atau berisiko.
- [x] **Zen / Screenshot Mode (`OSS-18`):**
  - Shortcut 1 tombol (`Ctrl+F12` + tombol toggle kecil) untuk menyembunyikan Left Rail & sidebar secara instan demi kanvas game penuh yang bersih tanpa memutus sesi Flash.

**Acceptance Criteria:**
- Unit test memverifikasi skip daily yang sudah dimiliki, auto-deduplikasi `.gbot` komunitas, deteksi raw `CmdPacket` berisiko, dan perilaku crash recovery (zero auto-start, file `.gbot` tidak berubah).
- Zen Mode dapat di-toggle bolak-balik tanpa memutus sesi atau mereset state panel.

---

## Backlog Digeser ke v0.9 (Sengaja Dipangkas dari v0.8)

Item berikut tetap tercatat di [oss-ecosystem-research.md](research/oss-ecosystem-research.md) namun **sengaja digeser ke v0.9** agar v0.8 tetap tajam, cepat dirilis, dan bebas *scope creep*:
- **`OSS-03`, `OSS-04`, `OSS-05` — Curated Hard-Farm & Merge Material Calculator + Offline Wiki ETL (`scripts/`):** Butuh pipeline kurasi data terpisah & normalisasi nama Wiki yang lebih layak menjadi fokus rilis v0.9.
- **`OSS-19`, `OSS-20` — In-App Quest/Shop Advisory Directory & Alchemy/Spellcraft Packet Presets:** Lebih matang dibangun setelah `OSS-21` (Live Protocol Recorder di v0.8 Phase 1) mengumpulkan cukup banyak data `verified: true` nyata.
- **`OSS-16`, `OSS-08` — In-App GitHub Update Notifier & Optional Remote Catalog:** Perlu audit read-only terlebih dahulu terhadap built-in updater yang sudah ada di upstream `bot/` agar tidak terjadi konflik mekanisme update ganda.

---

## Explicit Non-Goals (Guardrails Permanen)

1. **Zero Exploit / Ban-Risk Features:** Tidak ada *Shop Hack*, *Map/Membership Bypass*, *XP/Rep Packet Spammer Exploit*, *Moderator Hack*, atau *Disconnect Bypass*.
2. **Zero Credential Vault (`AccountVault`):** Mempertahankan prinsip *zero credential storage* ([ADR-0003](adr/0003-public-safe-account-isolation.md)).
3. **Zero Raw 48 MB Wiki Dumps & Zero Closed-Source Scraping:** Data tetap ramping, legal, *offline-first*, dan *clean-room*.
4. **Zero Npcap/Scapy & Zero ActiveX `Flash.ocx`:** Tetap 100% native Rust + embedded Ruffle + `egui`.
5. **Zero Upstream Modifications:** `ruffle/`, `host/`, `bot/`, dan `frontend/` tetap **0 perubahan**.
