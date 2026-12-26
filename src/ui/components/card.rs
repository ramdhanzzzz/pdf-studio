// Card / panel: permukaan datar (tanpa shadow), border 1 px, radius 10–12.
// Bisa dipakai statis (panel) atau klik (kartu opsi / kartu tool).
// Kartu terpilih mengikuti Figma halaman Kompres: isi aksen penuh, border #b2212e, radius 12.
use super::WidgetState;
use crate::ui::theme::Palette;
use eframe::egui::{
    self, Color32, CornerRadius, Frame, Id, Margin, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CardStyle {
    pub fill: Color32,
    pub stroke: Stroke,
    pub ring: bool,
}

pub fn card_style(p: &Palette, state: WidgetState) -> CardStyle {
    use WidgetState::*;
    match state {
        Normal => CardStyle {
            fill: p.surface,
            stroke: Stroke::new(1.0_f32, p.border),
            ring: false,
        },
        Hover => CardStyle {
            fill: p.surface,
            stroke: Stroke::new(1.0_f32, p.border_hover),
            ring: false,
        },
        Pressed => CardStyle {
            fill: p.hover_bg,
            stroke: Stroke::new(1.0_f32, p.border_hover),
            ring: false,
        },
        Focused => CardStyle {
            fill: p.surface,
            stroke: Stroke::new(1.0_f32, p.accent),
            ring: true,
        },
        Selected => CardStyle {
            fill: p.fill,
            stroke: Stroke::new(1.0_f32, p.border_selected),
            ring: false,
        },
        Disabled => CardStyle {
            fill: p.disabled_bg,
            stroke: Stroke::new(1.0_f32, p.disabled_border),
            ring: false,
        },
        Error => CardStyle {
            fill: p.error_tint,
            stroke: Stroke::new(1.0_f32, p.error),
            ring: false,
        },
    }
}

/// Warna teks isi kartu (judul, deskripsi 1, deskripsi 2) menurut state.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CardText {
    pub title: Color32,
    pub desc: Color32,
    pub desc_muted: Color32,
}

pub fn card_text(p: &Palette, state: WidgetState) -> CardText {
    match state {
        WidgetState::Selected => CardText {
            title: p.on_accent,
            desc: p.on_selected_soft,
            desc_muted: p.on_selected_muted,
        },
        WidgetState::Disabled => CardText {
            title: p.disabled_fg,
            desc: p.disabled_fg,
            desc_muted: p.disabled_fg,
        },
        _ => CardText {
            title: p.text_primary,
            desc: p.text_secondary,
            desc_muted: p.text_muted,
        },
    }
}

pub struct Card {
    radius: u8,
    padding: i8,
    min_size: Vec2,
    clickable: bool,
    selected: bool,
    error: bool,
    enabled: bool,
    force: Option<WidgetState>,
    id_salt: Option<Id>,
}

