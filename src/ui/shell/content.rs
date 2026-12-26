// Area konten utama: latar canvas, margin kiri 38 / kanan 35, lebar maksimum 1136 (Figma),
// header halaman standar + isi. Pada fase ini isi halaman masih PLACEHOLDER (dikerjakan di fase berikutnya).
use super::page::Page;
use super::{CONTENT_LEFT, CONTENT_MAX, CONTENT_RIGHT};
use crate::ui::components::card::{card_style, Card};
use crate::ui::components::page_header::page_header;
use crate::ui::fonts::{font, rich, size, Weight};
use crate::ui::icons::{paint_icon, Icon};
use crate::ui::theme::Palette;
use eframe::egui::{
    self, Align2, Context, CornerRadius, CursorIcon, Frame, Margin, Rect, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

#[derive(Clone, Debug)]
pub struct ContentOut {
    pub rect: Rect,
    /// Rect isi (header + placeholder) setelah dibatasi lebar maksimum.
    pub body: Rect,
    /// Geometri halaman Semua Alat pada frame terakhir (tes interaksi/tata letak).
    pub all_tools: Option<AllToolsLayout>,
}

impl Default for ContentOut {
    fn default() -> Self {
        Self {
            rect: Rect::ZERO,
            body: Rect::ZERO,
            all_tools: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentAction {
    ChooseDefaultFolder,
    ResetDefaultFolder,
    ThemeSystem,
    ThemeLight,
    ThemeDark,
    RemoveFavorite(String),
    ChooseExportOverride,
    UseDefaultExport,
    UseSourceFolder,
    ToggleFavorite(String),
    NavigateTool(crate::tools::Tool),
    Navigate(Page),
    OpenPdf,
}

/// extra menggambar tambahan di bawah placeholder (panel uji F4 sementara).
pub fn show(
    ctx: &Context,
    p: &Palette,
    page: Page,
    mode: crate::ui::theme::ThemeMode,
    store: &crate::store::StoreManager,
    workflow: impl FnOnce(&mut egui::Ui, &mut Vec<ContentAction>),
    extra: impl FnOnce(&mut egui::Ui),
) -> (ContentOut, Vec<ContentAction>) {
    let mut out = ContentOut::default();
    let mut actions = Vec::new();
    egui::CentralPanel::default()
        .frame(Frame::new().fill(p.canvas).inner_margin(Margin {
            left: CONTENT_LEFT,
            right: CONTENT_RIGHT,
            top: 0,
            bottom: 0,
        }))
        .show(ctx, |ui| {
            out.rect = ui.max_rect();
            // Ruang kerja Edit PDF memakai tinggi penuh konten (tanpa header halaman).
            if matches!(page, Page::Editor | Page::Tool(crate::tools::Tool::EditPdf)) {
                let avail = ui.available_rect_before_wrap();
                let w = avail.width().min(CONTENT_MAX);
                let rect = egui::Rect::from_min_size(avail.min, egui::vec2(w, avail.height()));
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .id_salt("editor-workspace")
                        .max_rect(rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                    |ui| {
                        ui.set_clip_rect(rect);
                        workflow(ui, &mut actions);
                    },
                );
                out.body = rect;
                return;
            }
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // batasi (bukan paksa) lebar: set_max_width saja akan MELEBARKAN ui melewati area yang tersedia.
                    ui.set_max_width(ui.available_width().min(CONTENT_MAX));
                    let meta = page.meta();
                    let top = ui.cursor().min;
                    page_header(ui, p, &meta.eyebrow, &meta.title, &meta.subtitle);
                    // Halaman 02 (Semua Alat) memakai jarak header→baris filter 17 px
                    // (total ≈26 px setelah spacing bawaan) agar baris filter tepat di y=216.
                    ui.add_space(if page == Page::AllTools { 17.0 } else { 20.0 });
                    let is_workflow = matches!(page, Page::Tool(_) | Page::Editor);
                    if is_workflow {
                        workflow(ui, &mut actions);
                    } else if page == Page::Favorites {
                        actions.extend(favorites_body(ui, p, store));
                    } else if page == Page::Dashboard {
                        dashboard_body(ui, p, store, &mut actions);
                    } else if page == Page::Convert {
                        conversions_body(ui, p, store, &mut actions);
                        workflow(ui, &mut actions);
                    } else if page == Page::AllTools {
                        let (a, layout) = tools_body(ui, p, store);
                        actions.extend(a);
                        out.all_tools = layout;
                    } else if page == Page::Recent {
                        recent_body(ui, p, store);
                    } else if page == Page::Settings {
                        actions.extend(settings_body(ui, p, mode, store));
                    } else {
                        about_body(ui, p);
                    }
                    ui.add_space(16.0);
                    // Panel uji F4 hanya di halaman placeholder; halaman F5 (Pengaturan, File terbaru,
                    // Favorit, Semua alat) tidak menampilkan kontrol uji sementara.
                    if !is_workflow
                        && !matches!(
                            page,
                            Page::Favorites
                                | Page::AllTools
                                | Page::Recent
                                | Page::Settings
                                | Page::Convert
                        )
                    {
                        extra(ui);
                    }
                    ui.add_space(32.0);
                    out.body = Rect::from_min_max(top, ui.min_rect().max);
                });
        });
    (out, actions)
}

fn dashboard_body(
    ui: &mut egui::Ui,
    p: &Palette,
    store: &crate::store::StoreManager,
    actions: &mut Vec<ContentAction>,
) {
    use crate::tools::Tool::*;
    use crate::ui::components::button::UiButton;
    Card::new()
        .padding(20)
        .min_size(egui::vec2(ui.available_width(), 0.0))
        .show(ui, p, |ui, t| {
            ui.label(rich(
                "Mulai dengan sebuah PDF",
                Weight::SemiBold,
                size::TITLE_S,
                t.title,
            ));
            ui.label(rich(
                "Pilih file dari komputer untuk mulai mengolah dokumen.",
                Weight::Regular,
                size::BODY_S,
                t.desc,
            ));
            ui.add_space(8.0);
            if UiButton::primary("Pilih PDF").show(ui, p).clicked() {
                actions.push(ContentAction::OpenPdf);
            }
        });
    ui.add_space(16.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(rich(
            "Alat yang sering dipakai",
            Weight::SemiBold,
            size::TITLE_S,
            p.text_primary,
        ));
        if UiButton::link("Lihat semua alat").show(ui, p).clicked() {
            actions.push(ContentAction::Navigate(Page::AllTools));
        }
    });
    let tools = [
        (MergePdf, "Gabung PDF"),
        (SplitPdf, "Pisah PDF"),
        (CompressPdf, "Kompres PDF"),
        (PdfToWord, "PDF ke Word"),
        (RotatePdf, "Putar halaman"),
        (AddPageNumbers, "Nomor halaman"),
        (AddWatermark, "Tanda air"),
        (SignPdf, "Tanda tangan"),
    ];
    let columns = if ui.available_width() >= 720.0 { 4 } else { 2 };
    for row in tools.chunks(columns) {
        ui.columns(columns, |cells| {
            for (ui, &(tool, label)) in cells.iter_mut().zip(row) {
                if UiButton::secondary(label)
                    .min_size(egui::vec2(ui.available_width(), 52.0))
                    .show(ui, p)
                    .clicked()
                {
                    actions.push(ContentAction::NavigateTool(tool));
                }
            }
        });
    }
    ui.add_space(16.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(rich(
            "File terbaru",
            Weight::SemiBold,
            size::TITLE_S,
            p.text_primary,
        ));
        if UiButton::link("Lihat riwayat").show(ui, p).clicked() {
            actions.push(ContentAction::Navigate(Page::Recent));
        }
    });
    recent_body_limited(ui, p, store, 3);
}

