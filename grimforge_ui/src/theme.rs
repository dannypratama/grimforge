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

/// Measures the ideal button width for `label` at 12px proportional font with horizontal padding.
pub fn measure_button_width(ui: &Ui, label: &str, min_width: f32) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::proportional(12.0),
        Color32::WHITE,
    );
    (galley.size().x + 18.0).ceil().max(min_width)
}

/// Paints single-line button text strictly clipped inside `rect` with clean ellipsis when cramped,
/// returning `true` if the label had to be truncated (so callers can attach a full-text tooltip).
fn paint_button_label(ui: &Ui, rect: Rect, label: &str, color: Color32, drop_shadow: bool) -> bool {
    let inner_w = (rect.width() - 8.0).max(12.0);
    let font = FontId::proportional(12.0);
    let mut galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), color);
    let mut truncated = false;

    if galley.size().x > inner_w {
        truncated = true;
        let mut chars: Vec<char> = label.chars().collect();
        while !chars.is_empty() {
            chars.pop();
            let candidate: String = chars.iter().collect::<String>() + "...";
            let g = ui.painter().layout_no_wrap(candidate, font.clone(), color);
            if g.size().x <= inner_w || chars.len() <= 2 {
                galley = g;
                break;
            }
        }
    }

    let pos = Pos2::new(
        rect.center().x - galley.size().x * 0.5,
        rect.center().y - galley.size().y * 0.5,
    );
    let clipped = ui.painter().with_clip_rect(rect.shrink(3.0));
    if drop_shadow {
        let shadow_galley =
            ui.painter()
                .layout_no_wrap(galley.job.text.clone(), font, Color32::BLACK);
        clipped.galley(pos + vec2(0.0, 1.0), shadow_galley, Color32::BLACK);
    }
    clipped.galley(pos, galley, color);
    truncated
}

/// Authentic AQW glossy crimson primary action button with gold bevel border.
/// Text is always clipped cleanly inside the button bounds and respects disabled UI state.
pub fn aqw_primary_button(ui: &mut Ui, label: &str, size: egui::Vec2) -> Response {
    let enabled = ui.is_enabled();
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, mut resp) = ui.allocate_exact_size(size, sense);
    if enabled {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let mut truncated = false;
    if ui.is_rect_visible(rect) {
        let hovered = enabled && resp.hovered();
        let (top, mid, low, border, text_color) = if !enabled {
            (
                Color32::from_rgb(76, 32, 30),
                Color32::from_rgb(58, 22, 22),
                Color32::from_rgb(70, 28, 28),
                AqwPalette::STEEL_BORDER,
                AqwPalette::TEXT_MUTED,
            )
        } else if hovered {
            (
                Color32::from_rgb(205, 36, 28),
                Color32::from_rgb(159, 4, 4),
                AqwPalette::CRIMSON_SHEEN,
                AqwPalette::GOLD_BRIGHT,
                Color32::WHITE,
            )
        } else {
            (
                AqwPalette::CRIMSON_TOP,
                AqwPalette::CRIMSON_MID,
                AqwPalette::CRIMSON_LOW,
                AqwPalette::GOLD_TRIM,
                Color32::WHITE,
            )
        };

        let inner = rect.shrink(1.5);
        let split_y = inner.top() + inner.height() * 0.45;
        let upper = Rect::from_min_max(inner.min, Pos2::new(inner.max.x, split_y));
        let lower = Rect::from_min_max(Pos2::new(inner.min.x, split_y), inner.max);

        paint_vertical_gradient(ui, upper, top, mid);
        paint_vertical_gradient(ui, lower, mid, low);

        if enabled {
            ui.painter().line_segment(
                [
                    Pos2::new(inner.left() + 1.0, inner.top() + 0.5),
                    Pos2::new(inner.right() - 1.0, inner.top() + 0.5),
                ],
                Stroke::new(1.0, AqwPalette::CRIMSON_SPECULAR),
            );
        }

        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(3),
            Stroke::new(1.5, border),
            StrokeKind::Inside,
        );

        truncated = paint_button_label(ui, rect, label, text_color, enabled);
    }
    if truncated {
        resp = resp.on_hover_text(label);
    }
    resp
}

