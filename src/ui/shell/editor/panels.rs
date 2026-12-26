// Panel-panel ruang kerja editor: toolbar (dokumen, undo/redo, navigasi halaman,
// zoom, simpan), rail alat, panel kiri (konten, halaman, opsi lain), dan panel
// properti kanan untuk overlay terpilih.
use super::*;
use crate::tools::Tool;
use crate::ui::components::button::UiButton;
use crate::ui::fonts::{font, rich, size, Weight};
use crate::ui::icons::{paint_icon, Icon};
use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, Layout, Painter, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2,
};

/// Aksi tombol pengaturan halaman di panel kiri.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageOp {
    RotateLeft,
    RotateRight,
    Up,
    Down,
    Duplicate,
    Delete,
}

impl Editor {
    // ---------- toolbar atas ----------

    pub(super) fn show_toolbar(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        p: &Palette,
        save_clicked: &mut bool,
    ) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter_at(rect);
        let loaded = !self.sources.is_empty() && !self.plan.pages.is_empty();
        let total = self.plan.pages.len();
        let wide = rect.width() >= 840.0;
        let cy = rect.center().y;
        let pad = 10.0;

        // ---- blok kanan: [Simpan] [zoom - % + Fit] ----
        let save_label = if wide {
            "Simpan salinan PDF"
        } else {
            "Simpan PDF"
        };
        let save_w = (measure(ui, save_label, Weight::SemiBold, size::SMALL) + 36.0 + 23.0).ceil();
        let zbtn_w = 26.0;
        let pct_w = 42.0;
        let fit_w = 34.0;
        let zoom_w = zbtn_w * 2.0 + pct_w + fit_w + 12.0;
        let save_rect = Rect::from_min_size(
            egui::pos2(rect.right() - pad - save_w, cy - 16.0),
            Vec2::new(save_w, 32.0),
        );
        let zoom_x = save_rect.left() - 8.0 - zoom_w;
        let fit_rect = Rect::from_min_size(
            egui::pos2(zoom_x + zoom_w - fit_w, cy - 14.0),
            Vec2::new(fit_w, 28.0),
        );
        let plus_rect = Rect::from_min_size(
            egui::pos2(fit_rect.left() - 4.0 - zbtn_w, cy - 14.0),
            Vec2::new(zbtn_w, 28.0),
        );
        let pct_rect = Rect::from_min_size(
            egui::pos2(plus_rect.left() - 4.0 - pct_w, cy - 14.0),
            Vec2::new(pct_w, 28.0),
        );
        let minus_rect = Rect::from_min_size(
            egui::pos2(pct_rect.left() - 4.0 - zbtn_w, cy - 14.0),
            Vec2::new(zbtn_w, 28.0),
        );

        // ---- blok kiri: nama dokumen, Buka, undo/redo, navigasi halaman ----
        let left_x = rect.left() + pad;
        let buka_label = if wide { "Buka PDF" } else { "Buka" };
        let buka_w = (measure(ui, buka_label, Weight::SemiBold, size::SMALL) + 36.0).ceil();
        let hist_w = 28.0;
        let cur = if total > 0 {
            self.current.min(total - 1) + 1
        } else {
            1
        };
        let nav_label = if wide {
            format!("Hal {cur} / {}", total.max(1))
        } else {
            format!("{cur} / {}", total.max(1))
        };
        let nav_label_w = measure(ui, &nav_label, Weight::Medium, size::SMALL) + 2.0;
        let nav_w = if loaded {
            24.0 + 4.0 + nav_label_w + 4.0 + 24.0
        } else {
            0.0
        };
        let gap = 6.0;
        let fixed_after_name =
            buka_w + gap + hist_w + 4.0 + hist_w + if loaded { 10.0 + nav_w } else { 0.0 };
        let name_w = (zoom_x - 8.0 - left_x - gap - fixed_after_name).max(0.0);
        let show_name = name_w >= 30.0;
        let buka_x = left_x + if show_name { name_w + gap } else { 0.0 };
        let undo_x = buka_x + buka_w + gap;
        let redo_x = undo_x + hist_w + 4.0;
        let nav_x = redo_x + hist_w + 10.0;

        if show_name {
            let name = self
                .path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Edit PDF".into());
            let icon_rect = Rect::from_center_size(egui::pos2(left_x + 7.0, cy), Vec2::splat(14.0));
            paint_icon(&painter, Icon::FileText, icon_rect, p.text_muted);
            let g = super::canvas::truncate_galley(
                &painter,
                &name,
                font(Weight::Medium, size::BODY_S),
                p.text_primary,
                (name_w - 22.0).max(8.0),
            );
            painter.galley(
                egui::pos2(left_x + 19.0, cy - g.size().y / 2.0),
                g,
                p.text_primary,
            );
        }

        // tombol Buka
        let mut open = false;
        let buka_rect = Rect::from_min_size(egui::pos2(buka_x, cy - 16.0), Vec2::new(buka_w, 32.0));
        sub_ui(
            ui,
            buka_rect,
            "ed-tb-buka",
            Layout::left_to_right(Align::Center),
            |ui| {
                let resp = UiButton::secondary(buka_label)
                    .min_size(Vec2::new(buka_w, 32.0))
                    .radius(7)
                    .show(ui, p);
                if resp.on_hover_text("Buka file PDF lain di editor").clicked() {
                    open = true;
                }
            },
        );

        // undo / redo
        let undo_rect = Rect::from_min_size(egui::pos2(undo_x, cy - 14.0), Vec2::new(hist_w, 28.0));
        let redo_rect = Rect::from_min_size(egui::pos2(redo_x, cy - 14.0), Vec2::new(hist_w, 28.0));
        let undo_clicked = flat_icon_button(
            ui,
            undo_rect,
            "tb-undo",
            p,
            loaded && !self.undo.is_empty(),
            false,
            "Undo (Ctrl+Z)",
            |pt, r, c| paint_undo_icon(pt, r, c, false),
        )
        .clicked();
        let redo_clicked = flat_icon_button(
            ui,
            redo_rect,
            "tb-redo",
            p,
            loaded && !self.redo.is_empty(),
            false,
            "Redo (Ctrl+Y atau Ctrl+Shift+Z)",
            |pt, r, c| paint_undo_icon(pt, r, c, true),
        )
        .clicked();

        // navigasi halaman
        if loaded {
            let prev_rect =
                Rect::from_min_size(egui::pos2(nav_x, cy - 14.0), Vec2::new(24.0, 28.0));
            let label_x = nav_x + 24.0 + 4.0;
            let next_rect = Rect::from_min_size(
                egui::pos2(label_x + nav_label_w + 4.0, cy - 14.0),
                Vec2::new(24.0, 28.0),
            );
            let prev = flat_icon_button(
                ui,
                prev_rect,
                "tb-prev",
                p,
                self.current > 0,
                false,
                "Halaman sebelumnya",
                |pt, r, c| paint_chevron_icon(pt, r, c, true),
            );
            let next = flat_icon_button(
                ui,
                next_rect,
                "tb-next",
                p,
                self.current + 1 < total,
                false,
                "Halaman berikutnya",
                |pt, r, c| paint_chevron_icon(pt, r, c, false),
            );
            let g = painter.layout_no_wrap(
                nav_label.clone(),
                font(Weight::Medium, size::SMALL),
                p.text_secondary,
            );
            painter.galley(
                egui::pos2(
                    label_x + (nav_label_w - g.size().x) / 2.0,
                    cy - g.size().y / 2.0,
                ),
                g,
                p.text_secondary,
            );
            if prev.clicked() {
                self.goto_page(self.current.saturating_sub(1));
            }
            if next.clicked() && self.current + 1 < total {
                self.goto_page(self.current + 1);
            }
        }