fn conversions_body(
    ui: &mut egui::Ui,
    p: &Palette,
    store: &crate::store::StoreManager,
    actions: &mut Vec<ContentAction>,
) {
    use crate::tools::Tool::*;
    use crate::ui::components::button::UiButton;
    let mut group = |ui: &mut egui::Ui, title, desc, tools: &[crate::tools::Tool]| {
        Card::new()
            .padding(20)
            .min_size(egui::vec2(ui.available_width(), 0.0))
            .show(ui, p, |ui, t| {
                ui.label(rich(title, Weight::SemiBold, size::TITLE_S, t.title));
                ui.label(rich(desc, Weight::Regular, size::BODY_S, t.desc));
                ui.add_space(12.0);
                for tool in tools {
                    ui.horizontal_wrapped(|ui| {
                        if UiButton::secondary(tool.title())
                            .min_size(egui::vec2(165.0, 40.0))
                            .show(ui, p)
                            .clicked()
                        {
                            actions.push(ContentAction::NavigateTool(*tool));
                        }
                        let id = tool.stable_id();
                        let label = if store.favorites.is_favorite(id) {
                            "Hapus favorit"
                        } else {
                            "Favorit"
                        };
                        if UiButton::link(label).show(ui, p).clicked() {
                            actions.push(ContentAction::ToggleFavorite(id.to_owned()));
                        }
                    });
                }
            });
    };
    let mut groups = |ui: &mut egui::Ui, index| match index {
        0 => group(
            ui,
            "PDF ke format lain",
            "Ekspor isi PDF ke format lain.",
            &[PdfToWord, PdfToExcel, PdfToJpg, PdfToPpt, PdfToPdfA],
        ),
        _ => group(
            ui,
            "Buat PDF dari file",
            "Ubah dokumen menjadi PDF.",
            &[
                WordToPdf, ExcelToPdf, PptToPdf, JpgToPdf, HtmlToPdf, ScanToPdf,
            ],
        ),
    };
    if ui.available_width() >= 620.0 {
        ui.columns(2, |columns| {
            groups(&mut columns[0], 0);
            groups(&mut columns[1], 1);
        });
    } else {
        groups(ui, 0);
        ui.add_space(12.0);
        groups(ui, 1);
    }
    ui.add_space(12.0);
}

// ---------------------------------------------------------------------------
// Halaman 02 — Semua Alat
// ---------------------------------------------------------------------------

/// Tab kategori pada baris filter halaman Semua Alat (desain 02).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolTab {
    Semua,
    Organisasi,
    Optimasi,
    Konversi,
    EditKeamanan,
}

pub const TOOL_TABS: [ToolTab; 5] = [
    ToolTab::Semua,
    ToolTab::Organisasi,
    ToolTab::Optimasi,
    ToolTab::Konversi,
    ToolTab::EditKeamanan,
];

