use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontId, Layout, Margin,
    RichText, Sense, Stroke, Vec2,
};

use crate::core::keygen;
use crate::platform;
use crate::settings::{self, AppSettings};
use crate::text::{self, AppText};
use crate::theme::{self, Palette};

const APP_VERSION: &str = "4.3.1";
const RELEASES_URL: &str = "https://github.com/bitcookies/winrar-keygen/releases";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Main,
    Settings,
    Result,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusKind {
    Saved,
    Activated,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum IconKind {
    Gear,
    Back,
}

struct ConfettiPiece {
    x: f32,
    speed: f32,
    drift: f32,
    size: Vec2,
    color: Color32,
    delay: f32,
}

pub struct KeygenApp {
    icon: Option<egui::TextureHandle>,
    screen: Screen,
    text: &'static AppText,
    active_language: String,

    username: String,
    license_name: String,
    selected_encoding: usize,
    output_file_path: String,
    activate_winrar: bool,
    auto_fill_license_name: bool,
    backup_existing_key: bool,
    remember_settings: bool,
    theme_mode: String,
    language_mode: String,
    check_for_updates: bool,
    last_is_dark: bool,

    status_kind: Option<StatusKind>,
    status_message: String,
    status_path: Option<PathBuf>,
    output_text: String,
    copied_until: Option<Instant>,

    is_checking_update: bool,
    update_check_manual: bool,
    has_update: bool,
    latest_message_until: Option<Instant>,
    update_rx: Option<Receiver<Option<(bool, String)>>>,

    confetti: Vec<ConfettiPiece>,
    confetti_started: Option<Instant>,
}

impl KeygenApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);

        let settings = AppSettings::load();
        let active_language = text::resolved_language_mode(if settings.remember_settings {
            &settings.language_mode
        } else {
            "System"
        })
        .to_owned();
        let text = text::text_for(&active_language);

        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let mut style = (*cc.egui_ctx.style_of(theme)).clone();
            style.spacing.item_spacing = Vec2::new(8.0, 8.0);
            style.spacing.button_padding = Vec2::new(10.0, 5.0);
            style.visuals = theme::visuals(theme == egui::Theme::Dark);
            cc.egui_ctx.set_style_of(theme, style);
        }

        let license_name = if settings.auto_fill_license_name && settings.license_name.is_empty() {
            "Single PC usage license".to_owned()
        } else {
            settings.license_name.clone()
        };

        let mut app = Self {
            icon: load_icon_texture(&cc.egui_ctx),
            screen: Screen::Main,
            text,
            active_language,
            username: settings.username.clone(),
            license_name,
            selected_encoding: settings.selected_encoding.min(2),
            output_file_path: settings.output_file_path.clone(),
            activate_winrar: settings.activate_winrar,
            auto_fill_license_name: settings.auto_fill_license_name,
            backup_existing_key: settings.backup_existing_key,
            remember_settings: settings.remember_settings,
            theme_mode: settings.theme_mode.clone(),
            language_mode: settings.language_mode.clone(),
            check_for_updates: settings.check_for_updates,
            last_is_dark: false,
            status_kind: None,
            status_message: String::new(),
            status_path: None,
            output_text: String::new(),
            copied_until: None,
            is_checking_update: false,
            update_check_manual: false,
            has_update: false,
            latest_message_until: None,
            update_rx: None,
            confetti: Vec::new(),
            confetti_started: None,
        };

        if app.check_for_updates {
            app.start_update_check(&cc.egui_ctx, false);
        }
        app
    }

    fn refresh_language(&mut self) {
        let mode = if self.remember_settings {
            self.language_mode.as_str()
        } else {
            "System"
        };
        let active = text::resolved_language_mode(mode);
        if active != self.active_language {
            self.active_language = active.to_owned();
            self.text = text::text_for(active);
        }
    }

    fn resolved_dark(&self, ctx: &egui::Context) -> bool {
        let mode = if self.remember_settings {
            self.theme_mode.as_str()
        } else {
            "System"
        };
        match mode {
            "Light" => false,
            "Dark" => true,
            _ => ctx
                .system_theme()
                .map(|theme| theme == egui::Theme::Dark)
                .unwrap_or(false),
        }
    }

    fn current_settings(&self) -> AppSettings {
        AppSettings {
            username: self.username.clone(),
            license_name: self.license_name.clone(),
            selected_encoding: self.selected_encoding,
            output_file_path: self.output_file_path.clone(),
            activate_winrar: self.activate_winrar,
            auto_fill_license_name: self.auto_fill_license_name,
            backup_existing_key: self.backup_existing_key,
            is_dark_theme: self.last_is_dark,
            theme_mode: settings::normalize_theme_mode(&self.theme_mode),
            language_mode: settings::normalize_language_mode(&self.language_mode),
            remember_settings: self.remember_settings,
            check_for_updates: self.check_for_updates,
        }
    }

    fn save_settings(&self) {
        if !self.remember_settings {
            return;
        }
        self.current_settings().save();
    }

    fn restore_from_settings(&mut self, settings: AppSettings) {
        self.username = settings.username;
        self.license_name = if settings.auto_fill_license_name && settings.license_name.is_empty() {
            "Single PC usage license".to_owned()
        } else {
            settings.license_name
        };
        self.selected_encoding = settings.selected_encoding.min(2);
        self.output_file_path = settings.output_file_path;
        self.activate_winrar = settings.activate_winrar;
        self.auto_fill_license_name = settings.auto_fill_license_name;
        self.backup_existing_key = settings.backup_existing_key;
        self.remember_settings = settings.remember_settings;
        self.theme_mode = settings::normalize_theme_mode(&settings.theme_mode);
        self.language_mode = settings::normalize_language_mode(&settings.language_mode);
        self.check_for_updates = settings.check_for_updates;
    }

    fn start_update_check(&mut self, ctx: &egui::Context, manual: bool) {
        if self.is_checking_update {
            return;
        }
        self.is_checking_update = true;
        self.update_check_manual = manual;
        self.latest_message_until = None;

        let (sender, receiver) = mpsc::channel();
        self.update_rx = Some(receiver);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = platform::check_for_update(APP_VERSION);
            let _ = sender.send(result);
            ctx.request_repaint();
        });
    }

    fn poll_update_check(&mut self, ctx: &egui::Context) {
        let Some(receiver) = self.update_rx.as_ref() else {
            return;
        };
        let received = match receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(None),
        };
        let Some(result) = received else {
            return;
        };

        self.update_rx = None;
        self.is_checking_update = false;
        match result {
            Some((has_update, _tag)) => {
                self.has_update = has_update;
                if self.update_check_manual && !has_update {
                    self.latest_message_until = Some(Instant::now() + Duration::from_millis(2500));
                }
            }
            None => {
                self.has_update = false;
            }
        }
        self.update_check_manual = false;
        ctx.request_repaint();
    }

    fn on_version_click(&mut self, ctx: &egui::Context) {
        if self.has_update {
            platform::open_url(RELEASES_URL);
        } else if !self.is_checking_update {
            self.start_update_check(ctx, true);
        }
    }

    fn version_display_text(&self) -> String {
        if self.is_checking_update {
            return self.text.checking_for_updates.to_owned();
        }
        if self
            .latest_message_until
            .is_some_and(|until| Instant::now() < until)
        {
            return self.text.latest_version.to_owned();
        }
        format!("v{APP_VERSION}")
    }

    fn encoding_warning_for(&self, value: &str) -> Option<&'static str> {
        let warning = match self.selected_encoding {
            1 => self.text.ascii_warning,
            2 => self.text.ansi_warning,
            _ => return None,
        };
        if value.chars().any(|character| character as u32 > 127) {
            Some(warning)
        } else {
            None
        }
    }

    fn can_generate(&self) -> bool {
        !self.username.trim().is_empty() && !self.license_name.trim().is_empty()
    }

    fn translated_error(&self, message: &str) -> String {
        match message {
            "Username contains non-ASCII characters. Use UTF-8 encoding." => {
                self.text.username_non_ascii_error.to_owned()
            }
            "License name contains non-ASCII characters. Use UTF-8 encoding." => {
                self.text.license_name_non_ascii_error.to_owned()
            }
            _ => message.to_owned(),
        }
    }

    fn set_error(&mut self, message: impl Into<String>) {
        let message = message.into();
        self.status_kind = Some(StatusKind::Error);
        self.status_message = format!(
            "{}: {}",
            self.text.error_prefix,
            self.translated_error(&message)
        );
        self.status_path = None;
        self.screen = Screen::Main;
    }

    fn output_path(&self) -> PathBuf {
        let path = PathBuf::from(&self.output_file_path);
        if path.has_root() {
            path
        } else {
            platform::documents_directory().join(path)
        }
    }

    fn generate(&mut self) {
        self.status_kind = None;
        self.status_message.clear();
        self.status_path = None;

        let username = self.username.trim().to_owned();
        let license = self.license_name.trim().to_owned();
        if username.is_empty() || license.is_empty() {
            self.set_error("Username and License Name must not be empty.");
            return;
        }
        if username.chars().count() > 200 || license.chars().count() > 200 {
            self.set_error("Username and License Name must not exceed 200 characters.");
            return;
        }

        let encoding = self.selected_encoding;
        let (display_user, display_license, user_bytes, license_bytes) =
            match process_encoding(&username, &license, encoding) {
                Ok(values) => values,
                Err(error) => {
                    self.set_error(error);
                    return;
                }
            };

        let info = match keygen::generate_register_info(&user_bytes, &license_bytes) {
            Ok(info) => info,
            Err(error) => {
                self.set_error(error);
                return;
            }
        };

        let file_bytes = keygen::build_reg_file_bytes(&info);
        let result = if self.activate_winrar {
            self.write_activated(&file_bytes)
        } else {
            self.write_output(&file_bytes, encoding)
        };

        match result {
            Ok((kind, path, message)) => {
                self.output_text =
                    keygen::build_display_text(&info, &display_user, &display_license);
                self.status_kind = Some(kind);
                self.status_message = message;
                self.status_path = Some(path);
                self.screen = Screen::Result;
                self.save_settings();
                self.start_confetti();
            }
            Err(error) => self.set_error(error),
        }
    }

    fn write_output(
        &self,
        content: &[u8],
        encoding: usize,
    ) -> Result<(StatusKind, PathBuf, String), String> {
        let path = self.output_path();
        std::fs::write(&path, content)
            .map_err(|error| format!("Failed to write file: {} ({error})", path.display()))?;
        Ok((
            StatusKind::Saved,
            path,
            format!("{} ({})", self.text.saved, encoding_name(encoding)),
        ))
    }

    fn write_activated(&self, content: &[u8]) -> Result<(StatusKind, PathBuf, String), String> {
        let directory = platform::winrar_directory();
        std::fs::create_dir_all(&directory).map_err(|error| {
            format!(
                "Failed to create directory: {} ({error})",
                directory.display()
            )
        })?;
        let path = directory.join("rarreg.key");

        if self.backup_existing_key && path.exists() {
            let backup = directory.join(format!("rarreg.key.{}.bak", platform::local_timestamp()));
            std::fs::copy(&path, &backup).map_err(|error| {
                format!(
                    "Failed to back up existing key to {} ({error})",
                    backup.display()
                )
            })?;
        }

        std::fs::write(&path, content)
            .map_err(|error| format!("Failed to write file: {} ({error})", path.display()))?;
        Ok((StatusKind::Activated, path, self.text.activated.to_owned()))
    }

    fn browse_output_file(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .set_file_name("rarreg.key")
            .set_directory(platform::documents_directory());
        for (label, extensions) in parse_filter(self.text.save_dialog_filter) {
            dialog = dialog.add_filter(label, &extensions);
        }
        if let Some(path) = dialog.save_file() {
            self.output_file_path = path.to_string_lossy().into_owned();
            self.save_settings();
        }
    }

    fn handle_remember_toggle(&mut self, enabled: bool) {
        if enabled {
            let saved = AppSettings::reload();
            self.restore_from_settings(saved);
            self.save_settings();
        } else {
            let mut snapshot = self.current_settings();
            snapshot.remember_settings = false;
            snapshot.save();

            self.auto_fill_license_name = true;
            self.backup_existing_key = true;
            self.check_for_updates = true;
            self.theme_mode = "System".to_owned();
            self.language_mode = "System".to_owned();
            if self.license_name.is_empty() {
                self.license_name = "Single PC usage license".to_owned();
            }
        }
    }

    fn start_confetti(&mut self) {
        let mut seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.subsec_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        if seed == 0 {
            seed = 0x9E37_79B9_7F4A_7C15;
        }

        let colors = [
            Color32::from_rgb(0xE5, 0x39, 0x35),
            Color32::from_rgb(0xFB, 0x8C, 0x00),
            Color32::from_rgb(0xFF, 0xD6, 0x00),
            Color32::from_rgb(0x43, 0xA0, 0x47),
            Color32::from_rgb(0x1E, 0x88, 0xE5),
            Color32::from_rgb(0x8E, 0x24, 0xAA),
            Color32::from_rgb(0xE9, 0x1E, 0x63),
            Color32::from_rgb(0x00, 0xAC, 0xC1),
        ];

        let mut pieces = Vec::with_capacity(50);
        for _ in 0..50 {
            pieces.push(ConfettiPiece {
                x: next_random(&mut seed),
                speed: 0.9 + next_random(&mut seed) * 0.7,
                drift: (next_random(&mut seed) - 0.5) * 90.0,
                size: Vec2::new(
                    4.0 + next_random(&mut seed) * 6.0,
                    3.0 + next_random(&mut seed) * 5.0,
                ),
                color: colors
                    [(next_random(&mut seed) * colors.len() as f32) as usize % colors.len()],
                delay: next_random(&mut seed) * 0.35,
            });
        }

        self.confetti = pieces;
        self.confetti_started = Some(Instant::now());
    }

    fn draw_confetti(&mut self, ctx: &egui::Context) {
        let Some(started) = self.confetti_started else {
            return;
        };
        let elapsed = started.elapsed().as_secs_f32();
        if elapsed > 2.0 {
            self.confetti.clear();
            self.confetti_started = None;
            return;
        }
        ctx.request_repaint();

        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("confetti"),
        ));
        let screen = ctx.content_rect();
        for piece in &self.confetti {
            let time = (elapsed - piece.delay).max(0.0);
            let progress = (time / 1.6).clamp(0.0, 1.0);
            if progress >= 1.0 {
                continue;
            }
            let center = egui::pos2(
                screen.left() + piece.x * screen.width() + piece.drift * time,
                screen.top() - 20.0 + piece.speed * time * screen.height(),
            );
            let alpha = (1.0 - progress * 1.35).clamp(0.0, 1.0) * 0.9;
            painter.rect_filled(
                egui::Rect::from_center_size(center, piece.size),
                CornerRadius::same(1),
                piece.color.gamma_multiply(alpha),
            );
        }
    }

    fn header(&self, ui: &mut egui::Ui, palette: &Palette) {
        ui.vertical_centered(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
            if let Some(icon) = &self.icon {
                ui.painter().image(
                    icon.id(),
                    rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            ui.add_space(2.0);
            ui.label(
                RichText::new("WinRAR Keygen")
                    .size(16.0)
                    .strong()
                    .color(palette.text_primary),
            );
        });
        ui.add_space(8.0);
    }

    fn main_screen(&mut self, ui: &mut egui::Ui, palette: &Palette, dirty: &mut bool) {
        egui::Panel::bottom("main_footer")
            .exact_size(54.0)
            .frame(egui::Frame::NONE.fill(palette.window_bg))
            .show(ui, |ui| {
                self.main_footer(ui, palette);
            });

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(2.0);

                let username_warning = self.encoding_warning_for(&self.username);
                ui.label(
                    RichText::new(self.text.username)
                        .size(12.0)
                        .color(palette.text_secondary),
                );
                ui.add_space(2.0);
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.username)
                        .margin(Margin::symmetric(10, 7))
                        .font(FontId::proportional(13.0))
                        .desired_width(f32::INFINITY),
                );
                if response.changed() {
                    *dirty = true;
                }
                if let Some(warning) = username_warning {
                    ui.add_space(1.0);
                    ui.label(RichText::new(warning).size(10.0).color(palette.warning_fg));
                }
                ui.add_space(4.0);

                let license_warning = self.encoding_warning_for(&self.license_name);
                ui.label(
                    RichText::new(self.text.license_name)
                        .size(12.0)
                        .color(palette.text_secondary),
                );
                ui.add_space(2.0);
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.license_name)
                        .margin(Margin::symmetric(10, 7))
                        .font(FontId::proportional(13.0))
                        .desired_width(f32::INFINITY),
                );
                if response.changed() {
                    *dirty = true;
                }
                if let Some(warning) = license_warning {
                    ui.add_space(1.0);
                    ui.label(RichText::new(warning).size(10.0).color(palette.warning_fg));
                }
                ui.add_space(6.0);

                let mut browse_requested = false;
                let mut card_changed = false;
                card(ui, palette, |ui| {
                    ui.horizontal(|ui| {
                        field_label(ui, palette, self.text.encoding, 32.0);
                        if segmented_control(
                            ui,
                            &mut self.selected_encoding,
                            ["UTF-8", "ASCII", "ANSI"],
                            palette,
                        ) {
                            card_changed = true;
                        }
                    });

                    divider(ui, palette);

                    ui.add_enabled_ui(!self.activate_winrar, |ui| {
                        ui.horizontal(|ui| {
                            field_label(ui, palette, self.text.output, 30.0);
                            let field_width = (ui.available_width() - 70.0).max(80.0);
                            let response = ui.add_sized(
                                Vec2::new(field_width, 30.0),
                                egui::TextEdit::singleline(&mut self.output_file_path)
                                    .margin(Margin::symmetric(10, 5))
                                    .font(FontId::proportional(12.0)),
                            );
                            if response.changed() {
                                card_changed = true;
                            }
                            if ui
                                .add_sized(
                                    Vec2::new(62.0, 30.0),
                                    egui::Button::new(
                                        RichText::new(self.text.browse)
                                            .size(12.0)
                                            .color(palette.text_primary),
                                    )
                                    .fill(palette.surface)
                                    .stroke(Stroke::new(1.0, palette.input_border))
                                    .corner_radius(6),
                                )
                                .clicked()
                            {
                                browse_requested = true;
                            }
                        });
                    });

                    divider(ui, palette);

                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(self.text.activate_winrar)
                                    .size(12.0)
                                    .color(palette.text_primary),
                            );
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.label(
                                    RichText::new(self.text.write_to)
                                        .size(10.0)
                                        .color(palette.text_tertiary),
                                );
                                let response = ui
                                    .add(
                                        egui::Label::new(
                                            RichText::new("%APPDATA%\\WinRAR\\")
                                                .size(10.0)
                                                .color(palette.text_tertiary),
                                        )
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                if response.clicked() {
                                    platform::open_folder(&platform::winrar_directory());
                                }
                            });
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if toggle_switch(ui, &mut self.activate_winrar, palette, true) {
                                card_changed = true;
                            }
                        });
                    });
                });

                if browse_requested {
                    self.browse_output_file();
                }
                if card_changed {
                    *dirty = true;
                }

                ui.add_space(4.0);
                let can_generate = self.can_generate();
                let fill = if can_generate {
                    palette.accent
                } else {
                    palette.accent.gamma_multiply(0.42)
                };
                let text_color = if can_generate {
                    Color32::WHITE
                } else {
                    Color32::from_white_alpha(180)
                };
                let button = egui::Button::new(
                    RichText::new(self.text.generate_key)
                        .size(13.0)
                        .strong()
                        .color(text_color),
                )
                .fill(fill)
                .stroke(Stroke::NONE)
                .corner_radius(6)
                .min_size(Vec2::new(ui.available_width(), 42.0));

                if ui.add_enabled(can_generate, button).clicked() {
                    self.generate();
                }

                if self.status_kind == Some(StatusKind::Error) && !self.status_message.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&self.status_message)
                            .size(11.0)
                            .color(palette.error),
                    );
                }
            });
    }

    fn main_footer(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        footer_separator(ui, palette);
        ui.horizontal(|ui| {
            if icon_button(ui, palette, IconKind::Gear).clicked() {
                self.screen = Screen::Settings;
                self.status_kind = None;
                self.status_message.clear();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let version_text = self.version_display_text();
                let response = ui
                    .add(
                        egui::Label::new(
                            RichText::new(version_text)
                                .size(10.0)
                                .color(palette.text_tertiary),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if self.has_update {
                    ui.painter().circle_filled(
                        response.rect.right_top() + egui::vec2(1.0, 1.0),
                        3.0,
                        Color32::from_rgb(0xE5, 0x39, 0x35),
                    );
                }
                if response.clicked() {
                    self.on_version_click(ui.ctx());
                }
                ui.add_space(10.0);
                ui.label(
                    RichText::new(arch_label())
                        .size(10.0)
                        .color(palette.text_disabled),
                );
            });
        });
    }

    fn settings_screen(&mut self, ui: &mut egui::Ui, palette: &Palette, dirty: &mut bool) {
        egui::Panel::bottom("settings_footer")
            .exact_size(54.0)
            .frame(egui::Frame::NONE.fill(palette.window_bg))
            .show(ui, |ui| {
                self.back_footer(ui, palette, self.text.settings);
            });

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(2.0);

                if settings_toggle_card(
                    ui,
                    palette,
                    true,
                    self.text.remember_settings,
                    self.text.remember_settings_description,
                    &mut self.remember_settings,
                ) {
                    let enabled = self.remember_settings;
                    self.handle_remember_toggle(enabled);
                    *dirty = true;
                }
                ui.add_space(8.0);

                let enabled = self.remember_settings;
                if appearance_card(
                    ui,
                    palette,
                    enabled,
                    &mut self.theme_mode,
                    &mut self.language_mode,
                    self.text,
                ) {
                    *dirty = true;
                }
                ui.add_space(8.0);

                if settings_toggle_card(
                    ui,
                    palette,
                    enabled,
                    self.text.autofill_license_name,
                    self.text.autofill_license_name_description,
                    &mut self.auto_fill_license_name,
                ) {
                    if self.auto_fill_license_name {
                        if self.license_name.is_empty() {
                            self.license_name = "Single PC usage license".to_owned();
                        }
                    } else {
                        self.license_name.clear();
                    }
                    *dirty = true;
                }
                ui.add_space(8.0);

                if settings_toggle_card(
                    ui,
                    palette,
                    enabled,
                    self.text.backup_existing_key,
                    self.text.backup_existing_key_description,
                    &mut self.backup_existing_key,
                ) {
                    *dirty = true;
                }
                ui.add_space(8.0);

                if settings_toggle_card(
                    ui,
                    palette,
                    enabled,
                    self.text.check_for_updates,
                    self.text.check_for_updates_description,
                    &mut self.check_for_updates,
                ) {
                    if !self.check_for_updates {
                        self.has_update = false;
                    } else {
                        self.start_update_check(ui.ctx(), false);
                    }
                    *dirty = true;
                }
            });
    }

    fn result_screen(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        egui::Panel::bottom("result_footer")
            .exact_size(54.0)
            .frame(egui::Frame::NONE.fill(palette.window_bg))
            .show(ui, |ui| {
                self.back_footer(ui, palette, self.text.generated_key);
            });

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(2.0);
                let copied = self
                    .copied_until
                    .is_some_and(|until| Instant::now() < until);
                let mut copy_requested = false;

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(self.text.generated)
                            .size(12.0)
                            .color(palette.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let label = if copied {
                            self.text.copied
                        } else {
                            self.text.copy
                        };
                        if ui
                            .add_sized(
                                Vec2::new(72.0, 28.0),
                                egui::Button::new(RichText::new(label).size(11.0))
                                    .fill(palette.surface)
                                    .stroke(Stroke::new(1.0, palette.input_border))
                                    .corner_radius(6),
                            )
                            .clicked()
                        {
                            copy_requested = true;
                        }
                    });
                });
                ui.add_space(4.0);

                let output_frame = egui::Frame::NONE
                    .fill(palette.output_bg)
                    .stroke(Stroke::new(1.0, palette.output_border))
                    .corner_radius(6)
                    .inner_margin(Margin::same(8));
                let mut output: &str = &self.output_text;
                ui.add(
                    egui::TextEdit::multiline(&mut output)
                        .font(FontId::monospace(10.0))
                        .desired_width(f32::INFINITY)
                        .desired_rows(16)
                        .frame(output_frame),
                );

                if !self.status_message.is_empty() {
                    ui.add_space(8.0);
                    card(ui, palette, |ui| {
                        ui.label(
                            RichText::new(&self.status_message)
                                .size(11.0)
                                .color(palette.text_secondary),
                        );
                        if let Some(path) = &self.status_path {
                            ui.add_space(2.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.label(
                                    RichText::new(self.text.key_written_to)
                                        .size(11.0)
                                        .color(palette.text_tertiary),
                                );
                                let response = ui
                                    .add(
                                        egui::Label::new(
                                            RichText::new(path.display().to_string())
                                                .size(11.0)
                                                .color(palette.text_tertiary),
                                        )
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                if response.clicked() {
                                    if let Some(directory) = path.parent() {
                                        platform::open_folder(directory);
                                    }
                                }
                            });
                        }
                    });
                }

                if copy_requested {
                    ui.ctx().copy_text(self.output_text.clone());
                    self.copied_until = Some(Instant::now() + Duration::from_millis(2000));
                }
            });
    }

    fn back_footer(&mut self, ui: &mut egui::Ui, palette: &Palette, title: &str) {
        footer_separator(ui, palette);
        ui.horizontal(|ui| {
            if icon_button(ui, palette, IconKind::Back).clicked() {
                self.screen = Screen::Main;
            }
            ui.add_space(2.0);
            ui.label(
                RichText::new(title)
                    .size(13.0)
                    .strong()
                    .color(palette.text_primary),
            );
        });
    }
}

