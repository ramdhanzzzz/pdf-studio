// Divider 1 px (warna border).
use crate::ui::theme::Palette;
use eframe::egui::{vec2, Response, Sense, Stroke, Ui};

/// Garis horizontal selebar ruang tersedia.
pub fn divider(ui: &mut Ui, p: &Palette) -> Response {
    let w = ui.available_width();
    divider_width(ui, p, w)
}

pub fn divider_width(ui: &mut Ui, p: &Palette, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().line_segment(
            [rect.left_center(), rect.right_center()],
            Stroke::new(1.0_f32, p.border),
        );
    }
    resp
}

/// Garis vertikal setinggi `height`.
pub fn vdivider(ui: &mut Ui, p: &Palette, height: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(1.0, height), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().line_segment(
            [rect.center_top(), rect.center_bottom()],
            Stroke::new(1.0_f32, p.border),
        );
    }
    resp
}