        // zoom
        let minus = flat_icon_button(
            ui,
            minus_rect,
            "tb-zoom-out",
            p,
            loaded,
            false,
            "Perkecil",
            |pt, r, c| paint_sign(pt, r, c, false),
        );
        let plus = flat_icon_button(
            ui,
            plus_rect,
            "tb-zoom-in",
            p,
            loaded,
            false,
            "Perbesar",
            |pt, r, c| paint_sign(pt, r, c, true),
        );
        let fit_sel = (self.zoom - 1.0).abs() < 0.01;
        let fit = flat_icon_button(
            ui,
            fit_rect,
            "tb-fit",
            p,
            loaded,
            fit_sel,
            "Sesuaikan halaman ke kanvas",
            |pt, r, c| {
                let g = pt.layout_no_wrap("Fit".into(), font(Weight::SemiBold, size::CAPTION), c);
                pt.galley(r.center() - g.size() / 2.0, g, c);
            },
        );
        let pct = format!("{:.0}%", self.zoom * 100.0);
        let pg = painter.layout_no_wrap(pct, font(Weight::Medium, size::CAPTION), p.text_secondary);
        painter.galley(pct_rect.center() - pg.size() / 2.0, pg, p.text_secondary);
        if minus.clicked() {
            self.zoom_by(1.0 / 1.15);
        }
        if plus.clicked() {
            self.zoom_by(1.15);
        }
        if fit.clicked() {
            self.zoom_reset();
        }

        // simpan salinan
        sub_ui(
            ui,
            save_rect,
            "ed-tb-save",
            Layout::left_to_right(Align::Center),
            |ui| {
                let resp = UiButton::primary(save_label)
                    .icon(Icon::Download)
                    .min_size(Vec2::new(save_w, 32.0))
                    .radius(7)
                    .enabled(loaded)
                    .show(ui, p);
                let resp = if loaded {
                    resp.on_hover_text("Simpan sebagai salinan *_edit.pdf di folder ekspor")
                } else {
                    resp.on_disabled_hover_text("Buka PDF terlebih dahulu")
                };
                if resp.clicked() {
                    *save_clicked = true;
                }
            },
        );

