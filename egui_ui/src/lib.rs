//! Grimlite Ri cross-platform egui overlay & detached tool windows.

pub mod about;
pub mod bot_managers;
pub mod command_editor;
pub mod game_options;
pub mod low_resource;
pub mod maid;
pub mod mobile;
pub mod system;
pub mod text_menu;
pub mod theme;
pub mod tools;
pub mod updater;

use crate::about::AboutWindow;
use crate::bot_managers::{BotManagerWindow, FileDialogFn};
use crate::game_options::GameOptionsWindow;
use crate::low_resource::LowResourceOverlay;
use crate::tools::ToolsWindows;
use egui::{Color32, Context, Panel, RichText, ScrollArea, Ui};
use grimlite_bot::Bot;
use grimlite_bot::host::FlashArg;
use std::sync::Arc;

pub use mobile::MOBILE_RAIL_WIDTH;

/// User-selected Android graphics backend preference (persisted in `graphics.txt`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MobileGraphicsApi {
    Auto = 0,
    Vulkan = 1,
    Gl = 2,
    SoftwareCpu = 3,
}

impl MobileGraphicsApi {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Vulkan,
            2 => Self::Gl,
            3 => Self::SoftwareCpu,
            _ => Self::Auto,
        }
    }

    pub fn from_str_tag(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "vulkan" | "vk" => Self::Vulkan,
            "gl" | "gles" | "opengl" => Self::Gl,
            "cpu" | "software" | "vello" => Self::SoftwareCpu,
            _ => Self::Auto,
        }
    }

    pub fn as_str_tag(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Vulkan => "vulkan",
            Self::Gl => "gl",
            Self::SoftwareCpu => "cpu",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Vulkan => "Vulkan",
            Self::Gl => "GLES",
            Self::SoftwareCpu => "CPU 2D",
        }
    }
}

/// Flash vector edge-smoothing / tessellation quality preset on Android (`vector_quality.txt`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MobileVectorQuality {
    High = 0,
    Medium = 1,
    Low = 2,
}

impl MobileVectorQuality {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Medium,
            2 => Self::Low,
            _ => Self::High,
        }
    }

    pub fn from_str_tag(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "medium" | "med" => Self::Medium,
            "low" => Self::Low,
            _ => Self::High,
        }
    }

    pub fn as_str_tag(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }
}

/// Offscreen SWF render height preset on Android (persisted in `render_preset.txt`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MobileRenderPreset {
    Native = 0,
    Balanced660p = 1,
    Fast540p = 2,
}

