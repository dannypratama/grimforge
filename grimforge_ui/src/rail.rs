//! 64px Left Navigation Rail with 8 split 1-click panels and custom vector AQW icons.

use crate::i18n::{Locale, Strings};
use crate::theme::{AqwPalette, draw_chevron, paint_vertical_gradient};
use egui::{
    Area, Color32, Context, CornerRadius, Id, Margin, Order, Painter, Panel, Pos2, Rect,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

/// Fixed width of the vertical left navigation rail in logical pixels on desktop.
pub const RAIL_WIDTH: f32 = 64.0;

/// Touch-friendly mobile left rail width matching `grimlite_egui::MOBILE_RAIL_WIDTH`.
pub const MOBILE_RAIL_WIDTH: f32 = 74.0;

/// The 8 split 1-click panels matching GrimForge layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RailPanel {
    #[default]
    Audit,
    Loadout,
    Party,
    Bot,
    Packets,
    Tools,
    Maid,
    Options,
    /// Android-exclusive forged AQW Quick Command Deck (Bank, Cell/Pad Jump, Bot/Maid/AA, Travel).
    Quick,
}

impl RailPanel {
    pub const UPPER_GROUP: [Self; 3] = [Self::Audit, Self::Loadout, Self::Party];
    pub const LOWER_GROUP: [Self; 5] = [
        Self::Bot,
        Self::Packets,
        Self::Tools,
        Self::Maid,
        Self::Options,
    ];

    pub const ALL: [Self; 8] = [
        Self::Audit,
        Self::Loadout,
        Self::Party,
        Self::Bot,
        Self::Packets,
        Self::Tools,
        Self::Maid,
        Self::Options,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::Audit => 0,
            Self::Loadout => 1,
            Self::Party => 2,
            Self::Bot => 3,
            Self::Packets => 4,
            Self::Tools => 5,
            Self::Maid => 6,
            Self::Options => 7,
            Self::Quick => 8,
        }
    }

    /// All 8 panels consistently support Compact (`480px`) and Wide (`760px`) dock modes.
    pub const fn supports_wide_dock(self) -> bool {
        true
    }

    /// Smart default dock width per panel: dense multi-column native tools (`Bot`, `Packets`)
    /// open Wide (`760px`) by default, while companion panels open Compact (`480px`).
    pub const fn default_wide_dock(self) -> bool {
        matches!(self, Self::Bot | Self::Packets)
    }

    pub const fn rail_label(self, s: &Strings) -> &'static str {
        match self {
            Self::Audit => s.rail_audit,
            Self::Loadout => s.rail_loadout,
            Self::Party => s.rail_party,
            Self::Bot => s.rail_bot,
            Self::Packets => s.rail_packets,
            Self::Tools => s.rail_tools,
            Self::Maid => s.rail_maid,
            Self::Options => s.rail_options,
            Self::Quick => s.rail_quick,
        }
    }

    pub const fn panel_title(self, s: &Strings) -> &'static str {
        match self {
            Self::Audit => s.title_audit,
            Self::Loadout => s.title_loadout,
            Self::Party => s.title_party,
            Self::Bot => s.title_bot,
            Self::Packets => s.title_packets,
            Self::Tools => s.title_tools,
            Self::Maid => s.title_maid,
            Self::Options => s.title_options,
            Self::Quick => s.title_quick,
        }
    }
}

/// Actions and geometry emitted by a frame of rendering the left navigation rail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RailInteraction {
    pub clicked_panel: Option<RailPanel>,
    pub toggle_dock: bool,
    pub toggle_zen: bool,
    pub open_codex: bool,
    pub switch_locale: Option<Locale>,
    pub rail_rect: Rect,
}

impl Default for RailInteraction {
    fn default() -> Self {
        Self {
            clicked_panel: None,
            toggle_dock: false,
            toggle_zen: false,
            open_codex: false,
            switch_locale: None,
            rail_rect: Rect::NOTHING,
        }
    }
}