        if undo_clicked {
            self.undo();
        }
        if redo_clicked {
            self.redo();
        }
        if open {
            self.pick_and_open(&ctx);
        }
    }

    // ---------- rail ikon kiri ----------

    pub(super) fn show_rail(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        p: &Palette,
        _actions: &mut Vec<ContentAction>,
        save_clicked: &mut bool,
    ) {
        let loaded = !self.sources.is_empty() && !self.plan.pages.is_empty();
        let items: [(Icon, &str, bool, bool); 6] = [
            (
                Icon::Edit,
                "Pilih & geser objek; klik teks lama untuk menggantinya",
                loaded && !self.pages_mode && self.tool == ToolMode::Select,
                loaded,
            ),
            (
                Icon::FileText,
                "Tambah kotak teks baru",
                loaded && self.tool == ToolMode::Text,
                loaded,
            ),
            (Icon::Image, "Tambah gambar dari file", false, loaded),
            (
                Icon::Crop,
                "Tambah bentuk (kotak, elips, garis, panah)",
                loaded && matches!(self.tool, ToolMode::Shape(_)),
                loaded,
            ),
            (
                Icon::SortArrows,
                "Atur halaman: putar, duplikat, hapus, urutkan",
                loaded && self.pages_mode,
                loaded,
            ),
            (Icon::Download, "Ekspor / simpan salinan PDF", false, loaded),
        ];
        let mut clicked = None;
        for (i, (icon, tip, active, enabled)) in items.into_iter().enumerate() {
            let r = Rect::from_min_size(
                egui::pos2(rect.center().x - 15.0, rect.top() + 8.0 + i as f32 * 36.0),
                Vec2::splat(30.0),
            );
            if r.bottom() > rect.bottom() - 4.0 {
                break;
            }
            let resp =
                flat_icon_button(ui, r, ("rail", i), p, enabled, active, tip, |pt, rr, c| {
                    paint_icon(pt, icon, rr.shrink(7.0), c)
                });
            if resp.clicked() {
                clicked = Some(i);
            }
        }
        match clicked {
            Some(0) => self.set_tool(ToolMode::Select),
            Some(1) => self.set_tool(ToolMode::Text),
            Some(2) => {
                if let Some(path) = pick_image_file() {
                    self.add_image_from_path(path);
                }
            }
            Some(3) => {
                let kind = self.last_shape;
                self.set_tool(ToolMode::Shape(kind));
            }
            Some(4) => {
                let was = self.pages_mode;
                self.set_tool(ToolMode::Select);
                self.pages_mode = !was;
            }
            Some(5) => *save_clicked = true,
            _ => {}
        }
    }

    // ---------- panel kiri ----------

    pub(super) fn show_left_empty(&mut self, ui: &mut Ui, rect: Rect, p: &Palette) {
        let inner = rect.shrink2(Vec2::new(8.0, 8.0));
        sub_ui(
            ui,
            inner,
            "ed-left-empty",
            Layout::top_down(Align::Min),
            |ui| {
                let w = ui.available_width();
                section_heading(ui, p, "Tambahkan konten");
                for label in ["Teks", "Gambar", "Header/footer", "Watermark", "Tautan"] {
                    let _ = UiButton::secondary(label)
                        .min_size(Vec2::new(w, 28.0))
                        .radius(7)
                        .enabled(false)
                        .show(ui, p);
                    ui.add_space(3.0);
                }
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(rich(
                        "Bentuk: Kotak, Elips, Garis, Panah",
                        Weight::Medium,
                        size::CAPTION,
                        p.text_muted,
                    ))
                    .wrap(),
                );
                ui.add_space(6.0);
                divider(ui, p);
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(rich(
                        "Buka PDF untuk mengaktifkan alat edit dan memuat teks lama di halaman.",
                        Weight::Regular,
                        size::CAPTION,
                        p.text_muted,
                    ))
                    .wrap(),
                );
            },
        );
    }

    pub(super) fn show_left_panel(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        p: &Palette,
        actions: &mut Vec<ContentAction>,
    ) {
        let inner = rect.shrink2(Vec2::new(8.0, 8.0));
        let mut pick_image = false;
        sub_ui(ui, inner, "ed-left", Layout::top_down(Align::Min), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("ed-left-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let w = ui.available_width();
                    if self.pages_mode {
                        self.left_pages_section(ui, p, w);
                        divider(ui, p);
                        self.left_content_section(ui, p, w, &mut pick_image);
                        divider(ui, p);
                        left_other_section(ui, p, w, actions);
                    } else {
                        self.left_content_section(ui, p, w, &mut pick_image);
                        divider(ui, p);
                        self.left_pages_section(ui, p, w);
                        divider(ui, p);
                        left_other_section(ui, p, w, actions);
                    }
                });
        });
        if pick_image {
            if let Some(path) = pick_image_file() {
                self.add_image_from_path(path);
            }
        }
    }

    fn left_content_section(&mut self, ui: &mut Ui, p: &Palette, w: f32, pick_image: &mut bool) {
        section_heading(ui, p, "Tambahkan konten");
        let selected = self.tool == ToolMode::Text;
        if full_button(ui, p, "Teks", selected, true, w).clicked() {
            self.set_tool(ToolMode::Text);
        }
        ui.add_space(3.0);
        if full_button(ui, p, "Gambar", false, true, w)
            .on_hover_text("Pilih file gambar (PNG, JPG, WebP, BMP, GIF)")
            .clicked()
        {
            *pick_image = true;
        }
        ui.add_space(3.0);
        if full_button(ui, p, "Header/footer", false, true, w)
            .on_hover_text("Tambah teks footer tengah dengan token {page} dan {pages}")
            .clicked()
        {
            self.add_footer_overlay();
        }
        ui.add_space(3.0);
        if full_button(ui, p, "Watermark", false, true, w)
            .on_hover_text("Tambah teks watermark DRAF transparan di tengah halaman")
            .clicked()
        {
            self.add_watermark_overlay();
        }
        ui.add_space(3.0);
        let selected = self.tool == ToolMode::Link;
        if full_button(ui, p, "Tautan", selected, true, w)
            .on_hover_text("Buat area tautan (URI atau halaman tujuan)")
            .clicked()
        {
            self.set_tool(ToolMode::Link);
        }
        ui.add_space(6.0);
        ui.label(rich(
            "Bentuk",
            Weight::Medium,
            size::CAPTION,
            p.text_secondary,
        ));
        ui.add_space(2.0);
        let cw = ((w - 6.0) / 2.0).max(24.0);
        let rows = [
            [ShapeKind::Rect, ShapeKind::Ellipse],
            [ShapeKind::Line, ShapeKind::Arrow],
        ];
        for (ri, pair) in rows.into_iter().enumerate() {
            if ri > 0 {
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for kind in pair {
                    let sel = self.tool == ToolMode::Shape(kind);
                    if chip_button(ui, p, kind.label(), sel, cw, 27.0, true).clicked() {
                        self.last_shape = kind;
                        self.set_tool(ToolMode::Shape(kind));
                    }
                }
            });
        }
    }

    fn left_pages_section(&mut self, ui: &mut Ui, p: &Palette, w: f32) {
        section_heading(ui, p, "Atur halaman");
        let total = self.plan.pages.len();
        let cw = ((w - 6.0) / 2.0).max(24.0);
        // Panel sempit (mis. jendela 900x600): satu tombol per baris agar label tidak terpotong.
        let two_cols = cw >= 64.0;
        let ops: [(&str, &str, bool, PageOp); 6] = [
            (
                "Putar kiri",
                "Putar halaman 90 derajat berlawanan arah jarum jam (overlay ikut)",
                total > 0,
                PageOp::RotateLeft,
            ),
            (
                "Putar kanan",
                "Putar halaman 90 derajat searah jarum jam (overlay ikut)",
                total > 0,
                PageOp::RotateRight,
            ),
            (
                "Naik",
                "Pindahkan halaman ini satu posisi ke atas",
                self.current > 0,
                PageOp::Up,
            ),
            (
                "Turunkan",
                "Pindahkan halaman ini satu posisi ke bawah",
                self.current + 1 < total,
                PageOp::Down,
            ),
            (
                "Duplikat",
                "Duplikat halaman keluaran ini beserta seluruh overlay-nya",
                total > 0,
                PageOp::Duplicate,
            ),
            (
                "Hapus hal.",
                "Hapus halaman keluaran ini (minimal tersisa satu halaman)",
                total > 1,
                PageOp::Delete,
            ),
        ];
        let mut chosen: Option<PageOp> = None;
        if two_cols {
            for (ri, pair) in ops.chunks(2).enumerate() {
                if ri > 0 {
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (label, tip, enabled, op) in pair {
                        if chip_button(ui, p, label, false, cw, 27.0, *enabled)
                            .on_hover_text(*tip)
                            .clicked()
                        {
                            chosen = Some(*op);
                        }
                    }
                });
            }
        } else {
            for (i, (label, tip, enabled, op)) in ops.into_iter().enumerate() {
                if i > 0 {
                    ui.add_space(4.0);
                }
                if chip_button(ui, p, label, false, w, 27.0, enabled)
                    .on_hover_text(tip)
                    .clicked()
                {
                    chosen = Some(op);
                }
            }
        }
        match chosen {
            Some(PageOp::RotateLeft) => self.rotate_current_page(false),
            Some(PageOp::RotateRight) => self.rotate_current_page(true),
            Some(PageOp::Up) => self.move_current_page(true),
            Some(PageOp::Down) => self.move_current_page(false),
            Some(PageOp::Duplicate) => self.duplicate_current_page(),
            Some(PageOp::Delete) => self.delete_current_page(),
            None => {}
        }
        ui.add_space(6.0);
        let mut goto: Option<usize> = None;
        for (i, pp) in self.plan.pages.iter().enumerate() {
            let (row, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
            let sel = i == self.current;
            let (fill, stroke_c) = if sel {
                (p.accent_tint, p.accent)
            } else if resp.hovered() {
                (p.hover_bg, p.border_hover)
            } else {
                (p.export_btn, p.border_export)
            };
            let painter = ui.painter();
            painter.rect(
                row,
                CornerRadius::same(6),
                fill,
                Stroke::new(1.0_f32, stroke_c),
                StrokeKind::Inside,
            );
            let label = format!("Hal {}", i + 1);
            let lg =
                painter.layout_no_wrap(label, font(Weight::Medium, size::CAPTION), p.text_primary);
            let lw = lg.size().x;
            let lcolor = if sel { p.text_primary } else { p.text_value };
            painter.galley(
                egui::pos2(row.left() + 8.0, row.center().y - lg.size().y / 2.0),
                lg,
                lcolor,
            );
            let right = if pp.rotation == 0 {
                format!("{} obj", pp.overlays.len())
            } else {
                format!("{} obj - R{}", pp.overlays.len(), pp.rotation)
            };
            let avail = row.width() - 8.0 - (lw + 12.0) - 6.0 - 8.0;
            if avail > 16.0 {
                let rg = super::canvas::truncate_galley(
                    painter,
                    &right,
                    font(Weight::Regular, size::MICRO),
                    p.text_muted,
                    avail,
                );
                painter.galley(
                    egui::pos2(
                        row.right() - 8.0 - rg.size().x,
                        row.center().y - rg.size().y / 2.0,
                    ),
                    rg,
                    p.text_muted,
                );
            }
            if resp.clicked() {
                goto = Some(i);
            }
            ui.add_space(3.0);
        }
        if let Some(i) = goto {
            self.goto_page(i);
            self.pages_mode = false;
        }
    }

    // ---------- panel properti kanan ----------

    pub(super) fn show_right_empty(&mut self, ui: &mut Ui, rect: Rect, p: &Palette) {
        let inner = rect.shrink2(Vec2::new(8.0, 8.0));
        sub_ui(
            ui,
            inner,
            "ed-right-empty",
            Layout::top_down(Align::Min),
            |ui| {
                section_heading(ui, p, "Properti");
                ui.add(
                    egui::Label::new(rich(
                        "Pilih objek di kanvas untuk mengatur teks, warna, ukuran, opasitas, dan posisinya.",
                        Weight::Regular,
                        size::CAPTION,
                        p.text_muted,
                    ))
                    .wrap(),
                );
            },
        );
    }

    pub(super) fn show_properties(&mut self, ui: &mut Ui, rect: Rect, p: &Palette) {
        if self.plan.pages.is_empty() {
            return;
        }
        let page_before = self.plan.pages.get(self.current).cloned();
        let want_focus = std::mem::take(&mut self.focus_text);
        let inner = rect.shrink2(Vec2::new(8.0, 8.0));
        sub_ui(ui, inner, "ed-props", Layout::top_down(Align::Min), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("ed-props-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    section_heading(ui, p, "Properti");
                    match self.selected {
                        Some(idx) if self.overlay(idx).is_some() => {
                            self.properties_selected(ui, p, idx, want_focus)
                        }
                        _ => self.properties_page_summary(ui, p),
                    }
                });
        });
        if let Some(before) = page_before {
            self.record_prop_change(before);
        }
    }

    fn properties_page_summary(&self, ui: &mut Ui, p: &Palette) {
        let total = self.plan.pages.len();
        let Some(pp) = self.plan.pages.get(self.current) else {
            return;
        };
        ui.label(rich(
            "Tidak ada objek terpilih",
            Weight::Medium,
            size::SMALL,
            p.text_primary,
        ));
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(rich(
                "Pilih alat di panel kiri lalu klik/seret di halaman, atau klik teks lama untuk menggantinya.",
                Weight::Regular,
                size::CAPTION,
                p.text_muted,
            ))
            .wrap(),
        );
        ui.add_space(8.0);
        divider(ui, p);
        ui.add_space(4.0);
        let src_rot = self.source_for(pp).map(|s| s.geom.rotation).unwrap_or(0);
        ui.label(rich(
            "Halaman keluaran",
            Weight::SemiBold,
            size::CAPTION,
            p.text_secondary,
        ));
        let rows = [
            ("Posisi", format!("{} dari {}", self.current + 1, total)),
            ("Halaman sumber", format!("#{}", pp.source_page)),
            ("Rotasi asli", format!("{src_rot} deg")),
            ("Putar tambahan", format!("{} deg", pp.rotation)),
            ("Jumlah objek", format!("{}", pp.overlays.len())),
        ];
        for (k, v) in rows {
            ui.horizontal(|ui| {
                ui.label(rich(k, Weight::Regular, size::CAPTION, p.text_muted));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(rich(v, Weight::Medium, size::CAPTION, p.text_value));
                });
            });
        }
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(rich(
                "Klik teks lama untuk membuat kotak pengganti. Teks asli di bawahnya tidak dihapus (bukan redaksi).",
                Weight::Regular,
                size::CAPTION,
                p.text_muted,
            ))
            .wrap(),
        );
    }

    fn properties_selected(&mut self, ui: &mut Ui, p: &Palette, idx: usize, want_focus: bool) {
        let Some(mut o) = self.overlay(idx).cloned() else {
            return;
        };
        let w = ui.available_width();
        let (dw, dh) = self.current_display_size();
        let total = self.plan.pages.len() as u32;
        let (page_no, cur_page) = (self.current as u32 + 1, self.current);
        let mut break_coalesce = false;
        let mut replace_image: Option<PathBuf> = None;
        let mut delete = false;
        let mut z_move: Option<i32> = None;
        let mut adjust_h: Option<f32> = None;
        let kind_name = match &o.kind {
            OverlayKind::Text(_) => "Teks",
            OverlayKind::Replace(_) => "Teks pengganti",
            OverlayKind::Image(_) => "Gambar",
            OverlayKind::Shape(_) => "Bentuk",
            OverlayKind::Link(_) => "Tautan",
        };
        ui.horizontal(|ui| {
            ui.label(rich(
                kind_name,
                Weight::SemiBold,
                size::BODY_S,
                p.text_primary,
            ));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(rich(
                    format!("Objek #{}", idx + 1),
                    Weight::Medium,
                    size::CAPTION,
                    p.text_muted,
                ));
            });
        });
        ui.add_space(2.0);

        match &mut o.kind {
            OverlayKind::Text(t) => {
                prop_label(ui, p, "Isi teks");
                let _ = prop_edit(
                    ui,
                    p,
                    egui::Id::new(("ed-prop-text", cur_page, idx)),
                    &mut t.text,
                    w,
                    3,
                    "Tulis teks...",
                    want_focus,
                );
                ui.add_space(4.0);
                text_style_ui(
                    ui,
                    p,
                    w,
                    &mut t.font,
                    &mut t.size,
                    &mut t.color,
                    &mut t.bold,
                    &mut t.italic,
                    &mut t.align,
                    &mut t.underline,
                    &mut t.superscript,
                    &mut t.subscript,
                    &mut t.line_spacing,
                    &mut t.tracking,
                    &mut t.h_scale,
                    &mut t.list,
                    &mut break_coalesce,
                );
                if t.page_tokens {
                    ui.add_space(3.0);
                    ui.add(
                        egui::Label::new(rich(
                            "Token {page} dan {pages} dihitung ulang saat ekspor.",
                            Weight::Regular,
                            size::CAPTION,
                            p.text_muted,
                        ))
                        .wrap(),
                    );
                }
            }
            OverlayKind::Replace(r) => {
                prop_label(ui, p, "Teks pengganti");
                let _ = prop_edit(
                    ui,
                    p,
                    egui::Id::new(("ed-prop-text", cur_page, idx)),
                    &mut r.text,
                    w,
                    3,
                    "Tulis teks pengganti...",
                    want_focus,
                );
                ui.add_space(4.0);
                text_style_ui(
                    ui,
                    p,
                    w,
                    &mut r.font,
                    &mut r.size,
                    &mut r.color,
                    &mut r.bold,
                    &mut r.italic,
                    &mut r.align,
                    &mut r.underline,
                    &mut r.superscript,
                    &mut r.subscript,
                    &mut r.line_spacing,
                    &mut r.tracking,
                    &mut r.h_scale,
                    &mut r.list,
                    &mut break_coalesce,
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(rich(
                        "Latar kotak",
                        Weight::Medium,
                        size::CAPTION,
                        p.text_secondary,
                    ));
                    ui.color_edit_button_srgb(&mut r.bg);
                });
                ui.add_space(3.0);
                ui.add(
                    egui::Label::new(rich(
                        "Latar menutupi teks lama secara visual. Teks asli di bawahnya tidak dihapus dan tetap dapat diekstrak (bukan redaksi).",
                        Weight::Regular,
                        size::CAPTION,
                        p.text_muted,
                    ))
                    .wrap(),
                );
            }
            OverlayKind::Image(img) => {
                prop_label(ui, p, "Berkas gambar");
                let name = img
                    .path
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| img.path.display().to_string());
                ui.add(
                    egui::Label::new(rich(name, Weight::Regular, size::SMALL, p.text_value))
                        .truncate(),
                );
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(rich(
                        img.path.display().to_string(),
                        Weight::Regular,
                        size::MICRO,
                        p.text_muted,
                    ))
                    .truncate(),
                );
                ui.add_space(4.0);
                if full_button(ui, p, "Ganti gambar...", false, true, w).clicked() {
                    replace_image = pick_image_file();
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let half = ((w - 6.0) / 2.0).max(24.0);
                    if chip_button(ui, p, "Balik H", img.flip_h, half, 26.0, true)
                        .on_hover_text("Balik gambar kiri-kanan (flip horizontal)")
                        .clicked()
                    {
                        img.flip_h = !img.flip_h;
                        break_coalesce = true;
                    }
                    if chip_button(ui, p, "Balik V", img.flip_v, half, 26.0, true)
                        .on_hover_text("Balik gambar atas-bawah (flip vertical)")
                        .clicked()
                    {
                        img.flip_v = !img.flip_v;
                        break_coalesce = true;
                    }
                });
            }
            OverlayKind::Shape(s) => {
                prop_label(ui, p, "Jenis bentuk");
                let cw = ((w - 6.0) / 2.0).max(24.0);
                let rows = [
                    [ShapeKind::Rect, ShapeKind::Ellipse],
                    [ShapeKind::Line, ShapeKind::Arrow],
                ];
                let mut pick_kind: Option<ShapeKind> = None;
                for (ri, pair) in rows.into_iter().enumerate() {
                    if ri > 0 {
                        ui.add_space(4.0);
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for k in pair {
                            if chip_button(ui, p, k.label(), s.kind == k, cw, 27.0, true).clicked()
                                && s.kind != k
                            {
                                pick_kind = Some(k);
                            }
                        }
                    });
                }
                if let Some(k) = pick_kind {
                    let was_line = matches!(s.kind, ShapeKind::Line | ShapeKind::Arrow);
                    let is_line = matches!(k, ShapeKind::Line | ShapeKind::Arrow);
                    s.kind = k;
                    if is_line && !was_line {
                        s.fill = None;
                        if s.stroke.is_none() {
                            s.stroke = Some([27, 31, 36]);
                        }
                        if s.stroke_width <= 0.0 {
                            s.stroke_width = 2.0;
                        }
                        adjust_h = Some(o.geom.h.min(12.0).max(4.0));
                    } else if !is_line && was_line {
                        if s.fill.is_none() {
                            s.fill = Some([191, 219, 254]);
                        }
                        if s.stroke.is_none() {
                            s.stroke = Some([37, 99, 235]);
                        }
                        if s.stroke_width <= 0.0 {
                            s.stroke_width = 1.5;
                        }
                        if o.geom.h < 24.0 {
                            adjust_h = Some(48.0);
                        }
                    }
                    break_coalesce = true;
                }
                ui.add_space(6.0);
                let can_fill = matches!(s.kind, ShapeKind::Rect | ShapeKind::Ellipse);
                if can_fill {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if chip_button(ui, p, "Isi", s.fill.is_some(), 58.0, 25.0, true).clicked() {
                            s.fill = if s.fill.is_some() {
                                None
                            } else {
                                Some([191, 219, 254])
                            };
                            break_coalesce = true;
                        }
                        if let Some(c) = &mut s.fill {
                            ui.color_edit_button_srgb(c);
                        } else {
                            ui.add_enabled(
                                false,
                                egui::Label::new(rich(
                                    "nonaktif",
                                    Weight::Regular,
                                    size::CAPTION,
                                    p.text_muted,
                                )),
                            );
                        }
                    });
                    ui.add_space(4.0);
                }
                let stroke_was = s.stroke.is_some();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let label = if can_fill { "Garis tepi" } else { "Garis" };
                    if chip_button(ui, p, label, stroke_was, 68.0, 25.0, true).clicked() {
                        s.stroke = if stroke_was {
                            None
                        } else {
                            Some(if can_fill {
                                [37, 99, 235]
                            } else {
                                [27, 31, 36]
                            })
                        };
                        if s.stroke.is_some() && s.stroke_width <= 0.0 {
                            s.stroke_width = if can_fill { 1.5 } else { 2.0 };
                        }
                        break_coalesce = true;
                    }
                    if let Some(c) = &mut s.stroke {
                        ui.color_edit_button_srgb(c);
                    }
                });
                ui.add_space(4.0);
                let stroke_on = s.stroke.is_some();
                let mut sw = s.stroke_width;
                ui.horizontal(|ui| {
                    ui.label(rich(
                        "Tebal garis",
                        Weight::Medium,
                        size::CAPTION,
                        p.text_secondary,
                    ));
                    let r = ui.add_enabled(
                        stroke_on,
                        egui::DragValue::new(&mut sw)
                            .range(0.2..=200.0)
                            .speed(0.25)
                            .fixed_decimals(1)
                            .suffix(" pt"),
                    );
                    if r.changed() {
                        sw = sw.clamp(0.2, 200.0);
                        break_coalesce = true;
                    }
                });
                if stroke_on {
                    s.stroke_width = sw;
                }
                if !can_fill && !stroke_on {
                    ui.add(
                        egui::Label::new(rich(
                            "Garis/panah tanpa goresan tidak menggambar apa pun.",
                            Weight::Regular,
                            size::CAPTION,
                            p.text_muted,
                        ))
                        .wrap(),
                    );
                }
            }
            OverlayKind::Link(l) => {
                prop_label(ui, p, "Tujuan tautan");
                let cw = ((w - 6.0) / 2.0).max(24.0);
                let is_uri = matches!(l.target, LinkTarget::Uri(_));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if chip_button(ui, p, "URI / web", is_uri, cw, 27.0, true).clicked() && !is_uri
                    {
                        l.target = LinkTarget::Uri("https://contoh.com".into());
                        break_coalesce = true;
                    }
                    if chip_button(ui, p, "Halaman", !is_uri, cw, 27.0, true).clicked() && is_uri {
                        l.target = LinkTarget::Page((page_no).clamp(1, total.max(1)));
                        break_coalesce = true;
                    }
                });
                ui.add_space(4.0);
                match &mut l.target {
                    LinkTarget::Uri(u) => {
                        prop_label(ui, p, "Alamat URI");
                        let _ = prop_edit(
                            ui,
                            p,
                            egui::Id::new(("ed-prop-link", cur_page, idx)),
                            u,
                            w,
                            1,
                            "https://contoh.com",
                            false,
                        );
                    }
                    LinkTarget::Page(n) => {
                        ui.horizontal(|ui| {
                            ui.label(rich(
                                "Halaman tujuan",
                                Weight::Medium,
                                size::CAPTION,
                                p.text_secondary,
                            ));
                            let mut v = *n as i32;
                            let r = ui.add(
                                egui::DragValue::new(&mut v)
                                    .range(1..=total.max(1) as i32)
                                    .speed(0.2),
                            );
                            if r.changed() {
                                *n = v.clamp(1, total.max(1) as i32) as u32;
                                break_coalesce = true;
                            }
                        });
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(rich(
                                format!(
                                    "Target 1-{total} pada PDF keluaran (setelah duplikat, hapus, atau urut ulang)."
                                ),
                                Weight::Regular,
                                size::CAPTION,
                                p.text_muted,
                            ))
                            .wrap(),
                        );
                    }
                }
                ui.add_space(4.0);
                let half = ((w - 6.0) / 2.0).max(24.0);
                if chip_button(ui, p, "Bingkai terlihat", l.border, half, 26.0, true)
                    .on_hover_text("Tampilkan garis tepi pada anotasi tautan")
                    .clicked()
                {
                    l.border = !l.border;
                    break_coalesce = true;
                }
                ui.add_space(3.0);
                ui.add(
                    egui::Label::new(rich(
                        "Tautan ditambahkan sebagai anotasi link PDF pada area kotak ini.",
                        Weight::Regular,
                        size::CAPTION,
                        p.text_muted,
                    ))
                    .wrap(),
                );
            }
        }

        if let Some(h) = adjust_h {
            o.geom.h = h;
        }
        ui.add_space(6.0);
        opacity_ui(ui, p, &mut o.opacity);
        ui.add_space(6.0);
        divider(ui, p);
        ui.add_space(4.0);
        prop_label(ui, p, "Posisi & ukuran");
        let text_like = matches!(o.kind, OverlayKind::Text(_));
        geometry_ui(ui, p, &mut o.geom, dw, dh, text_like);
        ui.add_space(8.0);
        prop_label(ui, p, "Urutan tumpukan (z-order)");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let half = ((w - 6.0) / 2.0).max(24.0);
            let n = self
                .plan
                .pages
                .get(self.current)
                .map(|pp| pp.overlays.len())
                .unwrap_or(0);
            if chip_button(ui, p, "Ke bawah", false, half, 26.0, idx > 0)
                .on_hover_text("Kirim ke belakang (turun satu lapis)")
                .clicked()
            {
                z_move = Some(-1);
            }
            if chip_button(ui, p, "Ke atas", false, half, 26.0, idx + 1 < n)
                .on_hover_text("Bawa ke depan (naik satu lapis)")
                .clicked()
            {
                z_move = Some(1);
            }
        });
        ui.add_space(6.0);
        if full_button(ui, p, "Hapus objek", false, true, w)
            .on_hover_text("Hapus objek terpilih (Delete)")
            .clicked()
        {
            delete = true;
        }

        if delete {
            if let Some(pp) = self.plan.pages.get_mut(self.current) {
                if idx < pp.overlays.len() {
                    pp.overlays.remove(idx);
                }
            }
            self.selected = None;
            self.focus_text = false;
            self.drag = None;
            self.hover_hint = None;
            // paksa record_prop_change (di pemanggil) membuat snapshot undo baru
            self.prop_undo_at = None;
            return;
        }

        let mut o = o;
        if let Some(path) = replace_image {
            o.kind = OverlayKind::Image(ImageContent::new(path));
        }
        if let Some(slot) = self
            .plan
            .pages
            .get_mut(self.current)
            .and_then(|pp| pp.overlays.get_mut(idx))
        {
            *slot = o;
        }
        if let Some(dir) = z_move {
            if let Some(pp) = self.plan.pages.get_mut(self.current) {
                let n = pp.overlays.len() as i32;
                if n > 1 {
                    let ni = (idx as i32 + dir).clamp(0, n - 1) as usize;
                    if ni != idx {
                        pp.overlays.swap(idx, ni);
                        self.selected = Some(ni);
                        self.prop_undo_at = None;
                    }
                }
            }
        }
        if break_coalesce {
            self.prop_undo_at = None;
        }
        self.autosize_selected();
    }
}

