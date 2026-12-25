# GrimForge v0.9 — Account-Aware Bot Pack & Engine Reliability

**Status:** `COMPLETED — v0.9 Final (manual smoke test & release exe build ready)`  
**Tanggal:** 2026-12-18  
**Cakupan:** Menutup celah keandalan `.gbot` (validator, normalizer, gerbang load, options guard, auto-relogin disconnect-only) dan menaikkan paket bot komunitas menjadi **Account-Aware Bot Pack** yang terhubung ke Audit, Dependency Tree, Story Resume, dan Auto Re-Audit.

> **Sinkronisasi roadmap v0.8 → v0.9:** backlog `OSS-03`/`OSS-04`/`OSS-05`, `OSS-08`, `OSS-16`, `OSS-19`, dan `OSS-20` yang sebelumnya ditandai “Digeser ke v0.9” di V08 dipindahkan ke **v0.10**; slot v0.9 kini khusus **Account-Aware Bot Pack & Engine Reliability**. Ringkasan backlog v0.10 ada di [§7](#7-backlog-v010--siap-digeser-ke-v010).

> **Korpus komunitas terbaru (di luar repo):** `skua_to_gbot.py` v7.5 sudah diregenerasi di folder kerja user — 100% English, header `name`/`description`/`tags` + `completion_quest_ids` terekstrak, sel palsu `"Blank"` diganti `Enter`/`Spawn`, turn-in terverifikasi + fallback `whitemap` + anti-skip `CmdStop`, resume pasif `CHK_ACTIVE_Q*` tanpa `PROBE_` spekulatif + anti-cascade-skip `CmdStop` bila accept quest gagal 2×, `AutoRelogin=False` di file, serta `SkipCutscenes=False` khusus Story dan `True` untuk non-Story. **`skua_to_gbot.py` tidak disalin ke repo ini.**

---

## 1. Baseline & Masalah yang Diselesaikan

Audit korpus awal (977 `.gbot` dari 1.798 source `.cs`; 231 FULL / 746 PARTIAL / 821 SKIPPED) dan pembandingan engine upstream + 70 bot bawaan (`bots/`) menemukan tiga kelas masalah:

1. **Bot “valid” tapi diam-diam no-op.** Parser upstream mengubah command tak dikenal menjadi `BotCommand::Unknown` lalu hanya `push_debug("Skipping unsupported command")` (`bot/src/commands/misc.rs:294-298`). `validate_gbot` lama hanya mengecek keberadaan string `$type` (`grimforge_core/src/gbot.rs:226`).
2. **Semantik `CmdKillFor` tidak dijalankan engine.** Parser hanya membaca `Monster`, `ItemName`, `Quantity`, `ItemType`, `Hunt` (`bot/src/engine/gbot.rs:1231-1237`); `QuestId`, `AfterKills`, dan `DelayAfterKill` diabaikan. Bila `ItemName` kosong, `has_all_items()` langsung `true` (`bot/src/commands/combat.rs:301-309`) sehingga loop kill tidak pernah berjalan.
3. **Load `.gbot` membawa noise & state berisiko.** Opsi bot bawaan file dapat menimpa setting user, `CmdStopBot` yang dikeluarkan compiler daily justru tidak dikenali parser (hanya `CmdStop` di `bot/src/engine/gbot.rs:1458`), `ExitCombatBeforeQuest` upstream perlu diaudit terhadap lompatan cell palsu `"Blank"`, dan auto-relogin tidak boleh terpicu hanya karena membuka bot saat akun sudah `InGame`.

**Baseline teknis upstream (referensi read-only, TIDAK diubah):**
- `CmdKillFor` tidak membaca `QuestId`/`AfterKills`/`DelayAfterKill` (`bot/src/engine/gbot.rs:1231-1237`).
- `CmdKill`/`CmdKillFor` dengan `Hunt:true` memanggil `hunt_monster_cell_if_needed(..., "Spawn")` (`bot/src/commands/combat.rs:118, 133`); sel tempur bot asli memakai `Pad: "Left"`.
- `findHuntCell` memakai exact match nama monster (`host/as3/grimoire/game/World.as:272-319`), sedangkan `GetMonsterByName` substring.
- `CmdShortHunt` dan `CmdQuestHunt` sudah didukung engine (`bot/src/commands/combat.rs:145-248`) dan belum dieksploitasi converter.
- `AutoRelogin` sequence upstream ada di `bot/src/engine/runner.rs:636+`; load bot saat ini dapat menerapkan opsi file (`bot/src/lib.rs:414+`).

**Kontrak guardrail (wajib):**
- `ruffle/`, `host/`, `bot/`, `frontend/`, `android/`, `headless/` = **0 perubahan** (read-only; audit/verifikasi saja).
- Perubahan hanya di `grimforge_core/`, `grimforge_ui/`, `egui_ui/` (seam tipis via callback), `app/` (seam tipis), `data/`, `docs/grimforge/`, `scripts/` bila diperlukan.
- `grimforge_core` tetap 100% pure Rust tanpa UI/I/O/network.
- Tanpa dependency baru yang tidak perlu; patuhi lint workspace (`fmt`, `clippy --no-deps --all-targets -- -D warnings`).
- `skua_to_gbot.py` dan file pack komunitas **tidak di-commit** ke Git/binary ([ADR-0004](adr/0004-data-driven-clean-room-catalog.md)).

---

## 2. Arsitektur Solusi

```
.gbot (folder pack / Quick-Load / file picker / recovery / generated)
                          │
                          ▼
             prepare_gbot_for_engine(raw)        [grimforge_core]
        parse JSON → validate_gbot → normalize_gbot_for_engine
                    → validate ulang → serialize
                          │
        ┌─────────────────┴──────────────────┐
        ▼                                    ▼
  Bot Options Guard                 Smart Story Resume / Hydrator
  (grimforge_core + UI state)      (live FlashBridge + bot-links)
        │                                    │
        └─────────────────┬──────────────────┘
                          ▼
             bot.load_gbot_str (upstream, read-only)
                          │
             Auto-Relogin guard (disconnect-only)
             Artix → Alteon → Yorumi → Any Available Server
```

Prinsip:
- **Satu gerbang load** di memori untuk semua jalur UI; file asli di disk **byte-identik** (load hanya `fs::read_to_string`, tidak ada write/rewrite).
- **Tidak ada silent-skip**: command tak dikenal = warning eksplisit (error hanya field wajib/`goto` invalid); normalizer memetakan pola proven no-op ke command yang didukung engine.
- **Account-aware:** bot pack menjadi data + resolver; injeksi class/skill/boost dilakukan di memori saat load, bukan menimpa file bot.

---

## 3. Phase 1 — Engine Safety, Context-Aware Bot Options Guard & Disconnect-Only Tiered Relogin

**Target:** memastikan `.gbot` apa pun yang dimuat lewat UI berjalan aman, tidak menimpa setting user, dan auto-relogin hanya terjadi saat disconnect asli.

### 3.0 Keputusan Final Grill-me (Q1–Q13) — LOCKED 2026-12-18

| # | Keputusan |
| :---: | :--- |
| **Q1** | **Guard set (B):** `ProvokeMonsters`, `LagKiller`, `HidePlayers`, `DisableAnimations`, `WalkSpeedEnabled`/`WalkSpeed` **tidak boleh ditimpa** `.gbot`; nilai efektif = preferensi user saat ini (default semua OFF, `WalkSpeed` default `8`). `SkipCutscenes` **context-aware**: bot Story → `false`, bot non-Story → `true`. `.gbot` juga tidak boleh menimpa **Auto Relogin** dan **Server** user. |
| **Q2** | **Klasifikasi Story (A):** prioritas metadata pack → header/tags/`completion_quest_ids` → pola `CHK_ACTIVE_Q*` → fallback konservatif **Story**. Bot generated/compiled GrimForge selalu **non-Story**. |
| **Q3** | **Context-aware menang (A):** saat load, nilai context-aware diterapkan dan toggle UI disinkronkan ke nilai efektif; setelah load, edit manual user menang sampai load berikutnya. |
| **Q4** | **Cakupan guard (A):** hanya field Q1 + `AutoRelogin`/`AutoReloginAny`/`Server`; field lain (`InfiniteRange`, `EnemyMagnet`, `AntiCounter`, `FollowCheck`/`FollowName`, `FPS`, dsb.) mengikuti file. |
| **Q5** | **Sub-bot (A):** `CmdLoadBot` tidak dinormalisasi; dicegat di **runtime decorator `FlashHost`** + warning validator `nested_bot_unguarded`. |
| **Q6** | **Relogin (A):** tiered relogin + guard runtime lewat **decorator `FlashHost`** di `grimforge_ui` (logic murni di `grimforge_core`), dipasang di seam `app/src/player.rs`. Mencegat `relogin`, `connectServer`, `isLoggedIn`, `isMapLoading`, dan option setter (`setLagKiller`, `aggroMonsters`, `setHidePlayers`, `setDisableAnimations`, `setWalkSpeedOpt`, `setSkipCutscenes`). **Tambahan wajib:** saat bot di-Stop, decorator/lifecycle memanggil `aggroMonsters(false)` bersih agar monster tidak terus menyerang walau `ProvokeMonsters` OFF. |
| **Q7** | **Urutan tier (A):** mulai dari **server pilihan user saat ini**, lalu sisa urutan kanonik `Artix → Alteon → Yorumi → Any` (tanpa duplikat). Server kosong → mulai `Artix`. |
| **Q8** | **Timeout tier (A):** tier dianggap gagal bila `isLoggedIn` belum `true` dalam **10 detik** → lanjut tier berikutnya; semua tier gagal → retry siklus runner; log `[AutoRelogin] <server> gagal → <next>`. |
| **Q9** | **Any Available Server (A):** fallback “Any Available Server” **selalu aktif** saat relogin tiered (iterasi daftar server kanonik AQW), tidak bergantung toggle AFK. Istilah UI/dokumen: **“Any Available Server”**. |
| **Q10** | **Trigger (A):** tiered relogin hanya dipicu **disconnect/kicked saat bot running** atau **siklus AFK logout** bila “Relogin on AFK” ON. **Tidak** saat load/start/ubah opsi/saat `InGame`. Logout manual = stop bot (tidak relogin). |
| **Q11** | **Auto-fix (A):** di memori + warning untuk `CmdStopBot→CmdStop`, `CmdKillFor` kosong+`QuestId` → loop ekspansi, `CmdProvoke(Set:true) → Set:false`, cell `"Blank"` → `Enter`/`Spawn`. Command tak dikenal, `PROBE_*`, `AfterKills>1`, dan field yang diabaikan upstream tetap **dimuat dengan warning**. Error/blokir hanya: field wajib invalid/kosong, `CmdGotoLabel` tanpa target, `Label` duplikat. |
| **Q12** | **`ExitCombatBeforeQuest` (A):** audit read-only didokumentasikan; bila terkonfirmasi risiko, normalizer memaksa `ExitCombatBeforeQuest:false` di memori + warning. |
| **Q13** | **Self-audit 26 misi (A):** integration test di `grimforge_core/tests/`; diagnostik ditampilkan via Toast + log Bot + status Bot Manager. |

### 3.1 Pipeline load & normalizer
- [x] **Validator 2.0** (`grimforge_core/src/gbot.rs`):
  - Command/statement registry mirror parser upstream (`bot/src/engine/gbot.rs`); command tak dikenal → warning `unsupported_command` (bukan silent-skip).
  - `CmdGotoLabel` tanpa target / duplikat `CmdLabel` / field wajib kosong (`CmdJoin.Map`, `CmdKill.Monster`, `QuestID > 0`, `Value1` numerik statement) → error (blokir load).
  - Deteksi field yang diabaikan upstream: `CmdKillFor` tanpa `ItemName` + `QuestId` (no-op), `QuestId`/`AfterKills`/`DelayAfterKill` walau `ItemName` ada, serta `CmdStopBot`.
  - Policy warning (tetap dimuat, Q11): `CmdProvoke(Set:true)`, `PROBE_*` spekulatif, cell `"Blank"` palsu, `AfterKills > 1`, `CmdLoadBot` (`nested_bot_unguarded`).
- [x] **`normalize_gbot_for_engine`** (auto-fix di memori + warning, Q11):
  - `CmdStopBot` → `CmdStop`.
  - `CmdKillFor` dengan `ItemName` kosong + `QuestId > 0` → loop ekuivalen: `Label <uniq>_LOOP` → `CmdQuestCompleted {QuestId}` → `CmdGotoLabel <uniq>_END` → `CmdKill {Monster, Hunt}` → `CmdDelay {DelayAfterKill.unwrap_or(500)}` → `CmdGotoLabel <uniq>_LOOP` → `Label <uniq>_END`.
  - `AfterKills > 1` tidak diemulasi diam-diam → warning; loop berhenti berdasarkan quest selesai.
  - `CmdKillFor` tanpa `ItemName` dan tanpa `QuestId` → warning no-op (tidak diubah).
  - `CmdProvoke(Set:true)` → `Set:false` (hormati guard Q1) + warning.
  - Cell `"Blank"` pada `CmdMoveToCell`, `CmdJoin`, dan `CmdCompleteQuest` → `Enter`/`Spawn` sesuai command + warning; `CmdCompleteQuest` dengan `InBlank: true` → `InBlank: false`.
  - Options Guard (Q1/Q4) menulis ulang field opsi di memori; `ExitCombatBeforeQuest` **dipertahankan** karena audit Q12 membuktikan aman (memakai cell aktif, tidak pernah `"Blank"`).
  - Idempoten, label unik, lolos `validate_gbot` pasca-normalisasi.
- [x] **Fix compiler internal:** `compile_daily_bundle` mengeluarkan `CmdStop` (didukung engine), bukan `CmdStopBot`; `compile_mission_spec` memperbaiki `CmdGotoLabel` dari `"Name"` ke `"Label"` dan menyertakan marker preflight awal; update test `grimforge_core/tests/gbot_test.rs` dan teks UI `grimforge_ui/src/panels/audit.rs:455`.
- [x] **Gerbang tunggal `prepare_gbot_for_engine(raw: &str) -> Result<PreparedGbot, CoreError>`** (`parse → validate → normalize → apply_options_guard → validate ulang → serialize`; tanpa menulis file) dipakai semua jalur load UI:
  - Quick-Load (`grimforge_ui/src/panels/bot_panel.rs`).
  - Crash Recovery `Reload for Review` (`bot_panel.rs`, termasuk fallback snapshot `meta.fallback_gbot_json`).
  - File picker & daftar bot (`egui_ui/src/bot_managers/bots.rs`).
  - Android SAF / async picked file (`egui_ui/src/bot_managers/mod.rs` via `egui_ui/src/lib.rs`).
  - Generated/compiled loads (`grimforge_ui/src/panels/audit.rs`, `party.rs`; `patch_gbot` memanggil normalizer yang sama).
  - **Jaminan:** hanya `fs::read_to_string`; tidak ada `fs::write`/`save_gbot_file`/rewrite path saat load. Satu-satunya jalur tulis tetap tombol `Save .gbot...` eksplisit.
  - **Diagnostik UI:** Toast/log ringkas jumlah command dinormalisasi + warning; bot tetap dimuat dengan warning untuk command tak dikenal (default), ditolak hanya bila `goto`/field wajib invalid.
- [x] **4 Rem Teknis Phase 1 (wajib selesai sebelum Phase 2):**
  1. **Seam `egui_ui` tipis via callback:** jalur load di `egui_ui` didelegasikan lewat callback `GbotPrepareFn` ke `grimforge_ui::gbot_gate::prepare_gbot_for_bot` (wired di `app/src/gui.rs`) tanpa duplikasi logic dan tanpa mengubah upstream `bot/`.
  2. **Verifikasi read-only `CmdQuestCompleted`/`CmdQuestHunt`** di upstream `bot/` (terdokumentasi di `docs/grimforge/research/grimlite-ri-api.md` §5: `CmdQuestCompleted` memakai `canCompleteQuest`).
  3. **Guard `StatementCommand`:** wrapper `CmdGotoLabel <uniq>_START` / `CmdGotoLabel <uniq>_END` untuk ekspansi `CmdKillFor` tepat setelah statement kondisional + warning untuk statement trailing/sebelum `CmdLabel`.
  4. **Self-audit 26 misi bawaan** (`data/missions/*.json`): lulus di `grimforge_core/tests/v09_phase1_test.rs` (0 error, 0 `unsupported_command`, 0 cell `"Blank"`, 0 no-op warning).
- [x] **Audit read-only `ExitCombatBeforeQuest` di upstream `bot/`:** aman — `exit_combat_in_place` memakai cell aktif (fallback `"Enter"`), tidak pernah `"Blank"`; terdokumentasi di `docs/grimforge/research/grimlite-ri-api.md` §5.

### 3.2 Context-Aware Bot Options Guard
- [x] Saat load `.gbot`, kunci opsi berikut ke preferensi user dan **jangan biarkan file bot menimpanya** (keputusan Q1/Q4):
  - `ProvokeMonsters` = OFF (default user; jangan aktif karena file).
  - `LagKiller` = OFF.
  - `HidePlayers` = OFF.
  - `DisableAnimations` = OFF.
  - `WalkSpeedEnabled` = OFF (`WalkSpeed` tetap 8 atau preferensi user, tidak ditimpa file).
  - `SkipCutscenes` = **OFF khusus bot Story**; **ON untuk bot non-Story** (klasifikasi Q2: metadata pack → tags/`completion_quest_ids` → pola `CHK_ACTIVE_Q*` → fallback Story; generated/compiled = non-Story).
- [x] `.gbot` **tidak boleh** menimpa setting **Auto Relogin**, **AutoReloginAny**, maupun **Server** milik user; guard diterapkan di memori sebelum `load_gbot_str` / options apply.
- [x] Field lain (`InfiniteRange`, `EnemyMagnet`, `AntiCounter`, `FollowCheck`/`FollowName`, `FPS`, dsb.) tetap mengikuti file (Q4).
- [x] Setelah load, edit manual user menang sampai load berikutnya (Q3): nilai efektif context-aware diterapkan + toggle UI disinkronkan sekali di load (`options.rs` menyinkronkan edit manual ke `guarded_host`).
- [x] Test: file bot dengan opsi agresif (`ProvokeMonsters:true`, `LagKiller:true`, `HidePlayers:true`, `DisableAnimations:true`, `WalkSpeedEnabled:true`, `SkipCutscenes` salah, `AutoRelogin:true`, `Server` berbeda) dimuat → opsi efektif tetap sesuai preferensi user; file asli tetap identik.

### 3.3 Disconnect-Only Tiered Server Auto-Relogin (`Artix → Alteon → Yorumi → Any Available Server`)
- [x] **Load/start `.gbot` tidak boleh memicu relogin atau pindah server ketika akun sudah `InGame`.**
- [x] Auto-relogin hanya dipicu **disconnect/kicked saat bot running** atau **siklus AFK logout bila “Relogin on AFK” ON**; tidak berjalan saat load file, start bot, perubahan opsi, atau saat masih `InGame`. Logout manual = stop bot (tanpa relogin).
- [x] Saat relogin, coba server berurutan mulai dari **server pilihan user saat ini**, lalu sisa tier kanonik tanpa duplikat (`grimforge_core::relogin`):
  1. server pilihan user (mis. `Artix`);
  2. sisanya: **Artix → Alteon → Yorumi**;
  3. semua gagal → **Any Available Server** (iterasi daftar server kanonik AQW; selalu aktif, tidak bergantung toggle AFK) agar **0% stuck di menu login**.
- [x] Tier dianggap gagal bila `isLoggedIn` belum `true` dalam **10 detik** → lanjut tier berikutnya; semua tier gagal → retry siklus runner. Log: `[AutoRelogin] <server> gagal → <next>`.
- [x] Guard runtime berupa decorator `GuardedFlashHost` di `grimforge_ui/src/guarded_host.rs` (logic murni di `grimforge_core/src/relogin.rs`), dipasang di seam `app/src/player.rs`; mencegat `relogin`/`connectServer`/`isLoggedIn`/`isMapLoading` + option setter (`setLagKiller`, `aggroMonsters`, `setHidePlayers`, `setDisableAnimations`, `setWalkSpeedOpt`, `setSkipCutscenes`) sehingga `.gbot`/`CmdLoadBot` tidak bisa menimpa opsi user.
- [x] **Saat Stop:** decorator memanggil `aggroMonsters(false)` bersih agar monster berhenti menyerang.
- [x] Test: state `InGame` + load `.gbot` → tidak ada pemanggilan relogin; simulasi disconnect → urutan percobaan server tercatat sesuai tier (mulai server user) dan berakhir di Any Available Server bila semua penuh; Stop → `aggroMonsters(false)` terpanggil.

**Acceptance Phase 1:** seluruh jalur load UI memakai `prepare_gbot_for_engine`; `grep` tidak menemukan `bot.load_gbot_file`/`load_gbot_str` langsung dari UI di luar gerbang; file asli byte-identik setelah load; Opsi Guard mengunci semua field di atas; auto-relogin tidak terpicu saat InGame dan tiered fallback terbukti lewat test; 26 misi bawaan lolos self-audit.

---

## 4. Phase 2 — Unified Community Bot Pack, Smart Library & Live Account Hydrator

**Target:** satu pengalaman pustaka bot komunitas yang searchable, account-aware, dan bebas file pack di repo/binary.

> **Keputusan Final Grill-me Phase 2 (Q1–Q7 = A, locked 2026-12-22):**
> 1. Auto-discover `bots/community-pack/` + `bots/` lokal + app-adjacent `bots/` + saved bots + 1 custom folder path (`AccountPreferences.bot_pack_path`) di `Options -> GrimForge`, kedalaman scan maks **4**.
> 2. Scan & validasi Validator 2.0 di **background thread** non-blocking, cache di `bot_pack_index.json` (`StorageRoot`) dengan invalidasi `(path, file_size, modified_epoch_secs)` + tombol `Rescan`.
> 3. `completion_quest_ids` dibaca opsional dari `conversion_report.csv`, fallback ke Quest ID terakhir dari segmen `Q<qid>_*`.
> 4. Satu **Smart Bot Library** *collapsible* (default collapsed saat bot running, expanded saat idle/belum ada bot loaded) dengan search lintas field, filter kategori & status (`All`/`Valid`/`Warnings`/`Errors`), badge `[OK]`/`[W:n]`/`[ERR]`, dan `Note:` langsung terlihat.
> 5. Toggle **`Auto-Adapt to My Account`** default **ON** (`AccountPreferences.auto_adapt_bot_on_load`): jalankan `patch_gbot` + AC sweep hint di memori lalu selalu lewat gerbang `prepare_gbot_for_engine`; file asli di disk tidak pernah disentuh.
> 6. Inferensi role otomatis: `boss`/`solo`/`ultra`/`challenge` → `Solo`; `Story` atau `farm`/`rep`/`gold`/`daily` → `Farm` (fallback class aktif).
> 7. File `[ERR]` tetap tampil dengan badge merah, tombol `Load` disabled dengan tooltip alasan error.

- [x] **Auto-discover folder pack:** `bots/community-pack/` + `bots/` lokal + app + saved + custom path di `Options -> GrimForge` (depth 4); tidak ada file pack yang di-commit ke Git/binary (ADR-0004).
- [x] **`bot_pack_index.json` lokal (cache/index di storage user, bukan di repo):** kategori folder, `Maps`, `QuestIDs`, `Drops`, `Author`, `Description`/`Tags`/`Note:`, serta status Validator 2.0 (`valid`, warning count, normalized count). `completion_quest_ids` dibaca **opsional** dari `conversion_report.csv` di folder pack; bila CSV tidak tersedia, fallback ke Quest ID terakhir pada segmen `Q<qid>_*`.
- [x] **Smart Bot Library** — upgrade panel `Bot` menjadi satu tampilan seragam (tanpa pembagian tier):
  - Searchable lintas nama, deskripsi, tag, drop, map, Quest ID, dan kategori.
  - Menampilkan `Note:` dari `Description` secara jelas (tidak tersembunyi di tooltip).
  - Filter cepat kategori/status validasi (`All`/`Valid`/`Warnings`/`Errors`); badge status `[OK]`/`[W:n]`/`[ERR]`.
- [x] **Toggle `Auto-Adapt to My Account` (Live Account Hydrator)** saat `Load`:
  - Injeksi Class & Skill Rotation terbaik akun (Farm/Story vs Boss/Solo) di memori.
  - Pre-Flight Boost Stack + AC Bag Sweep hint.
  - Bot Options Guard (Phase 1) diterapkan sekaligus; file `.gbot` di disk tidak disentuh.
- [x] **Acceptance Phase 2:** pack dari folder eksternal terindeks otomatis; pencarian menemukan bot via map/quest/drop/tag; load dengan toggle ON memakai class/skill/boost akun tanpa mengubah file; dengan toggle OFF memakai isi bot apa adanya + opsi guard tetap; 0 file pack masuk `git status`.

---

## 5. Phase 3 — Audit/Dependency Bridge, Smart Story Resume & Auto Re-Audit

**Target:** menghubungkan bot pack ke analisis akun, melanjutkan story dari quest yang belum tamat, dan menyegarkan audit setelah bot selesai.

> **Keputusan Final Grill-me Phase 3 (Q1–Q6 = A, locked 2026-12-22):**
> 1. `data/bot-links.json` advisory tanpa path absolut; `BotResolver` memberi skor `quest_ids (+100) > maps (+35) > drops (+30) > name/tags (+20)` + bonus kategori, hanya mengembalikan bot `valid == true`.
> 2. Kartu **`Next Best Bot`** di `Audit -> Overview` + tombol **`[Run Bot]`** di node `[✗]`/`[?]` Dependency Tree (`Audit -> Gaps`).
> 3. **Smart Story Resume** memangkas segmen `Q<qid>_*`/`CHK_ACTIVE_Q<qid>` yang sudah selesai live (`isQuestCompletedOnce`) **hanya di memori** (dengan guard tidak memutus jump eksternal).
> 4. Tombol **`Check Story Progress (Live)`** di Dependency Tree memverifikasi saga `[?]` via `isQuestCompletedOnce` dan menyimpan hasilnya ke `completed_stories`.
> 5. **Auto Re-Audit on `CmdStop`** terpicu saat transisi `running -> stopped` dalam keadaan `InGame` & non-combat (non-blocking re-sync + Toast).
> 6. **`[Adapt & Run Bot]`** selalu Load + Hydrate + Switch ke panel `Bot` untuk review (**0% auto-start**).

- [x] **`BotResolver` (`grimforge_core/src/bot_resolver.rs`) + `data/bot-links.json`:**
  - Menyambungkan pack ke `Audit -> Gaps`, `Dependency Tree`, dan kartu **"Next Best Bot"** di `Audit -> Overview` dengan tombol **`[Adapt & Run Bot]`**.
  - Resolusi berbasis metadata pack (`QuestIDs`, `Maps`, `Drops`, kategori) — tanpa QuestID tebakan.
- [x] **Smart Story Resume (`grimforge_core/src/story_resume.rs`):**
  - Deteksi blok `CHK_ACTIVE_Q*` dan segmen `Q<qid>_<idx>`..`NEXT_Q<qid>_<idx>` pada bot yang dimuat.
  - Cek live `isQuestCompletedOnce(qid)` via `gbot_gate::query_completed_quests_live`.
  - Pangkas quest yang sudah tamat **langsung di memori** sehingga bot otomatis lanjut dari quest belum tamat tanpa menembak accept spekulatif dan tanpa mengulang dari Q1.
  - Memanfaatkan cek yang sama + data `completion_quest_ids` untuk mengubah `[?] Perlu Cek Manual` pada saga utama di `Dependency Tree` menjadi `[✓]` otomatis lewat tombol **`Check Story Progress (Live)`**.
- [x] **Auto Re-Audit on `CmdStop`:** lightweight re-sync + Toast progres saat bot selesai bersih (`InGame` & non-combat).
- [x] **Acceptance Phase 3:** `BotResolver` menampilkan bot yang relevan untuk gap akun; resume story melewati Q yang sudah selesai di live tanpa `PROBE_`/accept spekulatif; Dependency Tree saga utama berubah dari `[?]` menjadi `[✓]` dari cek live; re-audit terpanggil saat `CmdStop`.

---

## 6. Phase 4 — Corpus Regression Harness & Build/Verification Gate

**Target:** kunci perilaku dengan regression test berlapis dan hasilkan build release Windows yang tervalidasi.

- [x] **Integration test opsional** via env `GRIMFORGE_GBOT_CORPUS` ([corpus_regression_test.rs](../../grimforge_core/tests/corpus_regression_test.rs) + fixture sintetis kecil di CI) memastikan untuk seluruh **1.261 / 1.261 `.gbot` aktif** di `bots\GrimForge-Pack\`:
  - 0 `unsupported_command`
  - 0 cell `"Blank"` palsu
  - 0 `PROBE_` spekulatif
  - 0 `CmdProvoke(True)`
  - 0 silent-skip pada pipeline `validate → normalize → load`
- [x] **Full Rust verification gate:**
  ```powershell
  cargo fmt --check -p grimforge_core -p grimforge_ui
  cargo clippy --no-deps -p grimforge_core -p grimforge_ui --all-targets -- -D warnings
  cargo test -p grimforge_core -p grimforge_ui -p grimlite_bot
  ```
- [x] Verifikasi `git diff --stat`: 0 perubahan di `ruffle/`, `host/`, `bot/`, `frontend/`, `android/`, `headless/`.
- [x] Build release (siap dijalankan kapan saja — tervalidasi di `dist/windows/release/GrimForge.exe`):
  ```powershell
  scripts/build-windows-exe.ps1 -Profile release -Target app
  ```
- [ ] **Smoke test manual di `GrimForge.exe`:** `AranxQuests.gbot`, `Noobshire Story.gbot`, `Champion Drakath Merge.gbot` (load via Smart Library, pastikan guard aktif, story resume benar, auto-relogin tidak terpicu saat InGame, file asli tidak berubah).

**Acceptance Phase 4:** seluruh gate Rust hijau, 0 diff upstream, kelima assertion korpus lulus pada **1.261 / 1.261 bot**, dan siap build release + smoke test manual.

---

## 7. Backlog v0.10 — Siap Digeser ke v0.10

Tujuh item OSS yang sengaja tidak dimasukkan ke v0.9 (tetap tercatat di [oss-ecosystem-research.md](research/oss-ecosystem-research.md) sebagai `Deferred (v0.10)`):

| OSS | Ringkasan |
| :---: | :--- |
| `OSS-03` | **Curated Hard-Farm & Merge Material Calculator** — hitung bahan kurang (`owned` Inv+Bank vs `needed`) untuk target hard-farm (NSoD, RGoW, VHL, LR, Forge, dll.) + 1-klik `/join` atau build `.gbot` sisa bahan (`scripts/`, `data/`, core, UI). |
| `OSS-04` | **Hard-Farm & Collection Filter (`AC / Non-Legend / Non-Rare / Non-Seasonal`)** — otomatis selaras dengan status `is_member` akun live (core + UI). |
| `OSS-05` | **Wiki Name Normalization (`getBaseName`)** — normalisasi suffix nama Wiki `(0 AC)`, `(AC)`, `(Legend)`, `(Merge)`, `(Class)`, `(Armor)` untuk pencocokan `sName` Flash (core/`scripts/`). |
| `OSS-08` | **Optional Remote Catalog Update Pattern** — katalog kompak eksternal via GitHub Actions + TTL cache lokal (`lodestar-updates`) untuk update data meta tanpa rebuild `.exe` (UI + `scripts/`). |
| `OSS-16` | **In-App GitHub Release Update Notifier (+ SHA-256 Verify)** — cek rilis resmi GrimForge non-blocking + badge update di rail saat versi baru tersedia (UI `rail.rs`, `options.rs`). |
| `OSS-19` | **In-App Searchable Quest & Shop ID Advisory Lookup** — pencarian nama Quest/Shop di `Tools`/`Packets` dengan badge `Advisory` vs `Live-Verified` + tombol *Load Shop / Accept Quest / Copy ID* (`data/`, core, UI). |
| `OSS-20` | **User-Friendly Packet Presets (Crafting & Utility)** — preset paket bernama manusiawi di panel `Packets` (*Spellcraft / Alchemy crafting*, *Load Shop*, *Toggle Bank*) untuk user awam (`data/`, UI `packets.rs`). |

---

## 8. Non-Goals & Guardrail Permanen

- **Tidak memodifikasi upstream** `ruffle/`, `host/`, `bot/`, `frontend/`, `android/`, `headless/` (termasuk untuk “memperbaiki” `CmdKillFor`, `findHuntCell`, `ExitCombatBeforeQuest`, atau auto-relogin); semua workaround di layer yang diizinkan dan diaudit read-only.
- **Tidak menyalin `skua_to_gbot.py` / file pack komunitas ke repo** atau ke binary (ADR-0004).
- Tidak ada guessed QuestID/shop ID; semua ID bersumber dari script/data terverifikasi.
- Tidak menambah dependency Rust yang tidak perlu; tetap pure Rust untuk `grimforge_core`.
- Tidak ada auto-relogin saat InGame, tidak ada overwrite setting user oleh file `.gbot`.
- Tidak ada file `.gbot` pengguna yang diubah di disk saat load/adapt/resume.
