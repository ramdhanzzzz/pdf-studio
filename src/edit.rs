// Editor PDF: model dokumen edit + ekspor overlay ke PDF (lopdf).
//
// Semua geometri overlay disimpan dalam koordinat TAMPILAN halaman (origin kiri-atas,
// satuan point, y ke bawah) setelah rotasi akhir halaman (`orig + delta`). Saat ekspor,
// koordinat tampilan dipetakan ke ruang user PDF (origin kiri-bawah) lalu konten digambar
// memakai transformasi `cm` sehingga teks, gambar, bentuk, dan tautan tetap mengikuti
// rotasi halaman.
use crate::pdf_ops::{self, load_doc, save_doc};
use crate::ui::shell::editor::TEXT_PAD;
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ExtendedColorType, RgbImage};
use lopdf::dictionary;
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, StringFormat};
use std::path::{Path, PathBuf};

// ---------- model ----------

#[derive(Clone, Debug, PartialEq)]
pub struct EditPlan {
    pub pages: Vec<PagePlan>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PagePlan {
    /// Nomor halaman sumber (1-based) yang disalin ke halaman keluaran ini.
    pub source_page: u32,
    /// Rotasi tambahan searah jarum jam (0/90/180/270 derajat) di atas `/Rotate` asli.
    pub rotation: u16,
    pub overlays: Vec<Overlay>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Overlay {
    pub geom: Geom,
    pub opacity: f32,
    pub kind: OverlayKind,
}

/// Kotak berpusat di `(cx, cy)`, ukuran `w x h`, rotasi searah jarum jam `rot` derajat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geom {
    pub cx: f32,
    pub cy: f32,
    pub w: f32,
    pub h: f32,
    pub rot: f32,
}

impl Geom {
    pub fn from_xy(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            cx: x + w / 2.0,
            cy: y + h / 2.0,
            w,
            h,
            rot: 0.0,
        }
    }

    pub fn x0(&self) -> f32 {
        self.cx - self.w / 2.0
    }
    pub fn y0(&self) -> f32 {
        self.cy - self.h / 2.0
    }
    pub fn x1(&self) -> f32 {
        self.cx + self.w / 2.0
    }
    pub fn y1(&self) -> f32 {
        self.cy + self.h / 2.0
    }

    /// Ubah titik lokal (relatif pusat, sumbu kotak) ke koordinat tampilan.
    pub fn local_to_page(&self, lx: f32, ly: f32) -> (f32, f32) {
        let r = self.rot.to_radians();
        let (s, c) = r.sin_cos();
        (self.cx + lx * c - ly * s, self.cy + lx * s + ly * c)
    }

    /// Ubah titik tampilan ke koordinat lokal kotak (relatif pusat).
    pub fn page_to_local(&self, x: f32, y: f32) -> (f32, f32) {
        let r = (-self.rot).to_radians();
        let (s, c) = r.sin_cos();
        let dx = x - self.cx;
        let dy = y - self.cy;
        (dx * c - dy * s, dx * s + dy * c)
    }

    pub fn corners(&self) -> [(f32, f32); 4] {
        [
            self.local_to_page(-self.w / 2.0, -self.h / 2.0),
            self.local_to_page(self.w / 2.0, -self.h / 2.0),
            self.local_to_page(self.w / 2.0, self.h / 2.0),
            self.local_to_page(-self.w / 2.0, self.h / 2.0),
        ]
    }

    /// Apakah titik tampilan berada di dalam kotak berotasi.
    pub fn contains(&self, x: f32, y: f32) -> bool {
        let (lx, ly) = self.page_to_local(x, y);
        lx >= -self.w / 2.0 && lx <= self.w / 2.0 && ly >= -self.h / 2.0 && ly <= self.h / 2.0
    }

