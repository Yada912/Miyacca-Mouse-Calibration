use crate::style::Palette;
use eframe::egui::{self, CornerRadius, Pos2, Sense, Stroke};
use miyacca_core::{CalibrationMode, CalibrationSession, COMPASS_ANGLES_DEG};
use std::f32::consts::TAU;

/// Draws an animated, minimal-text calibration guide with live user trail overlaid.
pub fn draw_calibration_animation(
    ui: &mut egui::Ui,
    session: &CalibrationSession,
    pal: &Palette,
    size: f32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let painter = ui.painter_at(rect);
    let time = ui.input(|i| i.time) as f32;
    ui.ctx().request_repaint();

    painter.rect(
        rect,
        CornerRadius::same(10),
        pal.bg_panel,
        Stroke::new(1.0_f32, pal.border),
        egui::StrokeKind::Inside,
    );

    let center = rect.center();
    let radius = size * 0.34;

    match session.mode {
        CalibrationMode::QuickCircle => {
            // Guide track ring.
            painter.circle_stroke(center, radius, Stroke::new(2.0_f32, pal.border));
            // Progress arc around outer ring.
            draw_progress_arc(
                &painter,
                center,
                radius + 12.0,
                session.progress(),
                pal.accent_main,
            );

            // Animated orbiting ghost cursor + fading tail.
            for step in (0..12).rev() {
                let t = time * 2.4 - (step as f32) * 0.08;
                let p = Pos2::new(center.x + t.cos() * radius, center.y + t.sin() * radius);
                let alpha = ((12 - step) as f32 / 12.0 * 0.85).clamp(0.1, 1.0);
                let r = if step == 0 { 7.0 } else { 4.0 };
                painter.circle_filled(p, r, pal.accent_main.gamma_multiply(alpha));
            }
        }
        CalibrationMode::EightWayCompass => {
            let active_idx = session.active_direction_index();
            for (idx, &deg) in COMPASS_ANGLES_DEG.iter().enumerate() {
                let rad = (deg as f32).to_radians();
                let dir = egui::vec2(rad.cos(), rad.sin());
                let p0 = center + dir * 18.0;
                let p1 = center + dir * (radius + 8.0);
                let stroke = if idx < active_idx {
                    Stroke::new(2.4_f32, pal.accent_main)
                } else if idx == active_idx {
                    Stroke::new(3.0_f32, pal.accent_warn)
                } else {
                    Stroke::new(1.2_f32, pal.border)
                };
                painter.line_segment([p0, p1], stroke);
            }
            // Animated sliding shuttle along the active spoke.
            let active_rad = (COMPASS_ANGLES_DEG[active_idx] as f32).to_radians();
            let phase = (time * 1.6) % 1.0;
            let dist = 18.0 + phase * (radius - 10.0);
            let shuttle = center + egui::vec2(active_rad.cos(), active_rad.sin()) * dist;
            painter.circle_filled(shuttle, 7.0, pal.accent_warn);
            draw_progress_arc(
                &painter,
                center,
                radius + 16.0,
                session.progress(),
                pal.accent_main,
            );
        }
        CalibrationMode::BaselineSwipe => {
            let left = Pos2::new(center.x - radius, center.y);
            let right = Pos2::new(center.x + radius, center.y);
            painter.line_segment([left, right], Stroke::new(2.5_f32, pal.border));
            painter.line_segment(
                [
                    Pos2::new(left.x, center.y - 16.0),
                    Pos2::new(left.x, center.y + 16.0),
                ],
                Stroke::new(2.0_f32, pal.text_muted),
            );
            painter.line_segment(
                [
                    Pos2::new(right.x, center.y - 16.0),
                    Pos2::new(right.x, center.y + 16.0),
                ],
                Stroke::new(2.0_f32, pal.text_muted),
            );
            // Oscillating horizontal dot between card-width endpoints.
            let t = (time * 2.2).sin();
            let dot = Pos2::new(center.x + t * radius, center.y);
            painter.circle_filled(dot, 7.5, pal.accent_main);
            draw_progress_arc(
                &painter,
                center,
                radius + 12.0,
                session.progress(),
                pal.accent_main,
            );
        }
    }

    // Overlay user's live physical motion trail inside the animation box.
    if session.trail.len() >= 2 {
        let pts: Vec<Pos2> = session
            .trail
            .iter()
            .map(|&(x, y)| Pos2::new(center.x + x * radius, center.y + y * radius))
            .collect();
        painter.add(egui::Shape::line(
            pts,
            Stroke::new(2.0_f32, pal.text_primary),
        ));
    }
}

fn draw_progress_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    progress: f32,
    color: egui::Color32,
) {
    let steps = 48;
    let max_step = ((steps as f32) * progress.clamp(0.0, 1.0)).round() as usize;
    if max_step < 2 {
        return;
    }
    let start = -std::f32::consts::FRAC_PI_2;
    let pts: Vec<Pos2> = (0..=max_step)
        .map(|i| {
            let a = start + (i as f32 / steps as f32) * TAU;
            Pos2::new(center.x + a.cos() * radius, center.y + a.sin() * radius)
        })
        .collect();
    painter.add(egui::Shape::line(pts, Stroke::new(3.0_f32, color)));
}
