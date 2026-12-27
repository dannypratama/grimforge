# Open-Source AQW Ecosystem Research Log

Dokumen hidup (*living document*) untuk mencatat, menganalisis, dan menyaring repository open-source komunitas AQW yang berpotensi meningkatkan **GrimForge**. Setiap repo yang ditinjau dipilah tegas menjadi **Ambil (berguna)** dan **Abaikan (tidak cocok)** agar backlog peningkatan tetap tajam, aman, dan patuh pada guardrail [AGENTS.md](../../AGENTS.md).

> **Last Updated:** 2026-12-16

---

## Kriteria Filter (GrimForge Guardrails)

Setiap repo dinilai terhadap 5 aturan tetap:
1. **Lisensi Bersih:** Prioritaskan MIT / Apache-2.0 / BSD; catat kewajiban atribusi atau *copyleft* (GPL) sebelum mengambil kode/data.
2. **Zero Guessed Protocol IDs:** Data Wiki/eksternal hanya untuk advisory & progresi; angka protokol server (`ShopID`, `ProcID`, `EnhPatternID`, `QuestID`) tetap wajib diverifikasi live dump sebelum masuk jalur otomatisasi (`verified: true`).
3. **Binary & Compile Discipline:** Jangan `include_str!` dump mentah puluhan MB ke `GrimForge.exe`. Gunakan script kurasi offline di `scripts/` untuk menghasilkan subset ramping di `data/` atau jadikan *optional external pack*.
4. **Pure Core Mandate:** Network fetch, scraping, dan I/O diletakkan di `grimforge_ui` / `scripts/`; `grimforge_core` tetap 100% pure Rust deterministik.
5. **Upstream Isolation:** Tidak menyentuh `ruffle/`, `host/`, `bot/`, atau `frontend/`.

---

## Master Index Repo

