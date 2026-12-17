use crate::style::Palette;
use eframe::egui::{
    self, Color32, CornerRadius, Margin, Painter, Pos2, RichText, Sense, Stroke, Vec2,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Power,
    Target,
    Radar,
    Layers,
    Sliders,
    Mouse,
    Expand,
    Compress,
    Play,
    Pause,
    Reset,
    Check,
    Shield,
    Info,
}

/// Paints an Apple-style minimalist vector icon (1.5pt rounded geometry).
pub fn paint_icon(painter: &Painter, center: Pos2, size: f32, kind: IconKind, color: Color32) {
    let r = size * 0.42;
    let st = Stroke::new(1.5_f32, color);
    match kind {
        IconKind::Power => {
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = -FRAC_PI_2 + 0.55 + (i as f32 / 16.0) * (TAU - 1.1);
                    Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r)
                })
                .collect();
            painter.add(egui::Shape::line(pts, st));
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y - r * 1.05),
                    Pos2::new(center.x, center.y - r * 0.1),
                ],
                st,
            );
        }
        IconKind::Target => {
            painter.circle_stroke(center, r, st);
            painter.circle_stroke(center, r * 0.52, st);
            painter.circle_filled(center, (r * 0.18).max(1.5), color);
        }
        IconKind::Radar => {
            painter.circle_stroke(center, r, st);
            painter.line_segment(
                [
                    Pos2::new(center.x - r, center.y),
                    Pos2::new(center.x + r, center.y),
                ],
                Stroke::new(1.0_f32, color.gamma_multiply(0.65)),
            );
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y - r),
                    Pos2::new(center.x, center.y + r),
                ],
                Stroke::new(1.0_f32, color.gamma_multiply(0.65)),
            );
            painter.line_segment(
                [center, Pos2::new(center.x + r * 0.72, center.y - r * 0.72)],
                st,
            );
        }
        IconKind::Layers => {
            let w = r * 0.95;
            let h = r * 0.36;
            let top = vec![
                Pos2::new(center.x, center.y - r * 0.85),
                Pos2::new(center.x + w, center.y - h * 0.9),
                Pos2::new(center.x, center.y + h * 0.1),
                Pos2::new(center.x - w, center.y - h * 0.9),
            ];
            painter.add(egui::Shape::closed_line(top, st));
            painter.line_segment(
                [
                    Pos2::new(center.x - w, center.y + h * 0.1),
                    Pos2::new(center.x, center.y + h * 1.1),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y + h * 1.1),
                    Pos2::new(center.x + w, center.y + h * 0.1),
                ],
                st,
            );
        }
        IconKind::Sliders => {
            for (i, knob) in [-0.35_f32, 0.4, -0.15].iter().enumerate() {
                let y = center.y + (i as f32 - 1.0) * (r * 0.72);
                painter.line_segment([Pos2::new(center.x - r, y), Pos2::new(center.x + r, y)], st);
                painter.circle_filled(Pos2::new(center.x + knob * r, y), 2.3_f32, color);
            }
        }
        IconKind::Mouse => {
            let rect = egui::Rect::from_center_size(center, Vec2::new(r * 1.35, r * 1.95));
            painter.rect_stroke(rect, CornerRadius::same(5), st, egui::StrokeKind::Middle);
            painter.line_segment(
                [
                    Pos2::new(center.x, rect.top() + 2.5),
                    Pos2::new(center.x, rect.top() + r * 0.7),
                ],
                st,
            );
        }
        IconKind::Expand => {
            let d = r * 0.85;
            painter.line_segment(
                [
                    Pos2::new(center.x + d * 0.2, center.y - d * 0.2),
                    Pos2::new(center.x + d, center.y - d),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x + d * 0.35, center.y - d),
                    Pos2::new(center.x + d, center.y - d),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x + d, center.y - d * 0.35),
                    Pos2::new(center.x + d, center.y - d),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x - d * 0.2, center.y + d * 0.2),
                    Pos2::new(center.x - d, center.y + d),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x - d * 0.35, center.y + d),
                    Pos2::new(center.x - d, center.y + d),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x - d, center.y + d * 0.35),
                    Pos2::new(center.x - d, center.y + d),
                ],
                st,
            );
        }
        IconKind::Compress => {
            let d = r * 0.85;
            painter.line_segment(
                [
                    Pos2::new(center.x + d, center.y - d),
                    Pos2::new(center.x + d * 0.2, center.y - d * 0.2),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x + d * 0.2, center.y - d * 0.75),
                    Pos2::new(center.x + d * 0.2, center.y - d * 0.2),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x + d * 0.75, center.y - d * 0.2),
                    Pos2::new(center.x + d * 0.2, center.y - d * 0.2),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x - d, center.y + d),
                    Pos2::new(center.x - d * 0.2, center.y + d * 0.2),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x - d * 0.2, center.y + d * 0.75),
                    Pos2::new(center.x - d * 0.2, center.y + d * 0.2),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x - d * 0.75, center.y + d * 0.2),
                    Pos2::new(center.x - d * 0.2, center.y + d * 0.2),
                ],
                st,
            );
        }
        IconKind::Play => {
            let pts = vec![
                Pos2::new(center.x - r * 0.45, center.y - r * 0.72),
                Pos2::new(center.x + r * 0.75, center.y),
                Pos2::new(center.x - r * 0.45, center.y + r * 0.72),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Pause => {
            let w = r * 0.28;
            let h = r * 0.75;
            painter.line_segment(
                [
                    Pos2::new(center.x - w * 1.4, center.y - h),
                    Pos2::new(center.x - w * 1.4, center.y + h),
                ],
                Stroke::new(2.0_f32, color),
            );
            painter.line_segment(
                [
                    Pos2::new(center.x + w * 1.4, center.y - h),
                    Pos2::new(center.x + w * 1.4, center.y + h),
                ],
                Stroke::new(2.0_f32, color),
            );
        }
        IconKind::Reset => {
            let pts: Vec<Pos2> = (0..=14)
                .map(|i| {
                    let a = -0.35 + (i as f32 / 14.0) * (PI * 1.55);
                    Pos2::new(center.x + a.cos() * r * 0.85, center.y + a.sin() * r * 0.85)
                })
                .collect();
            painter.add(egui::Shape::line(pts, st));
            let tip = Pos2::new(center.x + r * 0.8, center.y - r * 0.25);
            painter.line_segment([tip, Pos2::new(tip.x - r * 0.42, tip.y - r * 0.15)], st);
            painter.line_segment([tip, Pos2::new(tip.x + r * 0.05, tip.y - r * 0.45)], st);
        }
        IconKind::Check => {
            let p0 = Pos2::new(center.x - r * 0.75, center.y + r * 0.05);
            let p1 = Pos2::new(center.x - r * 0.18, center.y + r * 0.62);
            let p2 = Pos2::new(center.x + r * 0.8, center.y - r * 0.55);
            painter.line_segment([p0, p1], st);
            painter.line_segment([p1, p2], st);
        }
        IconKind::Shield => {
            let pts = vec![
                Pos2::new(center.x, center.y - r),
                Pos2::new(center.x + r * 0.8, center.y - r * 0.55),
                Pos2::new(center.x + r * 0.65, center.y + r * 0.35),
                Pos2::new(center.x, center.y + r * 0.95),
                Pos2::new(center.x - r * 0.65, center.y + r * 0.35),
                Pos2::new(center.x - r * 0.8, center.y - r * 0.55),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        IconKind::Info => {
            painter.circle_stroke(center, r, st);
            painter.circle_filled(
                Pos2::new(center.x, center.y - r * 0.42),
                (r * 0.16).max(1.2),
                color,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y - r * 0.1),
                    Pos2::new(center.x, center.y + r * 0.52),
                ],
                st,
            );
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PillStyle {
    pub active: bool,
    pub fg: Color32,
    pub fill: Color32,
    pub border: Color32,
    pub rounding: u8,
}

impl PillStyle {
    pub fn outline(fg: Color32, border: Color32, pal: &Palette, rounding: u8) -> Self {
        Self {
            active: false,
            fg,
            fill: pal.bg_panel,
            border,
            rounding,
        }
    }

    pub fn tinted(active: bool, fg: Color32, rounding: u8) -> Self {
        Self {
            active,
            fg,
            fill: fg.gamma_multiply(0.14),
            border: fg,
            rounding,
        }
    }
}

pub fn icon_pill_button(
    ui: &mut egui::Ui,
    kind: IconKind,
    label: &str,
    style: PillStyle,
) -> egui::Response {
    let frame = egui::Frame::new()
        .fill(style.fill)
        .stroke(Stroke::new(
            if style.active { 1.4_f32 } else { 1.0_f32 },
            style.border,
        ))
        .corner_radius(CornerRadius::same(style.rounding.min(14)))
        .inner_margin(Margin::symmetric(10, 5));

    let resp = frame
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (irec, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                paint_icon(ui.painter(), irec.center(), 14.0, kind, style.fg);
                ui.label(RichText::new(label).color(style.fg).strong());
            });
        })
        .response
        .interact(Sense::click());

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn keycap_badge(ui: &mut egui::Ui, key: &str, caption: &str, pal: &Palette) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        egui::Frame::new()
            .fill(pal.bg_panel)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(5, 2))
            .show(ui, |ui| {
                ui.small(RichText::new(key).monospace().color(pal.text_primary));
            });
        ui.small(RichText::new(caption).color(pal.text_muted));
    });
}