/// Renders the `64px` left navigation rail flush to the left window edge.
pub fn show_left_rail(
    egui_ui: &mut Ui,
    active_panel: RailPanel,
    dock_open: bool,
    options_update_badge: bool,
    locale: Locale,
    s: &Strings,
) -> RailInteraction {
    let mut interaction = RailInteraction::default();

    let resp = Panel::left("grimforge_left_rail")
        .exact_size(RAIL_WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(AqwPalette::BG_LIST)
                .inner_margin(Margin::symmetric(4, 6))
                .stroke(Stroke::new(1.0, AqwPalette::GOLD_DARK)),
        )
        .show(egui_ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;

                for panel in RailPanel::UPPER_GROUP {
                    if rail_button(ui, panel, dock_open && active_panel == panel, false, s) {
                        interaction.clicked_panel = Some(panel);
                    }
                }

                // Subtle thin metallic gold divider separating GrimForge intelligence from client controls
                ui.add_space(3.0);
                let (div_rect, _) = ui.allocate_exact_size(vec2(46.0, 2.0), Sense::hover());
                let y = div_rect.center().y;
                ui.painter().line_segment(
                    [pos2(div_rect.left(), y), pos2(div_rect.right(), y)],
                    Stroke::new(1.0, AqwPalette::GOLD_TRIM),
                );
                ui.add_space(3.0);

                for panel in RailPanel::LOWER_GROUP {
                    let show_badge = options_update_badge && panel == RailPanel::Options;
                    if rail_button(ui, panel, dock_open && active_panel == panel, show_badge, s) {
                        interaction.clicked_panel = Some(panel);
                    }
                }
            });

            // Bottom utility controls: live EN/ID switch + dock open/close toggle
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;

                let dock_tip = if dock_open {
                    s.hide_panel
                } else {
                    s.show_panel
                };
                let dock_label = if dock_open {
                    s.rail_hide_btn
                } else {
                    s.rail_open_btn
                };
                if rail_utility_button(ui, dock_label, dock_open, dock_tip) {
                    interaction.toggle_dock = true;
                }

                if rail_utility_button(ui, locale.short_code(), false, s.switch_language_tip) {
                    interaction.switch_locale = Some(locale.toggled());
                }

                if rail_utility_button(ui, s.rail_guide_btn, false, s.rail_codex_tip) {
                    interaction.open_codex = true;
                }

                if rail_utility_button(ui, s.rail_zen_btn, false, s.rail_zen_tip) {
                    interaction.toggle_zen = true;
                }
            });
        });

    interaction.rail_rect = resp.response.rect;
    interaction
}

fn rail_button(
    ui: &mut Ui,
    panel: RailPanel,
    is_active: bool,
    show_badge: bool,
    s: &Strings,
) -> bool {
    let size = vec2(54.0, 44.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(panel.panel_title(s));

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        if is_active {
            paint_vertical_gradient(
                ui,
                rect.shrink(1.0),
                AqwPalette::TAB_ACTIVE_TOP,
                AqwPalette::TAB_ACTIVE_BOT,
            );
            // Left gold highlight bar on active left-rail button
            let accent = Rect::from_min_size(
                pos2(rect.left() + 1.0, rect.top() + 5.0),
                vec2(2.5, rect.height() - 10.0),
            );
            ui.painter()
                .rect_filled(accent, CornerRadius::same(1), AqwPalette::GOLD_SPECULAR);
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(3),
                Stroke::new(1.5, AqwPalette::GOLD_TRIM),
                StrokeKind::Inside,
            );
        } else {
            let fill = if hovered {
                AqwPalette::BG_CARD
            } else {
                AqwPalette::BG_INPUT
            };
            let border = if hovered {
                AqwPalette::GOLD_DARK
            } else {
                AqwPalette::BORDER_HAIR
            };
            ui.painter().rect(
                rect,
                CornerRadius::same(3),
                fill,
                Stroke::new(1.0, border),
                StrokeKind::Inside,
            );
        }

        let icon_color = if is_active {
            AqwPalette::GOLD_SPECULAR
        } else if hovered {
            AqwPalette::GOLD_SOFT
        } else {
            AqwPalette::GOLD_TEXT
        };
        let label_color = if is_active || hovered {
            Color32::WHITE
        } else {
            AqwPalette::TEXT_SECONDARY
        };

        draw_panel_icon(
            ui.painter(),
            pos2(rect.center().x, rect.top() + 15.0),
            panel,
            icon_color,
        );
        ui.painter().text(
            pos2(rect.center().x, rect.bottom() - 9.5),
            egui::Align2::CENTER_CENTER,
            panel.rail_label(s),
            egui::FontId::proportional(10.0),
            label_color,
        );

        if show_badge {
            let dot_center = pos2(rect.right() - 7.0, rect.top() + 7.0);
            ui.painter()
                .circle_filled(dot_center, 3.6, AqwPalette::ONLINE_GREEN);
            ui.painter()
                .circle_stroke(dot_center, 3.6, Stroke::new(1.0, AqwPalette::BG_LIST));
        }
    }

    resp.clicked()
}

