use crate::style::Palette;
use eframe::egui::{
    self, Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2 as EguiVec2,
};
use miyacca_core::CalibrationSession;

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
    let ring_color = if !recording {
        pal.text_muted
    } else if session.is_locked {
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
    }
    painter.circle_filled(target_px, 8.0_f32, ring_color);
    painter.circle_filled(target_px, 3.0_f32, pal.bg_primary);

    let pointer_pos = resp
        .hover_pos()
        .or_else(|| ui.input(|i| i.pointer.latest_pos()));

    let mut cursor_norm = None;
    if let Some(p) = pointer_pos {
        if rect.contains(p) {
            if recording {
                painter.line_segment(
                    [p, target_px],
                    Stroke::new(1.1_f32, ring_color.gamma_multiply(0.65)),
                );
            }
            painter.circle_stroke(p, 6.0_f32, Stroke::new(1.5_f32, pal.text_primary));
            painter.circle_filled(p, 2.0_f32, pal.text_primary);

            cursor_norm = Some((
                ((p.x - rect.center().x) / (rect.width() * 0.48)).clamp(-1.0, 1.0),
                ((p.y - rect.center().y) / (rect.height() * 0.48)).clamp(-1.0, 1.0),
            ));
        }
    }

    ArenaOutput {
        cursor_norm,
        clicked_waypoint: None,
    }
}
