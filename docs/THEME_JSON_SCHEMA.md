# UI Style & Layout JSON Schema

Every color, transparency level, font size, spacing value, corner radius, and panel layout in Miyacca can be edited live or imported/exported as JSON (`presets/themes/*.json`).

## Example (`presets/themes/dark.json`)

```json
{
  "name": "Monochrome Dark",
  "mode": "Dark",
  "colors": {
    "bg_primary": "#0E0E10",
    "bg_surface": "#16161A",
    "bg_panel": "#1F1F24",
    "border": "#2E2E36",
    "text_primary": "#F2F2F5",
    "text_muted": "#8E8E98",
    "accent_main": "#5CE1E6",
    "accent_warn": "#F59E0B",
    "window_alpha": 1.0,
    "panel_alpha": 1.0
  },
  "typography": {
    "font_size_base": 13.5,
    "font_size_heading": 17.0,
    "font_size_small": 11.5,
    "font_size_mono": 12.5
  },
  "geometry": {
    "corner_radius": 8,
    "border_width": 1.0,
    "panel_padding": 12,
    "item_spacing": 8.0,
    "window_decorations": true
  },
  "layout": {
    "direction": "Columns",
    "column_weights": [0.48, 0.52],
    "density": "Normal",
    "panel_order": ["StatusBar", "RawVsCalibrated", "PolarDiff", "QuickPresets", "AppRulesSummary"],
    "hidden_panels": [],
    "show_captions": true,
    "window_size": [880.0, 600.0]
  }
}
```

## Field Reference

- `mode`: `"Dark"` | `"Light"` | `"Transparent"`
- `colors`: Any `#RRGGBB` or `#RRGGBBAA` hex value; `window_alpha` (`0.0..=1.0`), `panel_alpha` (`0.15..=1.0`), optional `background_image_path` (`.png`/`.jpg`/`.webp`), and `background_image_opacity` (`0.0..=1.0`).
- `typography`: Font sizes in logical points (`base`, `heading`, `small`, `mono`) plus optional `font_family_primary` and `font_family_secondary` (Windows font stem or `.ttf`/`.otf` path).
- `geometry`: `corner_radius` (`0..=32`), `border_width` (`0.0..=4.0`), `panel_padding` (`2..=32`), `item_spacing` (`2.0..=28.0`), `window_decorations` (`true`/`false` for borderless glass).
- `layout.direction`: `"Columns"` (2-column split using `column_weights[0]`) or `"Rows"` (single vertical stack).
- `layout.density`: `"Compact"` | `"Normal"` | `"Spacious"`.
- `layout.panel_order` / `hidden_panels`: Reorder or hide any of `"StatusBar"`, `"RawVsCalibrated"`, `"PolarDiff"`, `"QuickPresets"`, `"AppRulesSummary"`.
