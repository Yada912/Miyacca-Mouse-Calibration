use crate::style::{panel_frame, Palette};
use crate::widgets::calib_anim::draw_follow_dot_arena;
use crate::widgets::icons::{icon_pill_button, keycap_badge, IconKind, PillStyle};
use crate::widgets::polar_diff::draw_polar_and_pad;
use eframe::egui::{self, RichText};
use miyacca_core::{
    ArenaSize, CalibrationParams, CalibrationPath, CalibrationPhase, CalibrationSession,
    CustomCalibrationPath, DeviceKind, SurfaceProfile, UiThemePreset,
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
    pub editing_custom_path: bool,
    pub draft_custom: CustomCalibrationPath,
    pub cursor_norm: Option<(f32, f32)>,
}

impl Default for CalibrateState {
    fn default() -> Self {
        let params = CalibrationParams::default();
        let draft_custom = CustomCalibrationPath::empty_draft();
        Self {
            session: CalibrationSession::new(params.clone()),
            params,
            recording: false,
            fullscreen_active: false,
            profile_name: "My Surface".to_string(),
            profile_desc: String::new(),
            device_kind: DeviceKind::StandardMouse,
            preview_profile: None,
            show_advanced: false,
            editing_custom_path: false,
            draft_custom,
            cursor_norm: None,
        }
    }
}

impl CalibrateState {
    pub fn reset_session(&mut self) {
        self.recording = false;
        self.preview_profile = None;
        self.params.custom_path = if self.draft_custom.waypoints.len() >= 2 {
            Some(self.draft_custom.clone())
        } else {
            None
        };
        self.session = CalibrationSession::new(self.params.clone());
    }

