//! In-App Interactive Guide ("GrimForge Codex"):
//! Zero external Markdown parser crates, Zero Modals, 100% bilingual (`en-US` / `id-ID`),
//! searchable across 6 structured chapters with direct 1-click actions.

use crate::ShellOutput;
use crate::i18n::{Locale, Strings};
use crate::panels::{AuditTab, PanelState};
use crate::rail::RailPanel;
use crate::theme::{
    AqwPalette, aqw_card, aqw_inset_box, aqw_secondary_btn, aqw_text_input, section_header,
};
use egui::{Color32, Label, RichText, Ui, vec2};
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::sync::Arc;

#[derive(Clone, Copy)]
enum CodexAction {
    JoinMap(&'static str, &'static str, &'static str),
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
        keywords: "quickstart start sync bank audit loadout gbot beginner mulai sinkron",
        bullets_en: &[
            "Click Sync in the top command bar once you are standing in a map. GrimForge loads your Bank silently via packet without leaving popups open.",
            "Check Audit -> Book of Lore first for free Years Played rewards (free ACs, +25% boost gear, /join nostalgiaquest, 15-Year IoDA).",
            "Use Loadout -> Equip Loadout to automatically unbank, enhance verified low-level boost items, and equip your optimal damage or resource stack.",
            "Open Audit -> Builder to compile any of the 26 built-in missions (or import an AI Strategy Plan) and click Load into Bot.",
        ],
        bullets_id: &[
            "Klik Sinkron di command bar atas setelah karakter masuk map. GrimForge memuat Bank secara senyap lewat paket tanpa meninggalkan popup terbuka.",
            "Cek Audit -> Book of Lore lebih dulu untuk hadiah Years Played gratis (AC gratis, gear boost +25%, /join nostalgiaquest, IoDA 15 Tahun).",
            "Gunakan Loadout -> Pasang Loadout untuk mengambil gear boost terbaik dari Bank, meng-enhance slot terverifikasi, lalu langsung memakainya.",
            "Buka Audit -> Builder untuk menyusun 26 misi bawaan (atau impor Rencana AI) lalu klik Muat ke Bot.",
        ],
        actions: &[
            CodexAction::SwitchPanel(RailPanel::Audit, "Open Audit", "Buka Audit"),
            CodexAction::SwitchPanel(RailPanel::Loadout, "Open Loadout", "Buka Loadout"),
            CodexAction::JoinMap("battleon", "/join battleon", "/join battleon"),
        ],
    },
    CodexChapter {
        id: "enhancements",
        title_en: "2. Enhancements & Forge Roadmap (Standard -> Awe -> Forge)",
        title_id: "2. Panduan Enhancement & Forge (Standard -> Awe -> Forge)",
        keywords: "enhancement forge awe lucky wizard valiance vim pneuma penitence blacksmithing museum",
        bullets_en: &[
            "Only 4 slots carry enhancements: Class, Weapon, Helm, and Cape. Armor and Pet carry boost tags without stats and swap freely.",
            "Below Lv 50, stick to Standard enhancements (Legacy Lucky shop #147). At Lv 50+, unlock Awe Enhancements at /join museum (Blade of Awe).",
            "Unlock Forge Enhancements at /join forge: Blacksmithing Rank 4 unlocks Helm/Cape Forge (Vim, Pneuma, Vainglory, Penitence); Rank 10 unlocks Valiance, Elysium, Dauntless, Ravenous, and Arcana's Concerto.",
            "Forge Protection Guard ensures GrimForge Auto-Enhance never overwrites a Forge proc back to Standard or Awe.",
        ],
        bullets_id: &[
            "Hanya 4 slot yang memakai enhancement: Class, Weapon, Helm, dan Cape. Armor dan Pet murni boost/kosmetik sehingga bebas ditukar.",
            "Di bawah Lv 50, pakai Standard (Lucky shop #147). Mulai Lv 50+, buka Awe Enhancements di /join museum (Blade of Awe).",
            "Buka Forge di /join forge: Blacksmithing Rank 4 membuka Helm/Cape Forge (Vim, Pneuma, Vainglory, Penitence); Rank 10 membuka Valiance, Elysium, Dauntless, Ravenous, dan Arcana's Concerto.",
            "Forge Protection Guard memastikan Auto-Enhance tidak pernah menimpa proc Forge kembali ke Standard atau Awe.",
        ],
        actions: &[
            CodexAction::JoinMap("forge", "/join forge", "/join forge"),
            CodexAction::JoinMap("museum", "/join museum", "/join museum"),
            CodexAction::OpenMission(
                "rep-blacksmithing",
                "Build Blacksmithing Rep",
                "Buat Misi Rep Blacksmithing",
            ),
        ],
    },
    CodexChapter {
        id: "ioda",
        title_en: "3. IoDA Anti-Regret Strategy",
        title_id: "3. Strategi Penting IoDA",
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
        id: "shortcuts",
        title_en: "4. AC Efficiency & High-ROI Farming Shortcuts",
        title_id: "4. Hemat AC & Jalan Pintas Farm Bernilai Tinggi",
        keywords: "ac legion 120 undead warrior lightcaster boost ladder bboa timeinn apotheosis gold",
        bullets_en: &[
            "120 AC Undead Legion Trick: pre-farm 200 Combat Trophies in /join bludrutbrawl, buy Undead Warrior (1,200 ACs), finish Fail to the King within 24h, then sell Undead Warrior back for 1,080 ACs.",
            "Fastest +51% dmgAll Weapon: run daily TimeInn Ultra Trio (/join timeinn) for 24 days to craft Exalted Apotheosis (+51% dmgAll).",
            "Boost Stacking Math: only the single highest item per category counts, while dmgAll multiplies with matching Racial damage (e.g., +51% dmgAll x +30% Polly Roger = +96.3% damage).",
        ],
        bullets_id: &[
            "Trik Undead Legion 120 AC: farm dulu 200 Combat Trophies di /join bludrutbrawl, beli Undead Warrior (1.200 AC), selesaikan Fail to the King dalam <24 jam, lalu jual kembali (kembali 1.080 AC).",
            "Senjata +51% dmgAll tercepat: jalankan daily Ultra Trio di /join timeinn selama 24 hari untuk membuat Exalted Apotheosis.",
            "Aturan Stacking Boost: hanya 1 item tertinggi per kategori yang aktif, sedangkan dmgAll dikalikan dengan Racial (mis. +51% dmgAll x +30% Polly Roger = +96,3% damage).",
        ],
        actions: &[
            CodexAction::JoinMap("underworld", "/join underworld", "/join underworld"),
            CodexAction::JoinMap("timeinn", "/join timeinn", "/join timeinn"),
            CodexAction::OpenMission("bboa-aranx", "Build BBoA +30%", "Buat Misi BBoA +30%"),
        ],
    },
    CodexChapter {
        id: "maid-ai",
        title_en: "5. Maid Remake, Multi-Tab Synergy & AI Strategy Assistant",
        title_id: "5. Maid Remake, Sinergi Multi-Tab & Asisten Strategi AI",
        keywords: "maid party multi tab synergy ultra taunt ai bridge chatgpt gemini claude prompt json",
        bullets_en: &[
            "Open 2+ account tabs using `+` in the top tab bar and click Sync on each tab. Open Party to assign Ultra Quartet roles (LOO, AP, SC, LR/DPS) and push Maid configs directly to follower tabs.",
            "Party -> Synergy & Patcher automatically swaps unowned mid-script classes to your account's best owned class and attaches matching ServerUse boosts.",
            "Zero-API-Key AI Strategy Assistant (Audit -> Builder): click Copy Account Context, paste into ChatGPT / Gemini / Claude, then paste the JSON reply back to validate & compile safely.",
        ],
        bullets_id: &[
            "Buka 2+ tab akun lewat tombol `+` di tab bar atas lalu klik Sinkron di tiap tab. Buka Party untuk menyusun peran Ultra Quartet (LOO, AP, SC, LR/DPS) dan mengirim konfigurasi Maid ke tab follower.",
            "Party -> Sinergi & Patcher otomatis mengganti class tak dimiliki di tengah skrip komunitas ke class terbaik milik akun dan memasang ServerUse boost yang cocok.",
            "Asisten Strategi AI Tanpa API Key (Audit -> Builder): klik Salin Konteks Akun, kirim ke ChatGPT / Gemini / Claude, lalu tempel balasan JSON untuk validasi & penyusunan bot secara aman.",
        ],
        actions: &[
            CodexAction::SwitchPanel(RailPanel::Party, "Open Party", "Buka Party"),
            CodexAction::SwitchPanel(RailPanel::Maid, "Open Maid", "Buka Maid"),
            CodexAction::SwitchPanel(RailPanel::Audit, "Open AI Assistant", "Buka Asisten AI"),
        ],
    },
    CodexChapter {
        id: "acronyms-mechanics",
        title_en: "6. AQW Acronyms Glossary & Official Boost Rules",
        title_id: "6. Glosarium Singkatan AQW & Aturan Resmi Boost",
        keywords: "acronym glossary loo ap sc lr vhl vdk cav ai ke hbv sos pcm css dot rgow nsod blod sdka ea tlapd gold cap valencia museum",
        bullets_en: &[
            "Core Classes: LOO = Lord of Order, AP = ArchPaladin, SC = StoneCrusher, LR = Legion Revenant, VHL = Void Highlord, VDK = Verus DoomKnight, CAv = Chaos Avenger, DoT = Dragon of Time, AI = Arcana Invoker, KE = King's Echo, HBV = Hollowborn Vindicator, SoS = Sovereign of Storms, CSS = Chrono ShadowHunter/Slayer, PCM = Phantom Chronomancer.",
            "Endgame Gear & Events: NSoD = Necrotic Sword of Doom (+51%), EA = Exalted Apotheosis (+51%), BLoD = Blinding Light of Destiny (+75% Undead), SDKA = Sepulchure's DoomKnight Armor, RGoW = Radiant Goddess of War, TLaPD = Talk Like a Pirate Day (September).",
            "Official AE Boost Rules: Server x Consumable x Item boosts multiply (2x server x 2x personal = 4x). Damage boosts apply ONLY to direct damage, heals & self-damage; DoT and HoT are NOT amplified by damage boosts.",
            "Gold Cap is 100,000,000 (Gold boosts do not apply to selling items). Visit Valencia in /join museum to redeem free public codes (e.g., W1shb0n3, Oicu812, kickaxe, sirbuh, aprilfools).",
        ],
        bullets_id: &[
            "Class Inti: LOO = Lord of Order, AP = ArchPaladin, SC = StoneCrusher, LR = Legion Revenant, VHL = Void Highlord, VDK = Verus DoomKnight, CAv = Chaos Avenger, DoT = Dragon of Time, AI = Arcana Invoker, KE = King's Echo, HBV = Hollowborn Vindicator, SoS = Sovereign of Storms, CSS = Chrono ShadowHunter/Slayer, PCM = Phantom Chronomancer.",
            "Gear & Event Endgame: NSoD = Necrotic Sword of Doom (+51%), EA = Exalted Apotheosis (+51%), BLoD = Blinding Light of Destiny (+75% Undead), SDKA = Sepulchure's DoomKnight Armor, RGoW = Radiant Goddess of War, TLaPD = Talk Like a Pirate Day (September).",
            "Aturan Resmi Boost AE: Boost Server x Consumable x Item saling dikalikan (2x server x 2x personal = 4x). Damage boost HANYA berlaku untuk direct damage, heal, & self-damage; DoT dan HoT TIDAK diperkuat damage boost.",
            "Batas Gold resmi adalah 100.000.000 (Gold boost tidak berlaku saat menjual item). Kunjungi Valencia di /join museum untuk klaim kode gratis publik (mis. W1shb0n3, Oicu812, kickaxe, sirbuh, aprilfools).",
        ],
        actions: &[
            CodexAction::JoinMap("museum", "/join museum", "/join museum"),
            CodexAction::SwitchPanel(RailPanel::Audit, "Open Audit", "Buka Audit"),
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
    section_header(ui, "GRIMFORGE CODEX");
    aqw_text_input(
        ui,
        &mut state.codex_search,
        s.ph_search_codex,
        ui.available_width(),
    );
    ui.add_space(4.0);

    let q = state.codex_search.trim().to_ascii_lowercase();
    let is_id = matches!(locale, Locale::IdId);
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
                ui.spacing_mut().item_spacing.y = 3.0;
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
                        CodexAction::JoinMap(map, label_en, label_id) => {
                            let label = if is_id { label_id } else { label_en };
                            if aqw_secondary_btn(ui, label, false, 22.0).clicked() {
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
                                if chapter.id == "maid-ai" && panel == RailPanel::Audit {
                                    state.audit_tab = AuditTab::Builder;
                                } else if chapter.id == "ioda" && panel == RailPanel::Audit {
                                    state.audit_tab = AuditTab::BookOfLore;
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