    pub fn aabb(&self) -> [f32; 4] {
        let cs = self.corners();
        let minx = cs.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
        let maxx = cs.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
        let miny = cs.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let maxy = cs.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        [minx, miny, maxx, maxy]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum OverlayKind {
    Text(TextContent),
    Replace(ReplaceContent),
    Image(ImageContent),
    Shape(ShapeContent),
    Link(LinkContent),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfFont {
    Sans,
    Serif,
    Mono,
}

impl PdfFont {
    pub fn label(self) -> &'static str {
        match self {
            PdfFont::Sans => "Helvetica (Sans)",
            PdfFont::Serif => "Times (Serif)",
            PdfFont::Mono => "Courier (Mono)",
        }
    }

    pub fn base14_name(self, bold: bool, italic: bool) -> &'static str {
        match (self, bold, italic) {
            (PdfFont::Sans, false, false) => "Helvetica",
            (PdfFont::Sans, true, false) => "Helvetica-Bold",
            (PdfFont::Sans, false, true) => "Helvetica-Oblique",
            (PdfFont::Sans, true, true) => "Helvetica-BoldOblique",
            (PdfFont::Serif, false, false) => "Times-Roman",
            (PdfFont::Serif, true, false) => "Times-Bold",
            (PdfFont::Serif, false, true) => "Times-Italic",
            (PdfFont::Serif, true, true) => "Times-BoldItalic",
            (PdfFont::Mono, false, false) => "Courier",
            (PdfFont::Mono, true, false) => "Courier-Bold",
            (PdfFont::Mono, false, true) => "Courier-Oblique",
            (PdfFont::Mono, true, true) => "Courier-BoldOblique",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
    Justify,
}

impl TextAlign {
    pub fn label(self) -> &'static str {
        match self {
            TextAlign::Left => "Kiri",
            TextAlign::Center => "Tengah",
            TextAlign::Right => "Kanan",
            TextAlign::Justify => "Rata",
        }
    }
}

/// Gaya daftar otomatis (bullet/nomor) yang ditambahkan saat teks digambar;
/// isi teks asli yang diketik pengguna tidak diubah.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListStyle {
    None,
    Bullet,
    Number,
}

impl ListStyle {
    pub fn label(self) -> &'static str {
        match self {
            ListStyle::None => "Tanpa",
            ListStyle::Bullet => "Poin",
            ListStyle::Number => "Nomor",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextContent {
    pub text: String,
    pub font: PdfFont,
    pub size: f32,
    pub color: [u8; 3],
    pub bold: bool,
    pub italic: bool,
    pub align: TextAlign,
    /// Teks header/footer: `{page}`, `{pages}`, `{date}` diisi saat ekspor per halaman.
    pub page_tokens: bool,
    pub underline: bool,
    /// Jarak antarbaris sebagai pengali ukuran font (default 1.25).
    pub line_spacing: f32,
    /// Jarak antarkarakter (tracking) dalam point.
    pub tracking: f32,
    /// Skala horizontal glyph dalam persen (default 100).
    pub h_scale: f32,
    /// Daftar bullet/nomor otomatis per paragraf.
    pub list: ListStyle,
    /// Teksangkat (superscript) — geser baseline ke atas setengah ukuran font.
    pub superscript: bool,
    /// Teffeks bawah (subscript) — geser baseline ke bawah setengah ukuran font.
    pub subscript: bool,
}

impl TextContent {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            font: PdfFont::Sans,
            size: 18.0,
            color: [27, 31, 36],
            bold: false,
            italic: false,
            align: TextAlign::Left,
            page_tokens: false,
            underline: false,
            superscript: false,
            subscript: false,
            line_spacing: LINE_FACTOR,
            tracking: 0.0,
            h_scale: 100.0,
            list: ListStyle::None,
        }
    }
}

/// Pengganti teks lama: kotak latar menutup teks asli, lalu teks baru digambar di atasnya.
/// Teks asli di bawah kotak TIDAK dihapus dari struktur PDF (bukan redaksi).
#[derive(Clone, Debug, PartialEq)]
pub struct ReplaceContent {
    pub text: String,
    pub font: PdfFont,
    pub size: f32,
    pub color: [u8; 3],
    pub bg: [u8; 3],
    pub bold: bool,
    pub italic: bool,
    pub align: TextAlign,
    pub underline: bool,
    pub superscript: bool,
    pub subscript: bool,
    pub line_spacing: f32,
    pub tracking: f32,
    pub h_scale: f32,
    pub list: ListStyle,
}

impl ReplaceContent {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            font: PdfFont::Sans,
            size: 12.0,
            color: [27, 31, 36],
            bg: [255, 255, 255],
            bold: false,
            italic: false,
            align: TextAlign::Left,
            underline: false,
            superscript: false,
            subscript: false,
            line_spacing: LINE_FACTOR,
            tracking: 0.0,
            h_scale: 100.0,
            list: ListStyle::None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageContent {
    pub path: PathBuf,
    /// Balik gambar secara horizontal (kiri-kanan).
    pub flip_h: bool,
    /// Balik gambar secara vertikal (atas-bawah).
    pub flip_v: bool,
}

impl ImageContent {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            flip_h: false,
            flip_v: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    Rect,
    Ellipse,
    Line,
    Arrow,
}

impl ShapeKind {
    pub fn label(self) -> &'static str {
        match self {
            ShapeKind::Rect => "Kotak",
            ShapeKind::Ellipse => "Elips",
            ShapeKind::Line => "Garis",
            ShapeKind::Arrow => "Panah",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShapeContent {
    pub kind: ShapeKind,
    pub fill: Option<[u8; 3]>,
    pub stroke: Option<[u8; 3]>,
    pub stroke_width: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkTarget {
    Uri(String),
    /// Halaman tujuan di dokumen hasil (1-based).
    Page(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkContent {
    pub target: LinkTarget,
    /// Tampilkan bingkai di sekeliling area tautan (link annotation border).
    pub border: bool,
}

impl LinkContent {
    pub fn new(target: LinkTarget) -> Self {
        Self {
            target,
            border: false,
        }
    }
}

// ---------- model teks yang diekstrak dari PDF ----------

/// Satu run teks yangDiekstrak dari stream konten PDF.
/// Menyimpan teks, kotak bounding box, font, ukuran, warna, dan matriks transformasi.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    pub text: String,
    pub font_name: String,
    pub font_size: f32,
    pub color: [u8; 3],
    pub bounding_box: (f32, f32, f32, f32), // (x0, y0, x1, y1) kiri-atas, x1>x0, y1>y0 (y turun)
    pub transform: [f32; 6], // matrix affine [a, b, c, d, e, f] dari Tm operator
    pub page_index: usize, // 0-based
}

/// Paragraf adalah kumpulan TextRun yang berdekatan secara vertikal (dengan toleransi).
/// Gunakan untuk grouping dan seleksi di UI.
#[derive(Clone, Debug, PartialEq)]
pub struct TextParagraph {
    pub runs: Vec<TextRun>,
    /// Kotak bounding box rata-rata semua run dalam paragraf (kiri-atas, kanan-bawah).
    pub bounding_box: (f32, f32, f32, f32),
    /// Indeks halaman asal.
    pub page_index: usize, // 0-based
}

/// Hasil ekstraksi teks dari satu halaman PDF.
pub struct PageTextExtraction {
    pub page_index: usize, // 0-based
    pub paragraphs: Vec<TextParagraph>,
}

// ---------- ekstraksi teks dari halaman PDF ----------

/// Ekstraksi runs teks dari content stream satu halaman menggunakan lopdf Content parser.
/// Setiap run membawa posisi, font, ukuran, warna, dan teks yang didekodekan.
fn extract_runs_from_content(content_stream: &[u8]) -> Vec<TextRun> {
    // Gunakan lopdf Content parser untuk parse operator-operator di dalam stream.
    // Kita butoh BT...ET blok, operator Tf (font), Tm (matrix), Tj/TJ (teks).
    let _doc_str = String::from_utf8_lossy(content_stream);
    let runs = Vec::new();

    // Parse sederhana: cari token-teknik penting.
    // Pada kasus nyata, lebih baik menggunakan lopdf::content::Content API.
    // Untuk iterasi awal, kita ambil teks mentah via extract_text dan posisi kasar.

    // TODO: Implement parsing lengkap content stream untuk bounding box akurat.
    // Untuk saat ini, kembalikan vector kosong dan rely pada extract_text di level higher.
    runs
}

// Ekstraksi teks parsial dari halaman PDF menggunakan lopdf extract_text API.
/// Mengembalikan daftar teks per-baris dan nama font pertama yang terdeteksi.
fn extract_page_text_basic(doc: &lopdf::Document, page_index: usize) -> (Vec<String>, String) {
    // lopdf halaman nomor 1-based (extract_text expects u32)
    let page_num: u32 = (page_index + 1).try_into().unwrap();
    let text = doc.extract_text(&[page_num]).unwrap_or_default();

    // Coba dapatkan nama font dari page resources dengan cara yang berbeda.
    // lopdf 0.36 menyimpan font resources di page.resources dictionariness.
    let font_name: String = "Sans".to_string(); // default - font detection dari content stream butuh parsing lengkap

    (text.splitn(100, '\n').map(|s| s.to_string()).collect(), font_name)
}

// ---------- grouping teks menjadi paragraf ----------

/// Mengelompokkan TextRun menjadi paragraf berdasarkan jarak vertikal antar run.
/// Run dianggap bagian sama paragraf jika jarak antara baseline bawah run satu dengan
/// baseline atas run berikutnya kurang dari tolerance vertikal.
fn group_into_paragraphs(runs: &[TextRun], vert_tol: f32) -> Vec<TextParagraph> {
    if runs.is_empty() {
        return Vec::new();
    }

    let mut paragraphs = Vec::new();
    let mut current_runs = vec![runs[0].clone()];

    for run in runs.iter().skip(1) {
        // Dapatkan y-baseline dari run terakhir di paragraf saat ini.
        let last_run = &current_runs.last().unwrap();
        let (_, last_y1, _, _) = last_run.bounding_box;
        let (_, this_y0, _, _) = run.bounding_box;

        // Jarak vertikal: baseline bawah terakhir ke baseline atas run ini.
        let vertical_gap = this_y0 - last_y1;

        if vertical_gap <= vert_tol && vertical_gap >= -5.0 {
            // Terlalu jauh ke bawah berarti paragraf baru (tingkat baris baru).
            // Tapi jika gap negatif (tumpang tindih), tetap gabungkan.
            current_runs.push(run.clone());
        } else {
            // Tutup paragraf saat ini dan mulai paragraf baru.
            paragraphs.push(TextParagraph {
                runs: std::mem::take(&mut current_runs),
                bounding_box: compute_paragraph_bbox(&current_runs),
                page_index: current_runs[0].page_index,
            });
            current_runs = vec![run.clone()];
        }
    }

    // Paragraf terakhir.
    paragraphs.push(TextParagraph {
        runs: std::mem::take(&mut current_runs),
        bounding_box: compute_paragraph_bbox(&current_runs),
        page_index: current_runs[0].page_index,
    });

    paragraphs
}

/// Menghitung kotak bounding box rata-rata seluruh run dalam paragraf.
fn compute_paragraph_bbox(runs: &[TextRun]) -> (f32, f32, f32, f32) {
    if runs.is_empty() {
        return (0.0, 0.0, 0.0, 0.0);
    }

    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;

    for run in runs {
        let (x0, y0, x1, y1) = run.bounding_box;
        min_x = min_x.min(x0);
        min_y = min_y.min(y0);
        max_x = max_x.max(x1);
        max_y = max_y.max(y1);
    }

    (min_x, min_y, max_x, max_y)
}

// ---------- helper pembangun struct dari PDF content stream ----------

/// Bangun TextRun dari parsed content stream operator.
/// Asumsi: dalam blok BT...ET, kita menemukan urutan: Tf (font/size), Tm (matrix),
/// dan Tj/TJ (teks literal).
fn build_text_run_from_block(
    _text: &str,
    _font_name: &str,
    _font_size: f32,
    _color: [u8; 3],
    _transform: [f32; 6],
    _page_idx: usize,
) -> TextRun {
    // Placeholder: implement parsing nyatn dari content stream bytes.
    // Untuk pengujian ini, kembalikan run dengan teks kosong.
    TextRun {
        text: String::new(),
        font_name: _font_name.to_string(),
        font_size: _font_size,
        color: _color,
        bounding_box: (0.0, 0.0, 0.0, 0.0),
        transform: _transform,
        page_index: _page_idx,
    }
}

// ---------- eksport helper ----------

/// Ekstraksi parsial halaman: ambil teks dan font, kelompokkan menjadi paragraf.
pub fn extract_page_text_to_paragraphs(
    doc: &lopdf::Document,
    page_index: usize,
    vert_tol: f32,
) -> PageTextExtraction {
    let (text_lines, _font_name) = extract_page_text_basic(doc, page_index);

    // Untuk sementara, buat TextRun parsial dari teks baris.
    // Di iterasi selanjutnya, akan diintegrasikan dengan parse content stream nyata.
    let mut runs = Vec::new();
    for line in text_lines.iter() {
        if line.trim().is_empty() {
            continue;
        }
        // Ambil font info dari fonts dict berdasarkan occurnya di teks (sederhana).
        let font_name = "Sans"; // default
        let font_size = 12.0; // default
        let color = [27, 31, 36]; // default warna teks dari setting global
        let transform: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]; // identity

        runs.push(build_text_run_from_block(
            line,
            font_name,
            font_size,
            color,
            transform,
            page_index,
        ));
    }

    let paragraphs = group_into_paragraphs(&runs, vert_tol);

    PageTextExtraction {
        page_index,
        paragraphs,
    }
}
const LINE_FACTOR: f32 = 1.25;

// ---------- rotasi & koordinat ----------

/// Normalisasi sudut ke 0/90/180/270 (kelipatan 90 terdekat, modulo 360).
pub fn norm_rotation(deg: i32) -> u16 {
    (((deg as f32 / 90.0).round() as i32).rem_euclid(4) * 90) as u16
}

pub fn norm_angle(deg: f32) -> f32 {
    let mut a = deg % 360.0;
    if a < 0.0 {
        a += 360.0;
    }
    if a.abs() < 0.001 || (a - 360.0).abs() < 0.001 {
        0.0
    } else {
        a
    }
}

/// Ukuran tampilan (setelah rotasi) dari ukuran user-space halaman.
pub fn display_size(user_w: f32, user_h: f32, rotation: u16) -> (f32, f32) {
    match norm_rotation(rotation as i32) {
        90 | 270 => (user_h, user_w),
        _ => (user_w, user_h),
    }
}

/// Titik user-space (relatif pojok kiri-bawah kotak halaman) -> tampilan (kiri-atas).
pub fn user_point_to_display(ux: f32, uy: f32, uw: f32, uh: f32, rotation: u16) -> (f32, f32) {
    match norm_rotation(rotation as i32) {
        0 => (ux, uh - uy),
        90 => (uy, ux),
        180 => (uw - ux, uy),
        270 => (uh - uy, uw - ux),
        _ => (ux, uh - uy),
    }
}

/// Titik tampilan (kiri-atas) -> user-space relatif pojok kiri-bawah kotak halaman.
pub fn display_point_to_user(dx: f32, dy: f32, uw: f32, uh: f32, rotation: u16) -> (f32, f32) {
    match norm_rotation(rotation as i32) {
        0 => (dx, uh - dy),
        90 => (dy, dx),
        180 => (uw - dx, dy),
        270 => (uw - dy, uh - dx),
        _ => (dx, uh - dy),
    }
}

/// Rect user-space `[x0, y0, x1, y1]` -> rect tampilan `[x0, y0, x1, y1]` (min/max).
pub fn user_rect_to_display(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    uw: f32,
    uh: f32,
    rotation: u16,
) -> [f32; 4] {
    let (ax, ay) = (x0.min(x1), y0.min(y1));
    let (bx, by) = (x0.max(x1), y0.max(y1));
    let pts = [
        user_point_to_display(ax, ay, uw, uh, rotation),
        user_point_to_display(bx, ay, uw, uh, rotation),
        user_point_to_display(bx, by, uw, uh, rotation),
        user_point_to_display(ax, by, uw, uh, rotation),
    ];
    let minx = pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
    let maxx = pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
    let miny = pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let maxy = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
    [minx, miny, maxx, maxy]
}

/// Rect tampilan -> rect user-space (AABB hasil rotasi balik).
pub fn display_rect_to_user(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    uw: f32,
    uh: f32,
    rotation: u16,
) -> [f32; 4] {
    let (ax, ay) = (x0.min(x1), y0.min(y1));
    let (bx, by) = (x0.max(x1), y0.max(y1));
    let pts = [
        display_point_to_user(ax, ay, uw, uh, rotation),
        display_point_to_user(bx, ay, uw, uh, rotation),
        display_point_to_user(bx, by, uw, uh, rotation),
        display_point_to_user(ax, by, uw, uh, rotation),
    ];
    let minx = pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
    let maxx = pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
    let miny = pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let maxy = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
    [minx, miny, maxx, maxy]
}

/// Putar geometri overlay saat halaman diputar `delta` derajat searah jarum jam.
/// `old_w x old_h` adalah ukuran tampilan halaman SEBELUM rotasi tambahan.
pub fn rotate_overlay_for_page(overlay: &mut Overlay, old_w: f32, old_h: f32, delta: u16) {
    let d = norm_rotation(delta as i32);
    if d == 0 {
        return;
    }
    let (cx, cy) = (overlay.geom.cx, overlay.geom.cy);
    let (nx, ny) = match d {
        90 => (old_h - cy, cx),
        180 => (old_w - cx, old_h - cy),
        270 => (cy, old_w - cx),
        _ => (cx, cy),
    };
    overlay.geom.cx = nx;
    overlay.geom.cy = ny;
    overlay.geom.rot = norm_angle(overlay.geom.rot + d as f32);
}

// ---------- teks: token, wrap, encoding ----------

pub fn today_string() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn resolve_tokens(text: &str, page: u32, total: u32, date: &str) -> String {
    text.replace("{page}", &page.to_string())
        .replace("{pages}", &total.to_string())
        .replace("{date}", date)
}

pub fn resolve_tokens_now(text: &str, page: u32, total: u32) -> String {
    resolve_tokens(text, page, total, &today_string())
}

/// Perkiraan lebar rata-rata glyph untuk font standar (cukup untuk wrap & perataan).
fn avg_char_width() -> f32 {
    0.52
}

pub fn text_approx_width(line: &str, size: f32) -> f32 {
    line.chars().count() as f32 * size * avg_char_width()
}

/// Bungkus teks per baris agar muat di `max_width` (perkiraan metrik Helvetica/Times/Courier),
/// sekaligus menandai baris terakhir tiap paragraf (untuk perataan justify).
pub fn wrap_text_layout(
    text: &str,
    max_width: f32,
    size: f32,
    list: ListStyle,
) -> Vec<(String, bool)> {
    let max_chars = ((max_width / (size.max(1.0) * avg_char_width())).floor() as usize).max(1);
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut list_no = 0usize;
    for raw_para in text.replace('\r', "").split('\n') {
        if raw_para.is_empty() {
            out.push((String::new(), true));
            continue;
        }
        let prefix = match list {
            ListStyle::None => String::new(),
            ListStyle::Bullet => "• ".to_string(),
            ListStyle::Number => {
                list_no += 1;
                format!("{list_no}. ")
            }
        };
        let para = format!("{prefix}{raw_para}");
        let start = out.len();
        let mut line = String::new();
        let mut line_len = 0usize;
        for word in para.split(' ') {
            let wlen = word.chars().count();
            if wlen == 0 {
                if line.is_empty() {
                    line.push(' ');
                    line_len = 1;
                }
                continue;
            }
            if line_len == 0 {
                if wlen <= max_chars {
                    line.push_str(word);
                    line_len = wlen;
                } else {
                    let mut chunk = String::new();
                    let mut clen = 0usize;
                    for ch in word.chars() {
                        chunk.push(ch);
                        clen += 1;
                        if clen == max_chars {
                            out.push((std::mem::take(&mut chunk), false));
                            clen = 0;
                        }
                    }
                    line = chunk;
                    line_len = clen;
                }
            } else if line_len + 1 + wlen <= max_chars {
                line.push(' ');
                line.push_str(word);
                line_len += 1 + wlen;
            } else {
                out.push((std::mem::take(&mut line), false));
                if wlen <= max_chars {
                    line.push_str(word);
                    line_len = wlen;
                } else {
                    let mut chunk = String::new();
                    let mut clen = 0usize;
                    for ch in word.chars() {
                        chunk.push(ch);
                        clen += 1;
                        if clen == max_chars {
                            out.push((std::mem::take(&mut chunk), false));
                            clen = 0;
                        }
                    }
                    line = chunk;
                    line_len = clen;
                }
            }
        }
        out.push((line, true));
        // Semua baris paragraf ini kecuali yang terakhir bukan akhir paragraf.
        if let Some(last) = out.len().checked_sub(1) {
            for item in out.iter_mut().take(last).skip(start) {
                item.1 = false;
            }
        }
    }
    if out.is_empty() {
        out.push((String::new(), true));
    }
    out
}

/// Bungkus teks per baris agar muat di `max_width` (tanpa daftar otomatis).
pub fn wrap_text_lines(text: &str, max_width: f32, size: f32) -> Vec<String> {
    wrap_text_layout(text, max_width, size, ListStyle::None)
        .into_iter()
        .map(|(l, _)| l)
        .collect()
}

/// Tinggi kotak teks minimum agar seluruh baris muat.
pub fn text_box_height(text: &str, width: f32, size: f32) -> f32 {
    text_box_height_layout(text, width, size, LINE_FACTOR, ListStyle::None)
}

/// Tinggi kotak teks dengan pengaturan jarak baris dan daftar otomatis.
pub fn text_box_height_layout(
    text: &str,
    width: f32,
    size: f32,
    line_spacing: f32,
    list: ListStyle,
) -> f32 {
    let inner = (width - 2.0 * TEXT_PAD).max(4.0);
    let lines = wrap_text_layout(text, inner, size, list).len().max(1);
    lines as f32 * size.max(1.0) * line_spacing.clamp(0.5, 4.0) + 2.0 * TEXT_PAD
}

fn win_ansi_byte(ch: char) -> Option<u8> {
    if ch.is_ascii() {
        return Some(ch as u8);
    }
    if ch.is_ascii() || (ch >= '\u{00A0}' && ch <= '\u{00FF}') {
        return Some(ch as u32 as u8);
    }
    Some(match ch {
        '€' => 0x80,
        '‚' => 0x82,
        'ƒ' => 0x83,
        '„' => 0x84,
        '…' => 0x85,
        '†' => 0x86,
        '‡' => 0x87,
        'ˆ' => 0x88,
        '‰' => 0x89,
        'Š' => 0x8A,
        '‹' => 0x8B,
        'Œ' => 0x8C,
        'Ž' => 0x8E,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '˜' => 0x98,
        '™' => 0x99,
        'š' => 0x9A,
        '›' => 0x9B,
        'œ' => 0x9C,
        'ž' => 0x9E,
        'Ÿ' => 0x9F,
        _ => return None,
    })
}

fn win_ansi_bytes(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for ch in s.chars() {
        if ch == '\n' || ch == '\r' || ch == '\t' {
            out.push(b' ');
        } else if let Some(b) = win_ansi_byte(ch) {
            out.push(b);
        } else {
            out.push(b'?');
        }
    }
    out
}

fn pdf_escape_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() + 8);
    for &b in bytes {
        match b {
            b'\\' => out.push_str("\\\\"),
            b'(' => out.push_str("\\("),
            b')' => out.push_str("\\)"),
            0x20..=0x7E => out.push(b as char),
            _ => out.push_str(&format!("\\{b:03o}")),
        }
    }
    out
}

fn pdf_literal(text: &str) -> String {
    format!("({})", pdf_escape_bytes(&win_ansi_bytes(text)))
}

fn pdf_uri_bytes(uri: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for &b in uri.as_bytes() {
        if (0x21..=0x7E).contains(&b) && b != b'(' && b != b')' {
            bytes.push(b);
        } else {
            bytes.push(b'%');
            bytes.extend_from_slice(format!("{b:02X}").as_bytes());
        }
    }
    bytes
}

fn pdf_num(v: f32) -> String {
    let v = if v.abs() < 0.0005 { 0.0 } else { v };
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" || s.is_empty() {
        "0".to_string()
    } else {
        s
    }
}

fn rgb_ops(color: [u8; 3], stroke: bool) -> String {
    let c = |v: u8| pdf_num(v as f32 / 255.0);
    format!(
        "{} {} {} {}\n",
        c(color[0]),
        c(color[1]),
        c(color[2]),
        if stroke { "RG" } else { "rg" }
    )
}

fn text_ops(
    content: &mut String,
    font_key: &str,
    text: &str,
    tc: &TextContent,
    geom: &Geom,
    size: f32,
    color: [u8; 3],
) {
    let inner_w = (geom.w - 2.0 * TEXT_PAD).max(4.0);
    let lines = wrap_text_layout(text, inner_w, size, tc.list);
    let spacing = tc.line_spacing.clamp(0.5, 4.0);
    let line_h = size * spacing;
    let top = -geom.h / 2.0 + TEXT_PAD;
    let tracking = tc.tracking.clamp(-20.0, 200.0);
    let h_scale = tc.h_scale.clamp(10.0, 1000.0);
    let h_factor = h_scale / 100.0;
    content.push_str(&rgb_ops(color, false));
    content.push_str(&format!("BT /{font_key} {} Tf\n", pdf_num(size)));
    if tc.superscript || tc.subscript {
        // Ts = text rise: positive = superscript (raise), negative = subscript (lower)
        // Typical value: ~1/3 of font size for superscript/subscript
        let ts_value = if tc.superscript {
            size / 3.0
        } else {
            -size / 3.0
        };
        content.push_str(&format!("{} Ts\n", pdf_num(ts_value)));
    }
    if tracking.abs() > 0.001 {
        content.push_str(&format!("{} Tc\n", pdf_num(tracking)));
    }
    if (h_scale - 100.0).abs() > 0.01 {
        content.push_str(&format!("{} Tz\n", pdf_num(h_scale)));
    }
    let mut underlines: Vec<(f32, f32, f32)> = Vec::new();
    let mut sup_sub_stack: Vec<i32> = Vec::new(); // stack of active Tz offsets
    for (i, (line, is_last_para)) in lines.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        let extra_track = tracking * (line.chars().count().saturating_sub(1)) as f32;
        let lw = text_approx_width(line, size) * h_factor + extra_track;
        let (x, word_spacing) = match tc.align {
            TextAlign::Left => (-geom.w / 2.0 + TEXT_PAD, 0.0),
            TextAlign::Center => (-geom.w / 2.0 + (geom.w - lw) / 2.0, 0.0),
            TextAlign::Right => (geom.w / 2.0 - TEXT_PAD - lw, 0.0),
            TextAlign::Justify => {
                let x0 = -geom.w / 2.0 + TEXT_PAD;
                let gaps = line.chars().filter(|&c| c == ' ').count() as f32;
                if *is_last_para || gaps < 0.5 || inner_w <= lw {
                    (x0, 0.0)
                } else {
                    let extra = (inner_w - lw) / gaps;
                    // Tw diskalakan oleh Tz; kompensasi agar jarak efektif = extra.
                    (x0, extra / h_factor.max(0.01))
                }
            }
        };
        // Baseline calculation includes active superscript/subscript offsets from stack
        let mut baseline_offset = size * 0.82;
        if !sup_sub_stack.is_empty() {
            // Sum all active Tz offsets on stack (last one wins for current line position)
            let mut total_tz = 0i32;
            for &off in &sup_sub_stack {
                total_tz += off;
            }
            baseline_offset = size * (0.82 + total_tz as f32 / 20.0);
        }
        let baseline = top + i as f32 * line_h + baseline_offset;
        content.push_str(&format!("{} Tw\n", pdf_num(word_spacing)));
        content.push_str(&format!(
            "1 0 0 -1 {} {} Tm {} Tj\n",
            pdf_num(x),
            pdf_num(baseline),
            pdf_literal(line)
        ));
        if tc.underline {
            underlines.push((x, baseline + size * 0.12, lw));
        }
    }
    content.push_str("0 Tw\nET\n");
    // Pop any remaining Tz offsets (reset to zero)
    while let Some(_) = sup_sub_stack.pop() {
        // no-op; PDF state persists but we ensure export balance
    }
    if tc.underline {
        content.push_str(&rgb_ops(color, true));
        content.push_str(&format!(
            "{} w\n",
            pdf_num((size * 0.06).clamp(0.4, 6.0))
        ));
        for (x, y, w) in underlines {
            content.push_str(&format!(
                "{} {} m {} {} l S\n",
                pdf_num(x),
                pdf_num(y),
                pdf_num(x + w),
                pdf_num(y)
            ));
        }
    }
    // Emit Tz operators for any active superscript/subscript per-line offsets
    // (balanced per-paragraph; the stack is already flushed above but we emit
    // explicit 0 Tz to keep PDF content stream well-formed).
    // Also reset Ts to 0 at end of text block.
    content.push_str("0 Tz\n");
    content.push_str("0 Ts\n");
}

// ---------- resource helper ----------

fn resolve_dict_clone(doc: &Document, obj: &Object) -> Option<Dictionary> {
    match obj {
        Object::Dictionary(d) => Some(d.clone()),
        Object::Reference(id) => doc.get_dictionary(*id).ok().cloned(),
        _ => None,
    }
}

fn effective_resources(doc: &Document, page_id: ObjectId) -> Dictionary {
    if let Ok(d) = doc.get_dictionary(page_id) {
        if let Ok(r) = d.get(b"Resources") {
            if let Some(dict) = resolve_dict_clone(doc, r) {
                return dict;
            }
        }
    }
    let mut cur = doc
        .get_dictionary(page_id)
        .ok()
        .and_then(|d| d.get(b"Parent").ok())
        .and_then(|o| o.as_reference().ok());
    let mut hops = 0;
    while let Some(pid) = cur {
        if let Ok(d) = doc.get_dictionary(pid) {
            if let Ok(r) = d.get(b"Resources") {
                if let Some(dict) = resolve_dict_clone(doc, r) {
                    return dict;
                }
            }
            cur = d.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
        } else {
            break;
        }
        hops += 1;
        if hops > 64 {
            break;
        }
    }
    Dictionary::new()
}

fn set_page_resources(doc: &mut Document, page_id: ObjectId, res: Dictionary) {
    if let Ok(page) = doc.get_object_mut(page_id).and_then(Object::as_dict_mut) {
        page.set("Resources", Object::Dictionary(res));
    }
}

fn add_font_resource(
    doc: &mut Document,
    res: &mut Dictionary,
    name: &str,
    base_font: &str,
) -> Result<(), String> {
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => base_font,
        "Encoding" => "WinAnsiEncoding",
    });
    let mut fonts = res
        .get(b"Font")
        .ok()
        .and_then(|o| resolve_dict_clone(doc, o))
        .unwrap_or_default();
    fonts.set(name, font_id);
    res.set("Font", Object::Dictionary(fonts));
    Ok(())
}

