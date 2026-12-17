use crate::style::{panel_frame, Palette};
use crate::widgets::calib_anim::draw_calibration_animation;
use eframe::egui::{self, RichText};
use miyacca_core::{
    CalibrationMode, CalibrationSession, DeviceKind, SurfaceProfile, UiThemePreset, COMPASS_LABELS,
};

pub struct CalibrateState {
    pub mode: CalibrationMode,
    pub recording: bool,
    pub session: CalibrationSession,
    pub profile_name: String,
    pub device_kind: DeviceKind,
    pub preview_profile: Option<SurfaceProfile>,
}

impl Default for CalibrateState {
    fn default() -> Self {
        Self {
            mode: CalibrationMode::QuickCircle,
            recording: false,
            session: CalibrationSession::new(CalibrationMode::QuickCircle),
            profile_name: "Travel Surface".to_string(),
            device_kind: DeviceKind::StandardMouse,
            preview_profile: None,
        }
    }
}

pub enum CalibrateAction {
    None,
    SaveProfile(Box<SurfaceProfile>),
    UpdateBaseline(f64),
}

pub fn render_calibrate(
    ui: &mut egui::Ui,
    state: &mut CalibrateState,
    baseline_counts: f64,
    theme: &UiThemePreset,
    pal: &Palette,
) -> CalibrateAction {
    let mut action = CalibrateAction::None;

    panel_frame(theme, pal).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new("Guided Surface Calibration").strong());
        ui.add_space(4.0);

        // Step 1: Pick gesture (minimal labels).
        ui.horizontal_wrapped(|ui| {
            ui.small("1. Gesture:");
            for mode in [
                CalibrationMode::QuickCircle,
                CalibrationMode::EightWayCompass,
                CalibrationMode::BaselineSwipe,
            ] {
                if ui
                    .selectable_label(state.mode == mode, mode.label())
                    .clicked()
                {
                    state.mode = mode;
                    state.recording = false;
                    state.preview_profile = None;
                    state.session = CalibrationSession::new(mode);
                }
            }
        });

        ui.add_space(8.0);
        ui.columns(2, |cols| {
            // Left: Animated visual guide.
            cols[0].vertical_centered(|ui| {
                let anim_size = (ui.available_width() - 12.0).clamp(180.0, 270.0);
                draw_calibration_animation(ui, &state.session, pal, anim_size);
            });

            // Right: Minimal clear step controls.
            cols[1].vertical(|ui| {
                let cue = match state.mode {
                    CalibrationMode::QuickCircle => "Trace 3-5 relaxed circles on your surface.",
                    CalibrationMode::EightWayCompass => {
                        let idx = state.session.active_direction_index();
                        let dir_label = COMPASS_LABELS[idx];
                        return_compass_hint(dir_label)
                    }
                    CalibrationMode::BaselineSwipe => {
                        "Slide horizontally once across a known span (e.g. a card width)."
                    }
                };
                ui.label(RichText::new(cue).color(pal.text_primary));
                ui.add_space(6.0);

                ui.add(
                    egui::ProgressBar::new(state.session.progress()).text(format!(
                        "{:.0}% ({} samples)",
                        state.session.progress() * 100.0,
                        state.session.sample_count
                    )),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    let btn_label = if state.recording {
                        "Pause Capture"
                    } else {
                        "Start Capture"
                    };
                    if ui
                        .button(RichText::new(btn_label).strong().color(pal.accent_main))
                        .clicked()
                    {
                        state.recording = !state.recording;
                    }
                    if ui.button("Reset").clicked() {
                        state.recording = false;
                        state.preview_profile = None;
                        state.session = CalibrationSession::new(state.mode);
                    }
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.small("Name:");
                    ui.text_edit_singleline(&mut state.profile_name);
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

                ui.add_space(8.0);
                if state.mode == CalibrationMode::BaselineSwipe {
                    if ui
                        .add_enabled(
                            state.session.can_finish(),
                            egui::Button::new("Set as Home Baseline"),
                        )
                        .clicked()
                    {
                        let measured = state.session.measured_baseline_counts();
                        state.recording = false;
                        action = CalibrateAction::UpdateBaseline(measured);
                    }
                } else {
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                state.session.can_finish(),
                                egui::Button::new("Compute & Preview"),
                            )
                            .clicked()
                        {
                            state.recording = false;
                            state.preview_profile = Some(state.session.finalize(
                                &state.profile_name,
                                baseline_counts,
                                state.device_kind.clone(),
                            ));
                        }
                        if let Some(prof) = &state.preview_profile {
                            if ui
                                .button(RichText::new("Save & Activate").color(pal.accent_main))
                                .clicked()
                            {
                                let mut saved = prof.clone();
                                saved.name = state.profile_name.trim().to_string();
                                if saved.name.is_empty() {
                                    saved.name = "Custom Surface".to_string();
                                }
                                action = CalibrateAction::SaveProfile(Box::new(saved));
                            }
                        }
                    });
                }
            });
        });
    });

    action
}

fn return_compass_hint(dir: &str) -> &'static str {
    match dir {
        "Up" => "Swipe steadily: UP",
        "Up-Right" => "Swipe steadily: UP-RIGHT",
        "Right" => "Swipe steadily: RIGHT",
        "Down-Right" => "Swipe steadily: DOWN-RIGHT",
        "Down" => "Swipe steadily: DOWN",
        "Down-Left" => "Swipe steadily: DOWN-LEFT",
        "Left" => "Swipe steadily: LEFT",
        _ => "Swipe steadily: UP-LEFT",
    }
}
