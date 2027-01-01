# GrimForge — Landing Page Context Brief

> **Tujuan dokumen ini:** Sumber konteks tunggal (*Single Source of Truth*) yang siap diberikan langsung ke agent/developer di project **GrimForge Landing Page Website** agar desain, copy, fitur, branding, warna, dan link download 100% akurat dan konsisten dengan aplikasi **GrimForge v1.0.0 (Windows & Android)**.

---

## 1. Identitas Produk & Branding

| Atribut | Nilai Resmi |
| :--- | :--- |
| **Nama Produk** | **GrimForge** |
| **Versi Rilis Saat Ini** | `v1.0.0` (berbasis engine `Grimlite Ri v0.7.2` + `Ruffle AQW`) |
| **Tagline (EN)** | *Next-Generation AQW Client for Smarter Farming & Effortless Progression* |
| **Tagline (ID)** | *Klien AQW Generasi Baru untuk Farming Lebih Cerdas & Progres Tanpa Ribet* |
| **One-liner Value Prop** | Main *AdventureQuest Worlds* di Windows & Android tanpa Adobe Flash Player — dilengkapi Audit Akun & Book of Lore Badge Vault 1-klik, Optimasi Loadout 5 Slot, 1-Klik Enhance All, 1-Klik GrimForge-Pack Manager, Multi-Stage Bot Builder, Server Sniper, dan Ultra Boss War Room. 100% berjalan lokal, open-source GPL-3.0, kredensial langsung ke server resmi AQW. |
| **Creator / Maintainer** | **Danny Pratama** (`@dannypratama`) |
| **GitHub Repository** | `https://github.com/dannypratama/grimforge` |
| **GitHub Releases (Download CTA)** | `https://github.com/dannypratama/grimforge/releases/latest` |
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

## 3. Daftar Lengkap Fitur Unggulan (Up-to-Date v1.0.0)

Kelompokkan di Landing Page menjadi **6 Pilar Utama** agar mudah dipindai pengunjung:

### Pilar 1 — 1-Click Account Audit, Book of Lore & Account Value
- **Silent Bank Sync:** Baca `Inventory`, `Bank`, `House`, `Factions`, `Enhancements`, dan `CharPage Badges` secara senyap tanpa meninggalkan popup bank terbuka.
- **Book of Lore & Account Value Overhaul (3 Sub-Tab):**
  - **`Badges & Years`:** Deteksi otomatis milestone Years Played (**1–18 tahun**, termasuk 12–14 & 16–18 tahun) + **Badge Vault & Unclaimed Shop Scanner** (filter kategori *HeroMart, LQS, Bonus Pack, Support, Epic* + `Unclaimed`, serta tombol on-demand **`Load CharPage Badges`**).
  - **`Account Value`:** **Wheel of Doom → WIoDA Tracker** (`Treasure Potion / 1,000`), **Bonus Package Advisor** (`$9.95+` picks), **Free 1,500 AC/Year & Honourable Hero Tracker**, **Free Valencia Codes Checklist** (`/join museum`), dan **Membership & Total AC Milestone Scanner**.
  - **`IoDA Advisor`:** Aturan anti-regret & rekomendasi Item of Donated Awesomeness yang difilter terhadap item yang sudah dimiliki.
- **Today in AQW (Live EST + 4x Boost Stacker):** Hitung mundur reset Harian (`00:00 EST`) & Mingguan (`Jumat 00:00 EST`), deteksi live Server Boost dari `artix.com/calendar/` (2x Core + 8 Resource Boost), dan rekomendasi **4x Boost Stack** (*Server 2x × Personal 2x*).
- **Actionable Daily Hub:** Centang misi harian lalu **1-klik Build Daily `.gbot`** (otomatis melewati item yang sudah dimiliki, stack penuh, dan misi Member pada akun gratis).

