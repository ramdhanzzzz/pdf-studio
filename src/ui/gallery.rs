// Galeri komponen: halaman pemeriksaan visual design system (BUKAN halaman aplikasi).
// Jalankan: pdf-studio --gallery [--theme=light|dark] [--page=0|1|2] [--shot=C:\path\out.png]
// Dengan --shot, galeri mengambil screenshot jendela lalu menutup diri.
use super::assets::Assets;
use super::components::badge::{badge, BadgeKind};
use super::components::button::UiButton;
use super::components::card::Card;
use super::components::divider::{divider, vdivider};
use super::components::dropdown::dropdown;
use super::components::input::TextField;
use super::components::status::{status_chip, status_dot, status_text, StatusKind, ALL_STATUS};
use super::components::tooltip::{tooltip_preview, with_tooltip};
use super::components::{track_input_modality, WidgetState, ALL_STATES};
use super::fonts::{self, rich, size, Weight, ALL_WEIGHTS};
use super::icons::{paint_icon, Icon, ALL_ICONS};
use super::shot::ShotDriver;
use super::theme::{self, Palette, ThemeMode};
use eframe::egui::{self, vec2, Color32, CornerRadius, Sense, Stroke, StrokeKind, Ui};
use std::path::PathBuf;

pub struct GalleryOptions {
    pub mode: Option<ThemeMode>,
    pub page: usize,
    pub shot: Option<PathBuf>,
}

pub struct Gallery {
    mode: ThemeMode,
    page: usize,
    shot: ShotDriver,
    assets: Assets,
    text_a: String,
    text_b: String,
    text_c: String,
    drop_sel: usize,
    toggled: bool,
}

impl Gallery {
    pub fn new(cc: &eframe::CreationContext<'_>, opt: GalleryOptions) -> Self {
        fonts::install(&cc.egui_ctx);
        let mode = ThemeMode::resolve(opt.mode, cc.egui_ctx.system_theme());
        theme::apply(&cc.egui_ctx, &Palette::for_mode(mode));
        Self {
            mode,
            page: opt.page.min(2),
            shot: ShotDriver::new(opt.shot),
            assets: Assets::load(&cc.egui_ctx),
            text_a: "1-3".into(),
            text_b: String::new(),
            text_c: "dokumen_bagian".into(),
            drop_sel: 0,
            toggled: false,
        }
    }
}

fn caption(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(rich(text, Weight::Bold, size::CAPTION, p.text_muted));
}

fn section_title(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(6.0);
    ui.label(rich(text, Weight::Bold, size::SECTION, p.text_primary));
    ui.add_space(2.0);
}

/// Baris dengan satu sel per state; sel punya lebar tetap agar kolom rata.
fn state_row(
    ui: &mut Ui,
    p: &Palette,
    title: &str,
    cell_w: f32,
    mut cell: impl FnMut(&mut Ui, WidgetState),
) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.allocate_ui(vec2(96.0, 20.0), |ui| {
            ui.set_width(96.0);
            ui.label(rich(title, Weight::SemiBold, size::SMALL, p.text_secondary));
        });
        for s in ALL_STATES {
            ui.allocate_ui(vec2(cell_w, 20.0), |ui| {
                ui.set_width(cell_w);
                cell(ui, s);
            });
        }
    });
}

fn header_row(ui: &mut Ui, p: &Palette, cell_w: f32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(96.0);
        for s in ALL_STATES {
            ui.allocate_ui(vec2(cell_w, 16.0), |ui| {
                ui.set_width(cell_w);
                caption(ui, p, &s.label().to_uppercase());
            });
        }
    });
}

fn swatch(ui: &mut Ui, p: &Palette, name: &str, c: Color32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (r, _) = ui.allocate_exact_size(vec2(26.0, 18.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::same(4), c);
        ui.painter().rect_stroke(
            r,
            CornerRadius::same(4),
            Stroke::new(1.0_f32, p.border_hover),
            StrokeKind::Inside,
        );
        ui.label(rich(
            format!("{name}  #{:02x}{:02x}{:02x}", c.r(), c.g(), c.b()),
            Weight::Regular,
            size::CAPTION,
            p.text_secondary,
        ));
    });
}