// ---------- helper panel ----------

fn measure(ui: &Ui, text: &str, weight: Weight, size_px: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_string(), font(weight, size_px), Color32::WHITE)
        .size()
        .x
}

/// Ui anak dengan id & clip sendiri (untuk menggambar panel pada rect eksplisit).
fn sub_ui(
    ui: &mut Ui,
    rect: Rect,
    id: impl std::hash::Hash,
    layout: Layout,
    add: impl FnOnce(&mut Ui),
) {
    ui.scope_builder(
        UiBuilder::new()
            .id_salt(("ed-sub", id))
            .max_rect(rect)
            .layout(layout),
        |ui| {
            ui.set_clip_rect(rect);
            add(ui);
        },
    );
}

/// Tombol ikon datar berposisi manual (toolbar/rail). Mengembalikan Response klik.
#[allow(clippy::too_many_arguments)]
fn flat_icon_button(
    ui: &mut Ui,
    rect: Rect,
    key: impl std::hash::Hash,
    p: &Palette,
    enabled: bool,
    selected: bool,
    tip: &str,
    paint: impl FnOnce(&Painter, Rect, Color32),
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, ui.id().with(("ed-flat", key)), sense);
    let resp = if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    };
    let resp = if tip.is_empty() {
        resp
    } else if enabled {
        resp.on_hover_text(tip)
    } else {
        resp.on_disabled_hover_text(tip)
    };
    let painter = ui.painter();
    if enabled {
        let (fill, stroke_c) = if selected {
            (Some(p.accent_tint), Some(p.accent))
        } else if resp.is_pointer_button_down_on() {
            (Some(p.pressed_bg), None)
        } else if resp.hovered() {
            (Some(p.hover_bg), None)
        } else {
            (None, None)
        };
        if let Some(f) = fill {
            if let Some(sc) = stroke_c {
                painter.rect(
                    rect,
                    CornerRadius::same(6),
                    f,
                    Stroke::new(1.0_f32, sc),
                    StrokeKind::Inside,
                );
            } else {
                painter.rect_filled(rect, CornerRadius::same(6), f);
            }
        }
    }
    let color = if !enabled {
        p.disabled_fg
    } else if selected {
        p.accent
    } else if resp.hovered() {
        p.text_primary
    } else {
        p.text_secondary
    };
    paint(painter, rect, color);
    resp
}

