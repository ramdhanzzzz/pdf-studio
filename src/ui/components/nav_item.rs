// Item navigasi sidebar: baris selebar kontainer, tinggi 40, radius 8 (Figma).
// Aktif: latar accent_tint + ikon & teks aksen (Semi Bold). Nonaktif: ikon abu, teks utama.
use super::{resolve_state, WidgetState};
use crate::ui::fonts::{font, size, Weight};
use crate::ui::icons::{paint_icon, Icon};
use crate::ui::theme::Palette;
use eframe::egui::{
    vec2, Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NavStyle {
    pub fill: Color32,
    pub icon: Color32,
    pub text: Color32,
    pub weight: Weight,
    pub ring: bool,
}

/// `Selected` = item aktif (halaman saat ini).
pub fn nav_style(p: &Palette, state: WidgetState, active: bool) -> NavStyle {
    use WidgetState::*;
    if active && !matches!(state, Disabled) {
        let fill = if state == Pressed {
            p.pressed_bg
        } else {
            p.accent_tint
        };
        return NavStyle {
            fill,
            icon: p.accent,
            text: p.accent,
            weight: Weight::SemiBold,
            ring: state == Focused,
        };
    }
    match state {
        Hover => NavStyle {
            fill: p.hover_bg,
            icon: p.text_primary,
            text: p.text_primary,
            weight: Weight::Medium,
            ring: false,
        },
        Pressed => NavStyle {
            fill: p.pressed_bg,
            icon: p.text_primary,
            text: p.text_primary,
            weight: Weight::Medium,
            ring: false,
        },
        Focused => NavStyle {
            fill: Color32::TRANSPARENT,
            icon: p.text_secondary,
            text: p.text_primary,
            weight: Weight::Medium,
            ring: true,
        },
        Disabled => NavStyle {
            fill: Color32::TRANSPARENT,
            icon: p.disabled_fg,
            text: p.disabled_fg,
            weight: Weight::Medium,
            ring: false,
        },
        _ => NavStyle {
            fill: Color32::TRANSPARENT,
            icon: p.text_secondary,
            text: p.text_primary,
            weight: Weight::Medium,
            ring: false,
        },
    }
}

pub const NAV_HEIGHT: f32 = 40.0;
/// Ukuran ikon navigasi (px); Figma memakai glyph kecil sekitar 15 px.
pub const NAV_ICON_SIZE: f32 = 15.0;

pub fn nav_item(
    ui: &mut Ui,
    p: &Palette,
    icon: Icon,
    label: &str,
    active: bool,
    force: Option<WidgetState>,
) -> Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, NAV_HEIGHT), Sense::click());
    let state = resolve_state(&resp, true, active, false, force);
    // `Selected` dari resolve_state berarti aktif tanpa hover; hover/pressed/focus tetap dipertahankan.
    let st = nav_style(p, state, active);
    if ui.is_rect_visible(rect) {
        let r = CornerRadius::same(8);
        if st.fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, r, st.fill);
        }
        if st.ring {
            ui.painter().rect_stroke(
                rect.expand(1.0),
                CornerRadius::same(9),
                Stroke::new(2.0_f32, p.focus_ring()),
                StrokeKind::Inside,
            );
        }
        let cy = rect.center().y;
        paint_icon(
            ui.painter(),
            icon,
            Rect::from_center_size(egui_pos(rect.left() + 19.0, cy), Vec2::splat(NAV_ICON_SIZE)),
            st.icon,
        );
        ui.painter().text(
            egui_pos(rect.left() + 43.0, cy),
            Align2::LEFT_CENTER,
            label,
            font(st.weight, size::BODY),
            st.text,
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
    fn active_item_matches_figma_both_themes() {
        for p in [Palette::light(), Palette::dark()] {
            let a = nav_style(&p, WidgetState::Selected, true);
            assert_eq!(
                (a.fill, a.icon, a.text),
                (p.accent_tint, p.accent, p.accent)
            );
            assert_eq!(a.weight, Weight::SemiBold);
            let n = nav_style(&p, WidgetState::Normal, false);
            assert_eq!(
                (n.fill, n.icon, n.text),
                (Color32::TRANSPARENT, p.text_secondary, p.text_primary)
            );
        }
    }

    #[test]
    fn active_is_clearly_different_from_inactive_and_hover() {
        for p in [Palette::light(), Palette::dark()] {
            let a = nav_style(&p, WidgetState::Selected, true);
            let n = nav_style(&p, WidgetState::Normal, false);
            let h = nav_style(&p, WidgetState::Hover, false);
            assert_ne!(a.fill, n.fill);
            assert_ne!(a.fill, h.fill);
            assert_ne!(a.text, n.text);
            // teks aktif terbaca di atas latar aktif (AA besar >= 3)
            assert!(
                crate::ui::theme::contrast_ratio(a.text, a.fill) >= 3.0,
                "{:?}",
                p.mode
            );
            assert!(crate::ui::theme::contrast_ratio(n.text, p.surface) >= 7.0);
        }
    }

    #[test]
    fn focus_ring_only_when_focused() {
        let p = Palette::light();
        assert!(nav_style(&p, WidgetState::Focused, false).ring);
        assert!(nav_style(&p, WidgetState::Focused, true).ring);
        assert!(!nav_style(&p, WidgetState::Normal, false).ring);
    }
}
