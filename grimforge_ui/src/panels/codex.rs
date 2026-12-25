//! In-App Interactive Guide ("GrimForge Codex"):
//! Zero external Markdown parser crates, Zero Modals, 100% bilingual (`en-US` / `id-ID`),
//! searchable across 10 structured chapters covering v0.7 through v0.10 with direct 1-click actions.

use crate::ShellOutput;
use crate::i18n::{Locale, Strings};
use crate::panels::{AuditTab, PanelState};
use crate::rail::RailPanel;
use crate::theme::{
    AqwPalette, aqw_card, aqw_inset_box, aqw_map_jump_btn, aqw_pill, aqw_secondary_btn,
    aqw_text_input, section_header,
};
use egui::{Color32, Label, RichText, Ui, vec2};
use grimforge_core::GRIMFORGE_RELEASE_VERSION;
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::sync::Arc;

#[derive(Clone, Copy)]
enum CodexAction {
    JoinMap(&'static str),
    SwitchPanel(RailPanel, &'static str, &'static str),
    OpenMission(&'static str, &'static str, &'static str),
}

struct CodexChapter {
    id: &'static str,
    title_en: &'static str,
    title_id: &'static str,
    keywords: &'static str,
    bullets_en: &'static [&'static str],
    bullets_id: &'static [&'static str],
    actions: &'static [CodexAction],
}

