use crate::style::{panel_frame, Palette};
use crate::widgets::preset_card::draw_preset_card;
use crate::widgets::style_card::draw_style_card;
use crate::widgets::style_curve::draw_style_curve_full;
use eframe::egui::{self, RichText};
use miyacca_core::{
    project_to_rawaccel, AppConfig, AppRule, DeviceKind, MotionStyle, StyleAccelMode,
    StyleCategory, SurfaceProfile,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfilesSubTab {
    SurfaceProfiles,
    MotionStyles,
}

pub struct ProfilesViewState {
    pub sub_tab: ProfilesSubTab,
    pub new_rule_name: String,
    pub new_rule_process: String,
    pub new_rule_title: String,
    pub new_rule_profile_id: String,
    pub new_rule_theme: String,
    pub status_msg: String,
    pub yx_trim: f64,
    pub lr_trim: f64,
}

impl Default for ProfilesViewState {
    fn default() -> Self {
        Self {
            sub_tab: ProfilesSubTab::SurfaceProfiles,
            new_rule_name: String::new(),
            new_rule_process: String::new(),
            new_rule_title: String::new(),
            new_rule_profile_id: String::new(),
            new_rule_theme: String::new(),
            status_msg: String::new(),
            yx_trim: 1.0,
            lr_trim: 1.0,
        }
    }
}

pub enum ProfilesAction {
    None,
    ProfilesChanged,
    WriterPathChanged,
}

pub fn render_profiles(
    ui: &mut egui::Ui,
    config: &mut AppConfig,
    state: &mut ProfilesViewState,
    recent_apps: &[String],
    pal: &Palette,
) -> ProfilesAction {
    let mut action = ProfilesAction::None;
    let theme = config.active_theme.clone();

    ui.horizontal(|ui| {
        if ui
            .selectable_label(
                state.sub_tab == ProfilesSubTab::SurfaceProfiles,
                "Surface Profiles & App Rules",
            )
            .on_hover_text("Inspect, edit, import/export calibrated surfaces and set per-app auto-switch rules.")
            .clicked()
        {
            state.sub_tab = ProfilesSubTab::SurfaceProfiles;
        }
        if ui
            .selectable_label(
                state.sub_tab == ProfilesSubTab::MotionStyles,
                "Motion Style Pipeline Builder",
            )
            .on_hover_text("Build optional Layer 2 ergonomic, tremor-smoothing, CAD, or velocity curves layered above surface calibration.")
            .clicked()
        {
            state.sub_tab = ProfilesSubTab::MotionStyles;
        }
    });
    ui.add_space(6.0);

    match state.sub_tab {
        ProfilesSubTab::SurfaceProfiles => {
            render_surface_and_rules(ui, config, state, recent_apps, &theme, pal, &mut action);
        }
        ProfilesSubTab::MotionStyles => {
            render_style_pipeline(ui, config, state, &theme, pal, &mut action);
        }
    }

    action
}

fn render_surface_and_rules(
    ui: &mut egui::Ui,
    config: &mut AppConfig,
    state: &mut ProfilesViewState,
    recent_apps: &[String],
    theme: &miyacca_core::UiThemePreset,
    pal: &Palette,
    action: &mut ProfilesAction,
) {
    ui.columns(2, |cols| {
        panel_frame(theme, pal).show(&mut cols[0], |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Surface Profiles").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if config.enabled { "Disable" } else { "Enable" };
                    if ui.small_button(lbl).clicked() {
                        config.enabled = !config.enabled;
                        *action = ProfilesAction::ProfilesChanged;
                    }
                });
            });
            ui.add_space(4.0);

            ui.horizontal_wrapped(|ui| {
                if ui
                    .button("Import Profile JSON")
                    .on_hover_text("Load a previously exported SurfaceProfile .json file into your saved surfaces list.")
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .pick_file()
                    {
                        match std::fs::read_to_string(&path).and_then(|s| {
                            SurfaceProfile::from_json(&s).map_err(|e| {
                                std::io::Error::new(std::io::ErrorKind::InvalidData, e)
                            })
                        }) {
                            Ok(mut prof) => {
                                prof.id = format!("{}-{}", prof.id, config.profiles.len() + 1);
                                config.active_profile_id = prof.id.clone();
                                config.profiles.push(prof);
                                state.status_msg = "Imported surface profile.".to_string();
                                *action = ProfilesAction::ProfilesChanged;
                            }
                            Err(e) => state.status_msg = format!("Import failed: {e}"),
                        }
                    }
                }
                if config.active_profile().is_some()
                    && ui
                        .button("Export Profile JSON")
                        .on_hover_text("Save the active calibrated SurfaceProfile as shareable JSON.")
                        .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("surface_profile.json")
                        .add_filter("JSON", &["json"])
                        .save_file()
                    {
                        if let Some(prof) = config.active_profile() {
                            if let Ok(json) = prof.to_pretty_json() {
                                let _ = std::fs::write(path, json);
                                state.status_msg = "Exported profile JSON.".to_string();
                            }
                        }
                    }
                }
                if ui
                    .button("Export RawAccel JSON")
                    .on_hover_text("Export the combined effective profile in RawAccel settings.json format.")
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("settings.json")
                        .add_filter("JSON", &["json"])
                        .save_file()
                    {
                        let effective = config.effective_profile();
                        let v = project_to_rawaccel(
                            &effective,
                            "1.7.1",
                            config.selected_device_id.as_deref(),
                        );
                        if let Ok(json) = serde_json::to_string_pretty(&v) {
                            let _ = std::fs::write(path, json);
                            state.status_msg = "Exported RawAccel settings.json.".to_string();
                        }
                    }
                }
            });

            ui.add_space(6.0);
            let card_w = ui.available_width().max(220.0);
            let mut active_idx = config
                .profiles
                .iter()
                .position(|p| p.id == config.active_profile_id)
                .unwrap_or(0);

            if config.profiles.is_empty() {
                ui.small(
                    RichText::new("No surface profiles saved yet. Run a calibration or import a JSON profile.")
                        .color(pal.text_muted),
                );
            } else {
                for (i, prof) in config.profiles.iter().enumerate() {
                    if draw_preset_card(
                        ui,
                        prof,
                        config.enabled && i == active_idx,
                        theme,
                        pal,
                        card_w,
                    )
                    .clicked()
                    {
                        config.active_profile_id = prof.id.clone();
                        config.enabled = true;
                        active_idx = i;
                        *action = ProfilesAction::ProfilesChanged;
                    }
                    ui.add_space(4.0);
                }
            }

            ui.separator();
            if let Some(prof) = config.profiles.get_mut(active_idx) {
                ui.horizontal(|ui| {
                    ui.small("Name:");
                    if ui.text_edit_singleline(&mut prof.name).changed() {
                        *action = ProfilesAction::ProfilesChanged;
                    }
                });
                ui.horizontal(|ui| {
                    ui.small("Description:");
                    if ui.text_edit_singleline(&mut prof.description).changed() {
                        *action = ProfilesAction::ProfilesChanged;
                    }
                });
                ui.horizontal(|ui| {
                    ui.small("Mouse Type:");
                    egui::ComboBox::from_id_salt("prof_dev_kind")
                        .selected_text(prof.device_kind.label())
                        .show_ui(ui, |ui| {
                            for kind in DeviceKind::standard_variants() {
                                let lbl = kind.label().to_string();
                                if ui
                                    .selectable_value(&mut prof.device_kind, kind, lbl)
                                    .changed()
                                {
                                    *action = ProfilesAction::ProfilesChanged;
                                }
                            }
                        });
                });

                if ui
                    .add(egui::Slider::new(&mut prof.global_gain, 0.35..=2.5).text("Global Gain"))
                    .on_hover_text("Overall sensitivity multiplier scaled evenly across all 360 degrees.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(egui::Slider::new(&mut prof.rotation_deg, -25.0..=25.0).text("Tilt (deg)"))
                    .on_hover_text("Coordinate rotation in degrees to compensate slanted desks or diagonal grain.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut prof.angle_snap_deg, 0.0..=10.0)
                            .text("Angle Snap (deg)"),
                    )
                    .on_hover_text("Pulls nearly straight horizontal/vertical hand strokes onto cardinal axes.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut prof.speed_compensation, -0.5..=1.0)
                            .text("Speed Comp"),
                    )
                    .on_hover_text("Restores lost sensor counts during fast swipes on rough/low-contrast surfaces.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut prof.smoothing_strength, 0.0..=1.0)
                            .text("Jitter Smooth"),
                    )
                    .on_hover_text("1-Euro adaptive low-pass strength: suppresses surface noise at rest with low flick lag.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut prof.micro_deadzone, 0.0..=2.5)
                            .text("Micro-Deadzone"),
                    )
                    .on_hover_text("Ignores tiny sub-threshold sensor jitter packets below this count magnitude.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(egui::Slider::new(&mut prof.spike_clamp, 40.0..=400.0).text("Spike Clamp"))
                    .on_hover_text("Caps erratic sensor spin-out spikes to this maximum packet count.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::Slider::new(&mut state.yx_trim, 0.7..=1.3).text("Y/X Trim"))
                        .on_hover_text("Manual vertical-to-horizontal trim factor applied cleanly to the polar curve.");
                    ui.add(egui::Slider::new(&mut state.lr_trim, 0.7..=1.3).text("L/R Trim"))
                        .on_hover_text("Manual left-to-right asymmetry trim factor.");
                    if ui
                        .small_button("Apply Axis Trim")
                        .on_hover_text("Multiply the trimmed Y/X and L/R ratios into this profile's polar curve.")
                        .clicked()
                    {
                        prof.apply_cardinal_trim(state.yx_trim, state.lr_trim, 1.0);
                        state.yx_trim = 1.0;
                        state.lr_trim = 1.0;
                        *action = ProfilesAction::ProfilesChanged;
                    }
                });
            }

            if !config.profiles.is_empty() && ui.button("Delete Active Profile").clicked() {
                config.profiles.remove(active_idx);
                if let Some(first) = config.profiles.first() {
                    config.active_profile_id = first.id.clone();
                } else {
                    config.active_profile_id.clear();
                    config.enabled = false;
                }
                *action = ProfilesAction::ProfilesChanged;
            }

            ui.separator();
            ui.small("RawAccel writer.exe path (optional override):");
            let mut writer_buf = config.rawaccel_writer_path.clone().unwrap_or_default();
            ui.horizontal(|ui| {
                if ui.text_edit_singleline(&mut writer_buf).changed() {
                    config.rawaccel_writer_path = if writer_buf.trim().is_empty() {
                        None
                    } else {
                        Some(writer_buf)
                    };
                    *action = ProfilesAction::WriterPathChanged;
                }
                if ui.button("Browse").clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("EXE", &["exe"])
                        .pick_file()
                    {
                        config.rawaccel_writer_path = Some(p.display().to_string());
                        *action = ProfilesAction::WriterPathChanged;
                    }
                }
            });
        });

        panel_frame(theme, pal).show(&mut cols[1], |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("App-Aware Auto-Switch Rules").strong());
            ui.small("Switch surface profile (and optional UI preset) automatically per app.");
            ui.add_space(6.0);

            if !recent_apps.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.small("Recent apps:");
                    for app in recent_apps.iter().take(5) {
                        if ui.small_button(app).clicked() {
                            state.new_rule_process = app.clone();
                            state.new_rule_name = app.trim_end_matches(".exe").to_string();
                        }
                    }
                });
            }

            ui.horizontal(|ui| {
                ui.small("Rule Name:");
                ui.text_edit_singleline(&mut state.new_rule_name);
            });
            ui.horizontal(|ui| {
                ui.small("Process (.exe):");
                ui.text_edit_singleline(&mut state.new_rule_process);
            });
            ui.horizontal(|ui| {
                ui.small("Title contains:");
                ui.text_edit_singleline(&mut state.new_rule_title);
            });
            ui.horizontal(|ui| {
                ui.small("Target Profile:");
                let cur_name = config
                    .profiles
                    .iter()
                    .find(|p| p.id == state.new_rule_profile_id)
                    .map(|p| p.name.as_str())
                    .unwrap_or("Select");
                egui::ComboBox::from_id_salt("rule_target_prof")
                    .selected_text(cur_name)
                    .show_ui(ui, |ui| {
                        for p in &config.profiles {
                            ui.selectable_value(
                                &mut state.new_rule_profile_id,
                                p.id.clone(),
                                &p.name,
                            );
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.small("Theme (optional: dark/light/transparent):");
                ui.text_edit_singleline(&mut state.new_rule_theme);
            });

            if ui
                .button(RichText::new("+ Add App Rule").color(pal.accent_main))
                .clicked()
                && !state.new_rule_process.trim().is_empty()
            {
                let id = format!("rule-{}", config.app_rules.len() + 1);
                config.app_rules.push(AppRule {
                    id,
                    name: state.new_rule_name.trim().to_string(),
                    process_name: state.new_rule_process.trim().to_string(),
                    title_contains: if state.new_rule_title.trim().is_empty() {
                        None
                    } else {
                        Some(state.new_rule_title.trim().to_string())
                    },
                    profile_id: state.new_rule_profile_id.clone(),
                    theme_preset_name: if state.new_rule_theme.trim().is_empty() {
                        None
                    } else {
                        Some(state.new_rule_theme.trim().to_string())
                    },
                    enabled: true,
                });
                *action = ProfilesAction::ProfilesChanged;
            }

            ui.separator();
            let mut remove_idx: Option<usize> = None;
            for (idx, rule) in config.app_rules.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut rule.enabled, "").changed() {
                        *action = ProfilesAction::ProfilesChanged;
                    }
                    ui.label(format!("{} ({})", rule.name, rule.process_name));
                    if ui.small_button("Remove").clicked() {
                        remove_idx = Some(idx);
                    }
                });
            }
            if let Some(idx) = remove_idx {
                config.app_rules.remove(idx);
                *action = ProfilesAction::ProfilesChanged;
            }

            if !state.status_msg.is_empty() {
                ui.add_space(4.0);
                ui.small(RichText::new(&state.status_msg).color(pal.accent_main));
            }
        });
    });
}