fn paint_undo_icon(painter: &Painter, rect: Rect, color: Color32, redo: bool) {
    let c = rect.center();
    let s = if redo { -1.0 } else { 1.0 };
    let stroke = Stroke::new(1.6_f32, color);
    let r = 4.4;
    let cy_arc = c.y + 1.0;
    let mut pts = Vec::with_capacity(16);
    for i in 0..=12 {
        let a = (i as f32 * 180.0 / 12.0).to_radians();
        pts.push(egui::pos2(c.x + s * a.cos() * r, cy_arc + a.sin() * r));
    }
    let tip = egui::pos2(c.x - s * r, cy_arc - 4.8);
    pts.push(tip);
    painter.line(pts, stroke);
    painter.line_segment([tip, egui::pos2(tip.x + s * 3.2, tip.y + 3.2)], stroke);
    painter.line_segment([tip, egui::pos2(tip.x - s * 3.2, tip.y + 3.2)], stroke);
}

fn paint_chevron_icon(painter: &Painter, rect: Rect, color: Color32, left: bool) {
    let c = rect.center();
    let s = if left { -1.0 } else { 1.0 };
    let stroke = Stroke::new(1.8_f32, color);
    painter.line(
        vec![
            egui::pos2(c.x - 2.0 * s, c.y - 4.5),
            egui::pos2(c.x + 2.0 * s, c.y),
            egui::pos2(c.x - 2.0 * s, c.y + 4.5),
        ],
        stroke,
    );
}

