// Dialog konfirmasi modal untuk tindakan berisiko (mis. menimpa file). Menahan input ke UI di belakangnya
// sampai pengguna memilih; Esc atau klik di luar dialog = Batal.
use crate::ui::components::button::UiButton;
use crate::ui::fonts::{rich, size, Weight};
use crate::ui::theme::Palette;
use eframe::egui::{
    self, vec2, Align, Color32, Context, CornerRadius, Frame, Id, Layout, Margin, Modal, Rect,
    Stroke,
};

#[derive(Clone, Debug)]
pub struct ConfirmDialog {
    pub title: String,
    pub message: String,
    /// Baris tambahan (mis. path file) ditampilkan monospace.
    pub detail: Option<String>,
    pub confirm_label: String,
    /// Pilihan ketiga opsional (mis. "Simpan dengan nama baru").
    pub alt_label: Option<String>,
    pub cancel_label: String,
    /// Tindakan konfirmasi berisiko: tombol tidak diberi gaya primer (tidak mengundang klik refleks).
    pub danger: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConfirmChoice {
    Confirm,
    Alt,
    Cancel,
}

#[derive(Clone, Debug)]
pub struct ConfirmOut {
    pub choice: Option<ConfirmChoice>,
    pub confirm_rect: Rect,
    pub alt_rect: Option<Rect>,
    pub cancel_rect: Rect,
    pub dialog_rect: Rect,
}

pub fn show_confirm(ctx: &Context, p: &Palette, id: &str, d: &ConfirmDialog) -> ConfirmOut {
    let mut choice = None;
    let mut confirm_rect = Rect::ZERO;
    let mut alt_rect = None;
    let mut cancel_rect = Rect::ZERO;
    let frame = Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border_hover))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(24));
    let resp = Modal::new(Id::new(("shell_confirm", id)))
        .frame(frame)
        .backdrop_color(Color32::from_black_alpha(if p.mode.is_dark() {
            150
        } else {
            90
        }))
        .show(ctx, |ui| {
            ui.set_width(420.0);
            ui.spacing_mut().item_spacing.y = 10.0;
            ui.add(
                egui::Label::new(rich(d.title.clone(), Weight::Bold, 16.0, p.text_primary)).wrap(),
            );
            ui.add(
                egui::Label::new(rich(
                    d.message.clone(),
                    Weight::Regular,
                    size::BODY_S,
                    p.text_secondary,
                ))
                .wrap(),
            );
            if let Some(detail) = &d.detail {
                Frame::new()
                    .fill(p.surface_alt)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(detail.clone())
                                    .monospace()
                                    .size(size::SMALL)
                                    .color(p.text_primary),
                            )
                            .wrap(),
                        );
                    });
            }
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                // urutan right_to_left: tombol konfirmasi paling kanan
                let b = if d.danger {
                    UiButton::secondary(d.confirm_label.clone())
                        .error(true)
                        .min_size(vec2(104.0, 36.0))
                        .show(ui, p)
                } else {
                    UiButton::primary(d.confirm_label.clone())
                        .min_size(vec2(104.0, 38.0))
                        .show(ui, p)
                };
                confirm_rect = b.rect;
                if b.clicked() {
                    choice = Some(ConfirmChoice::Confirm);
                }
                if let Some(alt) = &d.alt_label {
                    let a = UiButton::secondary(alt.clone())
                        .min_size(vec2(104.0, 36.0))
                        .show(ui, p);
                    alt_rect = Some(a.rect);
                    if a.clicked() {
                        choice = Some(ConfirmChoice::Alt);
                    }
                }
                let c = UiButton::secondary(d.cancel_label.clone())
                    .min_size(vec2(80.0, 36.0))
                    .show(ui, p);
                cancel_rect = c.rect;
                if c.clicked() {
                    choice = Some(ConfirmChoice::Cancel);
                }
            });
        });
    if choice.is_none() && resp.should_close() {
        choice = Some(ConfirmChoice::Cancel);
    }
    ConfirmOut {
        choice,
        confirm_rect,
        alt_rect,
        cancel_rect,
        dialog_rect: resp.response.rect,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> ConfirmDialog {
        ConfirmDialog {
            title: "File sudah ada".into(),
            message: "Menimpa file akan menghapus isi lamanya.".into(),
            detail: Some("C:\\Dokumen\\hasil.pdf".into()),
            confirm_label: "Timpa".into(),
            alt_label: Some("Nama baru".into()),
            cancel_label: "Batal".into(),
            danger: true,
        }
    }

    #[test]
    fn dialog_renders_headless_without_choice_and_buttons_do_not_overlap() {
        let ctx = Context::default();
        crate::ui::fonts::install(&ctx);
        let p = Palette::dark();
        let mut out = None;
        for _ in 0..2 {
            let _ = ctx.run(Default::default(), |ctx| {
                out = Some(show_confirm(ctx, &p, "t", &sample()));
            });
        }
        let o = out.unwrap();
        assert_eq!(o.choice, None);
        let alt = o.alt_rect.unwrap();
        for (a, b) in [
            (o.cancel_rect, alt),
            (alt, o.confirm_rect),
            (o.cancel_rect, o.confirm_rect),
        ] {
            assert!(!a.intersects(b), "tombol bertumpuk: {a:?} {b:?}");
        }
        assert!(
            o.dialog_rect.contains_rect(o.confirm_rect)
                && o.dialog_rect.contains_rect(o.cancel_rect)
        );
        assert!(
            o.cancel_rect.left() < alt.left() && alt.left() < o.confirm_rect.left(),
            "urutan: Batal, alternatif, konfirmasi"
        );
    }
}