impl ToolTab {
    pub fn label(self) -> &'static str {
        match self {
            ToolTab::Semua => "Semua",
            ToolTab::Organisasi => "Organisasi",
            ToolTab::Optimasi => "Optimasi",
            ToolTab::Konversi => "Konversi",
            ToolTab::EditKeamanan => "Edit & keamanan",
        }
    }

    /// `Semua` menampilkan 12 alat unggulan persis seperti desain; 20 alat lain
    /// tetap dapat dijangkau lewat tab kategorinya masing-masing.
    fn includes(self, card: &ToolCard) -> bool {
        match self {
            ToolTab::Semua => card.featured,
            tab => card.tab == tab,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ToolCard {
    pub tool: crate::tools::Tool,
    pub title: &'static str,
    pub desc: &'static str,
    pub icon: Icon,
    pub tab: ToolTab,
    pub featured: bool,
}

/// 12 kartu unggulan (urutan & teks persis desain 02) diikuti 20 alat backend lain
/// yang dikelompokkan ke tab kategori. Semua 32 `Tool` tercakup tepat satu kali.
pub const TOOL_CARDS: [ToolCard; 32] = [
    // --- 12 unggulan, urutan baris kiri→kanan lalu atas→bawah ---
    ToolCard {
        tool: crate::tools::Tool::MergePdf,
        title: "Gabung PDF",
        desc: "Satukan beberapa dokumen",
        icon: Icon::Plus,
        tab: ToolTab::Organisasi,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::SplitPdf,
        title: "Pisah PDF",
        desc: "Ekstrak halaman tertentu",
        icon: Icon::SortArrows,
        tab: ToolTab::Organisasi,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::CompressPdf,
        title: "Kompres PDF",
        desc: "Perkecil ukuran file",
        icon: Icon::Download,
        tab: ToolTab::Optimasi,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::RotatePdf,
        title: "Putar PDF",
        desc: "Ubah orientasi halaman",
        icon: Icon::Rotate,
        tab: ToolTab::Organisasi,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::PdfToWord,
        title: "PDF ke Word",
        desc: "Konversi ke DOCX",
        icon: Icon::WordGlyph,
        tab: ToolTab::Konversi,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::PdfToExcel,
        title: "PDF ke Excel",
        desc: "Konversi tabel ke XLSX",
        icon: Icon::ExcelGlyph,
        tab: ToolTab::Konversi,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::PdfToJpg,
        title: "PDF ke JPG",
        desc: "Ekspor halaman ke gambar",
        icon: Icon::Image,
        tab: ToolTab::Konversi,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::AddWatermark,
        title: "Watermark",
        desc: "Beri tanda pada dokumen",
        icon: Icon::Watermark,
        tab: ToolTab::EditKeamanan,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::AddPageNumbers,
        title: "Nomor halaman",
        desc: "Tambahkan nomor halaman",
        icon: Icon::Hash,
        tab: ToolTab::EditKeamanan,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::SignPdf,
        title: "Tanda tangan",
        desc: "Tanda tangani dokumen",
        icon: Icon::Signature,
        tab: ToolTab::EditKeamanan,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::OcrPdf,
        title: "OCR PDF",
        desc: "Kenali teks dalam scan",
        icon: Icon::Ocr,
        tab: ToolTab::Optimasi,
        featured: true,
    },
    ToolCard {
        tool: crate::tools::Tool::ProtectPdf,
        title: "Proteksi PDF",
        desc: "Atur kata sandi dokumen",
        icon: Icon::Protect,
        tab: ToolTab::EditKeamanan,
        featured: true,
    },
    // --- Organisasi ---
    ToolCard {
        tool: crate::tools::Tool::RemovePages,
        title: "Hapus halaman",
        desc: "Buang halaman dari PDF",
        icon: Icon::Cross,
        tab: ToolTab::Organisasi,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::ExtractPages,
        title: "Ekstrak halaman",
        desc: "Ambil halaman jadi PDF baru",
        icon: Icon::Download,
        tab: ToolTab::Organisasi,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::OrganizePdf,
        title: "Atur halaman",
        desc: "Urutkan ulang halaman PDF",
        icon: Icon::Grid,
        tab: ToolTab::Organisasi,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::ScanToPdf,
        title: "Scan ke PDF",
        desc: "Ubah hasil scan jadi PDF",
        icon: Icon::Image,
        tab: ToolTab::Organisasi,
        featured: false,
    },
    // --- Optimasi ---
    ToolCard {
        tool: crate::tools::Tool::RepairPdf,
        title: "Perbaiki PDF",
        desc: "Pulihkan struktur PDF rusak",
        icon: Icon::Plus,
        tab: ToolTab::Optimasi,
        featured: false,
    },
    // --- Konversi ---
    ToolCard {
        tool: crate::tools::Tool::JpgToPdf,
        title: "JPG ke PDF",
        desc: "Ubah gambar jadi satu PDF",
        icon: Icon::Image,
        tab: ToolTab::Konversi,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::WordToPdf,
        title: "Word ke PDF",
        desc: "Konversi dokumen ke PDF",
        icon: Icon::WordGlyph,
        tab: ToolTab::Konversi,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::PptToPdf,
        title: "PowerPoint ke PDF",
        desc: "Konversi slide ke PDF",
        icon: Icon::PptGlyph,
        tab: ToolTab::Konversi,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::ExcelToPdf,
        title: "Excel ke PDF",
        desc: "Konversi tabel ke PDF",
        icon: Icon::ExcelGlyph,
        tab: ToolTab::Konversi,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::HtmlToPdf,
        title: "HTML ke PDF",
        desc: "Simpan halaman web jadi PDF",
        icon: Icon::FileText,
        tab: ToolTab::Konversi,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::PdfToPpt,
        title: "PDF ke PowerPoint",
        desc: "Ekstrak teks ke PPTX",
        icon: Icon::PptGlyph,
        tab: ToolTab::Konversi,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::PdfToPdfA,
        title: "PDF ke PDF/A",
        desc: "Arsipkan dengan PDF/A-1b",
        icon: Icon::Check,
        tab: ToolTab::Konversi,
        featured: false,
    },
    // --- Edit & keamanan ---
    ToolCard {
        tool: crate::tools::Tool::EditPdf,
        title: "Edit PDF",
        desc: "Tambahkan teks ke halaman",
        icon: Icon::Edit,
        tab: ToolTab::EditKeamanan,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::CropPdf,
        title: "Pangkas PDF",
        desc: "Potong margin halaman",
        icon: Icon::Crop,
        tab: ToolTab::EditKeamanan,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::UnlockPdf,
        title: "Buka kunci PDF",
        desc: "Hapus kata sandi dokumen",
        icon: Icon::Unlock,
        tab: ToolTab::EditKeamanan,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::ComparePdf,
        title: "Bandingkan PDF",
        desc: "Temukan perbedaan teks",
        icon: Icon::SortArrows,
        tab: ToolTab::EditKeamanan,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::RedactPdf,
        title: "Redaksi PDF",
        desc: "Tutup area sensitif permanen",
        icon: Icon::Cross,
        tab: ToolTab::EditKeamanan,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::CreateForms,
        title: "Buat formulir PDF",
        desc: "Susun kotak isian formulir",
        icon: Icon::Grid,
        tab: ToolTab::EditKeamanan,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::ValidatePdf,
        title: "Validasi PDF",
        desc: "Periksa struktur dokumen",
        icon: Icon::Check,
        tab: ToolTab::EditKeamanan,
        featured: false,
    },
    ToolCard {
        tool: crate::tools::Tool::TranslatePdf,
        title: "Terjemahkan PDF",
        desc: "Terjemahkan teks secara offline",
        icon: Icon::FileText,
        tab: ToolTab::EditKeamanan,
        featured: false,
    },
];

pub const ALL_TOOLS_FILTER_W: f32 = 1136.0;
pub const ALL_TOOLS_FILTER_H: f32 = 48.0;
pub const ALL_TOOLS_TAB_STEP: f32 = 130.0;
pub const ALL_TOOLS_CARD_W: f32 = 267.0;
pub const ALL_TOOLS_CARD_H: f32 = 104.0;
pub const ALL_TOOLS_GAP_X: f32 = 18.0;
pub const ALL_TOOLS_GAP_Y: f32 = 20.0;

/// Geometri halaman Semua Alat pada frame terakhir (untuk tes klik/tata letak).
#[derive(Clone, Debug)]
pub struct AllToolsLayout {
    pub filter_rect: Rect,
    pub tabs: Vec<(ToolTab, Rect)>,
    pub cards: Vec<(crate::tools::Tool, Rect)>,
}

impl Default for AllToolsLayout {
    fn default() -> Self {
        Self {
            filter_rect: Rect::ZERO,
            tabs: Vec::new(),
            cards: Vec::new(),
        }
    }
}

fn all_tools_filter_id() -> egui::Id {
    egui::Id::new("all_tools_active_tab")
}

pub fn active_tool_tab(ctx: &Context) -> ToolTab {
    ctx.data(|d| d.get_temp::<ToolTab>(all_tools_filter_id()))
        .unwrap_or(ToolTab::Semua)
}

fn paint_tool_card(
    ui: &mut Ui,
    p: &Palette,
    card: &ToolCard,
    card_w: f32,
    store: &crate::store::StoreManager,
    layout: &mut AllToolsLayout,
) -> Option<ContentAction> {
    let mut action = None;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(card_w, ALL_TOOLS_CARD_H), Sense::click());
    layout.cards.push((card.tool, rect));
    let id = card.tool.stable_id();
    let fav = store.favorites.is_favorite(id);

    // Bintang favorit: tersembunyi saat istirahat (agar kartu sama dengan desain),
    // muncul saat kartu di-hover/difokus atau saat alat sudah favorit.
    let star_rect = Rect::from_min_size(
        egui::pos2(rect.right() - 30.0, rect.top() + 8.0),
        egui::vec2(22.0, 22.0),
    );
    let star_resp = ui.interact(star_rect, ui.id().with(("tool_fav", id)), Sense::click());
    let star_focus = crate::ui::components::focus_visible(&star_resp);
    let card_hovered = resp.hovered();
    let show_star = fav || card_hovered || star_resp.hovered() || star_focus;
    let star_clicked = show_star && star_resp.clicked();
    if show_star && star_clicked {
        action = Some(ContentAction::ToggleFavorite(id.to_string()));
    } else if resp.clicked() {
        action = Some(ContentAction::NavigateTool(card.tool));
    }
    if card_hovered || (show_star && star_resp.hovered()) {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            true,
            format!("{} — {}", card.title, card.desc),
        )
    });
    if show_star {
        star_resp.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                true,
                format!(
                    "{} {}",
                    if fav {
                        "Hapus favorit"
                    } else {
                        "Tambahkan favorit"
                    },
                    card.title
                ),
            )
        });
        let _ = star_resp.clone().on_hover_text(if fav {
            "Hapus favorit"
        } else {
            "Tambahkan favorit"
        });
    }

    let state = crate::ui::components::resolve_state(&resp, true, false, false, None);
    let cs = card_style(p, state);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let radius = CornerRadius::same(10);
        painter.rect_filled(rect, radius, cs.fill);
        painter.rect_stroke(rect, radius, cs.stroke, StrokeKind::Inside);
        if cs.ring {
            painter.rect_stroke(
                rect.expand(2.0),
                CornerRadius::same(12),
                Stroke::new(2.0_f32, p.focus_ring()),
                StrokeKind::Inside,
            );
        }
        // Petak ikon 40×40 di (15,17) relatif kartu.
        let tile = Rect::from_min_size(rect.min + egui::vec2(15.0, 17.0), Vec2::splat(40.0));
        painter.rect_filled(tile, radius, p.surface_alt);
        paint_icon(
            painter,
            card.icon,
            Rect::from_center_size(tile.center(), Vec2::splat(20.0)),
            p.accent,
        );
        // Judul 13 SemiBold & deskripsi 10 Regular di x=68.
        let text_clip = Rect::from_min_max(
            egui::pos2(rect.left() + 68.0, rect.top() + 6.0),
            egui::pos2(rect.right() - 6.0, rect.bottom() - 6.0),
        );
        let tp = painter.with_clip_rect(text_clip);
        tp.text(
            egui::pos2(rect.left() + 68.0, rect.top() + 26.5),
            Align2::LEFT_CENTER,
            card.title,
            font(Weight::SemiBold, size::BODY),
            p.text_primary,
        );
        tp.text(
            egui::pos2(rect.left() + 68.0, rect.top() + 51.0),
            Align2::LEFT_CENTER,
            card.desc,
            font(Weight::Regular, size::CAPTION),
            p.text_secondary,
        );
        if show_star {
            if fav {
                painter.rect_filled(star_rect, CornerRadius::same(6), p.accent_tint);
            } else if star_resp.hovered() {
                painter.rect_filled(star_rect, CornerRadius::same(6), p.hover_bg);
            }
            if star_focus {
                painter.rect_stroke(
                    star_rect.expand(1.0),
                    CornerRadius::same(7),
                    Stroke::new(2.0_f32, p.focus_ring()),
                    StrokeKind::Inside,
                );
            }
            paint_icon(
                painter,
                Icon::Star,
                Rect::from_center_size(star_rect.center(), Vec2::splat(14.0)),
                if fav { p.accent } else { p.text_secondary },
            );
        }
    }
    action
}