/// Auto-sized AQW glossy crimson primary action button that fits `label` without overflow.
pub fn aqw_primary_btn(ui: &mut Ui, label: &str, height: f32) -> Response {
    let w = measure_button_width(ui, label, 56.0).min(ui.available_width().max(56.0));
    aqw_primary_button(ui, label, vec2(w, height))
}

/// Obsidian-gold secondary button, switching to warm bronze fill when `active` is `true`.
/// Text is always clipped cleanly inside the button bounds and respects disabled UI state.
pub fn aqw_secondary_button(ui: &mut Ui, label: &str, active: bool, size: egui::Vec2) -> Response {
    let enabled = ui.is_enabled();
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, mut resp) = ui.allocate_exact_size(size, sense);
    if enabled {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let mut truncated = false;
    if ui.is_rect_visible(rect) {
        let hovered = enabled && resp.hovered();
        let (top, bot, border) = if !enabled {
            (
                Color32::from_rgb(30, 30, 30),
                Color32::from_rgb(18, 18, 18),
                AqwPalette::BORDER_CTRL,
            )
        } else if active {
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

        let text_color = if !enabled {
            AqwPalette::TEXT_MUTED
        } else if active {
            AqwPalette::GOLD_SOFT
        } else {
            Color32::WHITE
        };
        truncated = paint_button_label(ui, rect, label, text_color, false);
    }
    if truncated {
        resp = resp.on_hover_text(label);
    }
    resp
}

/// Auto-sized obsidian-gold secondary button that fits `label` without overflow.
pub fn aqw_secondary_btn(ui: &mut Ui, label: &str, active: bool, height: f32) -> Response {
    let w = measure_button_width(ui, label, 44.0).min(ui.available_width().max(44.0));
    aqw_secondary_button(ui, label, active, vec2(w, height))
}

/// Gunmetal steel button used for inactive / OFF states.
pub fn aqw_steel_button(ui: &mut Ui, label: &str, size: egui::Vec2) -> Response {
    let enabled = ui.is_enabled();
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, mut resp) = ui.allocate_exact_size(size, sense);
    if enabled {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let mut truncated = false;
    if ui.is_rect_visible(rect) {
        let border = if enabled && resp.hovered() {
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
        let text_color = if enabled {
            AqwPalette::TEXT_SECONDARY
        } else {
            AqwPalette::TEXT_MUTED
        };
        truncated = paint_button_label(ui, rect, label, text_color, false);
    }
    if truncated {
        resp = resp.on_hover_text(label);
    }
    resp
}

/// Auto-sized gunmetal steel button that fits `label` without overflow.
pub fn aqw_steel_btn(ui: &mut Ui, label: &str, height: f32) -> Response {
    let w = measure_button_width(ui, label, 48.0).min(ui.available_width().max(48.0));
    aqw_steel_button(ui, label, vec2(w, height))
}

/// Shared atomic status badge pill used uniformly across Audit, Party, and Bot panels.
/// Truncates cleanly inside narrow viewports so pills never overflow phone cards.
pub fn aqw_pill(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 30);
    let pad = vec2(7.0, 2.5);
    // Measure against the container width (not just remaining space on the current wrapped line)
    // so horizontal_wrapped can move the entire pill cleanly to the next line without truncating.
    let container_w = ui.max_rect().width().max(ui.available_width());
    let max_text_w = (container_w - pad.x * 2.0 - 2.0).max(24.0);
    let galley = egui::WidgetText::from(RichText::new(text).size(10.5).strong().color(color))
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            max_text_w,
            egui::TextStyle::Body,
        );
    let desired = galley.size() + pad * 2.0;
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::hover());
    if ui.is_rect_visible(rect) {
        let border = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 155);
        ui.painter().rect(
            rect,
            CornerRadius::same(3),
            bg,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let text_pos = Pos2::new(rect.left() + pad.x, rect.center().y - galley.size().y * 0.5);
        ui.painter().galley(text_pos, galley, color);
    }
    resp
}