    pub fn set_path(&mut self, path: CalibrationPath) {
        self.params.path = path;
        if path != CalibrationPath::Custom {
            self.editing_custom_path = false;
        }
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
    DeactivateAll,
    ToggleCalibrationEnabled,
    SaveCustomPath(CustomCalibrationPath),
    SaveProfile(Box<SurfaceProfile>),
}

#[allow(clippy::too_many_arguments)]
pub fn render_calibrate(
    ui: &mut egui::Ui,
    state: &mut CalibrateState,
    calibration_enabled: bool,
    active_surface_name: &str,
    active_style_name: &str,
    style_enabled: bool,
    saved_custom_paths: &[CustomCalibrationPath],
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

        // Top HUD: Explicit Deactivate, Path Modes, Full-Screen toggle.
        ui.horizontal_wrapped(|ui| {
            let active_fg = if calibration_enabled {
                pal.accent_main
            } else {
                pal.accent_warn
            };
            let active_lbl = if state.recording {
                "Measuring Raw"
            } else if calibration_enabled {
                "Deactivate"
            } else {
                "Deactivated"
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
            .on_hover_text("Turn off all active calibration & style output (1.0x Normal).")
            .clicked()
            {
                action = if calibration_enabled {
                    CalibrateAction::DeactivateAll
                } else {
                    CalibrateAction::ToggleCalibrationEnabled
                };
            }

            ui.add_space(6.0);
            for (i, path) in CalibrationPath::ALL.iter().enumerate() {
                let lbl = format!("[{}] {}", i + 1, path.label());
                if ui
                    .selectable_label(state.params.path == *path, lbl)
                    .on_hover_text(path.cue())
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
                .on_hover_text("Expand calibration arena across the entire monitor to sample edge & corner zones accurately.")
                .clicked()
                {
                    state.editing_custom_path = false;
                    state.params.arena_size = ArenaSize::FullScreen;
                    state.fullscreen_active = true;
                }
            });
        });

        // Stage & Active Selection Banner (explains clearly what is selected and currently being done).
        let (stage_name, stage_desc, stage_i, stage_n) = state.session.stage_info();
        ui.add_space(4.0);
        egui::Frame::new()
            .fill(pal.bg_panel)
            .stroke(egui::Stroke::new(1.0_f32, pal.border))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("Stage {stage_i}/{stage_n}: {stage_name}"))
                            .strong()
                            .color(pal.accent_main),
                    );
                    ui.label(RichText::new(format!("— {stage_desc}")).color(pal.text_primary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let style_txt = if style_enabled {
                            active_style_name
                        } else {
                            "Style OFF"
                        };
                        ui.small(
                            RichText::new(format!("Selected: {active_surface_name} | {style_txt}"))
                                .color(pal.text_muted),
                        );
                    });
                });
            });

        // False-Positive Auto-Pause Warning Banner.
        if let Some(warn_msg) = state.session.false_positive_warning.clone() {
            ui.add_space(4.0);
            egui::Frame::new()
                .fill(pal.accent_warn.gamma_multiply(0.14))
                .stroke(egui::Stroke::new(1.2_f32, pal.accent_warn))
                .corner_radius(egui::CornerRadius::same(6))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(warn_msg).color(pal.accent_warn).strong());
                        ui.small(format!(
                            "(Discarded {} outlier/idle frames)",
                            state.session.discarded_false_positives
                        ));
                        if ui.small_button("Dismiss & Resume").clicked() {
                            state.session.start_with_countdown();
                            state.recording = true;
                        }
                    });
                });
        }

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            keycap_badge(ui, "Space", "Start/Pause", pal);
            keycap_badge(ui, "R", "Restart", pal);
            keycap_badge(ui, "F", "Full-Screen", pal);
            keycap_badge(ui, "1-7", "Mode", pal);
            keycap_badge(ui, "Enter", "Save", pal);
        });

        ui.add_space(6.0);
        let avail_w = ui.available_width().max(420.0);
        let left_w = (avail_w * 0.62 - 8.0).max(260.0);
        let right_w = (avail_w - left_w - 10.0).max(180.0);

        ui.horizontal_top(|ui| {
            // Left: Interactive Follow-the-Dot Arena + Dual Progress Bars.
            ui.vertical(|ui| {
                ui.set_width(left_w);
                let arena_h = (left_w * 0.68).clamp(240.0, 360.0);
                let edit_slice = if state.editing_custom_path {
                    Some(state.draft_custom.waypoints.as_slice())
                } else {
                    None
                };
                let out = draw_follow_dot_arena(
                    ui,
                    &state.session,
                    state.recording,
                    edit_slice,
                    pal,
                    egui::vec2(left_w, arena_h),
                );
                state.cursor_norm = out.cursor_norm;
                if let Some(wp) = out.clicked_waypoint {
                    state.draft_custom.waypoints.push(wp);
                    state.params.custom_path = Some(state.draft_custom.clone());
                    state.session.params.custom_path = Some(state.draft_custom.clone());
                }

                ui.add_space(5.0);
                let prog_txt = if state.session.phase == CalibrationPhase::Countdown {
                    format!(
                        "Starting in {}...  (Place cursor near the dot)",
                        state.session.countdown_remaining_secs.ceil() as u32
                    )
                } else if let Some((cur_t, tot_t)) = state.session.discrete_target_progress() {
                    format!(
                        "Stage Progress: {:.0}%  |  Target {cur_t}/{tot_t} (Hold briefly to lock)",
                        state.session.progress() * 100.0
                    )
                } else if state.session.waiting_for_cursor && state.recording {
                    format!(
                        "Stage Progress: {:.0}%  |  Waiting for cursor to catch up...",
                        state.session.progress() * 100.0
                    )
                } else {
                    format!(
                        "Path Progress: {:.0}%  |  {:.1}s valid · {} samples (discarded {})",
                        state.session.progress() * 100.0,
                        state.session.elapsed_valid_secs,
                        state.session.sample_count,
                        state.session.discarded_false_positives
                    )
                };
                ui.add(egui::ProgressBar::new(state.session.progress()).text(prog_txt));
                ui.add_space(3.0);
                let lock_pct = state.session.lock_accuracy_pct();
                ui.add(
                    egui::ProgressBar::new((lock_pct / 100.0).clamp(0.0, 1.0)).text(format!(
                        "Lock Quality: {:.0}% (Target Threshold: {:.0}%)",
                        lock_pct, state.params.target_lock_threshold_pct
                    )),
                );
            });

            // Right: Transport + Pipeline Parameters + Custom Path Editor.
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
                    .on_hover_text("Begin with a 3-2-1 countdown (or pause tracking while keeping progress).")
                    .clicked()
                    {
                        if state.recording {
                            state.session.pause();
                            state.recording = false;
                        } else {
                            if state.session.is_complete() {
                                state.reset_session();
                            }
                            state.editing_custom_path = false;
                            state.session.start_with_countdown();
                            state.recording = true;
                        }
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
                    .on_hover_text("Clear recorded samples and restart the current path from 0%.")
                    .clicked()
                    {
                        state.reset_session();
                    }
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.small("Name:")
                        .on_hover_text("Saved profile name shown on Dashboard and Profiles tabs.");
                    ui.text_edit_singleline(&mut state.profile_name)
                        .on_hover_text("Enter a descriptive surface name (e.g. Pine Desk, Hotel Desk).");
                });
                ui.horizontal(|ui| {
                    ui.small("Notes:")
                        .on_hover_text("Optional notes describing the surface texture or grip.");
                    ui.text_edit_singleline(&mut state.profile_desc)
                        .on_hover_text("Leave blank to auto-fill lock quality and zone consistency stats.");
                });
                ui.horizontal(|ui| {
                    ui.small("Mouse:")
                        .on_hover_text("Hardware form factor classification for metadata.");
                    egui::ComboBox::from_id_salt("cal_device_kind")
                        .selected_text(state.device_kind.label())
                        .show_ui(ui, |ui| {
                            for kind in DeviceKind::standard_variants() {
                                let label = kind.label().to_string();
                                ui.selectable_value(&mut state.device_kind, kind, label);
                            }
                        })
                        .response
                        .on_hover_text("Select Standard Mouse, Vertical Mouse, Trackball, or High-Polling Wireless.");
                });

                ui.separator();
                ui.label(RichText::new("Calibration Pipeline").strong())
                    .on_hover_text("Controls closed-loop dot pacing, dwell confirmation, and Savitzky-Golay outlier rejection.");
                if ui
                    .add(
                        egui::Slider::new(&mut state.params.target_speed, 0.4..=1.8)
                            .text("Base Pace"),
                    )
                    .on_hover_text("Nominal dot glide speed on continuous paths (dot still waits automatically if you fall behind).")
                    .changed()
                {
                    state.session.params.target_speed = state.params.target_speed;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut state.params.target_lock_threshold_pct, 40.0..=95.0)
                            .text("Lock Threshold %"),
                    )
                    .on_hover_text("Minimum lock-ring accuracy target to ensure high-confidence calibration.")
                    .changed()
                {
                    state.session.params.target_lock_threshold_pct =
                        state.params.target_lock_threshold_pct;
                }

                ui.small(
                    RichText::new(format!(
                        "SG Vel: {:.2}  |  Peak Jerk: {:.0}  |  Submovements: {}",
                        state.session.last_kinematics.speed,
                        state.session.peak_jerk,
                        state.session.submovement_count
                    ))
                    .color(pal.text_muted),
                )
                .on_hover_text(
                    "Live 7-point Savitzky-Golay + Kalman kinematics:\nSG Vel: smoothed tracking velocity (norm/s).\nPeak Jerk: peak 3rd derivative (indicates snappy acceleration changes).\nSubmovements: detected corrective micro-adjustments during target approach.",
                );

                ui.checkbox(&mut state.show_advanced, "Pacing, Guard & Solver Settings")
                    .on_hover_text("Expand fine controls for countdown, dwell time, false-positive guard, and solver smoothing.");
                if state.show_advanced {
                    ui.add(
                        egui::Slider::new(&mut state.params.countdown_secs, 0.0..=5.0)
                            .text("Countdown (s)"),
                    )
                    .on_hover_text("3-2-1 prep timer before recording and idle guards start.");
                    ui.add(
                        egui::Slider::new(&mut state.params.dwell_confirm_secs, 0.06..=0.40)
                            .text("Snap Dwell (s)"),
                    )
                    .on_hover_text("Hold duration inside the lock ring before advancing to the next Point Snap or 8-Way Star target.");
                    ui.add(
                        egui::Slider::new(&mut state.params.lock_radius_norm, 0.08..=0.35)
                            .text("Lock Radius"),
                    )
                    .on_hover_text("Normalized ring radius around the target dot (larger = more forgiving tether).");
                    ui.add(
                        egui::Slider::new(&mut state.params.idle_pause_secs, 1.0..=6.0)
                            .text("Idle Pause (s)"),
                    )
                    .on_hover_text("Pauses calibration automatically if the mouse sits motionless for this long.");
                    ui.add(
                        egui::Slider::new(&mut state.params.outlier_reject_sigma, 1.5..=4.0)
                            .text("Outlier Sigma"),
                    )
                    .on_hover_text("Maximum error multiple before discarding off-target motion as false positives.");
                    let mut smooth_p = state.params.curve_smooth_passes as u32;
                    if ui
                        .add(egui::Slider::new(&mut smooth_p, 0..=3).text("Curve Smooth"))
                        .on_hover_text("Circular 3-tap smoothing passes across the 16 polar direction bins.")
                        .changed()
                    {
                        state.params.curve_smooth_passes = smooth_p as u8;
                    }
                    ui.checkbox(
                        &mut state.params.enable_drift_correction,
                        "Per-Direction Tilt Correction",
                    )
                    .on_hover_text("Compensates lateral desk grain slant and cross-track angle bias.");
                    ui.checkbox(
                        &mut state.params.enable_speed_comp,
                        "Velocity Drop-Off Compensation",
                    )
                    .on_hover_text("Boosts high-speed flick gain if fast strokes under-track relative to slow strokes.");
                    state.session.params = state.params.clone();
                }

                if state.params.path == CalibrationPath::Custom {
                    ui.separator();
                    ui.label(RichText::new("Custom Path Designer").strong());
                    ui.horizontal_wrapped(|ui| {
                        egui::ComboBox::from_id_salt("saved_custom_paths")
                            .selected_text(&state.draft_custom.name)
                            .show_ui(ui, |ui| {
                                for cp in saved_custom_paths {
                                    if ui
                                        .selectable_label(state.draft_custom.id == cp.id, &cp.name)
                                        .clicked()
                                    {
                                        state.draft_custom = cp.clone();
                                        state.reset_session();
                                    }
                                }
                            });
                        ui.checkbox(&mut state.editing_custom_path, "Click Arena to Add Points");
                    });
                    ui.horizontal(|ui| {
                        ui.small("Path Name:");
                        ui.text_edit_singleline(&mut state.draft_custom.name);
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut state.draft_custom.snap_mode, "Point Snap");
                        ui.checkbox(&mut state.draft_custom.loop_path, "Loop");
                        if ui.small_button("Undo").clicked()
                            && !state.draft_custom.waypoints.is_empty()
                        {
                            state.draft_custom.waypoints.pop();
                        }
                        if ui.small_button("Clear").clicked() {
                            state.draft_custom.waypoints.clear();
                        }
                        if ui.small_button("Save Path").clicked() {
                            state.draft_custom.id = state
                                .draft_custom
                                .name
                                .to_ascii_lowercase()
                                .replace(' ', "-");
                            action = CalibrateAction::SaveCustomPath(state.draft_custom.clone());
                        }
                    });
                    state.params.custom_path = Some(state.draft_custom.clone());
                    state.session.params.custom_path = Some(state.draft_custom.clone());
                }

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            state.session.can_finish(),
                            egui::Button::new("Compute Preview"),
                        )
                        .on_hover_text("Solve directional gains, tilt, speed comp & 3x3 zone consistency from samples collected so far.")
                        .clicked()
                    {
                        state.compute_preview(baseline_counts);
                    }

                    if let Some(prof) = &state.preview_profile {
                        if ui
                            .button(RichText::new("Save & Activate [Enter]").color(pal.accent_main))
                            .on_hover_text("Save this surface profile to disk, set it active, and return to Dashboard.")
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
                "Deactivate"
            } else {
                "Deactivated"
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
                action = if calibration_enabled {
                    CalibrateAction::DeactivateAll
                } else {
                    CalibrateAction::ToggleCalibrationEnabled
                };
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
                if state.recording {
                    state.session.pause();
                    state.recording = false;
                } else {
                    if state.session.is_complete() {
                        state.reset_session();
                    }
                    state.session.start_with_countdown();
                    state.recording = true;
                }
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

            let (stage_name, _, stage_i, stage_n) = state.session.stage_info();
            ui.label(
                RichText::new(format!("Stage {stage_i}/{stage_n}: {stage_name}"))
                    .color(pal.accent_main),
            );

            let bar_lbl = if state.session.phase == CalibrationPhase::Countdown {
                format!(
                    "Starting in {}...",
                    state.session.countdown_remaining_secs.ceil() as u32
                )
            } else {
                format!(
                    "{:.0}% | Lock {:.0}%",
                    state.session.progress() * 100.0,
                    state.session.lock_accuracy_pct()
                )
            };
            ui.add(
                egui::ProgressBar::new(state.session.progress())
                    .desired_width(180.0)
                    .text(bar_lbl),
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

        if let Some(warn_msg) = &state.session.false_positive_warning {
            ui.small(RichText::new(warn_msg).color(pal.accent_warn));
        }
    });

    ui.add_space(4.0);
    let avail = ui.available_size();
    let arena_size = egui::vec2(avail.x.max(300.0), (avail.y - 8.0).max(260.0));
    let out = draw_follow_dot_arena(ui, &state.session, state.recording, None, pal, arena_size);
    state.cursor_norm = out.cursor_norm;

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