### Pilar 2 — Dependency Tree, 32 Hard-Farms & 47-Faction Roadmap
- **Tri-State Endgame Dependency Tree (21 Target):** Pohon syarat otomatis untuk Forge, Endgame Classes, +51% Weapons, & Ultras lengkap dengan tombol **Check Story Progress (Live)** langsung ke riwayat quest server.
- **Hard-Farm Material Calculator (32 Target Ikonik):** Hitung sisa bahan kurang lintas `Inventory + Bank` memakai normalisasi nama Wiki (`(0 AC)`, `(Merge)`, `(Legend)`) + **Nation Reagent Matrix** dan **47-Faction Priority Roadmap**.
- **Collection Filters (`Non-Legend`, `AC Only`, `Non-Rare`, `Non-Seasonal`):** Otomatis menyelaraskan filter `Non-Legend` dengan status Membership akun live.

### Pilar 3 — Full 5-Slot Loadout Solver, 2025/2026 Forge BiS & 1-Click Enhance All
- **Full 5-Slot Multi-Objective Stack Solver:** Mengoptimalkan **semua 5 slot sekaligus** (*Weapon, Armor, Helm, Cape, Pet*) agar target utama (mis. `+51% dmgAll × +30% racial`) tetap memaksimalkan bonus XP/CP/Rep/Gold di slot tersisa tanpa kompromi.
- **1-Click Enhance All & Auto-Detected Forge:** Upgrade massal banyak Class atau Boost Gear tertinggal sekaligus dalam 1 klik; Enhancement Forge yang sudah terpasang di gear otomatis terdeteksi saat Sinkron.
- **2025/2026 Forge BiS Meta + Forge Protection Guard:** Rekomendasi resep *Standard → Awe → 19 Forge* hasil riset meta terbaru per Class & Combat Mode (*Farm / Solo / Ultra*) — **tidak pernah** menimpa proc Forge kembali ke Standard/Awe.

### Pilar 4 — 1-Click GrimForge-Pack Manager, Multi-Stage Builder v2 & Server Sniper
- **1-Click GrimForge-Pack Manager (1,367 `.gbot` Teroptimasi, ~3.1 MB):** Unduh, verifikasi **SHA-256**, perbarui, atau hapus paket bot penuh (9 kategori `01`–`09`, ukuran referensi `3,275,364` bytes) langsung dari dalam aplikasi (Windows & Android) melalui tag rilis terpisah `bot-pack-latest` tanpa memperberat ukuran `.exe`/`.apk`.
- **Bot Manager Default + Smart Bot Library:** Buka langsung ke Bot Manager (rapi di mode Compact maupun Wide); pindah ke Smart Bot untuk pustaka `.gbot` komunitas, Crash Recovery, Farm Monitor, dan Universal `.gbot` Patcher.
- **Multi-Stage Mission Builder & AI Strategy v2:** Menyusun skrip `.gbot` utuh end-to-end (*Unbank awal → Quest Loop → BuyItem/Merge → StopWhenOwned*) yang otomatis menyesuaikan class, rotasi, dan boost akunmu.
- **Strict Validator 2.0, Instant Options Guard & Server Sniper:** Hilangkan *silent-skip* & jebakan sel `"Blank"`, terapkan Lag Killer & Hide Players secara instan tanpa tertimpa bot, plus **Server Sniper** untuk auto-retry masuk server penuh (*Artix, Yorumi, dll.*) tiap 2,5 detik.
- **Live Farm Monitor:** Pantau real-time Gold/jam, XP/jam, Kill/menit, drop rate empiris, estimasi kill 90% CDF, serta peringatan Near-Cap (Gold 90M+ / stack 95%+).

