//! AQW-native visual tokens, BlackChancery display font loader, and egui widget helpers.
//!
//! All colors are sampled directly from AQW UI surfaces: neutral obsidian and charcoal
//! chrome (zero blue-slate tint), metallic gold frames, glossy crimson primary actions,
//! obsidian-gold secondary controls, and gunmetal steel inactive states.

use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Mesh,
    Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, Visuals,
    epaint::Vertex, vec2,
};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

const DISPLAY_FONT_FAMILY: &str = "aqw_display";

/// Pixel-sampled AQW visual palette.
pub struct AqwPalette;

impl AqwPalette {
    // Neutral obsidian / charcoal chrome (zero blue-slate tint)
    pub const BG_DEEP: Color32 = Color32::from_rgb(0, 0, 0);
    pub const BG_ROW: Color32 = Color32::from_rgb(10, 10, 10);
    pub const BG_INPUT: Color32 = Color32::from_rgb(13, 13, 13);
    pub const BG_LIST: Color32 = Color32::from_rgb(21, 21, 21);
    pub const BG_CARD: Color32 = Color32::from_rgb(28, 28, 28);
    pub const BG_CHROME: Color32 = Color32::from_rgb(38, 38, 38);
    pub const BG_PANEL: Color32 = Color32::from_rgb(51, 51, 51);

    // Hairline & control borders
    pub const BORDER_HAIR: Color32 = Color32::from_rgb(38, 38, 38);
    pub const BORDER_CTRL: Color32 = Color32::from_rgb(61, 61, 61);

    // Metallic AQW gold & antique bronze frame palette
    pub const GOLD_SPECULAR: Color32 = Color32::from_rgb(255, 242, 166);
    pub const GOLD_BRIGHT: Color32 = Color32::from_rgb(233, 204, 79);
    pub const GOLD_FOCUS: Color32 = Color32::from_rgb(244, 226, 125);
    pub const GOLD_TEXT: Color32 = Color32::from_rgb(223, 178, 0);
    pub const GOLD_SOFT: Color32 = Color32::from_rgb(242, 216, 107);
    pub const GOLD_TRIM: Color32 = Color32::from_rgb(200, 150, 46);
    pub const GOLD_BODY: Color32 = Color32::from_rgb(183, 126, 34);
    pub const GOLD_DARK: Color32 = Color32::from_rgb(135, 85, 35);
    pub const BRONZE_SHADOW: Color32 = Color32::from_rgb(93, 50, 24);

    // Warm bronze active tab / rail highlight
    pub const TAB_ACTIVE_TOP: Color32 = Color32::from_rgb(99, 64, 32);
    pub const TAB_ACTIVE_BOT: Color32 = Color32::from_rgb(52, 32, 14);

    // Authentic AQW glossy crimson primary buttons
    pub const CRIMSON_TOP: Color32 = Color32::from_rgb(184, 26, 20);
    pub const CRIMSON_MID: Color32 = Color32::from_rgb(138, 0, 0);
    pub const CRIMSON_LOW: Color32 = Color32::from_rgb(212, 24, 24);
    pub const CRIMSON_SHEEN: Color32 = Color32::from_rgb(239, 70, 62);
    pub const CRIMSON_SPECULAR: Color32 = Color32::from_rgba_premultiplied(255, 204, 153, 180);
    pub const CRIMSON_SCROLL: Color32 = Color32::from_rgb(206, 0, 0);

    // Gunmetal steel OFF button tones
    pub const STEEL_TOP: Color32 = Color32::from_rgb(74, 74, 74);
    pub const STEEL_BOT: Color32 = Color32::from_rgb(23, 23, 23);
    pub const STEEL_BORDER: Color32 = Color32::from_rgb(89, 89, 89);

    // Text hierarchy
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(255, 255, 255);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(194, 194, 194);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(150, 150, 150);

    // Functional semantic accents
    pub const ONLINE_GREEN: Color32 = Color32::from_rgb(46, 184, 75);
    pub const CLASS_CYAN: Color32 = Color32::from_rgb(51, 181, 255);
    pub const XP_PURPLE: Color32 = Color32::from_rgb(200, 75, 230);
    pub const LATENCY_YELLOW: Color32 = Color32::from_rgb(242, 223, 42);
    pub const DANGER_RED: Color32 = Color32::from_rgb(240, 82, 82);
}