impl eframe::App for KeygenApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.refresh_language();
        self.poll_update_check(&ctx);

        let dark = self.resolved_dark(&ctx);
        self.last_is_dark = dark;
        let palette = theme::palette(dark);
        ctx.set_theme(if dark {
            egui::ThemePreference::Dark
        } else {
            egui::ThemePreference::Light
        });

        let mut dirty = false;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.window_bg)
                    .inner_margin(Margin {
                        left: 24,
                        right: 24,
                        top: 4,
                        bottom: 14,
                    }),
            )
            .show(ui, |ui| {
                self.header(ui, &palette);
                match self.screen {
                    Screen::Main => self.main_screen(ui, &palette, &mut dirty),
                    Screen::Settings => self.settings_screen(ui, &palette, &mut dirty),
                    Screen::Result => self.result_screen(ui, &palette),
                }
            });

        self.draw_confetti(&ctx);

        if dirty {
            self.save_settings();
        }

        let now = Instant::now();
        if let Some(until) = self.copied_until {
            if now >= until {
                self.copied_until = None;
            } else {
                ctx.request_repaint_after(until - now);
            }
        }
        if let Some(until) = self.latest_message_until {
            if now >= until {
                self.latest_message_until = None;
            } else {
                ctx.request_repaint_after(until - now);
            }
        }
    }
}

fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\msyh.ttf",
        "C:\\Windows\\Fonts\\msyhbd.ttc",
        "C:\\Windows\\Fonts\\simsun.ttc",
        "C:\\Windows\\Fonts\\msjh.ttc",
        "C:\\Windows\\Fonts\\Deng.ttf",
        "C:\\Windows\\Fonts\\simhei.ttf",
    ];

    for path in candidates {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let mut fonts = FontDefinitions::default();
        fonts
            .font_data
            .insert("cjk".to_owned(), Arc::new(FontData::from_owned(bytes)));
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .push("cjk".to_owned());
        }
        ctx.set_fonts(fonts);
        break;
    }
}

fn load_icon_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let bytes = include_bytes!("../assets/icon.png");
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Some(ctx.load_texture("app-icon", color_image, egui::TextureOptions::LINEAR))
}

pub fn window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icon.png");
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let image = image::imageops::resize(&image, 64, 64, image::imageops::FilterType::Lanczos3);
    Some(egui::IconData {
        rgba: image.into_raw(),
        width: 64,
        height: 64,
    })
}

fn process_encoding(
    username: &str,
    license: &str,
    encoding: usize,
) -> Result<(String, String, Vec<u8>, Vec<u8>), String> {
    match encoding {
        0 => {
            let display_user = if has_non_ascii(username) && !username.starts_with("utf8:") {
                format!("utf8:{username}")
            } else {
                username.to_owned()
            };
            let display_license = if has_non_ascii(license) && !license.starts_with("utf8:") {
                format!("utf8:{license}")
            } else {
                license.to_owned()
            };
            Ok((
                display_user.clone(),
                display_license.clone(),
                display_user.into_bytes(),
                display_license.into_bytes(),
            ))
        }
        1 => {
            if has_non_ascii(username) {
                return Err(
                    "Username contains non-ASCII characters. Use UTF-8 encoding.".to_owned(),
                );
            }
            if has_non_ascii(license) {
                return Err(
                    "License name contains non-ASCII characters. Use UTF-8 encoding.".to_owned(),
                );
            }
            Ok((
                username.to_owned(),
                license.to_owned(),
                username.as_bytes().to_vec(),
                license.as_bytes().to_vec(),
            ))
        }
        _ => {
            let user_bytes = platform::acp_encode(username)?;
            let license_bytes = platform::acp_encode(license)?;
            Ok((
                username.to_owned(),
                license.to_owned(),
                user_bytes,
                license_bytes,
            ))
        }
    }
}

