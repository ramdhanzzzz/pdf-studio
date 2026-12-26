// Header halaman standar (Figma): eyebrow 10 Bold aksen (huruf kapital, renggang),
// judul H1 27 Bold, subjudul 13 Regular. Dipakai di semua halaman.
use crate::ui::fonts::{rich, size, Weight};
use crate::ui::theme::Palette;
use eframe::egui::{text::LayoutJob, FontId, Label, TextFormat, Ui};

fn eyebrow_job(text: &str, color: eframe::egui::Color32, wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    job.append(
        &text.to_uppercase(),
        0.0,
        TextFormat {
            font_id: FontId::new(size::CAPTION, crate::ui::fonts::family(Weight::Bold)),
            color,
            extra_letter_spacing: 0.7,
            ..Default::default()
        },
    );
    job
}

/// Tinggi tipikal header (px), dipakai untuk tes tata letak.
pub const HEADER_APPROX_HEIGHT: f32 = 32.0 + 13.0 + 12.0 + 33.0 + 14.0 + 17.0;

pub fn page_header(ui: &mut Ui, p: &Palette, eyebrow: &str, title: &str, subtitle: &str) {
    let w = ui.available_width();
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(32.0);
        ui.add(Label::new(eyebrow_job(eyebrow, p.accent, w)).selectable(false));
        ui.add_space(12.0);
        ui.add(
            Label::new(rich(title, Weight::Bold, size::H1, p.text_primary))
                .wrap()
                .selectable(false),
        );
        ui.add_space(14.0);
        ui.add(
            Label::new(rich(
                subtitle,
                Weight::Regular,
                size::BODY,
                p.text_secondary,
            ))
            .wrap()
            .selectable(false),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;

    #[test]
    fn header_renders_and_grows_with_wrapping() {
        let ctx = egui::Context::default();
        crate::ui::fonts::install(&ctx);
        let p = Palette::light();
        let mut wide = 0.0;
        let mut narrow = 0.0;
        for (w, out) in [(1136.0_f32, &mut wide), (320.0, &mut narrow)] {
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let area = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(w, 10_000.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                        let before = ui.cursor().top();
                        page_header(ui, &p, "pusat peralatan", "Temukan alat yang kamu butuhkan", "Semua kebutuhan dokumen PDF tersusun rapi dalam kategori yang mudah dijelajahi.");
                        *out = ui.cursor().top() - before;
                    });
                });
            });
        }
        assert!(wide > 80.0, "{wide}");
        assert!(
            narrow > wide,
            "sempit harus lebih tinggi karena wrap: {narrow} vs {wide}"
        );
    }
}
