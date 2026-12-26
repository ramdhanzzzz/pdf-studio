// Panel uji job runner (F4) — SEMENTARA. Ditampilkan di halaman placeholder agar perilaku job runner,
// JobPanel, Toast, dan dialog konfirmasi dapat dicoba dengan operasi backend nyata sebelum halaman
// sebenarnya dibuat. Akan dihapus saat halaman nyata tersambung ke job runner.
use super::demo::{KEY_FAIL, KEY_HEAVY, KEY_OVERWRITE, KEY_PANIC, KEY_QUICK};
use crate::jobs::JobRunner;
use crate::ui::components::button::UiButton;
use crate::ui::components::card::Card;
use crate::ui::fonts::{rich, size, Weight};
use crate::ui::theme::Palette;
use eframe::egui::{vec2, Ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DevAction {
    Heavy,
    Quick,
    Fail,
    Panic,
    Overwrite,
}

pub const HEAVY_PAGES: usize = 120;
pub const HEAVY_DPI: u32 = 200;

pub fn show(ui: &mut Ui, p: &Palette, jobs: &JobRunner) -> Vec<DevAction> {
    let mut out = Vec::new();
    let w = ui.available_width();
    Card::new().radius(10).padding(20).min_size(vec2(w, 0.0)).show(ui, p, |ui, t| {
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.add(eframe::egui::Label::new(rich("Panel uji Job Runner (sementara — F4)", Weight::SemiBold, size::TITLE_S, t.title)).wrap());
        ui.add(
            eframe::egui::Label::new(rich(
                "Menjalankan operasi PDF nyata di thread pekerja. Pindah halaman, buka Pengaturan, ganti tema, atau ketik di pencarian selagi operasi berjalan: UI harus tetap responsif. Klik berulang pada operasi yang sama diabaikan.",
                Weight::Regular,
                size::BODY_S,
                t.desc,
            ))
            .wrap(),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
            let items: [(&str, &str, DevAction); 5] = [
                (&format!("Operasi berat ({HEAVY_PAGES} hal → JPG)"), KEY_HEAVY, DevAction::Heavy),
                ("Operasi cepat (sukses)", KEY_QUICK, DevAction::Quick),
                ("Operasi gagal (file tidak ada)", KEY_FAIL, DevAction::Fail),
                ("Uji panic worker", KEY_PANIC, DevAction::Panic),
                ("Uji konfirmasi timpa file", KEY_OVERWRITE, DevAction::Overwrite),
            ];
            for (label, key, act) in items {
                // tombol nonaktif selama operasi yang sama masih antre/berjalan
                let enabled = !jobs.is_key_active(key);
                if UiButton::secondary(label).enabled(enabled).min_size(vec2(0.0, 36.0)).show(ui, p).clicked() {
                    out.push(act);
                }
            }
        });
    });
    out
}