impl Gallery {
    fn page_foundation(&mut self, ui: &mut Ui, p: &Palette) {
        section_title(ui, p, "Logo & ikon");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 18.0;
            self.assets.logo(ui, 34.0);
            self.assets.logo(ui, 56.0);
            self.assets.logo(ui, 88.0);
            vdivider(ui, p, 60.0);
            // Folder: tile storage (32, subtle) dan tile export bar (32, export_tile), 24 & 20 px
            for (bg, isz) in [(p.subtle, 24.0), (p.export_tile, 20.0)] {
                let (r, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(8), bg);
                paint_icon(
                    ui.painter(),
                    Icon::Folder,
                    egui::Rect::from_center_size(r.center(), vec2(isz, isz)),
                    p.text_secondary,
                );
            }
            vdivider(ui, p, 60.0);
            for ic in ALL_ICONS {
                let (r, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
                paint_icon(ui.painter(), ic, r, p.text_primary);
                with_tooltip(resp, p, ic.name());
            }
            vdivider(ui, p, 60.0);
            // folder besar untuk memeriksa bentuk
            let (r, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
            paint_icon(ui.painter(), Icon::Folder, r, p.accent);
        });

        section_title(ui, p, "Tipografi — Inter (4 weight) + fallback egui");
        for w in ALL_WEIGHTS {
            ui.horizontal(|ui| {
                ui.allocate_ui(vec2(80.0, 20.0), |ui| {
                    ui.label(rich(
                        w.label(),
                        Weight::Regular,
                        size::CAPTION,
                        p.text_muted,
                    ))
                });
                ui.label(rich(
                    "Semua urusan PDF, satu tempat.",
                    w,
                    18.0,
                    p.text_primary,
                ));
                ui.add_space(14.0);
                ui.label(rich(
                    "Gabung PDF 0123456789 — 13px",
                    w,
                    size::BODY,
                    p.text_secondary,
                ));
            });
        }
        ui.label(rich(
            "Glyph: → ↗ tersedia (Inter/fallback). ⌕ ☼ ◐ ✎ ⌂ = kotak (tidak ada di font mana pun) → wajib memakai ikon Painter, bukan glyph.",
            Weight::Regular,
            size::BODY_S,
            p.text_secondary,
        ));

        section_title(ui, p, "Palet — token inti");
        let items: Vec<(&str, Color32)> = vec![
            ("canvas", p.canvas),
            ("surface", p.surface),
            ("surface_alt", p.surface_alt),
            ("subtle", p.subtle),
            ("accent_tint", p.accent_tint),
            ("accent", p.accent),
            ("border", p.border),
            ("border_export", p.border_export),
            ("text_primary", p.text_primary),
            ("text_secondary", p.text_secondary),
            ("text_muted", p.text_muted),
            ("success", p.success),
            ("export_bar", p.export_bar),
            ("editor_canvas", p.editor_canvas),
            ("track", p.track),
            ("accent_hover*", p.accent_hover),
            ("accent_pressed", p.accent_pressed),
            ("hover_bg*", p.hover_bg),
            ("disabled_bg*", p.disabled_bg),
            ("warning*", p.warning),
            ("error*", p.error),
            ("neutral_tint", p.neutral_tint),
        ];
        egui::Grid::new("sw")
            .num_columns(4)
            .spacing([28.0, 6.0])
            .show(ui, |ui| {
                for (i, (n, c)) in items.iter().enumerate() {
                    swatch(ui, p, n, *c);
                    if i % 4 == 3 {
                        ui.end_row();
                    }
                }
            });
        ui.label(rich(
            "* = USULAN implementasi (tidak ada di Figma)",
            Weight::Regular,
            size::CAPTION,
            p.text_muted,
        ));
    }

