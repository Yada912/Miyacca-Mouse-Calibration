use crate::style::{panel_frame, Palette};
use crate::widgets::icons::{icon_pill_button, paint_icon, IconKind, PillStyle};
use crate::widgets::polar_diff::draw_polar_and_pad;
use crate::widgets::preset_card::draw_preset_card;
use crate::widgets::style_card::draw_style_card;
use eframe::egui::{self, Align2, FontId, Pos2, RichText, Sense, Stroke};
use miyacca_core::{
    diff_summary, AppConfig, BackendPreference, LayoutDirection, MicroDriftOffset, MouseDeviceSpec,
    PanelId, SurfaceProfile,
};
use miyacca_platform::BackendStatus;

pub enum DashboardAction {
    None,
    DeactivateAll,
    ToggleCalibration,
    DeactivateCalibration,
    ToggleStyle,
    DeactivateStyle,
    ToggleMicroDrift,
    ResetMicroDrift,
    SelectProfile(String),
    SelectStyle(String),
    SelectDevice(Option<String>),
    SetBackendPref(BackendPreference),
    OpenCalibrate,
    OpenProfiles,
    OpenStyles,
}

pub struct DashboardContext<'a> {
    pub config: &'a AppConfig,
    pub runtime_effective: &'a SurfaceProfile,
    pub drift_offset: MicroDriftOffset,
    pub backend_status: &'a BackendStatus,
    pub devices: &'a [MouseDeviceSpec],
    pub raw_speed_cps: f64,
    pub raw_trail: &'a [(f32, f32)],
    pub cal_trail: &'a [(f32, f32)],
}

pub fn render_dashboard(
    ui: &mut egui::Ui,
    ctx: &DashboardContext<'_>,
    pal: &Palette,
) -> DashboardAction {
    let mut action = DashboardAction::None;
    let theme = &ctx.config.active_theme;

    let visible: Vec<PanelId> = theme
        .layout
        .panel_order
        .iter()
        .copied()
        .filter(|id| !theme.layout.hidden_panels.contains(id))
        .collect();

    if visible.contains(&PanelId::StatusBar) {
        merge(&mut action, render_panel(ui, PanelId::StatusBar, ctx, pal));
        ui.add_space(6.0);
    }

    // Keep the Calibration <-> Styles Bridge full-width if visible so side-by-side connection graph shines.
    let bridge_visible = visible.contains(&PanelId::QuickPresets);
    let body_panels: Vec<PanelId> = visible
        .into_iter()
        .filter(|id| *id != PanelId::StatusBar && *id != PanelId::QuickPresets)
        .collect();

    match theme.layout.direction {
        LayoutDirection::Rows => {
            for p in body_panels {
                merge(&mut action, render_panel(ui, p, ctx, pal));
                ui.add_space(6.0);
            }
        }
        LayoutDirection::Columns => {
            let split = theme
                .layout
                .column_weights
                .first()
                .copied()
                .unwrap_or(0.48)
                .clamp(0.25, 0.75);
            let total_w = ui.available_width();
            let left_w = (total_w * split - 6.0).max(220.0);
            let right_w = (total_w * (1.0 - split) - 6.0).max(220.0);

            let (left_panels, right_panels): (Vec<_>, Vec<_>) = body_panels
                .into_iter()
                .enumerate()
                .partition(|(i, _)| i % 2 == 0);

            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(left_w);
                    for (_, p) in left_panels {
                        merge(&mut action, render_panel(ui, p, ctx, pal));
                        ui.add_space(6.0);
                    }
                });
                ui.vertical(|ui| {
                    ui.set_width(right_w);
                    for (_, p) in right_panels {
                        merge(&mut action, render_panel(ui, p, ctx, pal));
                        ui.add_space(6.0);
                    }
                });
            });
        }
    }

    if bridge_visible {
        ui.add_space(6.0);
        merge(
            &mut action,
            render_panel(ui, PanelId::QuickPresets, ctx, pal),
        );
    }

    action
}