### Pilar 5 — Ultra Boss Guide & Multi-Account Maid Synergy
- **Ultra Boss Guide (Solo & Grup):** Komposisi meta 4 pemain multi-strategi, **Taunt Rotation Charts** multi-kolom (*Ultra Speaker, Gramiel, Ultra Dage, Champion Drakath*, dll.), cek stok *Scroll of Enrage / Tonic / Elixir*, dan tombol **1-Klik Copy LFG Callout**.
- **Multi-Acc Maid Sync:** Jalankan beberapa tab akun sekaligus, bagi peran *Ultra Quartet* (`LOO / AP / SC / LR`), dan kirim konfigurasi **Maid Remake** langsung ke tab follower.

### Pilar 6 — Categorized Tool Launcher, Android Quick Deck & Verified Updates
- **Categorized Tool Launcher + Loader Stepper:** Semua alat tersusun dalam kartu berkategori dengan deskripsi jelas (*Loaders dengan stepper ID `-/+`, Fast Travel, Smart Combat responsif, Lua Plugins, Hotkeys, Floating Keys, Accounts, Cosmetics, Logs*) plus Quick Jumps, Pencarian ID peka singkatan, dan Alat Pengembang terpisah.
- **Android Quick Command Deck (`RailPanel::Quick`) & In-App APK Updater:** Panel komando sentuh 2×2 khusus Android (*Bot, Auto Attack, Maid, Open Bank*), toggle **Floating Keys**, Cell/Pad Jump, dan 1-tap Hot Maps — lengkap dengan *Light Mobile Sync*, dukungan buka CharPage ke browser HP, dan **in-app APK updater** berverifikasi SHA-256 (update tanpa uninstall).
- **Unified Gameplay & Render, Native AQW Shell & Bilingual Codex:** Mode **Compact (`480px`) / Wide (`760px`)**, **Zen Mode (`Ctrl+F12`)**, **14 Bab GrimForge Codex + 137 Kamus Singkatan**, bilingual live **`en-US` & `id-ID`**, serta **GitHub Release Notifier + SHA-256**.

---

## 4. Trust, Keamanan & Keunggulan Teknis (Untuk Section "Why GrimForge?")

1. **100% Native Rust + Ruffle AQW:** Nol Adobe Flash Player, nol Node.js, nol Electron berat — 1 file `GrimForge.exe` cepat & ringan.
2. **Offline & Deterministik (Zero AI API Keys):** Semua kalkulator, solver, auditor, dan generator `.gbot` berjalan lokal di PC user tanpa langganan atau API key (opsional Clipboard AI Bridge jika user ingin pakai ChatGPT/Gemini/Claude sendiri).
3. **Privasi Terjaga:** Data akun disimpan terisolasi lokal di `%APPDATA%/GrimForge/` — nol upload kredensial, nol telemetry tracking.
4. **Open-Source GPL-3.0 & SHA-256 Verified:** Kode sumber terbuka penuh di GitHub dengan checksum `SHA256SUMS.txt` di setiap rilis resmi.

---

## 5. Blueprint Struktur Section Landing Page

1. **Top Navbar (Sticky, Obsidian Glass):** Emblem + Wordmark Gold, Nav Links (*Features, Showcase, Roadmap, FAQ*), Language Toggle (`EN / ID`), GitHub Star button, Primary Crimson CTA (**Download v1.0.0**).
2. **Hero Section:**
   - Badge: `v1.0.0 · Windows x64 & Android · Open-Source GPL-3.0`
   - Headline: *"Forge Your AQW Endgame — Faster, Smarter, Zero Flash."*
   - Subheadline ringkas + 2 CTA: **Download for Windows (`.zip`)** (Crimson) & **View on GitHub** (Gold-bordered Obsidian).
   - Visual utama: Frame window `GrimForge.exe` berbingkai emas tipis (siapkan slot untuk screenshot asli: *Account Audit*, *Loadout 5-Slot*, *Bot Manager*, *Ultra Boss Guide*, *Tool Launcher*).
