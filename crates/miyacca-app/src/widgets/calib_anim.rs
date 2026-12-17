use crate::style::Palette;
use eframe::egui::{
    self, Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2 as EguiVec2,
};
use miyacca_core::{CalibrationPhase, CalibrationSession};
use std::f32::consts::{FRAC_PI_2, TAU};

pub struct ArenaOutput {
    pub cursor_norm: Option<(f32, f32)>,
    pub clicked_waypoint: Option<[f32; 2]>,
}

/// Renders the interactive Follow-the-Dot calibration arena (partial, full-screen, or custom-path edit).
pub fn draw_follow_dot_arena(
    ui: &mut egui::Ui,
    session: &CalibrationSession,
    recording: bool,
    edit_waypoints: Option<&[[f32; 2]]>,
    pal: &Palette,
    size: EguiVec2,
) -> ArenaOutput {
    let sense = if edit_waypoints.is_some() {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let painter = ui.painter_at(rect);
    let time = ui.input(|i| i.time) as f32;
    if recording {
        ui.ctx().request_repaint();
    }

    painter.rect(
        rect,
        CornerRadius::same(10),
        pal.bg_panel,
        Stroke::new(
            1.2_f32,
            if edit_waypoints.is_some() || recording {
                pal.accent_main
            } else {
                pal.border
            },
        ),
        egui::StrokeKind::Inside,
    );

    // Subtle 3x3 spatial zone grid showing surface coverage progress.
    let zone_counts = session.zone_sample_counts();
    let cell_w = rect.width() / 3.0;
    let cell_h = rect.height() / 3.0;
    for zy in 0..3 {
        for zx in 0..3 {
            let z_rect = Rect::from_min_size(
                Pos2::new(
                    rect.left() + zx as f32 * cell_w,
                    rect.top() + zy as f32 * cell_h,
                ),
                EguiVec2::new(cell_w, cell_h),
            );
            let cnt = zone_counts[zy * 3 + zx];
            if cnt > 0 {
                let alpha = ((cnt as f32 / 35.0).min(1.0) * 0.08).max(0.02);
                painter.rect_filled(
                    z_rect,
                    CornerRadius::ZERO,
                    pal.accent_main.gamma_multiply(alpha),
                );
            }
            painter.rect_stroke(
                z_rect,
                CornerRadius::ZERO,
                Stroke::new(0.5_f32, pal.border.gamma_multiply(0.55)),
                egui::StrokeKind::Inside,
            );
        }
    }

    let to_screen = |norm: (f32, f32)| -> Pos2 {
        Pos2::new(
            rect.center().x + norm.0 * (rect.width() * 0.48),
            rect.center().y + norm.1 * (rect.height() * 0.48),
        )
    };

    if let Some(wps) = edit_waypoints {
        if wps.len() >= 2 {
            let pts: Vec<Pos2> = wps.iter().map(|p| to_screen((p[0], p[1]))).collect();
            painter.add(egui::Shape::line(
                pts,
                Stroke::new(1.8_f32, pal.accent_main),
            ));
        }
        for (idx, p) in wps.iter().enumerate() {
            let sp = to_screen((p[0], p[1]));
            painter.circle_filled(sp, 7.0_f32, pal.accent_main);
            painter.text(
                sp + EguiVec2::new(0.0, -10.0),
                Align2::CENTER_BOTTOM,
                format!("{}", idx + 1),
                FontId::monospace(10.0),
                pal.text_primary,
            );
        }
        let clicked_waypoint = if resp.clicked() {
            resp.interact_pointer_pos().map(|p| {
                [
                    ((p.x - rect.center().x) / (rect.width() * 0.48)).clamp(-0.85, 0.85),
                    ((p.y - rect.center().y) / (rect.height() * 0.48)).clamp(-0.85, 0.85),
                ]
            })
        } else {
            None
        };
        return ArenaOutput {
            cursor_norm: None,
            clicked_waypoint,
        };
    }

    // Preview ghost path for active stage.
    let guide_pts: Vec<Pos2> = session
        .sample_preview_path(96)
        .into_iter()
        .map(to_screen)
        .collect();
    painter.add(egui::Shape::line(
        guide_pts,
        Stroke::new(1.5_f32, pal.border),
    ));

    if session.target_trail.len() >= 2 {
        let t_pts: Vec<Pos2> = session
            .target_trail
            .iter()
            .copied()
            .map(to_screen)
            .collect();
        painter.add(egui::Shape::line(
            t_pts,
            Stroke::new(1.8_f32, pal.accent_main.gamma_multiply(0.45)),
        ));
    }
    if session.cursor_trail.len() >= 2 {
        let c_pts: Vec<Pos2> = session
            .cursor_trail
            .iter()
            .copied()
            .map(to_screen)
            .collect();
        painter.add(egui::Shape::line(
            c_pts,
            Stroke::new(2.0_f32, pal.text_primary.gamma_multiply(0.85)),
        ));
    }

    let target = session.current_target();
    let target_px = to_screen(target.pos);
    let lock_r_px = session.params.lock_radius_norm * (rect.width().min(rect.height()) * 0.48);
    let is_countdown = session.phase == CalibrationPhase::Countdown;
    let ring_color = if !recording {
        pal.text_muted
    } else if is_countdown || session.is_locked {
        pal.accent_main
    } else {
        pal.accent_warn
    };

    let pulse = if recording {
        1.0 + 0.06 * (time * 5.0).sin()
    } else {
        1.0
    };
    painter.circle_stroke(
        target_px,
        lock_r_px * pulse,
        Stroke::new(1.6_f32, ring_color.gamma_multiply(0.75)),
    );

    // Discrete dwell-confirm progress ring (fills cleanly around the target lock ring).
    if target.is_snap_target && recording && !is_countdown && session.dwell_progress > 0.01 {
        let arc_segs = ((session.dwell_progress * 36.0).ceil() as usize).clamp(2, 36);
        let arc_pts: Vec<Pos2> = (0..=arc_segs)
            .map(|i| {
                let frac = (i as f32 / arc_segs as f32) * session.dwell_progress;
                let a = -FRAC_PI_2 + frac * TAU;
                Pos2::new(
                    target_px.x + a.cos() * (lock_r_px + 3.0),
                    target_px.y + a.sin() * (lock_r_px + 3.0),
                )
            })
            .collect();
        painter.add(egui::Shape::line(
            arc_pts,
            Stroke::new(3.0_f32, pal.accent_main),
        ));
    }

    if target.is_snap_target {
        let cr = 13.0_f32;
        painter.line_segment(
            [
                Pos2::new(target_px.x - cr, target_px.y),
                Pos2::new(target_px.x + cr, target_px.y),
            ],
            Stroke::new(1.4_f32, ring_color),
        );
        painter.line_segment(
            [
                Pos2::new(target_px.x, target_px.y - cr),
                Pos2::new(target_px.x, target_px.y + cr),
            ],
            Stroke::new(1.4_f32, ring_color),
        );
        if let Some((cur_wp, tot_wp)) = session.discrete_target_progress() {
            painter.text(
                Pos2::new(target_px.x, target_px.y + lock_r_px + 10.0),
                Align2::CENTER_TOP,
                format!("Target {cur_wp}/{tot_wp}"),
                FontId::monospace(10.5),
                pal.text_muted,
            );
        }
    }

    painter.circle_filled(target_px, 8.0_f32, ring_color);
    painter.circle_filled(target_px, 3.0_f32, pal.bg_primary);

    if recording && !is_countdown && session.waiting_for_cursor {
        painter.text(
            Pos2::new(target_px.x, target_px.y - lock_r_px - 10.0),
            Align2::CENTER_BOTTOM,
            "Waiting — catch up to dot",
            FontId::proportional(11.5),
            pal.accent_warn,
        );
    }

    let pointer_pos = resp
        .hover_pos()
        .or_else(|| ui.input(|i| i.pointer.latest_pos()));

    let mut cursor_norm = None;
    if let Some(p) = pointer_pos {
        if rect.contains(p) {
            if recording && !is_countdown {
                let tether_color = if session.waiting_for_cursor {
                    pal.accent_warn.gamma_multiply(0.85)
                } else {
                    ring_color.gamma_multiply(0.65)
                };
                painter.line_segment([p, target_px], Stroke::new(1.2_f32, tether_color));
            }
            painter.circle_stroke(p, 6.0_f32, Stroke::new(1.5_f32, pal.text_primary));
            painter.circle_filled(p, 2.0_f32, pal.text_primary);

            cursor_norm = Some((
                ((p.x - rect.center().x) / (rect.width() * 0.48)).clamp(-1.0, 1.0),
                ((p.y - rect.center().y) / (rect.height() * 0.48)).clamp(-1.0, 1.0),
            ));
        }
    }

    // 3-2-1 Countdown overlay rendered cleanly over arena center.
    if is_countdown {
        let rem = session.countdown_remaining_secs.max(0.01);
        let secs_digit = rem.ceil() as u32;
        let frac = rem.fract();
        let sweep = if frac < 1e-3 { 1.0 } else { frac };
        let c = rect.center();
        let badge_r = 38.0_f32;
        painter.circle_filled(c, badge_r, pal.bg_primary.gamma_multiply(0.88));
        painter.circle_stroke(c, badge_r, Stroke::new(1.2_f32, pal.border));

        let segs = ((sweep * 40.0).ceil() as usize).clamp(2, 40);
        let cd_pts: Vec<Pos2> = (0..=segs)
            .map(|i| {
                let a = -FRAC_PI_2 + (i as f32 / segs as f32) * sweep * TAU;
                Pos2::new(c.x + a.cos() * badge_r, c.y + a.sin() * badge_r)
            })
            .collect();
        painter.add(egui::Shape::line(
            cd_pts,
            Stroke::new(3.0_f32, pal.accent_main),
        ));
        painter.text(
            c,
            Align2::CENTER_CENTER,
            format!("{secs_digit}"),
            FontId::proportional(30.0),
            pal.accent_main,
        );
        painter.text(
            Pos2::new(c.x, c.y + badge_r + 14.0),
            Align2::CENTER_TOP,
            "Place cursor near the dot — starting soon",
            FontId::proportional(12.5),
            pal.text_primary,
        );
    }

    ArenaOutput {
        cursor_norm,
        clicked_waypoint: None,
    }
}