fn paint_sign(painter: &Painter, rect: Rect, color: Color32, plus: bool) {
    let c = rect.center();
    let stroke = Stroke::new(1.7_f32, color);
    painter.line_segment(
        [egui::pos2(c.x - 4.5, c.y), egui::pos2(c.x + 4.5, c.y)],
        stroke,
    );
    if plus {
        painter.line_segment(
            [egui::pos2(c.x, c.y - 4.5), egui::pos2(c.x, c.y + 4.5)],
            stroke,
        );
    }
}

fn pick_image_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            "Gambar (PNG, JPG, WebP, BMP, GIF)",
            &["png", "jpg", "jpeg", "webp", "bmp", "gif"],
        )
        .pick_file()
}

fn section_heading(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(2.0);
    ui.label(rich(text, Weight::SemiBold, size::SMALL, p.text_secondary));
    ui.add_space(3.0);
}

fn divider(ui: &mut Ui, p: &Palette) {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, p.border);
    ui.add_space(4.0);
}

fn prop_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(rich(text, Weight::Medium, size::CAPTION, p.text_secondary));
    ui.add_space(2.0);
}

fn full_button(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    selected: bool,
    enabled: bool,
    w: f32,
) -> Response {
    UiButton::secondary(label)
        .min_size(Vec2::new(w, 28.0))
        .radius(7)
        .selected(selected)
        .enabled(enabled)
        .show(ui, p)
}