/// Semantic vector status icon types replacing raw ASCII bracket tags (`[OK]`, `[W:n]`, `[ERR]`, `[X]`, `[?]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusIcon {
    Ok,
    Missing,
    Warn,
    Error,
    Manual,
    Info,
}

/// Paints a crisp vector chevron (`>` collapsed, `v` expanded) centered at `center`.
pub fn draw_chevron(
    painter: &egui::Painter,
    center: Pos2,
    size: f32,
    expanded: bool,
    color: Color32,
) {
    let stroke = Stroke::new(1.65, color);
    if expanded {
        let p0 = Pos2::new(center.x - size, center.y - size * 0.45);
        let p1 = Pos2::new(center.x, center.y + size * 0.55);
        let p2 = Pos2::new(center.x + size, center.y - size * 0.45);
        painter.line_segment([p0, p1], stroke);
        painter.line_segment([p1, p2], stroke);
    } else {
        let p0 = Pos2::new(center.x - size * 0.45, center.y - size);
        let p1 = Pos2::new(center.x + size * 0.55, center.y);
        let p2 = Pos2::new(center.x - size * 0.45, center.y + size);
        painter.line_segment([p0, p1], stroke);
        painter.line_segment([p1, p2], stroke);
    }
}

/// Paints a clean geometric vector status icon (zero ASCII brackets).
pub fn draw_status_icon(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    icon: StatusIcon,
    color: Color32,
) {
    let soft_bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 34);
    let ring_stroke = Stroke::new(1.2, color);
    let glyph_stroke = Stroke::new(1.6, color);

    match icon {
        StatusIcon::Ok => {
            painter.circle_filled(center, radius, soft_bg);
            painter.circle_stroke(center, radius, ring_stroke);
            let p0 = Pos2::new(center.x - radius * 0.48, center.y + radius * 0.04);
            let p1 = Pos2::new(center.x - radius * 0.12, center.y + radius * 0.42);
            let p2 = Pos2::new(center.x + radius * 0.52, center.y - radius * 0.38);
            painter.line_segment([p0, p1], glyph_stroke);
            painter.line_segment([p1, p2], glyph_stroke);
        }
        StatusIcon::Missing | StatusIcon::Error => {
            painter.circle_filled(center, radius, soft_bg);
            painter.circle_stroke(center, radius, ring_stroke);
            let d = radius * 0.42;
            painter.line_segment(
                [
                    Pos2::new(center.x - d, center.y - d),
                    Pos2::new(center.x + d, center.y + d),
                ],
                glyph_stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x + d, center.y - d),
                    Pos2::new(center.x - d, center.y + d),
                ],
                glyph_stroke,
            );
        }
        StatusIcon::Warn => {
            let tri = vec![
                Pos2::new(center.x, center.y - radius * 1.05),
                Pos2::new(center.x + radius * 1.05, center.y + radius * 0.85),
                Pos2::new(center.x - radius * 1.05, center.y + radius * 0.85),
            ];
            painter.add(Shape::convex_polygon(tri.clone(), soft_bg, Stroke::NONE));
            painter.add(Shape::closed_line(tri, ring_stroke));
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y - radius * 0.42),
                    Pos2::new(center.x, center.y + radius * 0.18),
                ],
                glyph_stroke,
            );
            painter.circle_filled(Pos2::new(center.x, center.y + radius * 0.50), 1.05, color);
        }
        StatusIcon::Manual => {
            painter.circle_filled(center, radius, soft_bg);
            painter.circle_stroke(center, radius, ring_stroke);
            painter.text(
                Pos2::new(center.x, center.y + 0.3),
                egui::Align2::CENTER_CENTER,
                "?",
                FontId::proportional(radius * 1.55),
                color,
            );
        }
        StatusIcon::Info => {
            painter.circle_filled(center, radius, soft_bg);
            painter.circle_stroke(center, radius, ring_stroke);
            painter.circle_filled(Pos2::new(center.x, center.y - radius * 0.36), 1.0, color);
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y - radius * 0.05),
                    Pos2::new(center.x, center.y + radius * 0.48),
                ],
                glyph_stroke,
            );
        }
    }
}