    fn page_controls(&mut self, ui: &mut Ui, p: &Palette) {
        const CW: f32 = 156.0;
        header_row(ui, p, CW);
        section_title(ui, p, "Tombol");
        state_row(ui, p, "Primary", CW, |ui, s| {
            UiButton::primary("Gabungkan PDF")
                .min_size(vec2(138.0, 38.0))
                .force_state(s)
                .show(ui, p);
        });
        ui.add_space(6.0);
        state_row(ui, p, "Secondary", CW, |ui, s| {
            UiButton::secondary("Pilih folder")
                .icon(Icon::Folder)
                .min_size(vec2(130.0, 36.0))
                .force_state(s)
                .show(ui, p);
        });
        ui.add_space(6.0);
        state_row(ui, p, "Link", CW, |ui, s| {
            UiButton::link("Lihat semua alat")
                .arrow()
                .force_state(s)
                .show(ui, p);
        });

        section_title(ui, p, "Input teks");
        ui.add_space(4.0);
        state_row(ui, p, "TextField", CW, |ui, s| {
            let mut v = match s {
                WidgetState::Error => "9-2".to_owned(),
                WidgetState::Disabled => "dokumen".to_owned(),
                _ => "1-3".to_owned(),
            };
            let mut f = TextField::new(&mut v)
                .width(138.0)
                .hint("contoh: 1-3")
                .id_salt(("tf", s.label()))
                .force_state(s);
            if s == WidgetState::Error {
                f = f.error("Rentang tidak valid");
            }
            f.show(ui, p);
        });

        ui.add_space(22.0);
        section_title(ui, p, "Dropdown");
        let opts = ["90°", "180°", "270°"];
        state_row(ui, p, "Dropdown", CW, |ui, s| {
            let mut sel = 1usize;
            dropdown(
                ui,
                p,
                ("dd", s.label()),
                &mut sel,
                &opts,
                118.0,
                s != WidgetState::Disabled,
                false,
                Some(s),
            );
        });

        section_title(ui, p, "Interaktif (coba hover, klik, Tab untuk fokus)");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let r = UiButton::primary("Primary aktif")
                .min_size(vec2(138.0, 38.0))
                .show(ui, p);
            with_tooltip(r, p, "Tooltip pada tombol primer");
            let r = UiButton::secondary("Toggle terpilih")
                .selected(self.toggled)
                .min_size(vec2(130.0, 36.0))
                .show(ui, p);
            if r.clicked() {
                self.toggled = !self.toggled;
            }
            UiButton::primary("Nonaktif")
                .enabled(false)
                .min_size(vec2(110.0, 38.0))
                .show(ui, p);
            TextField::new(&mut self.text_a)
                .width(160.0)
                .label("Rentang halaman")
                .id_salt("live_a")
                .show(ui, p);
            let err = if self.text_b.trim().is_empty() {
                None
            } else {
                Some("Hanya angka dan tanda -")
            };
            let mut f = TextField::new(&mut self.text_b)
                .width(160.0)
                .label("Dengan validasi")
                .hint("ketik apa saja")
                .id_salt("live_b");
            if let Some(e) = err {
                f = f.error(e);
            }
            f.show(ui, p);
            ui.vertical(|ui| {
                ui.label(rich(
                    "Dropdown",
                    Weight::Medium,
                    size::CAPTION,
                    p.text_secondary,
                ));
                ui.add_space(4.0);
                dropdown(
                    ui,
                    p,
                    "live_dd",
                    &mut self.drop_sel,
                    &["Indonesia", "English (segera)"],
                    140.0,
                    true,
                    false,
                    None,
                );
            });
        });
        let _ = &self.text_c;
    }

    fn page_surfaces(&mut self, ui: &mut Ui, p: &Palette) {
        const CW: f32 = 156.0;
        header_row(ui, p, CW);
        section_title(ui, p, "Card");
        state_row(ui, p, "Card", CW, |ui, s| {
            Card::new()
                .radius(10)
                .padding(14)
                .min_size(vec2(142.0, 96.0))
                .force_state(s)
                .show(ui, p, |ui, t| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(rich("Seimbang", Weight::SemiBold, size::TITLE_S, t.title));
                    ui.label(rich(
                        "Pilihan untuk umum",
                        Weight::Regular,
                        size::CAPTION,
                        t.desc,
                    ));
                    ui.label(rich(
                        "Kualitas seimbang",
                        Weight::Regular,
                        size::CAPTION,
                        t.desc_muted,
                    ));
                });
        });

        ui.add_space(12.0);
        section_title(
            ui,
            p,
            "Badge & divider (di atas permukaan kartu, seperti di Figma)",
        );
        Card::new().radius(10).padding(14).show(ui, p, |ui, _| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                badge(ui, p, "PDF", BadgeKind::FileAccent);
                badge(ui, p, "DOC", BadgeKind::FileNeutral);
                badge(ui, p, "Versi desktop", BadgeKind::Pill);
                badge(ui, p, "Baru", BadgeKind::PillAccent);
                vdivider(ui, p, 28.0);
                ui.label(rich(
                    "Divider →",
                    Weight::Regular,
                    size::BODY_S,
                    p.text_secondary,
                ));
                ui.allocate_ui(vec2(220.0, 12.0), |ui| {
                    ui.add_space(5.0);
                    divider(ui, p);
                });
            });
        });

        section_title(
            ui,
            p,
            "Tooltip (pratinjau statis; tooltip asli muncul saat hover)",
        );
        tooltip_preview(ui, p, "Folder khusus untuk ekspor ini");

        section_title(ui, p, "Status");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            for k in ALL_STATUS {
                status_dot(ui, p, k);
            }
            vdivider(ui, p, 20.0);
            status_chip(ui, p, StatusKind::Success, "Diproses secara lokal");
            status_chip(ui, p, StatusKind::Warning, "Tesseract tidak ditemukan");
            status_chip(ui, p, StatusKind::Error, "Gagal memuat");
            status_chip(ui, p, StatusKind::Checking, "Memeriksa...");
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            status_text(ui, p, StatusKind::Success, "pdfium.dll: OK");
            status_text(ui, p, StatusKind::Warning, "Argos: tidak ada");
            status_text(ui, p, StatusKind::Error, "LibreOffice: gagal");
            status_text(ui, p, StatusKind::Neutral, "Browser: —");
            status_text(ui, p, StatusKind::Checking, "Tesseract: memeriksa...");
        });
    }
}