fn tools_body(
    ui: &mut Ui,
    p: &Palette,
    store: &crate::store::StoreManager,
) -> (Vec<ContentAction>, Option<AllToolsLayout>) {
    let mut actions = Vec::new();
    let mut layout = AllToolsLayout::default();
    let width = ui.available_width();
    let mut active = active_tool_tab(ui.ctx());

    // --- Baris filter 1136×48, radius 8, permukaan + border 1 px ---
    let (filter_rect, _) =
        ui.allocate_exact_size(egui::vec2(width, ALL_TOOLS_FILTER_H), Sense::hover());
    layout.filter_rect = filter_rect;
    ui.painter()
        .rect_filled(filter_rect, CornerRadius::same(8), p.surface);
    ui.painter().rect_stroke(
        filter_rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, p.border),
        StrokeKind::Inside,
    );
    for (i, tab) in TOOL_TABS.iter().enumerate() {
        let tab_step = ALL_TOOLS_TAB_STEP
            .min((width - 16.0) / TOOL_TABS.len() as f32)
            .max(56.0);
        let slot = Rect::from_min_size(
            egui::pos2(
                filter_rect.left() + 20.0 + tab_step * i as f32,
                filter_rect.top(),
            ),
            egui::vec2(tab_step, ALL_TOOLS_FILTER_H),
        );
        layout.tabs.push((*tab, slot));
        let resp = ui.interact(
            slot,
            ui.id().with(("all_tools_tab", tab.label())),
            Sense::click(),
        );
        let is_active = *tab == active;
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Button, true, is_active, tab.label())
        });
        if resp.clicked() && !is_active {
            active = *tab;
            ui.ctx()
                .data_mut(|d| d.insert_temp(all_tools_filter_id(), active));
        }
        let hovered = resp.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if ui.is_rect_visible(slot) {
            let painter = ui.painter();
            if resp.is_pointer_button_down_on() {
                painter.rect_filled(
                    slot.shrink2(egui::vec2(2.0, 6.0)),
                    CornerRadius::same(6),
                    p.pressed_bg,
                );
            } else if hovered && !is_active {
                painter.rect_filled(
                    slot.shrink2(egui::vec2(2.0, 6.0)),
                    CornerRadius::same(6),
                    p.hover_bg,
                );
            }
            if crate::ui::components::focus_visible(&resp) {
                painter.rect_stroke(
                    slot.shrink2(egui::vec2(4.0, 4.0)),
                    CornerRadius::same(6),
                    Stroke::new(2.0_f32, p.focus_ring()),
                    StrokeKind::Inside,
                );
            }
            let (weight, color) = if is_active {
                (Weight::SemiBold, p.accent)
            } else if hovered {
                (Weight::Medium, p.text_primary)
            } else {
                (Weight::Medium, p.text_secondary)
            };
            painter.text(
                egui::pos2(slot.left(), slot.center().y),
                Align2::LEFT_CENTER,
                tab.label(),
                font(weight, size::SMALL),
                color,
            );
        }
    }

    // Jarak baris filter ke grid kartu pertama ≈26 px (18 + spacing bawaan 8).
    ui.add_space(18.0);

    let visible: Vec<&ToolCard> = TOOL_CARDS.iter().filter(|c| active.includes(c)).collect();
    let cols = if width >= 850.0 {
        4
    } else if width >= 640.0 {
        3
    } else if width >= 420.0 {
        2
    } else {
        1
    };
    let card_w =
        ((width - ALL_TOOLS_GAP_X * (cols - 1) as f32) / cols as f32).min(ALL_TOOLS_CARD_W);
    egui::Grid::new(("all_tools_grid", active.label()))
        .num_columns(cols)
        .spacing([ALL_TOOLS_GAP_X, ALL_TOOLS_GAP_Y])
        .show(ui, |ui| {
            for (i, card) in visible.iter().enumerate() {
                if let Some(a) = paint_tool_card(ui, p, card, card_w, store, &mut layout) {
                    actions.push(a);
                }
                if (i + 1) % cols == 0 {
                    ui.end_row();
                }
            }
        });

    (actions, Some(layout))
}

