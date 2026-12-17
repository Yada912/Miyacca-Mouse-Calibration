use crate::style::Palette;
use crate::widgets::icons::{paint_icon, IconKind};
use crate::widgets::polar_diff::draw_polar_mini;
use eframe::egui::{self, CornerRadius, Margin, RichText, Sense, Stroke};
use miyacca_core::{diff_summary, SurfaceProfile, UiThemePreset};

/// Renders a tactile Preset Card showing its Surface Fingerprint, Name, Description, and key stats.
pub fn draw_preset_card(
    ui: &mut egui::Ui,
    profile: &SurfaceProfile,
    is_active: bool,
    theme: &UiThemePreset,
    pal: &Palette,
    card_width: f32,
) -> egui::Response {
    let diff = diff_summary(profile);
    let border_color = if is_active {
        pal.accent_main
    } else {
        pal.border
    };
    let bg = if is_active {
        pal.bg_panel
    } else {
        pal.bg_surface
    };

    let frame = egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(
            if is_active { 1.6_f32 } else { 1.0_f32 },
            border_color,
        ))
        .corner_radius(CornerRadius::same(theme.geometry.corner_radius))
        .inner_margin(Margin::same(10));

    let resp = frame
        .show(ui, |ui| {
            ui.set_width((card_width - 22.0).max(180.0));
            ui.horizontal_top(|ui| {
                draw_polar_mini(ui, profile, pal, 56.0);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&profile.name)
                                .strong()
                                .color(pal.text_primary),
                        );
                        if is_active {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let (irec, _) = ui.allocate_exact_size(
                                        egui::vec2(12.0, 12.0),
                                        Sense::hover(),
                                    );
                                    paint_icon(
                                        ui.painter(),
                                        irec.center(),
                                        12.0,
                                        IconKind::Check,
                                        pal.accent_main,
                                    );
                                },
                            );
                        }
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(&profile.description)
                                .small()
                                .color(pal.text_muted),
                        )
                        .wrap(),
                    );
                    ui.add_space(3.0);
                    ui.small(
                        RichText::new(format!(
                            "Gain {:+.0}%  |  Y/X {:+.0}%  |  Tilt {:+.1}°  |  Zone {:.0}%",
                            diff.overall_pct,
                            diff.yx_pct,
                            diff.rotation_deg,
                            diff.zone_consistency_pct
                        ))
                        .monospace()
                        .color(if is_active {
                            pal.accent_main
                        } else {
                            pal.text_muted
                        }),
                    );
                });
            });
        })
        .response
        .interact(Sense::click());

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
