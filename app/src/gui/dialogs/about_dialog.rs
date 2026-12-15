use crate::gui::text;
use chrono::DateTime;
use egui::{Align2, Grid, Image};
use unic_langid::LanguageIdentifier;

const VERGEN_UNKNOWN: &str = "VERGEN_IDEMPOTENT_OUTPUT";

/// Renders the GrimForge About dialog (used in `--gui` menu-bar mode).
pub fn show_about_dialog(locale: &LanguageIdentifier, egui_ctx: &egui::Context) -> bool {
    let mut keep_open = true;

    egui::Window::new("About GrimForge")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .open(&mut keep_open)
        .show(egui_ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add(
                    Image::new(egui::include_image!(
                        "../../../../assets/brand/grimforge-emblem-256.png"
                    ))
                    .max_width(72.0),
                );
                ui.add_space(4.0);
                ui.add(
                    Image::new(egui::include_image!(
                        "../../../../assets/brand/grimforge-wordmark-gold.png"
                    ))
                    .max_width(240.0),
                );
                ui.add_space(6.0);
                Grid::new("about_grimforge_version_info")
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("Author");
                        ui.label(grimforge_ui::brand::AUTHOR_DISPLAY);
                        ui.end_row();

                        ui.label("Repository");
                        ui.hyperlink_to(
                            grimforge_ui::brand::REPO_DISPLAY,
                            grimforge_ui::brand::REPO_URL,
                        );
                        ui.end_row();

                        ui.label("Upstream Base");
                        ui.hyperlink_to(
                            grimforge_ui::brand::UPSTREAM_DISPLAY,
                            grimforge_ui::brand::UPSTREAM_URL,
                        );
                        ui.end_row();

                        ui.label(text(locale, "about-ruffle-version"));
                        ui.label(env!("CARGO_PKG_VERSION"));
                        ui.end_row();

                        ui.label(text(locale, "about-ruffle-channel"));
                        ui.label(env!("CFG_RELEASE_CHANNEL"));
                        ui.end_row();

                        let build_time = env!("VERGEN_BUILD_TIMESTAMP");
                        if build_time != VERGEN_UNKNOWN {
                            ui.label(text(locale, "about-ruffle-build-time"));
                            ui.label(
                                DateTime::parse_from_rfc3339(build_time)
                                    .map(|t| t.format("%c").to_string())
                                    .unwrap_or_else(|_| build_time.to_string()),
                            );
                            ui.end_row();
                        }

                        let sha = env!("VERGEN_GIT_SHA");
                        if sha != VERGEN_UNKNOWN {
                            ui.label(text(locale, "about-ruffle-commit-ref"));
                            ui.label(sha);
                            ui.end_row();
                        }

                        let commit_time = env!("VERGEN_GIT_COMMIT_TIMESTAMP");
                        if sha != VERGEN_UNKNOWN {
                            ui.label(text(locale, "about-ruffle-commit-time"));
                            ui.label(
                                DateTime::parse_from_rfc3339(commit_time)
                                    .map(|t| t.format("%c").to_string())
                                    .unwrap_or_else(|_| commit_time.to_string()),
                            );
                            ui.end_row();
                        }

                        ui.label(text(locale, "about-ruffle-build-features"));
                        ui.horizontal_wrapped(|ui| {
                            ui.label(env!("VERGEN_CARGO_FEATURES").replace(',', ", "));
                        });
                        ui.end_row();
                    });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.hyperlink_to("GrimForge GitHub", grimforge_ui::brand::REPO_URL);
                    ui.hyperlink_to("Grimlite Ri Upstream", grimforge_ui::brand::UPSTREAM_URL);
                    ui.hyperlink_to("Ruffle", grimforge_ui::brand::RUFFLE_URL);
                    ui.shrink_width_to_current();
                });
            })
        });

    keep_open
}