/// Chip/segmen kecil bergaya sama dengan tombol sekunder (untuk grid alat sempit).
fn chip_button(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    selected: bool,
    width: f32,
    height: f32,
    enabled: bool,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let resp = if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    };
    let (fill, stroke_c, text_c) = if !enabled {
        (p.disabled_bg, p.disabled_border, p.disabled_fg)
    } else if selected {
        (p.accent_tint, p.accent, p.text_primary)
    } else if resp.is_pointer_button_down_on() {
        (p.pressed_bg, p.border_hover, p.text_value)
    } else if resp.hovered() {
        (p.hover_bg, p.border_hover, p.text_value)
    } else {
        (p.export_btn, p.border_export, p.text_value)
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(6),
        fill,
        Stroke::new(1.0_f32, stroke_c),
        StrokeKind::Inside,
    );
    if width >= 10.0 {
        let g = super::canvas::truncate_galley(
            painter,
            label,
            font(Weight::Medium, size::CAPTION),
            text_c,
            (width - 6.0).max(8.0),
        );
        painter.galley(rect.center() - g.size() / 2.0, g, text_c);
    }
    resp
}

fn left_other_section(ui: &mut Ui, p: &Palette, w: f32, actions: &mut Vec<ContentAction>) {
    section_heading(ui, p, "Opsi lain");
    let items = [
        (
            "Gabung file",
            Tool::MergePdf,
            "Gabungkan beberapa PDF di alat Gabung PDF",
        ),
        (
            "Redaksi PDF",
            Tool::RedactPdf,
            "Buka alat Redaksi PDF untuk menghapus konten secara permanen",
        ),
        (
            "Formulir",
            Tool::CreateForms,
            "Buat kolom isian PDF di alat Siapkan formulir",
        ),
    ];
    for (label, tool, tip) in items {
        if UiButton::secondary(label)
            .min_size(Vec2::new(w, 28.0))
            .radius(7)
            .show(ui, p)
            .on_hover_text(tip)
            .clicked()
        {
            actions.push(ContentAction::NavigateTool(tool));
        }
        ui.add_space(3.0);
    }
    ui.add_space(2.0);
    ui.add(
        egui::Label::new(rich(
            "Kotak pengganti hanya menutupi teks lama; teks asli tetap dapat diekstrak. Untuk menghapus permanen, gunakan Redaksi PDF.",
            Weight::Regular,
            size::CAPTION,
            p.text_muted,
        ))
        .wrap(),
    );
}

