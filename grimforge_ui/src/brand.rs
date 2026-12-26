//! Embedded GrimForge brand assets (emblem + metallic gold wordmark) and AQW About modal.

use crate::i18n::Strings;
use crate::theme::{
    AqwPalette, aqw_card, aqw_pill, aqw_primary_button, display_font, paint_vertical_gradient,
};
use egui::{
    Align2, Color32, ColorImage, Context, CornerRadius, Grid, Margin, Order, RichText, Stroke,
    TextureHandle, TextureOptions, vec2,
};
use grimforge_core::{GRIMFORGE_RELEASE_VERSION, GRIMFORGE_RELEASES_PAGE};

/// 256x256 transparent GrimForge open-book gold emblem PNG.
pub const EMBLEM_256_PNG: &[u8] = include_bytes!("../../assets/brand/grimforge-emblem-256.png");

/// 64x64 raw unmultiplied RGBA GrimForge emblem (for window icons and compact chrome).
pub const EMBLEM_64_RGBA: &[u8] = include_bytes!("../../assets/brand/grimforge-emblem-64.rgba");

/// Metallic gold GrimForge wordmark PNG (`#FFF2A6` -> `#FCDB5D` -> `#DBA730` -> `#9F6915`, `#261404` outline).
pub const WORDMARK_GOLD_PNG: &[u8] =
    include_bytes!("../../assets/brand/grimforge-wordmark-gold.png");

pub const APP_NAME: &str = "GrimForge";
/// Single Source of Truth release version mirrored from `grimforge_core::GRIMFORGE_RELEASE_VERSION`.
pub const RELEASE_VERSION: &str = GRIMFORGE_RELEASE_VERSION;
pub const AUTHOR_DISPLAY: &str = "Danny Pratama (@dannypratamaf)";
pub const REPO_DISPLAY: &str = "github.com/dannypratama/grimforge";
pub const REPO_URL: &str = "https://github.com/dannypratama/grimforge";
pub const RELEASES_URL: &str = GRIMFORGE_RELEASES_PAGE;
pub const UPSTREAM_DISPLAY: &str = "Froztt13/Grimlite-Ri (GPL-3.0-or-later)";
pub const UPSTREAM_URL: &str = "https://github.com/Froztt13/Grimlite-Ri";
pub const RUFFLE_DISPLAY: &str = "Ruffle (AQW)";
pub const RUFFLE_URL: &str = "https://ruffle.rs";
pub const LICENSE_DISPLAY: &str = "GNU GPL-3.0-or-later";

/// Decodes an embedded PNG byte slice into an unmultiplied `egui::ColorImage`.
pub fn decode_png(bytes: &[u8]) -> Result<ColorImage, image::ImageError> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Ok(ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        rgba.as_raw(),
    ))
}

/// Decodes the embedded GrimForge emblem into a `ColorImage` for external navbar branding.
pub fn emblem_color_image() -> ColorImage {
    decode_png(EMBLEM_256_PNG)
        .unwrap_or_else(|_| ColorImage::from_rgba_unmultiplied([64, 64], EMBLEM_64_RGBA))
}

/// Decodes the embedded metallic gold GrimForge wordmark into a `ColorImage`.
pub fn wordmark_color_image() -> ColorImage {
    decode_png(WORDMARK_GOLD_PNG)
        .unwrap_or_else(|_| ColorImage::filled([1, 1], Color32::TRANSPARENT))
}

/// Lazily uploaded GPU textures for the GrimForge emblem and metallic gold wordmark.
#[derive(Default)]
pub struct BrandTextures {
    emblem: Option<TextureHandle>,
    wordmark: Option<TextureHandle>,
    wordmark_aspect: f32,
}

impl BrandTextures {
    pub fn emblem(&mut self, ctx: &Context) -> &TextureHandle {
        self.emblem.get_or_insert_with(|| {
            ctx.load_texture(
                "grimforge_brand_emblem",
                emblem_color_image(),
                TextureOptions::LINEAR,
            )
        })
    }

    pub fn wordmark(&mut self, ctx: &Context) -> (&TextureHandle, f32) {
        let aspect = &mut self.wordmark_aspect;
        let tex = self.wordmark.get_or_insert_with(|| {
            let image = wordmark_color_image();
            let [w, h] = image.size;
            *aspect = if h > 0 { w as f32 / h as f32 } else { 4.18 };
            ctx.load_texture(
                "grimforge_brand_wordmark_gold",
                image,
                TextureOptions::LINEAR,
            )
        });
        (tex, *aspect)
    }
}