impl MobileRenderPreset {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Balanced660p,
            2 => Self::Fast540p,
            _ => Self::Native,
        }
    }

    pub fn from_str_tag(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "balanced" | "660p" => Self::Balanced660p,
            "fast" | "540p" => Self::Fast540p,
            _ => Self::Native,
        }
    }

    pub fn as_str_tag(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Balanced660p => "balanced",
            Self::Fast540p => "fast",
        }
    }

    pub fn max_render_height(self) -> Option<u32> {
        match self {
            Self::Native => None,
            Self::Balanced660p => Some(660),
            Self::Fast540p => Some(540),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MobileQolSettings {
    pub alert_disconnect: bool,
    pub alert_bot_stopped: bool,
    pub alert_whisper: bool,
    pub alert_whitelist_drop: bool,
    pub alert_staff_detected: bool,
}

impl Default for MobileQolSettings {
    fn default() -> Self {
        Self {
            alert_disconnect: true,
            alert_bot_stopped: true,
            alert_whisper: true,
            alert_whitelist_drop: false,
            alert_staff_detected: true,
        }
    }
}

impl MobileQolSettings {
    fn from_json_str(raw: &str) -> Self {
        let mut s = Self::default();
        let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
            return s;
        };
        if let Some(v) = val
            .get("alert_disconnect")
            .and_then(serde_json::Value::as_bool)
        {
            s.alert_disconnect = v;
        }
        if let Some(v) = val
            .get("alert_bot_stopped")
            .and_then(serde_json::Value::as_bool)
        {
            s.alert_bot_stopped = v;
        }
        if let Some(v) = val
            .get("alert_whisper")
            .and_then(serde_json::Value::as_bool)
        {
            s.alert_whisper = v;
        }
        if let Some(v) = val
            .get("alert_whitelist_drop")
            .and_then(serde_json::Value::as_bool)
        {
            s.alert_whitelist_drop = v;
        }
        if let Some(v) = val
            .get("alert_staff_detected")
            .and_then(serde_json::Value::as_bool)
        {
            s.alert_staff_detected = v;
        }
        s
    }

    fn to_json_pretty(&self) -> String {
        serde_json::to_string_pretty(&serde_json::json!({
            "alert_disconnect": self.alert_disconnect,
            "alert_bot_stopped": self.alert_bot_stopped,
            "alert_whisper": self.alert_whisper,
            "alert_whitelist_drop": self.alert_whitelist_drop,
            "alert_staff_detected": self.alert_staff_detected,
        }))
        .unwrap_or_default()
    }
}

/// Shared bridge between the Android runtime and `egui_ui` for live performance settings,
/// presented FPS overlay, mobile QoL/alert toggles, and on-demand memory trimming.
pub struct MobilePerfState {
    data_dir: std::path::PathBuf,
    active_backend: std::sync::Mutex<String>,
    startup_graphics_api: MobileGraphicsApi,
    graphics_api: std::sync::atomic::AtomicU8,
    render_preset: std::sync::atomic::AtomicU8,
    vector_quality: std::sync::atomic::AtomicU8,
    frame_interpolation: std::sync::atomic::AtomicBool,
    interpolation_power_paused: std::sync::atomic::AtomicBool,
    show_fps: std::sync::atomic::AtomicBool,
    rendered_fps_x10: std::sync::atomic::AtomicU32,
    on_free_memory: Box<dyn Fn() + Send + Sync>,
    on_restart_app: Box<dyn Fn() + Send + Sync>,
    free_status: std::sync::Mutex<String>,
    qol: std::sync::Mutex<MobileQolSettings>,
}

impl MobilePerfState {
    pub fn load(
        data_dir: std::path::PathBuf,
        on_free_memory: Box<dyn Fn() + Send + Sync>,
        on_restart_app: Box<dyn Fn() + Send + Sync>,
    ) -> Arc<Self> {
        let graphics_api = std::fs::read_to_string(data_dir.join("graphics.txt"))
            .map(|s| MobileGraphicsApi::from_str_tag(&s))
            .unwrap_or(MobileGraphicsApi::Auto);
        let render_preset = std::fs::read_to_string(data_dir.join("render_preset.txt"))
            .map(|s| MobileRenderPreset::from_str_tag(&s))
            .unwrap_or(MobileRenderPreset::Balanced660p);
        let vector_quality = std::fs::read_to_string(data_dir.join("vector_quality.txt"))
            .map(|s| MobileVectorQuality::from_str_tag(&s))
            .unwrap_or(MobileVectorQuality::High);
        let frame_interpolation = std::fs::read_to_string(data_dir.join("interpolation.txt"))
            .map(|s| {
                !matches!(
                    s.trim().to_ascii_lowercase().as_str(),
                    "off" | "0" | "false"
                )
            })
            .unwrap_or(true);
        let show_fps = data_dir.join("show_fps.txt").exists();
        let qol = std::fs::read_to_string(data_dir.join("mobile_qol.json"))
            .map(|s| MobileQolSettings::from_json_str(&s))
            .unwrap_or_default();
        Arc::new(Self {
            data_dir,
            active_backend: std::sync::Mutex::new(String::new()),
            startup_graphics_api: graphics_api,
            graphics_api: std::sync::atomic::AtomicU8::new(graphics_api as u8),
            render_preset: std::sync::atomic::AtomicU8::new(render_preset as u8),
            vector_quality: std::sync::atomic::AtomicU8::new(vector_quality as u8),
            frame_interpolation: std::sync::atomic::AtomicBool::new(frame_interpolation),
            interpolation_power_paused: std::sync::atomic::AtomicBool::new(false),
            show_fps: std::sync::atomic::AtomicBool::new(show_fps),
            rendered_fps_x10: std::sync::atomic::AtomicU32::new(0),
            on_free_memory,
            on_restart_app,
            free_status: std::sync::Mutex::new(String::new()),
            qol: std::sync::Mutex::new(qol),
        })
    }

    pub fn qol_settings(&self) -> MobileQolSettings {
        self.qol.lock().map(|g| *g).unwrap_or_default()
    }

    pub fn update_qol_settings(&self, f: impl FnOnce(&mut MobileQolSettings)) {
        let snapshot = if let Ok(mut guard) = self.qol.lock() {
            f(&mut guard);
            *guard
        } else {
            return;
        };
        let json = snapshot.to_json_pretty();
        if !json.is_empty() {
            let _ = std::fs::write(self.data_dir.join("mobile_qol.json"), json);
        }
    }

    pub fn graphics_api(&self) -> MobileGraphicsApi {
        MobileGraphicsApi::from_u8(self.graphics_api.load(std::sync::atomic::Ordering::Relaxed))
    }

    pub fn set_graphics_api(&self, api: MobileGraphicsApi) {
        self.graphics_api
            .store(api as u8, std::sync::atomic::Ordering::Relaxed);
        let path = self.data_dir.join("graphics.txt");
        if api == MobileGraphicsApi::Auto {
            let _ = std::fs::remove_file(path);
        } else {
            let _ = std::fs::write(path, format!("{}\n", api.as_str_tag()));
        }
    }

    /// Returns `true` when the saved Graphics API differs from the currently active backend and
    /// requires an app restart to take effect.
    pub fn graphics_api_needs_restart(&self) -> bool {
        let saved = self.graphics_api();
        let active = self.active_backend();
        if active.is_empty() {
            return saved != self.startup_graphics_api;
        }
        match saved {
            MobileGraphicsApi::Vulkan => active != "vulkan",
            MobileGraphicsApi::Gl => active != "gl",
            MobileGraphicsApi::SoftwareCpu => !active.starts_with("cpu"),
            MobileGraphicsApi::Auto => saved != self.startup_graphics_api,
        }
    }

    pub fn render_preset(&self) -> MobileRenderPreset {
        MobileRenderPreset::from_u8(
            self.render_preset
                .load(std::sync::atomic::Ordering::Relaxed),
        )
    }

    pub fn set_render_preset(&self, preset: MobileRenderPreset) {
        self.render_preset
            .store(preset as u8, std::sync::atomic::Ordering::Relaxed);
        let _ = std::fs::write(
            self.data_dir.join("render_preset.txt"),
            format!("{}\n", preset.as_str_tag()),
        );
    }

    pub fn vector_quality(&self) -> MobileVectorQuality {
        MobileVectorQuality::from_u8(
            self.vector_quality
                .load(std::sync::atomic::Ordering::Relaxed),
        )
    }

    pub fn set_vector_quality(&self, quality: MobileVectorQuality) {
        self.vector_quality
            .store(quality as u8, std::sync::atomic::Ordering::Relaxed);
        let _ = std::fs::write(
            self.data_dir.join("vector_quality.txt"),
            format!("{}\n", quality.as_str_tag()),
        );
    }

    pub fn frame_interpolation(&self) -> bool {
        self.frame_interpolation
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn set_frame_interpolation(&self, on: bool) {
        self.frame_interpolation
            .store(on, std::sync::atomic::Ordering::Relaxed);
        let _ = std::fs::write(
            self.data_dir.join("interpolation.txt"),
            if on { "on\n" } else { "off\n" },
        );
    }

    pub fn interpolation_power_paused(&self) -> bool {
        self.interpolation_power_paused
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn set_interpolation_power_paused(&self, paused: bool) {
        self.interpolation_power_paused
            .store(paused, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn show_fps(&self) -> bool {
        self.show_fps.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn set_show_fps(&self, on: bool) {
        self.show_fps
            .store(on, std::sync::atomic::Ordering::Relaxed);
        let path = self.data_dir.join("show_fps.txt");
        if on {
            let _ = std::fs::write(path, "on\n");
        } else {
            let _ = std::fs::remove_file(path);
        }
    }

    pub fn set_active_backend(&self, backend: &str) {
        if let Ok(mut guard) = self.active_backend.lock() {
            guard.clear();
            guard.push_str(backend);
        }
    }

    pub fn active_backend(&self) -> String {
        self.active_backend
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn set_rendered_fps(&self, fps: f32) {
        let clamped = (fps.max(0.0) * 10.0).round() as u32;
        self.rendered_fps_x10
            .store(clamped, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn rendered_fps(&self) -> f32 {
        self.rendered_fps_x10
            .load(std::sync::atomic::Ordering::Relaxed) as f32
            / 10.0
    }

    pub fn trigger_free_memory(&self) {
        (self.on_free_memory)();
    }

    pub fn trigger_restart_app(&self) {
        (self.on_restart_app)();
    }

    pub fn set_free_status(&self, msg: String) {
        if let Ok(mut guard) = self.free_status.lock() {
            *guard = msg;
        }
    }

    pub fn free_status(&self) -> String {
        self.free_status
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }
}

/// FPS cap mode for uncapped Desktop Frame Interpolation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesktopFpsLimit {
    Off,
    Screen,
    Fixed(u32),
}

/// Live snapshot of Desktop Frame Interpolation settings (SSOT in `app`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesktopInterpolationSnapshot {
    pub enabled: bool,
    pub uncapped: bool,
    pub fps_limit: DesktopFpsLimit,
    pub show_fps: bool,
}

/// Callback bridge connecting the Desktop `Game Options` window to the host runtime's
/// Frame Interpolation & pacing state without duplicating configuration.
pub struct DesktopInterpolationBridge {
    read: Box<dyn Fn() -> DesktopInterpolationSnapshot + Send + Sync>,
    set_enabled: Box<dyn Fn(bool) + Send + Sync>,
    set_uncapped: Box<dyn Fn(bool) + Send + Sync>,
    set_fps_limit: Box<dyn Fn(DesktopFpsLimit) + Send + Sync>,
    set_show_fps: Box<dyn Fn(bool) + Send + Sync>,
}

impl DesktopInterpolationBridge {
    pub fn new(
        read: Box<dyn Fn() -> DesktopInterpolationSnapshot + Send + Sync>,
        set_enabled: Box<dyn Fn(bool) + Send + Sync>,
        set_uncapped: Box<dyn Fn(bool) + Send + Sync>,
        set_fps_limit: Box<dyn Fn(DesktopFpsLimit) + Send + Sync>,
        set_show_fps: Box<dyn Fn(bool) + Send + Sync>,
    ) -> Self {
        Self {
            read,
            set_enabled,
            set_uncapped,
            set_fps_limit,
            set_show_fps,
        }
    }

    pub fn read(&self) -> DesktopInterpolationSnapshot {
        (self.read)()
    }

    pub fn set_enabled(&self, on: bool) {
        (self.set_enabled)(on);
    }

    pub fn set_uncapped(&self, uncapped: bool) {
        (self.set_uncapped)(uncapped);
    }

    pub fn set_fps_limit(&self, limit: DesktopFpsLimit) {
        (self.set_fps_limit)(limit);
    }

    pub fn set_show_fps(&self, show: bool) {
        (self.set_show_fps)(show);
    }
}

pub const TAB_BAR_HEIGHT: f32 = 26.0;
pub const TAB_RAIL_WIDTH: f32 = MOBILE_RAIL_WIDTH;
pub const NAV_BAR_HEIGHT: f32 = 38.0;
const APP_ICON_RGBA: &[u8] = include_bytes!("../assets/grimlite-icon-64.rgba");

/// Layout orientation for the multi-account tab switcher (`TopBar` on desktop, `LeftRail` on mobile/Android).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabLayout {
    TopBar,
    LeftRail,
}

/// Dispatches to [`show_tab_bar`] (desktop) or [`show_tab_rail_left`] (mobile/Android).
pub fn show_tabs(
    egui_ui: &mut Ui,
    layout: TabLayout,
    tabs: &[TabDescriptor],
    active_id: u64,
) -> TabBarAction {
    match layout {
        TabLayout::TopBar => show_tab_bar(egui_ui, tabs, active_id),
        TabLayout::LeftRail => show_tab_rail_left(egui_ui, tabs, active_id),
    }
}

/// Renders a thumb-friendly vertical multi-account tab rail on the left edge (mobile/Android layout).
pub fn show_tab_rail_left(
    egui_ui: &mut Ui,
    tabs: &[TabDescriptor],
    active_id: u64,
) -> TabBarAction {
    let mut action = TabBarAction::None;
    let can_close = tabs.len() > 1;

    Panel::left("grimlite_tab_rail")
        .exact_size(TAB_RAIL_WIDTH)
        .frame(
            egui::Frame::new()
                .fill(theme::Palette::BG_INPUT)
                .inner_margin(egui::Margin::symmetric(5, 6))
                .stroke(egui::Stroke::new(1.0, theme::Palette::BORDER_SUBTLE)),
        )
        .show(egui_ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;

                // "+ New" account button at top of rail
                if ui
                    .add_sized(
                        [46.0, 30.0],
                        egui::Button::new(RichText::new("+").strong().size(16.0))
                            .fill(theme::Palette::ACCENT_PRIMARY)
                            .corner_radius(egui::CornerRadius::same(6)),
                    )
                    .on_hover_text("Open new account tab")
                    .clicked()
                {
                    action = TabBarAction::NewTab;
                }

                ui.separator();

                ScrollArea::vertical()
                    .id_salt("grimlite_tab_rail_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.spacing_mut().item_spacing.y = 6.0;
                            for (idx, tab) in tabs.iter().enumerate() {
                                let is_active = tab.id == active_id;
                                let fill = if is_active {
                                    theme::Palette::ACCENT_SELECT
                                } else {
                                    theme::Palette::BG_SURFACE
                                };
                                let stroke = if is_active {
                                    egui::Stroke::new(1.5, theme::Palette::BORDER_FOCUS)
                                } else {
                                    egui::Stroke::new(1.0, theme::Palette::BORDER_SUBTLE)
                                };

                                let frame_resp = egui::Frame::new()
                                    .fill(fill)
                                    .stroke(stroke)
                                    .corner_radius(egui::CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(3, 4))
                                    .show(ui, |ui| {
                                        ui.set_min_size(egui::vec2(40.0, 36.0));
                                        ui.vertical_centered(|ui| {
                                            ui.spacing_mut().item_spacing.y = 2.0;

                                            // Top row: status dot + optional close button on active tab
                                            ui.horizontal(|ui| {
                                                let dot_color = if tab.bot_running {
                                                    theme::Palette::WARNING
                                                } else if tab.logged_in {
                                                    theme::Palette::SUCCESS
                                                } else {
                                                    theme::Palette::TEXT_MUTED
                                                };
                                                let (rect, _) = ui.allocate_exact_size(
                                                    egui::vec2(7.0, 7.0),
                                                    egui::Sense::hover(),
                                                );
                                                ui.painter().circle_filled(
                                                    rect.center(),
                                                    3.2,
                                                    dot_color,
                                                );

                                                if can_close && is_active {
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            if ui
                                                                .add(
                                                                    egui::Label::new(
                                                                        RichText::new("×")
                                                                            .size(11.0)
                                                                            .strong()
                                                                            .color(Color32::WHITE),
                                                                    )
                                                                    .sense(egui::Sense::click()),
                                                                )
                                                                .clicked()
                                                            {
                                                                action =
                                                                    TabBarAction::Close(tab.id);
                                                            }
                                                        },
                                                    );
                                                }
                                            });

                                            // Short label (username prefix or #N)
                                            let short = if tab.logged_in && !tab.label.is_empty() {
                                                tab.label.chars().take(5).collect::<String>()
                                            } else {
                                                format!("#{}", idx + 1)
                                            };
                                            let lbl = ui
                                                .add(
                                                    egui::Label::new(
                                                        RichText::new(short)
                                                            .size(10.5)
                                                            .strong()
                                                            .color(if is_active {
                                                                Color32::WHITE
                                                            } else {
                                                                theme::Palette::TEXT_PRIMARY
                                                            }),
                                                    )
                                                    .sense(egui::Sense::click()),
                                                )
                                                .on_hover_text(&tab.label);
                                            if lbl.clicked() && !is_active {
                                                action = TabBarAction::Switch(tab.id);
                                            }
                                        });
                                    });

                                if frame_resp.response.interact(egui::Sense::click()).clicked()
                                    && !is_active
                                    && action == TabBarAction::None
                                {
                                    action = TabBarAction::Switch(tab.id);
                                }
                            }
                        });
                    });
            });
        });

    action
}

