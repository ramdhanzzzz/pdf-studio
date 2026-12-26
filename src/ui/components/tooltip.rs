// Tooltip: memakai tooltip egui (frame popup mengikuti visuals dari `theme::apply`:
// fill surface, border 1 px, radius, tanpa shadow). Komponen ini hanya menyeragamkan teksnya.
//
// Catatan perilaku egui 0.31: tooltip baru muncul setelah pointer diam ~0,5 dtk, dan ditekan bila
// klik terakhir lebih baru daripada gerakan terakhir. Gerakan pointer hanya tercatat bila ada
// >= 3 sampel posisi dalam 0,1 dtk (gerakan mouse nyata memenuhi ini; lompatan SetCursorPos tidak).
use crate::ui::fonts::{rich, size, Weight};
use crate::ui::theme::Palette;
use eframe::egui::{Frame, Response, Ui};

/// Pasang tooltip pada widget apa pun: `with_tooltip(button.show(ui,p), p, "Teks")`.
pub fn with_tooltip(resp: Response, p: &Palette, text: &str) -> Response {
    resp.on_hover_text(rich(text, Weight::Medium, size::SMALL, p.text_primary))
}

/// Gambar statis tampilan tooltip (untuk galeri/dokumentasi; tooltip asli hanya muncul saat hover).
pub fn tooltip_preview(ui: &mut Ui, p: &Palette, text: &str) {
    Frame::popup(ui.style()).show(ui, |ui| {
        ui.label(rich(text, Weight::Medium, size::SMALL, p.text_primary));
    });
}