fn favorites_body(
    ui: &mut egui::Ui,
    p: &Palette,
    store: &crate::store::StoreManager,
) -> Vec<ContentAction> {
    let mut actions = Vec::new();
    let favorites: Vec<_> = Page::all_tools_with_stable_ids()
        .into_iter()
        .filter(|(_, id)| store.favorites.is_favorite(id))
        .collect();
    let w = ui.available_width();
    crate::ui::components::card::Card::new().radius(10).padding(24).min_size(egui::vec2(w, 0.0)).show(ui, p, |ui, t| {
        if favorites.is_empty() {
            ui.add(egui::Label::new(rich("Belum ada alat favorit", Weight::SemiBold, size::TITLE_S, t.title)).wrap());
            ui.add(egui::Label::new(rich("Tambahkan favorit dari Semua Alat atau daftar tool. Status tersimpan setelah aplikasi ditutup.", Weight::Regular, size::BODY_S, t.desc)).wrap());
        } else {
            ui.add(egui::Label::new(rich(format!("{} alat favorit", favorites.len()), Weight::SemiBold, size::TITLE_S, t.title)).wrap());
            ui.add_space(8.0);
            for (tool, id) in favorites {
                ui.horizontal(|ui| {
                    if crate::ui::components::button::UiButton::secondary(tool.title()).min_size(egui::vec2(220.0, 36.0)).show(ui, p).clicked() {
                        actions.push(ContentAction::NavigateTool(tool));
                    }
                    if crate::ui::components::button::UiButton::link("Hapus").show(ui, p).clicked() {
                        actions.push(ContentAction::RemoveFavorite(id.to_string()));
                    }
                });
            }
        }
    });
    actions
}

