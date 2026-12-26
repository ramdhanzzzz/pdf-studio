// Input teks: label 10 Medium di atas, kotak 40 px r7 (Figma halaman Pisah PDF),
// teks 11 Regular, pesan error 10 px di bawah.
use super::{pick_state, WidgetState};
use crate::ui::fonts::{font, rich, size, Weight};
use crate::ui::theme::Palette;
use eframe::egui::{
    self, Color32, CornerRadius, Frame, Margin, Response, Stroke, StrokeKind, TextEdit, Ui,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FieldStyle {
    pub fill: Color32,
    pub stroke: Stroke,
    pub text: Color32,
    pub ring: bool,
}

pub fn field_style(p: &Palette, state: WidgetState) -> FieldStyle {
    use WidgetState::*;
    match state {
        Normal | Pressed => FieldStyle {
            fill: p.surface_alt,
            stroke: Stroke::new(1.0_f32, p.border_field),
            text: p.text_primary,
            ring: false,
        },
        Hover => FieldStyle {
            fill: p.surface_alt,
            stroke: Stroke::new(1.0_f32, p.border_hover),
            text: p.text_primary,
            ring: false,
        },
        Focused => FieldStyle {
            fill: p.surface,
            stroke: Stroke::new(1.5_f32, p.accent),
            text: p.text_primary,
            ring: true,
        },
        Selected => FieldStyle {
            fill: p.accent_tint,
            stroke: Stroke::new(1.0_f32, p.accent),
            text: p.text_primary,
            ring: false,
        },
        Disabled => FieldStyle {
            fill: p.disabled_bg,
            stroke: Stroke::new(1.0_f32, p.disabled_border),
            text: p.disabled_fg,
            ring: false,
        },
        Error => FieldStyle {
            fill: p.surface_alt,
            stroke: Stroke::new(1.5_f32, p.error),
            text: p.text_primary,
            ring: false,
        },
    }
}

pub struct TextField<'a> {
    text: &'a mut String,
    label: Option<String>,
    hint: String,
    width: f32,
    height: f32,
    enabled: bool,
    password: bool,
    error: Option<String>,
    force: Option<WidgetState>,
    id_salt: Option<egui::Id>,
}

impl<'a> TextField<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            label: None,
            hint: String::new(),
            width: 220.0,
            height: 40.0,
            enabled: true,
            password: false,
            error: None,
            force: None,
            id_salt: None,
        }
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn hint(mut self, h: impl Into<String>) -> Self {
        self.hint = h.into();
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    pub fn password(mut self, b: bool) -> Self {
        self.password = b;
        self
    }
    /// Menampilkan state error + pesan di bawah field.
    pub fn error(mut self, msg: impl Into<String>) -> Self {
        self.error = Some(msg.into());
        self
    }
    pub fn force_state(mut self, s: WidgetState) -> Self {
        self.force = Some(s);
        self
    }
    pub fn id_salt(mut self, id: impl std::hash::Hash) -> Self {
        self.id_salt = Some(egui::Id::new(id));
        self
    }

    pub fn show(self, ui: &mut Ui, p: &Palette) -> Response {
        let has_error = self.error.is_some() || self.force == Some(WidgetState::Error);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            if let Some(l) = &self.label {
                ui.label(rich(
                    l.clone(),
                    Weight::Medium,
                    size::CAPTION,
                    p.text_secondary,
                ));
            }
            let ypad: i8 = 12;
            let frame = Frame::new()
                .corner_radius(CornerRadius::same(7))
                .inner_margin(Margin::symmetric(12, ypad));
            let mut prep = frame.begin(ui);
            let inner_w = self.width - 24.0;
            prep.content_ui.set_width(inner_w);
            prep.content_ui
                .set_min_height(self.height - 2.0 * ypad as f32);
            prep.content_ui.visuals_mut().override_text_color = None;
            let te_resp = {
                let ui2 = &mut prep.content_ui;
                let mut te = TextEdit::singleline(self.text)
                    .frame(false)
                    .desired_width(inner_w)
                    .margin(Margin::ZERO)
                    .font(font(Weight::Regular, size::SMALL))
                    .text_color(if self.enabled {
                        p.text_primary
                    } else {
                        p.disabled_fg
                    })
                    .password(self.password);
                if !self.hint.is_empty() {
                    te = te.hint_text(rich(
                        self.hint.clone(),
                        Weight::Regular,
                        size::SMALL,
                        p.text_muted,
                    ));
                }
                if let Some(id) = self.id_salt {
                    te = te.id(id);
                }
                ui2.add_enabled(self.enabled, te)
            };
            let outer = prep.allocate_space(ui);
            let state = match self.force {
                Some(f) => f,
                None => pick_state(
                    self.enabled,
                    false,
                    has_error,
                    false,
                    te_resp.has_focus(),
                    outer.hovered() || te_resp.hovered(),
                ),
            };
            let st = field_style(p, state);
            prep.frame.fill = st.fill;
            prep.frame.stroke = Stroke::NONE;
            prep.paint(ui);
            ui.painter().rect_stroke(
                outer.rect,
                CornerRadius::same(7),
                st.stroke,
                StrokeKind::Inside,
            );
            if st.ring {
                ui.painter().rect_stroke(
                    outer.rect.expand(2.0),
                    CornerRadius::same(9),
                    Stroke::new(2.0_f32, p.focus_ring()),
                    StrokeKind::Inside,
                );
            }
            if let Some(msg) = &self.error {
                ui.label(rich(msg.clone(), Weight::Regular, size::CAPTION, p.error));
            }
            te_resp
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::ALL_STATES;

    #[test]
    fn focus_and_error_strokes_are_thicker_and_colored() {
        for p in [Palette::light(), Palette::dark()] {
            let n = field_style(&p, WidgetState::Normal);
            let f = field_style(&p, WidgetState::Focused);
            let e = field_style(&p, WidgetState::Error);
            let d = field_style(&p, WidgetState::Disabled);
            assert_eq!(n.stroke.color, p.border_field);
            assert_eq!((f.stroke.color, f.ring), (p.accent, true));
            assert_eq!(e.stroke.color, p.error);
            assert!(f.stroke.width > n.stroke.width && e.stroke.width > n.stroke.width);
            assert_eq!((d.fill, d.text), (p.disabled_bg, p.disabled_fg));
        }
    }

    #[test]
    fn only_focused_has_ring() {
        let p = Palette::dark();
        for s in ALL_STATES {
            assert_eq!(field_style(&p, s).ring, s == WidgetState::Focused);
        }
    }

    #[test]
    fn field_renders_and_keeps_text() {
        let ctx = egui::Context::default();
        crate::ui::fonts::install(&ctx);
        let p = Palette::light();
        let mut s = String::from("1-3");
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                TextField::new(&mut s)
                    .label("Rentang halaman")
                    .hint("1-3")
                    .error("Rentang tidak valid")
                    .show(ui, &p);
            });
        });
        assert_eq!(s, "1-3");
    }
}
