use crate::style::{panel_frame, Palette};
use crate::widgets::icons::{icon_pill_button, paint_icon, IconKind, PillStyle};
use crate::widgets::polar_diff::draw_polar_and_pad;
use crate::widgets::preset_card::draw_preset_card;
use eframe::egui::{self, RichText};
use miyacca_core::{
    diff_summary, AppConfig, BackendPreference, LayoutDirection, MouseDeviceSpec, PanelId,
};
use miyacca_platform::BackendStatus;

pub enum DashboardAction {
    None,
    ToggleEnabled,
    SelectProfile(String),
    SelectDevice(Option<String>),
    SetBackendPref(BackendPreference),
    OpenCalibrate,
    OpenProfiles,
}

pub struct DashboardContext<'a> {
    pub config: &'a AppConfig,
    pub backend_status: &'a BackendStatus,
    pub devices: &'a [MouseDeviceSpec],
    pub active_app: &'a str,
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

    let body_panels: Vec<PanelId> = visible
        .into_iter()
        .filter(|id| *id != PanelId::StatusBar)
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

    panel_frame(theme, pal).show(ui, |ui| {
        ui.set_width(ui.available_width());
        match id {
            PanelId::StatusBar => {
                ui.horizontal_wrapped(|ui| {
                    let active_fg = if ctx.config.enabled {
                        pal.accent_main
                    } else {
                        pal.accent_warn
                    };
                    let active_label = if ctx.config.enabled {
                        "Active"
                    } else {
                        "Bypassed"
                    };
                    if icon_pill_button(
                        ui,
                        IconKind::Power,
                        active_label,
                        PillStyle {
                            active: ctx.config.enabled,
                            fg: active_fg,
                            fill: pal.bg_panel,
                            border: active_fg,
                            rounding: theme.geometry.corner_radius,
                        },
                    )
                    .clicked()
                    {
                        action = DashboardAction::ToggleEnabled;
                    }

                    if icon_pill_button(
                        ui,
                        IconKind::Target,
                        "Calibrate / Recalibrate",
                        PillStyle::tinted(true, pal.accent_main, theme.geometry.corner_radius),
                    )
                    .clicked()
                    {
                        action = DashboardAction::OpenCalibrate;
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
                    ui.label(RichText::new(ctx.backend_status.summary()).color(status_color));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.small(RichText::new("Kill-Switch: Ctrl+Alt+Esc").color(pal.text_muted));
                        if !ctx.active_app.is_empty() {
                            ui.label(
                                RichText::new(format!("App: {}", ctx.active_app))
                                    .color(pal.accent_main),
                            );
                        }
                    });
                });

                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.small("Backend:");
                    for (pref, lbl) in [
                        (BackendPreference::RawAccelPreferred, "Tier 2 RawAccel"),
                        (BackendPreference::UserModeFallback, "Tier 1 Fallback"),
                        (BackendPreference::ObserveOnly, "Observe Only"),
                    ] {
                        if ui
                            .selectable_label(ctx.config.backend_preference == pref, lbl)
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
                                .clicked()
                            {
                                action = DashboardAction::SelectDevice(None);
                            }
                            for dev in ctx.devices {
                                let is_sel = ctx.config.selected_device_id.as_deref()
                                    == Some(dev.id.as_str());
                                if ui.selectable_label(is_sel, &dev.name).clicked() {
                                    action = DashboardAction::SelectDevice(Some(dev.id.clone()));
                                }
                            }
                        });
                });
            }
            PanelId::RawVsCalibrated => {
                let prof = ctx.config.active_profile();
                let diff = diff_summary(prof);
                ui.label(RichText::new("Raw vs Calibrated").strong());
                ui.add_space(4.0);

                egui::Grid::new("raw_vs_cal_grid")
                    .num_columns(3)
                    .spacing([14.0, 6.0])
                    .show(ui, |ui| {
                        ui.small(RichText::new("Metric").color(pal.text_muted));
                        ui.small(RichText::new("Raw Surface").color(pal.accent_warn));
                        ui.small(RichText::new("Calibrated Diff").color(pal.accent_main));
                        ui.end_row();

                        ui.label("Overall Gain");
                        ui.monospace("100.0%");
                        ui.monospace(format_signed_pct(diff.overall_pct));
                        ui.end_row();

                        ui.label("Y / X Ratio");
                        ui.monospace("1.00x");
                        ui.monospace(format_signed_pct(diff.yx_pct));
                        ui.end_row();

                        ui.label("L / R Asymmetry");
                        ui.monospace("1.00x");
                        ui.monospace(format_signed_pct(diff.lr_pct));
                        ui.end_row();

                        ui.label("U / D Asymmetry");
                        ui.monospace("1.00x");
                        ui.monospace(format_signed_pct(diff.ud_pct));
                        ui.end_row();

                        ui.label("Axis Tilt");
                        ui.monospace("0.0 deg");
                        ui.monospace(format!("{:+.1} deg", diff.rotation_deg));
                        ui.end_row();

                        ui.label("Speed Comp / Snap");
                        ui.monospace("0% / 0°");
                        ui.monospace(format!(
                            "{:+.0}% / {:.1}°",
                            diff.speed_comp_pct, diff.angle_snap_deg
                        ));
                        ui.end_row();

                        ui.label("Zone Consistency");
                        ui.monospace(format!("Spread {:.1}%", diff.directional_variance_pct));
                        ui.monospace(format!(
                            "{:.0}% (DZ {:.2})",
                            diff.zone_consistency_pct, diff.micro_deadzone
                        ));
                        ui.end_row();

                        ui.label("Live Raw Speed");
                        ui.monospace(format!("{:.0} cnt/s", ctx.raw_speed_cps));
                        ui.monospace(prof.device_kind.label());
                        ui.end_row();
                    });
            }
            PanelId::PolarDiff => {
                let prof = ctx.config.active_profile();
                ui.label(RichText::new("Surface Fingerprint & Live Pad").strong());
                ui.add_space(4.0);
                draw_polar_and_pad(
                    ui,
                    prof,
                    pal,
                    ctx.raw_trail,
                    ctx.cal_trail,
                    theme.layout.show_captions,
                );
            }
            PanelId::QuickPresets => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Surface Calibrations").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button(RichText::new("+ Calibrate New").color(pal.accent_main))
                            .clicked()
                        {
                            action = DashboardAction::OpenCalibrate;
                        }
                    });
                });
                ui.add_space(4.0);

                let avail = ui.available_width().max(240.0);
                let cols = if avail >= 520.0 { 2 } else { 1 };
                let card_w = ((avail - (cols as f32 - 1.0) * 8.0) / cols as f32).max(200.0);

                for chunk in ctx.config.profiles.chunks(cols) {
                    ui.horizontal_top(|ui| {
                        for prof in chunk {
                            let active = prof.id == ctx.config.active_profile_id;
                            if draw_preset_card(ui, prof, active, theme, pal, card_w).clicked() {
                                action = DashboardAction::SelectProfile(prof.id.clone());
                            }
                        }
                    });
                    ui.add_space(4.0);
                }
            }
            PanelId::AppRulesSummary => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Per-App Auto-Switch Rules").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Manage").clicked() {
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