fn recent_body(ui: &mut egui::Ui, p: &Palette, store: &crate::store::StoreManager) {
    recent_body_limited(ui, p, store, 100);
}

fn recent_body_limited(
    ui: &mut egui::Ui,
    p: &Palette,
    store: &crate::store::StoreManager,
    limit: usize,
) {
    let w = ui.available_width();
    crate::ui::components::card::Card::new()
        .radius(10)
        .padding(20)
        .min_size(egui::vec2(w, 0.0))
        .show(ui, p, |ui, t| {
            if store.history.records.is_empty() {
                ui.add(
                    egui::Label::new(rich(
                        "Belum ada aktivitas",
                        Weight::SemiBold,
                        size::TITLE_S,
                        t.title,
                    ))
                    .wrap(),
                );
                ui.add(
                    egui::Label::new(rich(
                        "Riwayat akan muncul setelah operasi PDF sukses atau gagal.",
                        Weight::Regular,
                        size::BODY_S,
                        t.desc,
                    ))
                    .wrap(),
                );
            } else {
                ui.add(
                    egui::Label::new(rich(
                        format!("{} aktivitas terbaru", store.history.records.len()),
                        Weight::SemiBold,
                        size::TITLE_S,
                        t.title,
                    ))
                    .wrap(),
                );
                for r in store.history.records.iter().take(limit) {
                    let output_exists = r
                        .output_path
                        .as_ref()
                        .map(|p| std::path::Path::new(p).exists())
                        .unwrap_or(false);
                    let status = match r.status {
                        crate::store::HistoryStatus::Success if output_exists => p.success,
                        crate::store::HistoryStatus::Success => p.text_muted,
                        crate::store::HistoryStatus::Failed => p.error,
                    };
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.painter()
                            .circle_filled(ui.cursor().left_center(), 4.0, status);
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.label(rich(
                                r.operation_name.clone(),
                                Weight::Medium,
                                size::BODY_S,
                                p.text_primary,
                            ));
                            let info = if r.status == crate::store::HistoryStatus::Success {
                                if r.output_path.is_none() {
                                    format!("Berhasil · tanpa file keluaran · {}", r.timestamp)
                                } else if r.output_files.len() > 1 {
                                    let count = r
                                        .output_files
                                        .iter()
                                        .filter(|path| std::path::Path::new(path).is_file())
                                        .count();
                                    format!(
                                        "Berhasil · {count}/{} file tersedia · {}",
                                        r.output_files.len(),
                                        r.timestamp
                                    )
                                } else if output_exists {
                                    format!("Berhasil · {}", r.timestamp)
                                } else {
                                    format!("Berhasil · file tidak tersedia · {}", r.timestamp)
                                }
                            } else {
                                format!("Gagal · {}", r.timestamp)
                            };
                            ui.label(rich(info, Weight::Regular, size::CAPTION, p.text_secondary));
                            if let Some(s) = r.output_size_bytes {
                                ui.label(rich(
                                    crate::pdf_ops::human_size(s),
                                    Weight::Regular,
                                    size::CAPTION,
                                    p.text_muted,
                                ));
                            }
                        });
                    });
                }
            }
        });
}