/// Renders a standalone 16x16 crisp vector status icon.
pub fn aqw_status_icon(ui: &mut Ui, icon: StatusIcon, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        draw_status_icon(ui.painter(), rect.center(), 6.5, icon, color);
    }
    resp
}

/// Renders a refined soft-tinted badge pairing a crisp vector [`StatusIcon`] with optional text.
pub fn aqw_status_badge(ui: &mut Ui, icon: StatusIcon, label: &str, color: Color32) -> Response {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 26);
    let border = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 145);
    let icon_d = 11.5_f32;
    let pad_x = 6.0_f32;
    let pad_y = 2.5_f32;

    let galley = if label.is_empty() {
        None
    } else {
        Some(
            egui::WidgetText::from(RichText::new(label).size(10.5).strong().color(color))
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    egui::TextStyle::Body,
                ),
        )
    };

    let gap = if galley.is_some() { 4.5 } else { 0.0 };
    let text_w = galley.as_ref().map_or(0.0, |g| g.size().x);
    let text_h = galley.as_ref().map_or(icon_d, |g| g.size().y);
    let desired = vec2(
        pad_x * 2.0 + icon_d + gap + text_w,
        text_h.max(icon_d) + pad_y * 2.0,
    );
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::hover());

    if ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            CornerRadius::same(4),
            bg,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let icon_center = Pos2::new(rect.left() + pad_x + icon_d * 0.5, rect.center().y);
        draw_status_icon(ui.painter(), icon_center, icon_d * 0.47, icon, color);
        if let Some(g) = galley {
            let text_pos = Pos2::new(
                rect.left() + pad_x + icon_d + gap,
                rect.center().y - g.size().y * 0.5,
            );
            ui.painter().galley(text_pos, g, color);
        }
    }
    resp
}

/// Compact inline collapsible section toggle with painted vector chevron and distinct accordion chrome.
/// Clamps width to the parent container so narrow mobile screens never clip.
pub fn aqw_collapsible_toggle(ui: &mut Ui, title: &str, expanded: &mut bool) -> Response {
    let text_color = if *expanded {
        AqwPalette::GOLD_SOFT
    } else {
        AqwPalette::TEXT_PRIMARY
    };
    let avail = ui.available_width().max(64.0);
    let max_text_w = (avail - 30.0).max(28.0);
    let galley = egui::WidgetText::from(RichText::new(title).size(11.5).strong().color(text_color))
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            max_text_w,
            egui::TextStyle::Body,
        );
    let h = 23.0_f32;
    let w = (galley.size().x + 30.0).ceil().min(avail);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        *expanded = !*expanded;
    }

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let fill = if *expanded {
            AqwPalette::BG_CARD
        } else if hovered {
            AqwPalette::BG_PANEL
        } else {
            AqwPalette::BG_LIST
        };
        let border = if hovered || *expanded {
            AqwPalette::GOLD_DARK
        } else {
            AqwPalette::BORDER_CTRL
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(4),
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        if *expanded {
            let accent = Rect::from_min_size(
                Pos2::new(rect.left() + 1.0, rect.top() + 3.0),
                vec2(2.5, rect.height() - 6.0),
            );
            ui.painter()
                .rect_filled(accent, CornerRadius::same(1), AqwPalette::GOLD_TRIM);
        }
        let chev_color = if *expanded || hovered {
            AqwPalette::GOLD_BRIGHT
        } else {
            AqwPalette::TEXT_SECONDARY
        };
        draw_chevron(
            ui.painter(),
            Pos2::new(rect.left() + 12.5, rect.center().y),
            3.6,
            *expanded,
            chev_color,
        );
        let text_pos = Pos2::new(rect.left() + 22.0, rect.center().y - galley.size().y * 0.5);
        ui.painter().galley(text_pos, galley, text_color);
    }
    resp
}

