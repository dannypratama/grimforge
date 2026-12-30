# GrimForge v0.7 — Intelligent AQW Companion Blueprint

**Visi:** Mengubah GrimForge dari sekadar client + sidebar audit menjadi **Intelligent AQW Companion** yang deterministik (tanpa API key AI), benar-benar memahami kondisi akun, dan setiap rekomendasinya langsung _actionable_.

**Cara Eksekusi (Antigravity):**
Ikuti aturan di `AGENTS.md`. Sebelum memulai setiap Phase, jalankan skill **`grill-me` (Matt Pocock)** untuk mengunci detail UX & edge case bersama user, lalu eksekusi sampai seluruh Verification Gate hijau dan centang progresnya di bawah ini.

---

## Phase 1 — Stability & Bank Sync Polish (Quick Wins)

**Target:** Menutup gangguan UX harian yang paling terasa sebelum ekspansi fitur pintar.

- [x] **Auto-Close Bank after Sync (Poin #7):**
  - Cek read-only `host/` / `bot/`: `openBank` memanggil `world.toggleBank()`, sedangkan silent load menggunakan `%xt%zm%loadBank%<roomId>%All%`.
  - Terapkan strategi **Silent-first + Fallback toggle**: kirim `%xt%zm%loadBank%<roomId>%All%` via `FlashTransport::send_to_server` terlebih dulu (UI Bank tidak pernah muncul); hanya fallback ke `openBank` + auto-close bila silent load gagal atau `world.bankinfo.items` bukan JSON array.
  - Perbaiki bug `is_empty_json("[]")` / `parse_array_of_objects("[]")` agar akun dengan 0 item di bank (`"[]"`) tidak memicu buka bank berulang kali atau dianggap `missing_sources`.
  - Simpan flag `bank_loaded_this_session` per tab di `BridgeInner` (reset saat logout/ganti akun via `cancel_and_reset_session`) dan jangan pernah menutup Bank yang sudah terbuka manual oleh user.
  - Tambahkan `LoadoutPolicy::auto_close_bank_after_sync` (default: **ON**, backward-compatible via `#[serde(default = "default_true")]`) di **Loadout** dan **Options → Quick**.
- [x] **Pastikan Fondasi Persistence & Concurrency Bersih:**
  - `LoadAccountState` kini langsung merestore analisis dari `last_snapshot.json.gz` (banner _"Loaded cached snapshot — click Sync for live data"_) agar panel `Audit` & `Loadout` langsung terisi setelah restart sambil mempertahankan diff pada `Sync` berikutnya.
  - Urutan `run_sync_worker` menggabungkan `preferences.json` sebelum bank sync sehingga setting persisten langsung berlaku pada auto-sync login pertama.
  - Diverifikasi dengan 5 unit test baru di `grimforge_ui::bridge::tests` (total 142/142 workspace test hijau, `fmt` & `clippy` 0 warning).

**Acceptance Criteria:**

- Klik `Sync` saat bank belum terbuka → data bank terbaca lalu jendela bank otomatis tertutup kembali.
- Restart aplikasi → preferensi akun & snapshot terakhir tetap terbaca.

---

## Phase 2 — Curated AQW Knowledge Core (`data/*.json`)

**Target:** Memperluas "otak" pengetahuan AQW di `data/*.json` secara terkurasi (fokus pada progresi bernilai tinggi, **bukan** dump ribuan item kosmetik agar binary `.exe` tetap ramping dan compile Rust tetap cepat).

### Sumber Pengetahuan AQW & Aturan Verifikasi

Setiap file di `data/*.json` wajib memiliki metadata `provenance` (`source`, `verified`, `verifiedAt`, `notes`).

| Sumber Potensial                | Kegunaan Utama di GrimForge                                                  | Batas Penggunaan                                                                  |
| :------------------------------ | :--------------------------------------------------------------------------- | :-------------------------------------------------------------------------------- |
| **AQWorlds Wiki**               | Syarat quest, lokasi map/NPC, daftar drop, detail item & faction.            | Advisory & referensi progresi.                                                    |
| **AQW Hub**                     | Tier list class, rotasi skill, panduan Forge, strategi Ultra Boss & farming. | Resep enhancement & rotasi per mode (`farm`/`solo`/`ultra`).                      |
| **Companion Atlas**             | Referensi silang relasi item, monster, quest, map, dan shop.                 | Validasi struktur misi & prerequisite.                                            |
| **AQWikiTools**                 | Database JSON terstruktur untuk kurasi massal data progresi.                 | Bahan kurasi selektif (JANGAN dump mentah ke binary).                             |
| **AQW Design Notes**            | Update resmi buff/nerf class, rilisan Forge baru, dan event musiman.         | Pembaruan berkala katalog meta.                                                   |
| **AQW Lorepedia**               | Mekanisme resmi game (stacking boost, scaling stat, combat rules).           | Validasi rumus solver & enhancement advisor.                                      |
| **Live Flash Dump (Akun Asli)** | Angka protokol server: `ShopID`, `ProcID`, `EnhPatternID`, `ItemID`.         | **Satu-satunya sumber sah untuk `verified: true` pada Auto-Enhance / Auto-Shop.** |

### Cakupan Kurasi Data

- [x] **`data/classes.json`:** Diperluas dari 16 ke **54 class terkurasi** (`early`, `mid`, `core_support`, `endgame`, `chrono`), lengkap dengan rotasi skill & `modeRecipes` per mode (`farm`, `solo`, `ultra`).
- [x] **`data/enhancements.json` & `data/shops.json`:** Melengkapi seluruh **18 Forge Enhancements** (Weapon: _Lacerate, Smite, Praxis, Valiance, Elysium, Dauntless, Ravenous, Arcana's Concerto_; Helm: _Vim, Examen, Anima, Pneuma, Hearty_; Cape: _Penitence, Lament, Vainglory, Avarice, Absolution_), 12 recipe siap mode tempur, dan shop Forge advisory (`#2142–#2144`) dengan `verified: false` + unit test guardrail protokol.
- [x] **`data/boost-ladder.json` _(Baru)_:** Tangga progresi **DmgAll** (`+15%` → `+25%` → `+30%` → `+35%` → `+51%`) dan **Racial** (_Polly Roger, Chaorrupter, BLoD, DragonBlade, SDKA, RGoW_) beserta jalur farm tercepat & link `missionId`.
- [x] **`data/factions.json` _(Baru)_:** 13 reputasi inti (_Blacksmithing, Arcangrove, Mythsong, Brightoak, Good, Evil, DoomWood, Chaos, Ravenloss, Alchemy, Spellcrafting, Embersea, Sandsea_) → unlock Rank 10 & map/quest farm terbaik.
- [x] **`data/dailies-weeklies.json` _(Baru)_:** 14 checklist harian/mingguan (_Lord of Order_, _TimeInn Exalted Apotheosis_, _Friendship NPCs_, _Void Aura daily_, _Originul_, _ShadowScythe General_, _Pyromancer_, _Ultra Bosses_) dengan `completedIfAnyItem`.
- [x] **`data/ultras.json` _(Baru)_:** 8 komposisi 4-class Ultra Boss (_Tyndarius, Champion Drakath, Ultra Dage, Ultra Nulgath, Ultra Drago, Ultra Darkon, Ultra Speaker, TimeInn Trio_) dengan role taunt/support & syarat enhancement tervalidasi silang.
- [x] **`data/missions/*.json`:** Diperluas dari 3 ke **20 misi prioritas** lintas fase level (early/mid/endgame XP, CP, Gold, 9 Rep inti, BBoA, Blade of Awe, BLoD Spirit Orbs, ArchPaladin, StoneCrusher, TimeInn, Void Aura Daily) lengkap dengan `minLevel`, `targetItems`, & `targetFaction` untuk Phase 4.

**Acceptance Criteria:**

- `parse_game_catalog` memvalidasi seluruh referential integrity file baru.
- Tidak ada angka protokol (`ShopID`/`ProcID`/`EnhPatternID`) yang ditandai `verified: true` tanpa bukti live-dump.

---

## Phase 3 — Account Intelligence (Prepare & Equip + Dynamic Tips)

**Target:** Menghapus kesan "template" pada Enhancement, Loadout, dan Account-Aware Tips.

- [x] **Hapus _Blocked Gear_, Ganti jadi _Prepare & Equip Pipeline_ (Poin #4):**
  - Loadout Solver selalu memilih boost gear terbaik (termasuk senjata +51% / +75% ras yang masih Lv 1 di Bank) dan menandai status per slot via `GearReadiness`: `Ready`, `NeedsAutoEnhance (est. Gold)`, atau `ManualEnhanceRequired`.
  - Klik **Equip Loadout** menjalankan pipeline otomatis: `Unbank` → `Auto-Enhance (jika shop verified & Gold cukup & non-combat)` → `Equip`.
  - Item yang tidak bisa di-auto-enhance ditahan parsial (slot lain yang `Ready` tetap di-equip), lengkap dengan tombol aksi 1-klik **`[Equip without Enhance]`** dan **`[Open Shop]`** / **`[/join forge]`**.
- [x] **Context-Aware Enhancement Intelligence (Poin #5):**
  - Selector mode tempur (**Farm** | **Solo** | **Ultra**) tersimpan persisten di `AccountPreferences::combat_mode` dan langsung mengganti recipe dari `data/classes.json`.
  - Level-aware scaling (`< Lv 50` memakai legacy Lucky shop `#147` yang `verified: true` dan menandai shop non-verified sebagai manual).
  - **Forge Protection Guard:** Baik `grimforge_core` maupun `bridge.rs` melindungi gear yang sudah ber-proc Forge agar tidak pernah ditimpa kembali ke Standard/Awe.
  - Tombol 1-klik **`Enhance`** langsung pada daftar _Outdated Owned Classes_ & _Boost Gear to Enhance_ di Bank (`Unbank -> Auto-Enhance -> Re-Sync`).
- [x] **Dynamic Account-Aware Tips (Poin #3):**
  - `audit_account` menghasilkan `dynamic_tips` dari kondisi nyata akun (saldo **ACs & Gold**, status **Member**, **Rank Faction**, **Boost Ladder** tertinggi, role class yang bolong, Book of Lore unclaimed, dan boost gear nganggur di Bank) dengan angka & nama item asli akun serta deduplikasi terhadap `secrets.json`.
  - Setiap tip membawa `TipAction` terstruktur (`OpenShop`, `JoinMap`, `OpenMissionBuilder`, `RunAutoEnhance`, `OpenBookOfLore`) yang langsung dieksekusi 1-klik dari panel `Audit -> Gaps`.

**Acceptance Criteria:**

- Tidak ada lagi daftar "Blocked from Auto-Equip" yang membuang senjata boost terbaik; unit test memverifikasi pipeline unbank → enhance → equip dan Forge Protection Guard.

---

## Phase 4 — Automation 2.0 (Adaptive `.gbot` Generator & Builder)

**Target:** Hasil `.gbot` benar-benar menyesuaikan kondisi, kekuatan, dan progres akun.

- [x] **Resume-From-Progress Compiler (Poin #1):**
  - Sebelum compile misi, cek `snapshot.items` & `snapshot.factions` lalu **lewati otomatis** step `KillFor` yang item-nya sudah dimiliki (`summary.skipped_steps`).
  - Tampilkan badge kesiapan misi di Builder via `evaluate_mission_readiness`: **`Ready`**, **`Need Lv X`**, atau **`Owned / Done`**.
- [x] **Account-Adaptive Combat & Boosts (Poin #1 & #8):**
  - Sesuaikan `CmdRest`, `RestHp`/`RestMp`, `SafeHealth`, dan mode rotasi berdasarkan tier akun (`EarlyMidSustain` vs `EndgameFast`).
  - Scan item `ServerUse` (XP/CP/Rep/Gold Boost) di Inventory & Bank (`find_matching_server_boosts`) + opsi centang _"Auto-Attach ServerUse Boosts"_ (default ON) untuk mengisi array `Boosts` & `CmdBankTransfer` preflight di `.gbot`.
- [x] **Builder Overrides & Smart Community `.gbot` Sanitizer (Poin #8):**
  - Tambahkan dropdown override **Class**, **Gear Preset (semua 9 preset)**, dan **Combat Mode** di UI Builder, plus ringkasan validasi & adaptasi sebelum Load/Save.
  - Saat mem-patch `.gbot` komunitas di panel Party (kini juga mendukung semua 9 preset & Auto-Attach Boosts), deteksi `CmdEquip` class yang tidak dimiliki akun di tengah skrip dan ganti otomatis ke class terbaik milik akun (`summary.sanitized_replacements`).
- [x] **Optional AI Strategy Bridge (Zero-API-Key Export Context → Validated Import):**
  - **`export_ai_context_prompt` (`Copy AI Context Prompt`):** Menyalin ringkasan telemetri akun aman privasi + kontrak skema JSON ketat untuk ChatGPT / Gemini / Claude tanpa API key.
  - **`parse_and_compile_ai_plan` (`Validate & Compile AI Plan`):** Ekstrak otomatis JSON (termasuk markdown fence), validasi ketat lewat `grimforge_core`, tangkap halusinasi class tak dimiliki dengan peringatan + fallback aman, lalu langsung compile ke preview Builder siap 1-klik **Load into Bot**.

**Acceptance Criteria:**

- Unit test memverifikasi skip tahap yang sudah dimiliki, auto-attach `ServerUse` boost, dan sanitizer mengganti `CmdEquip` class tak dimiliki di tengah skrip `.gbot`.

---

## Phase 5 — Companion UX (Book of Lore Action Center & Tools/Options Redesign)

**Target:** Menjadikan seluruh panel terasa seperti satu kesatuan produk yang enak dipakai harian.

- [x] **Book of Lore Action Center (Poin #2):**
  - Petakan milestone Years Played (`data/milestones.json`, `YearsPlayedMilestone`) ke `map` terkait (`nostalgiaquest` 8y, `highseas` 10y) dan `shopId`/`shopVerified` (`false` untuk ID belum terverifikasi protokol).
  - Tambahkan tombol aksi langsung di tiap kartu milestone **Unclaimed**: **[Open Shop]** (jika `shopVerified`), **[/join \<map\>]** (jika map tersedia), **[Open Book of Lore]**, dan **[Sync & Equip Reward]** setelah diklaim.
- [x] **Redesign Panel `Tools` & `Options` (Poin #6):**
  - Kelompokkan 9 sub-tab `Tools` menjadi 3 grup visual (_Navigasi_, _Otomasi & Kontrol_, _Akun & Utilitas_) dan tambahkan **GrimForge Quick Jumps** (`/join forge`, `/join museum`, `/join timeinn`, `/join icestormarena`, `/join battleon`, `/join shadowbattleon`).
  - Hapus duplikasi blok Log kecil dari `Options -> Quick`, pusatkan di `Tools -> Logs` dengan filter teks & tombol _Copy Logs_.
  - Bagi `Options` menjadi 4 sub-tab jelas: **`Gameplay`** (dengan 1-Click Presets: _Potato/Multi-Tab_, _Ultra Boss_, _Normal_), **`GrimForge`** (Auto-Close Bank, CharPage Sync + Refresh, 18-Forge Unlocked checklist, Preferred Server, Pinned Items, Auto-Enhance Gold Guard + `max_auto_enhance_gold_spend`), **`Guide`** (GrimForge Codex), dan **`Advanced`** (native `game_options`).
- [x] **In-App Interactive Guide ("GrimForge Codex"):**
  - **First-Run Quickstart Checklist:** Kartu 3 langkah kontekstual di panel `Audit` (`quickstart_dismissed` tersimpan di `storage.rs`) yang otomatis mencentang saat Sync & aksi pertama.
  - **Contextual `?` Help Tooltips (`theme::help_tooltip`):** Penjelasan singkat di sebelah Auto-Bank, Auto-Close Bank, Prepare & Equip, Forge Unlocks, AI Strategy Bridge, dan Maid Party Synergy.
  - **Searchable In-App Codex (`panels/codex.rs`, `Options -> Guide` + shortcut `? Guide` di bawah Left Rail):** 5 bab bilingual (`en-US`/`id-ID`, tanpa crate Markdown baru, Zero Modals) dengan tombol aksi langsung (`JoinMap`, `SwitchPanel`, `OpenMission`).

**Acceptance Criteria:**

- Seluruh kontrol `AccountPreferences` dapat diubah dari UI, tersimpan otomatis ke disk, dan langsung memperbarui kalkulasi tanpa restart.