pub(super) fn export_destination_body(
    ui: &mut egui::Ui,
    p: &Palette,
    store: &crate::store::StoreManager,
    selection: &crate::store::export::ExportSelection,
) -> Vec<ContentAction> {
    let mut actions = Vec::new();
    let w = ui.available_width();
    // Panel properti editor sempit: pakai kartu ringkas agar tombol tidak terpotong.
    let compact = w < 240.0;
    let button = |ui: &mut egui::Ui, label: &str, tip: &str| -> bool {
        let mut b = crate::ui::components::button::UiButton::secondary(label);
        if compact {
            b = b.min_size(egui::vec2(ui.available_width(), 28.0)).radius(7);
        }
        let resp = b.show(ui, p);
        if tip.is_empty() {
            resp.clicked()
        } else {
            resp.on_hover_text(tip).clicked()
        }
    };
    Card::new()
        .radius(10)
        .padding(if compact { 10 } else { 18 })
        .min_size(egui::vec2(w, 0.0))
        .show(ui, p, |ui, t| {
            ui.label(rich(
                if compact {
                    "Folder ekspor"
                } else {
                    "Folder ekspor untuk operasi ini"
                },
                Weight::SemiBold,
                size::BODY_S,
                t.title,
            ));
            let default = store
                .config
                .default_export_folder
                .as_ref()
                .map(std::path::PathBuf::from);
            let folder = match selection.mode {
                crate::store::export::ExportMode::Custom => selection
                    .custom_folder
                    .clone()
                    .unwrap_or_else(|| "Folder override belum dipilih".into()),
                crate::store::export::ExportMode::Source => "Sama dengan file sumber".into(),
                crate::store::export::ExportMode::Default => default
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Folder sumber (default)".into()),
            };
            ui.add(egui::Label::new(rich(folder, Weight::Regular, size::SMALL, t.desc)).truncate());
            if compact {
                ui.add_space(2.0);
                if button(
                    ui,
                    "Pilih folder",
                    "Pilih folder tujuan ekspor khusus operasi ini",
                ) {
                    actions.push(ContentAction::ChooseExportOverride);
                }
                ui.add_space(3.0);
                if button(ui, "Default", "Gunakan folder ekspor default") {
                    actions.push(ContentAction::UseDefaultExport);
                }
                ui.add_space(3.0);
                if button(
                    ui,
                    "Sumber",
                    "Simpan di folder yang sama dengan file sumber",
                ) {
                    actions.push(ContentAction::UseSourceFolder);
                }
            } else {
                ui.horizontal_wrapped(|ui| {
                    if button(ui, "Pilih folder", "") {
                        actions.push(ContentAction::ChooseExportOverride);
                    }
                    if button(ui, "Gunakan folder default", "") {
                        actions.push(ContentAction::UseDefaultExport);
                    }
                    if button(ui, "Sama dengan file sumber", "") {
                        actions.push(ContentAction::UseSourceFolder);
                    }
                });
            }
        });
    actions
}

fn settings_body(
    ui: &mut egui::Ui,
    p: &Palette,
    mode: crate::ui::theme::ThemeMode,
    store: &crate::store::StoreManager,
) -> Vec<ContentAction> {
    let mut actions = Vec::new();
    let w = ui.available_width();
    Card::new()
        .radius(10)
        .padding(24)
        .min_size(egui::vec2(w, 0.0))
        .show(ui, p, |ui, t| {
            ui.add(egui::Label::new(rich("Umum", Weight::Bold, size::SECTION, t.title)).wrap());
            ui.add_space(12.0);
            ui.add(
                egui::Label::new(rich("Tema aplikasi", Weight::Medium, size::BODY_S, t.title))
                    .wrap(),
            );
            ui.horizontal(|ui| {
                for (label, action) in [
                    ("System", ContentAction::ThemeSystem),
                    ("Light", ContentAction::ThemeLight),
                    ("Dark", ContentAction::ThemeDark),
                ] {
                    let selected = match (label, store.config.theme, mode) {
                        ("System", crate::store::ThemePreference::System, _) => true,
                        ("Light", _, crate::ui::theme::ThemeMode::Light) => {
                            store.config.theme == crate::store::ThemePreference::Light
                        }
                        ("Dark", _, crate::ui::theme::ThemeMode::Dark) => {
                            store.config.theme == crate::store::ThemePreference::Dark
                        }
                        _ => false,
                    };
                    if crate::ui::components::button::UiButton::secondary(label)
                        .selected(selected)
                        .min_size(egui::vec2(90.0, 36.0))
                        .show(ui, p)
                        .clicked()
                    {
                        actions.push(action);
                    }
                }
            });
        });
    ui.add_space(10.0);
    Card::new()
        .padding(24)
        .min_size(egui::vec2(w, 0.0))
        .show(ui, p, |ui, t| {
            ui.label(rich("Penyimpanan", Weight::Bold, size::SECTION, t.title));
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(rich(
                    "Folder ekspor default",
                    Weight::Medium,
                    size::BODY_S,
                    t.title,
                ))
                .wrap(),
            );
            let folder = store
                .config
                .default_export_folder
                .clone()
                .unwrap_or_else(|| "Folder sumber (default)".to_string());
            ui.label(rich(folder, Weight::Regular, size::BODY_S, t.desc));
            ui.horizontal_wrapped(|ui| {
                if crate::ui::components::button::UiButton::secondary("Pilih folder")
                    .min_size(egui::vec2(130.0, 36.0))
                    .show(ui, p)
                    .clicked()
                {
                    actions.push(ContentAction::ChooseDefaultFolder);
                }
                if crate::ui::components::button::UiButton::secondary("Gunakan folder sumber")
                    .min_size(egui::vec2(190.0, 36.0))
                    .show(ui, p)
                    .clicked()
                {
                    actions.push(ContentAction::ResetDefaultFolder);
                }
            });
        });
    actions
}

