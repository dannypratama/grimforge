# GrimForge — Landing Page Context Brief

> **Tujuan dokumen ini:** Sumber konteks tunggal (*Single Source of Truth*) yang siap diberikan langsung ke agent/developer di project **GrimForge Landing Page Website** agar desain, copy, fitur, branding, warna, dan link download 100% akurat dan konsisten dengan aplikasi desktop **GrimForge v0.10.0**.

---

## 1. Identitas Produk & Branding

| Atribut | Nilai Resmi |
| :--- | :--- |
| **Nama Produk** | **GrimForge** |
| **Versi Rilis Saat Ini** | `v0.10.0` (berbasis engine `Grimlite Ri v0.7.2` + `Ruffle AQW`) |
| **Tagline (EN)** | *Native AQW Desktop Client & Deterministic Progression Companion* |
| **Tagline (ID)** | *Klien Desktop AQW Native & Companion Progresi Deterministik* |
| **One-liner Value Prop** | Main *AdventureQuest Worlds* tanpa Adobe Flash Player dengan Audit Akun 1-klik, Kalkulator Bahan Endgame, Solver Boost Stack, Smart Bot Library, dan Ultra War Room — 100% offline, native Rust, nol API key AI, open-source GPL-3.0. |
| **Creator / Maintainer** | **Danny Pratama** (`@dannypratama` / `dansverine`) |
| **GitHub Repository** | `https://github.com/dannypratama/grimforge-client` |
| **GitHub Releases (Download CTA)** | `https://github.com/dannypratama/grimforge-client/releases/latest` |
| **Lisensi** | `GNU GPL-3.0-or-later` |
| **Upstream & Credits Wajib** | Built on [**Grimlite Ri**](https://github.com/Froztt13/Grimlite-Ri) (`Froztt13`), [**ruffle-aqw**](https://github.com/muktiarafi/ruffle-aqw), [**Ruffle**](https://ruffle.rs), `egui` & `wgpu`. *Not affiliated with Artix Entertainment, LLC.* |
| **Platform Status** | **Windows x64 (`GrimForge.exe`)** — Official Release · **Android (`arm64-v8a` APK, `com.grimforge.client`)** — Full Native Suite Ready (Cloud CI Build) · macOS/Linux — Build from source |

### Aset Brand Resmi (di Repo Ini)
Salin file berikut ke folder `public/assets/` pada project Landing Page:
- `assets/brand/grimforge-emblem-256.png` — Emblem buku terbuka emas transparan (`256×256` PNG) untuk favicon, navbar icon, dan hero badge.
- `assets/brand/grimforge-wordmark-gold.png` — Wordmark metalik emas **GrimForge** transparan untuk hero/navbar logo.

---

## 2. Sistem Visual & Desain (Authentic AQW Dark Fantasy — Nol AI Slop!)

**Arah Estetika:** *Authentic AdventureQuest Worlds Dark Obsidian & Forged Metallic Gold*.
- **WAJIB:** Gelap netral obsidian/charcoal (**nol** warna biru-ungu *generic SaaS AI slop*, **nol** neon cyberpunk, **nol** kartu melayang dengan gradient ungu).
- **Nuansa:** Seperti antarmuka RPG klasik modern — panel baja gelap tajam, bingkai emas antik, tombol utama merah crimson mengilap (*glossy crimson*), aksen cyan magis untuk link/map teleport, dan emerald untuk status siap/terverifikasi.

### Token Warna Resmi (Diambil Langsung dari `grimforge_ui/src/theme.rs`)
| Token | Hex | Kegunaan |
| :--- | :--- | :--- |
| `bg-deep` | `#000000` | Kanvas terdalam / shadow base |
| `bg-row` | `#0A0A0A` | Baris checklist / code / inset row |
| `bg-input` | `#0D0D0D` | Surface input & dropdown |
| `bg-list` | `#151515` | Sidebar / rail / surface sekunder |
| `bg-card` | `#1C1C1C` | Kartu fitur utama |
| `bg-chrome` | `#262626` | Chrome dock / modal / divider |
| `bg-panel` | `#333333` | Header bar / hover elevated surface |
| `gold-specular` | `#FFF2A6` | Highlight metalik puncak |
| `gold-bright` | `#E9CC4F` | Hover border / active glow |
| `gold-soft` | `#F2D86B` | Judul panel & badge versi |
| `gold-text` | `#DFB200` | Label section uppercase & aksen emas |
| `gold-trim` | `#C8962E` | Border frame utama |
| `gold-dark` | `#875523` | Border sekunder / subtle gold frame |
| `crimson-top` | `#B81A14` | Primary CTA gradient top |
| `crimson-mid` | `#8A0000` | Primary CTA gradient bottom |
| `crimson-sheen` | `#EF463E` | Primary CTA hover highlight |
| `text-primary` | `#FFFFFF` | Teks utama |
| `text-secondary` | `#C2C2C2` | Deskripsi & paragraf |
| `text-muted` | `#969696` | Metadata & caption |
| `accent-green` | `#2EB84B` | Status Ready / Live-Verified / Online |
| `accent-cyan` | `#33B5FF` | Map teleport (`/join`), link interaktif |
| `accent-yellow` | `#F2DF2A` | Warning / Advisory / Legend badge |
| `accent-red` | `#F05252` | Error / Missing count |

### Tipografi
- **Display / Hero & Section Headings:** Serif kaligrafi fantasi klasik — `BlackChancery` (atau web-font Google Fonts setara seperti **Cinzel** / **Cinzel Decorative** + fallback `Georgia, serif`) untuk judul besar & merek.
- **Body & UI Copy:** Sans-serif bersih ber-readability tinggi (**Inter** atau **Plus Jakarta Sans**).
- **Monospace (Packets / SHA-256 / Commands):** **JetBrains Mono**.

---

## 3. Daftar Lengkap Fitur Unggulan (Up-to-Date v0.10.0)

Kelompokkan di Landing Page menjadi **6 Pilar Utama** agar mudah dipindai pengunjung:

### Pilar 1 — 1-Click Account Audit & Live Telemetry
- **Silent Bank Sync:** Baca `Inventory`, `Bank`, `House`, `Factions`, `Enhancements`, dan `CharPage Badges` secara senyap tanpa meninggalkan popup bank terbuka.
- **Book of Lore & Years Played Auditor:** Deteksi otomatis hadiah 6–15 Tahun yang belum diklaim (AC gratis, gear +25% boost, `/join nostalgiaquest`, hingga 15-Year IoDA) + **IoDA Anti-Regret Advisor** yang memfilter item yang sudah dimiliki.
- **Today in AQW (Live EST + 4x Boost Stacker):** Hitung mundur reset Harian (`00:00 EST`) & Mingguan (`Jumat 00:00 EST`), deteksi live Server Boost dari `artix.com/calendar/` (2x Core + 8 Resource Boost), dan rekomendasi **4x Boost Stack** (*Server 2x × Personal 2x*).
- **Actionable Daily Hub:** Centang misi harian lalu **1-klik Build Daily `.gbot`** (otomatis melewati item yang sudah dimiliki, stack penuh, dan misi Member pada akun gratis).

### Pilar 2 — Dependency Tree & Hard-Farm Material Calculator *(v0.8–v0.10)*
- **Tri-State Endgame Dependency Tree (21 Target):** Pohon syarat otomatis untuk Forge, Endgame Classes, +51% Weapons, & Ultras lengkap dengan tombol **Check Story Progress (Live)** langsung ke riwayat quest server.
- **Hard-Farm Material Calculator (14 Target Ikonik):** Hitung sisa bahan kurang (*NSoD, BLoD, VHL, LR, ArchMage, VDK, RGoW, Exalted Apotheosis, Dragon of Time, Chaos Avenger, SDKA, Valiance, Dauntless, Elysium*) lintas `Inventory + Bank` memakai normalisasi nama Wiki (`(0 AC)`, `(Merge)`, `(Legend)`).
- **Collection Filters (`Non-Legend`, `AC Only`, `Non-Rare`, `Non-Seasonal`):** Otomatis menyelaraskan filter `Non-Legend` dengan status Membership akun live.

### Pilar 3 — Smart Loadout Solver & Verified Auto-Enhancer
- **Multiplicative Boost Stack Solver:** Menghitung kombinasi terbaik `max(dmgAll) × max(racial)` dan boost resource lintas Inventory + Bank (mis. `+51% dmgAll × +30% Polly Roger = +96.3%`).
- **1-Click Prepare & Equip + Safe AC-Only Auto-Bank:** Otomatis ambil gear dari Bank, enhance slot terverifikasi, dan bersihkan slot tas hanya untuk item AC tidak terlindungi (class/pet/reagent favorit selalu aman).
- **19 Forge Enhancements + Forge Protection Guard:** Rekomendasi resep *Standard → Awe → 19 Forge* per Class & Combat Mode (*Farm / Solo / Ultra*) — **tidak pernah** menimpa proc Forge kembali ke Standard/Awe.

### Pilar 4 — Account-Aware Smart Bot Library & Engine Reliability *(v0.9)*
- **Unified Smart Bot Library:** Indeks folder `.gbot` komunitas eksternal (tanpa mengubah file asli di disk), searchable lewat nama, map, drop, tag, dan Quest ID.
- **Auto-Adapt to My Account:** Sisipkan class terbaik milik akun, rotasi skill optimal, dan Pre-Flight boost gear di memori saat load.
- **Strict Validator 2.0, Normalizer & Smart Story Resume:** Hilangkan *silent-skip*, bersihkan sel palsu `"Blank"`, dan pangkas segmen story yang sudah selesai live sehingga bot story lanjut tepat di quest berikutnya.
- **Bot Options Guard & Tiered Auto-Relogin:** Kunci preferensi user (*Provoke, LagKiller, HidePlayers, Animations, WalkSpeed, Server*) agar tidak ditimpa file bot; Auto-Relogin bertingkat (`Artix → Alteon → Yorumi → Any Available Server`) hanya aktif saat disconnect asli.
- **Live Farm Monitor:** Pantau real-time Gold/jam, XP/jam, Kill/menit, drop rate empiris, estimasi kill 90% CDF, serta peringatan Near-Cap (Gold 90M+ / stack 95%+).

### Pilar 5 — Ultra War Room & Multi-Tab Party Synergy
- **Standalone Ultra War Room:** Komposisi meta 4 pemain, **Taunt Rotation Charts** multi-kolom (*Ultra Speaker, Gramiel, Ultra Dage, Champion Drakath*, dll.), cek stok *Scroll of Enrage / Tonic / Elixir*, dan tombol **1-Klik Copy LFG Callout**.
- **Multi-Tab Maid Remake Push:** Jalankan beberapa tab akun sekaligus, bagi peran *Ultra Quartet* (`LOO / AP / SC / LR`), dan kirim konfigurasi **Maid Remake** langsung ke tab follower.

### Pilar 6 — Power Tools, Bilingual Native UX & Update Safety *(v0.10)*
- **Precision Fast Travel + Private Room Randomizer:** Jump langsung ke cell boss/NPC (`tercessuinotlim` Nulgath/Twins/Taro/Swindle, `timeinn r3`, dll.).
- **Quest & Shop ID Lookup (`Live-Verified` vs `Advisory`) + Live Protocol Recorder:** Cari ID shop/quest dengan 1-klik *Load Shop / Accept Quest / Copy ID*; rekam shop/quest live untuk bukti terverifikasi.
- **User-Friendly Packet Presets:** Kirim paket QoL & crafting aman (*Load Shop, Silent Bank Sync, Spellcraft Enrage/Decay, Alchemy*) dengan Room ID otomatis.
- **Native AQW Left Rail Shell:** Mode **Compact (`480px`) / Wide (`760px`)** per panel, **Zen Mode (`Ctrl+F12`)**, **GrimForge Codex** (10 bab panduan interaktif di dalam app), bilingual live **`en-US` & `id-ID`**, serta **GitHub Release Update Notifier + SHA-256** (notify-only, bebas false-positive antivirus).

---

## 4. Trust, Keamanan & Keunggulan Teknis (Untuk Section "Why GrimForge?")

1. **100% Native Rust + Ruffle AQW:** Nol Adobe Flash Player, nol Node.js, nol Electron berat — 1 file `GrimForge.exe` cepat & ringan.
2. **Offline & Deterministik (Zero AI API Keys):** Semua kalkulator, solver, auditor, dan generator `.gbot` berjalan lokal di PC user tanpa langganan atau API key (opsional Clipboard AI Bridge jika user ingin pakai ChatGPT/Gemini/Claude sendiri).
3. **Privasi Terjaga:** Data akun disimpan terisolasi lokal di `%APPDATA%/GrimForge/` — nol upload kredensial, nol telemetry tracking.
4. **Open-Source GPL-3.0 & SHA-256 Verified:** Kode sumber terbuka penuh di GitHub dengan checksum `SHA256SUMS.txt` di setiap rilis resmi.

---

## 5. Blueprint Struktur Section Landing Page

1. **Top Navbar (Sticky, Obsidian Glass):** Emblem + Wordmark Gold, Nav Links (*Features, Showcase, Roadmap, FAQ*), Language Toggle (`EN / ID` — opsional tapi sangat cocok dengan identitas bilingual GrimForge!), GitHub Star button, Primary Crimson CTA (**Download v0.10.0**).
2. **Hero Section:**
   - Badge: `v0.10.0 · Windows x64 · Open-Source GPL-3.0`
   - Headline: *"Forge Your AQW Endgame — Faster, Smarter, Zero Flash."*
   - Subheadline ringkas + 2 CTA: **Download for Windows (`.zip`)** (Crimson) & **View on GitHub** (Gold-bordered Obsidian).
   - Visual utama: Frame window `GrimForge.exe` berbingkai emas tipis (siapkan slot untuk screenshot asli: *Account Audit*, *Bot Manager*, *Ultra War Room*, *Hard-Farm Calculator*).
3. **Trust Strip:** `Native Rust + Ruffle` · `Zero Flash Player` · `100% Offline & Free` · `Zero AI API Keys` · `EN / ID Bilingual` · `SHA-256 Verified`.
4. **Interactive Feature Showcase (Tab / Bento Grid):** 6 tab interaktif sesuai 6 Pilar di §3, masing-masing menampilkan preview/highlight konkret + daftar kapabilitas inti.
5. **Deep-Dive Spotlight ("Built for Real AQW Grinders"):** 3 kartu perbandingan masalah vs solusi GrimForge (*"Stuck checking 500 Bank items?" → 1-Click Boost & Material Solver*, *"Public bots overwriting your settings?" → Validator 2.0 + Options Guard*, *"Messy Ultra Boss rooms?" → Ultra War Room + Taunt Charts*).
6. **Platform & Roadmap Strip:**
   - **Windows x64 Desktop (`v0.10.0`)** — *Available Now* (Download + Quickstart 3 langkah: Extract → Run `GrimForge.exe` → Click Sync).
   - **GrimForge Android (`v0.10.0` arm64-v8a APK)** — *Full Native Suite* (All 8 panels, Collapsible Touch Rail, SAF `.gbot` Pack Support, Foreground Keep-Alive, Side-by-side install `com.grimforge.client`).
   - **macOS / Linux** — *Build from Source* (link ke GitHub build instructions).
7. **FAQ Section (Accordion Clean):**
   - Apakah butuh Adobe Flash Player? (Tidak, sudah tertanam Ruffle AQW).
   - Apakah aman & gratis? (100% gratis, open-source GPL-3.0, zero telemetry, SHA-256 verified).
   - Kenapa Windows Defender kadang memberi peringatan? (Binary indie unsigned — cek hash SHA-256 & source code terbuka di GitHub).
   - Bagaimana cara pakai bot pack komunitas? (Taruh di folder `bots/community-pack/` atau pilih custom folder di `Options -> GrimForge`).
8. **Footer:** Emblem, links (GitHub Repo, Releases, Documentation, License GPL-3.0), Credits lengkap (Danny Pratama, Grimlite Ri by Froztt13, Ruffle, ruffle-aqw), dan disclaimer non-afiliasi Artix Entertainment.

---

## 6. Starter Prompt Siap Pakai untuk Agent di Project Landing Page Baru

Kamu bisa langsung paste prompt berikut saat membuka project website baru:

> *"Build the official landing page for **GrimForge v0.10.0** (an open-source native Rust/Ruffle AdventureQuest Worlds desktop client & progression companion) using the full brand, color tokens, typography, features, and section architecture defined in `LANDING_PAGE_BRIEF.md`.*
>
> *Design direction: Authentic AQW Dark Obsidian & Forged Metallic Gold (`#0A0A0A` / `#1C1C1C` surfaces, `#C8962E` / `#F2D86B` metallic gold frames, `#B81A14 -> #8A0000` glossy crimson primary CTAs, `#33B5FF` cyan teleport accents, `#2EB84B` verified emerald). Strictly NO generic purple/blue AI SaaS gradients, NO cliché AI marketing buzzwords, and NO ASCII bracket icons (`[OK]`/`[ERR]`) — use crisp SVG icons.*
>
> *Include an EN / ID language toggle, interactive feature showcase tabs for all 6 pillars, screenshot showcase slots, Windows x64 download CTA (`https://github.com/dannypratama/grimforge-client/releases/latest`), GrimForge Android 'Coming Soon' roadmap badge, FAQ accordion, and full GPL-3.0 / Grimlite-Ri / Ruffle credits."*
