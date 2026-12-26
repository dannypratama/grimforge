//! Packets panel: AQW sub-tabs (`Sniffer` | `Spammer` | `Tamperer` | `Presets`) hosting the
//! native packet tools inline inside the GrimForge dock, user-friendly safe QoL/crafting packet
//! presets (`OSS-20`), and a quick shortcut to the opt-in Live Protocol Recorder (`OSS-21`).

use crate::ShellOutput;
use crate::bridge::{FlashBridge, ToastLevel};
use crate::i18n::Strings;
use crate::panels::{PacketSubTab, PanelState, host_inline_tool};
use crate::theme::{
    AqwPalette, aqw_card, aqw_inset_box, aqw_pill, aqw_primary_btn, aqw_secondary_btn,
    aqw_secondary_button, aqw_text_input, section_header,
};
use egui::{Color32, Context, Label, RichText, Ui, vec2};
use grimforge_core::{embedded_packet_presets, render_packet_preset};
use grimlite_bot::Bot;
use std::sync::Arc;

pub fn show(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    s: &Strings,
    output: &mut ShellOutput,
) {
    ui.columns(PacketSubTab::ALL.len(), |cols| {
        for (idx, tab) in PacketSubTab::ALL.into_iter().enumerate() {
            let w = cols[idx].available_width().max(70.0);
            if aqw_secondary_button(
                &mut cols[idx],
                tab.label(s),
                state.packet_sub_tab == tab,
                vec2(w, 25.0),
            )
            .clicked()
            {
                state.packet_sub_tab = tab;
            }
        }
    });

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
        let rec_active = bridge.is_protocol_recorder_enabled();
        let rec_label = if rec_active {
            s.btn_proto_rec_on
        } else {
            s.btn_proto_rec_open
        };
        if aqw_secondary_btn(ui, rec_label, rec_active, 22.0)
            .on_hover_text(s.tip_proto_rec_jump)
            .clicked()
        {
            output.open_protocol_recorder = true;
        }
        if rec_active {
            let log = bridge.protocol_record_snapshot();
            ui.label(
                RichText::new(format!(
                    "{} shops · {} quests · {} enh",
                    log.shops.len(),
                    log.quests.len(),
                    log.item_enhancements.len()
                ))
                .size(10.5)
                .color(AqwPalette::GOLD_SOFT),
            );
        }
    });

    if state.packet_sub_tab == PacketSubTab::Presets {
        show_presets_tab(ctx, ui, bot, bridge, state, s);
    } else {
        host_inline_tool(ui, state.packet_sub_tab.tool_key(), output);
    }
}

fn show_presets_tab(
    ctx: &Context,
    ui: &mut Ui,
    bot: &Arc<Bot>,
    bridge: &FlashBridge,
    state: &mut PanelState,
    s: &Strings,
) {
    section_header(ui, s.sec_packet_presets);

    let snap = bot.player_snapshot();
    let raw_room = *bot.state.room_id.read();
    let active_room_id = (snap.logged_in && raw_room > 0).then_some(i64::from(raw_room));

    aqw_card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.add(
            Label::new(
                RichText::new(s.lbl_pkt_presets_help)
                    .size(11.0)
                    .color(AqwPalette::TEXT_SECONDARY),
            )
            .wrap(),
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            if let Some(rid) = active_room_id {
                aqw_pill(
                    ui,
                    &format!("{}: #{rid}", s.lbl_active_room_id),
                    AqwPalette::ONLINE_GREEN,
                );
            } else {
                aqw_pill(ui, s.msg_login_to_send_packet, AqwPalette::LATENCY_YELLOW);
            }
        });
    });

    let Ok(catalog) = embedded_packet_presets() else {
        return;
    };

    let mut sorted_presets: Vec<_> = catalog.presets.iter().collect();
    sorted_presets.sort_by(|a, b| {
        a.category
            .label()
            .to_ascii_lowercase()
            .cmp(&b.category.label().to_ascii_lowercase())
            .then_with(|| {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
            })
    });
    let mut last_cat: Option<&str> = None;
    for preset in sorted_presets {
        let cat_lbl = preset.category.label();
        if last_cat != Some(cat_lbl) {
            if last_cat.is_some() {
                ui.add_space(4.0);
            }
            section_header(ui, cat_lbl);
            last_cat = Some(cat_lbl);
        }
        aqw_card(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
                ui.label(
                    RichText::new(&preset.name)
                        .size(12.0)
                        .strong()
                        .color(Color32::WHITE),
                );
                aqw_pill(ui, preset.category.label(), AqwPalette::GOLD_TEXT);
            });

            ui.add(
                Label::new(
                    RichText::new(&preset.description)
                        .size(11.0)
                        .color(AqwPalette::TEXT_SECONDARY),
                )
                .wrap(),
            );

            let param_val = if preset.param1_label.is_some() {
                let entry = state
                    .packet_preset_params
                    .entry(preset.id.clone())
                    .or_insert_with(|| preset.param1_default.clone().unwrap_or_default());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}:",
                            preset.param1_label.as_deref().unwrap_or("Param")
                        ))
                        .size(11.0)
                        .color(AqwPalette::GOLD_SOFT),
                    );
                    aqw_text_input(
                        ui,
                        entry,
                        preset.param1_default.as_deref().unwrap_or(""),
                        110.0,
                    );
                });
                entry.clone()
            } else {
                String::new()
            };

            let rendered = render_packet_preset(preset, active_room_id, &param_val);
            let preview_str = match &rendered {
                Ok(pkt) => pkt.clone(),
                Err(_) => preset.template.clone(),
            };

            aqw_inset_box(ui, |ui| {
                ui.add(
                    Label::new(
                        RichText::new(&preview_str)
                            .monospace()
                            .size(10.5)
                            .color(AqwPalette::CLASS_CYAN),
                    )
                    .wrap(),
                );
            });

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
                let can_send = snap.logged_in && rendered.is_ok();
                ui.add_enabled_ui(can_send, |ui| {
                    if aqw_primary_btn(ui, s.btn_send_packet, 22.0).clicked()
                        && let Ok(pkt) = &rendered
                    {
                        match bot.capture.send_to_server(pkt) {
                            Ok(()) => bridge.push_toast(
                                ToastLevel::Success,
                                format!("{}: {}", s.msg_packet_sent, preset.name),
                            ),
                            Err(err) => {
                                bridge.push_toast(ToastLevel::Error, format!("Packet error: {err}"))
                            }
                        }
                    }
                });
                if aqw_secondary_btn(ui, s.btn_copy_packet, false, 22.0).clicked() {
                    ctx.copy_text(preview_str.clone());
                    bridge.push_toast(
                        ToastLevel::Info,
                        format!("{}: {}", s.btn_copy_packet, preset.name),
                    );
                }
                ui.add(
                    Label::new(
                        RichText::new(&preset.safe_note)
                            .size(10.0)
                            .color(AqwPalette::TEXT_MUTED),
                    )
                    .wrap(),
                );
            });
        });
    }
}
