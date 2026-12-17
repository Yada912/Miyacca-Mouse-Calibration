use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin,
    Pos2, Rect, Stroke, TextStyle, Visuals,
};
use miyacca_core::{format_hex_rgb, parse_hex_rgba, LayoutDensity, ThemeMode, UiThemePreset};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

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

pub fn color_edit_hex(ui: &mut egui::Ui, label: &str, hex_value: &mut String, help: &str) -> bool {
    let parsed = parse_hex_rgba(hex_value).unwrap_or([128, 128, 128, 255]);
    let mut c = Color32::from_rgb(parsed[0], parsed[1], parsed[2]);
    let mut changed = false;
    ui.horizontal(|ui| {
        if ui
            .color_edit_button_srgba(&mut c)
            .on_hover_text(help)
            .changed()
        {
            *hex_value = format_hex_rgb([c.r(), c.g(), c.b(), 255]);
            changed = true;
        }
        ui.label(label).on_hover_text(help);
    });
    changed
}

/// Discovers installed TrueType/OpenType font files on Windows for custom UI typography.
pub fn discover_system_fonts() -> Vec<(String, PathBuf)> {
    let mut dirs = vec![PathBuf::from(r"C:\Windows\Fonts")];
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(
            PathBuf::from(local)
                .join("Microsoft")
                .join("Windows")
                .join("Fonts"),
        );
    }

    let mut found: BTreeMap<String, PathBuf> = BTreeMap::new();
    for dir in dirs {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                    if ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf") {
                        if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                            found.entry(stem.to_string()).or_insert(p);
                        }
                    }
                }
            }
        }
    }
    found.into_iter().collect()
}

/// Tracks and applies custom primary (Proportional) and secondary (Monospace) font files.
#[derive(Default)]
pub struct FontManager {
    last_primary: Option<String>,
    last_secondary: Option<String>,
    initialized: bool,
}

impl FontManager {
    pub fn sync(
        &mut self,
        ctx: &egui::Context,
        theme: &UiThemePreset,
        system_fonts: &[(String, PathBuf)],
    ) {
        let p_req = theme.typography.font_family_primary.clone();
        let s_req = theme.typography.font_family_secondary.clone();
        if self.initialized && self.last_primary == p_req && self.last_secondary == s_req {
            return;
        }
        self.initialized = true;
        self.last_primary = p_req.clone();
        self.last_secondary = s_req.clone();

        let mut defs = FontDefinitions::default();
        if let Some(spec) = p_req.as_deref().filter(|s| !s.trim().is_empty()) {
            if let Some(bytes) = resolve_font_bytes(spec, system_fonts) {
                defs.font_data.insert(
                    "miyacca_primary".to_string(),
                    Arc::new(FontData::from_owned(bytes)),
                );
                defs.families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, "miyacca_primary".to_string());
            }
        }
        if let Some(spec) = s_req.as_deref().filter(|s| !s.trim().is_empty()) {
            if let Some(bytes) = resolve_font_bytes(spec, system_fonts) {
                defs.font_data.insert(
                    "miyacca_secondary".to_string(),
                    Arc::new(FontData::from_owned(bytes)),
                );
                defs.families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .insert(0, "miyacca_secondary".to_string());
            }
        }
        ctx.set_fonts(defs);
    }
}

fn resolve_font_bytes(spec: &str, system_fonts: &[(String, PathBuf)]) -> Option<Vec<u8>> {
    let direct = Path::new(spec);
    if direct.is_file() {
        return std::fs::read(direct).ok();
    }
    if let Some((_, p)) = system_fonts
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(spec))
    {
        return std::fs::read(p).ok();
    }
    None
}

/// Caches the user's custom background image as an egui texture.
#[derive(Default)]
pub struct BgImageCache {
    last_path: Option<String>,
    pub texture: Option<egui::TextureHandle>,
    pub last_error: Option<String>,
}

impl BgImageCache {
    pub fn sync(&mut self, ctx: &egui::Context, path_opt: Option<&str>) {
        let normalized = path_opt
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        if self.last_path == normalized {
            return;
        }
        self.last_path = normalized.clone();
        self.texture = None;
        self.last_error = None;

        if let Some(p) = normalized {
            match image::open(&p) {
                Ok(img) => {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    self.texture = Some(ctx.load_texture(
                        "miyacca_bg_image",
                        color_img,
                        egui::TextureOptions::LINEAR,
                    ));
                }
                Err(e) => {
                    self.last_error = Some(format!("Background image failed to load: {e}"));
                }
            }
        }
    }
}

pub fn paint_background_image(
    painter: &egui::Painter,
    rect: Rect,
    tex: &egui::TextureHandle,
    opacity: f32,
    window_alpha: f32,
    mode: ThemeMode,
) {
    let eff_alpha = match mode {
        ThemeMode::Transparent => (opacity * window_alpha.max(0.25)).clamp(0.0, 1.0),
        ThemeMode::Dark | ThemeMode::Light => opacity.clamp(0.0, 1.0),
    };
    if eff_alpha <= 0.01 {
        return;
    }

    let tex_size = tex.size_vec2();
    if tex_size.x <= 0.0 || tex_size.y <= 0.0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }

    // Cover-crop UV mapping so image fills viewport cleanly without distortion.
    let rect_aspect = rect.width() / rect.height();
    let tex_aspect = tex_size.x / tex_size.y;
    let uv = if tex_aspect > rect_aspect {
        let w = rect_aspect / tex_aspect;
        let x0 = (1.0 - w) * 0.5;
        Rect::from_min_max(Pos2::new(x0, 0.0), Pos2::new(x0 + w, 1.0))
    } else {
        let h = tex_aspect / rect_aspect;
        let y0 = (1.0 - h) * 0.5;
        Rect::from_min_max(Pos2::new(0.0, y0), Pos2::new(1.0, y0 + h))
    };

    let tint = Color32::from_rgba_unmultiplied(255, 255, 255, (eff_alpha * 255.0).round() as u8);
    painter.image(tex.id(), rect, uv, tint);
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

    // Show hover explanations immediately across the entire app.
    style.interaction.tooltip_delay = 0.0;
    style.interaction.show_tooltips_only_when_still = false;
    style.interaction.tooltip_grace_time = 0.0;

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

pub fn root_frame(theme: &UiThemePreset, pal: &Palette, has_bg_image: bool) -> Frame {
    let fill = if has_bg_image {
        Color32::from_rgba_unmultiplied(
            pal.bg_primary.r(),
            pal.bg_primary.g(),
            pal.bg_primary.b(),
            match theme.mode {
                ThemeMode::Transparent => (theme.colors.window_alpha * 140.0).round() as u8,
                ThemeMode::Dark | ThemeMode::Light => {
                    ((1.0 - theme.colors.background_image_opacity * 0.65) * 255.0).round() as u8
                }
            },
        )
    } else {
        match theme.mode {
            ThemeMode::Transparent => pal.bg_primary,
            ThemeMode::Dark | ThemeMode::Light => {
                Color32::from_rgb(pal.bg_primary.r(), pal.bg_primary.g(), pal.bg_primary.b())
            }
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