/// Returns the calligraphic serif display `FontId` used strictly for AQW panel & dialog titles,
/// falling back safely to `Proportional` on the very first frame before `set_fonts` swaps in.
pub fn display_font(ctx: &Context, size: f32) -> FontId {
    let family = FontFamily::Name(Arc::from(DISPLAY_FONT_FAMILY));
    let ready = ctx.fonts(|fonts| fonts.families().contains(&family));
    if ready {
        FontId::new(size, family)
    } else {
        FontId::proportional(size)
    }
}

fn find_local_display_font_bytes() -> Option<Vec<u8>> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let user_fonts = PathBuf::from(local_app_data)
            .join("Microsoft")
            .join("Windows")
            .join("Fonts");
        candidates.push(user_fonts.join("BlackChancery.TTF"));
        candidates.push(user_fonts.join("BlackChancery.ttf"));
    }
    candidates.push(PathBuf::from(r"C:\Windows\Fonts\BlackChancery.TTF"));
    candidates.push(PathBuf::from(r"C:\Windows\Fonts\BlackChancery.ttf"));
    candidates.push(PathBuf::from(r"C:\Windows\Fonts\pala.ttf"));
    candidates.push(PathBuf::from(r"C:\Windows\Fonts\georgia.ttf"));
    // macOS & Linux serif fallbacks
    candidates.push(PathBuf::from(
        "/System/Library/Fonts/Supplemental/Georgia.ttf",
    ));
    candidates.push(PathBuf::from("/System/Library/Fonts/Palatino.ttc"));
    candidates.push(PathBuf::from(
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
    ));
    candidates.push(PathBuf::from(
        "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
    ));

    for path in candidates {
        if let Ok(bytes) = std::fs::read(&path)
            && !bytes.is_empty()
        {
            return Some(bytes);
        }
    }
    None
}

fn cached_display_font_bytes() -> Option<&'static [u8]> {
    static FONT_BYTES: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    FONT_BYTES
        .get_or_init(find_local_display_font_bytes)
        .as_deref()
}

/// Registers the local `BlackChancery` (or Palatino/Georgia fallback) display font family in `egui`
/// at most once per `egui::Context` using a process-wide cached font buffer.
pub fn install_display_font(ctx: &Context) {
    let family = FontFamily::Name(Arc::from(DISPLAY_FONT_FAMILY));
    let already_installed = ctx.fonts(|fonts| fonts.families().contains(&family));
    if already_installed {
        return;
    }

    let mut defs = FontDefinitions::default();
    let mut chain = Vec::new();

    if let Some(bytes) = cached_display_font_bytes() {
        defs.font_data.insert(
            DISPLAY_FONT_FAMILY.to_string(),
            Arc::new(FontData::from_owned(bytes.to_vec())),
        );
        chain.push(DISPLAY_FONT_FAMILY.to_string());
    }
    if let Some(prop) = defs.families.get(&FontFamily::Proportional) {
        chain.extend(prop.iter().cloned());
    }
    defs.families.insert(family, chain);
    ctx.set_fonts(defs);
}

