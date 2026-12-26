// Tombol ikon/glyph kecil (mis. "?" bantuan 38 px, gear footer). Default tanpa
// border (seperti "?" di top bar Figma); hover memberi latar. Tooltip opsional.
use super::tooltip::with_tooltip;
use super::{resolve_state, WidgetState};
use crate::ui::fonts::{font, Weight};
use crate::ui::icons::{paint_icon, Icon};
use crate::ui::theme::Palette;
use eframe::egui::{
    vec2, Align2, Color32, CornerRadius, CursorIcon, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    Vec2,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct IconButtonStyle {
    pub fill: Color32,
    pub stroke: Stroke,
    pub fg: Color32,
    pub ring: bool,
}

pub fn icon_button_style(p: &Palette, state: WidgetState, bordered: bool) -> IconButtonStyle {
    use WidgetState::*;
    let base_stroke = if bordered {
        Stroke::new(1.0_f32, p.border_field)
    } else {
        Stroke::NONE
    };
    let base_fill = if bordered {
        p.surface_alt
    } else {
        Color32::TRANSPARENT
    };
    match state {
        Normal => IconButtonStyle {
            fill: base_fill,
            stroke: base_stroke,
            fg: p.text_secondary,
            ring: false,
        },
        Hover => IconButtonStyle {
            fill: p.hover_bg,
            stroke: if bordered {
                Stroke::new(1.0_f32, p.border_hover)
            } else {
                Stroke::NONE
            },
            fg: p.text_primary,
            ring: false,
        },
        Pressed => IconButtonStyle {
            fill: p.pressed_bg,
            stroke: if bordered {
                Stroke::new(1.0_f32, p.border_hover)
            } else {
                Stroke::NONE
            },
            fg: p.text_primary,
            ring: false,
        },
        Focused => IconButtonStyle {
            fill: base_fill,
            stroke: Stroke::new(1.0_f32, p.accent),
            fg: p.text_primary,
            ring: true,
        },
        Selected => IconButtonStyle {
            fill: p.accent_tint,
            stroke: Stroke::NONE,
            fg: p.accent,
            ring: false,
        },
        Disabled => IconButtonStyle {
            fill: Color32::TRANSPARENT,
            stroke: Stroke::NONE,
            fg: p.disabled_fg,
            ring: false,
        },
        Error => IconButtonStyle {
            fill: base_fill,
            stroke: Stroke::new(1.0_f32, p.error),
            fg: p.error,
            ring: false,
        },
    }
}

pub struct IconButton {
    icon: Option<Icon>,
    text: Option<String>,
    size: Vec2,
    radius: u8,
    icon_size: f32,
    bordered: bool,
    selected: bool,
    enabled: bool,
    tooltip: Option<String>,
    force: Option<WidgetState>,
}

impl IconButton {
    pub fn icon(icon: Icon) -> Self {
        Self {
            icon: Some(icon),
            text: None,
            size: vec2(34.0, 34.0),
            radius: 8,
            icon_size: 18.0,
            bordered: false,
            selected: false,
            enabled: true,
            tooltip: None,
            force: None,
        }
    }
    /// Glyph teks (mis. "?" yang ada di font Inter).
    pub fn text(t: impl Into<String>) -> Self {
        Self {
            icon: None,
            text: Some(t.into()),
            ..Self::icon(Icon::Info)
        }
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = s;
        self
    }
    pub fn radius(mut self, r: u8) -> Self {
        self.radius = r;
        self
    }
    pub fn icon_size(mut self, s: f32) -> Self {
        self.icon_size = s;
        self
    }
    pub fn bordered(mut self, b: bool) -> Self {
        self.bordered = b;
        self
    }
    pub fn selected(mut self, s: bool) -> Self {
        self.selected = s;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    pub fn tooltip(mut self, t: impl Into<String>) -> Self {
        self.tooltip = Some(t.into());
        self
    }
    pub fn force_state(mut self, s: WidgetState) -> Self {
        self.force = Some(s);
        self
    }

    pub fn show(self, ui: &mut Ui, p: &Palette) -> Response {
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(self.size, sense);
        if self.enabled {
            ui.ctx().set_cursor_icon(if resp.hovered() {
                CursorIcon::PointingHand
            } else {
                CursorIcon::Default
            });
        }
        let state = resolve_state(&resp, self.enabled, self.selected, false, self.force);
        let st = icon_button_style(p, state, self.bordered);
        if ui.is_rect_visible(rect) {
            let r = CornerRadius::same(self.radius);
            if st.fill != Color32::TRANSPARENT {
                ui.painter().rect_filled(rect, r, st.fill);
            }
            if st.stroke != Stroke::NONE {
                ui.painter()
                    .rect_stroke(rect, r, st.stroke, StrokeKind::Inside);
            }
            if st.ring {
                ui.painter().rect_stroke(
                    rect.expand(2.0),
                    CornerRadius::same(self.radius + 2),
                    Stroke::new(2.0_f32, p.focus_ring()),
                    StrokeKind::Inside,
                );
            }
            if let Some(ic) = self.icon {
                paint_icon(
                    ui.painter(),
                    ic,
                    Rect::from_center_size(rect.center(), Vec2::splat(self.icon_size)),
                    st.fg,
                );
            } else if let Some(t) = &self.text {
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    t,
                    font(Weight::SemiBold, 17.0),
                    st.fg,
                );
            }
        }
        match &self.tooltip {
            Some(t) => with_tooltip(resp, p, t),
            None => resp,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_borderless_and_hover_fills() {
        for p in [Palette::light(), Palette::dark()] {
            let n = icon_button_style(&p, WidgetState::Normal, false);
            assert_eq!((n.fill, n.stroke), (Color32::TRANSPARENT, Stroke::NONE));
            let h = icon_button_style(&p, WidgetState::Hover, false);
            assert_eq!(h.fill, p.hover_bg);
            assert_ne!(n.fg, h.fg);
            assert!(icon_button_style(&p, WidgetState::Focused, false).ring);
            assert_eq!(
                icon_button_style(&p, WidgetState::Selected, false).fg,
                p.accent
            );
            assert_eq!(
                icon_button_style(&p, WidgetState::Disabled, false).fg,
                p.disabled_fg
            );
        }
    }

    #[test]
    fn icon_fg_is_visible_on_surface() {
        for p in [Palette::light(), Palette::dark()] {
            let n = icon_button_style(&p, WidgetState::Normal, false);
            assert!(
                crate::ui::theme::contrast_ratio(n.fg, p.surface) >= 4.0,
                "{:?}",
                p.mode
            );
        }
    }
}
