// Bar progres INDETERMINATE: dipakai selama backend belum melaporkan kemajuan yang akurat.
// Segmen bergerak dari kiri ke kanan berulang; sengaja tidak pernah menampilkan persentase.
use crate::ui::theme::Palette;
use eframe::egui::{vec2, CornerRadius, Rect, Response, Sense, Ui};

/// Fase 0..1 berulang dari waktu (detik).
pub fn phase(time: f64) -> f32 {
    ((time * 0.75).fract()) as f32
}

/// Segmen (awal, akhir) sebagai pecahan 0..1 dari lebar bar. Panjang segmen 30%.
pub fn segment(phase: f32) -> (f32, f32) {
    const W: f32 = 0.30;
    let start = -W + phase.clamp(0.0, 1.0) * (1.0 + W);
    ((start).clamp(0.0, 1.0), (start + W).clamp(0.0, 1.0))
}

pub fn indeterminate_bar(ui: &mut Ui, p: &Palette, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 4.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let r = CornerRadius::same(2);
        ui.painter().rect_filled(rect, r, p.track);
        let (s, e) = segment(phase(ui.input(|i| i.time)));
        if e > s {
            let seg = Rect::from_min_max(
                eframe::egui::pos2(rect.left() + rect.width() * s, rect.top()),
                eframe::egui::pos2(rect.left() + rect.width() * e, rect.bottom()),
            );
            ui.painter().rect_filled(seg, r, p.accent);
        }
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_is_always_inside_bar_and_never_full() {
        for i in 0..=200 {
            let (s, e) = segment(i as f32 / 200.0);
            assert!(
                (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&e) && s <= e,
                "{s} {e}"
            );
            assert!(
                e - s <= 0.30 + 1e-4,
                "segmen tidak boleh mengisi bar (itu mengesankan 100%)"
            );
        }
    }

    #[test]
    fn segment_travels_left_to_right_and_wraps() {
        let (s0, e0) = segment(0.0);
        assert_eq!((s0, e0), (0.0, 0.0)); // masuk dari kiri
        let (s1, _) = segment(0.5);
        let (s2, _) = segment(0.8);
        assert!(s2 > s1);
        let (s3, e3) = segment(1.0);
        assert_eq!(e3, 1.0);
        assert!(s3 > 0.9);
        assert!(phase(0.0) < 0.01 && phase(1.34) < 0.05); // periode ~1,33 dtk
    }
}
