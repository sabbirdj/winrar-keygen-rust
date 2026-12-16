use egui::{Color32, CornerRadius, Stroke, Visuals};

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub window_bg: Color32,
    pub card_bg: Color32,
    pub divider: Color32,
    pub segmented_bg: Color32,
    pub segmented_active: Color32,
    pub segmented_hover: Color32,
    pub input_bg: Color32,
    pub input_border: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub output_bg: Color32,
    pub output_border: Color32,
    pub warning_fg: Color32,
    pub warning_bg: Color32,
    pub warning_border: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_tertiary: Color32,
    pub text_disabled: Color32,
    pub error: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            dark,
            window_bg: Color32::from_rgb(0x20, 0x20, 0x20),
            card_bg: Color32::from_rgb(0x16, 0x16, 0x16),
            divider: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x0F),
            segmented_bg: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x18),
            segmented_active: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x1F),
            segmented_hover: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x14),
            input_bg: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x20),
            input_border: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x1A),
            surface: Color32::from_rgba_unmultiplied(0x2A, 0x2A, 0x2A, 0xCC),
            surface_hover: Color32::from_rgba_unmultiplied(0x3C, 0x3C, 0x3C, 0xCC),
            accent: Color32::from_rgb(0xE7, 0x7C, 0x35),
            accent_hover: Color32::from_rgb(0xF0, 0x8A, 0x42),
            output_bg: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x33),
            output_border: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x0F),
            warning_fg: Color32::from_rgb(0xE8, 0xA7, 0x30),
            warning_bg: Color32::from_rgb(0x33, 0x2B, 0x00),
            warning_border: Color32::from_rgba_unmultiplied(0xE8, 0xA7, 0x30, 0x50),
            text_primary: Color32::from_rgb(0xFB, 0xFB, 0xFB),
            text_secondary: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0xC0),
            text_tertiary: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x99),
            text_disabled: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x59),
            error: Color32::from_rgb(0xFF, 0x6B, 0x6B),
        }
    } else {
        Palette {
            dark,
            window_bg: Color32::from_rgb(0xF3, 0xF3, 0xF3),
            card_bg: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x08),
            divider: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x0D),
            segmented_bg: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x0A),
            segmented_active: Color32::WHITE,
            segmented_hover: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x0A),
            input_bg: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x8C),
            input_border: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x14),
            surface: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0xA6),
            surface_hover: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0xD9),
            accent: Color32::from_rgb(0xC8, 0x66, 0x1E),
            accent_hover: Color32::from_rgb(0xB5, 0x5B, 0x18),
            output_bg: Color32::from_rgba_unmultiplied(0xF9, 0xF9, 0xF9, 0xB3),
            output_border: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x0F),
            warning_fg: Color32::from_rgb(0xB8, 0x86, 0x0B),
            warning_bg: Color32::from_rgb(0xFF, 0xF8, 0xE1),
            warning_border: Color32::from_rgba_unmultiplied(0xB8, 0x86, 0x0B, 0x40),
            text_primary: Color32::from_rgb(0x1A, 0x1A, 0x1A),
            text_secondary: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0xB3),
            text_tertiary: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x80),
            text_disabled: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x4D),
            error: Color32::from_rgb(0xC4, 0x2B, 0x1C),
        }
    }
}

pub fn visuals(dark: bool) -> Visuals {
    let p = palette(dark);
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = p.window_bg;
    visuals.window_fill = p.window_bg;
    visuals.extreme_bg_color = p.input_bg;
    visuals.text_edit_bg_color = Some(p.input_bg);
    visuals.selection.bg_fill =
        Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 0x66);
    visuals.selection.stroke = Stroke::new(1.0, p.text_primary);
    visuals.hyperlink_color = p.accent;
    visuals.warn_fg_color = p.warning_fg;
    visuals.error_fg_color = p.error;
    visuals.button_frame = true;
    visuals.weak_text_alpha = 0.75;
    visuals.window_corner_radius = CornerRadius::same(8);

    visuals.widgets.noninteractive.bg_fill = p.card_bg;
    visuals.widgets.noninteractive.weak_bg_fill = p.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.divider);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(6);
    }

    visuals.widgets.inactive.bg_fill = p.input_bg;
    visuals.widgets.inactive.weak_bg_fill = p.input_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.input_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.input_border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_primary);

    visuals.widgets.active.bg_fill = p.segmented_active;
    visuals.widgets.active.weak_bg_fill = p.segmented_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.text_primary);

    visuals.widgets.open.bg_fill = p.surface;
    visuals.widgets.open.weak_bg_fill = p.surface;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, p.input_border);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, p.text_primary);

    visuals
}