fn render_panel(
    ui: &mut egui::Ui,
    id: PanelId,
    ctx: &DashboardContext<'_>,
    pal: &Palette,
) -> DashboardAction {
    let mut action = DashboardAction::None;
    let theme = &ctx.config.active_theme;
    let any_active = ctx.config.any_compensation_active();

    panel_frame(theme, pal).show(ui, |ui| {
        ui.set_width(ui.available_width());
        match id {
            PanelId::StatusBar => {
                ui.horizontal_wrapped(|ui| {
                    if any_active {
                        if icon_pill_button(
                            ui,
                            IconKind::Power,
                            "Deactivate All",
                            PillStyle {
                                active: true,
                                fg: pal.accent_warn,
                                fill: pal.accent_warn.gamma_multiply(0.14),
                                border: pal.accent_warn,
                                rounding: theme.geometry.corner_radius,
                            },
                        )
                        .on_hover_text("Immediately disables both Surface Calibration and Motion Style, restoring 1.0x Normal OS cursor behavior.")
                        .clicked()
                        {
                            action = DashboardAction::DeactivateAll;
                        }
                    } else if ctx.config.active_profile().is_some()
                        && icon_pill_button(
                            ui,
                            IconKind::Power,
                            "Activate Calibration",
                            PillStyle::tinted(true, pal.accent_main, theme.geometry.corner_radius),
                        )
                        .on_hover_text("Re-enables the selected Surface Calibration.")
                        .clicked()
                    {
                        action = DashboardAction::ToggleCalibration;
                    }

                    if icon_pill_button(
                        ui,
                        IconKind::Target,
                        "Calibrate / Recalibrate",
                        PillStyle::tinted(true, pal.accent_main, theme.geometry.corner_radius),
                    )
                    .on_hover_text("Open the user-paced Follow-the-Dot calibration arena to profile your current desk/surface.")
                    .clicked()
                    {
                        action = DashboardAction::OpenCalibrate;
                    }

                    let drift_on = ctx.config.passive_micro_drift_enabled;
                    let drift_lbl = if drift_on {
                        "Micro-Drift: ON"
                    } else {
                        "Micro-Drift: OFF"
                    };
                    let drift_style = if drift_on {
                        PillStyle::tinted(true, pal.accent_main, theme.geometry.corner_radius)
                    } else {
                        PillStyle::outline(
                            pal.text_primary,
                            pal.border,
                            pal,
                            theme.geometry.corner_radius,
                        )
                    };
                    if icon_pill_button(ui, IconKind::Radar, drift_lbl, drift_style)
                        .on_hover_text(
                            "Passive Continuous Micro-Drift Check: gently nudges Y/X, L/R, U/D & rotation in runtime memory as you move across slightly uneven surfaces. NEVER overwrites your saved profiles on disk.",
                        )
                        .clicked()
                    {
                        action = DashboardAction::ToggleMicroDrift;
                    }
                    if drift_on
                        && !ctx.drift_offset.is_neutral()
                        && ui
                            .small_button(RichText::new("Reset Drift").color(pal.accent_warn))
                            .on_hover_text(format!(
                                "Clear live runtime micro-drift offset ({}) back to your exact saved calibration.",
                                ctx.drift_offset.summary()
                            ))
                            .clicked()
                    {
                        action = DashboardAction::ResetMicroDrift;
                    }

                    ui.add_space(6.0);
                    let (s_rect, _) =
                        ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                    let status_color = if ctx.backend_status.is_warning() {
                        pal.accent_warn
                    } else {
                        pal.text_muted
                    };
                    paint_icon(
                        ui.painter(),
                        s_rect.center(),
                        14.0,
                        IconKind::Shield,
                        status_color,
                    );
                    ui.label(RichText::new(ctx.backend_status.summary()).color(status_color))
                        .on_hover_text("Active OS driver/hook status and anti-cheat safety state.");
                });

                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.small("Backend:")
                        .on_hover_text("Selects how calibrated gains are applied on Windows.");
                    for (pref, lbl, tip) in [
                        (
                            BackendPreference::RawAccelPreferred,
                            "Tier 2 RawAccel",
                            "Preferred: applies settings through signed kernel driver rawaccel.sys (>=1000ms rate limit, zero input injection).",
                        ),
                        (
                            BackendPreference::UserModeFallback,
                            "Tier 1 Fallback",
                            "Applies full 16-bin polar curve via WH_MOUSE_LL hook; automatically pauses whenever anti-cheat processes run.",
                        ),
                        (
                            BackendPreference::ObserveOnly,
                            "Observe Only",
                            "Read-only WM_INPUT telemetry preview with zero OS cursor modification.",
                        ),
                    ] {
                        if ui
                            .selectable_label(ctx.config.backend_preference == pref, lbl)
                            .on_hover_text(tip)
                            .clicked()
                        {
                            action = DashboardAction::SetBackendPref(pref);
                        }
                    }

                    ui.add_space(10.0);
                    let (m_rect, _) =
                        ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                    paint_icon(
                        ui.painter(),
                        m_rect.center(),
                        14.0,
                        IconKind::Mouse,
                        pal.text_muted,
                    );
                    let selected_label = ctx
                        .config
                        .selected_device_id
                        .as_ref()
                        .and_then(|id| ctx.devices.iter().find(|d| &d.id == id))
                        .map(|d| d.name.as_str())
                        .unwrap_or("All Mice (Default)");
                    egui::ComboBox::from_id_salt("dash_device_select")
                        .selected_text(selected_label)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(
                                    ctx.config.selected_device_id.is_none(),
                                    "All Mice (Default)",
                                )
                                .on_hover_text("Apply calibration equally to every connected pointing device.")
                                .clicked()
                            {
                                action = DashboardAction::SelectDevice(None);
                            }
                            for dev in ctx.devices {
                                let is_sel = ctx.config.selected_device_id.as_deref()
                                    == Some(dev.id.as_str());
                                if ui
                                    .selectable_label(is_sel, &dev.name)
                                    .on_hover_text(format!("Scope RawAccel device configuration to {} ({}).", dev.name, dev.vid_pid))
                                    .clicked()
                                {
                                    action = DashboardAction::SelectDevice(Some(dev.id.clone()));
                                }
                            }
                        })
                        .response
                        .on_hover_text("Choose whether calibration targets all mice or a specific Raw Input hardware ID.");
                });
            }
            PanelId::RawVsCalibrated => {
                let effective = ctx.runtime_effective;
                let diff = diff_summary(effective);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Raw vs Effective Output").strong());
                    ui.small(
                        RichText::new(format!("({})", effective.name)).color(pal.text_muted),
                    );
                });
                ui.add_space(4.0);

                egui::Grid::new("raw_vs_cal_grid")
                    .num_columns(3)
                    .spacing([14.0, 6.0])
                    .show(ui, |ui| {
                        ui.small(RichText::new("Metric").color(pal.text_muted));
                        ui.small(RichText::new("Raw Surface").color(pal.accent_warn));
                        ui.small(RichText::new("Effective Diff").color(pal.accent_main));
                        ui.end_row();

                        hover_row(
                            ui,
                            "Overall Gain",
                            "100.0%",
                            &format_signed_pct(diff.overall_pct),
                            "Global sensitivity scale relative to your normal 1.0x reference mousepad. Positive values speed up slow surfaces.",
                        );
                        hover_row(
                            ui,
                            "Y / X Ratio",
                            "1.00x",
                            &format_signed_pct(diff.yx_pct),
                            "Vertical-to-horizontal compensation. Fixes wood grain or fabric weave that drags vertically more than horizontally.",
                        );
                        hover_row(
                            ui,
                            "L / R Asymmetry",
                            "1.00x",
                            &format_signed_pct(diff.lr_pct),
                            "Left vs Right directional correction. Balances asymmetric sensor angle or tilted desk posture.",
                        );
                        hover_row(
                            ui,
                            "U / D Asymmetry",
                            "1.00x",
                            &format_signed_pct(diff.ud_pct),
                            "Up vs Down directional correction. Evens out forward/backward friction differences.",
                        );
                        hover_row(
                            ui,
                            "Axis Tilt",
                            "0.0 deg",
                            &format!("{:+.1} deg", diff.rotation_deg),
                            "Rotates your movement coordinate space so horizontal hand sweeps move horizontally on screen.",
                        );
                        hover_row(
                            ui,
                            "Speed Comp / Snap",
                            "0% / 0 deg",
                            &format!("{:+.0}% / {:.1} deg", diff.speed_comp_pct, diff.angle_snap_deg),
                            "Speed Comp restores counts lost on fast flicks; Angle Snap gently aligns near-cardinal lines when enabled by a Style.",
                        );
                        hover_row(
                            ui,
                            "Zone Consistency",
                            &format!("Spread {:.1}%", diff.directional_variance_pct),
                            &format!("{:.0}% (DZ {:.2})", diff.zone_consistency_pct, diff.micro_deadzone),
                            "Zone Consistency measures uniformity across the 3x3 desk grid; Micro-Deadzone suppresses resting sensor shimmer.",
                        );
                        hover_row(
                            ui,
                            "Live Raw Speed",
                            &format!("{:.0} cnt/s", ctx.raw_speed_cps),
                            effective.device_kind.label(),
                            "Real-time hardware delta velocity read passively from Windows Raw Input (WM_INPUT).",
                        );
                    });
            }
            PanelId::PolarDiff => {
                let effective = ctx.runtime_effective;
                ui.label(RichText::new("Surface Fingerprint & Live Pad").strong())
                    .on_hover_text("Compares uncalibrated physical surface distortion (warning ring) against net calibrated output (accent ring), plus live WM_INPUT vs compensated cursor paths.");
                ui.add_space(4.0);
                draw_polar_and_pad(
                    ui,
                    effective,
                    pal,
                    ctx.raw_trail,
                    ctx.cal_trail,
                    theme.layout.show_captions,
                );
            }
            PanelId::QuickPresets => {
                // Side-by-side Surface Calibrations <-> Motion Styles Bridge with connecting link graph!
                let avail = ui.available_width().max(320.0);
                let link_w = if avail >= 580.0 { 74.0 } else { 36.0 };
                let side_w = ((avail - link_w - 16.0) * 0.5).max(160.0);

                let active_prof_idx = ctx
                    .config
                    .profiles
                    .iter()
                    .position(|p| p.id == ctx.config.active_profile_id)
                    .unwrap_or(0);
                let active_style_idx = ctx
                    .config
                    .styles
                    .iter()
                    .position(|s| s.id == ctx.config.active_style_id)
                    .unwrap_or(0);

                let active_prof_name = ctx
                    .config
                    .active_profile()
                    .map(|p| p.name.as_str())
                    .unwrap_or("None");
                let active_style_name = ctx
                    .config
                    .active_style()
                    .map(|s| s.name.as_str())
                    .unwrap_or("None");
                let style_active_non_neutral = ctx.config.style_enabled
                    && ctx
                        .config
                        .active_style()
                        .map(|s| s.id != "neutral")
                        .unwrap_or(false);

                ui.horizontal_top(|ui| {
                    // Left: Surface Calibrations.
                    ui.vertical(|ui| {
                        ui.set_width(side_w);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Surface Calibrations").strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if !ctx.config.profiles.is_empty() {
                                    let lbl = if ctx.config.enabled { "Disable" } else { "Enable" };
                                    let fg = if ctx.config.enabled { pal.accent_warn } else { pal.accent_main };
                                    if ui.small_button(RichText::new(lbl).color(fg)).on_hover_text("Turn off Surface Calibration and revert surface tracking to 1.0x default.").clicked() {
                                        action = if ctx.config.enabled {
                                            DashboardAction::DeactivateCalibration
                                        } else {
                                            DashboardAction::ToggleCalibration
                                        };
                                    }
                                }
                                if ui
                                    .small_button(RichText::new("+ Calibrate").color(pal.accent_main))
                                    .on_hover_text("Launch the guided calibrator to measure a new surface profile.")
                                    .clicked()
                                {
                                    action = DashboardAction::OpenCalibrate;
                                }
                            });
                        });
                        ui.add_space(4.0);
                        if ctx.config.profiles.is_empty() {
                            panel_frame(theme, pal).show(ui, |ui| {
                                ui.set_width(side_w - 16.0);
                                ui.small(RichText::new("Clean slate: no calibrated surfaces saved yet.").color(pal.text_muted));
                                ui.add_space(4.0);
                                if ui.small_button(RichText::new("Start First Calibration").color(pal.accent_main)).clicked() {
                                    action = DashboardAction::OpenCalibrate;
                                }
                            });
                        } else {
                            for (i, prof) in ctx.config.profiles.iter().enumerate() {
                                let is_sel = ctx.config.enabled && i == active_prof_idx;
                                if draw_preset_card(ui, prof, is_sel, theme, pal, side_w).clicked() {
                                    action = DashboardAction::SelectProfile(prof.id.clone());
                                }
                                ui.add_space(4.0);
                            }
                        }
                    });

                    // Center: Link Graph Strip connecting active Calibration -> active Style.
                    draw_calibration_style_link(
                        ui,
                        link_w,
                        ctx.config.enabled && !ctx.config.profiles.is_empty(),
                        style_active_non_neutral,
                        active_prof_name,
                        active_style_name,
                        active_prof_idx,
                        ctx.config.profiles.len(),
                        active_style_idx,
                        ctx.config.styles.len(),
                        pal,
                    );

                    // Right: Motion Styles (Layer 2).
                    ui.vertical(|ui| {
                        ui.set_width(side_w);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Motion Styles").strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if !ctx.config.styles.is_empty() {
                                    let style_on = ctx.config.style_enabled;
                                    let lbl = if style_on { "Disable" } else { "Enable" };
                                    let fg = if style_on { pal.accent_warn } else { pal.accent_main };
                                    if ui.small_button(RichText::new(lbl).color(fg)).on_hover_text("Turn off Motion Style modifiers and use pure surface calibration only.").clicked() {
                                        action = if style_on {
                                            DashboardAction::DeactivateStyle
                                        } else {
                                            DashboardAction::ToggleStyle
                                        };
                                    }
                                }
                                if ui
                                    .small_button(RichText::new("+ Build Style").color(pal.accent_main))
                                    .on_hover_text("Open the Layer 2 Style Pipeline Builder to create ergonomic, precision, or acceleration profiles.")
                                    .clicked()
                                {
                                    action = DashboardAction::OpenStyles;
                                }
                            });
                        });
                        ui.add_space(4.0);
                        if ctx.config.styles.is_empty() {
                            panel_frame(theme, pal).show(ui, |ui| {
                                ui.set_width(side_w - 16.0);
                                ui.small(RichText::new("Clean slate: no motion styles created yet.").color(pal.text_muted));
                                ui.add_space(4.0);
                                if ui.small_button(RichText::new("Create Custom Style").color(pal.accent_main)).clicked() {
                                    action = DashboardAction::OpenStyles;
                                }
                            });
                        } else {
                            for (i, st) in ctx.config.styles.iter().enumerate() {
                                let is_sel = ctx.config.style_enabled && i == active_style_idx;
                                if draw_style_card(ui, st, is_sel, theme, pal, side_w).clicked() {
                                    action = DashboardAction::SelectStyle(st.id.clone());
                                }
                                ui.add_space(4.0);
                            }
                        }
                    });
                });
            }
            PanelId::AppRulesSummary => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Per-App Auto-Switch Rules").strong())
                        .on_hover_text("Automatically activate a saved surface profile or theme when a specific .exe window becomes active.");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button("Manage")
                            .on_hover_text("Add, edit, or toggle Per-App Auto-Switch rules.")
                            .clicked()
                        {
                            action = DashboardAction::OpenProfiles;
                        }
                    });
                });
                ui.add_space(4.0);
                if ctx.config.app_rules.is_empty() {
                    ui.small(RichText::new("No app rules configured.").color(pal.text_muted));
                } else {
                    for rule in ctx.config.app_rules.iter().take(4) {
                        let state = if rule.enabled { "ON" } else { "OFF" };
                        let prof_name = ctx
                            .config
                            .profiles
                            .iter()
                            .find(|p| p.id == rule.profile_id)
                            .map(|p| p.name.as_str())
                            .unwrap_or(&rule.profile_id);
                        ui.small(format!("[{state}] {} -> {}", rule.process_name, prof_name));
                    }
                }
            }
        }
    });

    action
}

