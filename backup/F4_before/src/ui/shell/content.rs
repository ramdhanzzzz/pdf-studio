// Area konten utama: latar canvas, margin kiri 38 / kanan 35, lebar maksimum 1136 (Figma),
// header halaman standar + isi. Pada fase ini isi halaman masih PLACEHOLDER (dikerjakan di fase berikutnya).
use super::page::Page;
use super::{CONTENT_LEFT, CONTENT_MAX, CONTENT_RIGHT};
use crate::ui::components::card::Card;
use crate::ui::components::page_header::page_header;
use crate::ui::components::status::{status_chip, StatusKind};
use crate::ui::fonts::{rich, size, Weight};
use crate::ui::theme::Palette;
use eframe::egui::{self, Context, Frame, Margin, Rect};

#[derive(Clone, Debug)]
pub struct ContentOut {
    pub rect: Rect,
    /// Rect isi (header + placeholder) setelah dibatasi lebar maksimum.
    pub body: Rect,
}

impl Default for ContentOut {
    fn default() -> Self {
        Self { rect: Rect::ZERO, body: Rect::ZERO }
    }
}

pub fn show(ctx: &Context, p: &Palette, page: Page) -> ContentOut {
    let mut out = ContentOut::default();
    egui::CentralPanel::default()
        .frame(Frame::new().fill(p.canvas).inner_margin(Margin { left: CONTENT_LEFT, right: CONTENT_RIGHT, top: 0, bottom: 0 }))
        .show(ctx, |ui| {
            out.rect = ui.max_rect();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                // batasi (bukan paksa) lebar: set_max_width saja akan MELEBARKAN ui melewati area yang tersedia.
                ui.set_max_width(ui.available_width().min(CONTENT_MAX));
                let meta = page.meta();
                let top = ui.cursor().min;
                page_header(ui, p, &meta.eyebrow, &meta.title, &meta.subtitle);
                ui.add_space(20.0);
                placeholder_body(ui, p, page);
                ui.add_space(32.0);
                out.body = Rect::from_min_max(top, ui.min_rect().max);
            });
        });
    out
}

/// Isi sementara: menandai jelas bahwa halaman belum dibuat (bukan fitur yang berfungsi).
fn placeholder_body(ui: &mut egui::Ui, p: &Palette, page: Page) {
    let meta = page.meta();
    let w = ui.available_width();
    Card::new().radius(10).padding(24).min_size(egui::vec2(w, 0.0)).show(ui, p, |ui, t| {
        ui.spacing_mut().item_spacing.y = 8.0;
        status_chip(ui, p, StatusKind::Neutral, "Placeholder — isi halaman belum dibuat");
        ui.add_space(4.0);
        ui.add(egui::Label::new(rich("Isi halaman ini dikerjakan pada fase berikutnya.", Weight::SemiBold, size::TITLE_S, t.title)).wrap());
        ui.add(
            egui::Label::new(rich(
                "Application shell hanya menyediakan sidebar, top bar, header halaman, navigasi, dan tema. Workflow tool belum tersambung di UI baru; gunakan UI lama untuk menjalankan tool.",
                Weight::Regular,
                size::BODY_S,
                t.desc,
            ))
            .wrap(),
        );
        let frame = match meta.figma {
            Some((l, d)) => format!("Frame Figma: Light {l}  ·  Dark {d}"),
            None => "Tidak ada frame Figma untuk halaman ini.".to_string(),
        };
        ui.add(egui::Label::new(rich(frame, Weight::Regular, size::CAPTION, t.desc_muted)).wrap());
    });
}
