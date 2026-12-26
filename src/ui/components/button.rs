// Tombol: Primary (merah, 176×38 r7 di Figma), Secondary (outline, "Pilih folder"
// 130×36 r8) dan Link (teks aksen, mis. "Lihat semua alat →").
use super::{resolve_state, WidgetState};
use crate::ui::fonts::{font, size, Weight};
use crate::ui::icons::{paint_icon, Icon};
use crate::ui::theme::Palette;
use eframe::egui::{
    vec2, Align2, Color32, CursorIcon, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Link,
}

/// Hasil gaya untuk satu kombinasi (jenis, state): murni, bisa diuji.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ButtonStyle {
    pub fill: Color32,
    pub fg: Color32,
    pub stroke: Stroke,
    pub underline: bool,
    pub ring: bool,
}

pub fn button_style(p: &Palette, kind: ButtonKind, state: WidgetState) -> ButtonStyle {
    use WidgetState::*;
    let none = Stroke::NONE;
    match kind {
        ButtonKind::Primary => {
            let (fill, fg) = match state {
                Hover => (p.fill_hover, p.on_accent),
                Pressed => (p.fill_pressed, p.on_accent),
                Disabled => (p.disabled_bg, p.disabled_fg),
                _ => (p.fill, p.on_accent),
            };
            let stroke = if state == Disabled {
                Stroke::new(1.0_f32, p.disabled_border)
            } else {
                none
            };
            ButtonStyle {
                fill,
                fg,
                stroke,
                underline: false,
                ring: state == Focused,
            }
        }
        ButtonKind::Secondary => {
            let (fill, stroke, fg) = match state {
                Hover => (
                    p.hover_bg,
                    Stroke::new(1.0_f32, p.border_hover),
                    p.text_value,
                ),
                Pressed => (
                    p.pressed_bg,
                    Stroke::new(1.0_f32, p.border_hover),
                    p.text_value,
                ),
                Selected => (p.accent_tint, Stroke::new(1.0_f32, p.accent), p.text_value),
                Disabled => (
                    p.disabled_bg,
                    Stroke::new(1.0_f32, p.disabled_border),
                    p.disabled_fg,
                ),
                Error => (p.export_btn, Stroke::new(1.0_f32, p.error), p.text_value),
                Focused => (p.export_btn, Stroke::new(1.0_f32, p.accent), p.text_value),
                Normal => (
                    p.export_btn,
                    Stroke::new(1.0_f32, p.border_export),
                    p.text_value,
                ),
            };
            ButtonStyle {
                fill,
                fg,
                stroke,
                underline: false,
                ring: state == Focused,
            }
        }
        ButtonKind::Link => {
            let fg = match state {
                Hover => p.accent_hover,
                Pressed if p.mode == crate::ui::theme::ThemeMode::Light => p.accent_pressed,
                Disabled => p.disabled_fg,
                _ if p.mode == crate::ui::theme::ThemeMode::Dark => p.accent_hover,
                Error => p.error,
                _ => p.accent,
            };
            ButtonStyle {
                fill: Color32::TRANSPARENT,
                fg,
                stroke: none,
                underline: state == Hover || state == Pressed,
                ring: state == Focused,
            }
        }
    }
}

#[derive(Clone)]
pub struct UiButton {
    label: String,
    kind: ButtonKind,
    min_size: Vec2,
    radius: u8,
    enabled: bool,
    selected: bool,
    error: bool,
    icon: Option<Icon>,
    trailing_arrow: bool,
    force: Option<WidgetState>,
}

impl UiButton {
    fn new(label: impl Into<String>, kind: ButtonKind) -> Self {
        let (min_size, radius) = match kind {
            ButtonKind::Primary => (vec2(0.0, 38.0), 7),
            ButtonKind::Secondary => (vec2(0.0, 36.0), 8),
            ButtonKind::Link => (vec2(0.0, 22.0), 4),
        };
        Self {
            label: label.into(),
            kind,
            min_size,
            radius,
            enabled: true,
            selected: false,
            error: false,
            icon: None,
            trailing_arrow: false,
            force: None,
        }
    }

    pub fn primary(label: impl Into<String>) -> Self {
        Self::new(label, ButtonKind::Primary)
    }
    pub fn secondary(label: impl Into<String>) -> Self {
        Self::new(label, ButtonKind::Secondary)
    }
    pub fn link(label: impl Into<String>) -> Self {
        Self::new(label, ButtonKind::Link)
    }

