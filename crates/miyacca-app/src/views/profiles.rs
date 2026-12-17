use crate::style::{panel_frame, Palette};
use crate::widgets::preset_card::draw_preset_card;
use eframe::egui::{self, RichText};
use miyacca_core::{project_to_rawaccel, AppConfig, AppRule, DeviceKind, SurfaceProfile};

pub struct ProfilesViewState {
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
            new_rule_name: "My App Rule".to_string(),
            new_rule_process: "blender.exe".to_string(),
            new_rule_title: String::new(),
            new_rule_profile_id: "normal-pad".to_string(),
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

    ui.columns(2, |cols| {
        // Left column: Surface Preset Cards + full parameter tuning.
        panel_frame(&theme, pal).show(&mut cols[0], |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Surface Profiles").strong());
            ui.add_space(4.0);

            ui.horizontal_wrapped(|ui| {
                if ui.button("Import Profile JSON").clicked() {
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
                                action = ProfilesAction::ProfilesChanged;
                            }
                            Err(e) => state.status_msg = format!("Import failed: {e}"),
                        }
                    }
                }
                if ui.button("Export Profile JSON").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("surface_profile.json")
                        .add_filter("JSON", &["json"])
                        .save_file()
                    {
                        if let Ok(json) = config.active_profile().to_pretty_json() {
                            let _ = std::fs::write(path, json);
                            state.status_msg = "Exported profile JSON.".to_string();
                        }
                    }
                }
                if ui.button("Export RawAccel JSON").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("settings.json")
                        .add_filter("JSON", &["json"])
                        .save_file()
                    {
                        let v = project_to_rawaccel(
                            config.active_profile(),
                            "1.6.1",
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

            for (i, prof) in config.profiles.iter().enumerate() {
                if draw_preset_card(ui, prof, i == active_idx, &theme, pal, card_w).clicked() {
                    config.active_profile_id = prof.id.clone();
                    active_idx = i;
                    action = ProfilesAction::ProfilesChanged;
                }
                ui.add_space(4.0);
            }

            ui.separator();
            if let Some(prof) = config.profiles.get_mut(active_idx) {
                ui.horizontal(|ui| {
                    ui.small("Name:");
                    if ui.text_edit_singleline(&mut prof.name).changed() {
                        action = ProfilesAction::ProfilesChanged;
                    }
                });
                ui.horizontal(|ui| {
                    ui.small("Description:");
                    if ui.text_edit_singleline(&mut prof.description).changed() {
                        action = ProfilesAction::ProfilesChanged;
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
                                    action = ProfilesAction::ProfilesChanged;
                                }
                            }
                        });
                });

                if ui
                    .add(egui::Slider::new(&mut prof.global_gain, 0.35..=2.5).text("Global Gain"))
                    .changed()
                {
                    action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(egui::Slider::new(&mut prof.rotation_deg, -25.0..=25.0).text("Tilt (deg)"))
                    .changed()
                {
                    action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut prof.angle_snap_deg, 0.0..=10.0)
                            .text("Angle Snap (deg)"),
                    )
                    .changed()
                {
                    action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut prof.speed_compensation, -0.5..=1.0)
                            .text("Speed Comp"),
                    )
                    .changed()
                {
                    action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut prof.smoothing_strength, 0.0..=1.0)
                            .text("Jitter Smooth"),
                    )
                    .changed()
                {
                    action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut prof.micro_deadzone, 0.0..=2.5)
                            .text("Micro-Deadzone"),
                    )
                    .changed()
                {
                    action = ProfilesAction::ProfilesChanged;
                }
                if ui
                    .add(egui::Slider::new(&mut prof.spike_clamp, 40.0..=400.0).text("Spike Clamp"))
                    .changed()
                {
                    action = ProfilesAction::ProfilesChanged;
                }

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::Slider::new(&mut state.yx_trim, 0.7..=1.3).text("Y/X Trim"));
                    ui.add(egui::Slider::new(&mut state.lr_trim, 0.7..=1.3).text("L/R Trim"));
                    if ui.small_button("Apply Axis Trim").clicked() {
                        prof.apply_cardinal_trim(state.yx_trim, state.lr_trim, 1.0);
                        state.yx_trim = 1.0;
                        state.lr_trim = 1.0;
                        action = ProfilesAction::ProfilesChanged;
                    }
                });
            }

            if config.profiles.len() > 1 && ui.button("Delete Active Profile").clicked() {
                config.profiles.remove(active_idx);
                config.active_profile_id = config.profiles[0].id.clone();
                action = ProfilesAction::ProfilesChanged;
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
                    action = ProfilesAction::WriterPathChanged;
                }
                if ui.button("Browse").clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("EXE", &["exe"])
                        .pick_file()
                    {
                        config.rawaccel_writer_path = Some(p.display().to_string());
                        action = ProfilesAction::WriterPathChanged;
                    }
                }
            });
        });

        // Right column: App-Aware Auto-Switch Rules.
        panel_frame(&theme, pal).show(&mut cols[1], |ui| {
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
                action = ProfilesAction::ProfilesChanged;
            }

            ui.separator();
            let mut remove_idx: Option<usize> = None;
            for (idx, rule) in config.app_rules.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut rule.enabled, "").changed() {
                        action = ProfilesAction::ProfilesChanged;
                    }
                    ui.label(format!("{} ({})", rule.name, rule.process_name));
                    if ui.small_button("Remove").clicked() {
                        remove_idx = Some(idx);
                    }
                });
            }
            if let Some(idx) = remove_idx {
                config.app_rules.remove(idx);
                action = ProfilesAction::ProfilesChanged;
            }

            if !state.status_msg.is_empty() {
                ui.add_space(4.0);
                ui.small(RichText::new(&state.status_msg).color(pal.accent_main));
            }
        });
    });

    action
}