/// Draws crisp custom metallic-gold RPG/client geometric icons for each rail panel.
fn draw_panel_icon(painter: &Painter, c: Pos2, panel: RailPanel, color: Color32) {
    let st = Stroke::new(1.4, color);
    let thin = Stroke::new(1.2, color);

    match panel {
        // Shield with checkmark (Account Audit)
        RailPanel::Audit => {
            let shield = vec![
                pos2(c.x, c.y - 7.0),
                pos2(c.x + 6.0, c.y - 4.5),
                pos2(c.x + 5.2, c.y + 2.0),
                pos2(c.x, c.y + 7.0),
                pos2(c.x - 5.2, c.y + 2.0),
                pos2(c.x - 6.0, c.y - 4.5),
            ];
            painter.add(egui::Shape::closed_line(shield, st));
            painter.line_segment([pos2(c.x - 2.6, c.y + 0.2), pos2(c.x - 0.6, c.y + 2.3)], st);
            painter.line_segment([pos2(c.x - 0.6, c.y + 2.3), pos2(c.x + 3.0, c.y - 2.0)], st);
        }
        // Crossed blade / sword (Loadout & Enhancements)
        RailPanel::Loadout => {
            // Blade diagonal
            painter.line_segment([pos2(c.x - 5.5, c.y + 5.5), pos2(c.x + 6.0, c.y - 6.0)], st);
            // Crossguard
            painter.line_segment([pos2(c.x - 4.8, c.y + 0.5), pos2(c.x - 0.5, c.y + 4.8)], st);
            // Spark diamond top-left
            let spark = vec![
                pos2(c.x - 4.5, c.y - 6.2),
                pos2(c.x - 2.8, c.y - 4.5),
                pos2(c.x - 4.5, c.y - 2.8),
                pos2(c.x - 6.2, c.y - 4.5),
            ];
            painter.add(egui::Shape::convex_polygon(spark, color, Stroke::NONE));
        }
        // Party trio silhouettes (Multi-Account Synergy)
        RailPanel::Party => {
            painter.circle_stroke(pos2(c.x, c.y - 3.2), 2.6, thin);
            painter.circle_stroke(pos2(c.x - 5.0, c.y - 1.2), 1.9, thin);
            painter.circle_stroke(pos2(c.x + 5.0, c.y - 1.2), 1.9, thin);
            painter.line_segment([pos2(c.x - 3.8, c.y + 5.0), pos2(c.x + 3.8, c.y + 5.0)], st);
            painter.line_segment(
                [pos2(c.x - 3.8, c.y + 5.0), pos2(c.x - 2.2, c.y + 1.4)],
                thin,
            );
            painter.line_segment(
                [pos2(c.x + 3.8, c.y + 5.0), pos2(c.x + 2.2, c.y + 1.4)],
                thin,
            );
            painter.line_segment(
                [pos2(c.x - 7.0, c.y + 4.5), pos2(c.x - 4.6, c.y + 2.2)],
                thin,
            );
            painter.line_segment(
                [pos2(c.x + 7.0, c.y + 4.5), pos2(c.x + 4.6, c.y + 2.2)],
                thin,
            );
        }
        // Mechanical Gear / Cog (Bot Manager)
        RailPanel::Bot => {
            painter.circle_stroke(c, 4.4, st);
            painter.circle_filled(c, 1.8, color);
            for idx in 0..8 {
                let angle = (idx as f32) * std::f32::consts::FRAC_PI_4;
                let (sin, cos) = angle.sin_cos();
                let p0 = pos2(c.x + cos * 4.8, c.y + sin * 4.8);
                let p1 = pos2(c.x + cos * 6.8, c.y + sin * 6.8);
                painter.line_segment([p0, p1], st);
            }
        }
        // Lightning Bolt (Packet Suite)
        RailPanel::Packets => {
            let bolt = vec![
                pos2(c.x + 1.5, c.y - 7.0),
                pos2(c.x - 4.8, c.y + 0.6),
                pos2(c.x - 0.3, c.y + 0.6),
                pos2(c.x - 2.0, c.y + 7.0),
                pos2(c.x + 4.8, c.y - 1.0),
                pos2(c.x + 0.3, c.y - 1.0),
            ];
            painter.add(egui::Shape::closed_line(bolt, st));
        }
        // Compass Rose (Loaders, Travel & Plugins)
        RailPanel::Tools => {
            painter.circle_stroke(c, 6.2, thin);
            let needle = vec![
                pos2(c.x + 3.2, c.y - 3.2),
                pos2(c.x + 0.8, c.y + 0.8),
                pos2(c.x - 3.2, c.y + 3.2),
                pos2(c.x - 0.8, c.y - 0.8),
            ];
            painter.add(egui::Shape::closed_line(needle, st));
            painter.circle_filled(c, 1.3, color);
        }
        // Royal Crown (Maid & Smart Combat)
        RailPanel::Maid => {
            let crown = vec![
                pos2(c.x - 6.0, c.y + 4.5),
                pos2(c.x - 6.5, c.y - 3.0),
                pos2(c.x - 2.6, c.y + 0.5),
                pos2(c.x, c.y - 5.2),
                pos2(c.x + 2.6, c.y + 0.5),
                pos2(c.x + 6.5, c.y - 3.0),
                pos2(c.x + 6.0, c.y + 4.5),
            ];
            painter.add(egui::Shape::closed_line(crown, st));
        }
        // 3 Horizontal Sliders (Game Options & Logs)
        RailPanel::Options => {
            for (dy, knob_x) in [(-4.2_f32, -2.2_f32), (0.0, 2.4), (4.2, -1.0)] {
                painter.line_segment([pos2(c.x - 6.2, c.y + dy), pos2(c.x + 6.2, c.y + dy)], thin);
                painter.circle_filled(pos2(c.x + knob_x, c.y + dy), 2.0, color);
            }
        }
        // Lightning bolt crest (Android Quick Command Deck)
        RailPanel::Quick => {
            let bolt = vec![
                pos2(c.x + 1.5, c.y - 7.5),
                pos2(c.x - 4.5, c.y + 0.5),
                pos2(c.x - 0.5, c.y + 0.5),
                pos2(c.x - 2.0, c.y + 7.5),
                pos2(c.x + 4.5, c.y - 1.0),
                pos2(c.x + 0.5, c.y - 1.0),
            ];
            painter.add(egui::Shape::closed_line(bolt, st));
        }
    }
}