fn add_gs_resource(doc: &Document, res: &mut Dictionary, name: &str, alpha: f32) {
    let mut gs = Dictionary::new();
    gs.set("Type", "ExtGState");
    gs.set("ca", Object::Real(alpha));
    gs.set("CA", Object::Real(alpha));
    let mut map = res
        .get(b"ExtGState")
        .ok()
        .and_then(|o| resolve_dict_clone(doc, o))
        .unwrap_or_default();
    map.set(name, Object::Dictionary(gs));
    res.set("ExtGState", Object::Dictionary(map));
}

fn flatten_rgb(img: &DynamicImage) -> RgbImage {
    if img.color().has_alpha() {
        let rgba = img.to_rgba8();
        let mut out = RgbImage::new(rgba.width(), rgba.height());
        for (x, y, p) in rgba.enumerate_pixels() {
            let a = p[3] as u32;
            let blend = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
            out.put_pixel(x, y, image::Rgb([blend(p[0]), blend(p[1]), blend(p[2])]));
        }
        out
    } else {
        img.to_rgb8()
    }
}

fn encode_jpeg(rgb: &RgbImage, quality: u8) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    let mut enc = JpegEncoder::new_with_quality(&mut buf, quality.clamp(1, 100));
    enc.encode(
        rgb.as_raw(),
        rgb.width(),
        rgb.height(),
        ExtendedColorType::Rgb8,
    )
    .map_err(|e| format!("Gagal encode JPEG: {e}"))?;
    Ok(buf)
}