fn has_non_ascii(value: &str) -> bool {
    value.chars().any(|character| character as u32 > 127)
}

fn encoding_name(encoding: usize) -> &'static str {
    match encoding {
        1 => "ASCII",
        2 => "ANSI",
        _ => "UTF-8",
    }
}

fn arch_label() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x64",
        "x86" => "x86",
        "aarch64" => "ARM64",
        other => other,
    }
}

fn next_random(state: &mut u64) -> f32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

fn parse_filter(filter: &str) -> Vec<(String, Vec<String>)> {
    let parts: Vec<&str> = filter.split('|').collect();
    parts
        .chunks(2)
        .filter_map(|pair| {
            if pair.len() != 2 {
                return None;
            }
            let extensions = pair[1]
                .split(';')
                .map(|item| item.trim().trim_start_matches("*.").to_owned())
                .collect();
            Some((pair[0].to_owned(), extensions))
        })
        .collect()
}

fn field_label(ui: &mut egui::Ui, palette: &Palette, text: &str, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(60.0, height), Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(12.0),
        palette.text_secondary,
    );
}

fn divider(ui: &mut egui::Ui, palette: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(0), palette.divider);
}

fn footer_separator(ui: &mut egui::Ui, palette: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(0), palette.divider);
    ui.add_space(10.0);
}