fn rail_utility_button(ui: &mut Ui, label: &str, active: bool, tooltip: &str) -> bool {
    let size = vec2(54.0, 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip);

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let fill = if active {
            AqwPalette::TAB_ACTIVE_BOT
        } else if hovered {
            AqwPalette::BG_CARD
        } else {
            AqwPalette::BG_INPUT
        };
        let border = if active || hovered {
            AqwPalette::GOLD_TRIM
        } else {
            AqwPalette::BORDER_CTRL
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(3),
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(10.0),
            if active {
                AqwPalette::GOLD_SOFT
            } else {
                AqwPalette::TEXT_SECONDARY
            },
        );
    }

    resp.clicked()
}

/// Actions emitted by a frame of the touch-friendly mobile left navigation rail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MobileRailInteraction {
    pub clicked_panel: Option<RailPanel>,
    pub collapse_rail: bool,
    pub toggle_tabs_popover: bool,
    pub trigger_sync: bool,
    pub toggle_auto_attack: bool,
    pub open_about: bool,
    pub open_codex: bool,
    pub switch_locale: Option<Locale>,
    pub rail_rect: Rect,
}

impl Default for MobileRailInteraction {
    fn default() -> Self {
        Self {
            clicked_panel: None,
            collapse_rail: false,
            toggle_tabs_popover: false,
            trigger_sync: false,
            toggle_auto_attack: false,
            open_about: false,
            open_codex: false,
            switch_locale: None,
            rail_rect: Rect::NOTHING,
        }
    }
}

