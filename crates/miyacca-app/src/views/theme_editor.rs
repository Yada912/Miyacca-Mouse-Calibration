use crate::style::{color_edit_hex, panel_frame, Palette};
use eframe::egui::{self, RichText};
use miyacca_core::{LayoutDensity, LayoutDirection, PanelId, ThemeMode, UiThemePreset};
use std::path::PathBuf;

#[derive(Default)]
pub struct ThemeEditorState {
    pub status_msg: String,
    pub font_filter: String,
}

pub fn render_theme_editor(
    ui: &mut egui::Ui,
    theme: &mut UiThemePreset,
    system_fonts: &[(String, PathBuf)],
    state: &mut ThemeEditorState,
    pal: &Palette,
) -> bool {
    let mut changed = false;
    let frame_theme = theme.clone();

    panel_frame(&frame_theme, pal).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("App Styling").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button("Export Style JSON")
                    .on_hover_text("Save your entire UI colors, typography, background image, and layout as a JSON preset.")
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("miyacca_theme.json")
                        .add_filter("JSON", &["json"])
                        .save_file()
                    {
                        match theme.to_pretty_json() {
                            Ok(json) => {
                                let _ = std::fs::write(path, json);
                                state.status_msg = "App styling JSON exported.".to_string();
                            }
                            Err(e) => state.status_msg = format!("Export failed: {e}"),
                        }
                    }
                }
                if ui
                    .button("Import Style JSON")
                    .on_hover_text("Load an App Styling JSON theme preset.")
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .pick_file()
                    {
                        match std::fs::read_to_string(&path).and_then(|s| {
                            UiThemePreset::from_json(&s).map_err(|e| {
                                std::io::Error::new(std::io::ErrorKind::InvalidData, e)
                            })
                        }) {
                            Ok(loaded) => {
                                *theme = loaded;
                                changed = true;
                                state.status_msg = "App styling JSON imported.".to_string();
                            }
                            Err(e) => state.status_msg = format!("Invalid JSON: {e}"),
                        }
                    }
                }
            });
        });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.small("Appearance Mode:");
            for (mode, lbl, tip) in [
                (ThemeMode::Dark, "Dark", "Low-glare matte charcoal monochrome palette."),
                (ThemeMode::Light, "Light", "Clean bright monochrome daylight theme."),
                (ThemeMode::Transparent, "Transparent", "Translucent acrylic-like overlay window over desktop content."),
            ] {
                if ui.selectable_label(theme.mode == mode, lbl).on_hover_text(tip).clicked() {
                    *theme = UiThemePreset::for_mode(mode);
                    changed = true;
                }
            }
        });

        ui.separator();
        ui.columns(2, |cols| {
            cols[0].vertical(|ui| {
                ui.label(RichText::new("Colors, Background & Transparency").strong());
                changed |= color_edit_hex(ui, "Background Primary", &mut theme.colors.bg_primary, "Outer viewport background color.");
                changed |= color_edit_hex(ui, "Surface Card", &mut theme.colors.bg_surface, "Card and container background color.");
                changed |= color_edit_hex(ui, "Inner Panel", &mut theme.colors.bg_panel, "Button, arena, and recessed panel background color.");
                changed |= color_edit_hex(ui, "Border", &mut theme.colors.border, "Hairline borders separating cards and panels.");
                changed |= color_edit_hex(ui, "Text Primary", &mut theme.colors.text_primary, "Primary readable foreground text color.");
                changed |= color_edit_hex(ui, "Text Muted", &mut theme.colors.text_muted, "Secondary helper captions and subtle axis labels.");
                changed |= color_edit_hex(ui, "Main Accent", &mut theme.colors.accent_main, "Primary accent highlighting active profiles, net calibrated curve & actions.");
                changed |= color_edit_hex(ui, "Warning Accent", &mut theme.colors.accent_warn, "Warning accent highlighting raw surface drag, pauses & Kill-Switch states.");

                changed |= ui
                    .add(
                        egui::Slider::new(&mut theme.colors.window_alpha, 0.0..=1.0)
                            .text("Window Alpha"),
                    )
                    .on_hover_text("Controls outer viewport opacity (especially noticeable in Transparent mode or behind background images).")
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut theme.colors.panel_alpha, 0.2..=1.0)
                            .text("Panel Alpha"),
                    )
                    .on_hover_text("Controls card and inner panel translucency over custom backgrounds.")
                    .changed();

                ui.add_space(6.0);
                ui.label(RichText::new("Background Image").strong());
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button("Choose Image")
                        .on_hover_text("Pick a PNG, JPG, or WEBP background image rendered cleanly behind translucent panels.")
                        .clicked()
                    {
                        if let Some(p) = rfd::FileDialog::new()
                            .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                            .pick_file()
                        {
                            theme.colors.background_image_path = Some(p.display().to_string());
                            changed = true;
                        }
                    }
                    if theme.colors.background_image_path.is_some()
                        && ui
                            .button("Clear Image")
                            .on_hover_text("Remove background image and return to solid or transparent backdrop.")
                            .clicked()
                    {
                        theme.colors.background_image_path = None;
                        changed = true;
                    }
                });
                if let Some(img_path) = &theme.colors.background_image_path {
                    ui.small(RichText::new(img_path).color(pal.text_muted));
                    changed |= ui
                        .add(
                            egui::Slider::new(
                                &mut theme.colors.background_image_opacity,
                                0.0..=1.0,
                            )
                            .text("Background Opacity"),
                        )
                        .on_hover_text("Opacity of the custom background image relative to window transparency.")
                        .changed();
                }

                ui.add_space(6.0);
                ui.label(RichText::new("Typography & Custom Fonts").strong());
                ui.horizontal(|ui| {
                    ui.small("Filter Fonts:");
                    ui.text_edit_singleline(&mut state.font_filter);
                });
                changed |= font_selector_row(
                    ui,
                    "Primary Font",
                    &mut theme.typography.font_family_primary,
                    system_fonts,
                    &state.font_filter,
                );
                changed |= font_selector_row(
                    ui,
                    "Secondary / Mono Font",
                    &mut theme.typography.font_family_secondary,
                    system_fonts,
                    &state.font_filter,
                );

                changed |= ui
                    .add(
                        egui::Slider::new(&mut theme.typography.font_size_base, 10.0..=22.0)
                            .text("Base Font"),
                    )
                    .on_hover_text("Standard body & button font size in points.")
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut theme.typography.font_size_heading, 13.0..=28.0)
                            .text("Heading Font"),
                    )
                    .on_hover_text("Header & section title font size in points.")
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut theme.typography.font_size_small, 9.0..=18.0)
                            .text("Small Font"),
                    )
                    .on_hover_text("Helper labels, captions & footer text size.")
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut theme.typography.font_size_mono, 10.0..=20.0)
                            .text("Mono Font"),
                    )
                    .on_hover_text("Monospace numeric metric readouts, equations & keycaps.")
                    .changed();
            });

            cols[1].vertical(|ui| {
                ui.label(RichText::new("Geometry & Layout").strong());
                let mut radius_f = theme.geometry.corner_radius as u32;
                if ui
                    .add(egui::Slider::new(&mut radius_f, 0..=24).text("Corner Radius"))
                    .on_hover_text("Rounding radius in pixels for cards, pills, and panels.")
                    .changed()
                {
                    theme.geometry.corner_radius = radius_f as u8;
                    changed = true;
                }
                let mut pad_f = theme.geometry.panel_padding as i32;
                if ui
                    .add(egui::Slider::new(&mut pad_f, 4..=24).text("Panel Padding"))
                    .on_hover_text("Internal breathing margin inside panel containers.")
                    .changed()
                {
                    theme.geometry.panel_padding = pad_f as i8;
                    changed = true;
                }
                changed |= ui
                    .add(
                        egui::Slider::new(&mut theme.geometry.item_spacing, 3.0..=20.0)
                            .text("Spacing"),
                    )
                    .on_hover_text("Gap between widgets inside rows and vertical stacks.")
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut theme.geometry.border_width, 0.0..=3.0)
                            .text("Border Width"),
                    )
                    .on_hover_text("Thickness of card and button outlines (0.0 for borderless flat look).")
                    .changed();
                changed |= ui
                    .checkbox(&mut theme.geometry.window_decorations, "Native Titlebar")
                    .on_hover_text("Toggle Windows window frame (drag anywhere on the nav bar when unchecked).")
                    .changed();
                changed |= ui
                    .checkbox(&mut theme.layout.show_captions, "Show Captions & Legends")
                    .on_hover_text("Show or hide metric captions and polar graph legends for ultra-minimal mode.")
                    .changed();

                ui.horizontal(|ui| {
                    ui.small("Flow:");
                    if ui
                        .selectable_label(
                            theme.layout.direction == LayoutDirection::Columns,
                            "Columns",
                        )
                        .clicked()
                    {
                        theme.layout.direction = LayoutDirection::Columns;
                        changed = true;
                    }
                    if ui
                        .selectable_label(theme.layout.direction == LayoutDirection::Rows, "Rows")
                        .clicked()
                    {
                        theme.layout.direction = LayoutDirection::Rows;
                        changed = true;
                    }
                });

                if theme.layout.direction == LayoutDirection::Columns {
                    let mut col0 = theme.layout.column_weights.first().copied().unwrap_or(0.48);
                    if ui
                        .add(egui::Slider::new(&mut col0, 0.25..=0.75).text("Left Column Split"))
                        .changed()
                    {
                        theme.layout.column_weights = vec![col0, 1.0 - col0];
                        changed = true;
                    }
                }

                ui.horizontal(|ui| {
                    ui.small("Density:");
                    for (d, lbl) in [
                        (LayoutDensity::Compact, "Compact"),
                        (LayoutDensity::Normal, "Normal"),
                        (LayoutDensity::Spacious, "Spacious"),
                    ] {
                        if ui
                            .selectable_label(theme.layout.density == d, lbl)
                            .clicked()
                        {
                            theme.layout.density = d;
                            changed = true;
                        }
                    }
                });

                ui.add_space(6.0);
                ui.label(RichText::new("Panel Order & Visibility").strong());
                let len = theme.layout.panel_order.len();
                let mut swap: Option<(usize, usize)> = None;
                for idx in 0..len {
                    let p: PanelId = theme.layout.panel_order[idx];
                    let mut vis = !theme.layout.hidden_panels.contains(&p);
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut vis, p.label()).changed() {
                            if vis {
                                theme.layout.hidden_panels.retain(|x| x != &p);
                            } else if !theme.layout.hidden_panels.contains(&p) {
                                theme.layout.hidden_panels.push(p);
                            }
                            changed = true;
                        }
                        if idx > 0 && ui.small_button("Up").clicked() {
                            swap = Some((idx, idx - 1));
                        }
                        if idx + 1 < len && ui.small_button("Down").clicked() {
                            swap = Some((idx, idx + 1));
                        }
                    });
                }
                if let Some((a, b)) = swap {
                    theme.layout.panel_order.swap(a, b);
                    changed = true;
                }
            });
        });

        if !state.status_msg.is_empty() {
            ui.add_space(4.0);
            ui.small(RichText::new(&state.status_msg).color(pal.accent_main));
        }
    });

    if changed {
        *theme = theme.clone().sanitized();
    }
    changed
}