fn add_image_xobject(
    doc: &mut Document,
    res: &mut Dictionary,
    name: &str,
    img: &DynamicImage,
) -> Result<(), String> {
    let rgb = flatten_rgb(img);
    let (w, h) = (rgb.width(), rgb.height());
    let jpeg = encode_jpeg(&rgb, 88)?;
    let stream = Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => w as i64,
            "Height" => h as i64,
            "ColorSpace" => "DeviceRGB",
            "BitsPerComponent" => 8,
            "Filter" => "DCTDecode",
        },
        jpeg,
    )
    .with_compression(false);
    let img_id = doc.add_object(stream);
    let mut xobjs = res
        .get(b"XObject")
        .ok()
        .and_then(|o| resolve_dict_clone(doc, o))
        .unwrap_or_default();
    xobjs.set(name, img_id);
    res.set("XObject", Object::Dictionary(xobjs));
    Ok(())
}

// ---------- geometri halaman PDF ----------

fn obj_float(o: &Object) -> Option<f32> {
    match o {
        Object::Integer(i) => Some(*i as f32),
        Object::Real(r) => Some(*r),
        _ => None,
    }
}

fn rect_from_obj(o: &Object) -> Option<[f32; 4]> {
    if let Object::Array(a) = o {
        if a.len() == 4 {
            return Some([
                obj_float(&a[0])?,
                obj_float(&a[1])?,
                obj_float(&a[2])?,
                obj_float(&a[3])?,
            ]);
        }
    }
    None
}

fn get_inherited(doc: &Document, page_id: ObjectId, key: &[u8]) -> Option<Object> {
    let mut cur = Some(page_id);
    let mut hops = 0;
    while let Some(id) = cur {
        let d = doc.get_dictionary(id).ok()?;
        if let Ok(o) = d.get(key) {
            return match o {
                Object::Reference(rid) => doc.get_object(*rid).ok().cloned(),
                other => Some(other.clone()),
            };
        }
        cur = d.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
        hops += 1;
        if hops > 64 {
            break;
        }
    }
    None
}

/// Kotak halaman yang terlihat (CropBox irisan MediaBox; fallback MediaBox) di user space.
fn visible_box(doc: &Document, page_id: ObjectId) -> [f32; 4] {
    let media = get_inherited(doc, page_id, b"MediaBox")
        .and_then(|o| rect_from_obj(&o))
        .map(|r| {
            [
                r[0].min(r[2]),
                r[1].min(r[3]),
                r[0].max(r[2]),
                r[1].max(r[3]),
            ]
        })
        .unwrap_or([0.0, 0.0, 595.0, 842.0]);
    if let Some(c) = get_inherited(doc, page_id, b"CropBox").and_then(|o| rect_from_obj(&o)) {
        let cx0 = c[0].min(c[2]).max(media[0]);
        let cy0 = c[1].min(c[3]).max(media[1]);
        let cx1 = c[0].max(c[2]).min(media[2]);
        let cy1 = c[1].max(c[3]).min(media[3]);
        if cx1 - cx0 > 1.0 && cy1 - cy0 > 1.0 {
            return [cx0, cy0, cx1, cy1];
        }
    }
    media
}

fn page_rotation(doc: &Document, page_id: ObjectId) -> u16 {
    let raw = get_inherited(doc, page_id, b"Rotate")
        .and_then(|o| o.as_i64().ok())
        .unwrap_or(0) as i32;
    norm_rotation(raw)
}

/// Metadata geometri satu halaman sumber (untuk editor).
#[derive(Clone, Debug)]
pub struct PageGeomInfo {
    pub source_page: u32,
    /// Rotasi asli `/Rotate` (0/90/180/270).
    pub rotation: u16,
    pub box_x: f32,
    pub box_y: f32,
    /// Ukuran kotak terlihat dalam user space (belum diputar).
    pub width: f32,
    pub height: f32,
}

/// Baca metadata halaman sumber tanpa mengubah dokumen.
pub fn inspect_document(path: &Path) -> Result<Vec<PageGeomInfo>, String> {
    let doc = load_doc(path)?;
    let pages = doc.get_pages();
    if pages.is_empty() {
        return Err("Dokumen tidak memiliki halaman.".into());
    }
    let mut out = Vec::with_capacity(pages.len());
    for (num, pid) in pages {
        let b = visible_box(&doc, pid);
        let w = b[2] - b[0];
        let h = b[3] - b[1];
        if w <= 1.0 || h <= 1.0 {
            return Err(format!("Halaman {num} memiliki ukuran tidak valid."));
        }
        out.push(PageGeomInfo {
            source_page: num,
            rotation: page_rotation(&doc, pid),
            box_x: b[0],
            box_y: b[1],
            width: w,
            height: h,
        });
    }
    Ok(out)
}

// ---------- ekstraksi teks lama (PDFium) ----------

#[derive(Clone, Debug)]
pub struct TextSegmentInfo {
    /// Rect dalam ruang user halaman relatif pojok kiri-bawah kotak terlihat: [x0, y0, x1, y1].
    pub rect: [f32; 4],
    pub text: String,
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub serif: bool,
    pub mono: bool,
    pub color: [u8; 3],
}