/// Full-width sleek AQW accordion header bar with left vector chevron, bold title,
/// and optional right-aligned status summary pill.
pub fn aqw_collapsible_header(
    ui: &mut Ui,
    title: &str,
    expanded: &mut bool,
    right_badge: Option<(StatusIcon, &str, Color32)>,
) -> Response {
    let w = ui.available_width().max(120.0);
    let h = 28.0_f32;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        *expanded = !*expanded;
    }

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let fill = if *expanded {
            Color32::from_rgb(35, 29, 22)
        } else if hovered {
            AqwPalette::BG_CARD
        } else {
            AqwPalette::BG_LIST
        };
        let border = if hovered {
            AqwPalette::GOLD_TRIM
        } else if *expanded {
            AqwPalette::GOLD_DARK
        } else {
            AqwPalette::BORDER_HAIR
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(4),
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        if *expanded {
            let accent = Rect::from_min_size(
                Pos2::new(rect.left() + 1.0, rect.top() + 4.0),
                vec2(2.5, rect.height() - 8.0),
            );
            ui.painter()
                .rect_filled(accent, CornerRadius::same(1), AqwPalette::GOLD_BRIGHT);
        }

        let chev_color = if *expanded || hovered {
            AqwPalette::GOLD_BRIGHT
        } else {
            AqwPalette::TEXT_MUTED
        };
        draw_chevron(
            ui.painter(),
            Pos2::new(rect.left() + 13.0, rect.center().y),
            3.8,
            *expanded,
            chev_color,
        );

        let mut right_reserved = 10.0_f32;
        if let Some((icon, badge_text, badge_color)) = right_badge {
            let badge_galley = egui::WidgetText::from(
                RichText::new(badge_text)
                    .size(10.0)
                    .strong()
                    .color(badge_color),
            )
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Body,
            );
            let icon_d = 10.5_f32;
            let badge_w = 12.0 + icon_d + 4.0 + badge_galley.size().x;
            let badge_h = 18.0_f32;
            let badge_rect = Rect::from_min_size(
                Pos2::new(
                    rect.right() - badge_w - 7.0,
                    rect.center().y - badge_h * 0.5,
                ),
                vec2(badge_w, badge_h),
            );
            let bg = Color32::from_rgba_unmultiplied(
                badge_color.r(),
                badge_color.g(),
                badge_color.b(),
                24,
            );
            let bdr = Color32::from_rgba_unmultiplied(
                badge_color.r(),
                badge_color.g(),
                badge_color.b(),
                135,
            );
            ui.painter().rect(
                badge_rect,
                CornerRadius::same(3),
                bg,
                Stroke::new(1.0, bdr),
                StrokeKind::Inside,
            );
            draw_status_icon(
                ui.painter(),
                Pos2::new(
                    badge_rect.left() + 6.0 + icon_d * 0.5,
                    badge_rect.center().y,
                ),
                icon_d * 0.46,
                icon,
                badge_color,
            );
            ui.painter().galley(
                Pos2::new(
                    badge_rect.left() + 6.0 + icon_d + 4.0,
                    badge_rect.center().y - badge_galley.size().y * 0.5,
                ),
                badge_galley,
                badge_color,
            );
            right_reserved = badge_w + 16.0;
        }

        let title_color = if *expanded {
            AqwPalette::GOLD_SOFT
        } else {
            AqwPalette::TEXT_PRIMARY
        };
        let max_title_w = (rect.width() - 26.0 - right_reserved).max(40.0);
        let title_galley =
            egui::WidgetText::from(RichText::new(title).size(12.0).strong().color(title_color))
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Truncate),
                    max_title_w,
                    egui::TextStyle::Body,
                );
        ui.painter().galley(
            Pos2::new(
                rect.left() + 24.0,
                rect.center().y - title_galley.size().y * 0.5,
            ),
            title_galley,
            title_color,
        );
    }
    resp
}

