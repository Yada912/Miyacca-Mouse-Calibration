use crate::style::{panel_frame, Palette};
use crate::widgets::calib_anim::draw_follow_dot_arena;
use crate::widgets::icons::{icon_pill_button, keycap_badge, IconKind, PillStyle};
use crate::widgets::polar_diff::draw_polar_and_pad;
use eframe::egui::{self, RichText};
use miyacca_core::{
    ArenaSize, CalibrationParams, CalibrationPath, CalibrationSession, DeviceKind, SurfaceProfile,
    UiThemePreset,
};

pub struct CalibrateState {
    pub params: CalibrationParams,
    pub recording: bool,
    pub fullscreen_active: bool,
    pub session: CalibrationSession,
    pub profile_name: String,
    pub profile_desc: String,
    pub device_kind: DeviceKind,
    pub preview_profile: Option<SurfaceProfile>,
    pub show_advanced: bool,
    pub cursor_norm: Option<(f32, f32)>,
}

impl Default for CalibrateState {
    fn default() -> Self {
        let params = CalibrationParams::default();
        Self {
            session: CalibrationSession::new(params.clone()),
            params,
            recording: false,
            fullscreen_active: false,
            profile_name: "Travel Surface".to_string(),
            profile_desc: String::new(),
            device_kind: DeviceKind::StandardMouse,
            preview_profile: None,
            show_advanced: false,
            cursor_norm: None,
        }
    }
}

impl CalibrateState {
    pub fn reset_session(&mut self) {
        self.recording = false;
        self.preview_profile = None;
        self.session = CalibrationSession::new(self.params.clone());
    }

    pub fn set_path(&mut self, path: CalibrationPath) {
        self.params.path = path;
        self.reset_session();
    }

    pub fn compute_preview(&mut self, baseline_counts: f64) {
        self.recording = false;
        self.preview_profile = Some(self.session.finalize(
            &self.profile_name,
            &self.profile_desc,
            baseline_counts,
            self.device_kind.clone(),
        ));
    }
}

pub enum CalibrateAction {
    None,
    ToggleCalibrationEnabled,
    SaveProfile(Box<SurfaceProfile>),
}