    pub fn min_size(mut self, s: Vec2) -> Self {
        self.min_size = s;
        self
    }
    pub fn radius(mut self, r: u8) -> Self {
        self.radius = r;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    pub fn selected(mut self, s: bool) -> Self {
        self.selected = s;
        self
    }
    pub fn error(mut self, e: bool) -> Self {
        self.error = e;
        self
    }
    pub fn icon(mut self, i: Icon) -> Self {
        self.icon = Some(i);
        self
    }
    /// Panah "→" di akhir (untuk Link).
    pub fn arrow(mut self) -> Self {
        self.trailing_arrow = true;
        self
    }
    /// Paksa state visual (galeri komponen / tes visual).
    pub fn force_state(mut self, s: WidgetState) -> Self {
        self.force = Some(s);
        self
    }

    pub fn show(self, ui: &mut Ui, p: &Palette) -> Response {
        let f = font(Weight::SemiBold, size::SMALL);
        let galley = ui
            .painter()
            .layout_no_wrap(self.label.clone(), f.clone(), Color32::WHITE);
        let icon_w = if self.icon.is_some() { 16.0 + 7.0 } else { 0.0 };
        let arrow_w = if self.trailing_arrow { 6.0 + 12.0 } else { 0.0 };
        let pad = if self.kind == ButtonKind::Link {
            2.0
        } else {
            18.0
        };
        let content_w = icon_w + galley.size().x + arrow_w;
        let w = self.min_size.x.max(content_w + pad * 2.0);
        let h = self.min_size.y;

        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), sense);
        resp.widget_info(|| {
            eframe::egui::WidgetInfo::labeled(
                eframe::egui::WidgetType::Button,
                self.enabled,
                &self.label,
            )
        });
        if self.enabled {
            resp.clone().on_hover_cursor(CursorIcon::PointingHand);
        }
        let state = resolve_state(&resp, self.enabled, self.selected, self.error, self.force);
        let st = button_style(p, self.kind, state);

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            paint_button_body(painter, rect, self.radius, &st, p);
            // konten (ikon + teks + panah) dipusatkan
            let mut x = rect.center().x - content_w / 2.0;
            let cy = rect.center().y;
            if let Some(ic) = self.icon {
                paint_icon(
                    painter,
                    ic,
                    Rect::from_center_size(egui_pos(x + 8.0, cy), vec2(16.0, 16.0)),
                    st.fg,
                );
                x += icon_w;
            }
            let text_rect =
                painter.text(egui_pos(x, cy), Align2::LEFT_CENTER, &self.label, f, st.fg);
            if st.underline {
                let y = text_rect.bottom() + 1.0;
                painter.line_segment(
                    [
                        egui_pos(text_rect.left(), y),
                        egui_pos(text_rect.right(), y),
                    ],
                    Stroke::new(1.0_f32, st.fg),
                );
            }
            if self.trailing_arrow {
                let ax = text_rect.right() + 6.0;
                paint_icon(
                    painter,
                    Icon::ArrowRight,
                    Rect::from_center_size(egui_pos(ax + 6.0, cy), vec2(12.0, 12.0)),
                    st.fg,
                );
            }
        }
        resp
    }
}

fn egui_pos(x: f32, y: f32) -> eframe::egui::Pos2 {
    eframe::egui::pos2(x, y)
}

fn paint_button_body(painter: &Painter, rect: Rect, radius: u8, st: &ButtonStyle, p: &Palette) {
    let r = eframe::egui::CornerRadius::same(radius);
    if st.fill != Color32::TRANSPARENT {
        painter.rect_filled(rect, r, st.fill);
    }
    if st.stroke != Stroke::NONE {
        painter.rect_stroke(rect, r, st.stroke, StrokeKind::Inside);
    }
    if st.ring {
        painter.rect_stroke(
            rect.expand(2.0),
            eframe::egui::CornerRadius::same(radius + 2),
            Stroke::new(2.0_f32, p.focus_ring()),
            StrokeKind::Inside,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::ALL_STATES;

    #[test]
    fn primary_states_are_distinct_where_expected() {
        for p in [Palette::light(), Palette::dark()] {
            let n = button_style(&p, ButtonKind::Primary, WidgetState::Normal);
            let h = button_style(&p, ButtonKind::Primary, WidgetState::Hover);
            let pr = button_style(&p, ButtonKind::Primary, WidgetState::Pressed);
            let d = button_style(&p, ButtonKind::Primary, WidgetState::Disabled);
            let f = button_style(&p, ButtonKind::Primary, WidgetState::Focused);
            assert_eq!(n.fill, p.fill);
            assert_eq!(n.fg, p.on_accent);
            assert_ne!(n.fill, h.fill);
            assert_ne!(n.fill, pr.fill);
            assert_ne!(h.fill, pr.fill);
            assert_eq!(d.fill, p.disabled_bg);
            assert_eq!(d.fg, p.disabled_fg);
            assert!(f.ring && !n.ring);
        }
    }

    #[test]
    fn secondary_selected_and_error_visible() {
        for p in [Palette::light(), Palette::dark()] {
            let sel = button_style(&p, ButtonKind::Secondary, WidgetState::Selected);
            assert_eq!(sel.stroke.color, p.accent);
            let err = button_style(&p, ButtonKind::Secondary, WidgetState::Error);
            assert_eq!(err.stroke.color, p.error);
            let n = button_style(&p, ButtonKind::Secondary, WidgetState::Normal);
            assert_eq!((n.fill, n.stroke.color), (p.export_btn, p.border_export));
        }
    }

    #[test]
    fn every_kind_state_combination_is_defined_and_readable() {
        for p in [Palette::light(), Palette::dark()] {
            for k in [ButtonKind::Primary, ButtonKind::Secondary, ButtonKind::Link] {
                for s in ALL_STATES {
                    let st = button_style(&p, k, s);
                    assert_eq!(st.fg.a(), 255);
                }
            }
            // Label tombol non-disabled terbaca di atas isinya.
            for s in [
                WidgetState::Normal,
                WidgetState::Hover,
                WidgetState::Pressed,
            ] {
                let st = button_style(&p, ButtonKind::Primary, s);
                assert!(
                    crate::ui::theme::contrast_ratio(st.fg, st.fill) >= 4.5,
                    "{:?} {:?}",
                    p.mode,
                    s
                );
            }
        }
    }
}