/// Lightweight metadata for rendering a single account tab in the desktop multi-tab bar.
#[derive(Clone, Debug)]
pub struct TabDescriptor {
    pub id: u64,
    pub label: String,
    pub logged_in: bool,
    pub bot_running: bool,
    pub low_resource: bool,
}

pub use crate::bot_managers::{GbotPrepareFn, PreparedGbotPayload};
pub use crate::tools::accounts::LaunchAccountSpec;

/// User interaction returned by [`show_tab_bar`] or [`GrimliteUi::show_mobile`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabBarAction {
    None,
    Switch(u64),
    NewTab,
    Close(u64),
    ToggleLowResource(u64),
    LaunchAccounts(Vec<LaunchAccountSpec>),
}

/// Renders the compact browser-style account tab bar above the main Grimlite navbar.
pub fn show_tab_bar(egui_ui: &mut Ui, tabs: &[TabDescriptor], active_id: u64) -> TabBarAction {
    let mut action = TabBarAction::None;
    let can_close = tabs.len() > 1;

    let visuals = egui_ui.style().visuals.clone();
    Panel::top("grimlite_tab_bar")
        .exact_size(TAB_BAR_HEIGHT)
        .frame(
            egui::Frame::new()
                .fill(visuals.extreme_bg_color)
                .inner_margin(egui::Margin::symmetric(6, 2))
                .stroke(egui::Stroke::new(
                    1.0,
                    visuals.widgets.noninteractive.bg_stroke.color,
                )),
        )
        .show(egui_ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;

                for tab in tabs {
                    let is_active = tab.id == active_id;
                    let fill = if is_active {
                        visuals.widgets.active.weak_bg_fill
                    } else {
                        Color32::TRANSPARENT
                    };
                    let stroke = if is_active {
                        egui::Stroke::new(1.0, visuals.widgets.hovered.bg_stroke.color)
                    } else {
                        egui::Stroke::NONE
                    };

                    let tab_resp = egui::Frame::new()
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(egui::CornerRadius::same(4))
                        .inner_margin(egui::Margin {
                            left: if is_active { 8 } else { 6 },
                            right: 6,
                            top: 1,
                            bottom: 1,
                        })
                        .show(ui, |ui| {
                            ui.horizontal_centered(|ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;

                                // Status indicator dot
                                let dot_color = if tab.bot_running {
                                    theme::Palette::WARNING
                                } else if tab.logged_in {
                                    theme::Palette::SUCCESS
                                } else {
                                    theme::Palette::TEXT_MUTED
                                };
                                theme::status_dot(ui, dot_color, tab.bot_running);

                                let text = if is_active {
                                    RichText::new(&tab.label)
                                        .size(11.5)
                                        .strong()
                                        .color(Color32::WHITE)
                                } else {
                                    RichText::new(&tab.label)
                                        .size(11.5)
                                        .color(theme::Palette::TEXT_MUTED)
                                };
                                let label_resp = ui
                                    .add(egui::Label::new(text).sense(egui::Sense::click()))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                if label_resp.clicked() && !is_active {
                                    action = TabBarAction::Switch(tab.id);
                                }
                                label_resp.context_menu(|ui| {
                                    show_tab_context_menu(ui, tab, can_close, &mut action);
                                });

                                if tab.low_resource {
                                    ui.label(
                                        RichText::new("LR")
                                            .size(9.5)
                                            .strong()
                                            .color(theme::Palette::ACCENT_BRAND),
                                    )
                                    .on_hover_text(
                                        "Low Resource Mode active (Flash rendering paused)",
                                    );
                                }

                                if can_close {
                                    let close = ui
                                        .add(
                                            egui::Label::new(
                                                RichText::new("×")
                                                    .size(12.0)
                                                    .color(theme::Palette::TEXT_MUTED),
                                            )
                                            .sense(egui::Sense::click()),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .on_hover_text("Close account tab");
                                    if close.clicked() {
                                        action = TabBarAction::Close(tab.id);
                                    }
                                }
                            });
                        })
                        .response;

                    if is_active {
                        theme::paint_row_accent_bar(
                            ui,
                            tab_resp.rect,
                            theme::Palette::ACCENT_BRAND,
                        );
                    }

                    tab_resp.context_menu(|ui| {
                        show_tab_context_menu(ui, tab, can_close, &mut action);
                    });
                }

                // "+ New" tab button
                if ui
                    .add_sized(
                        [22.0, 19.0],
                        egui::Button::new(RichText::new("+").strong().size(13.0)),
                    )
                    .on_hover_text("Open new account tab")
                    .clicked()
                {
                    action = TabBarAction::NewTab;
                }
            });
        });

    action
}

fn show_tab_context_menu(
    ui: &mut Ui,
    tab: &TabDescriptor,
    can_close: bool,
    action: &mut TabBarAction,
) {
    ui.set_min_width(156.0);
    ui.label(
        RichText::new(&tab.label)
            .small()
            .strong()
            .color(theme::Palette::TEXT_MUTED),
    );
    ui.separator();

    let mut low_res = tab.low_resource;
    if theme::checkbox(ui, &mut low_res, "Low Resource Mode").changed() {
        *action = TabBarAction::ToggleLowResource(tab.id);
        ui.close();
    }

    if can_close {
        ui.separator();
        if ui
            .add(
                egui::Button::new(RichText::new("Close Tab").color(theme::Palette::DANGER))
                    .fill(Color32::TRANSPARENT),
            )
            .clicked()
        {
            *action = TabBarAction::Close(tab.id);
            ui.close();
        }
    }
}

pub(crate) const PADS: &[&str] = &[
    "Center", "Spawn", "Left", "Right", "Top", "Bottom", "Up", "Down",
];

/// Shows a Grimlite tool window as an in-canvas `egui::Window` inside the main application window.
pub fn show_detached_window(
    ctx: &Context,
    id: &str,
    title: &str,
    default_size: [f32; 2],
    open: &mut bool,
    add_contents: impl FnMut(&mut Ui),
) {
    show_detached_window_sized(ctx, id, title, default_size, None, open, add_contents);
}

/// Same as [`show_detached_window`], with an optional minimum inner size `[min_w, min_h]`.
pub fn show_detached_window_sized(
    ctx: &Context,
    id: &str,
    title: &str,
    default_size: [f32; 2],
    min_size: Option<[f32; 2]>,
    open: &mut bool,
    add_contents: impl FnMut(&mut Ui),
) {
    show_detached_window_sized_ex(
        ctx,
        id,
        title,
        default_size,
        min_size,
        None,
        open,
        |_| {},
        add_contents,
    );
}

/// Expands `base_bounds` on the left, right, and bottom so detached windows can be dragged
/// partially past the main window borders while keeping enough of the header visible to grab.
fn detached_window_constrain_rect(
    base_bounds: egui::Rect,
    win_size: Option<egui::Vec2>,
) -> egui::Rect {
    const KEEP_VISIBLE_X: f32 = 80.0;
    const KEEP_VISIBLE_Y: f32 = 32.0;

    let Some(size) = win_size else {
        return base_bounds;
    };
    let keep_x = KEEP_VISIBLE_X.min(size.x).min(base_bounds.width());
    let keep_y = KEEP_VISIBLE_Y.min(size.y).min(base_bounds.height());
    let extra_x = (size.x - keep_x).max(0.0);
    let extra_bottom = (size.y - keep_y).max(0.0);
    egui::Rect::from_min_max(
        egui::pos2(base_bounds.min.x - extra_x, base_bounds.min.y),
        egui::pos2(
            base_bounds.max.x + extra_x,
            base_bounds.max.y + extra_bottom,
        ),
    )
}