/// Renders the AQW-styled GrimForge About modal with emblem, metallic gold wordmark,
/// author credits, and upstream GPL-3.0-or-later attribution.
pub fn show_about_modal(ctx: &Context, open: &mut bool, textures: &mut BrandTextures, s: &Strings) {
    if !*open {
        return;
    }

    let screen = ctx.content_rect();
    let compact_screen = screen.height() < 520.0;
    let modal_w = (screen.width() - 28.0).clamp(300.0, 460.0);
    let max_modal_h = (screen.height() - 24.0).max(220.0);

    let emblem_id = textures.emblem(ctx).id();
    let (wordmark_tex, wordmark_aspect) = textures.wordmark(ctx);
    let wordmark_id = wordmark_tex.id();
    let emblem_sz = if compact_screen { 40.0 } else { 56.0 };
    let wordmark_w = if compact_screen { 164.0_f32 } else { 208.0_f32 };
    let wordmark_h = (wordmark_w / wordmark_aspect.max(1.0)).clamp(28.0, 62.0);

    let mut close_clicked = false;
    egui::Window::new(s.about_title)
        .id(egui::Id::new("grimforge_about_modal"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .fixed_size([modal_w, 0.0])
        .max_height(max_modal_h)
        .frame(
            egui::Frame::new()
                .fill(AqwPalette::BG_CHROME)
                .stroke(Stroke::new(1.5, AqwPalette::GOLD_TRIM))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(Margin::ZERO),
        )
        .show(ctx, |ui| {
            // Header bar with AQW dark charcoal gradient and metallic gold underline
            let header_h = 34.0;
            let (header_rect, _) = ui.allocate_exact_size(
                vec2(ui.available_width().max(1.0), header_h),
                egui::Sense::hover(),
            );
            paint_vertical_gradient(ui, header_rect, AqwPalette::BG_PANEL, AqwPalette::BG_CARD);
            ui.painter().line_segment(
                [
                    egui::pos2(header_rect.left(), header_rect.bottom()),
                    egui::pos2(header_rect.right(), header_rect.bottom()),
                ],
                Stroke::new(1.5, AqwPalette::GOLD_TRIM),
            );
            let inner_header = header_rect.shrink2(vec2(12.0, 4.0));
            let mut h_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(inner_header)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            h_ui.label(
                RichText::new(s.about_title)
                    .font(display_font(ctx, 16.5))
                    .color(AqwPalette::GOLD_SOFT),
            );
            h_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("v{RELEASE_VERSION}"))
                        .size(11.0)
                        .strong()
                        .color(AqwPalette::GOLD_SOFT),
                );
            });

            // Scrollable body so the modal never clips on phone landscape screens
            let footer_h = 40.0;
            let scroll_max_h = (max_modal_h - header_h - footer_h - 8.0).max(120.0);
            egui::Frame::NONE
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("grimforge_about_scroll")
                        .max_height(scroll_max_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.image((emblem_id, vec2(emblem_sz, emblem_sz)));
                                ui.add_space(4.0);
                                ui.image((wordmark_id, vec2(wordmark_w, wordmark_h)));
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(s.about_tagline)
                                        .size(11.5)
                                        .color(AqwPalette::TEXT_SECONDARY),
                                );
                                ui.add_space(5.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
                                    aqw_pill(
                                        ui,
                                        &format!("GrimForge v{RELEASE_VERSION}"),
                                        AqwPalette::GOLD_SOFT,
                                    );
                                    aqw_pill(ui, "Windows & Android", AqwPalette::CLASS_CYAN);
                                    aqw_pill(ui, "Open Source · GPL-3.0", AqwPalette::ONLINE_GREEN);
                                });
                            });

                            ui.add_space(8.0);

                            // Why GrimForge value proposition card
                            aqw_card(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.label(
                                    RichText::new(s.about_why_title)
                                        .size(10.5)
                                        .strong()
                                        .color(AqwPalette::GOLD_SOFT),
                                );
                                for bullet in [s.about_why_1, s.about_why_2, s.about_why_3] {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(format!("• {bullet}"))
                                                .size(11.0)
                                                .color(AqwPalette::TEXT_PRIMARY),
                                        )
                                        .wrap(),
                                    );
                                }
                            });

                            ui.add_space(6.0);

                            // Account Safety & Privacy reassurance card
                            aqw_card(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.label(
                                    RichText::new(s.about_safety_title)
                                        .size(10.5)
                                        .strong()
                                        .color(AqwPalette::ONLINE_GREEN),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(s.about_safety_body)
                                            .size(11.0)
                                            .color(AqwPalette::TEXT_SECONDARY),
                                    )
                                    .wrap(),
                                );
                            });

                            ui.add_space(6.0);

                            // Credits & Links card
                            aqw_card(ui, |ui| {
                                Grid::new("grimforge_about_credits_grid")
                                    .num_columns(2)
                                    .spacing([12.0, 5.0])
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(s.about_author)
                                                .size(11.0)
                                                .color(AqwPalette::GOLD_TEXT),
                                        );
                                        ui.label(
                                            RichText::new(AUTHOR_DISPLAY)
                                                .size(11.5)
                                                .color(Color32::WHITE),
                                        );
                                        ui.end_row();

                                        ui.label(
                                            RichText::new(s.about_repo)
                                                .size(11.0)
                                                .color(AqwPalette::GOLD_TEXT),
                                        );
                                        ui.hyperlink_to(
                                            RichText::new(REPO_DISPLAY)
                                                .size(11.5)
                                                .color(AqwPalette::GOLD_SOFT),
                                            REPO_URL,
                                        );
                                        ui.end_row();

                                        ui.label(
                                            RichText::new(s.about_upstream)
                                                .size(11.0)
                                                .color(AqwPalette::GOLD_TEXT),
                                        );
                                        ui.hyperlink_to(
                                            RichText::new(UPSTREAM_DISPLAY)
                                                .size(11.5)
                                                .color(AqwPalette::TEXT_PRIMARY),
                                            UPSTREAM_URL,
                                        );
                                        ui.end_row();

                                        ui.label(
                                            RichText::new(s.about_engine)
                                                .size(11.0)
                                                .color(AqwPalette::GOLD_TEXT),
                                        );
                                        ui.hyperlink_to(
                                            RichText::new(RUFFLE_DISPLAY)
                                                .size(11.5)
                                                .color(AqwPalette::TEXT_PRIMARY),
                                            RUFFLE_URL,
                                        );
                                        ui.end_row();

                                        ui.label(
                                            RichText::new(s.about_license)
                                                .size(11.0)
                                                .color(AqwPalette::GOLD_TEXT),
                                        );
                                        ui.label(
                                            RichText::new(LICENSE_DISPLAY)
                                                .size(11.5)
                                                .color(AqwPalette::TEXT_SECONDARY),
                                        );
                                        ui.end_row();
                                    });
                            });
                        });

                    ui.add_space(8.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if aqw_primary_button(ui, s.btn_close, vec2(92.0, 26.0)).clicked() {
                            close_clicked = true;
                        }
                    });
                });
        });

    if close_clicked || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_brand_assets_decode_with_alpha_and_metallic_gold() {
        assert_eq!(EMBLEM_64_RGBA.len(), 64 * 64 * 4);

        let emblem = decode_png(EMBLEM_256_PNG).expect("emblem 256 PNG decodes");
        assert_eq!(emblem.size, [256, 256]);
        assert!(
            emblem.pixels.iter().any(|p| p.a() == 0),
            "emblem must preserve transparent corners"
        );

        let wordmark = decode_png(WORDMARK_GOLD_PNG).expect("gold wordmark PNG decodes");
        assert!(wordmark.size[0] >= 500 && wordmark.size[1] >= 100);
        assert_eq!(
            wordmark.pixels[0].a(),
            0,
            "wordmark top-left corner must be transparent"
        );
        // Verify metallic gold pixels exist (warm yellow-gold where R > G > B and R > 180)
        let has_gold = wordmark
            .pixels
            .iter()
            .any(|p| p.a() > 200 && p.r() > 200 && p.g() > 140 && p.r() > p.b() + 80);
        assert!(
            has_gold,
            "wordmark must be rendered in metallic gold, not plain white"
        );
    }

    #[test]
    fn about_version_matches_core_release_ssot() {
        assert_eq!(RELEASE_VERSION, grimforge_core::GRIMFORGE_RELEASE_VERSION);
        assert_eq!(RELEASES_URL, grimforge_core::GRIMFORGE_RELEASES_PAGE);
    }
}
