// Pergantian tema: track 112×36 r9, dua segmen 52×28 (inset 4). Segmen kiri = Light (matahari),
// kanan = Dark (bulan); pill aktif bergeser (dianimasikan). Light: pill putih, ikon gelap;
// Dark: pill merah, ikon gelap (sesuai Figma).
use super::focus_visible;
use super::tooltip::with_tooltip;
use crate::ui::icons::{paint_icon, Icon};
use crate::ui::theme::{Palette, ThemeMode};
use eframe::egui::{
    self, pos2, vec2, Color32, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};

pub const SWITCH_SIZE: Vec2 = vec2(112.0, 36.0);

/// Warna ikon aktif / nonaktif untuk tema `mode`.
pub fn switch_icon_colors(p: &Palette) -> (Color32, Color32) {
    let active = if p.mode.is_dark() {
        p.surface
    } else {
        p.text_primary
    };
    (active, p.text_muted)
}

/// Rect segmen (kiri=Light, kanan=Dark) di dalam `track`.
pub fn segment_rects(track: Rect) -> (Rect, Rect) {
    let l = Rect::from_min_size(
        pos2(track.left() + 4.0, track.top() + 4.0),
        vec2(52.0, 28.0),
    );
    let r = Rect::from_min_size(
        pos2(track.left() + 56.0, track.top() + 4.0),
        vec2(52.0, 28.0),
    );
    (l, r)
}

/// Gambar switch; mengembalikan tema baru bila pengguna mengklik segmen yang berbeda,
/// beserta rect track yang benar-benar dialokasikan.
pub fn theme_switch(ui: &mut Ui, p: &Palette, current: ThemeMode) -> (Option<ThemeMode>, Rect) {
    let (track, _) = ui.allocate_exact_size(SWITCH_SIZE, Sense::hover());
    let (lr, rr) = segment_rects(track);
    let id = Id::new("pdfstudio_theme_switch");
    let rl = ui.interact(lr, id.with("light"), Sense::click());
    let rd = ui.interact(rr, id.with("dark"), Sense::click());

    // pill aktif (animasi posisi)
    let t = ui
        .ctx()
        .animate_bool_with_time(id.with("pos"), current.is_dark(), 0.15);
    let pill = Rect::from_min_size(
        pos2(lr.left() + (rr.left() - lr.left()) * t, lr.top()),
        lr.size(),
    );

    if ui.is_rect_visible(track) {
        let painter = ui.painter();
        let r9 = CornerRadius::same(9);
        painter.rect_filled(track, r9, p.theme_track);
        painter.rect_stroke(
            track,
            r9,
            Stroke::new(1.0_f32, p.border),
            StrokeKind::Inside,
        );
        // hover pada segmen nonaktif
        for (resp, rect, is_dark_seg) in [(&rl, lr, false), (&rd, rr, true)] {
            if resp.hovered() && is_dark_seg != current.is_dark() {
                painter.rect_filled(rect, CornerRadius::same(7), p.hover_bg);
            }
        }
        painter.rect_filled(pill, CornerRadius::same(7), p.theme_active);
        if !p.mode.is_dark() {
            painter.rect_stroke(
                pill,
                CornerRadius::same(7),
                Stroke::new(1.0_f32, p.border_field),
                StrokeKind::Inside,
            );
        }
        let (active_c, idle_c) = switch_icon_colors(p);
        let (sun_c, moon_c) = if current.is_dark() {
            (idle_c, active_c)
        } else {
            (active_c, idle_c)
        };
        paint_icon(
            painter,
            Icon::Sun,
            Rect::from_center_size(lr.center(), Vec2::splat(16.0)),
            sun_c,
        );
        paint_icon(
            painter,
            Icon::Moon,
            Rect::from_center_size(rr.center(), Vec2::splat(16.0)),
            moon_c,
        );
        // cincin fokus keyboard
        for (resp, rect) in [(&rl, lr), (&rd, rr)] {
            if focus_visible(resp) {
                painter.rect_stroke(
                    rect.expand(2.0),
                    CornerRadius::same(9),
                    Stroke::new(2.0_f32, p.focus_ring()),
                    StrokeKind::Outside,
                );
            }
        }
    }
    if rl.hovered() || rd.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    with_tooltip(rl.clone(), p, "Mode terang");
    with_tooltip(rd.clone(), p, "Mode gelap");

    let changed = if rl.clicked() && current != ThemeMode::Light {
        Some(ThemeMode::Light)
    } else if rd.clicked() && current != ThemeMode::Dark {
        Some(ThemeMode::Dark)
    } else {
        None
    };
    (changed, track)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_fit_in_track_like_figma() {
        let track = Rect::from_min_size(pos2(0.0, 0.0), SWITCH_SIZE);
        let (l, r) = segment_rects(track);
        assert_eq!((l.size(), r.size()), (vec2(52.0, 28.0), vec2(52.0, 28.0)));
        assert!(track.contains_rect(l) && track.contains_rect(r));
        assert!(l.right() <= r.left()); // bersebelahan tanpa bertumpuk (4+52+52+4 = 112, seperti Figma)
        assert_eq!(l.left() - track.left(), 4.0);
        assert_eq!(track.right() - r.right(), 4.0);
    }

    #[test]
    fn icon_colors_readable_on_active_pill() {
        for p in [Palette::light(), Palette::dark()] {
            let (active, idle) = switch_icon_colors(&p);
            // ikon aktif di atas pill aktif (non-teks: >= 3:1)
            assert!(
                crate::ui::theme::contrast_ratio(active, p.theme_active) >= 3.0,
                "{:?}",
                p.mode
            );
            assert_ne!(active, idle);
        }
    }

    #[test]
    fn click_logic_returns_new_theme_only_on_change() {
        // Render headless; tanpa klik tidak ada perubahan.
        let ctx = egui::Context::default();
        crate::ui::fonts::install(&ctx);
        let p = Palette::light();
        let mut out = None;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                out = theme_switch(ui, &p, ThemeMode::Light).0;
            });
        });
        assert_eq!(out, None);
    }
}