/// Area teks properti dengan bingkai sendiri (multiline bila `rows > 1`).
#[allow(clippy::too_many_arguments)]
fn prop_edit(
    ui: &mut Ui,
    p: &Palette,
    id: egui::Id,
    text: &mut String,
    w: f32,
    rows: usize,
    hint: &str,
    want_focus: bool,
) -> Response {
    let frame = egui::Frame::new()
        .fill(p.export_btn)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(7, 5));
    let mut prep = frame.begin(ui);
    let inner_w = (w - 14.0).max(20.0);
    prep.content_ui.set_width(inner_w);
    let resp = {
        let ui2 = &mut prep.content_ui;
        let mut te = if rows > 1 {
            egui::TextEdit::multiline(text)
                .desired_rows(rows)
                .desired_width(inner_w)
        } else {
            egui::TextEdit::singleline(text).desired_width(inner_w)
        };
        te = te
            .id(id)
            .frame(false)
            .margin(egui::Margin::ZERO)
            .font(font(Weight::Regular, size::SMALL))
            .text_color(p.text_primary)
            .hint_text(rich(hint, Weight::Regular, size::SMALL, p.text_muted));
        ui2.add(te)
    };
    let outer = prep.allocate_space(ui);
    let (stroke_c, sw) = if resp.has_focus() {
        (p.accent, 1.5)
    } else {
        (p.border_field, 1.0_f32)
    };
    ui.painter().rect_stroke(
        outer.rect,
        CornerRadius::same(6),
        Stroke::new(sw, stroke_c),
        StrokeKind::Inside,
    );
    if want_focus {
        resp.request_focus();
    }
    resp
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
fn text_style_ui(
    ui: &mut Ui,
    p: &Palette,
    w: f32,
    font_kind: &mut PdfFont,
    size_pt: &mut f32,
    color: &mut [u8; 3],
    bold: &mut bool,
    italic: &mut bool,
    align: &mut TextAlign,
    underline: &mut bool,
    superscript: &mut bool,
    subscript: &mut bool,
    line_spacing: &mut f32,
    tracking: &mut f32,
    h_scale: &mut f32,
    list: &mut ListStyle,
    break_coalesce: &mut bool,
) {
    let cw = ((w - 8.0) / 3.0).max(24.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (f, label) in [
            (PdfFont::Sans, "Sans"),
            (PdfFont::Serif, "Serif"),
            (PdfFont::Mono, "Mono"),
        ] {
            if chip_button(ui, p, label, *font_kind == f, cw, 26.0, true).clicked()
                && *font_kind != f
            {
                *font_kind = f;
                *break_coalesce = true;
            }
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(rich(
            "Ukuran",
            Weight::Medium,
            size::CAPTION,
            p.text_secondary,
        ));
        let mut v = *size_pt;
        let r = ui.add(
            egui::DragValue::new(&mut v)
                .speed(0.5)
                .range(4.0..=400.0)
                .fixed_decimals(1)
                .suffix(" pt"),
        );
        if r.changed() {
            *size_pt = v.clamp(4.0, 400.0);
            *break_coalesce = true;
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let third = ((w - 8.0) / 3.0).max(24.0);
        if chip_button(ui, p, "Tebal", *bold, third, 26.0, true)
            .on_hover_text("Font tebal (bold)")
            .clicked()
        {
            *bold = !*bold;
            *break_coalesce = true;
        }
        if chip_button(ui, p, "Miring", *italic, third, 26.0, true)
            .on_hover_text("Font miring (italic)")
            .clicked()
        {
            *italic = !*italic;
            *break_coalesce = true;
        }
        if chip_button(ui, p, "Garis bwh", *underline, third, 26.0, true)
            .on_hover_text("Garis bawah (underline)")
            .clicked()
        {
            *underline = !*underline;
            *break_coalesce = true;
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let fifth = ((w - 10.0) / 5.0).max(24.0);
            if chip_button(ui, p, "Superscript", *superscript, fifth, 26.0, true)
                .on_hover_text("Teksangkat (angkat setengah ukuran font)")
                .clicked()
            {
                *superscript = !*superscript;
                *break_coalesce = true;
            }
            if chip_button(ui, p, "Subscript", *subscript, fifth, 26.0, true)
                .on_hover_text("Teffeks bawah (turun setengah ukuran font)")
                .clicked()
            {
                *subscript = !*subscript;
                *break_coalesce = true;
            }
        });
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let quarter = ((w - 12.0) / 4.0).max(24.0);
        for (a, label) in [
            (TextAlign::Left, "Kiri"),
            (TextAlign::Center, "Tengah"),
            (TextAlign::Right, "Kanan"),
            (TextAlign::Justify, "Rata"),
        ] {
            if chip_button(ui, p, label, *align == a, quarter, 26.0, true).clicked() && *align != a
            {
                *align = a;
                *break_coalesce = true;
            }
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(rich(
            "Jarak baris",
            Weight::Medium,
            size::CAPTION,
            p.text_secondary,
        ));
        let mut v = *line_spacing;
        let r = ui.add(
            egui::DragValue::new(&mut v)
                .speed(0.02)
                .range(0.5..=4.0)
                .fixed_decimals(2)
                .suffix("x"),
        );
        if r.changed() {
            *line_spacing = v.clamp(0.5, 4.0);
            *break_coalesce = true;
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(rich(
            "Tracking",
            Weight::Medium,
            size::CAPTION,
            p.text_secondary,
        ));
        let mut v = *tracking;
        let r = ui.add(
            egui::DragValue::new(&mut v)
                .speed(0.1)
                .range(-20.0..=200.0)
                .fixed_decimals(1)
                .suffix(" pt"),
        );
        if r.changed() {
            *tracking = v.clamp(-20.0, 200.0);
            *break_coalesce = true;
        }
        ui.add_space(2.0);
        ui.label(rich(
            "Skala H",
            Weight::Medium,
            size::CAPTION,
            p.text_secondary,
        ));
        let mut hs = *h_scale;
        let rh = ui.add(
            egui::DragValue::new(&mut hs)
                .speed(1.0)
                .range(10.0..=1000.0)
                .fixed_decimals(0)
                .suffix("%"),
        );
        if rh.changed() {
            *h_scale = hs.clamp(10.0, 1000.0);
            *break_coalesce = true;
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (l, label) in [
            (ListStyle::None, "Tanpa daftar"),
            (ListStyle::Bullet, "Poin"),
            (ListStyle::Number, "Nomor"),
        ] {
            let bw = ((w - 8.0) / 3.0).max(24.0);
            if chip_button(ui, p, label, *list == l, bw, 26.0, true)
                .on_hover_text("Daftar otomatis per paragraf")
                .clicked()
                && *list != l
            {
                *list = l;
                *break_coalesce = true;
            }
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(rich(
            "Warna teks",
            Weight::Medium,
            size::CAPTION,
            p.text_secondary,
        ));
        ui.color_edit_button_srgb(color);
    });
}

fn opacity_ui(ui: &mut Ui, p: &Palette, opacity: &mut f32) {
    ui.label(rich(
        format!("Opasitas {:.0}%", *opacity * 100.0),
        Weight::Medium,
        size::CAPTION,
        p.text_secondary,
    ));
    ui.add(egui::Slider::new(opacity, 0.02..=1.0).show_value(false));
}

fn geometry_ui(ui: &mut Ui, p: &Palette, g: &mut Geom, dw: f32, dh: f32, text_like: bool) {
    let lbl = |t: &str| rich(t, Weight::Medium, size::CAPTION, p.text_secondary);
    let a = g.aabb();
    let mut x = a[0];
    let mut y = a[1];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(lbl("X"));
        if ui
            .add(egui::DragValue::new(&mut x).speed(0.5).fixed_decimals(1))
            .on_hover_text("Posisi kiri kotak pada halaman (point)")
            .changed()
        {
            g.cx = (g.cx + (x - a[0])).clamp(0.0, dw.max(1.0));
        }
        ui.add_space(4.0);
        ui.label(lbl("Y"));
        if ui
            .add(egui::DragValue::new(&mut y).speed(0.5).fixed_decimals(1))
            .on_hover_text("Posisi atas kotak pada halaman (point)")
            .changed()
        {
            g.cy = (g.cy + (y - a[1])).clamp(0.0, dh.max(1.0));
        }
    });
    ui.add_space(4.0);
    let mut wv = g.w;
    let mut hv = g.h;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(lbl("Lbr"));
        let wr = ui
            .add(
                egui::DragValue::new(&mut wv)
                    .speed(0.5)
                    .range(4.0..=4000.0)
                    .fixed_decimals(1),
            )
            .on_hover_text("Lebar kotak (point)");
        if wr.changed() {
            g.w = wv.clamp(4.0, 4000.0);
        }
        ui.add_space(4.0);
        ui.label(lbl("Tgi"));
        let hr = ui
            .add_enabled(
                !text_like,
                egui::DragValue::new(&mut hv)
                    .speed(0.5)
                    .range(4.0..=4000.0)
                    .fixed_decimals(1),
            )
            .on_hover_text(if text_like {
                "Tinggi kotak teks mengikuti isi secara otomatis"
            } else {
                "Tinggi kotak (point)"
            });
        if !text_like && hr.changed() {
            g.h = hv.clamp(4.0, 4000.0);
        }
    });
    ui.add_space(4.0);
    let mut rv = g.rot;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(lbl("Rotasi"));
        let rr = ui
            .add(
                egui::DragValue::new(&mut rv)
                    .speed(1.0)
                    .range(-360.0..=360.0)
                    .fixed_decimals(1)
                    .suffix(" deg"),
            )
            .on_hover_text("Rotasi objek terhadap pusatnya (derajat, searah jarum jam)");
        if rr.changed() {
            g.rot = edit::norm_angle(rv);
        }
    });
}