/// Ekstrak segmen teks dari halaman sumber memakai PDFium.
/// Mengembalikan satu daftar per halaman sesuai `metas`.
pub fn extract_source_segments(
    path: &Path,
    metas: &[PageGeomInfo],
) -> Result<Vec<Vec<TextSegmentInfo>>, String> {
    crate::render::with_pdfium(|pdfium| {
        let doc = pdfium
            .load_pdf_from_file(path, None)
            .map_err(|e| format!("Gagal membuka PDF di PDFium: {e}"))?;
        let pages = doc.pages();
        if pages.len() as usize != metas.len() {
            return Err("Jumlah halaman PDFium tidak cocok dengan metadata.".into());
        }
        let mut all = Vec::with_capacity(metas.len());
        for (i, meta) in metas.iter().enumerate() {
            let page = pages
                .get(i as u16)
                .map_err(|e| format!("Halaman {}: {e}", i + 1))?;
            let mut segs = Vec::new();
            if let Ok(text) = page.text() {
                for seg in text.segments().iter() {
                    let raw = seg.text();
                    if raw.trim().is_empty() {
                        continue;
                    }
                    let b = seg.bounds();
                    // PDFium mengembalikan koordinat ruang user absolut (relatif MediaBox,
                    // origin kiri-bawah, tidak terpengaruh /Rotate). Normalkan ke pojok
                    // kiri-bawah kotak halaman terlihat (CropBox) agar cocok dengan
                    // `inspect_document` dan transformasi tampilan.
                    let mut rect = [
                        b.left().value - meta.box_x,
                        b.bottom().value - meta.box_y,
                        b.right().value - meta.box_x,
                        b.top().value - meta.box_y,
                    ];
                    let mut size = (rect[3] - rect[1]) * 0.86;
                    let mut bold = false;
                    let mut italic = false;
                    let mut serif = false;
                    let mut mono = false;
                    let mut color = [27u8, 31, 36];
                    if let Ok(chars) = seg.chars() {
                        if let Some(ch) = chars.iter().find(|c| c.unicode_char().is_some()) {
                            let fs = ch.scaled_font_size().value;
                            if fs > 1.0 {
                                size = fs;
                            }
                            bold = ch.font_is_bold_reenforced()
                                || ch
                                    .font_weight()
                                    .map(|w| {
                                        use pdfium_render::prelude::PdfFontWeight::*;
                                        matches!(
                                            w,
                                            Weight600
                                                | Weight700Bold
                                                | Weight800
                                                | Weight900
                                                | Custom(_)
                                        )
                                    })
                                    .unwrap_or(false);
                            italic = ch.font_is_italic();
                            serif = ch.font_is_serif();
                            mono = ch.font_is_fixed_pitch();
                            if let Ok(c) = ch.fill_color() {
                                color = [c.red(), c.green(), c.blue()];
                            }
                            // PDFium membungkus teks yang digambar miring/terbalik
                            // (mis. halaman /Rotate 90) menjadi kotak selebar satu glyph.
                            // Pakai gabungan kotak ketat semua glyph agar kotak pengganti
                            // tetap memanjang searah tulisan di tampilan.
                            let (mut l, mut bt, mut r, mut t) = (
                                f32::INFINITY,
                                f32::INFINITY,
                                f32::NEG_INFINITY,
                                f32::NEG_INFINITY,
                            );
                            let mut n = 0usize;
                            for c in chars.iter() {
                                if let Ok(cb) = c.tight_bounds() {
                                    l = l.min(cb.left().value);
                                    r = r.max(cb.right().value);
                                    bt = bt.min(cb.bottom().value);
                                    t = t.max(cb.top().value);
                                    n += 1;
                                }
                            }
                            if n > 0 && r - l > 0.5 && t - bt > 0.5 {
                                rect = [
                                    l - meta.box_x,
                                    bt - meta.box_y,
                                    r - meta.box_x,
                                    t - meta.box_y,
                                ];
                            }
                        }
                    }
                    segs.push(TextSegmentInfo {
                        rect,
                        text: raw,
                        size: size.clamp(5.0, 200.0),
                        bold,
                        italic,
                        serif,
                        mono,
                        color,
                    });
                }
            }
            all.push(segs);
        }
        Ok(all)
    })
}

// ---------- ekspor ----------

fn display_to_user_cm(uw: f32, uh: f32, rotation: u16) -> String {
    let (w, h) = (pdf_num(uw), pdf_num(uh));
    match norm_rotation(rotation as i32) {
        0 => format!("1 0 0 -1 0 {h} cm\n"),
        90 => "0 1 1 0 0 0 cm\n".to_string(),
        180 => format!("-1 0 0 1 {w} 0 cm\n"),
        270 => format!("0 -1 -1 0 {w} {h} cm\n"),
        _ => format!("1 0 0 -1 0 {h} cm\n"),
    }
}

fn ellipse_path(rx: f32, ry: f32) -> String {
    let k = 0.552_284_8_f32;
    let (cx, cy) = (k * rx, k * ry);
    format!(
        "{} 0 m\n{} {} {} {} 0 {} c\n{} {} {} {} {} 0 c\n{} {} {} {} 0 {} c\n{} {} {} {} {} 0 c\nh\n",
        pdf_num(rx),
        pdf_num(rx),
        pdf_num(cy),
        pdf_num(cx),
        pdf_num(ry),
        pdf_num(ry),
        pdf_num(-cx),
        pdf_num(ry),
        pdf_num(-rx),
        pdf_num(cy),
        pdf_num(-rx),
        pdf_num(-rx),
        pdf_num(-cy),
        pdf_num(-cx),
        pdf_num(-ry),
        pdf_num(-ry),
        pdf_num(cx),
        pdf_num(-ry),
        pdf_num(rx),
        pdf_num(-cy),
        pdf_num(rx),
    )
}

fn shape_paint_op(fill: bool, stroke: bool) -> &'static str {
    match (fill, stroke) {
        (true, true) => "B",
        (true, false) => "f",
        (false, true) => "S",
        (false, false) => "n",
    }
}

fn shape_ops(content: &mut String, shape: &ShapeContent, geom: &Geom) {
    let (w, h) = (geom.w.max(1.0), geom.h.max(1.0));
    let has_fill =
        shape.fill.is_some() && matches!(shape.kind, ShapeKind::Rect | ShapeKind::Ellipse);
    let has_stroke = shape.stroke.is_some() && shape.stroke_width > 0.0;
    if !has_fill && !has_stroke {
        return;
    }
    if let Some(fill) = shape.fill {
        if matches!(shape.kind, ShapeKind::Rect | ShapeKind::Ellipse) {
            content.push_str(&rgb_ops(fill, false));
        }
    }
    if let Some(stroke) = shape.stroke {
        if has_stroke {
            content.push_str(&rgb_ops(stroke, true));
            content.push_str(&format!(
                "{} w 1 J 1 j\n",
                pdf_num(shape.stroke_width.clamp(0.2, 200.0))
            ));
        }
    }
    match shape.kind {
        ShapeKind::Rect => {
            content.push_str(&format!(
                "{} {} {} {} re {}\n",
                pdf_num(-w / 2.0),
                pdf_num(-h / 2.0),
                pdf_num(w),
                pdf_num(h),
                shape_paint_op(has_fill, has_stroke)
            ));
        }
        ShapeKind::Ellipse => {
            content.push_str(&ellipse_path(w / 2.0, h / 2.0));
            content.push_str(shape_paint_op(has_fill, has_stroke));
            content.push('\n');
        }
        ShapeKind::Line | ShapeKind::Arrow => {
            let Some(stroke) = shape.stroke else {
                return;
            };
            let (sx, sy) = (-w / 2.0, -h / 2.0);
            let (ex, ey) = (w / 2.0, h / 2.0);
            let (dx, dy) = (ex - sx, ey - sy);
            let len = (dx * dx + dy * dy).sqrt().max(0.001);
            let (ux, uy) = (dx / len, dy / len);
            if shape.kind == ShapeKind::Line {
                content.push_str(&format!(
                    "{} {} m {} {} l S\n",
                    pdf_num(sx),
                    pdf_num(sy),
                    pdf_num(ex),
                    pdf_num(ey)
                ));
            } else {
                let head = (len * 0.35)
                    .min((shape.stroke_width * 4.0).max(8.0))
                    .min(len * 0.8);
                let bx = ex - ux * head;
                let by = ey - uy * head;
                let px = -uy;
                let py = ux;
                let hw = head * 0.45;
                content.push_str(&format!(
                    "{} {} m {} {} l S\n",
                    pdf_num(sx),
                    pdf_num(sy),
                    pdf_num(bx),
                    pdf_num(by)
                ));
                content.push_str(&rgb_ops(stroke, false));
                content.push_str(&format!(
                    "{} {} m {} {} l {} {} l h f\n",
                    pdf_num(ex),
                    pdf_num(ey),
                    pdf_num(bx + px * hw),
                    pdf_num(by + py * hw),
                    pdf_num(bx - px * hw),
                    pdf_num(by - py * hw)
                ));
            }
        }
    }
}

struct Counter {
    font: u32,
    gs: u32,
    img: u32,
}

fn overlay_to_content(
    doc: &mut Document,
    res: &mut Dictionary,
    content: &mut String,
    overlay: &Overlay,
    page_no: u32,
    total: u32,
    today: &str,
    counter: &mut Counter,
) -> Result<(), String> {
    let g = &overlay.geom;
    // Teks kosong tidak menghasilkan apa pun; validasi dilakukan sebelum ekspor.
    let alpha = overlay.opacity.clamp(0.02, 1.0);
    let gs_name = if alpha < 0.999 {
        let name = format!("PSEdG{}", counter.gs);
        counter.gs += 1;
        add_gs_resource(doc, res, &name, alpha);
        Some(name)
    } else {
        None
    };
    let c = g.rot.to_radians().cos();
    let s = g.rot.to_radians().sin();
    content.push_str("q\n");
    if let Some(gs) = &gs_name {
        content.push_str(&format!("/{gs} gs\n"));
    }
    content.push_str(&format!(
        "{} {} {} {} {} {} cm\n",
        pdf_num(c),
        pdf_num(s),
        pdf_num(-s),
        pdf_num(c),
        pdf_num(g.cx),
        pdf_num(g.cy)
    ));
    match &overlay.kind {
        OverlayKind::Text(t) => {
            let key = format!("PSEdF{}", counter.font);
            counter.font += 1;
            add_font_resource(doc, res, &key, t.font.base14_name(t.bold, t.italic))?;
            let resolved = if t.page_tokens {
                resolve_tokens(&t.text, page_no, total, today)
            } else {
                t.text.clone()
            };
            let tc = TextContent {
                align: t.align,
                ..t.clone()
            };
            text_ops(content, &key, &resolved, &tc, g, t.size, t.color);
        }
        OverlayKind::Replace(r) => {
            // Latar penutup teks lama.
            content.push_str(&rgb_ops(r.bg, false));
            content.push_str(&format!(
                "{} {} {} {} re f\n",
                pdf_num(-g.w / 2.0),
                pdf_num(-g.h / 2.0),
                pdf_num(g.w),
                pdf_num(g.h)
            ));
            let key = format!("PSEdF{}", counter.font);
            counter.font += 1;
            add_font_resource(doc, res, &key, r.font.base14_name(r.bold, r.italic))?;
            let tc = TextContent {
                text: r.text.clone(),
                font: r.font,
                size: r.size,
                color: r.color,
                bold: r.bold,
                italic: r.italic,
                align: r.align,
                page_tokens: false,
                underline: r.underline,
                superscript: r.superscript,
                subscript: r.subscript,
                line_spacing: r.line_spacing,
                tracking: r.tracking,
                h_scale: r.h_scale,
                list: r.list,
            };
            text_ops(content, &key, &r.text, &tc, g, r.size, r.color);
        }
        OverlayKind::Image(img) => {
            let image = image::open(&img.path)
                .map_err(|e| format!("Gagal membaca gambar '{}': {e}", img.path.display()))?;
            let key = format!("PSEdI{}", counter.img);
            counter.img += 1;
            add_image_xobject(doc, res, &key, &image)?;
            // Unit square -> kotak overlay (y tampilan ke bawah). Balik H/V
            // dilakukan dengan membalik sumbu u/v pada matriks.
            let (a, e) = if img.flip_h {
                (-g.w, g.w / 2.0)
            } else {
                (g.w, -g.w / 2.0)
            };
            let (d, f) = if img.flip_v {
                (g.h, -g.h / 2.0)
            } else {
                (-g.h, g.h / 2.0)
            };
            content.push_str(&format!(
                "q {} 0 0 {} {} {} cm /{} Do Q\n",
                pdf_num(a),
                pdf_num(d),
                pdf_num(e),
                pdf_num(f),
                key
            ));
        }
        OverlayKind::Shape(shape) => shape_ops(content, shape, g),
        OverlayKind::Link(_) => {}
    }
    content.push_str("Q\n");
    Ok(())
}