| # | Repository | Lisensi | Kategori | Relevansi | Status | Terakhir Dicek |
| :-: | :--- | :--- | :--- | :---: | :--- | :--- |
| 1 | [R41CY/AQWikiTools](https://github.com/R41CY/AQWikiTools) | MIT | Browser Extension + Wiki JSON DB | **Tinggi** | `Evaluated` | 2026-12-16 |
| 2 | `kdfgjijkdtfh-cmyk/AQW-Packet-Insight` | None | **Fake Repo / Malware Bait** | **Nol (Bahaya)** | `Rejected (Malware/Scam)` | 2026-12-16 |
| 3 | [andreassolli/aqw-lodestar](https://github.com/andreassolli/aqw-lodestar) | MIT | Browser Extension + Electron Companion & Plugins | **Sangat Tinggi** | `Evaluated` | 2026-12-16 |
| 4 | [Shell1010/AQW-md](https://github.com/Shell1010/AQW-md) | None *(Copyright)* | Source Markdown **AQW Hub** (Meta & Guides) | **Tinggi (Referensi Clean-Room)** | `Evaluated` | 2026-12-16 |
| 5 | [surelle-ha/side-quest-world](https://github.com/surelle-ha/side-quest-world) | None *(Copyright)* | Web App Prototype (Nuxt + Prisma SOS Board) | **Rendah (Inspirasi UX)** | `Evaluated` | 2026-12-16 |
| 6 | [maxxcleiton/skua-bot-aqw-linux](https://github.com/maxxcleiton/skua-bot-aqw-linux) | None *(Fork pribadi Skua)* | Fork C#/.NET Bot Client (Skua) + Linux Wrapper | **Rendah–Sedang (Inspirasi Fitur)** | `Evaluated` | 2026-12-16 |
| 7 | [YnneadAQW/YnneadAQW](https://github.com/YnneadAQW/YnneadAQW) | None | GitHub Profile README + Direktori Proyek OpenAQW | **Referensi Ekosistem (Ruffle/AQW)** | `Evaluated` | 2026-12-16 |
| 8 | [Shell1010/aqw-utils](https://github.com/Shell1010/aqw-utils) | MIT | Python TUI Resource/Drop Monitor & Packet Parser | **Tinggi** | `Evaluated` | 2026-12-16 |
| 9 | [UnknownSecurity/grimoire-exodus](https://github.com/UnknownSecurity/grimoire-exodus) | CC0-1.0 *(Public Domain)* | C#/.NET Maintained Grimlite Rev Client (v1.7/v1.8) | **Sangat Tinggi (UX & Desktop Polish)** | `Evaluated` | 2026-12-16 |
| 10 | [rodit/RBot](https://github.com/rodit/RBot) | None *(Legacy 2022)* | C#/.NET Bot Client (Pendahulu Skua) | **Rendah (Superseded)** | `Evaluated` | 2026-12-16 |
| 11 | [GentleGanku/GrimliteRev](https://github.com/GentleGanku/GrimliteRev) | CC0-1.0 *(Public Domain)* | Original Grimlite Rev (v1.4.0) + AS3 Flash Bridge Source | **Tinggi (Referensi Flash AS3 & UX)** | `Evaluated` | 2026-12-16 |
| 12 | `someonlyclub.pages.dev` *(SomeOnlyClub)* | None *(Closed Web App)* | Web Komunitas AQW (ID Directory, `.gbot`, Plugins) | **Tinggi (Inspirasi Fitur & UX + ⚠️ Red Flags Keamanan)** | `Evaluated (Clean-Room Ideas)` | 2026-12-16 |
| 13 | `olshopin.com/t/Purns-shop/` *(Purn's Shop)* | None *(Katalog Jasa Publik)* | Katalog Jasa Grind AQW (33 Kategori, 2026 Demand Map) | **Sangat Tinggi (Peta Meta & Demand 2026)** | `Evaluated (Meta Reference)` | 2026-12-16 |
| 14 | `worder.freekasir.com/kshop` *(K-Shop)* | None *(Katalog Jasa Publik)* | Katalog Jasa Grind AQW (142 Item + **Peta Syarat/Prasyarat**) | **Sangat Tinggi (Dependency Graph)** | `Evaluated (Meta Reference)` | 2026-12-16 |
| 15 | [aq.com/lore/](https://www.aq.com/lore/) *(Official AQW Lorepedia)* | Official AE Docs | Dokumentasi Resmi Artix Entertainment (Mekanik & Story Order) | **Tinggi (Validasi Rumus & Proc Resmi)** | `Evaluated (Official Ref)` | 2026-12-16 |
| 16 | [solarisaqw.lol/guides](https://solarisaqw.lol/guides) *(Solaris AQW)* | None *(© Solaris Guild)* | Guild Guide Library Modern (314 Panduan, Update Des 2026) | **Sangat Tinggi (Meta Des 2026 & UX)** | `Evaluated (Clean-Room Ref)` | 2026-12-16 |

---

## Backlog Ide & Aset Terkurasi (Siap Masuk ROADMAP)

Daftar konsolidasi fitur & aset yang lolos kurasi dari seluruh repo di bawah (akan terus diperbarui & ditandai saat sudah diimplementasikan):

| ID | Sumber | Kategori | Ide / Aset | Target Layer GrimForge | Status |
| :-: | :--- | :--- | :--- | :--- | :--- |
| `OSS-01` | `AQWikiTools`, `aqw-lodestar` | Quick Win | **Live Server Boost & Schedule Detector** — parse `artix.com/calendar/` (`start` & `end`, cache 12 jam) untuk **Core Boosts** (*2x XP/CP/Rep/Gold/All*) + **8 Resource Boosts** (*Void Auras, Spirit Orbs, Dark Spirit Orbs, Blood Gems, Essences+Totems, Legion Tokens, Unid 34/35, TempleShrine*) beserta jadwal boost berikutnya → tampilkan badge aktif & angkat prioritas misi/tip terkait di `Audit`. | `grimforge_ui` (fetch + cache), `grimforge_core` (boost-aware priority) | `Done (v0.8)` |
| `OSS-02` | `AQWikiTools` | Data Curation | **Verified Drop Rate Badges** — kurasi `drop_rates.json` (52 item terverifikasi AE Design Notes/Wiki) untuk menampilkan estimasi tingkat drop di Audit/Builder/Tracker. | `data/` + `grimforge_core` | `Done (v0.8)` |
| `OSS-03` | `AQWikiTools`, `aqw-lodestar` | High-Impact Feature | **Curated Hard-Farm & Merge Material Calculator** — hitung bahan kurang (`owned` Inv+Bank vs `needed`) untuk target hard-farm (NSoD, RGoW, VHL, LR, Forge, dll.) + tombol 1-klik `/join` atau build `.gbot` sisa bahan. | `scripts/` (kurasi subset), `data/`, `grimforge_core`, `grimforge_ui` | `Done (v0.10)` |
| `OSS-04` | `AQWikiTools`, `aqw-lodestar` | UX / Filtering | **Hard-Farm & Collection Filter (`AC / Non-Legend / Non-Rare / Non-Seasonal`)** — otomatis selaras dengan status `is_member` akun live. | `grimforge_core` + `grimforge_ui` | `Done (v0.10)` |
| `OSS-05` | `AQWikiTools`, `aqw-lodestar` | Core Utility | **Wiki Name Normalization (`getBaseName`)** — referensi regex pembersihan suffix `(0 AC)`, `(AC)`, `(Legend)`, `(Merge)`, `(Class)`, `(Armor)` untuk pencocokan nama Wiki ↔ `sName` Flash. | `grimforge_core` / `scripts/` | `Done (v0.10)` |
| `OSS-06` | `aqw-lodestar` | High-Impact Feature | **Ultra Boss Attack Pattern & Taunt Chart** — jadwal loop serangan multi-kolom (Warning / Taunt / Zone / Decay / Truth / Listen) untuk *Ultra Speaker (2-man/3-man)*, *Gramiel*, *Ultra Dage*, dsb. langsung di panel `Party` (tanpa jendela overlay terpisah). | `data/ultras.json` + `grimforge_core` + `grimforge_ui` (`panels/party.rs`) | `Done (v0.8)` |
| `OSS-07` | `aqw-lodestar` | Meta Expansion | **Boss-Specific Loadouts + Consumables (Elixir / Tonic / Scroll)** — perluas rekomendasi loadout `Ultra`/`Solo` agar mencakup `elixir`, `tonic`, & `consumable` (*Scroll of Enrage*, *Fate Tonic*, *Potent Malevolence*, dll.) + cek stoknya di Inventory/Bank! | `data/classes.json`, `data/ultras.json`, `grimforge_core`, `grimforge_ui` | `Done (v0.8)` |
| `OSS-08` | `aqw-lodestar` | Architecture | **Optional Remote Catalog Update Pattern** — pola katalog kompak eksternal via GitHub Actions + TTL cache lokal (`lodestar-updates`) jika kelak GrimForge butuh update data meta tanpa rebuild `.exe`. | `grimforge_ui` + `scripts/` | `Deferred (v0.10)` |
| `OSS-09` | `AQW-md`, `Purn's Shop`, `K-Shop`, `Solaris` | Data Curation | **Clean-Room Meta Catch-Up (2025–2026 Classes, Forge, Ultras, Factions, Boost Gear)** — tambahkan ke katalog lokal: **Classes** (*Sovereign of Storms*, *Hollowborn Vindicator*, *Lich*, *Debris HighLord*, *King's Echo*, *Scion of Flames*, *Phantom Chronomancer*, *Master Martial Artist*, *Glaceran Warlord*, *Chrono ShadowSlayer* alias, *Kathool Adept*, *CardClasher*), **Forge #19** (*Acheron*), **Ultras** (*Gramiel the Graceful*, *GrimChallenge*, *Star of the Empyrean*, *TempleShrine*, *AstralShrine*, *KathoolDepths*), **Factions** (*Grimskull Trolling*, *Hollowborn*, *Yew Mountains*, *Loremaster*, *Chronospan*, *Somnia*, *Monster Hunter*), & **Boost Gear** (*Celestial of Mysteries*, *Eclipse Ascension*, *Malgor's ShadowFlame Blade*, *Head of the Legion Beast*, *Fire Champion Armor*, *Empowered Ultra Weapons*). | `data/classes.json`, `data/enhancements.json`, `data/ultras.json`, `data/factions.json`, `data/boost-ladder.json` | `Done (v0.8)` |
| `OSS-10` | `AQW-md` *(AQW Hub)* | Quick Win | **Valencia `/museum` Free Redeem Codes** — tambahkan daftar kode gratis Valencia (mis. `W1shb0n3`, `Oicu812`, `kickaxe`, `sirbuh`, dll.) ke `data/secrets.json` atau GrimForge Codex lengkap dengan tombol `/join museum`. | `data/secrets.json`, `grimforge_ui` (`panels/codex.rs`) | `Done (v0.8)` |
| `OSS-11` | `side-quest-world` | Minor UX Polish | **1-Click Copy SOS / LFG Callout** — tombol di panel `Party` untuk menyalin teks ajakan party/Ultra siap tempel ke Discord/guild chat, otomatis terisi dari `server`, `map-roomId`, class aktif, dan role Ultra yang masih kosong. *(100% lokal, tanpa backend).* | `grimforge_core` + `grimforge_ui` (`panels/party.rs`) | `Done (v0.8)` |
| `OSS-12` | `skua-bot-aqw-linux`, `aqw-utils` | High-Impact UX | **Live Session Farming Telemetry, Drop-Rate & ETA Tracker** — hitung real-time **Gold/jam, XP/jam, Rep/jam, Kills/menit, Drops/jam**, *empirical drop rate* (`drops/kills`), estimasi kill ke drop berikutnya via **90% CDF geometrik** (`ceil(ln(0.1)/ln(1-p))`), inactivity window, & sisa slot Inv/Bank (langsung dari stream paket `addGoldExp`/`dropItem` + snapshot tanpa Npcap). | `grimforge_core` (pure stats/CDF math) + `grimforge_ui` (packet listener + HUD) | `Done (v0.8)` |
| `OSS-13` | `aqw-utils`, `GrimliteRev` | Power-User / Research | **AQW Flash Object & Packet Reference (`addGoldExp`, `dropItem`, `sAct`, `stu`, `game-client/*.as`)** — dokumentasikan skema paket JSON & properti Flash `game.world.*` (Shop, Bank, Aura, Quest) ke `aqw-mechanics.md` sebagai acuan sah pengembangan `FlashBridge` & live inspector. | `docs/grimforge/research/aqw-mechanics.md`, `grimforge_core` | `Done (v0.8)` |
| `OSS-14` | `grimoire-exodus` | Quick Win | **Precision Fast Travel (Map + Cell + Pad + Private Room Toggle)** — upgrade `Tools -> Quick Jumps` agar mendukung jump langsung ke cell/pad spesifik (`tercessuinotlim` → `Twins`/`Taro`/`Swindle`/`Nulgath`, `icestormarena` → `r3c`, `timeinn` → `r3`, `escherion` → `Boss`, dll.) + centang *Private Room*. | `data/` + `grimforge_ui` (`panels/tools.rs`, `bridge.rs`) | `Done (v0.8)` |
| `OSS-15` | `grimoire-exodus` | High-Impact UX | **Searchable `.gbot` Quick-Load Library + Unclean-Exit Recovery** — daftar cepat searchable di panel `Bot` untuk memilih `.gbot` dari folder lokal user (tanpa dialog File Explorer berulang) + recovery aman pasca-crash (*reload for review*, tidak auto-start). | `grimforge_ui` (`panels/bot_panel.rs`, `storage.rs`) | `Done (v0.8)` |
| `OSS-16` | `grimoire-exodus` | Desktop Release Polish | **In-App GitHub Release Update Notifier (+ SHA-256 Verify)** — cek rilis resmi GrimForge di GitHub (non-blocking) dan tampilkan badge update di rail saat versi baru tersedia. | `grimforge_ui` (`rail.rs`, `options.rs`) | `Done (v0.10)` |
| `OSS-17` | `grimoire-exodus` | UX Polish | **Non-Blocking Toast Feedback & Compact Runtime Status Pill** — toast singkat saat aksi Equip/Enhance/Bot selesai + indikator ringkas `cell / pad` aktif (serta live ping jika tersedia). | `grimforge_ui` (`lib.rs`, `theme.rs`) | `Done (v0.8)` |
| `OSS-18` | `GrimliteRev` | Minor UX Polish | **Zen / Camouflage Mode (1-Hotkey Collapse UI)** — shortcut keyboard (mis. `Ctrl+F12` / toggle cepat) untuk menyembunyikan seluruh rail & panel GrimForge secara instan demi layar game penuh yang bersih saat main manual/screenshot/stream. | `grimforge_ui` (`lib.rs`, `rail.rs`) | `Done (v0.8)` |
| `OSS-19` | `SomeOnlyClub` | High-Impact UX | **In-App Searchable Quest & Shop ID Advisory Lookup** — pencarian nama Quest/Shop di dalam `Tools` / `Packets` dengan badge `Advisory` vs `Live-Verified` + tombol 1-klik *Load Shop / Accept Quest / Copy ID* (untuk user awam & builder). | `data/` + `grimforge_core` + `grimforge_ui` (`panels/tools.rs`, `panels/packets.rs`) | `Done (v0.10)` |
| `OSS-20` | `SomeOnlyClub` | Quick Win UX | **User-Friendly Packet Presets (Crafting & Utility)** — daftar preset paket bernama manusiawi di panel `Packets` (mis. *Spellcraft / Alchemy crafting*, *Load Shop*, *Toggle Bank*) agar user awam tak perlu hafal `%xt%zm%...` *(hanya QoL/crafting normal, bukan exploit).* | `data/` + `grimforge_ui` (`panels/packets.rs`) | `Done (v0.10)` |
| `OSS-21` | `SomeOnlyClub` *(Plugin #31)* | High-Impact Architecture | **Live Protocol Recorder (Shop / Quest / Enhancement Dump)** — otomatis menangkap `ShopID`, `ItemID`, `ShopItemID`, `EnhPatternID`, `ProcID`, & `QuestID` dari live Flash memory saat user membuka shop/quest di dalam GrimForge → langsung memecahkan kebutuhan bukti *live-dump* untuk `verified: true`! | `grimforge_ui` (`bridge.rs`, `panels/packets.rs`, `panels/tools.rs`) | `Done (v0.8)` |
| `OSS-22` | `SomeOnlyClub` | High-Impact UX | **Actionable Daily Hub (1-Click Build Daily `.gbot`)** — perluas `data/dailies-weeklies.json` (*Elders' Blood*, *Dage's Scroll Fragment*, *Shadow Shroud*, *Crypto Token*, *Friendship NPCs*, dll.) + tombol 1-klik generate `.gbot` harian adaptif (otomatis skip yang sudah dimiliki/max). | `data/dailies-weeklies.json`, `data/missions/`, `grimforge_core`, `grimforge_ui` | `Done (v0.8)` |
| `OSS-23` | `SomeOnlyClub` | Data Expansion | **Categorized Built-in Mission Library** — kelompokkan & perluas `data/missions/*.json` (saat ini 20 misi) mengikuti kategori jelas komunitas (*Classes, Endgame/Nulgath/Legion, Reputation, Storylines, Ultras, Dailies, Seasonal*) agar user langsung punya `.gbot` bersih & adaptif tanpa shortlink/duplikat. | `data/missions/*.json`, `grimforge_core`, `grimforge_ui` (`panels/bot_panel.rs`) | `Done (v0.8)` |
| `OSS-24` | `Purn's Shop` | Quick Win UX | **Month-Aware Seasonal Grind Reminders** — deteksi bulan berjalan (100% lokal, nol API) dan tampilkan tip kontekstual di `Audit` jika item/class musiman bernilai tinggi belum dimiliki (*Mar:* Shogun Paragon Pet; *Mei:* Dark Lord; *Jun:* Burning Sword of Doom; *Sep:* Polly Roger & Celestial Pirate Commander; *Des:* Frostval Barbarian). | `data/` + `grimforge_core` (`auditor.rs`) + `grimforge_ui` | `Done (v0.8)` |
| `OSS-25` | `K-Shop` | High-Impact Core | **Endgame Prerequisite Dependency Tree Resolver** — petakan pohon syarat terstruktur (Level, Storyline, Class, Rep Rank, Legion, Item) untuk setiap target Forge/Class/+51%/Ultra → evaluasi otomatis terhadap live snapshot akun (*"[✓] Lv 100 · [✓] LOO · [✗] Dragon of Time · [✗] Drakath Armor"*). | `data/` + `grimforge_core` + `grimforge_ui` (`panels/audit.rs`) | `Done (v0.8)` |
| `OSS-26` | `Solaris` | Quick Win UX | **AQW Server-Time (EST) Daily & Weekly Reset Countdown + Acronyms Glossary** — hitung mundur real-time reset harian (`00:00 EST`) & mingguan (`Jumat 00:00 EST`) 100% lokal (nol API) di header/panel `Audit` sebelah Dailies/Weeklies + bab mini **AQW Acronyms** (*LOO, AP, VDK, CAv, AI, KE, HBV, RGoW, PCM, CSS, dll.*) di GrimForge Codex. | `grimforge_core` (EST clock math) + `grimforge_ui` (`panels/audit.rs`, `panels/codex.rs`) | `Done (v0.8)` |
| `OSS-27` | `AQW Hub (/aqwdex)` | Future Feature | **In-App Build / DPS Expected-Value Estimator** — simulasi DPS berbasis 8 Class Models, rumus AP/SP/DoT, dan 31 preset consumable buff tanpa jaringan. | `grimforge_core` + `grimforge_ui` | `Backlog (v0.12)` |
| `OSS-28` | `AQW Hub (AQW-md)`, `AQWG (aqwg-net)` | Knowledge & UX Expansion | **Community Knowledge Expansion, Acronym Alias Search & Multi-Comp Ultra War Room** — ekspansi Hard-Farm (14 -> 32 + kategori `Utility / Set`), Factions (20 -> 47), Nation Reagent Library + Unofficial Droprates, Membership-active & AC/WoD secrets, `data/acronyms.json` (137 alias pencarian di Audit/Lookup/Codex), Multi-Comp Ultra selector (4/3/2/1.5 Taunt), stabilitas UI Android/Desktop, dan 14 bab Codex terkategori. | `data/`, `grimforge_core`, `grimforge_ui`, `egui_ui` | `Done (v0.11)` |

---

## Log Analisis Per-Repo

### #1 — `R41CY/AQWikiTools`

- **URL:** https://github.com/R41CY/AQWikiTools
- **Lisensi:** MIT License
- **Stack:** JavaScript (Chrome/Firefox Extension, Manifest V3) + Static JSON DB
- **Update Terakhir di GitHub:** 2026-04-12
- **Ringkasan:** Ekstensi browser lokal tanpa backend yang menyuntikkan hover preview, dark mode, highlight kepemilikan item (sync dari `account.aq.com`), kalkulator merge/quest, banner server boost aktif, serta halaman *Farm Tracker* ke AQW Wiki.

#### Aset Data di Repo (~48.9 MB total)
- `data/drop_rates.json` (10 KB, **52 item**) — hanya memuat *drop rate* terverifikasi (konfirmasi Alina/AE Design Notes & persentase Wiki resmi) dengan tier `guaranteed` s.d. `ur (<0.5%)`.
- `data/HardFarm.json` (55 KB, **161 item**) — daftar item hard-farm endgame (`Quest` / `Merge`) lengkap dengan tag `AC`, `Legend`, `Rare`, `Seasonal`, dan wiki slug. *(Ada beberapa entri placeholder `"Unknown": "Desconhecido"` yang wajib difilter).*
- `data/Classes.json` (267 KB, **287 entri**) — seluruh varian class (`AC`, `0 AC`, `Legend`, `Rare`, `Pseudo Rare`), harga, dan aturan sellback.
- `data/locations.json` (2.2 MB) — mapping nama lokasi → `map_name`, `/join` command, `room_limit`, monster + count, NPC, shop, quest.
- `data/merge_shops.json` (7.1 MB) — daftar merge shop → item → `ingredients` (`name`, `qty`, `slug`) + tags.
- `data/quests.json` (15.6 MB) — NPC quest → `items_required` (`qty`, `dropped_by`) + `rewards` (`gold`, `exp`, `rep`, `items`).
- `data/WikiItems.json` (23.6 MB) — katalog massal item Wiki (mayoritas kosmetik).

#### Ambil (Berguna untuk GrimForge)
1. **Teknik Live Server Boost (`artix.com/calendar/`):**
   - `src/scripts/background.js` + `content.js` mengambil halaman kalender resmi Artix dan mengekstrak event aktif terbaru dengan regex `title` + `start` untuk keyword `double exp`, `double class`, `double rep`, `double gold`, `double all`, lalu cache 12 jam.
   - Sangat ringan dan bernilai tinggi: GrimForge dapat memadukannya dengan inventory `ServerUse` boost & rekomendasi misi harian/rep.
2. **Dataset `drop_rates.json` (52 item terverifikasi):**
   - Ukuran sangat kecil (10 KB) dan disiplin *"no guessing"* — cocok dengan filosofi provenance GrimForge.
3. **Pola Merge & Quest Material Calculator (`content.js`):**
   - Menghitung total bahan yang dibutuhkan (termasuk pengali `questMultiplier` untuk turn-in berulang) dikurangi stok nyata akun (`Inventory + Bank`) dengan progress bar persentase.
   - Di GrimForge bisa dibuat jauh lebih *actionable* karena terhubung langsung ke live Flash snapshot, `/join`, dan `.gbot` Builder.
4. **Kurasi Offline dari `HardFarm.json`, `merge_shops.json`, dan `locations.json`:**
   - Dapat dipakai oleh script generator offline di `scripts/` untuk mengekstrak *only* target progresi/endgame + resep merge + lokasi monster tanpa mengangkut data kosmetik.
5. **Regex Normalisasi Nama Item (`getBaseName` di `content.js` / `farm-tracker.js`):**
   - Pola penghapusan suffix `(Class|Armor|Helm|Cape|Weapon|Pet|Misc|...|0 AC|AC|Legend|Non-Legend|Merge|Rare|VIP|Monster)` berguna saat mencocokkan data berbasis Wiki dengan `sName` Flash.

#### Abaikan (Tidak Cocok / Berisiko)
1. **Dump mentah `WikiItems.json` (23.6 MB), `quests.json` (15.6 MB), `merge_shops.json` (7.1 MB) ke dalam binary:** Melanggar disiplin ukuran binary `.exe` & kecepatan kompilasi Rust.
2. **Anggapan adanya Protocol ID:** Tidak ada `ShopID`, `QuestID`, `ItemID`, atau `EnhPatternID` di seluruh file JSON repo ini — tidak bisa dipakai untuk Auto-Enhance/Auto-Shop otomatis.
3. **Scrape `account.aq.com` (`inventory-sync.js`) & Wiki DOM/CSS Injection (`content.css`, Dark Mode, Hover Preview):** Tidak relevan karena GrimForge adalah native desktop client dengan akses langsung ke live Flash memory (`FlashBridge`).
4. **Data Class untuk Build/Rotasi (`Classes.json`):** Katalog [data/classes.json](../../../data/classes.json) GrimForge sudah lebih unggul dengan tier, rotasi skill, dan `modeRecipes` (`farm`/`solo`/`ultra`).
5. **Entri belum terkurasi (`"Desconhecido"`):** Wajib dibersihkan jika mengambil subset dari `HardFarm.json`.

#### Catatan Integrasi Potensial
- **Quick Win:** Tambahkan fetcher kalender Artix di `grimforge_ui` (async non-blocking + cache di folder persistence akun/app) → kirim struct `ActiveServerBoosts` ke `grimforge_core` untuk ditampilkan & memengaruhi prioritas tip/misi.
- **Data Pipeline:** Jika mengadopsi kalkulator Hard-Farm/Merge, buat script kurasi di `scripts/` yang mengambil hanya item whitelist (endgame/boost/class/forge) dari dataset MIT ini lalu menyimpan output bersih + metadata `provenance` ke `data/`.

---

### #2 — `kdfgjijkdtfh-cmyk/AQW-Packet-Insight` ⚠️ REJECTED (MALWARE / SCAM BAIT)

- **Lisensi:** Tidak ada (`null`)
- **Stack:** **0 kode sumber asli** — hanya `README.md`, `index.html`, 2 file `.svg` tombol download palsu, dan workflow auto-bump terobfuskasi.
- **Status:** `Rejected (Malware/Scam)` — **JANGAN klik link Download, jangan buka GitHub Pages-nya, dan jangan pernah jalankan file apa pun darinya.**

#### Bukti Indikasi Malware / SEO-Spam Campaign
1. **Tidak ada source code sama sekali:** Struktur repo hanya berisi `README.md`, `index.html` (54 KB landing page bait), `thumb_0d43cb1.svg`, `latest_0878de.svg`, `.github/PxlQKzBlZlyqjK`, dan `.github/workflows/qagUVSjcQKHOLK.yml`.
2. **Bot Auto-Bump setiap jam:** Workflow GitHub Actions (`cron: '0 * * * *'`) memodifikasi `.github/PxlQKzBlZlyqjK` terus-menerus dengan pesan commit acak supaya repo selalu naik ke posisi teratas hasil pencarian GitHub (*Recently Updated*).
3. **Metrik & Akun Palsu:** 56 bintang dengan **0 fork**, username acak (`kdfgjijkdtfh-cmyk`), repo lain berupa dummy (`library`, `newlib`, `ponre`, `script`), dan tombol *Download* di README mengarah ke GitHub Pages eksternal (pola klasik distribusi infostealer/trojan).

#### Ambil
- **Tidak ada.** (Sekadar pengingat: GrimForge sendiri sudah punya Packet Logger/Spammer/Sniffer bawaan di panel `Packets` lewat jembatan Flash lokal yang aman).

#### Abaikan
- **Seluruh repo.** Masuk daftar blokir riset.

---

### #3 — `andreassolli/aqw-lodestar` ⭐ HIGH VALUE

- **URL:** https://github.com/andreassolli/aqw-lodestar
- **Lisensi:** MIT License
- **Stack:** Plain modern JS/CSS (Chrome & Firefox Extension) + Electron Desktop Companion App dengan sistem plugin modular (`desktop/plugins/`).
- **Update Terakhir di GitHub:** 2026-11-25 (9 stars, 2 forks, rilisan Chrome Web Store & Firefox Add-ons resmi).
- **Ringkasan:** Ekstensi + aplikasi desktop companion *always-on-top* yang sangat bersih arsitekturnya. Selain fitur Wiki/Account/AQCloset, versi desktop-nya membawa 3 plugin bawaan yang sangat relevan dengan visi GrimForge: **Ultra Attack Patterns**, **Class Enhancements & Consumables**, dan **Event Item Lists**, plus parser jadwal **Server Boost** paling rapi sejauh ini.

#### Ambil (Berguna untuk GrimForge)
1. **Parser Server Boost Superior (`popup/boosts.js`) — meng-upgrade `OSS-01`:**
   - Mem-parse kalender `https://www.artix.com/calendar/` (`start` & `end`, cache 12 jam) bukan hanya untuk **5 Core Boosts** (*2x EXP/Class/Rep/Gold/All*), tapi juga **8 Resource Boosts**:
     - `TempleShrine` (`celestial dungeon`), `Unidentified 34 & 35`, `Blood Gems`, `Spirit Orbs + Metals`, `Dark Spirit Orbs`, `Void Auras`, `Essences + Totems`, `Legion Tokens + Rib`.
   - Bisa menampilkan **boost aktif hari ini** sekaligus **kapan boost berikutnya datang**. Di GrimForge, saat *Void Aura Boost* atau *Spirit Orb Boost* aktif, `Audit` bisa langsung menyorot misi *Void Aura Daily* / *BLoD*!
2. **Ultra Boss Attack Pattern & Taunt Chart (`desktop/plugins/ultra-assistant/patterns/*.json`):**
   - Format JSON terstruktur (`columns`, `types` berwarna, `entries` per `row`) untuk memetakan loop serangan Ultra Boss berdampingan dengan aksi role pemain (*Warning*, *Taunt*, *Zone*, *Truth*, *Listen*, *Noxious Decay*, *Platform*, *Disposal*).
   - Sudah tersedia pola nyata untuk: `speaker2keloo.json`, `speaker3man.json`, `speaker3man2.json`, `gramiel.json`, dan `ultra-dage.json`.
   - Di GrimForge bisa langsung tertanam di panel `Party` (sebelah komposisi 4-class Ultra & Maid Synergy), sehingga pemain tidak butuh jendela overlay terpisah.
3. **Model Loadout Boss-Specific + Potions/Elixirs/Tonics (`desktop/plugins/class-enhancements/`):**
   - Menunjukkan dimensi meta yang belum dimiliki GrimForge saat ini: selain 4 slot gear (`sword`, `class`, `helm`, `cloak`), setiap class & Ultra Boss juga punya rekomendasi `elixir`, `tonic`, dan `consumable` (*Scroll of Enrage*, *Fate Tonic*, *Potent Malevolence Elixir*, dll.) dalam struktur `generalLoadout` + `bossLoadouts[boss]`.
   - Sumber referensinya (`https://aqw.app/api/classes.json`) layak dijadikan bahan kurasi offline ke [data/classes.json](../../../data/classes.json) & [data/ultras.json](../../../data/ultras.json) (tetap *offline-first*, tanpa ketergantungan runtime pada API pihak ketiga), plus GrimForge bisa langsung cek apakah user punya stok potion/scroll tersebut di Inventory/Bank!
4. **Pola Arsitektur Katalog Kompak Eksternal (`shared/constants.js` → `lodestar-updates`):**
   - Alih-alih membundel 48 MB JSON ke binary seperti `AQWikiTools`, Lodestar memisahkan katalog item ke repo data yang di-rebuild harian oleh GitHub Actions (`items.json`) lalu di-cache lokal. Pola bagus jika GrimForge suatu saat ingin mendukung update data meta opsional tanpa rilis ulang `.exe`.

#### Abaikan (Tidak Cocok / Berisiko)
1. **Integrasi DOM Wiki, `account.aq.com`, AQCloset, Imgur proxy, & Chrome-to-Electron pairing (`sync-server.js`):** Tidak diperlukan karena GrimForge adalah native Rust client dengan akses live langsung ke Flash (`FlashBridge`).
2. **Electron Desktop Shell & Sistem Plugin JS (`desktop/main.js`, `plugin-host.js`):** GrimForge memakai native Rust + `egui` (lebih ringan, 1 binary `.exe`, tanpa overhead Chromium/Electron).
3. **Hard runtime dependency ke `https://aqw.app/api/classes.json`:** Jika dipakai di GrimForge, jadikan sumber kurasi offline atau opsional dengan fallback lokal penuh agar GrimForge tetap 100% bisa jalan deterministik meski API eksternal down.
4. **Zero Protocol IDs:** Sama seperti `AQWikiTools`, repo ini tidak menyimpan `ShopID`/`QuestID`/`EnhPatternID` protokol server.

#### Catatan Integrasi Potensial
- **Upgrade `OSS-01`:** Adopsi daftar keyword `GROUPS.core` + `GROUPS.resource` & logika `start`/`end` dari `popup/boosts.js` ke fetcher Artix calendar di `grimforge_ui`.
- **Panel `Party` (`panels/party.rs`) + `data/ultras.json`:** Tambahkan sub-tampilan **Attack Pattern / Taunt Chart** berbasis struktur JSON ringkas (`columns` + `rows`) untuk Ultra Boss tersulit (Speaker, Gramiel, Dage, Darkon).
- **Panel `Loadout` & `Audit`:** Tambahkan field opsional `consumables` (`elixir`, `tonic`, `potion`) pada recipe mode `Ultra` / `Solo`, lalu cek otomatis stok *Scroll of Enrage* / potions di live snapshot akun (jika 0, munculkan tip/peringatan sebelum masuk Ultra!).

---

### #4 — `Shell1010/AQW-md` (Source Resmi AQW Hub)

- **URL:** https://github.com/Shell1010/AQW-md
- **Lisensi:** **Tidak ada file lisensi (`null` — hak cipta default).** Hanya boleh digunakan sebagai referensi fakta game secara *clean-room* ([ADR-0004](../adr/0004-data-driven-clean-room-catalog.md)); **DILARANG copy-paste prosa atau gambar mentah.**
- **Stack:** Obsidian / Digital Garden Markdown vault (70+ panduan teks + screenshot).
- **Update Terakhir di GitHub:** 2026-11-09 (6 stars, 8 forks).
- **Ringkasan:** Sumber konten asli situs **AQW Hub** yang berisi panduan mendalam (update hingga akhir 2026) untuk cara memperoleh & memakai class endgame/Chrono, semua Forge enhancements (`Forge Guide.md` 35 KB), mekanik stat/DoT (`Stats & Misc.md`, `DoTs Explained.md`), item boosted endgame, Ultra Boss, *Newbie Guide*, hingga kode Valencia `/museum`.

#### Ambil (Berguna sebagai Referensi Fakta Clean-Room)
1. **Deteksi Gap Meta 2025–2026 di Katalog GrimForge (`OSS-09`):**
   - Hasil cek silang langsung dengan [data/classes.json](../../../data/classes.json) menunjukkan class meta penting berikut **belum masuk** katalog GrimForge:
     - **King's Echo**, **Scion of Flames**, **Chrono ShadowSlayer** *(top-tier Chrono DPS!)*, **Kathool Adept**, **CardClasher**.
   - Hasil cek silang dengan [data/boost-ladder.json](../../../data/boost-ladder.json) menunjukkan item boosted endgame berikut **belum masuk**:
     - **Celestial of Mysteries**, **Starlight of the Empyrean**, **Sin of the Underworld** *(plus varian Hollowborn endgame)*.
2. **Validasi Mekanik & Resep Forge / Chrono (`Forge Guide.md`, `Stats & Misc.md`, `DoTs Explained.md`, `Choosing a Chronomancer.md`):**
   - Sumber rujukan kuat untuk memverifikasi akurasi rotasi, pilihan Forge (termasuk kombinasi Chrono seperti TCM *Paradise/Power/Transience*, SSoT, CSS), serta rumus stat/DoT di `grimforge_core`.
3. **Daftar Kode Gratis Valencia `/museum` (`Other Guides/Valencia Codes.md`) (`OSS-10`):**
   - Daftar kode publik gratis di NPC Valencia (`/join museum`) yang bisa dicatat ulang ke [data/secrets.json](../../../data/secrets.json) atau Codex sebagai tips bonus cepat untuk pemain baru/lama.
4. **Checklist Pemula & Progresi (`Newbie Guide.md`, `Member Guide.md`, `Joining Legion.md`, `Weeklies and Dailies.md`):**
   - Referensi cek kelengkapan untuk memperkaya `dynamic_tips` dan [data/dailies-weeklies.json](../../../data/dailies-weeklies.json).

#### Abaikan (Tidak Cocok / Berisiko)
1. **Copy-paste teks Markdown, struktur artikel, atau folder `images/` (~15+ MB screenshot & meme):** Tidak berlisensi terbuka (`license: null`) dan bukan format mesin. Semua ringkasan di GrimForge wajib ditulis ulang dengan bahasa & struktur JSON sendiri.
2. **File personal/non-guide & plugin Obsidian (`Me IRL.md`, `Rat.md`, `Test.md`, `dataviewjs`, `.agents/skills/garden-plugin-author/`):** Khusus situs Digital Garden author, tidak relevan dengan GrimForge.
3. **Zero Protocol IDs:** Murni panduan manusia, tidak berisi `ShopID`/`QuestID`/`EnhPatternID` terverifikasi.

#### Catatan Integrasi Potensial
- Saat masuk fase pembaruan katalog meta (`OSS-09`), gunakan repo ini (bersama Wiki/Design Notes) untuk menambahkan 5 class yang terlewat + 3+ item boosted endgame ke [data/classes.json](../../../data/classes.json) & [data/boost-ladder.json](../../../data/boost-ladder.json) dengan penulisan *clean-room* dan provenance `"AQW Hub / Wiki (clean-room curation)"`.

#### Addendum Audit Penuh (`aqwhub.com`) — 2026-12-28
- **Status Pemeliharaan:** Aktif diperbarui hingga **Okt 2026** (71 entri panduan di `/contents/`: **12 Class Obtain**, **14 Class Usage** termasuk `TCM - Paradise/Power/Transience` & `Choosing a Chronomancer`, **22 Item Guides**, **7 Multi-Comp Ultra Guides**, **15 Other Guides** + kalkulator interaktif **`/aqwdex`**).
  - *Catatan minor:* tautan `Consumable Guide` di `/contents/` menuju `/404`; halaman `/other-guides/test/` masih WIP.
- **Posisi vs GrimForge Saat Ini (Des 2026):**
  - **GrimForge sudah lebih lengkap** pada beberapa konten 2025–2026: `Sovereign of Storms`, `Lich`, `Phantom Chronomancer`, serta panduan khusus untuk `Ultra Gramiel`, `GrimChallenge`, `TempleShrine`, `AstralShrine`, dan `KathoolDepths` (di AQW Hub hanya tercantum ringkas di `Weeklies and Dailies`).
  - **Area unggulan AQW Hub untuk v0.11 (`OSS-28`) & v0.12 (`OSS-27`):**
    1. Multi-comp Ultra Boss (mis. `Ultra Speaker`: **4 Man / 3 Man / 2 Man / 1.5 Taunt** + metode hitung zona merah).
    2. Resep Item & Class Obtain tambahan untuk `Hard-Farm Material Calculator` (`Awescended`, `Hollowborn Sword of Doom`, `Necrotic Blade of the Underworld`, `Sin of the Underworld`, `Starlight of the Empyrean`, `Celestial of Mysteries`, `ArchDoomKnight`, `Arcana Invoker`, `King's Echo`, `Martial Artist`, `Scion of Flames`, `Kathool Adept`, `Lord of Order`, `ArchPaladin`, `ArchFiend`).
    3. `Unofficial Droprates` & panduan Chrono mendalam (`CSS`, `SSoT`, `TCM`, `ECM`, `CMP`).
    4. Rumus **`/aqwdex`** (8 Class Models, AP/SP/DoT scaling, 31 preset consumable buff) → didokumentasikan di [aqw-mechanics.md](aqw-mechanics.md) sebagai referensi backlog **`OSS-27` (v0.12)**.

---

### #5 — `surelle-ha/side-quest-world`

- **URL:** https://github.com/surelle-ha/side-quest-world
- **Lisensi:** Tidak ada (`null`)
- **Stack:** Nuxt / Vue 3 + Prisma + Database backend (prototipe 2 hari, update terakhir 2026-03-12, 4 stars, 0 forks).
- **Ringkasan:** Prototipe web sosial *SOS / Help Board* untuk pemain AQW yang butuh bantuan boss/dungeon (kirim tiket berisi `server`, `map`, `roomId`, `issue`, `urgency`, `isBoss` agar pemain lain bisa datang membantu dan mengumpulkan *Hero Points*).

#### Ambil (Tipis — Hanya 1 Inspirasi Micro-UX)
1. **Format SOS / LFG Callout 1-Klik (`OSS-11`):**
   - Struktur tiket `server` + `/join map-roomId` + `boss/role needed` bisa diadaptasi secara **100% lokal tanpa backend** menjadi tombol **Copy LFG / SOS Callout** di panel `Party` GrimForge. Karena GrimForge sudah membaca server, map/room aktif, dan class yang dipakai dari Flash, teks ajakan siap tempel ke Discord/guild chat bisa terisi otomatis dalam 1 klik.

#### Abaikan (Tidak Cocok / Redundan)
1. **Seluruh arsitektur backend sosial (Nuxt, Prisma, Auth, Leaderboard, Guild Finder, AdSense):** Bertentangan dengan prinsip GrimForge sebagai aplikasi desktop lokal deterministik tanpa server/akun tambahan.
2. **Halaman `equipment-builder.vue` & `enhancements.vue`:** Keduanya hanya *mock UI* (`mockItems`, status `IN DEVELOPMENT`) tanpa data AQW nyata maupun logika kalkulasi — jauh di bawah kemampuan `Loadout` & `Audit` GrimForge yang sudah live.
3. **Tidak ada data katalog maupun kode protokol AQW.**

#### Catatan Integrasi Potensial
- **Prioritas rendah (bonus UX):** Bisa disisipkan kapan saja saat memoles `panels/party.rs` (~20 baris Rust, nol dependency, nol backend).

---

### #6 — `maxxcleiton/skua-bot-aqw-linux`

- **URL:** https://github.com/maxxcleiton/skua-bot-aqw-linux
- **Lisensi:** Tidak ada file lisensi di repo fork (`null`; upstream `auqw/Skua` umumnya GPL-3.0). Hanya digunakan sebagai **inspirasi konsep/UX** (tidak menyalin kode).
- **Stack:** C# / .NET WPF (salinan/fork pribadi **Skua**, penerus RBot) + script Wine/Linux (`build-linux.sh`, `run-linux.sh`) + folder `CustomScripts/` pribadi author.
- **Update Terakhir di GitHub:** 2026-12-15 (0 stars, 0 forks).
- **Ringkasan:** Salinan pribadi client bot Skua yang diadaptasi untuk jalan di Linux, berisi kode inti Skua (`Skua.Core`, `Skua.WPF`) serta kumpulan skrip farming/army pribadi author.

#### Ambil (Hanya Inspirasi Konsep / Pola Desain)
1. **Live Session Farming Telemetry (`Skua.Core/Scripts/ScriptBotStats.cs`) (`OSS-12`):**
   - Skua menyediakan counter sesi *real-time* (elapsed time, kills, quests completed, drops, deaths, relogins, serta free/used slot Inventory & Bank).
   - Di GrimForge (tanpa menyentuh upstream `bot/`), kita bisa membangun **Session Telemetry & ETA Tracker** bersih di `grimforge_core` + `grimforge_ui` dengan membandingkan snapshot awal vs snapshot terkini: hitung **Gold/jam**, **XP/jam**, **Rep/jam**, **laju drop item target + estimasi waktu selesai (ETA)**, serta peringatan saat slot Inventory hampir penuh.
2. **Konsep `ChooseBestGear` & `BuyOut` (dari `readme.md`):**
   - *ChooseBestGear* sudah diungguli oleh **Prepare & Equip Pipeline** GrimForge di v0.7 (yang bahkan sudah menyertakan Unbank + Auto-Enhance + Forge Protection).
   - Konsep *BuyOut* (beli semua item 0 AC / non-AC di sebuah shop) bisa dicatat sebagai referensi jauh, tapi tetap dibatasi oleh aturan protokol terverifikasi GrimForge.

#### Abaikan (Tidak Cocok / Berisiko)
1. **Seluruh codebase C# / .NET / WPF & Linux wrapper (`Skua.Core`, `Skua.WPF`, `build-linux.sh`, `run-linux.sh`):** Berbeda stack total dengan GrimForge (Rust + Ruffle + `egui`, Windows x64 Tier-1).
2. **Flash Call khusus SWF Skua (`GetAuraSnapshots`, `GetPlayerAura`, `GetAuraRuleStacks`):** Method tersebut hanya ada di SWF wrapper milik Skua, **tidak ada** di SWF upstream Grimlite-Ri/Ruffle yang dipakai GrimForge.
3. **Folder `CustomScripts/` pribadi author (army, scheduler systemd, & `CustomScripts/Accounts/`):** Berisi skrip pribadi/multi-account di luar cakupan GrimForge dan memuat data akun pribadi author (tidak diinspeksi/digunakan).
4. **Telemetry online (`DataCollectionSettings`):** Bertentangan dengan prinsip GrimForge yang 100% lokal & tanpa pelacakan eksternal.

#### Catatan Integrasi Potensial
- **`OSS-12` (Session Farming Telemetry & ETA):** Cukup simpan `session_baseline: Option<AccountSnapshot>` + timestamp di `GrimForgeShell` saat login/mulai sesi, lalu tambahkan fungsi murni `compute_session_deltas(baseline, current, elapsed_secs)` di `grimforge_core` untuk menampilkan Gold/hr, XP/hr, delta item yang dipantau, dan ETA di panel `Bot` atau header `Audit`.

---

### #7 — `YnneadAQW/YnneadAQW` (Direktori Proyek OpenAQW)

- **URL:** https://github.com/YnneadAQW/YnneadAQW
- **Lisensi:** Tidak ada (`null`)
- **Stack:** Repo profil GitHub (`README.md`, `cards.mjs`, `heatmap.mjs`) yang me-mirror aktivitas dari Forgejo mandiri `code.openaqw.com/OpenAQW`.
- **Update Terakhir di GitHub:** 2026-12-15.
- **Ringkasan:** Bukan repo aplikasi AQW langsung, melainkan halaman profil developer **Ynnead** (kontributor aktif perbaikan AQW di **Ruffle** dan pembuat *AQ Closet* / *AQ Designer*). Mayoritas proyeknya di-host di `code.openaqw.com/OpenAQW/` *(situs tersebut diproteksi gerbang anti-bot Anubis proof-of-work, sehingga tidak di-fetch otomatis).*

#### Proyek Menarik yang Ditautkan (Referensi Ekosistem)
- **`OpenAQW/ruffle-upstream` & `OpenAQW/aqw-ruffle-patches` (Rust / Markdown):** Catatan kompatibilitas AQW di Ruffle & patch yang dikirim ke upstream Ruffle. Berguna sebagai **referensi pemantauan bug Ruffle** bila suatu saat muncul kendala rendering/Flash di GrimForge *(tetap patuh guardrail: `ruffle/` di GrimForge read-only — tidak mem-patch `ruffle/` lokal, hanya menunggu/memantau upstream Ruffle & Grimlite-Ri).*
- **`OpenAQW/aq-closet` & `OpenAQW/aq-designer`:** Outfit & house builder berbasis aset Flash (ekosistem kosmetik, di luar fokus progresi GrimForge).
- **`OpenAQW/visual-search` & `OpenAQW/charbot-core`:** Pencarian visual item berbasis CLIP & encoder render karakter (Python, di luar cakupan native desktop GrimForge).
- **Fork GitHub lain di akun ini:** `aqw-lodestar` (sudah dianalisis pada Entry #3) dan `SojaIntegral/AQWHelper` (GPL-3.0).

#### Ambil
- **Tidak ada kode/data langsung dari repo profil ini.** Cukup dicatat sebagai **bookmark referensi pemantauan kompatibilitas Ruffle–AQW** (`ruffle-upstream` / `aqw-ruffle-patches`).

#### Abaikan
- Seluruh kode generator heatmap/kartu profil (`heatmap.mjs`, `cards.mjs`).
- Patch Ruffle lokal langsung ke folder `ruffle/` (melanggar aturan **Upstream Isolation** di [AGENTS.md](../../AGENTS.md)).
- Proyek kosmetik/ML berat (`aq-closet`, `aq-designer`, `visual-search`).

---

### #8 — `Shell1010/aqw-utils` ⭐ HIGH VALUE (MIT)

- **URL:** https://github.com/Shell1010/aqw-utils
- **Lisensi:** MIT License
- **Stack:** Python 3.11 + Scapy/Npcap + Curses TUI (oleh author yang sama dengan **AQW Hub**, update terakhir 2025-01-12, 5 stars).
- **Ringkasan:** Aplikasi TUI pasif (*non-bot*) yang memantau paket TCP server AQW untuk menghitung laju farming (*Gold/XP/Rep/hr*, *Kills*, *Drops*), mengestimasi *drop rate* empiris + jumlah kill untuk 90% peluang drop berikutnya, serta membaca data mentah skill/pasif class (`sAct`, `stu`).

#### Ambil (Berguna untuk GrimForge)
1. **Skema Paket JSON Server AQW (`src/packet_capture.py`) — meng-upgrade `OSS-12` & `OSS-13`:**
   - Memetakan tipe paket JSON AQW yang sangat bersih untuk telemetri real-time:
     - `addGoldExp` → `intGold`, `intExp`, `iRep`, `typ` (`"m"` = monster death / kill!).
     - `dropItem` → `items[<id>]` berisi `sName` & `iQty` setiap kali item drop.
     - `addItem`, `sAct` (skill & passive coefficients), `stu` (stat update), `aura+p`, `ct` (combat).
   - **Keunggulan GrimForge:** GrimForge **tidak butuh Npcap/Scapy** maupun daftar IP server hardcoded — kita bisa langsung membaca paket masuk dari aliran Flash/packet bridge lokal yang sudah ada!
2. **Rumus Resource Monitor & Drop-Rate Estimator (`src/pages/drops.py`) — meng-upgrade `OSS-12`:**
   - Menghitung `drops_per_hour`, `gold/hr`, `xp/hr`, `rep/hr` secara presisi per event kill/drop (bukan sekadar polling snapshot).
   - **Empirical Drop Rate** (`drop_count / kills`) + **Estimasi Next Drop 90% CDF Geometrik**: $\lceil \ln(1 - 0.9) / \ln(1 - p) \rceil$ (pure Rust ~5 baris di `grimforge_core`, nol dependency `scipy`/`numpy`).
   - **Inactivity expiry (`rates_expiry`, `drops_expiry`):** Otomatis mereset jendela laju saat pemain AFK/diam agar metrik Gold/hr & drop rate tidak bias.
3. **Referensi Lanjutan:** README menautkan `Shell1010/aqw-calc` (kalkulator damage AQW) jika suatu saat ingin meriset rumus DPS.

#### Abaikan (Tidak Cocok / Berisiko)
1. **Scapy + Npcap TCP packet sniffing (`src/packet_capture.py`) & daftar IP server hardcoded (`servers.json`):** Berisiko cepat basi (IP server bisa berubah) dan butuh driver admin Npcap — GrimForge sudah punya akses langsung ke stream paket Flash lokal.
2. **Dependency Python berat (`scipy`, `numpy`, `curses`):** Seluruh statistik/CDF dapat dihitung murni dengan `f64::ln()` bawaan stdlib Rust di `grimforge_core`.
3. **TUI Curses (`src/ui/box.py`, `src/pages/*.py`):** GrimForge memakai native `egui`.

#### Catatan Integrasi Potensial
- **Upgrade `OSS-12`:** Tambahkan struct murni `SessionMonitor` di `grimforge_core` yang menerima event terstruktur (`KillGoldExp`, `ItemDropped`, `InventoryDelta`) + timestamp → tampilkan **Live Farm Monitor** (*Gold/hr, XP/hr, Rep/hr, Kills/min, Empirical Drop Rate & Kills-to-90%*) di panel `Bot` / `Tools` tanpa butuh Npcap.
- **Dokumentasi (`OSS-13`):** Tambahkan ringkasan tipe paket JSON (`addGoldExp`, `dropItem`, `sAct`, `stu`) ke [aqw-mechanics.md](aqw-mechanics.md) setelah diverifikasi pada stream packet log lokal GrimForge.

---

### #9 — `UnknownSecurity/grimoire-exodus` ⭐ HIGH VALUE (CC0-1.0 Public Domain)

- **URL:** https://github.com/UnknownSecurity/grimoire-exodus
- **Lisensi:** **CC0-1.0 Universal (Public Domain)** *(catatan: runtime pihak ketiga seperti Clean Flash.ocx / WiX di luar CC0 dan tidak kita pakai).*
- **Stack:** C# / .NET Desktop (fork modern dan aktif dari **Grimlite Rev**, v1.7.0 stabil / v1.8.0 pre-release, update terakhir 2026-11-07, 12 stars, 2 forks).
- **Ringkasan:** Klien otomasi AQW modern dari keluarga yang sama dengan fondasi GrimForge (`.gbot` / Grimlite Rev). Sangat matang dalam urusan UX aplikasi desktop Windows: *Precision Fast Travel* (map + cell + pad + private toggle), *Quick Load* `.gbot` searchable, *Unclean-Exit Recovery*, *In-App Release Updater* berverifikasi SHA-256, toast notifikasi, serta live Cell/Pad controls.

#### Ambil (Berguna untuk GrimForge)
1. **Precision Fast Travel: Map + Cell + Pad + Private Room Toggle (`app/Grimoire.UI/Travel.cs`) (`OSS-14`):**
   - `Travel.cs` memetakan tujuan populer hingga level **Cell & Pad** spesifik (bukan hanya `/join <map>`):
     - `tercessuinotlim` → `Twins/Left`, `Taro/Left`, `Swindle/Left`, `Boss2/Right`, `m4/Top`, `m5/Top`, `m12/Top`
     - `icestormarena` → `r3c/Top`, `escherion` → `Boss/Left`, `underworld` → `s1/Left`, `doomvault` → `r5/Left`, `doomvaultb` → `r26/Left`, `timeinn` → `r3/Bottom`, `classhall` → `r4/Right`
   - Plus toggle **Private Room** (otomatis tempel nomor room privat). Sangat pas meng-upgrade fitur **Quick Jumps** di `Tools` GrimForge!
2. **Searchable `.gbot` Quick-Load Picker & Crash Recovery (`README.md`) (`OSS-15`):**
   - Menggabungkan koleksi `.gbot` bawaan + folder `.gbot` lokal milik user dalam 1 dropdown/daftar *searchable* agar tidak perlu buka File Explorer berulang kali.
   - Menyimpan state recovery bot terakhir secara terpisah (tidak memodifikasi file `.gbot`) dan menawarkan *reload for review* (tanpa auto-start) jika aplikasi tertutup mendadak.
3. **In-App GitHub Release Update Notifier + SHA-256 Check (`README.md`) (`OSS-16`):**
   - Pola rilis desktop yang sangat profesional: cek rilis resmi GitHub secara non-blocking, tampilkan badge di rail jika ada versi baru, dan verifikasi SHA-256 digest sebelum download/replace.
4. **Toast Feedback & Runtime Status Pill (`docs/releases/v1.7.0.md`) (`OSS-17`):**
   - Feedback visual ringkas (toast non-blocking) saat aksi Equip/Auto-Enhance/Option/Bot berubah + tampilan `cell / pad` aktif yang selalu mudah dilihat.
5. **Konsep In-Game Chat Slash Shortcuts (`app/Grimoire.Tools/ChatCommand.cs`):**
   - Referensi daftar perintah utilitas cepat (`/wiki`, `/charpage`, `/fps`, `/mute`, `/relogin`, `/pickdrop`, `/rejectdrop`) jika suatu saat ingin menambahkan *Command Palette* cepat di `grimforge_ui`.

#### Abaikan (Tidak Cocok / Berisiko)
1. **Flash.ocx (Clean Flash ActiveX 34.0.0.376), WebView2, & C#/.NET WinForms/WPF:** GrimForge adalah aplikasi **native Rust + embedded Ruffle + `egui`** — tidak menggunakan ActiveX Flash.ocx maupun runtime .NET/WebView2.
2. **Account Vault / Penyimpanan Password Terenkripsi (`AccountVault.cs`):** GrimForge sengaja menjaga prinsip *zero credential storage* ([ADR-0003](../adr/0003-public-safe-account-isolation.md)) agar aman dan publik-safe; jangan menambahkan penyimpan password kecuali user secara eksplisit meminta dengan desain keamanan penuh.
3. **Perubahan engine Ruffle / `KillFor` di layer `bot/` atau `ruffle/`:** Catatan perbaikan Ruffle di v1.8.0 hanya untuk referensi diagnostik; folder `ruffle/` & `bot/` GrimForge tetap **read-only upstream** (`Froztt13/Grimlite-Ri`).
4. **WiX MSI Installer & Multi-client IPC Windows:** Belum prioritas dibanding portable `.exe` tunggal GrimForge yang sudah ringan.

#### Catatan Integrasi Potensial
- **`OSS-14` (Quick Win):** Tambahkan daftar tujuan `FastTravelDestination { label, category, map, cell, pad }` ke `data/` (atau modul `tools.rs`) + checkbox `Private (-9999)` → setelah `/join`, panggil jump cell/pad yang sudah ada di `FlashBridge`.
- **`OSS-15` & `OSS-17`:** Tambahkan folder scan `.gbot` lokal di `panels/bot_panel.rs` dan sistem toast ringan (`VecDeque<ToastMessage>`) di `GrimForgeShell` (`grimforge_ui/src/lib.rs`) tanpa crate baru.

---

### #10 — `rodit/RBot` (Legacy / Superseded by Skua)

- **URL:** https://github.com/rodit/RBot
- **Lisensi:** Tidak ada (`null`)
- **Stack:** C# / .NET WinForms + Flash ActiveX + ActionScript SWF (`RBot/ActionScript/`) + WinINet proxy hook (`PatchProxy`).
- **Update Terakhir di GitHub:** 2022-12-08 (18 stars, 23 forks) — sudah tidak dirawat dan secara resmi digantikan oleh **Skua**.
- **Ringkasan:** Klien bot scriptable AQW legendaris yang menjadi cikal bakal Skua (memiliki `BotConverters/Grimoire`, `Skills/UseRules` berbasis HP/MP, `ShopCache`, `Cosmetics`, dan `PatchProxy`).

#### Ambil
- **Tidak ada item backlog baru.** Seluruh gagasan bergunanya (skill rules berbasis HP/MP, session telemetry, cache shop, konversi `.gbot`) sudah lebih modern dan jauh terlampaui oleh GrimForge v0.7, `grimoire-exodus` (#9), `aqw-utils` (#8), dan `skua` (#6).

#### Abaikan
- **Seluruh codebase legacy (2022):** Tidak berlisensi terbuka, berbasis Flash ActiveX + WinINet proxy hook + ActionScript injector yang tidak kompatibel dengan arsitektur native Rust + Ruffle GrimForge.

---

### #11 — `GentleGanku/GrimliteRev` ⭐ HIGH REFERENCE VALUE (CC0-1.0)

- **URL:** https://github.com/GentleGanku/GrimliteRev
- **Lisensi:** **CC0-1.0 Universal (Public Domain)**
- **Stack:** C# / .NET Framework 4.8 WinForms + Clean Flash ActiveX + **ActionScript 3 SWF Bridge (`game-client/grimoire/`)** + Astro Docs + Cloudflare Worker.
- **Update Terakhir di GitHub:** 2026-11-08 (v1.4.0, 69 stars, 25 forks) — aktif kembali pasca *AQW Game Release 9 Oktober 2026*.
- **Ringkasan:** Repo resmi **Grimlite Rev** (nenek moyang langsung keluarga `.gbot`, `Grimlite-Ri`, dan `grimoire-exodus`). Nilai tertingginya untuk GrimForge bukan pada aplikasi C#-nya, melainkan pada **kode sumber ActionScript 3 (`game-client/grimoire/game/*.as`)** yang mendokumentasikan objek internal Flash AQW secara bersih dan terbuka.

#### Ambil (Berguna untuk GrimForge)
1. **Referensi Bersih ActionScript 3 Objek Flash AQW (`game-client/grimoire/game/*.as`) — meng-upgrade `OSS-13`:**
   - File `Shop.as`, `Bank.as`, `Aura.as`, `Player.as`, `Quest.as`, `World.as`, `DropStack.as`, `Setting.as` adalah referensi *public domain* yang sangat jelas untuk struktur objek Flash internal AQW (`game.world.*`, format `sendXtMessage`, pitfall perbandingan `aura.val` angka vs string `"9" > "10"`, struktur `shopinfo`, dll.).
   - Berguna untuk memvalidasi query `FlashBridge` (`grimforge_ui/src/bridge.rs`) & memperkaya [aqw-mechanics.md](aqw-mechanics.md).
2. **Catatan Kompatibilitas Pasca Update AQW 9 Oktober 2026 (`changelog/v1-4-0.md`):**
   - Menjelaskan fitur-fitur lama yang memang sudah usang/patah di sisi game (mis. *Provoke Monsters in Map* → pindah ke cell provoke, *Hide Players in Yulgar*, *Auto-save State*) serta edge case *post-login bank load* & modal konfirmasi *Buy Item*.
3. **Konsep Zen / Camouflage Toggle (`Ctrl+F12`) (`OSS-18`):**
   - Ide menyembunyikan chrome UI companion secara instan lewat 1 shortcut keyboard — di GrimForge bisa diadaptasi menjadi **Zen / Fullscreen-Canvas Toggle** (menyembunyikan Left Rail + Drawer untuk gameplay manual bersih atau screenshot/stream).
4. **UX Detail dari Commit v1.4.0:**
   - Memisahkan dengan tegas *global client options* vs *bot-specific options*, serta men-disable tombol paket saat belum siap dieksekusi (*"enable packet tool buttons only when they can act"*).

#### Abaikan (Tidak Cocok / Berisiko)
1. **Aplikasi C# / .NET Framework 4.8 WinForms & Clean Flash ActiveX (`app/`):** Stack lama berbasis ActiveX; GrimForge memakai Rust + Ruffle + `egui`.
2. **Binary `MaidRemake_5.5.3.dll`:** Binary plugin Windows tertutup untuk C# Grimlite Rev; GrimForge sudah memakai Maid native Rust upstream `grimlite_bot`.
3. **Cloudflare Worker analytics (`worker/`) & Astro docs site (`docs/`):** Khusus pelacakan unduhan & situs rilis Grimlite Rev.

#### Catatan Integrasi Potensial
- **`OSS-13`:** Gunakan `game-client/grimoire/game/*.as` sebagai rujukan saat mendokumentasikan struktur `world.*` & `%xt%` di [aqw-mechanics.md](aqw-mechanics.md) (tetap diverifikasi live di Ruffle GrimForge sebelum dipakai di fitur produksi).
- **`OSS-18`:** Tambah state `zen_mode: bool` + shortcut keyboard di `GrimForgeShell` (`grimforge_ui/src/lib.rs`) agar rail & sidebar bisa disembunyikan 1 tombol.

---

### #12 — `SomeOnlyClub` (`someonlyclub.pages.dev`) ⚠️ CAUTION / CLOSED SOURCE

- **URL:** https://someonlyclub.pages.dev/
- **Lisensi:** **Tidak ada (Closed-source static Nuxt web app — tidak ada repo GitHub publik).**
- **Status:** `Evaluated (Caution)` — hanya layak sebagai **referensi pengecekan manual & inspirasi fitur**, **JANGAN** scrape/bundel datanya, **JANGAN** unduh plugin `.dll` via shortlink, dan **JANGAN** gunakan form `/aqw/login`.
- **Ringkasan:** Situs direktori komunitas AQW yang memuat tabel pencarian **Quest ID (1–11,000)**, **Shop ID (290 shop + Item/ShopItem ID)**, **IoDA Top 300 Picks**, tabel **Alchemy (137) & Spellcraft (60)**, arsip **588 `.gbot`**, dan 34 plugin C# Grimoire.

#### Red Flags Keamanan & Guardrail (Wajib Diwaspadai)
1. **Form Login AQW Pihak Ketiga (`/aqw/login`):** Meminta username & password AQW di situs eksternal — risiko tinggi kompromi akun. **Jangan pernah dipakai.**
2. **Shortlink Iklan Agresif:** Banyak tombol unduhan plugin/quest/daily melewati `ouo.io` dan Linkvertise (`link-hub.net`, `link-center.net`, dll.) yang rawan iklan menipu/downloader berbahaya.
3. **Plugin `.dll` Tak Terverifikasi & Jual Beli Akun (`/shop/`):** Berisi plugin exploit (shop hack / map bypass) dalam bentuk `.dll` tanpa source code serta halaman jual akun — risiko malware & ban akun.
4. **Tidak Open-Source & Bukan Sumber `verified: true`:** Tidak ada lisensi terbuka, dan ID protokol dari situs web tetap wajib diverifikasi live-dump Flash sesuai [AGENTS.md](../../AGENTS.md).

#### Ambil (Inspirasi Fitur Bernilai Tinggi — Dibangun Native & Clean-Room di GrimForge)
1. **In-App Searchable Quest & Shop ID Advisory Lookup (`OSS-19`):**
   - Salah satu alasan utama situs ini populer bagi user awam adalah kemudahan mencari `Quest ID` & `Shop ID`. GrimForge bisa menyediakan lookup terkurasi langsung di dalam app (dengan label jelas `Advisory` vs `Live-Verified` sesuai guardrail `AGENTS.md`) + tombol 1-klik *Load Shop / Accept Quest / Copy ID*.
2. **User-Friendly Packet Presets di Panel `Packets` (`OSS-20`):**
   - User awam jauh lebih terbantu memilih preset bernama manusiawi (mis. *Alchemy / Spellcraft crafting recipes*, *Load Shop*) dibanding mengetik string `%xt%zm%...` mentah. *(Dibatasi hanya pada paket QoL/crafting normal, bukan exploit).*
3. **Live Protocol Recorder — terinspirasi Plugin #31 *"Shop Code Recorder"* (`OSS-21`):**
   - Ide paling strategis untuk arsitektur GrimForge: otomatis merekam `ShopID`, `ItemID`, `ShopItemID`, `EnhPatternID`, `ProcID`, dan `QuestID` dari live Flash memory saat user membuka shop/quest di dalam game → menghasilkan bukti **live-dump sah** untuk menaikkan status katalog menjadi `verified: true` tanpa pernah menebak ID!
4. **Actionable Daily Hub + 1-Klik Generate Daily `.gbot` (`OSS-22`):**
   - Memperluas [data/dailies-weeklies.json](../../../data/dailies-weeklies.json) dengan daily inti yang populer di `/aqw/daily` (*Elders' Blood*, *Dage's Scroll Fragment*, *Shadow Shroud*, *Crypto Token*, *C-Armor Token*, *Friendship NPCs*) lengkap dengan tombol **1-Klik Build Daily `.gbot`** yang otomatis melewati daily yang sudah selesai/owned.
5. **Categorized Built-In Mission Library (`OSS-23`):**
   - Pola pengelompokan `/aqw/collection` (587 `.gbot` lintas *Classes, Endgame/Nulgath/Legion, Reputation, Storylines, Ultras, Dailies, Seasonal*) cocok dipakai untuk merapikan & memperluas `data/missions/*.json` kita. Keunggulan GrimForge: `.gbot` di-compile secara adaptif (bersih, tanpa duplikat/hardcoded room, langsung menyesuaikan class & boost akun, tanpa perlu unduh dari CDN eksternal).
6. **Poles IoDA Advisor ([data/ioda-picks.json](../../../data/ioda-picks.json)):**
   - Memperkaya daftar rekomendasi IoDA populer yang otomatis menyaring item yang sudah dimiliki akun live (100% lokal di GrimForge).

#### Abaikan / Tolak Total
1. **Plugin Exploit & Ban-Risk (dari daftar 34 plugin `/aqw/plugin`):** *Shop Hack Buy All*, *Concert VIP / Dragon Road / GrimTea / HighSeas / Revenant Map Bypass*, *Membership Bypass*, *Client Side Moderator Hack*, *Login Bypass Disconnect Timer*, *Monster Hunter Rep / Prison XP Packet Spammer*. Semua ini berisiko ban permanen dan melanggar prinsip aman GrimForge.
2. **Binary `.dll` Pihak Ketiga, Shortlink `ouo.io`/Linkvertise, & Form `/aqw/login`:** Risiko malware/phishing dan tidak kompatibel dengan Rust native GrimForge.
3. **Scraping/Mirroring Mentah Situs Closed-Source:** Tidak memiliki lisensi terbuka; data & `.gbot` GrimForge harus dibangun bersih (*clean-room* + verifikasi live-dump dari `OSS-21`).

---

### #13 — `Purn's Shop` (`olshopin.com/t/Purns-shop/`) ⭐ 2026 DEMAND & META MAP

- **URL:** https://olshopin.com/t/Purns-shop/
- **Lisensi:** Tidak ada (etalse jasa publik — digunakan murni sebagai **riset pasar & cek kelengkapan daftar grind AQW 2026**, tanpa menyalin konten/harga/kontak dan tanpa dukungan RMT/joki).
- **Ringkasan:** Katalog 33 kategori jasa grind AQW yang mencerminkan secara langsung **item, class, Forge, Ultra, faction, dan resource apa saja yang paling sulit & paling dicari pemain AQW di tahun 2026**.

#### Ambil (Peta Gap Katalog 2026 & Prioritas Misi GrimForge)
1. **Temuan Gap Nyata di `data/*.json` GrimForge (`OSS-09` Upgraded):**
   - **Class Endgame Baru (belum ada di [data/classes.json](../../../data/classes.json)):** *Hollowborn Vindicator (HBV)*, *Lich*, *Debris HighLord (DHL)*, *King's Echo (KE)*, *Scion of Flames*, *Master Martial Artist*, *Glaceran Warlord / Dark Glaceran Warlord*, serta alias *Chrono ShadowSlayer* (saat ini baru `Chrono ShadowHunter`).
   - **Forge Enhancement ke-19 (belum ada di [data/enhancements.json](../../../data/enhancements.json)):** **Acheron** (Weapon Forge).
   - **Ultra Boss & Weekly Endgame Baru (belum ada di [data/ultras.json](../../../data/ultras.json)):** **Gramiel the Graceful** (*Insignia x5* — selaras dengan chart `gramiel.json` di `aqw-lodestar` #3!), **Star of the Empyrean**, & **Eclipse Ascension**.
   - **Faction Reputation Penting (belum ada di [data/factions.json](../../../data/factions.json)):** **Grimskull Trolling**, **Hollowborn**, **Yew Mountains**, **Loremaster**, **Chronospan**, **Somnia**, **Monster Hunter** (katalog jasa mencakup 44 faction total).
   - **Boosted / Endgame Gear Terlewat (di [data/boost-ladder.json](../../../data/boost-ladder.json)):** *Head of the Legion Beast* (helm boost), *Fire Champion Armor* (+50% Dragonkin), *Nightmare Carnax's Guardians*, *Malgor's ShadowFlame Blade* (+51% all), *Empowered Caladbolg / Bloodletter / Ungodly Reavers / Overfiend Blade*, *Necrotic Blade of Doom*, *Eclipse Ascension*, *Enchanted Nulgath Nation House*.
2. **Month-Aware Seasonal Grind Reminders (`OSS-24`):**
   - Katalog `seasonal` merangkum jadwal musiman paling bernilai: **Maret** (*Shogun Paragon Pet*, *Badge Victor*), **Mei** (*Dark Lord*), **Juni** (*Burning Sword of Doom*), **September** (*Polly Roger*, *Celestial Pirate Commander*, *Higure*), **Desember** (*Frostval Barbarian*, *World Savior*).
   - GrimForge bisa otomatis memunculkan pengingat musiman di `Audit` sesuai bulan berjalan jika akun belum memiliki item tersebut (100% lokal, nol API).
3. **Validasi Prioritas Consumables & Misi (`OSS-07`, `OSS-22`, `OSS-23`):**
   - Kategori `misc items` & `paket` mengonfirmasi demand tinggi untuk *Scroll of Enrage x1000*, *Super-Fan Swag Token A (member/non-member)*, *Legion Token (Pet vs UC)*, *Perfect Orochi Scales*, *Archfiend Essence Fragment*, serta tangga paket **Pemula** (`AP + BBoA`) → **Menengah** (`LR + Exalted Apotheosis`) → **Endgame** (`VHL + All Forge + SDKA/NSoD + RGoW`).

#### Abaikan
- Seluruh layanan RMT/joki, harga, top-up AC/Member/HeroMart, verify shop pihak ketiga, dan kontak toko (di luar ruang lingkup GrimForge).

---

### #14 — `K-Shop` (`worder.freekasir.com/kshop`) ⭐ PREREQUISITE DEPENDENCY GRAPH

- **URL:** https://worder.freekasir.com/kshop
- **Lisensi:** Tidak ada (katalog jasa publik — dipakai murni sebagai **referensi peta prasyarat & grind AQW 2026**, tanpa harga/kontak/RMT).
- **Ringkasan:** Katalog 142 produk across 8 kategori (`Epic Badge`, `Battle Badge`, `Forge Ench`, `Class non Badge`, `Item non Badge`, `Misc Item`, `Artix Point`, `Heromart`). Keunggulan uniknya dibanding katalog lain: **hampir setiap item menuliskan syarat/prasyarat (*dependency*) secara eksplisit** — mulai dari batas Level, Storyline, Rep Rank, hingga Class/Item pendahulu!

#### Ambil (Pohon Prasyarat Nyata & Tambahan Meta 2026)
1. **Tambahan Class Endgame Baru (`OSS-09` Upgraded):**
   - **`Sovereign of Storms`** (belum muncul di katalog sebelumnya!) → syarat: *Story Iona + Arcana Invoker Class*.
2. **Peta Prasyarat Terstruktur untuk `OSS-25` (Endgame Dependency Tree Resolver):**
   - **Forge Enhancements:**
     - Base Helm/Cape (`Lv 30`), Base Weapon (`Lv 35`), *Lacerate* (`Lv 40`), *Smite* / *Praxis* (`Lv 60`), Helm Forge *Vim/Examen/Anima/Pneuma* (`Lv 70`), Cape Forge *Absolution/Penitence/Lament/Vainglory* (`Lv 90`; *Avarice* + *Legioner*).
     - *Valiance* (`Lv 100 + LOO + DoT + Drakath Armor`), *Elysium* (`Lv 100 + Awescended`), *Arcana's Concerto* (`Lv 100 + Darkon Story`), *Dauntless* (`Lv 100 + Malgor Story + LR/AP/LOO`), *Ravenous* (`Lv 100 + VHL`), *Acheron* (`Dark Box + Dark Key`).
   - **Endgame Classes:**
     - *Lich* (`Grimskull Trolling Rep 10`), *Scion of Flames* (`Story Rubedo + Pyromancer + Embersea Rep 10`), *Sovereign of Storms* (`Story Iona + Arcana Invoker`), *King's Echo* (`13 Chaos Lords + Coldthunder + Lynaria Story`), *Hollowborn Vindicator* (`Story Gramiel`), *Kathool Adept* (`Age of Ruin: Sea Story`), *Arcana Invoker* (`Darkon Story`), *Chaos Avenger* (`Drakath Armor`).
   - **Endgame Gear & +51% Weapons:**
     - *Radiant Goddess of War* (`Hollowborn Paladin + Hollowborn DoomKnight/Doomblade + Awescended`), *Hollowborn DoomKnight* (`SDKA + NSoD`), *Hollowborn Paladin / Envoy of Chaos / Awescended* (`Drakath Armor`), *Sin of the Underworld* (`Legioner + Awe + AP/LOO`), *Empowered Higure* (`Higure TLaPD + AP/SC/LOO`), *Empowered Prismatic Manslayer(s)* (`Taro's Prismatic Manslayer(s) + AP/LR/LOO`).
   - **Ultra Boss Story Unlocks:**
     - *Champion Drakath* (`13 Chaos Lords`), *Ultra Darkon / Drago* (`Darkon Story`), *Ultra Speaker* (`Malgor Story`), *Ultra Gramiel* (`Gramiel Story`), *Ultra Dage* (`Blade of Awe + Ultra Dage Story`).
3. **Badge Challenge Endgame:** Mengonfirmasi *Infernal Champion* & *SkullCrusher* sebagai target post-endgame (butuh All Forge + VHL + VDK + CAv/DoT).

#### Abaikan
- Seluruh harga jasa, RMT, top-up Artix Point, HeroMart, dan informasi kontak toko.

---

### #15 — `aq.com/lore/` (Official AQW Lorepedia — Artix Entertainment)

- **URL:** https://www.aq.com/lore/
- **Lisensi:** Dokumentasi resmi Artix Entertainment (sumber *ground truth* mekanik game; ditulis ulang sebagai fakta/parameter di GrimForge).
- **Status Kesegaran:** Sebagian besar halaman membeku di era ~2012–2023 (`/lore/Classes` berhenti di 63 class lama, belum ada Ultra Boss, belum ada storyline 2025–2026, dan halaman Forge Helm belum memasukkan `Anima/Examen/Pneuma/Vim/Hearty`). **Namun 3 halaman mekaniknya tetap sangat otoritatif.**

#### Ambil (Validasi Rumus Solver, Angka Proc Resmi, & Urutan Storyline)
1. **Aturan Resmi Boost & Damage Stacking (`/Lore/Guides/AQWBoosts`):**
   - **Cross-category multiply:** `Server × Consumable × Item` (mis. `2× × 2× × 1.25× = 5×`).
   - **Same-category:** hanya **1 item boost tertinggi per tipe** yang berlaku (tidak additive).
   - **8 tipe damage boost resmi:** `All`, `Dragonkin`, `Undead`, `Chaos`, `Elemental`, `Human`, **`Orc`**, **`Drakath`** — semua tipe yang berlaku **dikalikan** (`All × Race`). *(Perlu cek apakah `Orc` & `Drakath` sudah ikut di-parse di `grimforge_core`!)*
   - **Direct damage only:** Damage boost berlaku untuk direct damage, heal, & self-damage, **TIDAK berlaku untuk DoT/HoT** (penting untuk Codex & tip class berbasis DoT).
   - **Gold Cap resmi:** `100,000,000` (item Gold boost tidak berlaku saat menjual item).
2. **Angka Resmi Trait Awe & Forge (`/Lore/Guides/EnhancementTraits`):**
   - Spesifikasi proc/cooldown/efek resmi untuk 5 Awe (`Spiral Carve`, `Awe Blast`, `Mana Vamp`, `Health Vamp`, `Powerword Die`), 9 Forge Weapon (`Lacerate`, `Smite`, `Praxis`, **`Acheron`**, `Valiance`, `Elysium`, `Arcana's Concerto`, `Dauntless`, `Ravenous`), dan 5 Forge Cape (`Absolution`, `Vainglory`, `Avarice`, `Penitence`, `Lament`) — bagus untuk tooltip detail di panel `Loadout` & `Options -> GrimForge` (`OSS-09`).
3. **Urutan `/join` Storyline Resmi (`/Lore/Guides/ShadowsOfWarSaga`, `/lore/guides/Chaoslordguide`):**
   - Urutan resmi 13 bab **Shadows of War (Malgor Saga)** dari `/join shadowwar` sampai `/join ruinedcrown`, serta **13 Lords of Chaos** — langsung memperkaya langkah `/join` untuk prasyarat `Malgor Story` (*Dauntless*/*Ultra Speaker*) dan `13 Chaos Lords` (*Valiance*/*Drakath*/*DoT*/*LOO*) pada **`OSS-25`**.

#### Abaikan
- Halaman `/lore/Classes` (hanya 63 class lawas, tidak memuat class meta modern).
- Halaman legacy era Flash (`Enable Flash`, `Cookies`, `Cache Help`, `StorylineGuide` lama yang tidak terupdate).
- Tidak ada API/JSON publik maupun kalkulator bawaan.

---

### #16 — `Solaris AQW` (`solarisaqw.lol/guides`) ⭐ META DES 2026 & UX BENCHMARK

- **URL:** https://solarisaqw.lol/guides
- **Lisensi:** **Tidak ada (`© SOLARIS GUILD`, tidak ada repo GitHub publik).** Hanya untuk referensi fakta meta & inspirasi UX secara *clean-room* ([ADR-0004](../adr/0004-data-driven-clean-room-catalog.md)); **DILARANG scrape `/api/guides` atau menyalin teks panduan mereka.**
- **Update Terakhir:** Aktif diperbarui hingga **14 Desember 2026** (314 panduan dalam 20 kategori).
- **Ringkasan:** Perpustakaan panduan guild AQW paling segar dan terstruktur rapi di akhir 2026 — mencakup 72 class bertag multi-role (`Solo`, `Farming`, `Support`, `Ultras`), 8 Ultra Weeklies, 17 Ultra Dailies, 22 Forge Enhancements, 54 Boost Weapons (`22` senjata +51%, `32` senjata +75%), 52 Reputations, serta panduan pemula (*Let's Start Fresh*, *Acronyms*, *Potions*, *Dailies List*). Tidak memiliki kalkulator interaktif atau koneksi in-game.

#### Ambil (Validasi Meta Desember 2026 & Inspirasi UX)
1. **Live AQW Server-Time (EST) Daily & Weekly Reset Countdown (`OSS-26`):**
   - Menampilkan hitung mundur menuju **Daily Reset (`00:00 EST`)** dan **Weekly Reset (`Jumat 00:00 EST`)** di atas daftar panduan.
   - Di GrimForge ini 100% lokal (matematika waktu di `grimforge_core`, nol API!) dan langsung berpasangan dengan checklist Dailies & Ultra Weeklies di `Audit` / `Party`.
2. **Validasi Meta Akhir 2026 (`OSS-09` Upgraded):**
   - Menambahkan class meta yang terlewat: **`Phantom Chronomancer`** (`Support, Ultras`), plus mengonfirmasi tag peran untuk `King's Echo [Ultras]`, `Sovereign of Storms [Farming]`, `Hollowborn Vindicator [Ultras]`, `Lich [Farming, Solo]`, `Chrono ShadowHunter [Farming, Solo, Ultras]`.
   - Mengonfirmasi **8 Ultra Weeklies** (termasuk **`Ultra Gramiel`** & **`GrimChallenge`**) dan **17 Ultra Dailies** (termasuk **`TempleShrine`**, **`AstralShrine`**, **`KathoolDepths`**, **`Apex Azalith`**, **`Chaos Kraken`**, **`VoidNerfKitten`**).
   - Mengonfirmasi total **22 Forge Enhancements** (`Base Forge` + 9 Weapon termasuk `Acheron`, 5 Helm, 5 Cape) & plafon boost damage (`51% All × 50% Race = +126.5%`; `35% All Armor × 75% Racial = +136.25%`).
3. **UX Pemula yang Ramah (`OSS-26` & Codex):**
   - Bar progresi level visual (`Lv 1 → 50 → 75 → 85 → 100`) & panduan **AQW Acronyms** (*LOO, AP, SC, VDK, CAv, AI, KE, HBV, PCM, CSS, RGoW, NSoD, BLoD, SDKA, EA*) — sangat pas dijadikan bab mini di **GrimForge Codex**.

#### Abaikan
- Scraping/embedding `/api/guides` maupun teks `.txt` panduan milik Solaris Guild (hak cipta tertutup).
- Fitur rekrutmen guild, Discord bot/ticketing, dan link YouTube video proxy.

---

### #17 — `AQWG` (`sites.google.com/view/aqwg-net`)

- **URL:** https://sites.google.com/view/aqwg-net/home
- **Lisensi:** **Tidak ada lisensi terbuka (situs komunitas Google Sites).** Hanya digunakan sebagai referensi fakta *evergreen* secara *clean-room* ([ADR-0004](../adr/0004-data-driven-clean-room-catalog.md)); **DILARANG menyalin prosa/gambar mentah.**
- **Status:** `Evaluated (Evergreen Reference Only — Stale Meta)`
- **Update Terakhir:** Konten terakhir diperbarui **Mei 2023** (hanya ada pengumuman pergantian admin pada **16 Juni 2024**).
- **Ringkasan:** Arsip panduan klasik AQW (171 path unik) yang sangat rapi untuk referensi *evergreen*, namun **sudah usang** untuk meta kelas, Forge, dan Ultra Boss modern (berhenti di `ArchMage`, 17 Forge tanpa `Hearty`/`Ravenous`, tanpa `Ultra Speaker`/`Gramiel`/Shrines).

#### Ambil (5 Dataset Evergreen untuk v0.11 / `OSS-28`)
1. **47 Halaman Faction Reputation:** Melengkapi [data/factions.json](../../../data/factions.json) dari **20 → 47 faction** (`Aegis`, `Baconcat`, `BeastMaster`, `Chaos Militia`, `CraggleRock`, `Death Pit Arena/Brawl`, `Diabolical`, `Dreadfire`, `Dreadrock`, `Druid Grove`, `Dwarfhold`, `Elemental Master`, `Eternal`, `EtherStorm`, `Faerie Court`, `Fishing`, `Glacera`, `Horc`, `Infernal Army`, `Lycan`, `Mysterious Dungeon`, `Pet Tamer`, `Skyguard`, `Swordhaven`, `ThunderForge`, `TreasureHunter`, `Troll`, `Vampire`, `Yokai`).
2. **Nation Reagent Library (`Nulgath`):** Matriks reagent lengkap dengan **stack cap**, **drop rate**, dan ranking jalur **F2P vs Nulgath's Birthday Gift vs Crag & Bamboozle**.
3. **Kamus 225 Singkatan (`Acronyms`):** Fondasi *clean-room* untuk `data/acronyms.json` & alias pencarian global (`Audit`, `Tools -> ID Lookup`, `Codex`).
4. **Checklist Membership, Free ACs, Wheel of Doom & Badges:** Daftar wajib farm saat Membership aktif (`SDKA`, `Chrono Assassin`, `DragonBlade`, Bonus Package seperti `Infinity Titan`/`FireLord Summoner`/Bank Pet, 2× daily 1hr boost), 1,500 Free ACs/tahun (Anniversary/Frostval/Honourable Hero), dan mekanik WoD/IoDA.
5. **Target Hard-Farm Klasik Tambahan:** `ENNH`, `AFDL`, `HBDK`, `HotLB`, `Fire Champion's Armor`, `Infernal Flame Pyromancer`, `DragonBlade of Nulgath`, `Prince Darkon's Poleaxe`.

#### Abaikan
- Halaman **Classes**, **Forge Enhancements**, dan **Ultra Bosses** di AQWG (meta 2022–2023, kalah lengkap dibanding GrimForge & AQW Hub).
- Zero Protocol IDs — seluruh entri wajib ditandai `verified: false` advisory.