/// Renders the compact edge handle shown when the mobile left rail is collapsed for fullscreen play.
/// Returns `true` when tapped to expand the rail.
pub fn show_mobile_collapsed_handle(ctx: &Context, safe_left_dp: f32, any_active: bool) -> bool {
    let screen = ctx.content_rect();
    let handle_w = 28.0_f32;
    let handle_h = 78.0_f32;
    let pos = pos2(
        screen.left() + safe_left_dp.max(0.0),
        (screen.center().y - handle_h * 0.5).max(screen.top() + 8.0),
    );
    let mut expand = false;

    Area::new(Id::new("grimforge_mobile_rail_handle"))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .interactable(true)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(vec2(handle_w, handle_h), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            if resp.clicked() {
                expand = true;
            }
            if ui.is_rect_visible(rect) {
                let hovered = resp.hovered();
                let fill = if hovered {
                    Color32::from_rgba_unmultiplied(38, 30, 20, 235)
                } else {
                    Color32::from_rgba_unmultiplied(21, 18, 15, 205)
                };
                let border = if any_active {
                    AqwPalette::ONLINE_GREEN
                } else if hovered {
                    AqwPalette::GOLD_BRIGHT
                } else {
                    AqwPalette::GOLD_TRIM
                };
                let radius = CornerRadius {
                    nw: 0,
                    ne: 8,
                    sw: 0,
                    se: 8,
                };
                ui.painter().rect(
                    rect,
                    radius,
                    fill,
                    Stroke::new(1.3, border),
                    StrokeKind::Inside,
                );
                draw_chevron(
                    ui.painter(),
                    pos2(rect.center().x + 1.0, rect.center().y),
                    4.2,
                    false,
                    AqwPalette::GOLD_SOFT,
                );
                if any_active {
                    ui.painter().circle_filled(
                        pos2(rect.center().x, rect.top() + 12.0),
                        3.5,
                        AqwPalette::ONLINE_GREEN,
                    );
                }
            }
        });

    expand
}

