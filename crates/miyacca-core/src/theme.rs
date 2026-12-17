use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
    Transparent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutDirection {
    Columns,
    Rows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutDensity {
    Compact,
    Normal,
    Spacious,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PanelId {
    StatusBar,
    RawVsCalibrated,
    PolarDiff,
    QuickPresets,
    AppRulesSummary,
}

impl PanelId {
    pub const ALL: [Self; 5] = [
        Self::StatusBar,
        Self::RawVsCalibrated,
        Self::PolarDiff,
        Self::QuickPresets,
        Self::AppRulesSummary,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::StatusBar => "Status & Backend",
            Self::RawVsCalibrated => "Raw vs Calibrated",
            Self::PolarDiff => "Surface Polar Radar",
            Self::QuickPresets => "Calibrations <-> Styles",
            Self::AppRulesSummary => "App Rules",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeColors {
    pub bg_primary: String,
    pub bg_surface: String,
    pub bg_panel: String,
    pub border: String,
    pub text_primary: String,
    pub text_muted: String,
    pub accent_main: String,
    pub accent_warn: String,
    pub window_alpha: f32,
    pub panel_alpha: f32,
    #[serde(default)]
    pub background_image_path: Option<String>,
    #[serde(default = "default_bg_image_opacity")]
    pub background_image_opacity: f32,
}

fn default_bg_image_opacity() -> f32 {
    0.35
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeTypography {
    pub font_size_base: f32,
    pub font_size_heading: f32,
    pub font_size_small: f32,
    pub font_size_mono: f32,
    #[serde(default)]
    pub font_family_primary: Option<String>,
    #[serde(default)]
    pub font_family_secondary: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeGeometry {
    pub corner_radius: u8,
    pub border_width: f32,
    pub panel_padding: i8,
    pub item_spacing: f32,
    pub window_decorations: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeLayout {
    pub direction: LayoutDirection,
    pub column_weights: Vec<f32>,
    pub density: LayoutDensity,
    pub panel_order: Vec<PanelId>,
    pub hidden_panels: Vec<PanelId>,
    pub show_captions: bool,
    pub window_size: [f32; 2],
}

/// Complete JSON-configurable styling, typography, geometry, and panel layout preset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiThemePreset {
    pub name: String,
    pub mode: ThemeMode,
    pub colors: ThemeColors,
    pub typography: ThemeTypography,
    pub geometry: ThemeGeometry,
    pub layout: ThemeLayout,
}

impl Default for UiThemePreset {
    fn default() -> Self {
        Self::dark()
    }
}

impl UiThemePreset {
    pub fn dark() -> Self {
        Self {
            name: "Monochrome Dark".to_string(),
            mode: ThemeMode::Dark,
            colors: ThemeColors {
                bg_primary: "#0E0E10".to_string(),
                bg_surface: "#16161A".to_string(),
                bg_panel: "#1F1F24".to_string(),
                border: "#2E2E36".to_string(),
                text_primary: "#F2F2F5".to_string(),
                text_muted: "#8E8E98".to_string(),
                accent_main: "#5CE1E6".to_string(),
                accent_warn: "#F59E0B".to_string(),
                window_alpha: 1.0,
                panel_alpha: 1.0,
                background_image_path: None,
                background_image_opacity: 0.35,
            },
            typography: default_typography(),
            geometry: default_geometry(true),
            layout: default_layout(),
        }
    }

    pub fn light() -> Self {
        Self {
            name: "Monochrome Light".to_string(),
            mode: ThemeMode::Light,
            colors: ThemeColors {
                bg_primary: "#F6F6F7".to_string(),
                bg_surface: "#FFFFFF".to_string(),
                bg_panel: "#EFEFF2".to_string(),
                border: "#D8D8DF".to_string(),
                text_primary: "#141418".to_string(),
                text_muted: "#686874".to_string(),
                accent_main: "#0F766E".to_string(),
                accent_warn: "#D97706".to_string(),
                window_alpha: 1.0,
                panel_alpha: 1.0,
                background_image_path: None,
                background_image_opacity: 0.35,
            },
            typography: default_typography(),
            geometry: default_geometry(true),
            layout: default_layout(),
        }
    }

    pub fn transparent() -> Self {
        Self {
            name: "Monochrome Glass".to_string(),
            mode: ThemeMode::Transparent,
            colors: ThemeColors {
                bg_primary: "#0E0E12".to_string(),
                bg_surface: "#141419".to_string(),
                bg_panel: "#1B1B22".to_string(),
                border: "#484856".to_string(),
                text_primary: "#F4F4F7".to_string(),
                text_muted: "#A0A0AC".to_string(),
                accent_main: "#5CE1E6".to_string(),
                accent_warn: "#F59E0B".to_string(),
                window_alpha: 0.28,
                panel_alpha: 0.72,
                background_image_path: None,
                background_image_opacity: 0.35,
            },
            typography: default_typography(),
            geometry: default_geometry(true),
            layout: default_layout(),
        }
    }

    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
            ThemeMode::Transparent => Self::transparent(),
        }
    }

    /// Clamps numeric fields and ensures panel_order contains valid unique panels.
    pub fn sanitized(mut self) -> Self {
        self.colors.window_alpha = self.colors.window_alpha.clamp(0.0, 1.0);
        self.colors.panel_alpha = self.colors.panel_alpha.clamp(0.15, 1.0);
        self.colors.background_image_opacity = self.colors.background_image_opacity.clamp(0.0, 1.0);
        self.typography.font_size_base = self.typography.font_size_base.clamp(10.0, 26.0);
        self.typography.font_size_heading = self.typography.font_size_heading.clamp(12.0, 34.0);
        self.typography.font_size_small = self.typography.font_size_small.clamp(8.0, 20.0);
        self.typography.font_size_mono = self.typography.font_size_mono.clamp(9.0, 24.0);
        self.geometry.corner_radius = self.geometry.corner_radius.min(32);
        self.geometry.border_width = self.geometry.border_width.clamp(0.0, 4.0);
        self.geometry.panel_padding = self.geometry.panel_padding.clamp(2, 32);
        self.geometry.item_spacing = self.geometry.item_spacing.clamp(2.0, 28.0);
        self.layout.window_size[0] = self.layout.window_size[0].clamp(560.0, 2400.0);
        self.layout.window_size[1] = self.layout.window_size[1].clamp(400.0, 1600.0);

        if self.layout.column_weights.len() < 2 {
            self.layout.column_weights = vec![0.5, 0.5];
        } else {
            for w in &mut self.layout.column_weights {
                *w = w.clamp(0.15, 0.85);
            }
        }

        let mut deduped = Vec::new();
        for p in &self.layout.panel_order {
            if !deduped.contains(p) {
                deduped.push(*p);
            }
        }
        for p in PanelId::ALL {
            if !deduped.contains(&p) {
                deduped.push(p);
            }
        }
        self.layout.panel_order = deduped;
        self
    }

    pub fn to_pretty_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let parsed: Self = serde_json::from_str(json)?;
        Ok(parsed.sanitized())
    }
}

/// Parses `#RRGGBB` or `#RRGGBBAA` into `[r, g, b, a]`.
pub fn parse_hex_rgba(hex: &str) -> Option<[u8; 4]> {
    let trimmed = hex.trim().strip_prefix('#')?;
    match trimmed.len() {
        6 => {
            let r = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
            let g = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
            let b = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
            Some([r, g, b, 255])
        }
        8 => {
            let r = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
            let g = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
            let b = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
            let a = u8::from_str_radix(&trimmed[6..8], 16).ok()?;
            Some([r, g, b, a])
        }
        _ => None,
    }
}

pub fn format_hex_rgb(rgba: [u8; 4]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgba[0], rgba[1], rgba[2])
}

fn default_typography() -> ThemeTypography {
    ThemeTypography {
        font_size_base: 13.5,
        font_size_heading: 17.0,
        font_size_small: 11.5,
        font_size_mono: 12.5,
        font_family_primary: None,
        font_family_secondary: None,
    }
}

fn default_geometry(window_decorations: bool) -> ThemeGeometry {
    ThemeGeometry {
        corner_radius: 8,
        border_width: 1.0,
        panel_padding: 12,
        item_spacing: 8.0,
        window_decorations,
    }
}

fn default_layout() -> ThemeLayout {
    ThemeLayout {
        direction: LayoutDirection::Columns,
        column_weights: vec![0.48, 0.52],
        density: LayoutDensity::Normal,
        panel_order: PanelId::ALL.to_vec(),
        hidden_panels: Vec::new(),
        show_captions: true,
        window_size: [880.0, 600.0],
    }
}