/// Styled AQW dropdown wrapper matching `aqw_text_input` height (`24px`) with obsidian-gold chrome.
pub fn aqw_dropdown<R>(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    selected_text: &str,
    width: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) {
    ui.scope(|ui| {
        let style = ui.style_mut();
        style.spacing.button_padding = vec2(8.0, 4.0);
        style.spacing.interact_size.y = 24.0;
        style.visuals.widgets.inactive.bg_fill = AqwPalette::BG_INPUT;
        style.visuals.widgets.inactive.weak_bg_fill = AqwPalette::BG_INPUT;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, AqwPalette::GOLD_DARK);
        style.visuals.widgets.hovered.bg_fill = AqwPalette::BG_CARD;
        style.visuals.widgets.hovered.weak_bg_fill = AqwPalette::BG_CARD;
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, AqwPalette::GOLD_BRIGHT);
        style.visuals.widgets.open.bg_fill = AqwPalette::BG_CARD;
        style.visuals.widgets.open.weak_bg_fill = AqwPalette::BG_CARD;
        style.visuals.widgets.open.bg_stroke = Stroke::new(1.2, AqwPalette::GOLD_TRIM);
        style.visuals.popup_shadow = egui::Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(170),
        };

        egui::ComboBox::from_id_salt(id_salt)
            .selected_text(
                RichText::new(selected_text)
                    .size(11.5)
                    .color(AqwPalette::TEXT_PRIMARY),
            )
            .width(width)
            .height(220.0)
            .show_ui(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                add_contents(ui);
            });
    });
}

/// Compact obsidian-cyan map teleport chip with painted vector arrow icon (replaces noisy `/join ...` buttons).
pub fn aqw_map_jump_btn(ui: &mut Ui, map: &str) -> Response {
    let clean_map = map.trim();
    let galley = egui::WidgetText::from(
        RichText::new(clean_map)
            .size(10.5)
            .strong()
            .color(AqwPalette::CLASS_CYAN),
    )
    .into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Body,
    );
    let h = 20.0_f32;
    let w = (galley.size().x + 24.0).ceil();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("/join {clean_map}"));

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let fill = if hovered {
            Color32::from_rgba_unmultiplied(51, 181, 255, 36)
        } else {
            Color32::from_rgba_unmultiplied(51, 181, 255, 16)
        };
        let border = if hovered {
            AqwPalette::CLASS_CYAN
        } else {
            Color32::from_rgba_unmultiplied(51, 181, 255, 110)
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(4),
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        // Tiny vector portal/arrow icon on left
        let cx = rect.left() + 8.5;
        let cy = rect.center().y;
        let st = Stroke::new(1.3, AqwPalette::CLASS_CYAN);
        ui.painter()
            .line_segment([Pos2::new(cx - 3.5, cy), Pos2::new(cx + 3.0, cy)], st);
        ui.painter()
            .line_segment([Pos2::new(cx + 0.5, cy - 2.6), Pos2::new(cx + 3.2, cy)], st);
        ui.painter()
            .line_segment([Pos2::new(cx + 0.5, cy + 2.6), Pos2::new(cx + 3.2, cy)], st);
        ui.painter().galley(
            Pos2::new(rect.left() + 16.5, rect.center().y - galley.size().y * 0.5),
            galley,
            AqwPalette::CLASS_CYAN,
        );
    }
    resp
}

/// Renders two sections side-by-side in Wide mode (`>= 600px`) and stacked vertically in Compact mode.
/// Uses a single `FnMut(&mut Ui, usize)` callback (`0` = left/top, `1` = right/bottom) so callers can
/// freely borrow mutable state across both columns without conflicting closure captures.
pub fn responsive_two_columns(ui: &mut Ui, wide: bool, mut render_col: impl FnMut(&mut Ui, usize)) {
    if wide && ui.available_width() >= 600.0 {
        ui.columns(2, |cols| {
            cols[0].spacing_mut().item_spacing.y = 6.0;
            cols[1].spacing_mut().item_spacing.y = 6.0;
            render_col(&mut cols[0], 0);
            render_col(&mut cols[1], 1);
        });
    } else {
        render_col(ui, 0);
        render_col(ui, 1);
    }
}