/// Renders the `74dp` touch-friendly mobile left rail respecting hardware cutout (`safe_left_dp`).
#[allow(clippy::too_many_arguments)]
pub fn show_mobile_left_rail(
    egui_ui: &mut Ui,
    active_panel: RailPanel,
    dock_open: bool,
    tabs_popover_open: bool,
    tab_count: usize,
    auto_attack_running: bool,
    options_update_badge: bool,
    safe_left_dp: f32,
    locale: Locale,
    s: &Strings,
) -> MobileRailInteraction {
    let mut interaction = MobileRailInteraction::default();
    let inset = safe_left_dp.max(0.0);
    let total_w = MOBILE_RAIL_WIDTH + inset;

    let resp = Panel::left("grimforge_mobile_left_rail")
        .exact_size(total_w)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(AqwPalette::BG_LIST)
                .inner_margin(Margin {
                    left: (inset.round().clamp(0.0, 100.0) as i8).saturating_add(5),
                    right: 5,
                    top: 6,
                    bottom: 6,
                })
                .stroke(Stroke::new(1.0, AqwPalette::GOLD_DARK)),
        )
        .show(egui_ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;

                // Top touch controls: Collapse rail (<) & Multi-tab switcher
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if mobile_compact_btn(ui, "<", false, vec2(27.0, 26.0), s.hide_panel) {
                        interaction.collapse_rail = true;
                    }
                    let tab_lbl = format!("T{tab_count}");
                    if mobile_compact_btn(
                        ui,
                        &tab_lbl,
                        tabs_popover_open,
                        vec2(31.0, 26.0),
                        s.nav_accounts,
                    ) {
                        interaction.toggle_tabs_popover = true;
                    }
                });

                // Quick row: Sync + 1-tap Auto Attack (AA) toggle
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if mobile_compact_btn(ui, s.sync_short, false, vec2(34.0, 24.0), s.qa_sync_tip)
                    {
                        interaction.trigger_sync = true;
                    }
                    if mobile_compact_btn(
                        ui,
                        "AA",
                        auto_attack_running,
                        vec2(24.0, 24.0),
                        s.nav_aa_tip,
                    ) {
                        interaction.toggle_auto_attack = true;
                    }
                });

                // Scrollable 8-panel list so even 360dp landscape phones never clip a panel button
                // or collide with the bottom utility strip (Guide + EN/ID + About).
                const BOTTOM_UTILITY_H: f32 = 58.0;
                let scroll_h = (ui.available_height() - BOTTOM_UTILITY_H).max(48.0);
                ScrollArea::vertical()
                    .id_salt("grimforge_mobile_rail_scroll")
                    .max_height(scroll_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            // Android-exclusive Hero Quick Command Deck at top of mobile rail
                            if rail_button(
                                ui,
                                RailPanel::Quick,
                                dock_open && active_panel == RailPanel::Quick,
                                auto_attack_running,
                                s,
                            ) {
                                interaction.clicked_panel = Some(RailPanel::Quick);
                            }
                            let (top_div, _) =
                                ui.allocate_exact_size(vec2(52.0, 2.0), Sense::hover());
                            let ty = top_div.center().y;
                            ui.painter().line_segment(
                                [pos2(top_div.left(), ty), pos2(top_div.right(), ty)],
                                Stroke::new(1.0, AqwPalette::GOLD_TRIM),
                            );
                            for panel in RailPanel::UPPER_GROUP {
                                if rail_button(
                                    ui,
                                    panel,
                                    dock_open && active_panel == panel,
                                    false,
                                    s,
                                ) {
                                    interaction.clicked_panel = Some(panel);
                                }
                            }
                            let (div_rect, _) =
                                ui.allocate_exact_size(vec2(52.0, 2.0), Sense::hover());
                            let y = div_rect.center().y;
                            ui.painter().line_segment(
                                [pos2(div_rect.left(), y), pos2(div_rect.right(), y)],
                                Stroke::new(1.0, AqwPalette::GOLD_TRIM),
                            );
                            for panel in RailPanel::LOWER_GROUP {
                                let show_badge =
                                    options_update_badge && panel == RailPanel::Options;
                                if rail_button(
                                    ui,
                                    panel,
                                    dock_open && active_panel == panel,
                                    show_badge,
                                    s,
                                ) {
                                    interaction.clicked_panel = Some(panel);
                                }
                            }
                        });
                    });
            });

            // Bottom quick utility strip: EN/ID + Guide + About
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if mobile_compact_btn(
                        ui,
                        locale.short_code(),
                        false,
                        vec2(29.0, 22.0),
                        s.switch_language_tip,
                    ) {
                        interaction.switch_locale = Some(locale.toggled());
                    }
                    if mobile_compact_btn(ui, "i", false, vec2(29.0, 22.0), s.about_title) {
                        interaction.open_about = true;
                    }
                });
                if mobile_compact_btn(
                    ui,
                    s.rail_guide_btn,
                    false,
                    vec2(62.0, 22.0),
                    s.rail_codex_tip,
                ) {
                    interaction.open_codex = true;
                }
            });
        });

    interaction.rail_rect = resp.response.rect;
    interaction
}

fn mobile_compact_btn(
    ui: &mut Ui,
    label: &str,
    active: bool,
    size: egui::Vec2,
    tooltip: &str,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip);

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let fill = if active {
            AqwPalette::TAB_ACTIVE_BOT
        } else if hovered {
            AqwPalette::BG_CARD
        } else {
            AqwPalette::BG_INPUT
        };
        let border = if active || hovered {
            AqwPalette::GOLD_TRIM
        } else {
            AqwPalette::BORDER_CTRL
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(3),
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(10.0),
            if active {
                AqwPalette::GOLD_SOFT
            } else {
                AqwPalette::TEXT_PRIMARY
            },
        );
    }

    resp.clicked()
}
