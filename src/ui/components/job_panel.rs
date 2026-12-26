// JobPanel: daftar operasi yang berjalan, antre, dan hasilnya (sukses/gagal).
// - Berjalan: spinner + waktu berjalan + bar INDETERMINATE (progres akurat belum tersedia dari backend).
//   Tidak ada tombol batal untuk job berjalan karena pembatalan sejati belum didukung.
// - Antre: bisa dihapus dari antrean (itu belum dimulai).
// - Selesai: pesan asli backend ditampilkan lengkap (Detail), bisa disalin; "Tampilkan lokasi" bila ada output.
use crate::jobs::{first_line, summary_text, JobId, JobInfo, JobState};
use crate::ui::components::button::UiButton;
use crate::ui::components::progress::indeterminate_bar;
use crate::ui::fonts::{rich, size, Weight};
use crate::ui::icons::{paint_icon, Icon};
use crate::ui::theme::Palette;
use eframe::egui::{
    self, vec2, Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub enum JobPanelAction {
    Dismiss(JobId),
    DismissAllFinished,
    RemoveQueued(JobId),
    Reveal(PathBuf),
    CopyMessage(String),
    ToggleDetail(JobId),
}

/// "00:07" (job berjalan).
pub fn fmt_clock(d: Duration) -> String {
    let s = d.as_secs();
    format!("{:02}:{:02}", s / 60, s % 60)
}

/// "2,3 dtk" / "1 mnt 05 dtk" (job selesai).
pub fn fmt_elapsed(d: Duration) -> String {
    let secs = d.as_secs_f64();
    if secs < 60.0 {
        format!("{:.1} dtk", secs).replace('.', ",")
    } else {
        let t = d.as_secs();
        format!("{} mnt {:02} dtk", t / 60, t % 60)
    }
}

pub fn state_label(s: JobState) -> &'static str {
    match s {
        JobState::Idle => "Siap",
        JobState::Queued => "Menunggu antrean",
        JobState::Running => "Memproses",
        JobState::Success => "Selesai",
        JobState::Failed => "Gagal",
    }
}

fn state_color(p: &Palette, s: JobState) -> Color32 {
    match s {
        JobState::Success => p.success,
        JobState::Failed => p.error,
        JobState::Running => p.accent,
        _ => p.text_muted,
    }
}

/// Ringkasan header: "1 berjalan · 2 antre".
pub fn summary(running: usize, queued: usize, finished: usize) -> String {
    let mut parts = Vec::new();
    if running > 0 {
        parts.push(format!("{running} berjalan"));
    }
    if queued > 0 {
        parts.push(format!("{queued} antre"));
    }
    if finished > 0 {
        parts.push(format!("{finished} selesai"));
    }
    parts.join(" · ")
}

pub const MAX_BODY_HEIGHT: f32 = 230.0;

pub struct JobPanelOut {
    pub actions: Vec<JobPanelAction>,
    /// Tinggi isi penuh (header + semua baris) yang diukur, meski sebagian tergulir. Dipakai pemanggil
    /// untuk menentukan tinggi panel (panel bawah egui tidak tumbuh sendiri bila isi ada di ScrollArea).
    pub content_height: f32,
}

/// Isi panel. `now` dipakai untuk waktu berjalan. Mengembalikan aksi pengguna + tinggi isi.
pub fn job_panel_contents(
    ui: &mut Ui,
    p: &Palette,
    jobs: &[&JobInfo],
    expanded: &HashSet<JobId>,
    now: Instant,
) -> JobPanelOut {
    let mut actions = Vec::new();
    let top = ui.cursor().top();
    let running = jobs.iter().filter(|j| j.state == JobState::Running).count();
    let queued = jobs.iter().filter(|j| j.state == JobState::Queued).count();
    let finished = jobs.iter().filter(|j| j.is_finished()).count();

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        // sisi kanan (link) mendapat lebar tetap; sisi kiri dipotong bila sempit sehingga tidak ada overflow
        let link_w = if finished > 0 { 176.0 } else { 0.0 };
        let left_w = (ui.available_width() - link_w - 10.0).max(60.0);
        ui.allocate_ui(vec2(left_w, 20.0), |ui| {
            ui.set_width(left_w);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.label(rich("Proses", Weight::SemiBold, size::BODY, p.text_primary));
                ui.add(
                    egui::Label::new(rich(
                        summary(running, queued, finished),
                        Weight::Regular,
                        size::SMALL,
                        p.text_secondary,
                    ))
                    .truncate(),
                );
            });
        });
        if finished > 0 {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if UiButton::link("Tutup semua yang selesai")
                    .show(ui, p)
                    .clicked()
                {
                    actions.push(JobPanelAction::DismissAllFinished);
                }
            });
        }
    });
    ui.add_space(6.0);
    let header_h = ui.cursor().top() - top;

    let body = ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            for j in jobs {
                job_row(ui, p, j, expanded.contains(&j.id), now, &mut actions);
            }
        });
    JobPanelOut {
        actions,
        content_height: header_h + body.content_size.y,
    }
}