pub fn render_calibrate(
    ui: &mut egui::Ui,
    state: &mut CalibrateState,
    calibration_enabled: bool,
    baseline_counts: f64,
    theme: &UiThemePreset,
    pal: &Palette,
) -> CalibrateAction {
    let mut action = CalibrateAction::None;

    if state.fullscreen_active {
        return render_fullscreen_arena(
            ui,
            state,
            calibration_enabled,
            baseline_counts,
            theme,
            pal,
        );
    }

    panel_frame(theme, pal).show(ui, |ui| {
        ui.set_width(ui.available_width());

        // Header HUD: Active status button, Path selector, Full-Screen toggle, Transport.
        ui.horizontal_wrapped(|ui| {
            let active_fg = if calibration_enabled {
                pal.accent_main
            } else {
                pal.accent_warn
            };
            let active_lbl = if state.recording {
                "Measuring Raw"
            } else if calibration_enabled {
                "Active"
            } else {
                "Bypassed"
            };
            if icon_pill_button(
                ui,
                IconKind::Power,
                active_lbl,
                PillStyle {
                    active: calibration_enabled && !state.recording,
                    fg: active_fg,
                    fill: pal.bg_panel,
                    border: active_fg,
                    rounding: theme.geometry.corner_radius,
                },
            )
            .clicked()
            {
                action = CalibrateAction::ToggleCalibrationEnabled;
            }

            ui.add_space(6.0);
            for (i, path) in CalibrationPath::ALL.iter().enumerate() {
                let lbl = format!("[{}] {}", i + 1, path.label());
                if ui
                    .selectable_label(state.params.path == *path, lbl)
                    .clicked()
                {
                    state.set_path(*path);
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_pill_button(
                    ui,
                    IconKind::Expand,
                    "Full-Screen [F]",
                    PillStyle::outline(
                        pal.text_primary,
                        pal.border,
                        pal,
                        theme.geometry.corner_radius,
                    ),
                )
                .clicked()
                {
                    state.params.arena_size = ArenaSize::FullScreen;
                    state.fullscreen_active = true;
                }
            });
        });

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            keycap_badge(ui, "Space", "Start/Pause", pal);
            keycap_badge(ui, "R", "Restart", pal);
            keycap_badge(ui, "F", "Full-Screen", pal);
            keycap_badge(ui, "1-4", "Path", pal);
            keycap_badge(ui, "Enter", "Save", pal);
        });

        ui.add_space(6.0);
        let avail_w = ui.available_width().max(420.0);
        let left_w = (avail_w * 0.62 - 8.0).max(260.0);
        let right_w = (avail_w - left_w - 10.0).max(180.0);

        ui.horizontal_top(|ui| {
            // Left: Interactive Follow-the-Dot Arena.
            ui.vertical(|ui| {
                ui.set_width(left_w);
                ui.small(RichText::new(state.params.path.cue()).color(pal.text_muted));
                ui.add_space(4.0);

                let arena_h = (left_w * 0.70).clamp(240.0, 360.0);
                state.cursor_norm = draw_follow_dot_arena(
                    ui,
                    &state.session,
                    state.recording,
                    pal,
                    egui::vec2(left_w, arena_h),
                );

                ui.add_space(6.0);
                ui.add(
                    egui::ProgressBar::new(state.session.progress()).text(format!(
                        "{:.0}%  |  Lock {:.0}%  |  {} raw samples",
                        state.session.progress() * 100.0,
                        state.session.lock_accuracy_pct(),
                        state.session.sample_count
                    )),
                );
            });

            // Right: Transport + Comprehensive Pipeline Parameters.
            ui.vertical(|ui| {
                ui.set_width(right_w);
                ui.horizontal_wrapped(|ui| {
                    let (t_icon, t_lbl) = if state.recording {
                        (IconKind::Pause, "Pause [Space]")
                    } else {
                        (IconKind::Play, "Start [Space]")
                    };
                    if icon_pill_button(
                        ui,
                        t_icon,
                        t_lbl,
                        PillStyle::tinted(
                            state.recording,
                            pal.accent_main,
                            theme.geometry.corner_radius,
                        ),
                    )
                    .clicked()
                    {
                        state.recording = !state.recording;
                    }
                    if icon_pill_button(
                        ui,
                        IconKind::Reset,
                        "Reset [R]",
                        PillStyle::outline(
                            pal.text_primary,
                            pal.border,
                            pal,
                            theme.geometry.corner_radius,
                        ),
                    )
                    .clicked()
                    {
                        state.reset_session();
                    }
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.small("Name:");
                    ui.text_edit_singleline(&mut state.profile_name);
                });
                ui.horizontal(|ui| {
                    ui.small("Notes:");
                    ui.text_edit_singleline(&mut state.profile_desc);
                });
                ui.horizontal(|ui| {
                    ui.small("Mouse:");
                    egui::ComboBox::from_id_salt("cal_device_kind")
                        .selected_text(state.device_kind.label())
                        .show_ui(ui, |ui| {
                            for kind in DeviceKind::standard_variants() {
                                let label = kind.label().to_string();
                                ui.selectable_value(&mut state.device_kind, kind, label);
                            }
                        });
                });

                ui.separator();
                ui.label(RichText::new("Pipeline Parameters").strong());
                if ui
                    .add(
                        egui::Slider::new(&mut state.params.target_speed, 0.4..=2.0)
                            .text("Dot Speed"),
                    )
                    .changed()
                {
                    state.session.params.target_speed = state.params.target_speed;
                }
                let mut laps_i = state.params.laps as u32;
                if ui
                    .add(egui::Slider::new(&mut laps_i, 1..=6).text("Laps"))
                    .changed()
                {
                    state.params.laps = laps_i as u8;
                    state.session.params.laps = state.params.laps;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut state.params.lock_radius_norm, 0.08..=0.35)
                            .text("Lock Radius"),
                    )
                    .changed()
                {
                    state.session.params.lock_radius_norm = state.params.lock_radius_norm;
                }

                ui.checkbox(&mut state.show_advanced, "Advanced Solver Settings");
                if state.show_advanced {
                    ui.add(
                        egui::Slider::new(&mut state.params.outlier_reject_sigma, 1.5..=4.0)
                            .text("Outlier Sigma"),
                    );
                    let mut smooth_p = state.params.curve_smooth_passes as u32;
                    if ui
                        .add(egui::Slider::new(&mut smooth_p, 0..=3).text("Curve Smooth"))
                        .changed()
                    {
                        state.params.curve_smooth_passes = smooth_p as u8;
                    }
                    ui.checkbox(
                        &mut state.params.enable_drift_correction,
                        "Per-Direction Tilt Correction",
                    );
                    ui.checkbox(
                        &mut state.params.enable_speed_comp,
                        "Velocity Drop-Off Compensation",
                    );
                    state.session.params = state.params.clone();
                }

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            state.session.can_finish(),
                            egui::Button::new("Compute Preview"),
                        )
                        .clicked()
                    {
                        state.compute_preview(baseline_counts);
                    }

                    if let Some(prof) = &state.preview_profile {
                        if ui
                            .button(RichText::new("Save & Activate [Enter]").color(pal.accent_main))
                            .clicked()
                        {
                            let saved =
                                finalize_named(prof, &state.profile_name, &state.profile_desc);
                            action = CalibrateAction::SaveProfile(Box::new(saved));
                        }
                    }
                });
            });
        });

        if let Some(prof) = &state.preview_profile {
            ui.separator();
            ui.label(RichText::new("Computed Surface Signature Preview").strong());
            draw_polar_and_pad(ui, prof, pal, &[], &[], true);
        }
    });

    action
}