fn render_style_pipeline(
    ui: &mut egui::Ui,
    config: &mut AppConfig,
    state: &mut ProfilesViewState,
    theme: &miyacca_core::UiThemePreset,
    pal: &Palette,
    action: &mut ProfilesAction,
) {
    ui.columns(2, |cols| {
        // Left: Style Cards (including special-needs / ergonomic presets) + Create/Import/Export.
        panel_frame(theme, pal).show(&mut cols[0], |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Motion Styles (Layer 2)").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if config.style_enabled { "Disable Style" } else { "Enable Style" };
                    if ui.small_button(lbl).clicked() {
                        config.style_enabled = !config.style_enabled;
                        *action = ProfilesAction::ProfilesChanged;
                    }
                });
            });
            ui.small("Behavioral profiles layered on top of your surface calibration (ergonomic, tremor assist, CAD, FPS).");
            ui.add_space(4.0);

            ui.horizontal_wrapped(|ui| {
                if ui.button(RichText::new("+ New Custom Style").color(pal.accent_main)).clicked() {
                    let mut custom = MotionStyle::neutral();
                    let n = config.styles.len() + 1;
                    custom.id = format!("custom-style-{n}");
                    custom.name = format!("Custom Style #{n}");
                    custom.category = StyleCategory::Custom;
                    custom.description = "User-created behavioral motion style.".to_string();
                    config.active_style_id = custom.id.clone();
                    config.style_enabled = true;
                    config.styles.push(custom);
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui.button("Import Style JSON").clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                        match std::fs::read_to_string(&path).and_then(|s| {
                            MotionStyle::from_json(&s)
                                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
                        }) {
                            Ok(mut st) => {
                                st.id = format!("{}-{}", st.id, config.styles.len() + 1);
                                config.active_style_id = st.id.clone();
                                config.style_enabled = true;
                                config.styles.push(st);
                                state.status_msg = "Imported Motion Style JSON.".to_string();
                                *action = ProfilesAction::ProfilesChanged;
                            }
                            Err(e) => state.status_msg = format!("Import failed: {e}"),
                        }
                    }
                }
                if config.active_style().is_some() && ui.button("Export Style JSON").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("motion_style.json")
                        .add_filter("JSON", &["json"])
                        .save_file()
                    {
                        if let Some(st) = config.active_style() {
                            if let Ok(json) = st.to_pretty_json() {
                                let _ = std::fs::write(path, json);
                                state.status_msg = "Exported Motion Style JSON.".to_string();
                            }
                        }
                    }
                }
            });

            ui.add_space(6.0);
            let card_w = ui.available_width().max(220.0);
            let active_idx = config
                .styles
                .iter()
                .position(|s| s.id == config.active_style_id)
                .unwrap_or(0);

            if config.styles.is_empty() {
                ui.small(
                    RichText::new("No motion styles created yet. Click '+ New Custom Style' or import a JSON style.")
                        .color(pal.text_muted),
                );
            } else {
                for (i, st) in config.styles.iter().enumerate() {
                    if draw_style_card(ui, st, config.style_enabled && i == active_idx, theme, pal, card_w)
                        .clicked()
                    {
                        config.active_style_id = st.id.clone();
                        config.style_enabled = true;
                        *action = ProfilesAction::ProfilesChanged;
                    }
                    ui.add_space(4.0);
                }
            }
        });

        // Right: Live Style Pipeline Designer & Velocity Transfer Curve.
        panel_frame(theme, pal).show(&mut cols[1], |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Style Pipeline Designer").strong());
            let active_idx = config
                .styles
                .iter()
                .position(|s| s.id == config.active_style_id)
                .unwrap_or(0);

            if let Some(st) = config.styles.get_mut(active_idx) {
                let plot_w = ui.available_width().max(220.0);
                draw_style_curve_full(ui, st, pal, egui::vec2(plot_w, 165.0));
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.small("Name:");
                    if ui.text_edit_singleline(&mut st.name).changed() {
                        *action = ProfilesAction::ProfilesChanged;
                    }
                });
                ui.horizontal(|ui| {
                    ui.small("Description:");
                    if ui.text_edit_singleline(&mut st.description).changed() {
                        *action = ProfilesAction::ProfilesChanged;
                    }
                });
                ui.horizontal(|ui| {
                    ui.small("Category:");
                    egui::ComboBox::from_id_salt("style_cat_combo")
                        .selected_text(st.category.label())
                        .show_ui(ui, |ui| {
                            for cat in StyleCategory::ALL {
                                if ui.selectable_value(&mut st.category, cat, cat.label()).changed() {
                                    *action = ProfilesAction::ProfilesChanged;
                                }
                            }
                        });
                    ui.small("Curve:");
                    egui::ComboBox::from_id_salt("style_accel_combo")
                        .selected_text(st.accel_mode.label())
                        .show_ui(ui, |ui| {
                            for mode in StyleAccelMode::ALL {
                                if ui.selectable_value(&mut st.accel_mode, mode, mode.label()).changed() {
                                    *action = ProfilesAction::ProfilesChanged;
                                }
                            }
                        });
                });

                if ui
                    .add(egui::Slider::new(&mut st.sensitivity_scale, 0.35..=2.0).text("Base Sens Scale"))
                    .on_hover_text("Multiplies overall cursor speed cleanly on top of your Surface Calibration.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(egui::Slider::new(&mut st.yx_bias, 0.7..=1.35).text("Vertical Y/X Bias"))
                    .on_hover_text("Personal vertical-vs-horizontal preference stacked above the calibrated surface.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(egui::Slider::new(&mut st.smoothing_add, 0.0..=0.85).text("Extra Jitter/Tremor Smooth"))
                    .on_hover_text("Adds 1-Euro low-speed damping to quiet involuntary hand tremor or ink wobble.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(egui::Slider::new(&mut st.deadzone_add, 0.0..=2.0).text("Resting Deadzone (cnt)"))
                    .on_hover_text("Additional resting threshold to suppress micro-shimmer during steady hold.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(egui::Slider::new(&mut st.angle_snap_add_deg, 0.0..=8.0).text("Axis Snap (deg)"))
                    .on_hover_text("Optional cardinal snap bias helpful for CAD drafting or steady horizontal sweeps.")
                    .changed()
                {
                    *action = ProfilesAction::ProfilesChanged;
                }
                if st.accel_mode != StyleAccelMode::None && st.accel_mode != StyleAccelMode::CustomCurve {
                    if ui
                        .add(egui::Slider::new(&mut st.accel_strength, 0.0..=1.0).text("Curve Strength"))
                        .on_hover_text("Controls how aggressively velocity scales sensitivity along the curve.")
                        .changed()
                    {
                        *action = ProfilesAction::ProfilesChanged;
                    }
                    if ui
                        .add(egui::Slider::new(&mut st.accel_cap, 1.0..=2.5).text("Max Multiplier Cap"))
                        .on_hover_text("Hard upper ceiling on velocity acceleration so fast flicks stay predictable.")
                        .changed()
                    {
                        *action = ProfilesAction::ProfilesChanged;
                    }
                    if ui
                        .add(egui::Slider::new(&mut st.velocity_midpoint, 1.5..=14.0).text("Velocity Midpoint"))
                        .on_hover_text("Hand speed threshold (counts/ms) where acceleration transitions through its midpoint.")
                        .changed()
                    {
                        *action = ProfilesAction::ProfilesChanged;
                    }
                }
                if st.accel_mode == StyleAccelMode::CustomCurve {
                    ui.small("Custom LUT Control Points (Speed -> Multiplier):");
                    for (idx, pt) in st.custom_curve_points.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.small(format!("P{}:", idx + 1));
                            if ui.add(egui::DragValue::new(&mut pt[0]).range(0.0..=20.0).speed(0.1).prefix("spd ")).changed()
                                || ui.add(egui::DragValue::new(&mut pt[1]).range(0.3..=2.5).speed(0.02).prefix("x ")).changed()
                            {
                                *action = ProfilesAction::ProfilesChanged;
                            }
                        });
                    }
                }
                if !st.citation_note.is_empty() {
                    ui.add_space(4.0);
                    ui.small(RichText::new(format!("Research: {}", st.citation_note)).color(pal.text_muted));
                }
            }

            if !config.styles.is_empty() && ui.button("Delete Active Style").clicked() {
                config.styles.remove(active_idx);
                if let Some(first) = config.styles.first() {
                    config.active_style_id = first.id.clone();
                } else {
                    config.active_style_id.clear();
                    config.style_enabled = false;
                }
                *action = ProfilesAction::ProfilesChanged;
            }
        });
    });
}