/// Detached window with optional `min_size`, `max_width`, and custom header controls.
#[allow(clippy::too_many_arguments)]
pub fn show_detached_window_sized_ex(
    ctx: &Context,
    id: &str,
    title: &str,
    default_size: [f32; 2],
    min_size: Option<[f32; 2]>,
    max_width: Option<f32>,
    open: &mut bool,
    header_extra: impl FnOnce(&mut Ui),
    mut add_contents: impl FnMut(&mut Ui),
) {
    if !*open {
        return;
    }
    let docked = ctx
        .data(|d| d.get_temp::<DockHost>(egui::Id::new(DOCK_HOST_KEY)))
        .filter(|host| host.window_id == id);
    if let Some(host) = docked {
        // Hosted inline by the GrimForge dock: no floating chrome, fixed to the dock's content slot.
        // Uses Order::Middle and raises above the dock backdrop so ComboBox popups (Order::Foreground)
        // and modals still appear cleanly on top.
        let frame = egui::Frame::new()
            .fill(theme::Palette::BG_BASE)
            .inner_margin(egui::Margin::symmetric(6, 4));
        let inner_size =
            (host.rect.size() - frame.total_margin().sum()).max(egui::vec2(120.0, 80.0));
        let inner_rect = egui::Rect::from_min_size(
            host.rect.min
                + egui::vec2(
                    f32::from(frame.inner_margin.left),
                    f32::from(frame.inner_margin.top),
                ),
            inner_size,
        );
        let effective_min_w = if matches!(
            id,
            "grimlite_bot_manager" | "grimlite_smart_combat" | "grimlite_game_options"
        ) {
            // Responsive docked tools adapt to Compact (480px) width without horizontal overflow.
            None
        } else {
            min_size.map(|[mw, _]| mw)
        };
        let needs_h_scroll = effective_min_w.is_some_and(|mw| mw > inner_size.x + 12.0);
        let needs_v_scroll = inner_size.y < 360.0 && id != "grimlite_game_options";
        let virtual_h = inner_size.y.max(420.0);
        let resp = egui::Area::new(egui::Id::new(id).with("docked"))
            .order(egui::Order::Middle)
            .fixed_pos(host.rect.min)
            .constrain(false)
            .interactable(true)
            .show(ctx, |ui| {
                ui.set_clip_rect(host.rect.intersect(ui.clip_rect()));
                ui.scope_builder(egui::UiBuilder::new().max_rect(host.rect), |ui| {
                    frame.show(ui, |ui| {
                        ui.set_min_size(inner_size);
                        ui.set_max_size(inner_size);
                        ui.set_clip_rect(inner_rect.intersect(ui.clip_rect()));
                        if id == "grimlite_bot_manager" {
                            ui.horizontal(|ui| {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        header_extra(ui);
                                    },
                                );
                            });
                        }
                        let content_rect = egui::Rect::from_min_max(
                            egui::pos2(inner_rect.left(), ui.cursor().top()),
                            inner_rect.max,
                        );
                        let content_h = content_rect.height().max(60.0);
                        ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                            ui.set_clip_rect(content_rect.intersect(ui.clip_rect()));
                            if needs_h_scroll && needs_v_scroll {
                                let min_w = effective_min_w.unwrap_or(inner_size.x);
                                ScrollArea::both()
                                    .id_salt((id, "docked_both_scroll"))
                                    .max_width(inner_size.x)
                                    .max_height(content_h)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(min_w, virtual_h),
                                            egui::Layout::top_down(egui::Align::LEFT),
                                            |ui| {
                                                ui.set_min_size(egui::vec2(min_w, virtual_h));
                                                ui.set_max_size(egui::vec2(min_w, virtual_h));
                                                add_contents(ui);
                                            },
                                        );
                                    });
                            } else if needs_h_scroll {
                                let min_w = effective_min_w.unwrap_or(inner_size.x);
                                ScrollArea::horizontal()
                                    .id_salt((id, "docked_h_scroll"))
                                    .max_width(inner_size.x)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        ui.set_min_width(min_w);
                                        ui.set_max_width(min_w);
                                        add_contents(ui);
                                    });
                            } else if needs_v_scroll {
                                let content_w = inner_size.x;
                                ScrollArea::vertical()
                                    .id_salt((id, "docked_v_scroll"))
                                    .max_width(inner_size.x)
                                    .max_height(content_h)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(content_w, virtual_h),
                                            egui::Layout::top_down(egui::Align::LEFT),
                                            |ui| {
                                                ui.set_min_size(egui::vec2(content_w, virtual_h));
                                                ui.set_max_size(egui::vec2(content_w, virtual_h));
                                                add_contents(ui);
                                            },
                                        );
                                    });
                            } else {
                                add_contents(ui);
                            }
                        });
                    });
                });
            });
        ctx.move_to_top(resp.response.layer_id);
        return;
    }
    let mobile_bounds =
        ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(mobile::MOBILE_CONSTRAIN_RECT_KEY)));
    let (eff_default, eff_min) = if let Some(bounds) = mobile_bounds {
        let max_w = (bounds.width() - 16.0).max(200.0);
        let max_h = (bounds.height() - 36.0).max(160.0);
        let def = [default_size[0].min(max_w), default_size[1].min(max_h)];
        let mn = min_size.map(|m| [m[0].min(max_w), m[1].min(max_h)]);
        (def, mn)
    } else {
        (default_size, min_size)
    };

    let collapse_id = egui::Id::new(id).with("custom_collapsed");
    let expanded_size_id = egui::Id::new(id).with("custom_expanded_size");
    let restore_flag_id = egui::Id::new(id).with("custom_restore_size");

    let mut collapsed = ctx
        .data(|d| d.get_temp::<bool>(collapse_id))
        .unwrap_or(false);
    let prev_expanded = ctx.data(|d| d.get_temp::<egui::Vec2>(expanded_size_id));
    let mut restore_pending = ctx
        .data(|d| d.get_temp::<bool>(restore_flag_id))
        .unwrap_or(false);
    let was_collapsed = collapsed;

    let base_bounds = mobile_bounds.unwrap_or_else(|| ctx.content_rect());
    let win_id = egui::Id::new(id);
    let mut win = egui::Window::new(title)
        .id(win_id)
        .title_bar(false)
        .frame(theme::window_frame(ctx))
        .collapsible(false);
    if collapsed {
        let collapsed_w = prev_expanded
            .map(|s| s.x)
            .unwrap_or(eff_default[0])
            .max(180.0);
        let collapsed_w = max_width.map_or(collapsed_w, |mw| collapsed_w.min(mw));
        win = win.fixed_size([collapsed_w, 0.0]).resizable(false);
    } else {
        let mut init_size =
            prev_expanded.unwrap_or_else(|| egui::vec2(eff_default[0], eff_default[1]));
        if let Some(mw) = max_width {
            init_size.x = init_size.x.min(mw);
        }
        let eff_max_w = max_width
            .map_or(base_bounds.width(), |mw| mw.min(base_bounds.width()))
            .max(1.0);
        let eff_max_h = base_bounds.height().max(1.0);
        win = win
            .default_size(init_size)
            .resizable(true)
            .max_width(eff_max_w)
            .max_height(eff_max_h);
        if let Some(min) = eff_min {
            win = win.min_size(min);
        }
    }
    let has_dock_host = ctx
        .data(|d| d.get_temp::<DockHost>(egui::Id::new(DOCK_HOST_KEY)))
        .is_some();
    if has_dock_host {
        // Place floating child dialogs (e.g. Command Editor opened from docked Bot Manager)
        // on Order::Foreground so clicking inside Bot Manager (Order::Middle) can never bury them.
        win = win.order(egui::Order::Foreground);
    }
    let current_size = ctx.memory(|m| m.area_rect(win_id)).map(|r| r.size());
    win = win.constrain_to(detached_window_constrain_rect(base_bounds, current_size));
    let _win_resp = win.show(ctx, |ui| {
        let prev_item_spacing = ui.spacing().item_spacing;
        ui.spacing_mut().item_spacing.y = 0.0;
        if !collapsed
            && restore_pending
            && let Some(mut saved) = prev_expanded
        {
            if let Some(mw) = max_width {
                saved.x = saved.x.min(mw);
            }
            ui.set_min_size(saved);
            restore_pending = false;
        }
        theme::window_header_with_extra(
            ui,
            title,
            None,
            Some(&mut collapsed),
            Some(open),
            header_extra,
        );
        if collapsed {
            return;
        }
        egui::Frame::NONE
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = prev_item_spacing;
                if ui.is_sizing_pass() {
                    add_contents(ui);
                    return;
                }
                // Lock horizontal layout strictly to the window's current width so sub-pixel ScrollArea
                // rounding (on fractional mobile DPIs like 2.625x) or inner widget rows can NEVER feed
                // back into `Resize` and cause the window to slowly creep wider each frame. Manual edge /
                // corner drag-resizing still updates `ui.available_width()` directly via `Window`.
                let avail = ui.available_rect_before_wrap();
                let target_w = avail.width().max(1.0);
                let mut child =
                    ui.new_child(egui::UiBuilder::new().max_rect(avail).layout(*ui.layout()));
                child.set_clip_rect(ui.clip_rect().intersect(egui::Rect::from_min_max(
                    egui::pos2(avail.min.x - 2.0, ui.clip_rect().min.y),
                    egui::pos2(avail.max.x + 2.0, ui.clip_rect().max.y),
                )));
                add_contents(&mut child);
                let used_h = child.min_rect().height();
                ui.advance_cursor_after_rect(egui::Rect::from_min_size(
                    avail.min,
                    egui::vec2(target_w, used_h),
                ));
            });
        if !ui.is_sizing_pass() {
            let sz = ui.min_rect().size();
            if sz.x >= 100.0 && sz.y >= 40.0 {
                ctx.data_mut(|d| d.insert_temp(expanded_size_id, sz));
            }
        }
    });

    if has_dock_host {
        // Publish the active pass number so GrimForge's unpinned dock never auto-closes
        // while interacting with floating child dialogs on Order::Foreground.
        let pass_nr = ctx.cumulative_pass_nr();
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new(FLOATING_CHILD_PASS_KEY), pass_nr);
        });
    }

    if collapsed != was_collapsed {
        ctx.data_mut(|d| {
            d.insert_temp(collapse_id, collapsed);
            if !collapsed {
                d.insert_temp(restore_flag_id, true);
            }
        });
    } else if !restore_pending {
        ctx.data_mut(|d| d.insert_temp(restore_flag_id, false));
    }
}

/// `egui::Context` temp-data key under which the GrimForge dock publishes the tool window it hosts.
const DOCK_HOST_KEY: &str = "grimforge_dock_host";

/// `egui::Context` temp-data key storing the last `cumulative_pass_nr()` when a floating child
/// window (such as Command Editor) rendered while a GrimForge dock host is active.
pub const FLOATING_CHILD_PASS_KEY: &str = "grimlite_floating_child_pass";

/// A tool window that the GrimForge dock hosts inline instead of floating it over the stage.
#[derive(Clone)]
struct DockHost {
    window_id: &'static str,
    rect: egui::Rect,
}

impl Default for DockHost {
    fn default() -> Self {
        Self {
            window_id: "",
            rect: egui::Rect::NOTHING,
        }
    }
}

/// Localizable captions for the top command bar (GrimForge passes translated copy each frame).
#[derive(Clone, Debug)]
pub struct NavLabels {
    pub start_bot: String,
    pub botting: String,
    pub auto_attack: String,
    pub maid: String,
    pub maid_tip: String,
    pub bank: String,
    pub bank_tip: String,
    pub accounts: String,
    pub accounts_tip: String,
    pub refresh_tip: String,
    pub bot_start_tip: String,
    pub bot_stop_tip: String,
    pub bot_empty_tip: String,
    pub aa_tip: String,
}

impl Default for NavLabels {
    fn default() -> Self {
        Self {
            start_bot: "Start Bot".into(),
            botting: "Botting".into(),
            auto_attack: "Auto Attack".into(),
            maid: "Maid".into(),
            maid_tip: "Start / Stop Maid".into(),
            bank: "Bank".into(),
            bank_tip: "Open Bank".into(),
            accounts: "Accounts".into(),
            accounts_tip: "Open Account Manager (quick fill / direct login)".into(),
            refresh_tip: "Refresh cells & re-sync current cell/pad".into(),
            bot_start_tip: "Start loaded bot".into(),
            bot_stop_tip: "Stop running bot".into(),
            bot_empty_tip: "Load or add bot commands first".into(),
            aa_tip: "Toggle Auto Attack".into(),
        }
    }
}

/// Maps a tool key (see [`GrimliteUi::toggle_tool_window`]) to the id of its tool window.
fn tool_window_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "accounts" => "grimlite_account_manager",
        "bot_manager" => "grimlite_bot_manager",
        "fast_travel" => "grimlite_fast_travel",
        "floating_keys" => "grimlite_floating_keys",
        "game_options" => "grimlite_options",
        "hotkeys" => "grimlite_hotkeys",
        "loaders" => "grimlite_loaders",
        "logs" => "grimlite_logs",
        "maid" => "grimlite_maid",
        "packet_logger" => "grimlite_packet_logger",
        "packet_spammer" => "grimlite_packet_spammer",
        "packet_tamperer" => "grimlite_packet_tamperer",
        "plugins" => "grimlite_plugin_manager",
        "cosmetics" => "grimlite_cosmetics",
        "smart_combat" => "grimlite_smart_combat",
        _ => return None,
    })
}

