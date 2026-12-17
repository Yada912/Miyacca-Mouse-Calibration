use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Stroke, TextStyle, Visuals,
};
use miyacca_core::{format_hex_rgb, parse_hex_rgba, LayoutDensity, ThemeMode, UiThemePreset};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_primary: Color32,
    pub bg_surface: Color32,
    pub bg_panel: Color32,
    pub border: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent_main: Color32,
    pub accent_warn: Color32,
}

impl Palette {
    pub fn from_theme(theme: &UiThemePreset) -> Self {
        let win_a = (theme.colors.window_alpha * 255.0).round() as u8;
        let pan_a = (theme.colors.panel_alpha * 255.0).round() as u8;
        Self {
            bg_primary: hex_to_color(
                &theme.colors.bg_primary,
                Color32::from_rgb(14, 14, 16),
                win_a,
            ),
            bg_surface: hex_to_color(
                &theme.colors.bg_surface,
                Color32::from_rgb(22, 22, 26),
                pan_a,
            ),
            bg_panel: hex_to_color(&theme.colors.bg_panel, Color32::from_rgb(31, 31, 36), pan_a),
            border: hex_to_color(&theme.colors.border, Color32::from_rgb(46, 46, 54), 255),
            text_primary: hex_to_color(
                &theme.colors.text_primary,
                Color32::from_rgb(242, 242, 245),
                255,
            ),
            text_muted: hex_to_color(
                &theme.colors.text_muted,
                Color32::from_rgb(142, 142, 152),
                255,
            ),
            accent_main: hex_to_color(
                &theme.colors.accent_main,
                Color32::from_rgb(92, 225, 230),
                255,
            ),
            accent_warn: hex_to_color(
                &theme.colors.accent_warn,
                Color32::from_rgb(245, 158, 11),
                255,
            ),
        }
    }
}

pub fn hex_to_color(hex: &str, fallback: Color32, alpha_override: u8) -> Color32 {
    if let Some([r, g, b, a]) = parse_hex_rgba(hex) {
        let final_a = if a < 255 { a } else { alpha_override };
        Color32::from_rgba_unmultiplied(r, g, b, final_a)
    } else {
        fallback
    }
}

pub fn color_edit_hex(ui: &mut egui::Ui, label: &str, hex_value: &mut String) -> bool {
    let parsed = parse_hex_rgba(hex_value).unwrap_or([128, 128, 128, 255]);
    let mut c = Color32::from_rgb(parsed[0], parsed[1], parsed[2]);
    let mut changed = false;
    ui.horizontal(|ui| {
        if ui.color_edit_button_srgba(&mut c).changed() {
            *hex_value = format_hex_rgb([c.r(), c.g(), c.b(), 255]);
            changed = true;
        }
        ui.label(label);
    });
    changed
}

pub fn apply_theme_to_ctx(theme: &UiThemePreset, ctx: &egui::Context) -> Palette {
    let pal = Palette::from_theme(theme);
    let mut visuals = match theme.mode {
        ThemeMode::Light => Visuals::light(),
        ThemeMode::Dark | ThemeMode::Transparent => Visuals::dark(),
    };

    let radius = CornerRadius::same(theme.geometry.corner_radius);
    let border_stroke = Stroke::new(theme.geometry.border_width, pal.border);

    visuals.window_fill = pal.bg_surface;
    visuals.panel_fill = pal.bg_primary;
    visuals.extreme_bg_color = pal.bg_panel;
    visuals.faint_bg_color = pal.bg_surface;
    visuals.window_corner_radius = radius;
    visuals.window_stroke = border_stroke;
    visuals.override_text_color = Some(pal.text_primary);
    visuals.selection.bg_fill = pal.accent_main.gamma_multiply(0.32);
    visuals.selection.stroke = Stroke::new(1.2_f32, pal.accent_main);
    visuals.warn_fg_color = pal.accent_warn;

    visuals.widgets.noninteractive.bg_fill = pal.bg_panel;
    visuals.widgets.noninteractive.weak_bg_fill = pal.bg_surface;
    visuals.widgets.noninteractive.bg_stroke = border_stroke;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.noninteractive.corner_radius = radius;

    visuals.widgets.inactive.bg_fill = pal.bg_panel;
    visuals.widgets.inactive.weak_bg_fill = pal.bg_panel;
    visuals.widgets.inactive.bg_stroke = border_stroke;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.inactive.corner_radius = radius;

    visuals.widgets.hovered.bg_fill = pal.bg_panel;
    visuals.widgets.hovered.weak_bg_fill = pal.bg_panel;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, pal.accent_main);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.2_f32, pal.text_primary);
    visuals.widgets.hovered.corner_radius = radius;

    visuals.widgets.active.bg_fill = pal.accent_main.gamma_multiply(0.25);
    visuals.widgets.active.weak_bg_fill = pal.accent_main.gamma_multiply(0.25);
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, pal.accent_main);
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, pal.text_primary);
    visuals.widgets.active.corner_radius = radius;

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;

    let density_mult = match theme.layout.density {
        LayoutDensity::Compact => 0.72,
        LayoutDensity::Normal => 1.0,
        LayoutDensity::Spacious => 1.35,
    };
    let s = theme.geometry.item_spacing * density_mult;
    style.spacing.item_spacing = egui::vec2(s, s * 0.85);
    style.spacing.button_padding = egui::vec2(10.0 * density_mult, 5.0 * density_mult);

    style.text_styles.insert(
        TextStyle::Body,
        FontId::proportional(theme.typography.font_size_base),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::proportional(theme.typography.font_size_base),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::proportional(theme.typography.font_size_heading),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::proportional(theme.typography.font_size_small),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::monospace(theme.typography.font_size_mono),
    );

    ctx.set_style(style);
    pal
}

pub fn panel_frame(theme: &UiThemePreset, pal: &Palette) -> Frame {
    let pad = match theme.layout.density {
        LayoutDensity::Compact => (theme.geometry.panel_padding as f32 * 0.75) as i8,
        LayoutDensity::Normal => theme.geometry.panel_padding,
        LayoutDensity::Spacious => ((theme.geometry.panel_padding as f32 * 1.3).min(32.0)) as i8,
    };
    Frame {
        fill: pal.bg_surface,
        corner_radius: CornerRadius::same(theme.geometry.corner_radius),
        stroke: Stroke::new(theme.geometry.border_width, pal.border),
        inner_margin: Margin::same(pad),
        ..Default::default()
    }
}

pub fn root_frame(theme: &UiThemePreset, pal: &Palette) -> Frame {
    let fill = match theme.mode {
        ThemeMode::Transparent => pal.bg_primary,
        ThemeMode::Dark | ThemeMode::Light => {
            Color32::from_rgb(pal.bg_primary.r(), pal.bg_primary.g(), pal.bg_primary.b())
        }
    };
    Frame {
        fill,
        corner_radius: if theme.geometry.window_decorations {
            CornerRadius::ZERO
        } else {
            CornerRadius::same(theme.geometry.corner_radius)
        },
        stroke: if theme.geometry.window_decorations {
            Stroke::NONE
        } else {
            Stroke::new(theme.geometry.border_width, pal.border)
        },
        inner_margin: Margin::same(10),
        ..Default::default()
    }
}