fn card<R>(ui: &mut egui::Ui, palette: &Palette, contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(palette.card_bg)
        .corner_radius(8)
        .inner_margin(Margin::same(12))
        .show(ui, contents)
        .inner
}

fn toggle_switch(ui: &mut egui::Ui, value: &mut bool, palette: &Palette, enabled: bool) -> bool {
    let desired = Vec2::new(42.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(
        desired,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let response = if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };

    let mut changed = false;
    if enabled && response.clicked() {
        *value = !*value;
        changed = true;
    }

    let animation = ui.ctx().animate_bool_with_time(response.id, *value, 0.15);
    let off_color = if palette.dark {
        Color32::from_rgb(0x5A, 0x5A, 0x5A)
    } else {
        Color32::from_rgb(0xC8, 0xC8, 0xC8)
    };
    let mut track = if *value { palette.accent } else { off_color };
    if !enabled {
        track = track.gamma_multiply(0.5);
    }
    ui.painter()
        .rect_filled(rect, CornerRadius::same(12), track);

    let radius = rect.height() / 2.0 - 2.5;
    let left = rect.left() + radius + 2.5;
    let right = rect.right() - radius - 2.5;
    let center_x = egui::lerp(left..=right, animation);
    let knob = Color32::WHITE.gamma_multiply(if enabled { 1.0 } else { 0.6 });
    ui.painter()
        .circle_filled(egui::pos2(center_x, rect.center().y), radius, knob);

    changed
}

fn segmented_control(
    ui: &mut egui::Ui,
    value: &mut usize,
    labels: [&str; 3],
    palette: &Palette,
) -> bool {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(6), palette.segmented_bg);

    let inner = rect.shrink(2.0);
    let segment_width = inner.width() / 3.0;
    let mut changed = false;

    for index in 0..labels.len() {
        let segment = egui::Rect::from_min_size(
            egui::pos2(inner.left() + index as f32 * segment_width, inner.top()),
            Vec2::new(segment_width, inner.height()),
        );
        let response = ui
            .interact(
                segment,
                ui.scope_id().with(("encoding-segment", index)),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if response.clicked() && *value != index {
            *value = index;
            changed = true;
        }
        if response.hovered() && *value != index {
            ui.painter().rect_filled(
                segment.shrink(1.0),
                CornerRadius::same(5),
                palette.segmented_hover,
            );
        }
    }

    let active_rect = egui::Rect::from_min_size(
        egui::pos2(inner.left() + *value as f32 * segment_width, inner.top()),
        Vec2::new(segment_width, inner.height()),
    );
    ui.painter().rect_filled(
        active_rect.shrink(1.0),
        CornerRadius::same(5),
        palette.segmented_active,
    );

    for (index, label) in labels.iter().enumerate() {
        let center = egui::pos2(
            inner.left() + (index as f32 + 0.5) * segment_width,
            inner.center().y,
        );
        let color = if *value == index {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        ui.painter().text(
            center,
            Align2::CENTER_CENTER,
            *label,
            FontId::proportional(12.0),
            color,
        );
    }

    changed
}

fn icon_button(ui: &mut egui::Ui, palette: &Palette, kind: IconKind) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let fill = if response.is_pointer_button_down_on() || response.clicked() {
        palette.segmented_active
    } else if response.hovered() {
        palette.surface_hover
    } else {
        palette.surface
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, palette.input_border),
        egui::StrokeKind::Inside,
    );

    let center = rect.center();
    let stroke = Stroke::new(1.5, palette.text_secondary);
    match kind {
        IconKind::Back => {
            ui.painter().line_segment(
                [
                    egui::pos2(center.x + 4.0, center.y),
                    egui::pos2(center.x - 4.0, center.y),
                ],
                stroke,
            );
            ui.painter().line_segment(
                [
                    egui::pos2(center.x - 4.0, center.y),
                    egui::pos2(center.x - 0.5, center.y - 3.5),
                ],
                stroke,
            );
            ui.painter().line_segment(
                [
                    egui::pos2(center.x - 4.0, center.y),
                    egui::pos2(center.x - 0.5, center.y + 3.5),
                ],
                stroke,
            );
        }
        IconKind::Gear => {
            ui.painter().circle_stroke(center, 5.0, stroke);
            for index in 0..8 {
                let angle = index as f32 * std::f32::consts::TAU / 8.0;
                let direction = egui::vec2(angle.cos(), angle.sin());
                ui.painter()
                    .line_segment([center + direction * 7.0, center + direction * 9.0], stroke);
            }
            ui.painter()
                .circle_filled(center, 1.4, palette.text_secondary);
        }
    }

    response
}

