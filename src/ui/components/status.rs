// Indikator status: titik berwarna, chip (seperti pill "Diproses secara lokal"
// di Figma: titik hijau + teks 11 Medium) dan baris status polos.
// Warna Success mengikuti Figma; Warning/Error adalah USULAN (lihat theme.rs).
use crate::ui::fonts::{rich, size, Weight};
use crate::ui::theme::Palette;
use eframe::egui::{vec2, Color32, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatusKind {
    Success,
    Warning,
    Error,
    Neutral,
    /// Sedang diperiksa/diproses (titik berongga).
    Checking,
}

pub const ALL_STATUS: [StatusKind; 5] = [
    StatusKind::Success,
    StatusKind::Warning,
    StatusKind::Error,
    StatusKind::Neutral,
    StatusKind::Checking,
];

pub fn status_color(p: &Palette, k: StatusKind) -> Color32 {
    match k {
        StatusKind::Success => p.success,
        StatusKind::Warning => p.warning,
        StatusKind::Error => p.error,
        StatusKind::Neutral | StatusKind::Checking => p.text_muted,
    }
}

pub fn status_dot(ui: &mut Ui, p: &Palette, k: StatusKind) -> Response {
    let d = 8.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(d, d), Sense::hover());
    if ui.is_rect_visible(rect) {
        let c = status_color(p, k);
        if k == StatusKind::Checking {
            ui.painter()
                .circle_stroke(rect.center(), d / 2.0 - 0.75, Stroke::new(1.5_f32, c));
        } else {
            ui.painter().circle_filled(rect.center(), d / 2.0, c);
        }
    }
    resp
}

/// Titik + teks tanpa latar (mis. daftar status komponen di sidebar).
pub fn status_text(ui: &mut Ui, p: &Palette, k: StatusKind, text: &str) -> Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        status_dot(ui, p, k);
        ui.label(rich(
            text,
            Weight::Medium,
            size::SMALL,
            if k == StatusKind::Neutral || k == StatusKind::Checking {
                p.text_secondary
            } else {
                p.text_primary
            },
        ));
    })
    .response
}

/// Chip berlatar (r16, tinggi 32 seperti privacy pill Figma).
pub fn status_chip(ui: &mut Ui, p: &Palette, k: StatusKind, text: &str) -> Response {
    let f = crate::ui::fonts::font(Weight::Medium, size::SMALL);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), f.clone(), p.text_primary);
    let w = 14.0 + 8.0 + 8.0 + galley.size().x + 16.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let r = CornerRadius::same(16);
        ui.painter().rect_filled(rect, r, p.surface_alt);
        ui.painter()
            .rect_stroke(rect, r, Stroke::new(1.0_f32, p.border), StrokeKind::Inside);
        let c = status_color(p, k);
        let cx = rect.left() + 18.0;
        if k == StatusKind::Checking {
            ui.painter().circle_stroke(
                egui_pos(cx, rect.center().y),
                3.25,
                Stroke::new(1.5_f32, c),
            );
        } else {
            ui.painter()
                .circle_filled(egui_pos(cx, rect.center().y), 4.0, c);
        }
        ui.painter().text(
            egui_pos(cx + 12.0, rect.center().y),
            eframe::egui::Align2::LEFT_CENTER,
            text,
            f,
            p.text_primary,
        );
    }
    resp
}

fn egui_pos(x: f32, y: f32) -> eframe::egui::Pos2 {
    eframe::egui::pos2(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success_matches_figma_and_kinds_are_distinguishable() {
        let (l, d) = (Palette::light(), Palette::dark());
        assert_eq!(
            status_color(&l, StatusKind::Success),
            Color32::from_rgb(0x29, 0x7d, 0x59)
        );
        assert_eq!(
            status_color(&d, StatusKind::Success),
            Color32::from_rgb(0x57, 0xb8, 0x87)
        );
        for p in [l, d] {
            let s = status_color(&p, StatusKind::Success);
            let w = status_color(&p, StatusKind::Warning);
            let e = status_color(&p, StatusKind::Error);
            assert!(s != w && w != e && s != e);
        }
    }

    #[test]
    fn colored_status_contrast_on_surface() {
        for p in [Palette::light(), Palette::dark()] {
            for k in [StatusKind::Success, StatusKind::Warning, StatusKind::Error] {
                assert!(
                    crate::ui::theme::contrast_ratio(status_color(&p, k), p.surface) >= 3.0,
                    "{:?} {:?}",
                    p.mode,
                    k
                );
            }
        }
    }
}