fn font_selector_row(
    ui: &mut egui::Ui,
    label: &str,
    slot: &mut Option<String>,
    system_fonts: &[(String, PathBuf)],
    filter: &str,
) -> bool {
    let mut changed = false;
    let cur = slot
        .clone()
        .unwrap_or_else(|| "Default Built-In".to_string());
    let filt_lower = filter.trim().to_ascii_lowercase();

    ui.horizontal_wrapped(|ui| {
        ui.small(format!("{label}:"));
        egui::ComboBox::from_id_salt(label)
            .selected_text(cur)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(slot.is_none(), "Default Built-In")
                    .clicked()
                {
                    *slot = None;
                    changed = true;
                }
                for (name, _) in system_fonts
                    .iter()
                    .filter(|(n, _)| {
                        filt_lower.is_empty() || n.to_ascii_lowercase().contains(&filt_lower)
                    })
                    .take(80)
                {
                    let is_sel = slot.as_deref() == Some(name.as_str());
                    if ui.selectable_label(is_sel, name).clicked() {
                        *slot = Some(name.clone());
                        changed = true;
                    }
                }
            });
        if ui.small_button("Browse .ttf/.otf").clicked() {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("Fonts", &["ttf", "otf"])
                .pick_file()
            {
                *slot = Some(p.display().to_string());
                changed = true;
            }
        }
        if slot.is_some() && ui.small_button("Reset").clicked() {
            *slot = None;
            changed = true;
        }
    });
    changed
}