/// Applies AQW neutral obsidian and gold visuals to an `egui::Context`.
pub fn apply_aqw_visuals(ctx: &Context) {
    install_display_font(ctx);

    let mut visuals = Visuals::dark();

    visuals.panel_fill = AqwPalette::BG_CHROME;
    visuals.window_fill = AqwPalette::BG_CHROME;
    visuals.faint_bg_color = AqwPalette::BG_CARD;
    visuals.extreme_bg_color = AqwPalette::BG_INPUT;
    visuals.code_bg_color = AqwPalette::BG_ROW;
    visuals.hyperlink_color = AqwPalette::GOLD_BRIGHT;
    visuals.slider_trailing_fill = true;

    visuals.window_corner_radius = CornerRadius::same(4);
    visuals.window_stroke = Stroke::new(1.5, AqwPalette::GOLD_TRIM);
    visuals.menu_corner_radius = CornerRadius::same(4);

    visuals.selection.bg_fill = AqwPalette::TAB_ACTIVE_TOP;
    visuals.selection.stroke = Stroke::new(1.0, AqwPalette::GOLD_FOCUS);

    visuals.widgets.noninteractive.bg_fill = AqwPalette::BG_CARD;
    visuals.widgets.noninteractive.weak_bg_fill = AqwPalette::BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, AqwPalette::BORDER_HAIR);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, AqwPalette::TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(3);

    visuals.widgets.inactive.bg_fill = AqwPalette::BG_LIST;
    visuals.widgets.inactive.weak_bg_fill = AqwPalette::BG_LIST;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, AqwPalette::BORDER_CTRL);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, AqwPalette::TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(3);
    visuals.widgets.inactive.expansion = 0.0;

    visuals.widgets.hovered.bg_fill = AqwPalette::BG_PANEL;
    visuals.widgets.hovered.weak_bg_fill = AqwPalette::BG_PANEL;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, AqwPalette::GOLD_TRIM);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(3);
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = AqwPalette::TAB_ACTIVE_BOT;
    visuals.widgets.active.weak_bg_fill = AqwPalette::TAB_ACTIVE_BOT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5, AqwPalette::GOLD_BRIGHT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(3);
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.bg_fill = AqwPalette::BG_CARD;
    visuals.widgets.open.weak_bg_fill = AqwPalette::BG_CARD;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, AqwPalette::GOLD_TRIM);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.open.corner_radius = CornerRadius::same(3);
    visuals.widgets.open.expansion = 0.0;

    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, visuals.clone());
    ctx.set_visuals_of(egui::Theme::Light, visuals);
}

/// Paints a vertical two-stop linear gradient inside `rect`.
pub fn paint_vertical_gradient(ui: &Ui, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    let tl = mesh.vertices.len() as u32;
    mesh.vertices.push(Vertex {
        pos: rect.left_top(),
        uv: egui::epaint::WHITE_UV,
        color: top,
    });
    mesh.vertices.push(Vertex {
        pos: rect.right_top(),
        uv: egui::epaint::WHITE_UV,
        color: top,
    });
    mesh.vertices.push(Vertex {
        pos: rect.right_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: bottom,
    });
    mesh.vertices.push(Vertex {
        pos: rect.left_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: bottom,
    });
    mesh.indices
        .extend_from_slice(&[tl, tl + 1, tl + 2, tl, tl + 2, tl + 3]);
    ui.painter().add(Shape::mesh(mesh));
}

/// Renders an AQW gold uppercase section header paired with a full-width gold rule.
pub fn section_header(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(
        RichText::new(title)
            .size(11.5)
            .strong()
            .color(AqwPalette::GOLD_TEXT),
    );
    let (line_rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width().max(1.0), 4.0), Sense::hover());
    let y = line_rect.center().y;
    ui.painter().line_segment(
        [
            Pos2::new(line_rect.left(), y),
            Pos2::new(line_rect.right(), y),
        ],
        Stroke::new(1.0, AqwPalette::GOLD_DARK),
    );
    ui.add_space(3.0);
}

/// Recessed AQW obsidian card container on neutral charcoal chrome.
pub fn aqw_card(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    let frame = egui::Frame::new()
        .fill(AqwPalette::BG_CARD)
        .stroke(Stroke::new(1.0, AqwPalette::BORDER_CTRL))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(9, 8));
    let target_w = (ui.available_width() - frame.total_margin().sum().x)
        .floor()
        .max(40.0);
    frame.show(ui, |ui| {
        ui.set_width(target_w);
        ui.set_max_width(target_w);
        add_contents(ui);
    });
}

/// Deep recessed obsidian list/code box (`#0D0D0D`).
pub fn aqw_inset_box(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    let frame = egui::Frame::new()
        .fill(AqwPalette::BG_INPUT)
        .stroke(Stroke::new(1.0, AqwPalette::BORDER_CTRL))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(8, 6));
    let target_w = (ui.available_width() - frame.total_margin().sum().x)
        .floor()
        .max(40.0);
    frame.show(ui, |ui| {
        ui.set_width(target_w);
        ui.set_max_width(target_w);
        add_contents(ui);
    });
}

