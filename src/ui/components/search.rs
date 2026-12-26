// Field pencarian: 268×38 r8 (Figma), ikon kaca pembesar di kiri, placeholder 11 px,
// tombol hapus (×) saat ada teks. Memakai gaya `field_style` yang sama dengan TextField.
use super::input::field_style;
use super::pick_state;
use crate::ui::fonts::{font, rich, size, Weight};
use crate::ui::icons::{paint_icon, Icon};
use crate::ui::theme::Palette;
use eframe::egui::{
    self, vec2, CornerRadius, Id, Margin, Rect, Response, Sense, Stroke, StrokeKind, TextEdit, Ui,
    Vec2,
};

pub fn search_id() -> Id {
    Id::new("pdfstudio_search_field")
}

pub struct SearchField<'a> {
    text: &'a mut String,
    hint: String,
    width: f32,
    height: f32,
}

impl<'a> SearchField<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            hint: "Cari alat atau file...".into(),
            width: 268.0,
            height: 38.0,
        }
    }
    pub fn hint(mut self, h: impl Into<String>) -> Self {
        self.hint = h.into();
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }

    /// Mengembalikan response TextEdit (untuk `has_focus`, `changed`, dst.).
    pub fn show(self, ui: &mut Ui, p: &Palette) -> Response {
        self.show_rect(ui, p).0
    }

    /// Seperti `show` tetapi juga mengembalikan rect luar field (yang dialokasikan di ui induk).
    pub fn show_rect(self, ui: &mut Ui, p: &Palette) -> (Response, Rect) {
        let (rect, outer) = ui.allocate_exact_size(vec2(self.width, self.height), Sense::hover());
        let icon_zone = 34.0;
        let clear_zone = if self.text.is_empty() { 8.0 } else { 30.0 };
        let edit_rect = Rect::from_min_max(
            egui::pos2(rect.left() + icon_zone, rect.top() + 4.0),
            egui::pos2(rect.right() - clear_zone, rect.bottom() - 4.0),
        );
        // slot latar di belakang konten (diisi setelah state diketahui) agar teks tidak tertutup
        let bg_slot = ui.painter().add(eframe::egui::Shape::Noop);
        let mut cleared = false;
        // child ui (BUKAN scope_builder): tidak memajukan kursor ui induk, sehingga tata letak sekitarnya stabil
        let te_resp = {
            let mut ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(edit_rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            let te = TextEdit::singleline(self.text)
                .id(search_id())
                .frame(false)
                .margin(Margin::ZERO)
                .desired_width(edit_rect.width())
                .font(font(Weight::Regular, size::SMALL))
                .text_color(p.text_primary)
                .hint_text(rich(
                    self.hint.clone(),
                    Weight::Regular,
                    size::SMALL,
                    p.text_muted,
                ));
            ui.add(te)
        };
        te_resp.widget_info(|| {
            let mut info =
                egui::WidgetInfo::text_edit(true, self.text.as_str(), self.text.as_str());
            info.label = Some("Cari alat atau file".into());
            info
        });

        // tombol hapus
        let clear_rect = Rect::from_center_size(
            egui::pos2(rect.right() - 16.0, rect.center().y),
            Vec2::splat(20.0),
        );
        let mut clear_hover = false;
        if !self.text.is_empty() {
            let r = ui.interact(clear_rect, search_id().with("clear"), Sense::click());
            r.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Hapus pencarian")
            });
            clear_hover = r.hovered();
            if r.clicked() {
                cleared = true;
            }
        }
        if cleared {
            self.text.clear();
            te_resp.request_focus();
        }

        let focused = te_resp.has_focus();
        let hovered = outer.hovered() || te_resp.hovered() || ui.rect_contains_pointer(rect);
        let state = pick_state(true, false, false, false, focused, hovered);
        let st = field_style(p, state);
        let painter = ui.painter();
        let r8 = CornerRadius::same(8);
        painter.set(bg_slot, eframe::egui::Shape::rect_filled(rect, r8, st.fill));
        painter.rect_stroke(rect, r8, st.stroke, StrokeKind::Inside);
        if st.ring {
            painter.rect_stroke(
                rect.expand(2.0),
                CornerRadius::same(10),
                Stroke::new(2.0_f32, p.focus_ring()),
                StrokeKind::Inside,
            );
        }
        paint_icon(
            painter,
            Icon::Search,
            Rect::from_center_size(
                egui::pos2(rect.left() + 18.0, rect.center().y),
                Vec2::splat(15.0),
            ),
            if focused { p.accent } else { p.text_muted },
        );
        if !self.text.is_empty() {
            paint_icon(
                painter,
                Icon::Cross,
                Rect::from_center_size(clear_rect.center(), Vec2::splat(12.0)),
                if clear_hover {
                    p.text_primary
                } else {
                    p.text_muted
                },
            );
        }
        (te_resp, rect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_renders_headless_and_keeps_text() {
        let ctx = egui::Context::default();
        crate::ui::fonts::install(&ctx);
        let p = Palette::light();
        let mut s = String::from("gabung");
        let mut rect = None;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let r = SearchField::new(&mut s).width(200.0).show(ui, &p);
                rect = Some(r.rect);
            });
        });
        assert_eq!(s, "gabung");
        assert!(rect.unwrap().width() <= 200.0);
    }
}