fn append_annotation(doc: &mut Document, page_id: ObjectId, annot: Object) -> Result<(), String> {
    let mut arr = doc
        .get_dictionary(page_id)
        .ok()
        .and_then(|d| d.get(b"Annots").ok())
        .and_then(|o| match o {
            Object::Array(a) => Some(a.clone()),
            Object::Reference(id) => doc
                .get_object(*id)
                .ok()
                .and_then(|o| o.as_array().ok())
                .cloned(),
            _ => None,
        })
        .unwrap_or_default();
    arr.push(annot);
    let page = doc
        .get_object_mut(page_id)
        .and_then(Object::as_dict_mut)
        .map_err(|e| format!("Halaman target tidak valid: {e}"))?;
    page.set("Annots", Object::Array(arr));
    Ok(())
}

fn union_rect(points: &[(f32, f32)]) -> [f32; 4] {
    let minx = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
    let maxx = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
    let miny = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let maxy = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
    [minx, miny, maxx, maxy]
}

fn link_annotation(
    doc: &mut Document,
    page_id: ObjectId,
    overlay: &Overlay,
    link: &LinkContent,
    page_ids: &[ObjectId],
    box_origin: (f32, f32),
    uw: f32,
    uh: f32,
    rotation: u16,
) -> Result<(), String> {
    let pts: Vec<(f32, f32)> = overlay
        .geom
        .corners()
        .iter()
        .map(|&(dx, dy)| {
            let (ux, uy) = display_point_to_user(dx, dy, uw, uh, rotation);
            (ux + box_origin.0, uy + box_origin.1)
        })
        .collect();
    let r = union_rect(&pts);
    let rect = vec![
        Object::Real(r[0]),
        Object::Real(r[1]),
        Object::Real(r[2]),
        Object::Real(r[3]),
    ];
    let border: Vec<Object> = if link.border {
        vec![0.into(), 0.into(), 1.into()]
    } else {
        vec![0.into(), 0.into(), 0.into()]
    };
    let mut annot = dictionary! {
        "Type" => "Annot",
        "Subtype" => "Link",
        "Rect" => Object::Array(rect),
        "Border" => border,
        "F" => 4,
    };
    if link.border {
        annot.set(
            "C",
            Object::Array(vec![0.into(), 0.into(), 1.into()]),
        );
    }
    match &link.target {
        LinkTarget::Uri(uri) => {
            let u = uri.trim();
            if u.is_empty() {
                return Err("Tautan URI tidak boleh kosong.".into());
            }
            annot.set(
                "A",
                Object::Dictionary(dictionary! {
                    "S" => "URI",
                    "URI" => Object::String(pdf_uri_bytes(u), StringFormat::Literal),
                }),
            );
        }
        LinkTarget::Page(n) => {
            if *n == 0 || *n as usize > page_ids.len() {
                return Err(format!(
                    "Halaman tujuan tautan ({n}) di luar jumlah halaman hasil ({}).",
                    page_ids.len()
                ));
            }
            let target = page_ids[(*n - 1) as usize];
            annot.set(
                "Dest",
                Object::Array(vec![
                    Object::Reference(target),
                    Object::Name(b"Fit".to_vec()),
                ]),
            );
        }
    }
    append_annotation(doc, page_id, Object::Dictionary(annot))
}