fn render_fullscreen_arena(
    ui: &mut egui::Ui,
    state: &mut CalibrateState,
    calibration_enabled: bool,
    baseline_counts: f64,
    theme: &UiThemePreset,
    pal: &Palette,
) -> CalibrateAction {
    let mut action = CalibrateAction::None;

    panel_frame(theme, pal).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let active_fg = if calibration_enabled {
                pal.accent_main
            } else {
                pal.accent_warn
            };
            let active_lbl = if state.recording {
                "Measuring Raw"
            } else if calibration_enabled {
                "Active"
            } else {
                "Bypassed"
            };
            if icon_pill_button(
                ui,
                IconKind::Power,
                active_lbl,
                PillStyle {
                    active: calibration_enabled && !state.recording,
                    fg: active_fg,
                    fill: pal.bg_panel,
                    border: active_fg,
                    rounding: theme.geometry.corner_radius,
                },
            )
            .clicked()
            {
                action = CalibrateAction::ToggleCalibrationEnabled;
            }

            let (t_icon, t_lbl) = if state.recording {
                (IconKind::Pause, "Pause [Space]")
            } else {
                (IconKind::Play, "Start [Space]")
            };
            if icon_pill_button(
                ui,
                t_icon,
                t_lbl,
                PillStyle::tinted(
                    state.recording,
                    pal.accent_main,
                    theme.geometry.corner_radius,
                ),
            )
            .clicked()
            {
                state.recording = !state.recording;
            }

            if icon_pill_button(
                ui,
                IconKind::Reset,
                "Restart [R]",
                PillStyle::outline(
                    pal.text_primary,
                    pal.border,
                    pal,
                    theme.geometry.corner_radius,
                ),
            )
            .clicked()
            {
                state.reset_session();
            }

            ui.add(
                egui::ProgressBar::new(state.session.progress())
                    .desired_width(200.0)
                    .text(format!(
                        "{:.0}% | Lock {:.0}%",
                        state.session.progress() * 100.0,
                        state.session.lock_accuracy_pct()
                    )),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_pill_button(
                    ui,
                    IconKind::Compress,
                    "Exit Full-Screen [Esc / F]",
                    PillStyle::outline(
                        pal.text_primary,
                        pal.border,
                        pal,
                        theme.geometry.corner_radius,
                    ),
                )
                .clicked()
                {
                    state.fullscreen_active = false;
                    state.params.arena_size = ArenaSize::Partial;
                }
                if state.session.can_finish()
                    && ui
                        .button(RichText::new("Save & Activate [Enter]").color(pal.accent_main))
                        .clicked()
                {
                    state.compute_preview(baseline_counts);
                    if let Some(prof) = &state.preview_profile {
                        let saved = finalize_named(prof, &state.profile_name, &state.profile_desc);
                        state.fullscreen_active = false;
                        state.params.arena_size = ArenaSize::Partial;
                        action = CalibrateAction::SaveProfile(Box::new(saved));
                    }
                }
            });
        });
    });

    ui.add_space(4.0);
    let avail = ui.available_size();
    let arena_size = egui::vec2(avail.x.max(300.0), (avail.y - 8.0).max(260.0));
    state.cursor_norm = draw_follow_dot_arena(ui, &state.session, state.recording, pal, arena_size);

    action
}

pub fn finalize_named(prof: &SurfaceProfile, name: &str, desc: &str) -> SurfaceProfile {
    let mut saved = prof.clone();
    let trimmed = name.trim();
    if !trimmed.is_empty() {
        saved.name = trimmed.to_string();
    }
    if !desc.trim().is_empty() {
        saved.description = desc.trim().to_string();
    }
    saved
}