/// Optional external navbar brand configuration (used by the GrimForge desktop shell).
pub struct ExternalBrand {
    pub tooltip: &'static str,
    pub emblem_image: Option<egui::ColorImage>,
    pub wordmark_image: Option<egui::ColorImage>,
    emblem_tex: Option<egui::TextureHandle>,
    wordmark_tex: Option<egui::TextureHandle>,
    wordmark_aspect: f32,
}

impl ExternalBrand {
    pub fn new(
        emblem: egui::ColorImage,
        wordmark: egui::ColorImage,
        tooltip: &'static str,
    ) -> Self {
        let [w, h] = wordmark.size;
        let wordmark_aspect = if h > 0 { w as f32 / h as f32 } else { 4.18 };
        Self {
            tooltip,
            emblem_image: Some(emblem),
            wordmark_image: Some(wordmark),
            emblem_tex: None,
            wordmark_tex: None,
            wordmark_aspect,
        }
    }

    fn textures(&mut self, ctx: &Context) -> (egui::TextureId, egui::TextureId, f32) {
        let emblem_id = self
            .emblem_tex
            .get_or_insert_with(|| {
                let img = self
                    .emblem_image
                    .take()
                    .unwrap_or_else(|| egui::ColorImage::filled([1, 1], Color32::TRANSPARENT));
                ctx.load_texture(
                    "grimlite_ext_brand_emblem",
                    img,
                    egui::TextureOptions::LINEAR,
                )
            })
            .id();
        let wordmark_id = self
            .wordmark_tex
            .get_or_insert_with(|| {
                let img = self
                    .wordmark_image
                    .take()
                    .unwrap_or_else(|| egui::ColorImage::filled([1, 1], Color32::TRANSPARENT));
                ctx.load_texture(
                    "grimlite_ext_brand_wordmark",
                    img,
                    egui::TextureOptions::LINEAR,
                )
            })
            .id();
        (emblem_id, wordmark_id, self.wordmark_aspect)
    }
}

pub struct GrimliteUi {
    bot: Arc<Bot>,
    bot_manager: BotManagerWindow,
    pub(crate) game_options: GameOptionsWindow,
    pub(crate) low_resource: LowResourceOverlay,
    tools: ToolsWindows,

    pub(crate) about: AboutWindow,
    show_bot_manager: bool,
    pub(crate) mobile_flyout: Option<mobile::MobileFlyout>,
    pub(crate) mobile_combo_open: bool,
    pub(crate) mobile_left_inset: f32,

    theme_applied: bool,
    external_brand: Option<ExternalBrand>,
    external_about_clicked: bool,
    nav_labels: NavLabels,
    dock_tool: Option<(String, egui::Rect)>,
    last_dock_tool: Option<String>,
    dock_request: Option<&'static str>,
    app_icon: Option<egui::TextureHandle>,
    mobile_perf: Option<Arc<MobilePerfState>>,
    updater: grimlite_bot::updater::AppUpdater,

    // Header Cell/Pad quick-jump state (Grimlite-Li style)
    jump_cell: String,
    jump_pad: String,
    last_map_name: String,
    last_cell_name: String,
    last_pad_name: String,
}

impl GrimliteUi {
    pub fn new(
        bot: Arc<Bot>,
        pick_gbot: Option<FileDialogFn>,
        save_gbot: Option<FileDialogFn>,
    ) -> Self {
        let bot_manager = BotManagerWindow::new(bot.clone(), pick_gbot, save_gbot);
        let game_options = GameOptionsWindow::new(bot.clone());
        let low_resource = LowResourceOverlay::new(bot.clone());
        let tools = ToolsWindows::new(bot.clone());
        let updater =
            grimlite_bot::updater::AppUpdater::new(grimlite_bot::updater::AppFlavor::Desktop);
        updater.check_now(false);
        Self {
            bot,
            bot_manager,
            game_options,
            low_resource,
            tools,
            about: AboutWindow::default(),
            show_bot_manager: false,
            mobile_flyout: None,
            mobile_combo_open: false,
            mobile_left_inset: 0.0,
            theme_applied: false,
            external_brand: None,
            external_about_clicked: false,
            nav_labels: NavLabels::default(),
            dock_tool: None,
            last_dock_tool: None,
            dock_request: None,
            app_icon: None,
            mobile_perf: None,
            updater,
            jump_cell: "Enter".to_string(),
            jump_pad: "Spawn".to_string(),
            last_map_name: String::new(),
            last_cell_name: String::new(),
            last_pad_name: String::new(),
        }
    }

    pub fn with_maid_dialogs(
        mut self,
        pick_json: Option<FileDialogFn>,
        save_json: Option<FileDialogFn>,
    ) -> Self {
        self.tools.set_maid_dialogs(pick_json, save_json);
        self
    }

    pub fn with_image_dialog(mut self, pick_image: Option<FileDialogFn>) -> Self {
        self.game_options.set_image_dialog(pick_image);
        self
    }

    pub fn with_plugin_dialog(mut self, pick_plugin: Option<FileDialogFn>) -> Self {
        self.tools.set_plugin_dialog(pick_plugin);
        self
    }

    pub fn with_bots_folder_dialog(mut self, pick_folder: Option<FileDialogFn>) -> Self {
        self.bot_manager.set_bots_folder_dialog(pick_folder);
        self
    }

    pub fn set_gbot_preparer(&mut self, preparer: Option<GbotPrepareFn>) {
        self.bot_manager.set_gbot_preparer(preparer);
    }

    pub fn with_mobile_perf(mut self, mobile_perf: Arc<MobilePerfState>) -> Self {
        self.game_options.set_mobile_perf(mobile_perf.clone());
        self.mobile_perf = Some(mobile_perf);
        self
    }

    pub fn with_desktop_interp(mut self, bridge: Arc<DesktopInterpolationBridge>) -> Self {
        self.game_options.set_desktop_interp(bridge);
        self
    }

    pub fn with_options_changed_hook(mut self, hook: Arc<dyn Fn() + Send + Sync>) -> Self {
        self.game_options.set_options_changed_hook(Some(hook));
        self
    }

    pub fn with_render_only_game_options(mut self, render_only: bool) -> Self {
        self.game_options.set_render_only_mode(render_only);
        self
    }

    /// Marks the global egui theme as managed externally (used by the GrimForge AQW shell).
    pub fn with_external_theme(mut self) -> Self {
        self.theme_applied = true;
        self
    }

    /// Replaces the top navbar brand badge with an external emblem + wordmark and routes clicks
    /// to [`Self::take_about_clicked`] instead of opening Grimlite Ri's built-in About/Updater UI.
    pub fn with_external_brand(mut self, brand: ExternalBrand) -> Self {
        self.external_brand = Some(brand);
        self
    }

    /// Returns `true` once if the user clicked the external navbar brand logo this frame.
    pub fn take_about_clicked(&mut self) -> bool {
        std::mem::take(&mut self.external_about_clicked)
    }

    /// Thin integration seam allowing an outer shell to toggle Grimlite's existing tool windows.
    pub fn toggle_tool_window(&mut self, target: &str) {
        match target {
            "accounts" => self.tools.accounts.open = !self.tools.accounts.open,
            "bot_manager" => self.show_bot_manager = !self.show_bot_manager,
            "fast_travel" => self.tools.travels.open = !self.tools.travels.open,
            "floating_keys" => self.tools.floating_keys.open = !self.tools.floating_keys.open,
            "game_options" => self.game_options.open = !self.game_options.open,
            "hotkeys" => self.tools.hotkeys.open = !self.tools.hotkeys.open,
            "loaders" => self.tools.loaders.open = !self.tools.loaders.open,
            "logs" => self.tools.logs.toggle(),
            "maid" => self.tools.maid.open = !self.tools.maid.open,
            "packet_logger" => self.tools.packets.show_logger = !self.tools.packets.show_logger,
            "packet_spammer" => self.tools.packets.show_spammer = !self.tools.packets.show_spammer,
            "packet_tamperer" => {
                self.tools.packets.show_tamperer = !self.tools.packets.show_tamperer;
            }
            "plugins" => self.tools.plugins.toggle_open(),
            "cosmetics" => self.tools.cosmetics.open = !self.tools.cosmetics.open,
            "smart_combat" => self.tools.smart_combat.open = !self.tools.smart_combat.open,
            _ => {}
        }
    }

    /// Whether the tool window behind `target` (see [`Self::toggle_tool_window`]) is open.
    pub fn is_tool_open(&self, target: &str) -> bool {
        match target {
            "accounts" => self.tools.accounts.open,
            "bot_manager" => self.show_bot_manager,
            "fast_travel" => self.tools.travels.open,
            "floating_keys" => self.tools.floating_keys.open,
            "game_options" => self.game_options.open,
            "hotkeys" => self.tools.hotkeys.open,
            "loaders" => self.tools.loaders.open,
            "logs" => self.tools.logs.open,
            "maid" => self.tools.maid.open,
            "packet_logger" => self.tools.packets.show_logger,
            "packet_spammer" => self.tools.packets.show_spammer,
            "packet_tamperer" => self.tools.packets.show_tamperer,
            "plugins" => self.tools.plugins.open,
            "cosmetics" => self.tools.cosmetics.open,
            "smart_combat" => self.tools.smart_combat.open,
            _ => false,
        }
    }

    fn set_tool_open(&mut self, target: &str, open: bool) {
        if self.is_tool_open(target) != open {
            self.toggle_tool_window(target);
        }
    }

    /// Hosts `tool` (a tool key) inline inside `rect` (the GrimForge dock's content slot), or stops
    /// hosting when `None`. A hosted tool is opened on demand and closed again when it is replaced.
    pub fn set_docked_tool(&mut self, tool: Option<(&str, egui::Rect)>) {
        self.dock_tool = tool.map(|(key, rect)| (key.to_string(), rect));
    }