/// Compact stat tile for key telemetry metrics.
pub fn aqw_metric_tile(ui: &mut Ui, label: &str, value: &str, value_color: Color32) {
    let frame = egui::Frame::new()
        .fill(AqwPalette::BG_LIST)
        .stroke(Stroke::new(1.0, AqwPalette::BORDER_CTRL))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(8, 6));
    let target_w = (ui.available_width() - frame.total_margin().sum().x)
        .floor()
        .max(60.0);
    frame.show(ui, |ui| {
        ui.set_width(target_w);
        ui.set_max_width(target_w);
        ui.label(
            RichText::new(label)
                .size(10.5)
                .color(AqwPalette::TEXT_MUTED),
        );
        ui.label(RichText::new(value).size(14.5).strong().color(value_color));
    });
}

/// Recessed single-line text input well (`#0D0D0D`) matching AQW's Inventory & Options search bar.
pub fn aqw_text_input(ui: &mut Ui, value: &mut String, hint: &str, width: f32) -> Response {
    ui.scope(|ui| {
        let w = &mut ui.style_mut().visuals.widgets;
        w.inactive.bg_stroke = Stroke::new(1.0, AqwPalette::BORDER_CTRL);
        w.hovered.bg_stroke = Stroke::new(1.0, AqwPalette::GOLD_DARK);
        w.active.bg_stroke = Stroke::new(1.5, AqwPalette::GOLD_FOCUS);

        let mut edit = TextEdit::singleline(value)
            .background_color(AqwPalette::BG_INPUT)
            .desired_width(width)
            .min_size(vec2(0.0, 24.0))
            .vertical_align(egui::Align::Center);
        if !hint.is_empty() {
            edit = edit.hint_text(RichText::new(hint).color(AqwPalette::TEXT_MUTED));
        }
        ui.add(edit)
    })
    .inner
}

/// Authentic AQW glossy crimson primary action button with gold bevel border.
pub fn aqw_primary_button(ui: &mut Ui, label: &str, size: egui::Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let top = if hovered {
            Color32::from_rgb(205, 36, 28)
        } else {
            AqwPalette::CRIMSON_TOP
        };
        let mid = if hovered {
            Color32::from_rgb(159, 4, 4)
        } else {
            AqwPalette::CRIMSON_MID
        };
        let low = if hovered {
            AqwPalette::CRIMSON_SHEEN
        } else {
            AqwPalette::CRIMSON_LOW
        };

        let inner = rect.shrink(1.5);
        let split_y = inner.top() + inner.height() * 0.45;
        let upper = Rect::from_min_max(inner.min, Pos2::new(inner.max.x, split_y));
        let lower = Rect::from_min_max(Pos2::new(inner.min.x, split_y), inner.max);

        paint_vertical_gradient(ui, upper, top, mid);
        paint_vertical_gradient(ui, lower, mid, low);

        ui.painter().line_segment(
            [
                Pos2::new(inner.left() + 1.0, inner.top() + 0.5),
                Pos2::new(inner.right() - 1.0, inner.top() + 0.5),
            ],
            Stroke::new(1.0, AqwPalette::CRIMSON_SPECULAR),
        );

        let border = if hovered {
            AqwPalette::GOLD_BRIGHT
        } else {
            AqwPalette::GOLD_TRIM
        };
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(3),
            Stroke::new(1.5, border),
            StrokeKind::Inside,
        );

        let font = FontId::proportional(12.0);
        let center = rect.center();
        ui.painter().text(
            center + vec2(0.0, 1.0),
            egui::Align2::CENTER_CENTER,
            label,
            font.clone(),
            Color32::BLACK,
        );
        ui.painter().text(
            center,
            egui::Align2::CENTER_CENTER,
            label,
            font,
            Color32::WHITE,
        );
    }
    resp
}

/// Obsidian-gold secondary button, switching to warm bronze fill when `active` is `true`.
pub fn aqw_secondary_button(ui: &mut Ui, label: &str, active: bool, size: egui::Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let (top, bot, border) = if active {
            (
                AqwPalette::TAB_ACTIVE_TOP,
                AqwPalette::TAB_ACTIVE_BOT,
                AqwPalette::GOLD_BRIGHT,
            )
        } else if hovered {
            (
                Color32::from_rgb(59, 45, 27),
                Color32::from_rgb(25, 18, 10),
                AqwPalette::GOLD_BRIGHT,
            )
        } else {
            (
                Color32::from_rgb(39, 39, 39),
                Color32::from_rgb(15, 15, 15),
                AqwPalette::GOLD_BODY,
            )
        };

        paint_vertical_gradient(ui, rect.shrink(1.0), top, bot);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(3),
            Stroke::new(1.25, border),
            StrokeKind::Inside,
        );

        let text_color = if active {
            AqwPalette::GOLD_SOFT
        } else {
            Color32::WHITE
        };
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            FontId::proportional(12.0),
            text_color,
        );
    }
    resp
}