const CHAPTERS: &[CodexChapter] = &[
    CodexChapter {
        id: "quickstart",
        title_en: "1. Quickstart Workflow (Sync -> Audit -> Equip -> Bot)",
        title_id: "1. Alur Cepat (Sinkron -> Audit -> Loadout -> Bot)",
        keywords: "quickstart start sync bank audit loadout gbot beginner mulai sinkron zen",
        bullets_en: &[
            "Click Sync in the top command bar once you are standing in a map. GrimForge loads your Bank silently via packet without leaving popups open.",
            "Check Audit -> Book of Lore first for free Years Played rewards (free ACs, +25% boost gear, /join nostalgiaquest, 15-Year IoDA).",
            "Use Loadout -> Equip Loadout to automatically unbank, enhance verified low-level boost items, and equip your optimal damage or resource stack.",
            "Toggle Compact (480px) vs Wide (760px) independently per panel, or press Ctrl+F12 for Zen Mode when playing manually.",
        ],
        bullets_id: &[
            "Klik Sinkron di command bar atas setelah karakter masuk map. GrimForge memuat Bank secara senyap lewat paket tanpa meninggalkan popup terbuka.",
            "Cek Audit -> Book of Lore lebih dulu untuk hadiah Years Played gratis (AC gratis, gear boost +25%, /join nostalgiaquest, IoDA 15 Tahun).",
            "Gunakan Loadout -> Pasang Loadout untuk mengambil gear boost terbaik dari Bank, meng-enhance slot terverifikasi, lalu langsung memakainya.",
            "Ubah ukuran Ringkas (480px) vs Lebar (760px) secara terpisah per panel, atau tekan Ctrl+F12 untuk Mode Zen saat bermain manual.",
        ],
        actions: &[
            CodexAction::SwitchPanel(RailPanel::Audit, "Open Audit", "Buka Audit"),
            CodexAction::SwitchPanel(RailPanel::Loadout, "Open Loadout", "Buka Loadout"),
            CodexAction::JoinMap("battleon"),
        ],
    },
    CodexChapter {
        id: "enhancements",
        title_en: "2. Enhancements & 19 Forge Roadmap (Standard -> Awe -> Forge)",
        title_id: "2. Panduan Enhancement & 19 Forge (Standard -> Awe -> Forge)",
        keywords: "enhancement forge awe lucky wizard valiance vim pneuma penitence acheron dauntless elysium ravenous blacksmithing museum",
        bullets_en: &[
            "Only 4 slots carry enhancements: Class, Weapon, Helm, and Cape. Armor and Pet carry boost tags without stats and swap freely.",
            "Below Lv 50, stick to Standard enhancements (Legacy Lucky shop #147). At Lv 50+, unlock Awe Enhancements at /join museum (Blade of Awe).",
            "Unlock all 19 Forge Enhancements at /join forge: Blacksmithing Rank 4 unlocks Helm/Cape Forge (Vim, Pneuma, Vainglory, Penitence, Lament, Avarice, Absolution); Rank 10 unlocks Valiance, Elysium, Dauntless, Ravenous, Acheron, and Arcana's Concerto.",
            "Forge Protection Guard ensures GrimForge Auto-Enhance never overwrites a Forge proc back to Standard or Awe. Track unlocked Forge procs in Options -> GrimForge.",
        ],
        bullets_id: &[
            "Hanya 4 slot yang memakai enhancement: Class, Weapon, Helm, dan Cape. Armor dan Pet murni boost/kosmetik sehingga bebas ditukar.",
            "Di bawah Lv 50, pakai Standard (Lucky shop #147). Mulai Lv 50+, buka Awe Enhancements di /join museum (Blade of Awe).",
            "Buka seluruh 19 Forge Enhancements di /join forge: Blacksmithing Rank 4 membuka Helm/Cape Forge (Vim, Pneuma, Vainglory, Penitence, Lament, Avarice, Absolution); Rank 10 membuka Valiance, Elysium, Dauntless, Ravenous, Acheron, dan Arcana's Concerto.",
            "Forge Protection Guard memastikan Auto-Enhance tidak pernah menimpa proc Forge kembali ke Standard atau Awe. Tandai Forge yang sudah terbuka di Opsi -> GrimForge.",
        ],
        actions: &[
            CodexAction::JoinMap("forge"),
            CodexAction::JoinMap("museum"),
            CodexAction::OpenMission(
                "rep-blacksmithing",
                "Build Blacksmithing Rep",
                "Buat Misi Rep Blacksmithing",
            ),
        ],
    },
    CodexChapter {
        id: "hard-farm",
        title_en: "3. Dependency Tree & Hard-Farm Material Calculator",
        title_id: "3. Pohon Syarat & Kalkulator Bahan Hard-Farm",
        keywords: "hard farm material calculator nsod blod vhl lr archmage vdk rgow sdka dependency tree prereq filter non-legend ac rare seasonal",
        bullets_en: &[
            "Audit -> Gaps includes both the Endgame Tri-State Dependency Tree (21 targets) and the Hard-Farm Material Calculator (14 iconic grinds: NSoD, BLoD, VHL, LR, ArchMage, VDK, RGoW, Exalted Apotheosis, DoT, CAv, SDKA, Valiance, Dauntless, Elysium).",
            "Owned reagent counts sum across Inventory + Bank automatically using Wiki suffix normalization (matching names with (0 AC), (Merge), (Legend), etc.).",
            "Collection Filters (Non-Legend, AC Only, Non-Rare, Non-Seasonal) automatically align Non-Legend with your account's live Membership status.",
            "Click Check Story Progress (Live) in Dependency Tree to verify main sagas directly against AQW server quest history without manual guessing.",
        ],
        bullets_id: &[
            "Audit -> Target & Progresi memuat Pohon Syarat Endgame (21 target) dan Kalkulator Bahan Hard-Farm (14 target ikonik: NSoD, BLoD, VHL, LR, ArchMage, VDK, RGoW, Exalted Apotheosis, DoT, CAv, SDKA, Valiance, Dauntless, Elysium).",
            "Jumlah bahan otomatis menjumlahkan stok Inventory + Bank memakai normalisasi nama Wiki (mencocokkan suffix seperti (0 AC), (Merge), (Legend)).",
            "Filter Koleksi (Non-Legend, Khusus AC, Non-Rare, Non-Seasonal) otomatis menyelaraskan Non-Legend dengan status Membership akun live.",
            "Klik Cek Progres Story (Live) di Pohon Syarat untuk memverifikasi saga utama langsung ke riwayat quest server AQW tanpa menebak manual.",
        ],
        actions: &[
            CodexAction::SwitchPanel(
                RailPanel::Audit,
                "Open Audit -> Gaps",
                "Buka Audit -> Target",
            ),
            CodexAction::JoinMap("shadowfall"),
            CodexAction::JoinMap("tercessuinotlim"),
        ],
    },
    CodexChapter {
        id: "smart-bot",
        title_en: "4. Smart Bot Library, Story Resume & Engine Safety",
        title_id: "4. Pustaka Bot Pintar, Story Resume & Keamanan Engine",
        keywords: "bot library gbot validator normalizer guard options relogin artix alteon yorumi story resume re-audit crash recovery",
        bullets_en: &[
            "Drop any community .gbot pack into bots/community-pack/ (or set a custom folder in Options -> GrimForge) to index, search, and load bots in 1 click without modifying original files on disk.",
            "With Auto-Adapt to My Account enabled, GrimForge injects your best owned class, optimal skill rotation, and Pre-Flight boost stack in memory before loading.",
            "Smart Story Resume trims already-completed story quest segments in memory via live server checks so multi-quest story bots continue right where you left off.",
            "Bot Options Guard locks your Provoke, LagKiller, HidePlayers, Animations, WalkSpeed, and Server preferences against noisy script overrides, while Tiered Auto-Relogin (Artix -> Alteon -> Yorumi -> Any Available Server) triggers strictly on real disconnects.",
        ],
        bullets_id: &[
            "Taruh paket .gbot komunitas di folder bots/community-pack/ (atau atur folder kustom di Opsi -> GrimForge) untuk mengindeks, mencari, dan memuat bot dalam 1 klik tanpa mengubah file asli di disk.",
            "Saat Auto-Adaptasi ke Akun aktif, GrimForge menyisipkan class terbaik milikmu, rotasi skill optimal, dan Pre-Flight boost gear di memori sebelum bot dimuat.",
            "Smart Story Resume memangkas segmen quest story yang sudah tamat di memori lewat cek server live agar bot story lanjut tepat di quest berikutnya.",
            "Bot Options Guard mengunci setting Provoke, LagKiller, HidePlayers, Animasi, WalkSpeed, dan Server agar tidak ditimpa file bot, sementara Auto-Relogin Bertingkat (Artix -> Alteon -> Yorumi -> Server Tersedia) hanya aktif saat disconnect asli.",
        ],
        actions: &[
            CodexAction::SwitchPanel(RailPanel::Bot, "Open Bot Manager", "Buka Manajer Bot"),
            CodexAction::SwitchPanel(
                RailPanel::Options,
                "Open GrimForge Options",
                "Buka Opsi GrimForge",
            ),
        ],
    },
    CodexChapter {
        id: "live-telemetry",
        title_en: "5. Live Server Boosts (4x Stacker), Dailies & Farm Monitor",
        title_id: "5. Server Boost Live (4x Stacker), Daily Hub & Monitor Farm",
        keywords: "server boost 4x calendar est reset daily weekly farm monitor eta cdf drop rate near cap gold",
        bullets_en: &[
            "Audit -> Overview displays real-time AQW EST (UTC-5) Daily and Friday Weekly reset countdowns alongside active Server Boosts parsed from artix.com/calendar/ (12h local cache).",
            "When a 2x Server Boost matches a 2x Personal Boost in your bag/bank, the 4x Boost Stacker highlights the synergy for quadruple XP, Gold, Rep, or Class Points.",
            "Expand Daily Hub to select verified dailies and click Build Daily .gbot (automatically skips already-owned rewards, maxed stacks, and Member-only tasks on free accounts).",
            "Open Bot -> Farm Monitor to track live Gold/hr, XP/hr, Kills/min, empirical drop rates, 90% CDF kill ETA, and Near-Cap alerts (90M+ Gold or 95%+ inventory stacks).",
        ],
        bullets_id: &[
            "Audit -> Ringkasan menampilkan hitung mundur reset Harian dan Mingguan (Jumat) EST (UTC-5) beserta Server Boost aktif dari artix.com/calendar/ (cache lokal 12 jam).",
            "Saat Server Boost 2x cocok dengan Personal Boost 2x di Inventory/Bank, 4x Boost Stacker menyorot sinerginya untuk hasil 4x lipat XP, Gold, Rep, atau CP.",
            "Buka Daily Hub untuk memilih misi harian terverifikasi lalu klik Buat Daily .gbot (otomatis melewati hadiah yang sudah dimiliki, stack penuh, dan misi Member pada akun gratis).",
            "Buka Bot -> Monitor Farm untuk memantau Gold/jam, XP/jam, Kill/menit, drop rate aktual, estimasi kill 90% CDF, dan peringatan Near-Cap (Gold 90M+ atau stack Inventory 95%+).",
        ],
        actions: &[
            CodexAction::SwitchPanel(
                RailPanel::Audit,
                "Open Today in AQW",
                "Buka Hari Ini di AQW",
            ),
            CodexAction::SwitchPanel(RailPanel::Bot, "Open Farm Monitor", "Buka Monitor Farm"),
        ],
    },
    CodexChapter {
        id: "ultra-maid",
        title_en: "6. Ultra War Room, Multi-Tab Synergy & Maid Remake",
        title_id: "6. Ultra War Room, Sinergi Multi-Tab & Maid Remake",
        keywords: "ultra war room taunt chart speaker gramiel dage drakath nulgath darkon maid party multi tab synergy lfg scroll enrage",
        bullets_en: &[
            "Party -> Ultra War Room works even on a single account: pick an Ultra Boss to view 4-player meta comps, multi-column Taunt Rotation Charts, and live consumable stock checks (Scroll of Enrage, Fate/Sage Tonics, Battle Elixirs).",
            "Click Copy LFG Callout to copy a Discord/guild-ready invite string pre-filled with your server, room number, class, and missing Ultra roles.",
            "Open 2+ account tabs using `+` in the top tab bar and click Sync on each tab to assign Ultra Quartet roles (LOO, AP, SC, LR/DPS) and push Maid Remake configs directly to follower tabs.",
        ],
        bullets_id: &[
            "Party -> Ultra War Room tetap bisa dipakai untuk 1 akun: pilih Ultra Boss untuk melihat komposisi 4 pemain, Tabel Rotasi Taunt, serta cek stok consumable live (Scroll of Enrage, Tonic, Elixir).",
            "Klik Salin Ajakan LFG untuk menyalin teks ajakan siap tempel ke Discord/guild lengkap dengan server, nomor room, class, dan peran Ultra yang masih kosong.",
            "Buka 2+ tab akun lewat tombol `+` di tab bar atas lalu klik Sinkron di tiap tab untuk mengatur peran Ultra Quartet (LOO, AP, SC, LR/DPS) dan mengirim konfigurasi Maid Remake langsung ke tab follower.",
        ],
        actions: &[
            CodexAction::SwitchPanel(
                RailPanel::Party,
                "Open Ultra War Room",
                "Buka Ultra War Room",
            ),
            CodexAction::SwitchPanel(RailPanel::Maid, "Open Maid", "Buka Maid"),
            CodexAction::JoinMap("ultraspeaker"),
        ],
    },
    CodexChapter {
        id: "power-tools",
        title_en: "7. Power Tools: Fast Travel, ID Lookup, Packet Presets & Recorder",
        title_id: "7. Alat Lanjutan: Fast Travel, Pencarian ID, Preset Packet & Recorder",
        keywords: "tools fast travel private room lookup shop quest id live verified advisory packet presets spellcraft alchemy protocol recorder",
        bullets_en: &[
            "Tools -> Quick Jumps provides categorized Precision Fast Travel directly to boss/NPC cells (Nulgath m12, Twins, Taro, Swindle, TimeInn r3) with an optional Private Room number + randomizer.",
            "Tools -> Quest & Shop ID Lookup merges verified catalog shops, all 26 mission quests, curated utility IDs, and live Protocol Recorder captures with clear Live-Verified vs Advisory badges and 1-click Load Shop / Accept Quest / Copy ID.",
            "Packets -> Presets lets you send safe standard AQW packets (Load Shop, Silent Bank Sync, Accept/Complete Quest, Spellcraft Scroll of Enrage/Decay, Alchemy Craft, Rest) with your live Room ID filled automatically.",
            "Enable Tools -> Live Protocol Recorder while opening shops or quests in-game to capture verified ShopID, QuestID, and Enhancement ProcID dumps.",
        ],
        bullets_id: &[
            "Alat -> Fast Travel Cepat menyediakan teleport presisi langsung ke cell boss/NPC (Nulgath m12, Twins, Taro, Swindle, TimeInn r3) lengkap dengan opsi Room Privat + tombol acak.",
            "Alat -> Pencarian ID Quest & Shop menggabungkan shop terverifikasi, 26 misi bawaan, ID populer, serta tangkapan live Protocol Recorder lengkap dengan badge Live-Verified vs Advisory dan 1-klik Buka Shop / Ambil Quest / Salin ID.",
            "Packet -> Preset memudahkan kirim paket standar AQW yang aman (Buka Shop, Sinkron Bank Senyap, Ambil/Selesaikan Quest, Spellcraft Scroll of Enrage/Decay, Alchemy, Rest) dengan Room ID aktif terisi otomatis.",
            "Aktifkan Alat -> Perekam Protokol Live saat membuka shop atau quest di dalam game untuk menangkap bukti ShopID, QuestID, dan ProcID terverifikasi.",
        ],
        actions: &[
            CodexAction::SwitchPanel(
                RailPanel::Tools,
                "Open Tools & Lookup",
                "Buka Alat & Pencarian ID",
            ),
            CodexAction::SwitchPanel(
                RailPanel::Packets,
                "Open Packet Presets",
                "Buka Preset Packet",
            ),
        ],
    },
    CodexChapter {
        id: "ioda",
        title_en: "8. IoDA Anti-Regret Strategy",
        title_id: "8. Strategi Penting IoDA",
        keywords: "ioda bonus chest rare nsod trap wheel doom 15 years",
        bullets_en: &[
            "Avoid the (IoDA) tag trap: items claimed via IoDA cannot unlock badges, merge variants, or follow-up quests (never IoDA NSoD if you want multiple +51% Forge weapon copies).",
            "Your first 6 IoDA redemptions each grant +1 Bonus IoDA automatically, so 15 Years Played gives 2 IoDAs.",
            "Never spend an IoDA on seasonal or easily farmable gear (Polly Roger, Shogun Paragon Pet, Vampire Lord). Prioritize 10k AC Rare Collection Chests or permanently rare farming pets.",
        ],
        bullets_id: &[
            "Hindari jebakan tag (IoDA): item hasil IoDA tidak membuka badge, merge variant, atau quest lanjutan (jangan IoDA NSoD jika ingin banyak senjata +51% untuk variasi Forge).",
            "6 penukaran IoDA pertama otomatis memberi +1 Bonus IoDA, jadi 15 Years Played langsung memberi total 2 IoDA.",
            "Jangan pakai IoDA untuk item musiman atau yang mudah di-farm (Polly Roger, Shogun Paragon Pet, Vampire Lord). Prioritaskan Rare Collection Chest 10k AC atau rare farming pet permanen.",
        ],
        actions: &[CodexAction::SwitchPanel(
            RailPanel::Audit,
            "Open Book of Lore / IoDA",
            "Buka Book of Lore / IoDA",
        )],
    },
    CodexChapter {
        id: "shortcuts-ai",
        title_en: "9. AC Efficiency, Farming Shortcuts & AI Strategy Assistant",
        title_id: "9. Hemat AC, Jalan Pintas Farm & Asisten Strategi AI",
        keywords: "ac legion 120 undead warrior lightcaster boost ladder bboa timeinn apotheosis ai bridge chatgpt gemini claude prompt json",
        bullets_en: &[
            "120 AC Undead Legion Trick: pre-farm 200 Combat Trophies in /join bludrutbrawl, buy Undead Warrior (1,200 ACs), finish Fail to the King within 24h, then sell Undead Warrior back for 1,080 ACs.",
            "Fastest +51% dmgAll Weapon: run daily TimeInn Ultra Trio (/join timeinn) for 24 days to craft Exalted Apotheosis (+51% dmgAll).",
            "Zero-API-Key AI Strategy Assistant (Audit -> Builder): click Copy Account Context, paste into ChatGPT / Gemini / Claude, then paste the JSON reply back to validate & compile into a safe .gbot.",
        ],
        bullets_id: &[
            "Trik Undead Legion 120 AC: farm dulu 200 Combat Trophies di /join bludrutbrawl, beli Undead Warrior (1.200 AC), selesaikan Fail to the King dalam <24 jam, lalu jual kembali (kembali 1.080 AC).",
            "Senjata +51% dmgAll tercepat: jalankan daily Ultra Trio di /join timeinn selama 24 hari untuk membuat Exalted Apotheosis.",
            "Asisten Strategi AI Tanpa API Key (Audit -> Builder): klik Salin Konteks Akun, kirim ke ChatGPT / Gemini / Claude, lalu tempel balasan JSON untuk validasi & penyusunan .gbot secara aman.",
        ],
        actions: &[
            CodexAction::JoinMap("underworld"),
            CodexAction::JoinMap("timeinn"),
            CodexAction::OpenMission("bboa-aranx", "Build BBoA +30%", "Buat Misi BBoA +30%"),
        ],
    },
    CodexChapter {
        id: "acronyms-updates",
        title_en: "10. AQW Acronyms Glossary, Boost Rules & Release Updates",
        title_id: "10. Glosarium Singkatan AQW, Aturan Boost & Pembaruan Rilis",
        keywords: "acronym glossary loo ap sc lr vhl vdk cav ai ke hbv sos pcm css dot rgow nsod blod sdka ea tlapd gold cap valencia museum github release update sha256",
        bullets_en: &[
            "Core Classes: LOO = Lord of Order, AP = ArchPaladin, SC = StoneCrusher, LR = Legion Revenant, VHL = Void Highlord, VDK = Verus DoomKnight, CAv = Chaos Avenger, DoT = Dragon of Time, AI = Arcana Invoker, KE = King's Echo, HBV = Hollowborn Vindicator, SoS = Sovereign of Storms, CSS = Chrono ShadowHunter/Slayer, PCM = Phantom Chronomancer.",
            "Endgame Gear & Events: NSoD = Necrotic Sword of Doom (+51%), EA = Exalted Apotheosis (+51%), BLoD = Blinding Light of Destiny (+75% Undead), SDKA = Sepulchure's DoomKnight Armor, RGoW = Radiant Goddess of War, TLaPD = Talk Like a Pirate Day (September).",
            "Official AE Boost Rules: Server x Consumable x Item boosts multiply (2x server x 2x personal = 4x). Damage boosts apply ONLY to direct damage, heals & self-damage; DoT and HoT are NOT amplified. Gold Cap is 100,000,000.",
            "Visit Valencia in /join museum to redeem free public codes (W1shb0n3, Oicu812, kickaxe, sirbuh, aprilfools). Check Options -> GrimForge anytime for GitHub Release update notifications and official SHA-256 verification hashes.",
        ],
        bullets_id: &[
            "Class Inti: LOO = Lord of Order, AP = ArchPaladin, SC = StoneCrusher, LR = Legion Revenant, VHL = Void Highlord, VDK = Verus DoomKnight, CAv = Chaos Avenger, DoT = Dragon of Time, AI = Arcana Invoker, KE = King's Echo, HBV = Hollowborn Vindicator, SoS = Sovereign of Storms, CSS = Chrono ShadowHunter/Slayer, PCM = Phantom Chronomancer.",
            "Gear & Event Endgame: NSoD = Necrotic Sword of Doom (+51%), EA = Exalted Apotheosis (+51%), BLoD = Blinding Light of Destiny (+75% Undead), SDKA = Sepulchure's DoomKnight Armor, RGoW = Radiant Goddess of War, TLaPD = Talk Like a Pirate Day (September).",
            "Aturan Resmi Boost AE: Boost Server x Consumable x Item saling dikalikan (2x server x 2x personal = 4x). Damage boost HANYA berlaku untuk direct damage, heal, & self-damage; DoT dan HoT TIDAK diperkuat. Batas Gold resmi adalah 100.000.000.",
            "Kunjungi Valencia di /join museum untuk klaim kode gratis publik (W1shb0n3, Oicu812, kickaxe, sirbuh, aprilfools). Cek Opsi -> GrimForge kapan saja untuk notifikasi rilis GitHub terbaru beserta hash verifikasi SHA-256 resmi.",
        ],
        actions: &[
            CodexAction::JoinMap("museum"),
            CodexAction::SwitchPanel(
                RailPanel::Options,
                "Check Release Updates",
                "Cek Pembaruan Rilis",
            ),
        ],
    },
];