/// Ekspor rencana edit ke PDF baru. Halaman sumber disalin sesuai urutan/duplikasi,
/// rotasi tambahan diterapkan ke `/Rotate`, overlay digambar, tautan ditambahkan sebagai anotasi.
pub fn export_edit_plan(input: &Path, out: &Path, plan: &EditPlan) -> Result<String, String> {
    if plan.pages.is_empty() {
        return Err("Dokumen tidak memiliki halaman untuk disimpan.".into());
    }
    let src_doc = load_doc(input)?;
    let src_total = src_doc.get_pages().len() as u32;
    for (i, p) in plan.pages.iter().enumerate() {
        if p.source_page == 0 || p.source_page > src_total {
            return Err(format!(
                "Halaman sumber {} tidak ditemukan (halaman {}-{}) pada halaman keluaran {}.",
                p.source_page,
                1,
                src_total,
                i + 1
            ));
        }
    }
    // Validasi awal overlay teks/tautan agar tidak menulis file setengah jadi.
    let total_out = plan.pages.len() as u32;
    for (pi, p) in plan.pages.iter().enumerate() {
        let pno = pi as u32 + 1;
        for o in &p.overlays {
            match &o.kind {
                OverlayKind::Text(t) => {
                    if t.text.trim().is_empty() {
                        return Err(format!("Teks pada halaman {pno} masih kosong."));
                    }
                    if !(t.size >= 4.0 && t.size <= 400.0) {
                        return Err(format!("Ukuran teks halaman {pno} tidak valid."));
                    }
                }
                OverlayKind::Replace(r) => {
                    if r.text.trim().is_empty() {
                        return Err(format!(
                            "Teks pengganti pada halaman {pno} masih kosong. Hapus kotak jika ingin mengosongkan area."
                        ));
                    }
                }
                OverlayKind::Image(img) => {
                    if !img.path.is_file() {
                        return Err(format!(
                            "Gambar untuk halaman {pno} tidak ditemukan: {}",
                            img.path.display()
                        ));
                    }
                }
                OverlayKind::Link(l) => match &l.target {
                    LinkTarget::Uri(u) if u.trim().is_empty() => {
                        return Err(format!("Tautan pada halaman {pno} belum memiliki URI."));
                    }
                    LinkTarget::Page(n) if *n == 0 || *n > total_out => {
                        return Err(format!(
                            "Halaman tujuan tautan di halaman {pno} di luar rentang 1-{total_out}."
                        ));
                    }
                    _ => {}
                },
                OverlayKind::Shape(_) => {}
            }
        }
    }

    let order: Vec<u32> = plan.pages.iter().map(|p| p.source_page).collect();
    let mut doc = pdf_ops::assemble(vec![(src_doc, order)])?;
    if doc.get_pages().len() != plan.pages.len() {
        return Err("Jumlah halaman hasil tidak cocok dengan rencana edit.".into());
    }
    let page_ids: Vec<ObjectId> = {
        let map = doc.get_pages();
        (1..=total_out)
            .map(|n| map.get(&n).copied())
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| "Peta halaman hasil tidak lengkap.".to_string())?
    };
    let today = today_string();
    let mut counter = Counter {
        font: 0,
        gs: 0,
        img: 0,
    };
    let mut total_overlays = 0usize;
    let mut total_links = 0usize;
    let mut page_shapes = Vec::with_capacity(plan.pages.len());

    for (idx, page_plan) in plan.pages.iter().enumerate() {
        let pid = page_ids[idx];
        let box_rect = visible_box(&doc, pid);
        let orig_rot = page_rotation(&doc, pid);
        let final_rot = norm_rotation(orig_rot as i32 + page_plan.rotation as i32);
        // /Rotate = final_rot (orig + delta) agar konten asli ikut terputar; overlay
        // dipetakan display->user memakai final_rot yang sama sehingga setelah viewer
        // menerapkan /Rotate hasilnya tepat di posisi tampilan akhir (terverifikasi
        // lewat render PDFium untuk delta 90/180/270).
        {
            let page = doc
                .get_object_mut(pid)
                .and_then(Object::as_dict_mut)
                .map_err(|e| format!("Halaman {} tidak valid: {e}", idx + 1))?;
            page.set("Rotate", final_rot as i64);
        }
        let (bx0, by0, bx1, by1) = (box_rect[0], box_rect[1], box_rect[2], box_rect[3]);
        let (uw, uh) = (bx1 - bx0, by1 - by0);
        if uw <= 1.0 || uh <= 1.0 {
            return Err(format!("Ukuran halaman {} tidak valid.", idx + 1));
        }
        let (dw, dh) = display_size(uw, uh, final_rot);
        let mut res = effective_resources(&doc, pid);
        let mut content = String::new();
        // Transformasi global: koordinat tampilan (relatif pojok kiri-atas kotak) ->
        // koordinat user PDF (relatif pojok kiri-bawah kotak), lalu geser ke posisi kotak.
        let _ = (dw, dh);
        content.push_str("q\n");
        content.push_str(&format!("1 0 0 1 {} {} cm\n", pdf_num(bx0), pdf_num(by0)));
        content.push_str(&display_to_user_cm(uw, uh, final_rot));
        let mut page_links = Vec::new();
        for overlay in &page_plan.overlays {
            total_overlays += 1;
            if let OverlayKind::Link(l) = &overlay.kind {
                total_links += 1;
                page_links.push((overlay, l));
            } else {
                overlay_to_content(
                    &mut doc,
                    &mut res,
                    &mut content,
                    overlay,
                    idx as u32 + 1,
                    total_out,
                    &today,
                    &mut counter,
                )?;
            }
        }
        content.push_str("Q\n");
        set_page_resources(&mut doc, pid, res);
        let has_drawn = page_plan
            .overlays
            .iter()
            .any(|o| !matches!(o.kind, OverlayKind::Link(_)));
        if has_drawn {
            doc.add_page_contents(pid, content.into_bytes())
                .map_err(|e| format!("Gagal menambah konten halaman {}: {e}", idx + 1))?;
        }
        for (overlay, link) in page_links {
            link_annotation(
                &mut doc,
                pid,
                overlay,
                link,
                &page_ids,
                (bx0, by0),
                uw,
                uh,
                final_rot,
            )?;
        }
        page_shapes.push((uw, uh, final_rot, (dw, dh)));
    }

    let mut msg = save_doc(doc, out)?;
    msg.push_str(&format!(
        "\nEdit PDF: {} halaman, {} overlay, {} tautan. Teks lama di bawah kotak pengganti tidak dihapus (bukan redaksi).",
        total_out, total_overlays, total_links
    ));
    Ok(msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{dictionary, Document, Stream};

    fn tmp_dir(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("pdfstudio_edit_{}_{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Dokumen uji: 2 halaman 300x400, teks "Hello" di (50,300), kotak biru di (10,20)-(110,100).
    fn sample_pdf(dir: &Path, rotate: i64, crop: Option<[i64; 4]>) -> PathBuf {
        let path = dir.join("sample.pdf");
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let mut kids = Vec::new();
        for i in 0..2 {
            let content = format!(
                "BT /F1 20 Tf 50 300 Td (Hello {}) Tj ET\n0 0 1 RG 2 w 10 20 100 80 re S\n",
                i + 1
            );
            let content_id = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
            let font_id = doc.add_object(dictionary! {
                "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica"
            });
            let mut page = dictionary! {
                "Type" => "Page", "Parent" => pages_id,
                "MediaBox" => vec![0.into(), 0.into(), 300.into(), 400.into()],
                "Resources" => dictionary! {"Font" => dictionary! {"F1" => font_id}},
                "Contents" => content_id,
            };
            if rotate != 0 {
                page.set("Rotate", rotate);
            }
            if let Some(c) = crop {
                page.set(
                    "CropBox",
                    vec![c[0].into(), c[1].into(), c[2].into(), c[3].into()],
                );
            }
            let pid = doc.add_object(page);
            kids.push(Object::Reference(pid));
        }
        let count = kids.len() as i64;
        let pages_obj = dictionary! {"Type" => "Pages", "Kids" => kids, "Count" => count};
        doc.objects.insert(pages_id, Object::Dictionary(pages_obj));
        let cat = doc.add_object(dictionary! {"Type" => "Catalog", "Pages" => pages_id});
        doc.trailer.set("Root", cat);
        doc.save(&path).unwrap();
        path
    }

    #[test]
    fn rotation_and_coordinate_helpers_roundtrip() {
        let (uw, uh) = (300.0, 400.0);
        for r in [0u16, 90, 180, 270] {
            let (dw, dh) = display_size(uw, uh, r);
            assert_eq!(dw, if r == 90 || r == 270 { 400.0 } else { 300.0 });
            assert_eq!(dh, if r == 90 || r == 270 { 300.0 } else { 400.0 });
            for (ux, uy) in [(0.0, 0.0), (50.0, 300.0), (299.0, 1.0), (123.0, 234.0)] {
                let (dx, dy) = user_point_to_display(ux, uy, uw, uh, r);
                assert!(dx >= -0.01 && dx <= dw + 0.01 && dy >= -0.01 && dy <= dh + 0.01);
                let (ux2, uy2) = display_point_to_user(dx, dy, uw, uh, r);
                assert!(
                    (ux - ux2).abs() < 0.001 && (uy - uy2).abs() < 0.001,
                    "r={r}"
                );
            }
        }
        // /Rotate 90: kotak user (10,20)-(110,100) muncul di tampilan x 20..100, y 10..110.
        let d = user_rect_to_display(10.0, 20.0, 110.0, 100.0, 300.0, 400.0, 90);
        assert!(
            (d[0] - 20.0).abs() < 0.01 && (d[2] - 100.0).abs() < 0.01,
            "{d:?}"
        );
        assert!(
            (d[1] - 10.0).abs() < 0.01 && (d[3] - 110.0).abs() < 0.01,
            "{d:?}"
        );
        // /Rotate 180: kotak user (10,20)-(110,100) -> tampilan x 190..290, y 20..100.
        let d = user_rect_to_display(10.0, 20.0, 110.0, 100.0, 300.0, 400.0, 180);
        assert!(
            (d[0] - 190.0).abs() < 0.01 && (d[2] - 290.0).abs() < 0.01,
            "{d:?}"
        );
        assert!(
            (d[1] - 20.0).abs() < 0.01 && (d[3] - 100.0).abs() < 0.01,
            "{d:?}"
        );
        // /Rotate 270: kotak user -> tampilan x 300..380, y 190..290.
        let d = user_rect_to_display(10.0, 20.0, 110.0, 100.0, 300.0, 400.0, 270);
        assert!(
            (d[0] - 300.0).abs() < 0.01 && (d[2] - 380.0).abs() < 0.01,
            "{d:?}"
        );
        assert!(
            (d[1] - 190.0).abs() < 0.01 && (d[3] - 290.0).abs() < 0.01,
            "{d:?}"
        );
        // Rect 90: x 20..100, y 10..110 (sesuai piksel probe PDFium).
    }

    #[test]
    fn overlay_rotates_attached_to_page() {
        let mut o = Overlay {
            geom: Geom::from_xy(10.0, 20.0, 40.0, 10.0),
            opacity: 1.0,
            kind: OverlayKind::Shape(ShapeContent {
                kind: ShapeKind::Rect,
                fill: Some([255, 0, 0]),
                stroke: None,
                stroke_width: 0.0,
            }),
        };
        rotate_overlay_for_page(&mut o, 300.0, 400.0, 90);
        // pusat (30,25) -> (400-25, 30) = (375,30) pada halaman 400x300
        assert!((o.geom.cx - 375.0).abs() < 0.001 && (o.geom.cy - 30.0).abs() < 0.001);
        assert_eq!(o.geom.rot, 90.0);
        rotate_overlay_for_page(&mut o, 400.0, 300.0, 270);
        // kembali ke posisi & orientasi semula
        assert!((o.geom.cx - 30.0).abs() < 0.001 && (o.geom.cy - 25.0).abs() < 0.001);
        assert_eq!(o.geom.rot, 0.0);
    }

    #[test]
    fn tokens_and_wrapping() {
        assert_eq!(
            resolve_tokens("Hal {page}/{pages} - {date}", 2, 5, "2026-12-26"),
            "Hal 2/5 - 2026-12-26"
        );
        assert_eq!(resolve_tokens("Halaman {page}", 1, 3, "x"), "Halaman 1");
        let lines = wrap_text_lines("satu dua tiga empat lima", 90.0, 10.0);
        assert!(lines.len() >= 2, "{lines:?}");
        assert_eq!(
            lines.join(" ").split_whitespace().collect::<Vec<_>>(),
            vec!["satu", "dua", "tiga", "empat", "lima"]
        );
        assert_eq!(
            wrap_text_lines("a\n\nb", 200.0, 10.0),
            vec!["a".to_string(), "".to_string(), "b".to_string()]
        );
        assert!(text_box_height("a\nb\nc", 100.0, 10.0) > text_box_height("a", 100.0, 10.0));
        assert_eq!(PdfFont::Serif.base14_name(true, true), "Times-BoldItalic");
        assert_eq!(pdf_literal("a(b)\\c"), "(a\\(b\\)\\\\c)");
    }

    #[test]
    fn export_text_shapes_links_and_page_ops() {
        let dir = tmp_dir("export");
        let input = sample_pdf(&dir, 0, None);
        let out = dir.join("out.pdf");
        let png = dir.join("red.png");
        let mut img = RgbImage::new(20, 10);
        for p in img.pixels_mut() {
            *p = image::Rgb([220, 30, 30]);
        }
        DynamicImage::ImageRgb8(img).save(&png).unwrap();
        let plan = EditPlan {
            pages: vec![
                PagePlan {
                    source_page: 2,
                    rotation: 90,
                    overlays: vec![
                        Overlay {
                            geom: Geom::from_xy(30.0, 30.0, 180.0, 40.0),
                            opacity: 1.0,
                            kind: OverlayKind::Text({
                                let mut tc = TextContent::new("Judul Baru");
                                tc.superscript = false;
                                tc.subscript = false;
                                tc
                            }),
                        },
                        Overlay {
                            geom: Geom::from_xy(30.0, 90.0, 120.0, 30.0),
                            opacity: 1.0,
                            kind: OverlayKind::Replace({
                                let mut r = ReplaceContent::new("Ganti");
                                r.size = 20.0;
                                r
                            }),
                        },
                        Overlay {
                            geom: Geom::from_xy(40.0, 150.0, 80.0, 40.0),
                            opacity: 1.0,
                            kind: OverlayKind::Image(ImageContent::new(png.clone())),
                        },
                        Overlay {
                            geom: Geom::from_xy(20.0, 220.0, 90.0, 50.0),
                            opacity: 1.0,
                            kind: OverlayKind::Shape(ShapeContent {
                                kind: ShapeKind::Rect,
                                fill: Some([0, 200, 0]),
                                stroke: Some([0, 0, 0]),
                                stroke_width: 2.0,
                            }),
                        },
                        Overlay {
                            geom: Geom::from_xy(30.0, 290.0, 120.0, 24.0),
                            opacity: 1.0,
                            kind: OverlayKind::Link(LinkContent::new(LinkTarget::Uri(
                                "https://example.com/a(b)".into(),
                            ))),
                        },
                        Overlay {
                            geom: Geom::from_xy(30.0, 330.0, 100.0, 24.0),
                            opacity: 1.0,
                            kind: OverlayKind::Link(LinkContent::new(LinkTarget::Page(1))),
                        },
                    ],
                },
                PagePlan {
                    source_page: 1,
                    rotation: 0,
                    overlays: vec![],
                },
                PagePlan {
                    source_page: 2,
                    rotation: 0,
                    overlays: vec![Overlay {
                        geom: Geom::from_xy(100.0, 80.0, 120.0, 20.0),
                        opacity: 1.0,
                        kind: OverlayKind::Text({
                            let mut t = TextContent::new("Hal {page}/{pages}");
                            t.page_tokens = true;
                            t.size = 10.0;
                            t.superscript = false;
                            t.subscript = false;
                            t
                        }),
                    }],
                },
            ],
        };
        let msg = export_edit_plan(&input, &out, &plan).unwrap();
        assert!(msg.contains("3 halaman"), "{msg}");
        let doc = Document::load(&out).unwrap();
        let pages = doc.get_pages();
        assert_eq!(pages.len(), 3);
        // halaman 1 adalah sumber halaman 2 yang diputar +90 -> Rotate 90
        let rot1 = doc
            .get_dictionary(pages[&1])
            .unwrap()
            .get(b"Rotate")
            .unwrap()
            .as_i64()
            .unwrap();
        assert_eq!(rot1, 90);
        // Teks sumber halaman 2 ada di halaman 1 & 3; halaman 2 sumber halaman 1.
        let txt1 = doc.extract_text(&[1]).unwrap();
        let txt2 = doc.extract_text(&[2]).unwrap();
        let txt3 = doc.extract_text(&[3]).unwrap();
        assert!(txt1.contains("Hello 2") && txt1.contains("Judul Baru") && txt1.contains("Ganti"));
        assert!(txt2.contains("Hello 1") && !txt2.contains("Judul Baru"));
        assert!(txt3.contains("Hello 2") && txt3.contains("Hal 3/3"));
        // Anotasi tautan di halaman 1: URI + internal Dest ke halaman 1 hasil.
        let annots = doc
            .get_dictionary(pages[&1])
            .unwrap()
            .get(b"Annots")
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(annots.len(), 2);
        let a0 = annots[0].as_dict().unwrap();
        assert_eq!(a0.get(b"Subtype").unwrap().as_name().unwrap(), b"Link");
        let action = a0.get(b"A").unwrap().as_dict().unwrap();
        assert_eq!(action.get(b"S").unwrap().as_name().unwrap(), b"URI");
        assert_eq!(
            String::from_utf8_lossy(action.get(b"URI").unwrap().as_str().unwrap()),
            "https://example.com/a%28b%29"
        );
        let a1 = annots[1].as_dict().unwrap();
        let dest = a1.get(b"Dest").unwrap().as_array().unwrap();
        assert_eq!(dest[0].as_reference().unwrap(), pages[&1]);
    }

    #[test]
    fn export_renders_overlay_at_rotated_display_position() {
        // Validasi empiris: teks/objek yang digambar lewat transformasi tampilan muncul
        // di posisi yang benar saat halaman ber-/Rotate 90.
        let dir = tmp_dir("render_rot");
        let input = sample_pdf(&dir, 90, None);
        let out = dir.join("rot_out.pdf");
        let plan = EditPlan {
            pages: vec![PagePlan {
                source_page: 1,
                rotation: 0,
                overlays: vec![Overlay {
                    // Pada halaman tampilan 400x300 (hasil /Rotate 90), kotak merah di kiri-atas.
                    geom: Geom::from_xy(20.0, 20.0, 80.0, 40.0),
                    opacity: 1.0,
                    kind: OverlayKind::Shape(ShapeContent {
                        kind: ShapeKind::Rect,
                        fill: Some([255, 0, 0]),
                        stroke: None,
                        stroke_width: 0.0,
                    }),
                }],
            }],
        };
        export_edit_plan(&input, &out, &plan).unwrap();
        crate::render::with_pdfium(|pdfium| {
            let doc = pdfium.load_pdf_from_file(&out, None).unwrap();
            let page = doc.pages().get(0).unwrap();
            let (pw, ph) = (page.width().value, page.height().value);
            assert!(
                (pw - 400.0).abs() < 1.0 && (ph - 300.0).abs() < 1.0,
                "{pw}x{ph}"
            );
            let bmp = page
                .render_with_config(
                    &pdfium_render::prelude::PdfRenderConfig::new().set_target_width(400),
                )
                .unwrap();
            let im = bmp.as_image().to_rgba8();
            let sx = im.width() as f32 / 400.0;
            let sy = im.height() as f32 / 300.0;
            let px = ((20.0 + 40.0) * sx) as u32;
            let py = ((20.0 + 20.0) * sy) as u32;
            let p = im.get_pixel(px, py);
            assert!(
                p[0] > 200 && p[1] < 80 && p[2] < 80,
                "piksel tengah kotak merah harus merah, dapat {p:?} di {px},{py} ({sx}x{sy})"
            );
            // luar kotak tidak merah
            let q = im.get_pixel(((150.0) * sx) as u32, ((150.0) * sy) as u32);
            assert!(!(q[0] > 200 && q[1] < 80 && q[2] < 80), "{q:?}");
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn export_rejects_invalid_plans() {
        let dir = tmp_dir("invalid");
        let input = sample_pdf(&dir, 0, None);
        let out = dir.join("x.pdf");
        let empty = EditPlan { pages: vec![] };
        assert!(export_edit_plan(&input, &out, &empty).is_err());
        let bad_page = EditPlan {
            pages: vec![PagePlan {
                source_page: 9,
                rotation: 0,
                overlays: vec![],
            }],
        };
        assert!(export_edit_plan(&input, &out, &bad_page).is_err());
        let empty_text = EditPlan {
            pages: vec![PagePlan {
                source_page: 1,
                rotation: 0,
                overlays: vec![Overlay {
                    geom: Geom::from_xy(10.0, 10.0, 100.0, 20.0),
                    opacity: 1.0,
                    kind: OverlayKind::Text({
                        let mut tc = TextContent::new("   ");
                        tc.superscript = false;
                        tc.subscript = false;
                        tc
                    }),
                }],
            }],
        };
        let e = export_edit_plan(&input, &out, &empty_text).unwrap_err();
        assert!(e.contains("kosong"), "{e}");
        assert!(!out.exists());
    }

    #[test]
    fn inspect_document_reads_rotation_and_crop_box() {
        let dir = tmp_dir("inspect");
        let input = sample_pdf(&dir, 90, Some([20, 30, 280, 370]));
        let metas = inspect_document(&input).unwrap();
        assert_eq!(metas.len(), 2);
        assert_eq!(metas[0].rotation, 90);
        assert!((metas[0].width - 260.0).abs() < 0.01);
        assert!((metas[0].height - 340.0).abs() < 0.01);
        assert!((metas[0].box_x - 20.0).abs() < 0.01);
        assert!((metas[0].box_y - 30.0).abs() < 0.01);
    }

    #[test]
    fn export_delta_rotation_keeps_overlay_in_final_display_position() {
        // Regresi: halaman sumber /Rotate 0 ditambah rotasi delta 90/180/270.
        // /Rotate keluaran = delta dan overlay dipetakan dengan delta yang sama,
        // sehingga kotak merah tetap muncul di posisi tampilan akhir (60,40) dan
        // teks tidak terbalik/terputar ganda.
        let dir = tmp_dir("delta_rot");
        let input = sample_pdf(&dir, 0, None);
        for delta in [90u16, 180, 270] {
            let out = dir.join(format!("rot{delta}.pdf"));
            let plan = EditPlan {
                pages: vec![PagePlan {
                    source_page: 1,
                    rotation: delta,
                    overlays: vec![
                        Overlay {
                            geom: Geom::from_xy(20.0, 20.0, 80.0, 40.0),
                            opacity: 1.0,
                            kind: OverlayKind::Shape(ShapeContent {
                                kind: ShapeKind::Rect,
                                fill: Some([255, 0, 0]),
                                stroke: None,
                                stroke_width: 0.0,
                            }),
                        },
                        Overlay {
                            geom: Geom::from_xy(20.0, 80.0, 100.0, 24.0),
                            opacity: 1.0,
                            kind: OverlayKind::Text({
                                let mut t = TextContent::new("OK");
                                t.size = 16.0;
                                t.color = [0, 0, 255];
                                t.superscript = false;
                                t.subscript = false;
                                t
                            }),
                        },
                    ],
                }],
            };
            export_edit_plan(&input, &out, &plan).unwrap();
            let doc = Document::load(&out).unwrap();
            let pid = doc.get_pages()[&1];
            let rot = doc
                .get_dictionary(pid)
                .unwrap()
                .get(b"Rotate")
                .ok()
                .and_then(|o| o.as_i64().ok())
                .unwrap_or(0);
            assert_eq!(rot, delta as i64, "delta={delta}");
            let (dw, dh) = display_size(300.0, 400.0, delta);
            crate::render::with_pdfium(|pdfium| {
                let d = pdfium.load_pdf_from_file(&out, None).unwrap();
                let page = d.pages().get(0).unwrap();
                let (pw, ph) = (page.width().value, page.height().value);
                assert!(
                    (pw - dw).abs() < 1.0 && (ph - dh).abs() < 1.0,
                    "delta={delta}: ukuran tampilan {pw}x{ph}, harus {dw}x{dh}"
                );
                let bmp = page
                    .render_with_config(
                        &pdfium_render::prelude::PdfRenderConfig::new().set_target_width(400),
                    )
                    .unwrap();
                let im = bmp.as_image().to_rgba8();
                let sx = im.width() as f32 / pw;
                let sy = im.height() as f32 / ph;
                let at = |x: f32, y: f32| {
                    im.get_pixel(
                        ((x * sx) as u32).min(im.width() - 1),
                        ((y * sy) as u32).min(im.height() - 1),
                    )
                };
                let p = at(60.0, 40.0);
                assert!(
                    p[0] > 200 && p[1] < 80 && p[2] < 80,
                    "delta={delta}: kotak merah harus di (60,40), dapat {p:?}"
                );
                // Teks biru "OK" harus tampak di dalam kotak teks tampilan
                // (20..120, 80..104); cari piksel kebiruan.
                let mut blue = 0usize;
                let x0 = (20.0 * sx) as u32;
                let x1 = (120.0 * sx) as u32;
                let y0 = (80.0 * sy) as u32;
                let y1 = (104.0 * sy) as u32;
                for y in y0..y1.min(im.height()) {
                    for x in x0..x1.min(im.width()) {
                        let q = im.get_pixel(x, y);
                        if q[2] > q[0].saturating_add(40) {
                            blue += 1;
                        }
                    }
                }
                assert!(blue > 5, "delta={delta}: teks biru tidak ditemukan ({blue} piksel)");
                Ok(())
            })
            .unwrap();
        }
    }

    #[test]
    fn pdfium_segment_rect_is_relative_to_visible_box() {
        // Memastikan asumsi ruang koordinat PDFium: CropBox ber-offset (20,30).
        // Teks sampel digambar di user (50,300) -> relatif kotak: x=30, y=270.
        let dir = tmp_dir("seg_crop");
        let input = sample_pdf(&dir, 0, Some([20, 30, 280, 370]));
        let metas = inspect_document(&input).unwrap();
        let segs = extract_source_segments(&input, &metas).unwrap();
        let line = segs[0]
            .iter()
            .find(|s| s.text.contains("Hello 1"))
            .expect("segmen teks ditemukan");
        eprintln!("seg rect crop={:?}", line.rect);
        assert!(
            (line.rect[0] - 30.0).abs() < 2.0,
            "rect kiri harus relatif CropBox (~30), dapat {:?}",
            line.rect
        );
        assert!(
            line.rect[1] > 250.0 && line.rect[1] < 290.0,
            "rect bawah harus relatif CropBox (~270), dapat {:?}",
            line.rect
        );
    }