fn settings_toggle_card(
    ui: &mut egui::Ui,
    palette: &Palette,
    enabled: bool,
    title: &str,
    description: &str,
    value: &mut bool,
) -> bool {
    let mut changed = false;
    card(ui, palette, |ui| {
        ui.horizontal(|ui| {
            let text_width = (ui.available_width() - 56.0).max(120.0);
            ui.vertical(|ui| {
                ui.set_max_width(text_width);
                ui.label(RichText::new(title).size(13.0).color(if enabled {
                    palette.text_primary
                } else {
                    palette.text_disabled
                }));
                ui.add_space(1.0);
                ui.label(RichText::new(description).size(11.0).color(if enabled {
                    palette.text_tertiary
                } else {
                    palette.text_disabled
                }));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if toggle_switch(ui, value, palette, enabled) {
                    changed = true;
                }
            });
        });
    });
    changed
}

fn appearance_card(
    ui: &mut egui::Ui,
    palette: &Palette,
    enabled: bool,
    theme_mode: &mut String,
    language_mode: &mut String,
    text: &AppText,
) -> bool {
    let mut changed = false;
    card(ui, palette, |ui| {
        ui.label(RichText::new(text.appearance).size(13.0).color(if enabled {
            palette.text_primary
        } else {
            palette.text_disabled
        }));
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            ui.label(RichText::new(text.theme).size(11.0).color(if enabled {
                palette.text_tertiary
            } else {
                palette.text_disabled
            }));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    let selected = theme_label(text, theme_mode);
                    egui::ComboBox::from_id_salt("theme-mode")
                        .width(160.0)
                        .selected_text(RichText::new(selected).size(12.0))
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_value(
                                    theme_mode,
                                    "System".to_owned(),
                                    text.windows_default,
                                )
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .selectable_value(theme_mode, "Light".to_owned(), text.light)
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .selectable_value(theme_mode, "Dark".to_owned(), text.dark)
                                .changed()
                            {
                                changed = true;
                            }
                        });
                });
            });
        });

        ui.horizontal(|ui| {
            ui.label(RichText::new(text.language).size(11.0).color(if enabled {
                palette.text_tertiary
            } else {
                palette.text_disabled
            }));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    let selected = language_label(text, language_mode);
                    egui::ComboBox::from_id_salt("language-mode")
                        .width(160.0)
                        .selected_text(RichText::new(selected).size(12.0))
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_value(
                                    language_mode,
                                    "System".to_owned(),
                                    text.windows_default,
                                )
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .selectable_value(language_mode, "en-US".to_owned(), "English")
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .selectable_value(language_mode, "zh-CN".to_owned(), "简体中文")
                                .changed()
                            {
                                changed = true;
                            }
                            if ui
                                .selectable_value(language_mode, "zh-HK".to_owned(), "繁體中文")
                                .changed()
                            {
                                changed = true;
                            }
                        });
                });
            });
        });
    });
    changed
}

fn theme_label<'a>(text: &'a AppText, mode: &str) -> &'a str {
    match mode {
        "Light" => text.light,
        "Dark" => text.dark,
        _ => text.windows_default,
    }
}

fn language_label<'a>(text: &'a AppText, mode: &str) -> &'a str {
    match mode {
        "en-US" => "English",
        "zh-CN" => "简体中文",
        "zh-HK" => "繁體中文",
        _ => text.windows_default,
    }
}