pub fn show(
    ui: &mut Ui,
    bot: &Arc<Bot>,
    state: &mut PanelState,
    locale: Locale,
    s: &Strings,
    output: &mut ShellOutput,
) {
    let is_id = matches!(locale, Locale::IdId);
    section_header(ui, "GRIMFORGE CODEX");
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
        aqw_pill(
            ui,
            &format!("GrimForge v{GRIMFORGE_RELEASE_VERSION}"),
            AqwPalette::GOLD_SOFT,
        );
        let ch_lbl = if is_id {
            format!("{} Bab Panduan", CHAPTERS.len())
        } else {
            format!("{} Guide Chapters", CHAPTERS.len())
        };
        aqw_pill(ui, &ch_lbl, AqwPalette::CLASS_CYAN);
    });
    ui.add_space(3.0);

    aqw_text_input(
        ui,
        &mut state.codex_search,
        s.ph_search_codex,
        ui.available_width(),
    );
    ui.add_space(4.0);

    let q = state.codex_search.trim().to_ascii_lowercase();
    let mut matched_any = false;

    for chapter in CHAPTERS {
        let title = if is_id {
            chapter.title_id
        } else {
            chapter.title_en
        };
        let bullets = if is_id {
            chapter.bullets_id
        } else {
            chapter.bullets_en
        };
        let matches_query = q.is_empty()
            || title.to_ascii_lowercase().contains(&q)
            || chapter.keywords.contains(&q)
            || bullets.iter().any(|b| b.to_ascii_lowercase().contains(&q));
        if !matches_query {
            continue;
        }
        matched_any = true;

        aqw_card(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add(
                Label::new(
                    RichText::new(title)
                        .size(12.5)
                        .strong()
                        .color(AqwPalette::GOLD_TEXT),
                )
                .wrap(),
            );
            aqw_inset_box(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.5;
                for bullet in bullets {
                    ui.add(
                        Label::new(
                            RichText::new(format!("• {bullet}"))
                                .size(11.5)
                                .color(AqwPalette::TEXT_PRIMARY),
                        )
                        .wrap(),
                    );
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 4.0);
                for action in chapter.actions {
                    match *action {
                        CodexAction::JoinMap(map) => {
                            if aqw_map_jump_btn(ui, map).clicked() {
                                bot.spawn_flash_action(
                                    "joinMap",
                                    vec![
                                        FlashArg::from(map),
                                        FlashArg::from("Enter"),
                                        FlashArg::from("Spawn"),
                                    ],
                                );
                            }
                        }
                        CodexAction::SwitchPanel(panel, label_en, label_id) => {
                            let label = if is_id { label_id } else { label_en };
                            if aqw_secondary_btn(ui, label, false, 22.0).clicked() {
                                if chapter.id == "hard-farm" && panel == RailPanel::Audit {
                                    state.audit_tab = AuditTab::Gaps;
                                } else if chapter.id == "ioda" && panel == RailPanel::Audit {
                                    state.audit_tab = AuditTab::BookOfLore;
                                } else if chapter.id == "acronyms-updates"
                                    && panel == RailPanel::Options
                                {
                                    state.options_sub_tab = crate::panels::OptionsSubTab::GrimForge;
                                }
                                output.switch_panel = Some(panel);
                            }
                        }
                        CodexAction::OpenMission(mission_id, label_en, label_id) => {
                            let label = if is_id { label_id } else { label_en };
                            if aqw_secondary_btn(ui, label, false, 22.0).clicked() {
                                state.selected_mission_id = mission_id.to_string();
                                state.audit_tab = AuditTab::Builder;
                                output.switch_panel = Some(RailPanel::Audit);
                            }
                        }
                    }
                }
            });
        });
    }

    if !matched_any {
        aqw_card(ui, |ui| {
            ui.label(
                RichText::new(s.msg_no_codex_match)
                    .size(12.0)
                    .color(Color32::GRAY),
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_chapters_are_complete_bilingual_and_cover_v10_features() {
        assert!(CHAPTERS.len() >= 10);
        for required in ["hard-farm", "smart-bot", "power-tools", "acronyms-updates"] {
            assert!(
                CHAPTERS.iter().any(|c| c.id == required),
                "Codex missing required chapter '{required}'"
            );
        }
        for ch in CHAPTERS {
            assert!(!ch.title_en.trim().is_empty());
            assert!(!ch.title_id.trim().is_empty());
            assert!(!ch.bullets_en.is_empty());
            assert_eq!(ch.bullets_en.len(), ch.bullets_id.len());
            for text in ch
                .bullets_en
                .iter()
                .chain(ch.bullets_id.iter())
                .copied()
                .chain([ch.title_en, ch.title_id])
            {
                assert!(!text.contains('—'), "em-dash found in Codex: {text}");
            }
        }
    }
}