    /// Returns a tool the user asked for from the command bar (such as `accounts`) once.
    pub fn take_dock_request(&mut self) -> Option<&'static str> {
        self.dock_request.take()
    }

    /// Replaces the top command bar captions (used to localize the bar).
    pub fn set_nav_labels(&mut self, labels: NavLabels) {
        self.nav_labels = labels;
    }

    fn sync_docked_tool(&mut self, ctx: &Context) {
        let wanted = self.dock_tool.as_ref().map(|(key, _)| key.clone());
        if wanted != self.last_dock_tool {
            if let Some(prev) = self.last_dock_tool.take() {
                self.set_tool_open(&prev, false);
            }
            self.last_dock_tool = wanted.clone();
        }
        let host_id = egui::Id::new(DOCK_HOST_KEY);
        let rect = self.dock_tool.as_ref().map(|(_, rect)| *rect);
        match (&wanted, rect) {
            (Some(key), Some(rect)) => {
                self.set_tool_open(key, true);
                if let Some(window_id) = tool_window_id(key) {
                    ctx.data_mut(|d| d.insert_temp(host_id, DockHost { window_id, rect }));
                }
            }
            _ => {
                ctx.data_mut(|d| d.remove_temp::<DockHost>(host_id));
            }
        }
    }

    /// Whether Low Resource Mode (Flash rendering suspended) is enabled for this tab.
    pub fn is_low_resource_mode(&self) -> bool {
        self.game_options.is_low_resource_mode()
    }

    /// Applies an asynchronously picked Lag Killer wallpaper image (used by Android SAF picker).
    pub fn apply_picked_lag_killer_image(&mut self, path: &std::path::Path) {
        match grimlite_bot::options::prepare_lag_killer_wallpaper(path) {
            Ok(cached) => {
                self.bot.options.update(|opts| {
                    opts.lag_killer_image = Some(cached.to_string_lossy().to_string());
                    opts.lag_killer_image_rev = opts.lag_killer_image_rev.wrapping_add(1);
                });
            }
            Err(e) => {
                self.bot.logs.push_debug(format!("[LagKiller] {e}"));
            }
        }
    }

    /// Loads an asynchronously picked `.gbot` / `.json` bot file (used by Android SAF picker).
    pub fn apply_picked_gbot(&mut self, path: &std::path::Path) {
        self.bot_manager.load_gbot_from_path(path);
    }

    /// Loads an asynchronously picked Maid `.json` config (used by Android SAF picker).
    pub fn apply_picked_maid_json(&mut self, path: &std::path::Path) {
        self.tools.maid.load_json_from_path(path);
    }

    /// Installs and loads an asynchronously picked `.lua` plugin (used by Android SAF picker).
    pub fn apply_picked_plugin(&mut self, path: &std::path::Path) {
        self.tools.plugins.install_plugin_from_path(path);
    }

    /// Auto-detects and imports a file opened/shared into Grimlite Ri (`.gbot`, Maid `.json`,
    /// Bot `.json`, or `.lua` plugin) and opens the matching tool window.
    pub fn apply_imported_file(&mut self, path: &std::path::Path) {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        if ext == "lua" {
            self.apply_picked_plugin(path);
            self.tools.plugins.open = true;
            return;
        }

        if ext == "gbot" {
            self.bot_manager.load_gbot_from_path(path);
            self.show_bot_manager = true;
            return;
        }

        let is_maid_json = std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
            .and_then(|val| val.as_object().cloned())
            .is_some_and(|obj| {
                const MAID_KEYS: [&str; 8] = [
                    "SkillList",
                    "SafeSkillList",
                    "LockedZoneHandlerMaps",
                    "UltraBossExtra",
                    "WhitelistMapMaps",
                    "BuffStopAttackList",
                    "AttackPriorityMonster",
                    "StopFailedGoto",
                ];
                const BOT_KEYS: [&str; 4] = ["Commands", "$type", "Quests", "Drops"];
                let maid_hit = MAID_KEYS.iter().any(|k| obj.contains_key(*k));
                let bot_hit = BOT_KEYS.iter().any(|k| obj.contains_key(*k));
                maid_hit && !bot_hit
            });

        if is_maid_json {
            self.tools.maid.load_json_from_path(path);
            self.tools.maid.open = true;
        } else {
            self.bot_manager.load_gbot_from_path(path);
            self.show_bot_manager = true;
        }
    }

    /// Mirrors and selects an asynchronously picked bots folder (used by Android SAF tree picker).
    pub fn apply_picked_bots_folder(&mut self, path: &std::path::Path) {
        self.bot_manager.apply_picked_bots_folder(path);
    }

    /// Updates Bot Manager status after an asynchronous Android SAF `.gbot` save completes.
    pub fn notify_saved_gbot(&mut self, name: &str) {
        self.bot_manager.notify_gbot_saved(name);
    }

    /// Updates Maid status after an asynchronous Android SAF `.json` save completes.
    pub fn notify_saved_maid_json(&mut self, name: &str) {
        self.tools.maid.notify_json_saved(name);
    }

    /// Returns any multi-launch account specs triggered from `Account Manager` during the last frame.
    pub fn take_pending_launches(&mut self) -> Vec<LaunchAccountSpec> {
        self.tools.accounts.take_pending_launches()
    }

    /// Returns any virtual key actions queued by floating on-screen key buttons during the last frame.
    pub fn take_pending_key_actions(&mut self) -> Vec<grimlite_bot::keys::VirtualKeyAction> {
        self.tools.floating_keys.take_pending_key_actions()
    }

    /// Whether the Android floating on-screen keys overlay is currently visible.
    pub fn floating_keys_visible(&self) -> bool {
        self.tools.floating_keys.visible
    }

    /// Toggles the Android floating on-screen keys overlay visibility.
    pub fn toggle_floating_keys_visible(&mut self) {
        self.tools.floating_keys.toggle_visible();
    }

    /// Whether a mobile left-rail flyout (`Accounts`, `Quick Controls`, `Tools`, or `Packets`) is currently open.
    pub fn has_active_flyout(&self) -> bool {
        self.mobile_flyout.is_some()
    }

    /// Updates the left display-cutout safe inset (in logical points) for mobile chrome.
    pub fn set_mobile_left_inset(&mut self, left_dp: f32) {
        self.mobile_left_inset = left_dp.max(0.0);
    }

    /// Effective mobile left rail width including any hardware display-cutout safe inset.
    pub fn effective_mobile_rail_width(&self) -> f32 {
        mobile::MOBILE_RAIL_WIDTH + self.mobile_left_inset
    }

    /// Whether any Grimlite overlay window or flyout is currently open on the canvas.
    pub fn has_open_window(&self) -> bool {
        let updater_open = self.external_brand.is_none() && self.updater.has_modal_open();
        self.about.open
            || self.show_bot_manager
            || self.game_options.open
            || self.game_options.has_modal_open()
            || self.mobile_flyout.is_some()
            || self.tools.has_open_window()
            || updater_open
    }

    pub(crate) fn ensure_app_icon(&mut self, ctx: &Context) -> egui::TextureHandle {
        self.app_icon
            .get_or_insert_with(|| {
                let image = egui::ColorImage::from_rgba_unmultiplied([64, 64], APP_ICON_RGBA);
                ctx.load_texture("grimlite_app_icon", image, egui::TextureOptions::LINEAR)
            })
            .clone()
    }

    pub fn show(&mut self, ctx: &Context, egui_ui: &mut Ui) {
        self.show_with(ctx, egui_ui, |_| {});
    }

    /// Same as [`Self::show`], with `extra` rendered in the command bar after the brand
    /// (the GrimForge shell puts its flagship quick actions there).
    pub fn show_with(&mut self, ctx: &Context, egui_ui: &mut Ui, extra: impl FnOnce(&mut Ui)) {
        self.show_nav_bar(ctx, egui_ui, extra);
        self.show_tool_windows(ctx);
    }

    /// Renders only the top command bar. Hosts that dock native tool windows inside an external
    /// panel call [`Self::show_nav_bar`], update [`Self::set_docked_tool`] with the current
    /// frame's slot rect, and then call [`Self::show_tool_windows`] so there is zero 1-frame lag.
    pub fn show_nav_bar(&mut self, ctx: &Context, egui_ui: &mut Ui, extra: impl FnOnce(&mut Ui)) {
        if !self.theme_applied {
            theme::apply(ctx);
            self.theme_applied = true;
        }
        let mut extra = Some(extra);
        let snap = self.bot.player_snapshot();
        if snap.logged_in && self.tools.accounts.open {
            self.tools.accounts.open = false;
        }
        if snap.logged_in {
            self.sync_nav_map_cell_pad(&snap);
        }

        // Switch to wrapped / stacked layout when the window is too narrow for a single row.
        let single_row_min_width = if self.external_brand.is_some() {
            if snap.logged_in { 760.0 } else { 320.0 }
        } else if snap.logged_in {
            860.0
        } else {
            480.0
        };

        let nav_frame = if self.external_brand.is_some() {
            egui::Frame::new()
                .fill(Color32::from_rgb(28, 28, 28))
                .inner_margin(egui::Margin::symmetric(8, 4))
                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(200, 150, 46)))
        } else {
            egui::Frame::side_top_panel(ctx.global_style().as_ref())
        };

        Panel::top("grimlite_nav_bar")
            .exact_size(NAV_BAR_HEIGHT)
            .frame(nav_frame)
            .show(egui_ui, |ui| {
                let full_w = ui.available_width();
                let is_wide = full_w >= single_row_min_width;
                if is_wide {
                    ui.horizontal_centered(|ui| {
                        self.show_nav_menu_items(ui, snap.logged_in);
                        if snap.logged_in
                            && full_w >= 920.0
                            && let Some(extra) = extra.take()
                        {
                            ui.separator();
                            extra(ui);
                        }
                        if snap.logged_in {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    const QA_H: f32 = 20.0;
                                    ui.spacing_mut().interact_size.y = QA_H;

                                    self.show_nav_bank_button(ui, QA_H);
                                    ui.separator();
                                    self.show_nav_cell_pad_controls(ui, &snap, QA_H);
                                    ui.separator();
                                    if self.external_brand.is_some() {
                                        let mut maid_on = self.bot.maid.is_running();
                                        if crate::theme::checkbox(
                                            ui,
                                            &mut maid_on,
                                            &self.nav_labels.maid,
                                        )
                                        .on_hover_text(&self.nav_labels.maid_tip)
                                        .changed()
                                        {
                                            self.bot.maid.toggle(self.bot.clone());
                                        }
                                        ui.separator();
                                    }
                                    self.show_nav_bot_toggles(ui, QA_H);
                                },
                            );
                        }
                    });
                } else {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.horizontal_wrapped(|ui| {
                            self.show_nav_menu_items(ui, snap.logged_in);
                            if snap.logged_in
                                && let Some(extra) = extra.take()
                            {
                                ui.separator();
                                extra(ui);
                            }
                        });
                        if snap.logged_in {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                const QA_H: f32 = 22.0;
                                ui.spacing_mut().interact_size.y = QA_H;

                                self.show_nav_bot_toggles(ui, QA_H);
                                ui.separator();
                                self.show_nav_cell_pad_controls(ui, &snap, QA_H);
                                ui.separator();
                                self.show_nav_bank_button(ui, QA_H);
                            });
                        }
                    });
                }
            });
    }

    /// Synchronizes any docked tool slot and renders all Grimlite tool windows & modals.
    pub fn show_tool_windows(&mut self, ctx: &Context) {
        self.sync_docked_tool(ctx);
        let hotkey_effects = self.tools.show(ctx);
        if hotkey_effects.toggle_bot_manager {
            self.show_bot_manager = !self.show_bot_manager;
        }

        self.low_resource.show(ctx);

        if self.about.open && self.external_brand.is_none() {
            let icon_tex = self.ensure_app_icon(ctx);
            self.about.show(ctx, &icon_tex, &self.updater);
        }
        if self.show_bot_manager {
            let mut open = self.show_bot_manager;
            self.bot_manager.show(ctx, &mut open);
            self.show_bot_manager = open;
        }
        self.game_options.show(ctx);
        self.show_staff_alert_window(ctx);
        if self.external_brand.is_none() {
            updater::show_update_dialog(ctx, &self.updater);
        }
        text_menu::show(ctx);
    }

    pub(crate) fn show_staff_alert_window(&mut self, ctx: &Context) {
        let Some(alert) = self.bot.anti_mod.active_alert() else {
            return;
        };
        let mut open = true;
        egui::Window::new("⚠ Game Staff Detected!")
            .id(egui::Id::new("grimlite_staff_alert_modal"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .title_bar(false)
            .frame(theme::window_frame(ctx))
            .collapsible(false)
            .resizable(false)
            .fixed_size([360.0, 0.0])
            .show(ctx, |ui| {
                let prev_spacing = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing.y = 0.0;
                theme::window_header(
                    ui,
                    "Game Staff Detected!",
                    Some(theme::Palette::WARNING),
                    None,
                    Some(&mut open),
                );
                egui::Frame::NONE
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = prev_spacing;
                        ui.label(
                            RichText::new("Game Staff / Moderator encountered while botting!")
                                .strong()
                                .size(13.5)
                                .color(Color32::from_rgb(245, 110, 110)),
                        );
                        ui.add_space(8.0);
                        egui::Frame::new()
                            .fill(theme::Palette::BG_INPUT)
                            .stroke(egui::Stroke::new(1.0, theme::Palette::BORDER_SUBTLE))
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Staff:").color(theme::Palette::TEXT_MUTED));
                                    ui.label(RichText::new(&alert.username).strong().color(Color32::WHITE));
                                });
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Access Level:").color(theme::Palette::TEXT_MUTED),
                                    );
                                    ui.label(
                                        RichText::new(format!("{} ({})", alert.access_level, alert.color))
                                            .strong()
                                            .color(theme::Palette::WARNING),
                                    );
                                });
                                if !alert.map.is_empty() {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Map:").color(theme::Palette::TEXT_MUTED));
                                        ui.label(RichText::new(&alert.map).color(Color32::WHITE));
                                    });
                                }
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Time:").color(theme::Palette::TEXT_MUTED));
                                    ui.label(RichText::new(&alert.timestamp).color(Color32::WHITE));
                                });
                            });
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(
                                "Automatic safety actions executed:\n• Bot, Auto Attack & Maid stopped\n• Auto-relogin disabled\n• Account logged out",
                            )
                            .size(12.0)
                            .color(theme::Palette::TEXT_MUTED),
                        );
                        ui.add_space(10.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::primary_button(ui, "OK", [96.0, 26.0]).clicked() {
                                self.bot.anti_mod.dismiss_alert();
                            }
                        });
                    });
            });
        if !open {
            self.bot.anti_mod.dismiss_alert();
        }
    }

    fn show_nav_menu_items(&mut self, ui: &mut Ui, logged_in: bool) {
        if let Some(ext_brand) = &mut self.external_brand {
            let (emblem_id, wordmark_id, aspect) = ext_brand.textures(ui.ctx());
            let tooltip = ext_brand.tooltip;
            let emblem_h = 26.0;
            let wordmark_h = 24.0;
            let wordmark_w = (wordmark_h * aspect).clamp(80.0, 124.0);
            let emblem_resp = ui
                .add(
                    egui::Image::new((emblem_id, egui::vec2(emblem_h, emblem_h)))
                        .sense(egui::Sense::click()),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(tooltip);
            let wm_resp = ui
                .add(
                    egui::Image::new((wordmark_id, egui::vec2(wordmark_w, wordmark_h)))
                        .sense(egui::Sense::click()),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(tooltip);
            if emblem_resp.clicked() || wm_resp.clicked() {
                self.external_about_clicked = true;
            }

            if !logged_in {
                ui.separator();
                if ui
                    .selectable_label(self.tools.accounts.open, &self.nav_labels.accounts)
                    .on_hover_text(&self.nav_labels.accounts_tip)
                    .clicked()
                {
                    self.dock_request = Some("accounts");
                }
            }
            return;
        }

        if theme::nav_brand_badge(ui, "Grimlite Ri")
            .on_hover_text("About Grimlite Ri")
            .clicked()
        {
            self.about.open = !self.about.open;
        }
        theme::nav_separator(ui);

        if !logged_in {
            if theme::nav_item(ui, self.tools.accounts.open, "Accounts")
                .on_hover_text("Open Account Manager (quick fill / direct login)")
                .clicked()
            {
                self.tools.accounts.open = !self.tools.accounts.open;
            }
            theme::nav_separator(ui);
        }

        if theme::nav_item(ui, self.show_bot_manager, "Bot").clicked() {
            self.show_bot_manager = !self.show_bot_manager;
        }

        theme::nav_menu_button(ui, "nav_menu_tools", "Tools", |ui| {
            self.tools.menu_items(ui);
        });
        theme::nav_menu_button(ui, "nav_menu_packets", "Packets", |ui| {
            self.tools.packets_menu_items(ui);
        });
        theme::nav_menu_button(ui, "nav_menu_plugins", "Plugins", |ui| {
            self.tools.plugins_menu_items(ui);
        });

        if theme::nav_item(ui, self.game_options.open, "Options").clicked() {
            self.game_options.open = !self.game_options.open;
        }

        ui.add_space(2.0);
        let maid_on = self.bot.maid.is_running();
        let (toggle_maid, open_maid) = theme::maid_split_pill(ui, maid_on, self.tools.maid.open);
        if toggle_maid {
            self.bot.maid.toggle(self.bot.clone());
        }
        if open_maid {
            self.tools.maid.open = !self.tools.maid.open;
        }
    }

    fn sync_nav_map_cell_pad(&mut self, snap: &grimlite_bot::state::PlayerSnapshot) {
        if !snap.map.is_empty() && snap.map != self.last_map_name {
            self.last_map_name = snap.map.clone();
            self.last_cell_name = snap.cell.clone();
            self.last_pad_name = snap.pad.clone();
            if !snap.cell.is_empty() {
                self.jump_cell = snap.cell.clone();
            }
            if !snap.pad.is_empty() {
                self.jump_pad = snap.pad.clone();
            }
            self.bot.refresh_map_cells();
        } else if !snap.cell.is_empty() && snap.cell != self.last_cell_name {
            self.last_cell_name = snap.cell.clone();
            self.last_pad_name = snap.pad.clone();
            self.jump_cell = snap.cell.clone();
            if !snap.pad.is_empty() {
                self.jump_pad = snap.pad.clone();
            }
            self.bot.refresh_available_pads();
        } else if !snap.pad.is_empty() && snap.pad != self.last_pad_name {
            self.last_pad_name = snap.pad.clone();
            self.jump_pad = snap.pad.clone();
        }
    }

    fn show_nav_bank_button(&self, ui: &mut Ui, qa_h: f32) {
        if theme::toolbar_action_button(ui, &self.nav_labels.bank, qa_h)
            .on_hover_text(&self.nav_labels.bank_tip)
            .clicked()
        {
            self.bot.spawn_flash_action("openBank", vec![]);
        }
    }

    fn show_nav_bot_toggles(&self, ui: &mut Ui, qa_h: f32) {
        let rtl = ui.layout().main_dir() == egui::Direction::RightToLeft;
        let order = if rtl { [false, true] } else { [true, false] };
        for is_bot in order {
            if is_bot {
                let bot_running = self.bot.runner.is_running();
                let has_cmds = self.bot.runner.has_commands();
                if theme::compact_toggle_pill(
                    ui,
                    bot_running,
                    bot_running || has_cmds,
                    &self.nav_labels.start_bot,
                    &self.nav_labels.botting,
                    true,
                    qa_h,
                )
                .on_hover_text(if bot_running {
                    self.nav_labels.bot_stop_tip.as_str()
                } else if has_cmds {
                    self.nav_labels.bot_start_tip.as_str()
                } else {
                    self.nav_labels.bot_empty_tip.as_str()
                })
                .clicked()
                {
                    if bot_running {
                        self.bot.stop_bot();
                    } else {
                        self.bot.start_bot();
                    }
                }
            } else {
                let aa_on = self.bot.auto_attack.is_running();
                if theme::compact_toggle_pill(
                    ui,
                    aa_on,
                    true,
                    &self.nav_labels.auto_attack,
                    &self.nav_labels.auto_attack,
                    false,
                    qa_h,
                )
                .on_hover_text(&self.nav_labels.aa_tip)
                .clicked()
                {
                    self.bot.auto_attack.toggle(self.bot.clone());
                }
            }
        }
    }

    fn show_nav_cell_pad_controls(
        &mut self,
        ui: &mut Ui,
        snap: &grimlite_bot::state::PlayerSnapshot,
        qa_h: f32,
    ) {
        // Visually always [Cell ▾] [Pad ▾] [↻] from left to right (adapts emit order for RTL).
        let rtl = ui.layout().main_dir() == egui::Direction::RightToLeft;
        let order: [u8; 3] = if rtl { [2, 1, 0] } else { [0, 1, 2] };

        ui.spacing_mut().interact_size.y = qa_h;

        for slot in order {
            match slot {
                0 => {
                    // Cell dropdown (themed + mouse-wheel scroll cycling when closed)
                    let cells = self.bot.state.cell_list();
                    let mut cell_changed = false;
                    let cell_resp = theme::dropdown_with_height(
                        ui,
                        "header_cell_cb",
                        self.jump_cell.clone(),
                        76.0,
                        Some(340.0),
                        |ui| {
                            for c in &cells {
                                if ui
                                    .selectable_value(&mut self.jump_cell, c.clone(), c)
                                    .changed()
                                {
                                    cell_changed = true;
                                }
                            }
                        },
                    );
                    if cell_resp.response.clicked() {
                        self.bot.refresh_map_cells();
                    }
                    if cell_resp.inner.is_none() && cell_resp.response.hovered() {
                        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
                        let scroll_id = egui::Id::new("header_cell_scroll_accum");
                        if scroll_y.abs() > 0.0 {
                            if cells.is_empty() {
                                self.bot.refresh_map_cells();
                            } else {
                                let mut accum = ui
                                    .ctx()
                                    .data_mut(|d| d.get_temp::<f32>(scroll_id).unwrap_or(0.0));
                                accum += scroll_y;
                                const THRESHOLD: f32 = 12.0;
                                let step: isize = if accum <= -THRESHOLD {
                                    accum = 0.0;
                                    1
                                } else if accum >= THRESHOLD {
                                    accum = 0.0;
                                    -1
                                } else {
                                    0
                                };
                                ui.ctx().data_mut(|d| d.insert_temp(scroll_id, accum));
                                if step != 0 {
                                    let cur = cells
                                        .iter()
                                        .position(|c| c.eq_ignore_ascii_case(&self.jump_cell))
                                        .unwrap_or(0)
                                        as isize;
                                    let next =
                                        (cur + step).clamp(0, (cells.len() - 1) as isize) as usize;
                                    if cells[next] != self.jump_cell {
                                        self.jump_cell = cells[next].clone();
                                        cell_changed = true;
                                    }
                                }
                            }
                        }
                    } else {
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(egui::Id::new("header_cell_scroll_accum"), 0.0_f32);
                        });
                    }
                    if cell_changed {
                        self.bot.smart_jump_to_cell(&self.jump_cell, &self.jump_pad);
                    }
                }
                1 => {
                    // Pad dropdown (available/safe pads in current cell highlighted green)
                    let avail_pads = self.bot.state.available_pads_snapshot();
                    let mut pad_changed = false;
                    let pad_resp =
                        theme::dropdown(ui, "header_pad_cb", self.jump_pad.clone(), 68.0, |ui| {
                            for &p in PADS {
                                let is_safe = avail_pads.contains(&p.to_ascii_lowercase());
                                let label = if is_safe {
                                    RichText::new(p).color(theme::Palette::SUCCESS).strong()
                                } else {
                                    RichText::new(p)
                                };
                                if ui
                                    .selectable_value(&mut self.jump_pad, p.to_string(), label)
                                    .changed()
                                {
                                    pad_changed = true;
                                }
                            }
                        });
                    if pad_resp.response.clicked() {
                        self.bot.refresh_available_pads();
                    }
                    if pad_changed {
                        let target_cell = if self.jump_cell.is_empty() {
                            snap.cell.as_str()
                        } else {
                            self.jump_cell.as_str()
                        };
                        self.bot.spawn_flash_action(
                            "moveToCell",
                            vec![
                                FlashArg::from(target_cell),
                                FlashArg::from(self.jump_pad.as_str()),
                            ],
                        );
                    }
                }
                _ => {
                    // Refresh cells & re-sync jump to current cell/pad
                    if theme::refresh_icon_button(ui, qa_h)
                        .on_hover_text(&self.nav_labels.refresh_tip)
                        .clicked()
                    {
                        self.bot.refresh_map_cells();
                        if !snap.cell.is_empty() {
                            self.jump_cell = snap.cell.clone();
                        }
                        if !snap.pad.is_empty() {
                            self.jump_pad = snap.pad.clone();
                        }
                        self.bot.spawn_flash_action(
                            "moveToCell",
                            vec![
                                FlashArg::from(self.jump_cell.as_str()),
                                FlashArg::from(self.jump_pad.as_str()),
                            ],
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detached_window_constrain_rect_allows_partial_off_edge_while_keeping_header_grab() {
        let base = egui::Rect::from_min_max(egui::pos2(58.0, 28.0), egui::pos2(800.0, 480.0));

        // First frame (no recorded size): spawns strictly inside base bounds.
        assert_eq!(detached_window_constrain_rect(base, None), base);

        // Measured window (400x300): can extend past left, right, and bottom, but never top.
        let expanded = detached_window_constrain_rect(base, Some(egui::vec2(400.0, 300.0)));
        assert_eq!(expanded.min.x, 58.0 - 320.0);
        assert_eq!(expanded.max.x, 800.0 + 320.0);
        assert_eq!(expanded.min.y, 28.0);
        assert_eq!(expanded.max.y, 480.0 + 268.0);

        // Collapsed window (height <= 32px): bottom snaps inside base bounds so header stays visible.
        let collapsed = detached_window_constrain_rect(base, Some(egui::vec2(300.0, 28.0)));
        assert_eq!(collapsed.min.y, 28.0);
        assert_eq!(collapsed.max.y, 480.0);
    }

    #[test]
    fn docked_bot_manager_renders_content_inside_exact_slot_rect() {
        let bot = Bot::new();
        let mut ui_state = GrimliteUi::new(bot, None, None).with_external_theme();
        let slot = egui::Rect::from_min_size(egui::pos2(72.0, 150.0), egui::vec2(740.0, 440.0));
        ui_state.set_docked_tool(Some(("bot_manager", slot)));

        let ctx = egui::Context::default();
        let viewport = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1024.0, 620.0));

        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                ..Default::default()
            },
            |ui| {
                ui_state.show(&ctx, ui);
            },
        );
        out.textures_delta.clear();

        let docked_id = egui::Id::new("grimlite_bot_manager").with("docked");
        let area_rect = ctx
            .memory(|m| m.area_rect(docked_id))
            .expect("docked bot_manager area rendered");
        assert!(
            (area_rect.min.y - slot.min.y).abs() <= 1.0,
            "docked area shifted vertically: got {}, expected {}",
            area_rect.min.y,
            slot.min.y
        );
        assert!(
            area_rect.height() >= 400.0 && area_rect.height() <= slot.height() + 2.0,
            "unexpected docked area height: {}",
            area_rect.height()
        );
        // Verify Bot Manager tabs/explorer actually emitted shapes inside the docked area
        let inner_shapes = out
            .shapes
            .iter()
            .filter(|s| s.clip_rect.intersects(slot))
            .count();
        assert!(
            inner_shapes > 10,
            "expected Bot Manager widgets inside docked slot, got only {inner_shapes} shapes"
        );
    }

    #[test]
    fn floating_command_editor_stays_above_docked_bot_manager_and_publishes_active_pass() {
        let ctx = egui::Context::default();
        let viewport = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1024.0, 620.0));
        let slot = egui::Rect::from_min_size(egui::pos2(72.0, 150.0), egui::vec2(740.0, 440.0));

        let mut docked_open = true;
        let mut editor_open = true;
        for _ in 0..2 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(viewport),
                    ..Default::default()
                },
                |_ui| {
                    ctx.data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(DOCK_HOST_KEY),
                            DockHost {
                                window_id: "grimlite_bot_manager",
                                rect: slot,
                            },
                        );
                    });
                    show_detached_window_sized(
                        &ctx,
                        "grimlite_bot_manager",
                        "Bot Manager",
                        [740.0, 440.0],
                        None,
                        &mut docked_open,
                        |ui| {
                            ui.label("Bot Manager");
                        },
                    );
                    show_detached_window_sized(
                        &ctx,
                        "grimlite_command_editor",
                        "Command Editor — #00",
                        [400.0, 260.0],
                        None,
                        &mut editor_open,
                        |ui| {
                            ui.label("Edit Command");
                        },
                    );
                },
            );
            out.textures_delta.clear();
        }

        let editor_id = egui::Id::new("grimlite_command_editor");
        let editor_rect = ctx
            .memory(|m| m.area_rect(editor_id))
            .expect("floating command_editor rect rendered");
        let editor_layer = egui::LayerId::new(egui::Order::Foreground, editor_id);
        assert_eq!(
            ctx.layer_id_at(editor_rect.center()),
            Some(editor_layer),
            "Command Editor must win hit-testing strictly above docked Bot Manager"
        );
        let active_pass = ctx
            .data(|d| d.get_temp::<u64>(egui::Id::new(FLOATING_CHILD_PASS_KEY)))
            .expect("floating child pass key must be published");
        assert!(ctx.cumulative_pass_nr().saturating_sub(active_pass) <= 1);
    }

    #[test]
    fn mobile_perf_graphics_api_needs_restart_and_triggers_callback() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let dir =
            std::env::temp_dir().join(format!("grimlite_mobile_perf_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let restarts = Arc::new(AtomicUsize::new(0));
        let restarts_cb = Arc::clone(&restarts);
        let perf = MobilePerfState::load(
            dir.clone(),
            Box::new(|| {}),
            Box::new(move || {
                restarts_cb.fetch_add(1, Ordering::Relaxed);
            }),
        );
        perf.set_active_backend("vulkan");

        // Started in Auto running Vulkan -> Vulkan needs no restart, GLES/CPU 2D do.
        assert!(!perf.graphics_api_needs_restart());
        perf.set_graphics_api(MobileGraphicsApi::Vulkan);
        assert!(!perf.graphics_api_needs_restart());
        perf.set_graphics_api(MobileGraphicsApi::Gl);
        assert!(perf.graphics_api_needs_restart());
        perf.set_graphics_api(MobileGraphicsApi::SoftwareCpu);
        assert!(perf.graphics_api_needs_restart());
        perf.set_graphics_api(MobileGraphicsApi::Auto);
        assert!(!perf.graphics_api_needs_restart());

        // Starting in GLES and switching to Auto requires restart (Auto tries Vulkan first).
        perf.set_graphics_api(MobileGraphicsApi::Gl);
        let perf_gl = MobilePerfState::load(dir.clone(), Box::new(|| {}), Box::new(|| {}));
        perf_gl.set_active_backend("gl");
        assert!(!perf_gl.graphics_api_needs_restart());
        perf_gl.set_graphics_api(MobileGraphicsApi::Auto);
        assert!(perf_gl.graphics_api_needs_restart());

        perf.trigger_restart_app();
        assert_eq!(restarts.load(Ordering::Relaxed), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
