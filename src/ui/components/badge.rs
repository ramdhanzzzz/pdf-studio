// Badge: tanda tipe file (PDF/DOC, 34×34 r7, 9 Bold) dan pill informasi
// (mis. "Versi desktop" 116×25 r13, 11 Medium).
use crate::ui::fonts::{font, size, Weight};
use crate::ui::theme::Palette;
use eframe::egui::{
    vec2, Align2, Color32, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BadgeKind {
    /// Tanda "PDF": latar aksen-tint, teks aksen.
    FileAccent,
    /// Tanda tipe lain ("DOC"): latar netral, teks sekunder.
    FileNeutral,
    /// Pill informasi netral (border tipis).
    Pill,
    /// Pill aksen (isi aksen penuh).
    PillAccent,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BadgeStyle {
    pub fill: Color32,
    pub fg: Color32,
    pub stroke: Stroke,
    pub radius: u8,
    pub weight: Weight,
    pub font_size: f32,
    pub min_size: Vec2,
}

pub fn badge_style(p: &Palette, kind: BadgeKind) -> BadgeStyle {
    match kind {
        BadgeKind::FileAccent => BadgeStyle {
            fill: p.accent_tint,
            fg: p.accent,
            stroke: Stroke::NONE,
            radius: 7,
            weight: Weight::Bold,
            font_size: size::MICRO,
            min_size: vec2(34.0, 34.0),
        },
        BadgeKind::FileNeutral => BadgeStyle {
            fill: p.neutral_tint,
            fg: p.text_secondary,
            stroke: Stroke::NONE,
            radius: 7,
            weight: Weight::Bold,
            font_size: size::MICRO,
            min_size: vec2(34.0, 34.0),
        },
        BadgeKind::Pill => BadgeStyle {
            fill: p.surface_alt,
            fg: p.text_secondary,
            stroke: Stroke::new(1.0_f32, p.border),
            radius: 13,
            weight: Weight::Medium,
            font_size: size::SMALL,
            min_size: vec2(0.0, 25.0),
        },
        BadgeKind::PillAccent => BadgeStyle {
            fill: p.fill,
            fg: p.on_accent,
            stroke: Stroke::NONE,
            radius: 13,
            weight: Weight::SemiBold,
            font_size: size::SMALL,
            min_size: vec2(0.0, 25.0),
        },
    }
}

/// Pilih jenis badge dari ekstensi file (pdf → aksen, lainnya → netral).
pub fn kind_for_extension(ext: &str) -> (BadgeKind, String) {
    let e = ext.trim_start_matches('.').to_ascii_uppercase();
    if e == "PDF" {
        (BadgeKind::FileAccent, e)
    } else {
        (BadgeKind::FileNeutral, e)
    }
}

pub fn badge(ui: &mut Ui, p: &Palette, text: &str, kind: BadgeKind) -> Response {
    let st = badge_style(p, kind);
    let f = font(st.weight, st.font_size);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), f.clone(), st.fg);
    let is_pill = matches!(kind, BadgeKind::Pill | BadgeKind::PillAccent);
    let w = if is_pill {
        (galley.size().x + 22.0).max(st.min_size.x)
    } else {
        st.min_size.x.max(galley.size().x + 12.0)
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, st.min_size.y), Sense::hover());
    if ui.is_rect_visible(rect) {
        let r = CornerRadius::same(st.radius);
        ui.painter().rect_filled(rect, r, st.fill);
        if st.stroke != Stroke::NONE {
            ui.painter()
                .rect_stroke(rect, r, st.stroke, StrokeKind::Inside);
        }
        ui.painter()
            .text(rect.center(), Align2::CENTER_CENTER, text, f, st.fg);
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_mapping() {
        assert_eq!(kind_for_extension("pdf").0, BadgeKind::FileAccent);
        assert_eq!(kind_for_extension(".PDF").1, "PDF");
        assert_eq!(kind_for_extension("docx").0, BadgeKind::FileNeutral);
    }

    #[test]
    fn figma_sizes() {
        let p = Palette::light();
        assert_eq!(
            badge_style(&p, BadgeKind::FileAccent).min_size,
            vec2(34.0, 34.0)
        );
        assert_eq!(badge_style(&p, BadgeKind::Pill).min_size.y, 25.0);
        assert_eq!(badge_style(&p, BadgeKind::Pill).radius, 13);
    }

    #[test]
    fn badge_text_is_readable() {
        for p in [Palette::light(), Palette::dark()] {
            for k in [
                BadgeKind::FileAccent,
                BadgeKind::FileNeutral,
                BadgeKind::Pill,
                BadgeKind::PillAccent,
            ] {
                let s = badge_style(&p, k);
                let bg = if s.fill == p.accent_tint && p.mode.is_dark() {
                    p.surface
                } else {
                    s.fill
                };
                let _ = bg;
                assert!(
                    crate::ui::theme::contrast_ratio(s.fg, s.fill) >= 3.0,
                    "{:?} {:?}",
                    p.mode,
                    k
                );
            }
        }
    }
}
