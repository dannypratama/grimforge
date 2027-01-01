//! In-App Interactive Guide ("GrimForge Codex"):
//! Zero external Markdown parser crates, zero modals, 100% bilingual (`en-US` / `id-ID`),
//! categorized into 6 domains with collapsible accordion chapters, acronym-aware search,
//! 14 curated guides covering GrimForge v1.0.0, and a live searchable AQW Acronyms Directory.

use crate::ShellOutput;
use crate::i18n::{Locale, Strings};
use crate::panels::{AuditTab, PanelState};
use crate::rail::RailPanel;
use crate::theme::{
    AqwPalette, StatusIcon, aqw_card, aqw_collapsible_header, aqw_inset_box, aqw_map_jump_btn,
    aqw_pill, aqw_secondary_btn, aqw_text_input, section_header,
};
use egui::{Color32, Label, RichText, ScrollArea, Ui, vec2};
use grimforge_core::{
    AcronymCategory, GRIMFORGE_RELEASE_VERSION, embedded_acronyms, matches_with_acronyms,
    search_acronyms,
};
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CodexCategory {
    GettingStarted,
    ProgressionGear,
    CombatUltras,
    FarmingEconomy,
    AutomationTools,
    ReferenceGlossary,
}

impl CodexCategory {
    pub const ALL: [Self; 6] = [
        Self::GettingStarted,
        Self::ProgressionGear,
        Self::CombatUltras,
        Self::FarmingEconomy,
        Self::AutomationTools,
        Self::ReferenceGlossary,
    ];

    #[must_use]
    pub const fn label(self, is_id: bool) -> &'static str {
        match (self, is_id) {
            (Self::GettingStarted, false) => "Start Here",
            (Self::GettingStarted, true) => "Mulai Cepat",
            (Self::ProgressionGear, false) => "Gear & Forge",
            (Self::ProgressionGear, true) => "Gear & Forge",
            (Self::CombatUltras, false) => "Combat & Ultras",
            (Self::CombatUltras, true) => "Tempur & Ultra",
            (Self::FarmingEconomy, false) => "Farming & AC",
            (Self::FarmingEconomy, true) => "Farm & AC",
            (Self::AutomationTools, false) => "Bots & Tools",
            (Self::AutomationTools, true) => "Bot & Alat",
            (Self::ReferenceGlossary, false) => "Acronyms",
            (Self::ReferenceGlossary, true) => "Singkatan",
        }
    }
}

#[derive(Clone, Copy)]
enum CodexAction {
    JoinMap(&'static str),
    SwitchPanel(RailPanel, &'static str, &'static str),
    OpenMission(&'static str, &'static str, &'static str),
}

struct CodexChapter {
    id: &'static str,
    category: CodexCategory,
    title_en: &'static str,
    title_id: &'static str,
    keywords: &'static str,
    bullets_en: &'static [&'static str],
    bullets_id: &'static [&'static str],
    actions: &'static [CodexAction],
}