/// Gunmetal steel button used for inactive / OFF states.
pub fn aqw_steel_button(ui: &mut Ui, label: &str, size: egui::Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let border = if resp.hovered() {
            AqwPalette::GOLD_TRIM
        } else {
            AqwPalette::STEEL_BORDER
        };
        paint_vertical_gradient(
            ui,
            rect.shrink(1.0),
            AqwPalette::STEEL_TOP,
            AqwPalette::STEEL_BOT,
        );
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(3),
            Stroke::new(1.25, border),
            StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            FontId::proportional(12.0),
            AqwPalette::TEXT_SECONDARY,
        );
    }
    resp
}

/// Square ruby-gold AQW checkbox matching the Advanced Options screen.
pub fn aqw_checkbox(ui: &mut Ui, checked: &mut bool, label: &str) -> Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        let (box_rect, mut resp) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::click());
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let label_resp = ui
            .add(
                egui::Label::new(
                    RichText::new(label)
                        .size(12.5)
                        .color(AqwPalette::TEXT_PRIMARY),
                )
                .sense(Sense::click()),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);

        if resp.clicked() || label_resp.clicked() {
            *checked = !*checked;
            resp.mark_changed();
        }

        if ui.is_rect_visible(box_rect) {
            let fill = if *checked {
                Color32::from_rgb(184, 10, 10)
            } else {
                Color32::from_rgb(90, 0, 0)
            };
            let border = if resp.hovered() || label_resp.hovered() {
                AqwPalette::GOLD_BRIGHT
            } else {
                AqwPalette::GOLD_TRIM
            };
            ui.painter().rect(
                box_rect,
                CornerRadius::same(2),
                fill,
                Stroke::new(1.5, border),
                StrokeKind::Inside,
            );
            if *checked {
                let stroke = Stroke::new(2.0, AqwPalette::GOLD_SPECULAR);
                let p1 = Pos2::new(box_rect.left() + 3.5, box_rect.center().y + 0.5);
                let p2 = Pos2::new(box_rect.center().x - 1.0, box_rect.bottom() - 3.5);
                let p3 = Pos2::new(box_rect.right() - 2.5, box_rect.top() + 3.0);
                ui.painter().line_segment([p1, p2], stroke);
                ui.painter().line_segment([p2, p3], stroke);
            }
        }

        resp.union(label_resp)
    })
    .inner
}

/// Key-value telemetry row with right-aligned value when short and clean stacked wrap when long.
pub fn kv_row(ui: &mut Ui, label: &str, value: &str, value_color: Color32) {
    if label.len() + value.len() > 46 {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add(
                egui::Label::new(
                    RichText::new(label)
                        .size(11.5)
                        .color(AqwPalette::TEXT_MUTED),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(RichText::new(value).size(12.0).strong().color(value_color))
                    .wrap(),
            );
        });
    } else {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(label)
                    .size(12.0)
                    .color(AqwPalette::TEXT_MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(
                    egui::Label::new(RichText::new(value).size(12.0).strong().color(value_color))
                        .truncate(),
                );
            });
        });
    }
}

/// Compact inline `?` help pill that displays a contextual 2-3 sentence tooltip on hover.
pub fn help_tooltip(ui: &mut Ui, tooltip: &str) {
    let (rect, resp) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let bg = if hovered {
            AqwPalette::TAB_ACTIVE_TOP
        } else {
            AqwPalette::BG_INPUT
        };
        let border = if hovered {
            AqwPalette::GOLD_BRIGHT
        } else {
            AqwPalette::GOLD_DARK
        };
        ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "?",
            FontId::proportional(10.5),
            AqwPalette::GOLD_TEXT,
        );
    }
    resp.on_hover_text(tooltip);
}