#[allow(clippy::too_many_arguments)]
fn draw_calibration_style_link(
    ui: &mut egui::Ui,
    width: f32,
    cal_on: bool,
    style_on: bool,
    cal_name: &str,
    style_name: &str,
    cal_idx: usize,
    cal_len: usize,
    style_idx: usize,
    style_len: usize,
    pal: &Palette,
) {
    let max_rows = cal_len.max(style_len).max(2);
    let h = (max_rows as f32 * 76.0).clamp(160.0, 380.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, h), Sense::hover());
    let painter = ui.painter_at(rect);

    let y_left = rect.top() + 56.0 + (cal_idx as f32 * 74.0).min(h - 70.0);
    let y_right = rect.top() + 56.0 + (style_idx as f32 * 74.0).min(h - 70.0);
    let p0 = Pos2::new(rect.left() + 4.0, y_left);
    let p3 = Pos2::new(rect.right() - 4.0, y_right);
    let mid_x = rect.center().x;

    let linked_color = if cal_on && style_on {
        pal.accent_main
    } else if cal_on || style_on {
        pal.accent_warn
    } else {
        pal.border
    };

    // Draw smooth cubic Bezier connection line showing Surface Calibration -> Motion Style flow.
    let segs = 24;
    let mut pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let t = i as f32 / segs as f32;
        let u = 1.0 - t;
        let x =
            u * u * u * p0.x + 3.0 * u * u * t * mid_x + 3.0 * u * t * t * mid_x + t * t * t * p3.x;
        let y =
            u * u * u * p0.y + 3.0 * u * u * t * p0.y + 3.0 * u * t * t * p3.y + t * t * t * p3.y;
        pts.push(Pos2::new(x, y));
    }

    if cal_on && style_on {
        painter.add(egui::Shape::line(pts, Stroke::new(2.2_f32, linked_color)));
    } else {
        for pair in pts.chunks(2) {
            if pair.len() == 2 {
                painter.line_segment([pair[0], pair[1]], Stroke::new(1.5_f32, linked_color));
            }
        }
    }

    painter.circle_filled(
        p0,
        4.5_f32,
        if cal_on {
            pal.accent_main
        } else {
            pal.text_muted
        },
    );
    painter.circle_filled(
        p3,
        4.5_f32,
        if style_on {
            pal.accent_main
        } else {
            pal.text_muted
        },
    );

    let badge_y = (y_left + y_right) * 0.5 - 12.0;
    painter.text(
        Pos2::new(rect.center().x, badge_y),
        Align2::CENTER_CENTER,
        if cal_on && style_on {
            "LINKED"
        } else if cal_on {
            "CAL ONLY"
        } else if style_on {
            "STYLE ONLY"
        } else {
            "1:1 RAW"
        },
        FontId::monospace(9.0),
        linked_color,
    );

    resp.on_hover_text(format!(
        "Pipeline Link:\nLayer 1 (Surface): {} [{}]\nLayer 2 (Style): {} [{}]\n\nSurface Calibration fixes hardware/desk distortion first; Motion Style layers ergonomic/accessibility behavior on top.",
        cal_name,
        if cal_on { "ON" } else { "OFF" },
        style_name,
        if style_on { "ON" } else { "OFF" }
    ));
}

fn hover_row(ui: &mut egui::Ui, label: &str, raw_val: &str, cal_val: &str, help: &str) {
    ui.label(label).on_hover_text(help);
    ui.monospace(raw_val).on_hover_text(help);
    ui.monospace(cal_val).on_hover_text(help);
    ui.end_row();
}

fn format_signed_pct(pct: f64) -> String {
    if pct.abs() < 0.05 {
        "0.0% (Normal)".to_string()
    } else {
        format!("{pct:+.1}%")
    }
}

fn merge(a: &mut DashboardAction, b: DashboardAction) {
    if !matches!(b, DashboardAction::None) {
        *a = b;
    }
}