pub struct CardOutput<R> {
    pub inner: R,
    pub response: Response,
    pub state: WidgetState,
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl Card {
    pub fn new() -> Self {
        Self {
            radius: 10,
            padding: 20,
            min_size: Vec2::ZERO,
            clickable: false,
            selected: false,
            error: false,
            enabled: true,
            force: None,
            id_salt: None,
        }
    }
    pub fn radius(mut self, r: u8) -> Self {
        self.radius = r;
        self
    }
    pub fn padding(mut self, p: i8) -> Self {
        self.padding = p;
        self
    }
    pub fn min_size(mut self, s: Vec2) -> Self {
        self.min_size = s;
        self
    }
    pub fn clickable(mut self, c: bool) -> Self {
        self.clickable = c;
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
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    pub fn force_state(mut self, s: WidgetState) -> Self {
        self.force = Some(s);
        self
    }
    /// Wajib untuk kartu `clickable` bila ada beberapa kartu serupa dalam satu Ui.
    pub fn id_salt(mut self, id: impl std::hash::Hash) -> Self {
        self.id_salt = Some(Id::new(id));
        self
    }

    /// Isi kartu menerima warna teks sesuai state yang diketahui sebelum menggambar
    /// (selected/disabled/forced); hover/pressed hanya mengubah border/isi.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        p: &Palette,
        add: impl FnOnce(&mut Ui, CardText) -> R,
    ) -> CardOutput<R> {
        // State awal (tanpa interaksi) untuk menentukan warna teks.
        let pre_state = self.force.unwrap_or(if !self.enabled {
            WidgetState::Disabled
        } else if self.error {
            WidgetState::Error
        } else if self.selected {
            WidgetState::Selected
        } else {
            WidgetState::Normal
        });
        let text = card_text(p, pre_state);

        let frame = Frame::new()
            .fill(p.surface)
            .corner_radius(CornerRadius::same(self.radius))
            .inner_margin(Margin::same(self.padding));
        let mut prep = frame.begin(ui);
        if self.min_size != Vec2::ZERO {
            let pad = 2.0 * self.padding as f32;
            prep.content_ui.set_min_size(egui::vec2(
                (self.min_size.x - pad).max(0.0),
                (self.min_size.y - pad).max(0.0),
            ));
        }
        // Isi selalu vertikal, apa pun layout induknya (mis. baris horizontal).
        let inner = prep.content_ui.vertical(|ui| add(ui, text)).inner;
        let outer = prep.allocate_space(ui);

        let response = if self.clickable && self.enabled {
            let id = self.id_salt.unwrap_or_else(|| ui.id()).with((
                "card",
                outer.rect.min.x as i32,
                outer.rect.min.y as i32,
            ));
            ui.interact(outer.rect, id, Sense::click())
        } else {
            outer
        };

        let state = match self.force {
            Some(f) => f,
            None if !self.clickable => pre_state,
            None => super::pick_state(
                self.enabled,
                self.selected,
                self.error,
                response.is_pointer_button_down_on(),
                super::focus_visible(&response),
                response.hovered(),
            ),
        };
        let st = card_style(p, state);
        prep.frame.fill = st.fill;
        prep.frame.stroke = st.stroke;
        prep.paint(ui);
        if st.ring {
            ui.painter().rect_stroke(
                response.rect.expand(2.0),
                CornerRadius::same(self.radius + 2),
                Stroke::new(2.0_f32, p.focus_ring()),
                StrokeKind::Inside,
            );
        }
        CardOutput {
            inner,
            response,
            state,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::ALL_STATES;

    #[test]
    fn selected_matches_figma_compress_card() {
        for p in [Palette::light(), Palette::dark()] {
            let s = card_style(&p, WidgetState::Selected);
            assert_eq!(s.fill, p.fill);
            assert_eq!(s.stroke.color, p.border_selected);
            let t = card_text(&p, WidgetState::Selected);
            assert_eq!(
                (t.title, t.desc, t.desc_muted),
                (p.on_accent, p.on_selected_soft, p.on_selected_muted)
            );
        }
    }

    #[test]
    fn normal_card_is_flat_surface_with_border() {
        for p in [Palette::light(), Palette::dark()] {
            let s = card_style(&p, WidgetState::Normal);
            assert_eq!(
                (s.fill, s.stroke.color, s.stroke.width),
                (p.surface, p.border, 1.0)
            );
        }
    }

    #[test]
    fn all_states_defined_and_ring_only_when_focused() {
        let p = Palette::light();
        for s in ALL_STATES {
            let cs = card_style(&p, s);
            assert_eq!(cs.ring, s == WidgetState::Focused);
        }
    }

    #[test]
    fn card_renders_in_headless_context() {
        let ctx = egui::Context::default();
        crate::ui::fonts::install(&ctx);
        let p = Palette::light();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let o = Card::new().selected(true).show(ui, &p, |ui, t| {
                    ui.label(egui::RichText::new("Seimbang").color(t.title));
                    7
                });
                assert_eq!(o.inner, 7);
                assert_eq!(o.state, WidgetState::Selected);
            });
        });
    }
}