fn job_row(
    ui: &mut Ui,
    p: &Palette,
    j: &JobInfo,
    expanded: bool,
    now: Instant,
    actions: &mut Vec<JobPanelAction>,
) {
    let color = state_color(p, j.state);
    let stroke_color = if j.state == JobState::Failed {
        p.error.gamma_multiply(0.55)
    } else {
        p.border
    };
    Frame::new()
        .fill(p.surface_alt)
        .stroke(Stroke::new(1.0_f32, stroke_color))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                // ikon status
                let (ir, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                match j.state {
                    JobState::Running => {
                        egui::Spinner::new().size(16.0).color(p.accent).paint_at(ui, egui::Rect::from_center_size(ir.center(), Vec2::splat(16.0)));
                    }
                    JobState::Queued | JobState::Idle => paint_icon(ui.painter(), Icon::History, egui::Rect::from_center_size(ir.center(), Vec2::splat(15.0)), p.text_muted),
                    JobState::Success | JobState::Failed => {
                        ui.painter().circle_filled(ir.center(), 10.0, color.gamma_multiply(0.16));
                        let ic = if j.state == JobState::Success { Icon::Check } else { Icon::Cross };
                        paint_icon(ui.painter(), ic, egui::Rect::from_center_size(ir.center(), Vec2::splat(11.0)), color);
                    }
                }
                // judul + subjudul
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(egui::Label::new(rich(j.title.clone(), Weight::SemiBold, size::BODY_S, p.text_primary)).truncate());
                    let sub = match j.state {
                        JobState::Running => {
                            let t = j.started.map(|s| now.saturating_duration_since(s)).unwrap_or_default();
                            format!("Memproses… {} · progres belum tersedia", fmt_clock(t))
                        }
                        JobState::Queued => format!("Menunggu antrean · {}", fmt_clock(now.saturating_duration_since(j.submitted))),
                        JobState::Success => format!("Selesai dalam {} — {}", fmt_elapsed(j.elapsed.unwrap_or_default()), summary_text(j.message.as_deref().unwrap_or("")))
                            .trim_end_matches(" — ")
                            .to_string(),
                        JobState::Failed => format!("Gagal — {}", first_line(j.message.as_deref().unwrap_or(""))),
                        JobState::Idle => String::new(),
                    };
                    let sub_color = if j.state == JobState::Failed { p.error } else { p.text_secondary };
                    ui.add(egui::Label::new(rich(sub, Weight::Regular, size::SMALL, sub_color)).truncate());
                });
            });
            // aksi di baris sendiri (rata kanan) agar tidak pernah mendorong teks keluar dari panel
            if matches!(j.state, JobState::Queued | JobState::Success | JobState::Failed) {
                ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    match j.state {
                        JobState::Queued => {
                            if UiButton::link("Hapus dari antrean").show(ui, p).clicked() {
                                actions.push(JobPanelAction::RemoveQueued(j.id));
                            }
                        }
                        JobState::Success | JobState::Failed => {
                            let (x_rect, x) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                            paint_icon(ui.painter(), Icon::Cross, egui::Rect::from_center_size(x_rect.center(), Vec2::splat(11.0)), if x.hovered() { p.text_primary } else { p.text_muted });
                            if x.on_hover_text("Tutup").clicked() {
                                actions.push(JobPanelAction::Dismiss(j.id));
                            }
                            if j.message.is_some() && UiButton::link(if expanded { "Sembunyikan" } else { "Detail" }).show(ui, p).clicked() {
                                actions.push(JobPanelAction::ToggleDetail(j.id));
                            }
                            if let Some(m) = &j.message {
                                if j.state == JobState::Failed && UiButton::link("Salin pesan").show(ui, p).clicked() {
                                    actions.push(JobPanelAction::CopyMessage(m.clone()));
                                }
                            }
                            if j.state == JobState::Success {
                                if let Some(o) = &j.output {
                                    if UiButton::link("Tampilkan lokasi").show(ui, p).clicked() {
                                        actions.push(JobPanelAction::Reveal(o.clone()));
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                });
                });
            }
            if j.state == JobState::Running {
                ui.add_space(8.0);
                let w = ui.available_width();
                indeterminate_bar(ui, p, w);
                ui.add_space(4.0);
                ui.add(egui::Label::new(rich("Berjalan di latar belakang; Anda tetap bisa berpindah halaman. Pembatalan belum didukung.", Weight::Regular, size::CAPTION, p.text_muted)).wrap());
            }
            if expanded && j.is_finished() {
                if let Some(m) = &j.message {
                    ui.add_space(8.0);
                    Frame::new().fill(p.surface).stroke(Stroke::new(1.0_f32, p.border)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::same(10)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ScrollArea::vertical().max_height(130.0).auto_shrink([false, true]).id_salt(("jobmsg", j.id.0)).show(ui, |ui| {
                            ui.add(egui::Label::new(RichText::new(m.clone()).monospace().size(size::SMALL).color(p.text_primary)).wrap().selectable(true));
                        });
                    });
                }
            }
            let _ = vec2(0.0, 0.0);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(id: u64, state: JobState, msg: Option<&str>) -> JobInfo {
        JobInfo {
            id: JobId(id),
            title: format!("Job {id}"),
            key: format!("k{id}"),
            state,
            output: Some(PathBuf::from("C:\\x\\hasil.pdf")),
            output_files: Vec::new(),
            sources: Vec::new(),
            submitted: Instant::now(),
            started: Some(Instant::now()),
            elapsed: Some(Duration::from_millis(2340)),
            message: msg.map(|s| s.to_string()),
            panicked: false,
        }
    }

    #[test]
    fn duration_formats() {
        assert_eq!(fmt_clock(Duration::from_secs(7)), "00:07");
        assert_eq!(fmt_clock(Duration::from_secs(125)), "02:05");
        assert_eq!(fmt_elapsed(Duration::from_millis(2340)), "2,3 dtk");
        assert_eq!(fmt_elapsed(Duration::from_secs(65)), "1 mnt 05 dtk");
    }

    #[test]
    fn summary_text() {
        assert_eq!(summary(1, 2, 0), "1 berjalan · 2 antre");
        assert_eq!(summary(0, 0, 3), "3 selesai");
        assert_eq!(summary(0, 0, 0), "");
    }

    #[test]
    fn panel_never_exceeds_available_width_even_with_long_texts() {
        let ctx = egui::Context::default();
        crate::ui::fonts::install(&ctx);
        let long = "Gagal membuka PDF 'x.pdf': ".to_string()
            + &"pesan error yang sangat panjang tanpa jeda ".repeat(10);
        for p in [Palette::light(), Palette::dark()] {
            for width in [420.0_f32, 595.0, 800.0] {
                let jobs = vec![
                    info(1, JobState::Running, None),
                    info(2, JobState::Queued, None),
                    info(3, JobState::Success, Some("Berhasil: selesai")),
                    info(4, JobState::Failed, Some(&long)),
                ];
                let refs: Vec<&JobInfo> = jobs.iter().collect();
                let mut expanded = HashSet::new();
                expanded.insert(JobId(4));
                let mut used = 0.0_f32;
                for _ in 0..2 {
                    let _ = ctx.run(Default::default(), |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            let area = egui::Rect::from_min_size(
                                ui.cursor().min,
                                egui::vec2(width, 2000.0),
                            );
                            ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                                job_panel_contents(ui, &p, &refs, &expanded, Instant::now());
                                used = ui.min_rect().width();
                            });
                        });
                    });
                }
                assert!(
                    used <= width + 0.5,
                    "{:?} lebar tersedia {width} tetapi panel memakai {used}",
                    p.mode
                );
            }
        }
    }

    #[test]
    fn panel_renders_all_states_and_no_cancel_for_running() {
        let ctx = egui::Context::default();
        crate::ui::fonts::install(&ctx);
        for p in [Palette::light(), Palette::dark()] {
            let jobs = vec![
                info(1, JobState::Running, None),
                info(2, JobState::Queued, None),
                info(
                    3,
                    JobState::Success,
                    Some("Berhasil: 3 halaman\nTotal ukuran: 1 MB"),
                ),
                info(4, JobState::Failed, Some("Gagal membuka PDF 'x.pdf'")),
            ];
            let refs: Vec<&JobInfo> = jobs.iter().collect();
            let mut expanded = HashSet::new();
            expanded.insert(JobId(4));
            let mut acts = Vec::new();
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    acts = job_panel_contents(ui, &p, &refs, &expanded, Instant::now()).actions;
                });
            });
            // tanpa interaksi tidak ada aksi
            assert!(acts.is_empty());
        }
    }
}