fn about_body(ui: &mut egui::Ui, p: &Palette) {
    let w = ui.available_width();
    Card::new().radius(10).padding(24).min_size(egui::vec2(w, 0.0)).show(ui, p, |ui, t| {
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.heading(rich("PDF Studio", Weight::Bold, size::SECTION, t.title));
        ui.label(rich(concat!("Versi ", env!("CARGO_PKG_VERSION")), Weight::SemiBold, size::BODY_S, t.title));
        ui.separator();
        ui.add(
            egui::Label::new(rich(
                "Aplikasi desktop untuk mengolah PDF. Sebagian alat memerlukan komponen tambahan, seperti PDFium, Tesseract, LibreOffice, atau model Argos.",
                Weight::Regular,
                size::BODY_S,
                t.desc,
            ))
            .wrap(),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_tools_catalog_covers_32_backend_tools_exactly_once() {
        let backend: Vec<_> = Page::all_tools_with_stable_ids();
        assert_eq!(backend.len(), 32);
        let mut seen = HashSet::new();
        for card in TOOL_CARDS {
            assert!(
                seen.insert(card.tool.stable_id()),
                "tool ganda di katalog: {:?}",
                card.tool
            );
            assert!(backend.iter().any(|(t, _)| *t == card.tool));
            assert!(!card.title.is_empty() && !card.desc.is_empty());
        }
        assert_eq!(seen.len(), 32);
        // Setiap tab kategori (selain Semua) mengelompokkan tool; totalnya mencakup 32 tool.
        let mut reachable = HashSet::new();
        for tab in [
            ToolTab::Organisasi,
            ToolTab::Optimasi,
            ToolTab::Konversi,
            ToolTab::EditKeamanan,
        ] {
            let tools: Vec<_> = TOOL_CARDS
                .iter()
                .filter(|c| tab.includes(c))
                .map(|c| c.tool.stable_id())
                .collect();
            assert!(!tools.is_empty(), "tab {:?} kosong", tab);
            reachable.extend(tools);
        }
        assert_eq!(reachable.len(), 32);
    }

    #[test]
    fn featured_cards_match_design_02_texts_and_order() {
        let featured: Vec<_> = TOOL_CARDS.iter().filter(|c| c.featured).collect();
        assert_eq!(featured.len(), 12);
        let got: Vec<(&str, &str)> = featured.iter().map(|c| (c.title, c.desc)).collect();
        assert_eq!(
            got,
            vec![
                ("Gabung PDF", "Satukan beberapa dokumen"),
                ("Pisah PDF", "Ekstrak halaman tertentu"),
                ("Kompres PDF", "Perkecil ukuran file"),
                ("Putar PDF", "Ubah orientasi halaman"),
                ("PDF ke Word", "Konversi ke DOCX"),
                ("PDF ke Excel", "Konversi tabel ke XLSX"),
                ("PDF ke JPG", "Ekspor halaman ke gambar"),
                ("Watermark", "Beri tanda pada dokumen"),
                ("Nomor halaman", "Tambahkan nomor halaman"),
                ("Tanda tangan", "Tanda tangani dokumen"),
                ("OCR PDF", "Kenali teks dalam scan"),
                ("Proteksi PDF", "Atur kata sandi dokumen"),
            ]
        );
        // "Semua" hanya menampilkan 12 unggulan (sesuai desain).
        assert_eq!(
            TOOL_CARDS
                .iter()
                .filter(|c| ToolTab::Semua.includes(c))
                .count(),
            12
        );
        assert_eq!(
            TOOL_TABS.map(|t| t.label()),
            [
                "Semua",
                "Organisasi",
                "Optimasi",
                "Konversi",
                "Edit & keamanan"
            ]
        );
    }

    #[test]
    fn all_tools_geometry_constants_match_design() {
        assert_eq!(ALL_TOOLS_FILTER_H, 48.0);
        assert_eq!(ALL_TOOLS_CARD_W, 267.0);
        assert_eq!(ALL_TOOLS_CARD_H, 104.0);
        assert_eq!(ALL_TOOLS_GAP_X, 18.0);
        assert_eq!(ALL_TOOLS_GAP_Y, 20.0);
        // 4 kolom * 267 + 3 * 18 = 1122 (muat di konten 1136)
        assert!(4.0 * ALL_TOOLS_CARD_W + 3.0 * ALL_TOOLS_GAP_X <= ALL_TOOLS_FILTER_W);
    }
}