const CHAPTERS: &[CodexChapter] = &[
    // --- Getting Started ---
    CodexChapter {
        id: "quickstart",
        category: CodexCategory::GettingStarted,
        title_en: "1. Quickstart Workflow (Sync -> Audit -> Equip -> Bot)",
        title_id: "1. Alur Cepat (Sinkron -> Audit -> Loadout -> Bot)",
        keywords: "quickstart start sync bank audit loadout gbot beginner mulai sinkron zen",
        bullets_en: &[
            "Click Sync in the top header once you are standing inside a map. GrimForge loads your Bank silently via packet without leaving popups open.",
            "Check Audit -> Book of Lore first: Badges & Years (Years Played 6-18 + live CharPage Badge Vault for HeroMart, LQS, Bonus Pack, Support & Epic shops), Account Value (Wheel of Doom WIoDA progress, Bonus Package Advisor, Free 1,500 AC/yr, Valencia codes), and IoDA Advisor.",
            "Use Loadout -> Equip Loadout to automatically unbank, enhance verified low-level boost items, and equip your optimal damage or resource stack.",
            "Toggle Compact (480px) vs Wide (760px) per panel on Desktop (or landscape tablets), or press Ctrl+F12 for Zen Mode when playing manually.",
        ],
        bullets_id: &[
            "Klik Sinkron di header atas setelah karakter masuk map. GrimForge memuat Bank secara senyap lewat paket tanpa meninggalkan popup terbuka.",
            "Cek Audit -> Book of Lore lebih dulu: Badge & Tahun (Years Played 6-18 + Brankas Badge CharPage untuk HeroMart, LQS, Bonus Pack, Support & Epic), Nilai Akun (progress WIoDA Wheel of Doom, Advisor Bonus Package, 1.500 AC gratis/tahun, kode Valencia), dan Advisor IoDA.",
            "Gunakan Loadout -> Pasang Loadout untuk mengambil gear boost terbaik dari Bank, meng-enhance slot terverifikasi, lalu langsung memakainya.",
            "Ubah ukuran Ringkas (480px) vs Lebar (760px) per panel di Desktop (atau tablet landscape), atau tekan Ctrl+F12 untuk Mode Zen saat bermain manual.",
        ],
        actions: &[
            CodexAction::SwitchPanel(RailPanel::Audit, "Open Audit", "Buka Audit"),
            CodexAction::SwitchPanel(RailPanel::Loadout, "Open Loadout", "Buka Loadout"),
            CodexAction::JoinMap("battleon"),
        ],
    },
    CodexChapter {
        id: "desktop-mobile-controls",
        category: CodexCategory::GettingStarted,
        title_en: "2. Desktop & Android Touch Controls",
        title_id: "2. Kontrol Desktop & Layar Sentuh Android",
        keywords: "android mobile touch phone tablet rail collapse eco tab notch landscape portrait pin wider browser charpage sniper light sync",
        bullets_en: &[
            "On Android, tap `<` at the top of the 74dp rail to collapse GrimForge into a compact edge handle for full-screen AQW play (a green dot glows whenever Bot, Maid, or Auto Attack is active).",
            "Android includes a 4-second post-login grace window, skips heavy auto-CharPage fetches on login, supports opening CharPages and external AQW links in your phone browser, and offers Light Mobile Sync (manual sync only) in Options -> GrimForge.",
            "Stuck on a full AQW server like Artix or Yorumi? Use Options -> Gameplay & Render -> Server Sniper on the login screen to retry joining automatically every 2.5s until a slot opens.",
            "Pin keeps the dock open while you click or tap inside the AQW game world. Both Compact (480px) and Wide (760px) layouts adapt cleanly across Bot Manager, Smart Combat, and Builder.",
        ],
        bullets_id: &[
            "Di Android, ketuk `<` di bagian atas rail 74dp untuk melipat GrimForge menjadi handle tepi kecil agar layar AQW penuh (titik hijau menyala saat Bot, Maid, atau Auto Attack aktif).",
            "Android kini memiliki jeda 4 detik pasca-login, melewati fetch CharPage berat saat awal masuk, mendukung buka CharPage/tautan AQW ke browser HP, dan menyediakan Mode Hemat Mobile (sinkron manual saja) di Opsi -> GrimForge.",
            "Susah masuk server AQW penuh seperti Artix atau Yorumi? Gunakan Opsi -> Gameplay & Render -> Server Sniper di layar login untuk mencoba masuk otomatis tiap 2,5 detik sampai slot terbuka.",
            "Pin menahan panel tetap terbuka saat kamu mengklik area game AQW. Tampilan Ringkas (480px) maupun Lebar (760px) kini rapi di Bot Manager, Smart Combat, dan Builder.",
        ],
        actions: &[CodexAction::SwitchPanel(
            RailPanel::Options,
            "Open Options",
            "Buka Opsi",
        )],
    },
    // --- Progression & Gear ---
    CodexChapter {
        id: "enhancements",
        category: CodexCategory::ProgressionGear,
        title_en: "3. Enhancements & 19 Forge Roadmap (Incl. Ravenous & Hearty)",
        title_id: "3. Panduan Enhancement & 19 Forge (Termasuk Ravenous & Hearty)",
        keywords: "enhancement forge awe lucky wizard valiance vim pneuma anima penitence acheron dauntless elysium ravenous hearty blacksmithing museum enhance all 5 slot loadout",
        bullets_en: &[
            "Only 4 slots carry enhancements: Class, Weapon, Helm, and Cape. Loadout now optimizes all 5 boost slots together (Weapon, Armor, Helm, Cape, Pet) so your primary goal stacks with complementary XP/CP/Rep/Gold boosts automatically.",
            "Below Lv 50, stick to Standard enhancements (Lucky / Wizard). At Lv 50+, unlock Awe Enhancements at /join museum (Blade of Awe). Use Enhance All in Loadout to batch-upgrade outdated classes or boost gear in 1 click.",
            "Unlock all 19 Forge Enhancements at /join forge (updated for 2025/2026 BiS meta: Anima/Vim for physical DPS, Pneuma/Examen for casters, Valiance/Elysium/Dauntless/Ravenous for endgame weapons).",
            "Forge Protection Guard prevents Auto-Enhance from overwriting any Forge proc. Forge already equipped on your gear is auto-detected on Sync, and you can toggle extra unlocks in Options -> GrimForge.",
        ],
        bullets_id: &[
            "Hanya 4 slot yang memakai enhancement: Class, Weapon, Helm, dan Cape. Loadout kini mengoptimalkan 5 slot boost sekaligus (Weapon, Armor, Helm, Cape, Pet) agar target utama tetap berpadu dengan boost XP/CP/Rep/Gold.",
            "Di bawah Lv 50, pakai Standard (Lucky / Wizard). Mulai Lv 50+, buka Awe Enhancements di /join museum (Blade of Awe). Gunakan Enhance Semua di Loadout untuk memperbarui banyak class atau boost gear sekaligus dalam 1 klik.",
            "Buka seluruh 19 Forge Enhancements di /join forge (diperbarui sesuai meta BiS 2025/2026: Anima/Vim untuk DPS fisik, Pneuma/Examen untuk caster, Valiance/Elysium/Dauntless/Ravenous untuk senjata endgame).",
            "Forge Protection Guard mencegah Auto-Enhance menimpa proc Forge. Forge yang sudah terpasang di gear otomatis terdeteksi saat Sinkron, dan unlock tambahan bisa diatur di Opsi -> GrimForge.",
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
        category: CodexCategory::ProgressionGear,
        title_en: "4. Dependency Tree, 32 Hard-Farms & 47-Faction Roadmap",
        title_id: "4. Pohon Syarat, 32 Hard-Farm & Panduan 47 Faction",
        keywords: "hard farm material calculator nsod blod vhl lr archmage vdk rgow sdka awescended ennh afdl hotlb utility set dependency tree faction rep",
        bullets_en: &[
            "Audit -> Gaps packs 3 tools: the 21-target Tri-State Dependency Tree, the 32-target Hard-Farm Material Calculator (incl. Utility / Set: Awescended, ENNH, HotLB, ADK, Drakath's Armor, Sepulchure's Helm), and the 47-Faction Reputation Roadmap.",
            "Owned reagent counts sum across Inventory + Bank automatically using Wiki suffix normalization ((0 AC), (Merge), (Legend)), and search supports AQW acronyms (type ENNH, NSoD, LR, AFDL).",
            "Collection Filters (Non-Legend, AC Only, Non-Rare, Non-Seasonal) automatically align Non-Legend with your live Membership status.",
            "In the Faction Roadmap, Critical/High/Medium progression factions appear first; toggle Show Low-Priority Factions whenever you want to clear classic or cosmetic reps.",
        ],
        bullets_id: &[
            "Audit -> Target & Progresi memuat 3 alat: Pohon Syarat 21 target, Kalkulator Bahan Hard-Farm 32 target (termasuk Utility / Set: Awescended, ENNH, HotLB, ADK, Drakath's Armor, Sepulchure's Helm), dan Panduan 47 Faction.",
            "Jumlah bahan otomatis menjumlahkan stok Inventory + Bank dengan normalisasi suffix Wiki ((0 AC), (Merge), (Legend)), dan kolom cari mendukung singkatan AQW (ketik ENNH, NSoD, LR, AFDL).",
            "Filter Koleksi (Non-Legend, Khusus AC, Non-Rare, Non-Seasonal) otomatis menyelaraskan Non-Legend dengan status Membership live.",
            "Di Panduan Faction, faction Critical/High/Medium tampil lebih dulu; nyalakan Tampilkan Faction Prioritas Rendah saat ingin menyelesaikan rep klasik atau kosmetik.",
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
        id: "boost-math",
        category: CodexCategory::ProgressionGear,
        title_en: "5. Boost Stacking Math & Gear Progression Ladder",
        title_id: "5. Rumus Tumpuk Boost & Tangga Gear Boost",
        keywords: "boost stacking dmgall racial multiplier polly roger bboa exalted apotheosis nsod rgow fire champion hotlb",
        bullets_en: &[
            "Same-category boosts never stack (only the highest equipped item counts). However, dmgAll multiplies with matching Racial damage (e.g. +51% dmgAll x +50% Dragonkin = +126.5% total damage).",
            "Official AE Rule: Damage boosts apply to direct damage, heals, and self-damage ONLY. DoT and HoT ticks are not amplified by dmgAll/racial gear.",
            "Fastest progression ladder: Burning Blade (+15%) or 11-Year Blades of Honor (+25%) -> BBoA (+30%) -> TimeInn Exalted Apotheosis (+51%) -> NSoD (+51% variants) + RGoW (+50% all tagged armor).",
            "Server x Consumable x Item boosts multiply for resource gains (2x server x 2x personal boost = 4x XP/Gold/Rep/CP).",
        ],
        bullets_id: &[
            "Boost dengan kategori yang sama tidak menumpuk (hanya item tertinggi yang dihitung). Namun dmgAll dikalikan dengan Racial yang cocok (mis. +51% dmgAll x +50% Dragonkin = +126.5% damage).",
            "Aturan Resmi AE: Damage boost hanya berlaku untuk direct damage, heal, dan self-damage. Tick DoT dan HoT tidak diperkuat oleh gear dmgAll/racial.",
            "Tangga progresi tercepat: Burning Blade (+15%) atau Blades of Honor 11 Tahun (+25%) -> BBoA (+30%) -> Exalted Apotheosis TimeInn (+51%) -> varian NSoD (+51%) + RGoW (+50% semua ras).",
            "Boost Server x Consumable x Item saling dikalikan untuk resource (2x server x 2x boost pribadi = 4x XP/Gold/Rep/CP).",
        ],
        actions: &[
            CodexAction::SwitchPanel(
                RailPanel::Loadout,
                "Open Loadout Solver",
                "Buka Solver Loadout",
            ),
            CodexAction::JoinMap("timeinn"),
            CodexAction::OpenMission("bboa-aranx", "Build BBoA +30%", "Buat Misi BBoA +30%"),
        ],
    },
    // --- Combat & Ultras ---
    CodexChapter {
        id: "ultra-maid",
        category: CodexCategory::CombatUltras,
        title_en: "6. Multi-Comp Ultra War Room & Maid Remake Push",
        title_id: "6. Ultra War Room Multi-Comp & Maid Remake Push",
        keywords: "ultra war room variant 4-taunt 3-taunt 2-taunt 1.5-taunt red zone speaker gramiel dage drakath nulgath darkon maid lfg scroll enrage",
        bullets_en: &[
            "Party -> Ultra War Room works solo or multi-tab. Bosses with multiple meta strategies (Speaker 4/3/2/1.5-Taunt, Darkon, Dage, Nulgath, Drakath) now include a Strategy Variant selector.",
            "Switching the active Strategy Variant automatically updates the 4 class slots, required Forge enhancements, consumable readiness checks, Taunt Rotation Charts (including 1.5-Taunt Red-Zone counting), and the Copy LFG string.",
            "In Party -> Synergy & Patcher, keep Match Active Ultra Strategy enabled so Maid Remake Multi-Tab Push deploys your exact selected variant roles to synced follower tabs.",
        ],
        bullets_id: &[
            "Party -> Ultra War Room bisa dipakai untuk 1 akun maupun multi-tab. Boss dengan beberapa strategi meta (Speaker 4/3/2/1.5-Taunt, Darkon, Dage, Nulgath, Drakath) kini memiliki pemilih Variasi Strategi.",
            "Mengganti Variasi Strategi otomatis memperbarui 4 slot class, enhancement Forge, cek stok consumable, Tabel Rotasi Taunt (termasuk hitungan Zona Merah 1.5-Taunt), dan teks Salin LFG.",
            "Di Party -> Sinergi & Patcher, aktifkan Ikuti Strategi Ultra Aktif agar Maid Remake Multi-Tab Push langsung mengirim peran varian pilihanmu ke tab follower.",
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
        id: "chrono-guide",
        category: CodexCategory::CombatUltras,
        title_en: "7. Choosing a Chronomancer & TCM Modes",
        title_id: "7. Memilih Chronomancer & Mode TCM",
        keywords: "chrono chronomancer css csh ssot swot tcm ccm paradise power transience ecm cmp qcm pcm ncm timekeeper tk heromart 6000 ac",
        bullets_en: &[
            "Best all-round / Ultra DPS: Chrono ShadowSlayer/Hunter (CSS/CSH). High sustained gunslinger rotation, viable in almost every Ultra and fast solo.",
            "Easiest dodge solo: TimeKeeper (TK) with Vim + Lament + Valiance/Lacerate for low-effort high-HP boss farming.",
            "Ultra support/healer: Quantum Chronomancer (QCM) for offensive debuff/DPS amps, Obsidian Paladin Chronomancer (PCM) for defensive sustain.",
            "Dedicated farming: NeChronomancer (NCM). For highest skill-ceiling burst, Timeless/Corrupted Chronomancer (TCM/CCM) uses 3 hourglass modes: Paradise (safe sustain/defensive), Power (balanced burst), and Transience (extreme nuke + high dodge risk).",
        ],
        bullets_id: &[
            "DPS serba bisa / Ultra terbaik: Chrono ShadowSlayer/Hunter (CSS/CSH). Rotasi cepat, kuat di hampir semua Ultra dan solo boss.",
            "Solo dodge paling santai: TimeKeeper (TK) dengan Vim + Lament + Valiance/Lacerate untuk boss HP tinggi tanpa repot.",
            "Support/healer Ultra: Quantum Chronomancer (QCM) untuk amplifikasi DPS/debuff tim, Obsidian Paladin Chronomancer (PCM) untuk heal dan pertahanan.",
            "Khusus farming: NeChronomancer (NCM). Untuk burst tertinggi, Timeless/Corrupted Chronomancer (TCM/CCM) memakai 3 mode hourglass: Paradise (aman/sustain), Power (burst seimbang), dan Transience (nuke ekstrem dengan risiko dodge tinggi).",
        ],
        actions: &[
            CodexAction::JoinMap("heromart"),
            CodexAction::SwitchPanel(
                RailPanel::Loadout,
                "Check Class Loadouts",
                "Cek Loadout Class",
            ),
        ],
    },
    CodexChapter {
        id: "combat-models-consumables",
        category: CodexCategory::CombatUltras,
        title_en: "8. Combat Stat Models, DoT Scaling & Consumables",
        title_id: "8. Model Stat Tempur, Skala DoT & Consumables",
        keywords: "stat model tank dodge power melee caster luck hybrid dot ap sp potion tonic elixir philtre scroll enrage fate sage battle malevolence honor",
        bullets_en: &[
            "AQW classes follow 8 stat archetypes: Tank Melee, Dodge Melee, Power Melee, Offensive Caster, Defensive Caster, Power Caster, Luck Hybrid (dominant endgame crit DPS), and Full Hybrid.",
            "Skills scale off Attack Power (AP), Spell Power (SP), or Hybrid (AP+SP). DoT ticks cannot crit and scale with AP/SP instead of crit multiplier, making them reliable against high-defense targets.",
            "Always stock 4 complementary consumable slots for Ultras: Tonics (Fate/Sage/Might/Body), Elixirs (Potent Battle/Malevolence/Destruction), Potions/Philtres (Potent Honor/Malice, Felicitous Philtre for Ultra Dage), and Scrolls (Scroll of Enrage / Life Steal / Decay).",
        ],
        bullets_id: &[
            "Class AQW mengikuti 8 arketipe stat: Tank Melee, Dodge Melee, Power Melee, Offensive Caster, Defensive Caster, Power Caster, Luck Hybrid (DPS crit endgame dominan), dan Full Hybrid.",
            "Skill berskala dari Attack Power (AP), Spell Power (SP), atau Hybrid (AP+SP). Tick DoT tidak bisa crit dan berskala dari AP/SP bukan crit multiplier, sehingga stabil melawan target defense tinggi.",
            "Selalu siapkan 4 slot consumable untuk Ultra: Tonic (Fate/Sage/Might/Body), Elixir (Potent Battle/Malevolence/Destruction), Potion/Philtre (Potent Honor/Malice, Felicitous Philtre untuk Ultra Dage), dan Scroll (Scroll of Enrage / Life Steal / Decay).",
        ],
        actions: &[
            CodexAction::JoinMap("alchemyacademy"),
            CodexAction::JoinMap("spellcraft"),
        ],
    },
    // --- Farming & Economy ---
    CodexChapter {
        id: "nation-reagents",
        category: CodexCategory::FarmingEconomy,
        title_en: "9. Nation Reagent Farming Matrix (F2P vs Pet)",
        title_id: "9. Matriks Farm Reagent Nation (F2P vs Pet)",
        keywords: "nulgath nation reagent matrix crag bamboozle birthday gift uni 13 dcs tg bga totem diamond voucher swindle tercessuinotlim",
        bullets_en: &[
            "Fastest F2P foundation: stack 'Supplies to Spin the Wheel of Chance' (Escherion Helm) + 'The Assistant' (Gold dump) + daily 'Wrong Turn at Voidbuquerque' in /join originul for balanced Diamonds, Tainted Gems, DCS, and Blood Gems.",
            "Seasonal high-ROI pet: Nulgath's Birthday Gift (1,500 ACs, Jan-Feb) unlocks 'New Worlds, New Opportunities' (fast multi-reagent farm without Crag).",
            "Top paid/IoDA convenience: Crag & Bamboozle makes Uni 13 guaranteed via Diamond Exchange and accelerates Blood Gems/Totems dramatically.",
            "Watch stack caps closely: Uni 13 (13), Blood Gem (100), Totem (100), Voucher non-mem (1), Diamond/TG/DCS (1,000). Use Bot -> Farm Monitor Near-Cap alerts so drops are never wasted.",
        ],
        bullets_id: &[
            "Jalur F2P tercepat: gabungkan 'Supplies to Spin the Wheel of Chance' (Escherion Helm) + 'The Assistant' (tukar Gold) + daily 'Wrong Turn at Voidbuquerque' di /join originul untuk Diamond, Tainted Gem, DCS, dan Blood Gem.",
            "Pet musiman ROI tinggi: Nulgath's Birthday Gift (1.500 AC, Jan-Feb) membuka quest 'New Worlds, New Opportunities' (multi-reagent cepat tanpa Crag).",
            "Jalur tercepat berbayar/IoDA: Crag & Bamboozle membuat Uni 13 pasti didapat lewat Diamond Exchange dan mempercepat Blood Gem/Totem drastis.",
            "Perhatikan batas stack: Uni 13 (13), Blood Gem (100), Totem (100), Voucher non-mem (1), Diamond/TG/DCS (1.000). Nyalakan peringatan Near-Cap di Monitor Farm agar drop tidak terbuang.",
        ],
        actions: &[
            CodexAction::JoinMap("tercessuinotlim"),
            CodexAction::JoinMap("originul"),
            CodexAction::JoinMap("escherion"),
        ],
    },
    CodexChapter {
        id: "live-telemetry",
        category: CodexCategory::FarmingEconomy,
        title_en: "10. Live Server Boosts (4x Stacker), Dailies & Farm Monitor",
        title_id: "10. Server Boost Live (4x Stacker), Daily Hub & Monitor Farm",
        keywords: "server boost 4x calendar est reset daily weekly farm monitor eta cdf drop rate near cap gold templeshrine astralshrine gramiel",
        bullets_en: &[
            "Audit -> Overview shows real-time AQW EST (UTC-5) Daily and Friday Weekly reset countdowns plus active Server Boosts parsed from artix.com/calendar/ (12h cache).",
            "When a 2x Server Boost matches a 2x Personal Boost in Inventory/Bank, the 4x Boost Stacker highlights the synergy.",
            "Daily Hub tracks 27 daily and weekly tasks (including Ultra Gramiel, GrimChallenge, TempleShrine, AstralShrine, and KathoolDepths) and compiles verified dailies into 1 adaptive .gbot.",
            "Bot -> Farm Monitor tracks Gold/hr, XP/hr, Kills/min, empirical drop rates, 90% CDF kill ETA, and Near-Cap alerts (90M+ Gold or 95%+ inventory stacks).",
        ],
        bullets_id: &[
            "Audit -> Ringkasan menampilkan hitung mundur reset Harian dan Mingguan (Jumat) EST (UTC-5) serta Server Boost aktif dari artix.com/calendar/ (cache 12 jam).",
            "Saat Server Boost 2x cocok dengan Personal Boost 2x di Inventory/Bank, 4x Boost Stacker menyorot sinerginya.",
            "Daily Hub melacak 27 tugas harian dan mingguan (termasuk Ultra Gramiel, GrimChallenge, TempleShrine, AstralShrine, dan KathoolDepths) serta menyusun daily terverifikasi menjadi 1 .gbot adaptif.",
            "Bot -> Monitor Farm memantau Gold/jam, XP/jam, Kill/menit, drop rate aktual, estimasi kill 90% CDF, dan peringatan Near-Cap (Gold 90M+ atau stack Inventory 95%+).",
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
        id: "membership-ac-wod",
        category: CodexCategory::FarmingEconomy,
        title_en: "11. Membership Checklist, Free 1,500 ACs & Wheel of Doom",
        title_id: "11. Daftar Wajib Membership, 1.500 AC Gratis & Wheel of Doom",
        keywords: "membership legend sdka chrono assassin dragonblade bonus package infinity titan firelord ragnar wheel of doom gears treasure potion free ac",
        bullets_en: &[
            "While Membership is active, farm permanent unlocks before expiry: SDKA (3x faster NSoD Void Auras), Chrono Assassin, DragonBlade of Nulgath, DeathKnight Lord daily, and BeastMaster/Skyguard reps.",
            "Members get 2 free 1hr boosts daily (Wheel of Doom Legend Spin + Ragnar in /join battleon) and unlock a Bonus Package at account.aq.com (best picks: Infinity Titan = SC clone, FireLord Summoner = BB clone, or a Bank Pet pack).",
            "Every account earns ~1,500 free ACs yearly: 500 Anniversary (Oct), 500 Frostval (Dec), and 500 Honourable Hero (Jan, zero 24h+ mutes/bans).",
            "Spin /join doom weekly with 3 free Gears of Doom. Trade extra 1hr XP boosts for Gold/Rep/CP boosts in the Merge Shop; 1,000 Treasure Potions redeem a WIoDA.",
        ],
        bullets_id: &[
            "Saat Membership aktif, kejar item permanen sebelum habis masa berlaku: SDKA (Void Aura NSoD 3x lebih cepat), Chrono Assassin, DragonBlade of Nulgath, daily DeathKnight Lord, serta rep BeastMaster/Skyguard.",
            "Member mendapat 2 boost 1 jam gratis tiap hari (Legend Spin Wheel of Doom + Ragnar di /join battleon) dan Bonus Package di account.aq.com (pilihan terbaik: Infinity Titan = klon SC, FireLord Summoner = klon BB, atau paket Bank Pet).",
            "Setiap akun mendapat ~1.500 AC gratis per tahun: 500 Anniversary (Okt), 500 Frostval (Des), dan 500 Honourable Hero (Jan, bebas mute/ban 24 jam+).",
            "Putar /join doom tiap minggu dengan 3 Gears of Doom gratis. Tukar boost XP 1 jam berlebih menjadi boost Gold/Rep/CP di Merge Shop; 1.000 Treasure Potions bisa ditukar WIoDA.",
        ],
        actions: &[
            CodexAction::JoinMap("doom"),
            CodexAction::JoinMap("battleon"),
        ],
    },
    CodexChapter {
        id: "ioda",
        category: CodexCategory::FarmingEconomy,
        title_en: "12. IoDA Anti-Regret & 120 AC Undead Legion Trick",
        title_id: "12. Strategi IoDA & Trik Undead Legion 120 AC",
        keywords: "ioda bonus chest rare nsod trap 15 years legion 120 undead warrior refund combat trophies",
        bullets_en: &[
            "Avoid the (IoDA) tag trap: IoDA-claimed items cannot unlock badges, merge variants, or follow-up quests (never IoDA NSoD if you want multiple +51% Forge weapon copies).",
            "Your first 6 IoDA redemptions each grant +1 Bonus IoDA automatically, so 15 Years Played gives 2 IoDAs total. Prioritize 10k AC Rare Collection Chests or rare farming pets (never seasonal items like Polly Roger).",
            "120 AC Undead Legion Trick: pre-farm 200 Combat Trophies in /join bludrutbrawl, buy Undead Warrior (1,200 ACs), finish Fail to the King within 24h, then sell it back for 1,080 ACs (net cost: 120 ACs).",
        ],
        bullets_id: &[
            "Hindari jebakan tag (IoDA): item hasil IoDA tidak membuka badge, merge variant, atau quest lanjutan (jangan IoDA NSoD jika ingin banyak senjata +51% untuk variasi Forge).",
            "6 penukaran IoDA pertama otomatis memberi +1 Bonus IoDA, jadi 15 Years Played langsung memberi 2 IoDA. Prioritaskan Rare Collection Chest 10k AC atau rare farming pet (hindari item musiman seperti Polly Roger).",
            "Trik Undead Legion 120 AC: farm dulu 200 Combat Trophies di /join bludrutbrawl, beli Undead Warrior (1.200 AC), selesaikan Fail to the King dalam <24 jam, lalu jual kembali (kembali 1.080 AC, modal bersih 120 AC).",
        ],
        actions: &[
            CodexAction::SwitchPanel(
                RailPanel::Audit,
                "Open Book of Lore / IoDA",
                "Buka Book of Lore / IoDA",
            ),
            CodexAction::JoinMap("underworld"),
        ],
    },
    // --- Automation & Tools ---
    CodexChapter {
        id: "smart-bot",
        category: CodexCategory::AutomationTools,
        title_en: "13. Smart Bot Library, Story Resume & Engine Safety",
        title_id: "13. Pustaka Bot Pintar, Story Resume & Keamanan Engine",
        keywords: "bot library gbot validator normalizer guard options relogin artix alteon yorumi story resume re-audit crash recovery patcher builder multi stage",
        bullets_en: &[
            "Bot opens straight into Bot Manager by default. Switch to Smart Bot for Crash Recovery, Live Farm Monitor, Smart Bot Library (with 1-click GrimForge-Pack Install/Update verified via SHA-256 on Windows & Android), and the Universal .gbot Patcher.",
            "Audit -> Builder and the AI Strategy Assistant now support multi-stage v2 .gbot compilation (startup Unbank, quest loops, BuyItem merge/shop steps, StopWhenOwned completion guards, and clean drops).",
            "Auto-Adapt to My Account injects your best owned class, skill rotation, and Pre-Flight boost gear in memory before loading without modifying original .gbot files on disk.",
            "Smart Story Resume trims completed story segments via live server checks, Bot Options Guard syncs live Gameplay toggles (including instant Lag Killer), and Tiered Auto-Relogin triggers strictly on real disconnects.",
        ],
        bullets_id: &[
            "Tab Bot kini langsung membuka Bot Manager sebagai tampilan utama. Pindah ke Smart Bot untuk Crash Recovery, Monitor Farm, Pustaka Bot Pintar (dengan 1-klik Pasang/Perbarui GrimForge-Pack terverifikasi SHA-256 di Windows & Android), dan Patcher .gbot Universal.",
            "Audit -> Builder dan Asisten Strategi AI kini mendukung kompilasi .gbot multi-tahap v2 (Unbank awal, loop quest, langkah beli/merge BuyItem, penjaga StopWhenOwned, serta drop rapi).",
            "Auto-Adaptasi ke Akun menyisipkan class terbaik milikmu, rotasi skill optimal, dan Pre-Flight boost gear di memori sebelum bot dimuat tanpa mengubah file .gbot asli di disk.",
            "Smart Story Resume memangkas segmen story yang sudah tamat lewat cek server live, Bot Options Guard menyinkronkan opsi Gameplay instan (termasuk Lag Killer), dan Auto-Relogin hanya aktif saat disconnect asli.",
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
        id: "power-tools",
        category: CodexCategory::AutomationTools,
        title_en: "14. Power Tools, Packet Presets, Recorder & AI Bridge",
        title_id: "14. Alat Lanjutan, Preset Packet, Recorder & Asisten AI",
        keywords: "tools fast travel private room lookup shop quest id live verified advisory packet presets spellcraft alchemy protocol recorder ai bridge valencia codes update sha256 launcher loaders stepper ultra party",
        bullets_en: &[
            "Tools now opens as a categorized Tool Launcher with 1-line descriptions for every utility, plus collapsed Quick Jumps, acronym-aware ID Lookup, and Developer Tools (Live Protocol Recorder).",
            "Tools -> Loaders includes -/+ sequential ID stepper buttons (great for stepping quest chains without retyping) and a Clear button that resets both filter text and grabbed results.",
            "Options -> Gameplay & Render unifies gameplay toggles, 1-click presets, Server Sniper, and graphics/FPS/wallpaper settings in one place; Ultra & Party cleanly separates Ultra Boss Guide (for solo/group players) from Multi-Acc Maid.",
            "Visit Valencia in /join museum for free public codes (W1shb0n3, Oicu812, kickaxe, sirbuh, aprilfools). Check Options -> GrimForge for GitHub Release updates and official SHA-256 verification hashes.",
        ],
        bullets_id: &[
            "Alat kini terbuka sebagai Launcher Alat berkategori dengan deskripsi 1 baris untuk tiap fitur, dilengkapi Akses Cepat Map, Pencarian ID peka singkatan, dan Alat Pengembang (Perekam Protokol Live).",
            "Alat -> Loader dilengkapi tombol stepper ID -/+ berurutan (praktis untuk rangkaian quest tanpa mengetik ulang) dan tombol Hapus yang mereset filter serta daftar hasil grab.",
            "Opsi -> Gameplay & Render menyatukan toggle gameplay, preset 1-klik, Server Sniper, serta grafis/FPS/wallpaper di satu tempat; Ultra & Party memisahkan Panduan Ultra Boss dari Multi-Akun Maid secara jelas.",
            "Kunjungi Valencia di /join museum untuk kode gratis publik (W1shb0n3, Oicu812, kickaxe, sirbuh, aprilfools). Cek Opsi -> GrimForge untuk notifikasi rilis GitHub dan hash SHA-256 resmi.",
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
            CodexAction::JoinMap("museum"),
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
        let acronym_count = embedded_acronyms().map_or(0, |c| c.entries.len());
        let ch_lbl = if is_id {
            format!("{} Bab · {} Singkatan", CHAPTERS.len(), acronym_count)
        } else {
            format!("{} Chapters · {} Acronyms", CHAPTERS.len(), acronym_count)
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
    ui.add_space(3.0);

    // Category filter pills (compact & touch-friendly on both Desktop and Android)
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
        if aqw_secondary_btn(ui, s.btn_all, state.codex_category.is_none(), 21.0).clicked() {
            state.codex_category = None;
        }
        for cat in CodexCategory::ALL {
            if aqw_secondary_btn(
                ui,
                cat.label(is_id),
                state.codex_category == Some(cat),
                21.0,
            )
            .clicked()
            {
                state.codex_category = Some(cat);
            }
        }
    });
    ui.add_space(4.0);

    let q = state.codex_search.trim().to_string();
    let searching = !q.is_empty();
    let mut matched_any = false;

    let show_glossary = state.codex_category.is_none()
        || state.codex_category == Some(CodexCategory::ReferenceGlossary);

    if state.codex_category != Some(CodexCategory::ReferenceGlossary) {
        let mut last_cat: Option<CodexCategory> = None;
        for chapter in CHAPTERS {
            if let Some(selected_cat) = state.codex_category
                && chapter.category != selected_cat
            {
                continue;
            }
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
            let matches_query = !searching
                || matches_with_acronyms(&q, title)
                || matches_with_acronyms(&q, chapter.keywords)
                || bullets.iter().any(|b| matches_with_acronyms(&q, b));
            if !matches_query {
                continue;
            }
            matched_any = true;

            if state.codex_category.is_none() && last_cat != Some(chapter.category) {
                if last_cat.is_some() {
                    ui.add_space(2.0);
                }
                section_header(ui, chapter.category.label(is_id));
                last_cat = Some(chapter.category);
            }

            let mut expanded = searching || state.codex_expanded_chapters.contains(chapter.id);
            let prev_expanded = expanded;
            aqw_collapsible_header(
                ui,
                title,
                &mut expanded,
                Some((
                    StatusIcon::Info,
                    chapter.category.label(is_id),
                    AqwPalette::CLASS_CYAN,
                )),
            );
            if !searching && expanded != prev_expanded {
                if expanded {
                    state.codex_expanded_chapters.insert(chapter.id.to_string());
                } else {
                    state.codex_expanded_chapters.remove(chapter.id);
                }
            }

            if expanded {
                aqw_card(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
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
                                        } else if chapter.id == "ioda" && panel == RailPanel::Audit
                                        {
                                            state.audit_tab = AuditTab::BookOfLore;
                                        } else if chapter.id == "power-tools"
                                            && panel == RailPanel::Options
                                        {
                                            state.options_sub_tab =
                                                crate::panels::OptionsSubTab::GrimForge;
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
        }
    }

    if show_glossary {
        let mut entries = search_acronyms(&q, state.codex_acronym_category);
        entries.sort_by(|a, b| {
            a.category
                .label()
                .to_ascii_lowercase()
                .cmp(&b.category.label().to_ascii_lowercase())
                .then_with(|| {
                    a.code
                        .to_ascii_lowercase()
                        .cmp(&b.code.to_ascii_lowercase())
                })
                .then_with(|| {
                    a.expansion
                        .to_ascii_lowercase()
                        .cmp(&b.expansion.to_ascii_lowercase())
                })
        });
        if !entries.is_empty() || state.codex_category == Some(CodexCategory::ReferenceGlossary) {
            matched_any = true;
            section_header(ui, s.lbl_acronyms_dir);
            aqw_card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                    if aqw_secondary_btn(
                        ui,
                        s.btn_all,
                        state.codex_acronym_category.is_none(),
                        21.0,
                    )
                    .clicked()
                    {
                        state.codex_acronym_category = None;
                    }
                    for cat in AcronymCategory::ALL {
                        if aqw_secondary_btn(
                            ui,
                            cat.label(),
                            state.codex_acronym_category == Some(cat),
                            21.0,
                        )
                        .clicked()
                        {
                            state.codex_acronym_category = Some(cat);
                        }
                    }
                });

                if entries.is_empty() {
                    ui.label(
                        RichText::new(s.msg_no_codex_match)
                            .size(11.0)
                            .color(Color32::GRAY),
                    );
                } else {
                    aqw_inset_box(ui, |ui| {
                        let max_h =
                            if state.codex_category == Some(CodexCategory::ReferenceGlossary) {
                                360.0
                            } else {
                                220.0
                            };
                        ScrollArea::vertical()
                            .id_salt("grimforge_codex_acronyms_scroll")
                            .max_height(max_h)
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 3.5;
                                let mut last_cat: Option<AcronymCategory> = None;
                                for entry in entries.iter().take(300) {
                                    if state.codex_acronym_category.is_none()
                                        && last_cat != Some(entry.category)
                                    {
                                        if last_cat.is_some() {
                                            ui.add_space(4.0);
                                        }
                                        section_header(ui, entry.category.label());
                                        last_cat = Some(entry.category);
                                    }
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(5.0, 1.5);
                                        aqw_pill(ui, &entry.code, AqwPalette::GOLD_SOFT);
                                        ui.label(
                                            RichText::new(&entry.expansion)
                                                .size(11.5)
                                                .strong()
                                                .color(Color32::WHITE),
                                        );
                                        aqw_pill(
                                            ui,
                                            entry.category.label(),
                                            AqwPalette::CLASS_CYAN,
                                        );
                                    });
                                    if !entry.note.trim().is_empty() {
                                        ui.add(
                                            Label::new(
                                                RichText::new(&entry.note)
                                                    .size(10.5)
                                                    .color(AqwPalette::TEXT_SECONDARY),
                                            )
                                            .wrap(),
                                        );
                                    }
                                    ui.separator();
                                }
                            });
                    });
                }
            });
        }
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
    fn codex_chapters_are_complete_bilingual_and_cover_v11_features() {
        assert!(CHAPTERS.len() >= 14);
        for required in [
            "quickstart",
            "desktop-mobile-controls",
            "hard-farm",
            "chrono-guide",
            "nation-reagents",
            "membership-ac-wod",
            "smart-bot",
            "power-tools",
        ] {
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