/// Square ruby-gold AQW checkbox matching the Advanced Options screen.
///
/// Allocates box + label as a single atomic rect measured against the parent container width,
/// so checkboxes inside `ui.horizontal_wrapped` cleanly wrap to the next row instead of
/// collapsing their label into 1-character vertical slivers.
pub fn aqw_checkbox(ui: &mut Ui, checked: &mut bool, label: &str) -> Response {
    let box_size = 16.0_f32;
    let gap = if label.is_empty() { 0.0 } else { 7.0 };
    let container_w = ui.max_rect().width().max(ui.available_width());
    let max_label_w = (container_w - box_size - gap - 4.0).max(96.0);

    let galley = if label.is_empty() {
        None
    } else {
        Some(
            egui::WidgetText::from(
                RichText::new(label)
                    .size(12.5)
                    .color(AqwPalette::TEXT_PRIMARY),
            )
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Wrap),
                max_label_w,
                egui::TextStyle::Body,
            ),
        )
    };

    let text_size = galley.as_ref().map_or(vec2(0.0, 0.0), |g| g.size());
    let total_w = box_size + gap + text_size.x;
    let total_h = box_size.max(text_size.y);

    let (rect, mut resp) = ui.allocate_exact_size(vec2(total_w, total_h), Sense::click());
    resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }

    if ui.is_rect_visible(rect) {
        let box_rect = Rect::from_min_size(
            Pos2::new(
                rect.left(),
                rect.top() + ((total_h - box_size) * 0.5).max(0.0),
            ),
            vec2(box_size, box_size),
        );
        let fill = if *checked {
            Color32::from_rgb(184, 10, 10)
        } else {
            Color32::from_rgb(90, 0, 0)
        };
        let border = if resp.hovered() {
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
        if let Some(g) = galley {
            let text_y = rect.top() + ((total_h - g.size().y) * 0.5).max(0.0);
            ui.painter().galley(
                Pos2::new(rect.left() + box_size + gap, text_y),
                g,
                AqwPalette::TEXT_PRIMARY,
            );
        }
    }

    resp
}

/// Key-value telemetry row that measures actual pixel width against `ui.available_width()`:
/// stays crisp single-line when both fit comfortably, and stacks cleanly without clipping otherwise.
pub fn kv_row(ui: &mut Ui, label: &str, value: &str, value_color: Color32) {
    let avail_w = ui.available_width();
    let label_w = ui
        .painter()
        .layout_no_wrap(
            label.to_string(),
            FontId::proportional(12.0),
            AqwPalette::TEXT_MUTED,
        )
        .size()
        .x;
    let value_w = ui
        .painter()
        .layout_no_wrap(value.to_string(), FontId::proportional(12.0), value_color)
        .size()
        .x;

    if label_w + value_w + 18.0 > avail_w {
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

/// Responsive AQW tab bar: uses equal-width columns when the dock has enough room,
/// and switches cleanly to wrapped auto-measured pills on narrow/portrait phone viewports.
pub fn aqw_tab_bar<T: Copy + PartialEq>(
    ui: &mut Ui,
    items: &[(T, &str)],
    active: &mut T,
    height: f32,
) {
    if items.is_empty() {
        return;
    }
    let avail = ui.available_width();
    let min_col_total = (items.len() as f32) * 82.0;
    if avail >= min_col_total {
        ui.columns(items.len(), |cols| {
            for (idx, &(value, label)) in items.iter().enumerate() {
                let w = cols[idx].available_width().max(40.0);
                if aqw_secondary_button(&mut cols[idx], label, *active == value, vec2(w, height))
                    .clicked()
                {
                    *active = value;
                }
            }
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for &(value, label) in items {
                if aqw_secondary_btn(ui, label, *active == value, height).clicked() {
                    *active = value;
                }
            }
        });
    }
}