impl eframe::App for Gallery {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        track_input_modality(ctx);
        let p = Palette::for_mode(self.mode);
        egui::TopBottomPanel::top("gallery_top")
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(egui::Margin::symmetric(24, 10))
                    .stroke(Stroke::new(1.0_f32, p.border)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    self.assets.logo(ui, 28.0);
                    ui.label(rich(
                        "Galeri Komponen — F2 Design System",
                        Weight::Bold,
                        size::TITLE_S,
                        p.text_primary,
                    ));
                    ui.label(rich(
                        format!("tema: {}", self.mode.code()),
                        Weight::Medium,
                        size::SMALL,
                        p.text_secondary,
                    ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if UiButton::secondary(if self.mode.is_dark() {
                            "Ke Light"
                        } else {
                            "Ke Dark"
                        })
                        .show(ui, &p)
                        .clicked()
                        {
                            self.mode = self.mode.toggled();
                            theme::apply(ctx, &Palette::for_mode(self.mode));
                        }
                        for (i, n) in ["Fondasi", "Kontrol", "Permukaan"].iter().enumerate().rev() {
                            if UiButton::secondary(*n)
                                .selected(self.page == i)
                                .min_size(vec2(88.0, 32.0))
                                .show(ui, &p)
                                .clicked()
                            {
                                self.page = i;
                            }
                        }
                    });
                });
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(24, 8)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.page {
                        0 => self.page_foundation(ui, &p),
                        1 => self.page_controls(ui, &p),
                        _ => self.page_surfaces(ui, &p),
                    });
            });

        self.shot.drive(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Render semua halaman galeri di kedua tema tanpa panic (headless).
    #[test]
    fn all_gallery_pages_render_in_both_themes() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let ctx = egui::Context::default();
            fonts::install(&ctx);
            let p = Palette::for_mode(mode);
            theme::apply(&ctx, &p);
            let assets = Assets::load(&ctx);
            let mut g = Gallery {
                mode,
                page: 0,
                shot: ShotDriver::new(None),
                assets,
                text_a: "1-3".into(),
                text_b: "x".into(),
                text_c: String::new(),
                drop_sel: 0,
                toggled: true,
            };
            for page in 0..3 {
                g.page = page;
                let _ = ctx.run(Default::default(), |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| match g.page {
                        0 => g.page_foundation(ui, &p),
                        1 => g.page_controls(ui, &p),
                        _ => g.page_surfaces(ui, &p),
                    });
                });
            }
        }
    }
}