3. **Trust Strip:** `Native Rust + Ruffle` · `Zero Flash Player` · `100% Local & Open-Source` · `Windows & Android` · `EN / ID Bilingual` · `SHA-256 Verified`.
4. **Interactive Feature Showcase (Tab / Bento Grid):** 6 tab interaktif sesuai 6 Pilar di §3, masing-masing menampilkan preview/highlight konkret + daftar kapabilitas inti.
5. **Deep-Dive Spotlight ("Built for Real AQW Grinders"):** 3 kartu perbandingan masalah vs solusi GrimForge (*"Stuck checking 500 Bank items?" → 5-Slot Boost Solver & 1-Click Enhance All*, *"Public bots overwriting your settings?" → Validator 2.0 + Instant Options Guard*, *"Messy Ultra Boss rooms?" → Ultra Boss Guide + Taunt Charts*).
6. **Platform & Roadmap Strip:**
   - **Windows x64 Desktop (`v1.0.0`)** — *Available Now* (Download + Quickstart 3 langkah: Extract → Run `GrimForge.exe` → Click Sync).
   - **GrimForge Android (`v1.0.0` arm64-v8a APK)** — *Full Native Suite* (All 8 panels + Quick Command Deck, Collapsible Touch Rail, Light Mobile Sync, External CharPage Browser, SAF `.gbot` Pack Support, In-App Verified APK Updater, Side-by-side install `com.grimforge.client`).
   - **macOS / Linux** — *Build from Source* (link ke GitHub build instructions).
7. **FAQ Section (Accordion Clean):**
   - Apakah butuh Adobe Flash Player? (Tidak, sudah tertanam Ruffle AQW).
   - Apakah aman & gratis? (100% gratis, open-source GPL-3.0, zero telemetry, SHA-256 verified).
   - Kenapa Windows Defender kadang memberi peringatan? (Binary indie unsigned — cek hash SHA-256 & source code terbuka di GitHub).
   - Bagaimana cara pakai bot pack? (Pakai **1-Click GrimForge-Pack Manager** langsung di `Bot -> Bot Manager` untuk mengunduh 1,367 `.gbot` teroptimasi berverifikasi SHA-256, atau pilih folder komunitas kustom di `Options -> GrimForge`).
8. **Footer:** Emblem, links (GitHub Repo, Releases, Documentation, License GPL-3.0), Credits lengkap (Danny Pratama, Grimlite Ri by Froztt13, Ruffle, ruffle-aqw), dan disclaimer non-afiliasi Artix Entertainment.

---

## 6. Starter Prompt Siap Pakai untuk Agent di Project Landing Page Baru

Kamu bisa langsung paste prompt berikut saat membuka project website baru:

> **Sinkronisasi Website:** Kontrak rilis & handoff final website aktif ada di `d:\Website\2026\grimforge-web\docs\PUBLISH_HANDOFF.md` dengan target URL `https://dannypratama.github.io/grimforge/`.

> *"Build the official landing page for **GrimForge v1.0.0** (an open-source native Rust/Ruffle AdventureQuest Worlds desktop & Android client + progression companion) using the full brand, color tokens, typography, features, and section architecture defined in `LANDING_PAGE_BRIEF.md`.*
>
> *Design direction: Authentic AQW Dark Obsidian & Forged Metallic Gold (`#0A0A0A` / `#1C1C1C` surfaces, `#C8962E` / `#F2D86B` metallic gold frames, `#B81A14 -> #8A0000` glossy crimson primary CTAs, `#33B5FF` cyan teleport accents, `#2EB84B` verified emerald). Strictly NO generic purple/blue AI SaaS gradients, NO cliché AI marketing buzzwords, and NO ASCII bracket icons (`[OK]`/`[ERR]`) — use crisp SVG icons.*
>
> *Include an EN / ID language toggle, interactive feature showcase tabs for all 6 pillars, screenshot showcase slots, Windows x64 & Android arm64 download CTAs (`https://github.com/dannypratama/grimforge/releases/latest`), FAQ accordion, and full GPL-3.0 / Grimlite-Ri / Ruffle credits."*
