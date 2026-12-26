# IMPLEMENTATION_PLAN.md — Rencana Integrasi Figma ↔ Backend Rust PDF Studio

Dokumen ini menggabungkan hasil audit backend (`FRONTEND_AUDIT.md`) dan analisis desain (`DESIGN_ANALYSIS.md`). Status: **rencana saja, belum ada kode yang diubah.** Implementasi menunggu persetujuan Anda (lihat §13).

Prinsip yang dipegang:

1. **Backend yang berfungsi tidak diubah.** Semua penambahan bersifat *additive* (fungsi/modul baru). Satu-satunya pengecualian disebut eksplisit beserta alasan teknisnya (§4, tanda 🔧).
2. **Tanpa HTML/CSS/React/WebView.** Murni egui/eframe 0.31.1 + `rfd` untuk dialog native.
3. **Tanpa dependensi baru pada rencana dasar** (`Cargo.toml` tidak berubah). Dependensi opsional ditandai ⚠️ dan butuh persetujuan.
4. **Offline penuh**, semua teks UI Indonesia.
5. Semua 32 tool backend tetap dapat dipakai (tidak ada fungsi dihapus).

Legenda status: ✅ backend siap pakai · 🟡 backend ada tapi perlu adaptasi tipis (additive) · 🔴 belum ada backend (perlu modul baru) · 🎨 desain Figma tidak ada (perlu dirancang mengikuti pola yang ada).

---

## 1. Pencocokan halaman Figma ↔ kemampuan backend

| # | Halaman Figma | Kondisi UI saat ini (`app.rs`) | Dukungan backend | Status | Tindakan |
|---|---|---|---|---|---|
| 01 | Dashboard | Tidak ada (langsung form tool) | Pilih PDF via `rfd`; kartu tool = navigasi; **riwayat belum ada** | 🟡 | **Buat baru**; recent list dari modul riwayat baru (§6) |
| 02 | Semua alat (12 kartu, 5 tab) | Sidebar 32 tool di 6 grup | Semua tool ada; kategori Figma ≠ grup backend | ✅ | **Buat baru**; grid dari registri tool (32), 12 unggulan di tab “Semua”, sisanya lewat kategori |
| 03 | Gabung PDF | Form `MergePdf` | `pdf_ops::merge_pdfs` | ✅ | **Buat ulang** dengan DropZone + daftar file + ExportBar |
| 04 | Pisah PDF | Form `SplitPdf` (3 mode) | `pdf_ops::split_pdf` + `SplitMode` | 🟡 | Buat ulang; “Nama file keluaran” butuh prefix (§4 A2); “setiap N” ditambahkan sebagai kartu ke-3 🎨 |
| 05 | Kompres PDF (3 tingkat) | Form `CompressPdf` (lossless tunggal) | `pdf_ops::compress_pdf` hanya 1 mode | 🟡/🔴 | Buat ulang; tingkat Seimbang/Kuat butuh fungsi baru (§4 A3) |
| 06 | PDF Editor | Form `EditPdf` (teks via angka X/Y) | `render::render_pages` (preview), `add_text`, `sign_pdf`; **tak ada anotasi/sorot/gambar/bentuk** | 🔴 sebagian | Buat baru bertahap (§4 A6); mode tanpa backend ditandai jelas |
| 07 | Konversi dokumen | Form per tool terpisah | `pdf_to_docx/xlsx/pptx`, `pdf_to_jpg`, `office_to_pdf`, `images_to_pdf` | 🟡 | Buat baru; baris “JPG / PNG” butuh PNG (§4 A4) |
| 08 | File terbaru | Tidak ada | **Tidak ada riwayat/favorit** | 🔴 | Buat baru + modul riwayat (§6) |
| 09 | Pengaturan | Tidak ada | **Tidak ada persistensi** | 🔴 | Buat baru + modul settings (§6) |
| 10 | Tentang | Tidak ada | Statis (`CARGO_PKG_VERSION`) | ✅ | Buat baru |
| — | Sidebar, Top bar, Storage, Search `Ctrl K`, Favorit | Sidebar 225 px sederhana | Deteksi `pdfium/tesseract/soffice/argos` sudah ada (dipanggil tiap frame ⚠️) | 🟡 | Buat ulang shell; cache deteksi |
| — | 🎨 Halaman tool yang **tidak ada di Figma** (Hapus/Ekstrak/Atur halaman, Scan→PDF, Perbaiki, HTML→PDF, PDF/A, Edit teks, Crop, Unlock, Compare, Redaksi, Formulir, Validasi, Terjemahkan; plus parameter Putar/Watermark/Nomor/OCR/Proteksi/TTD) | Semua ada di `show_tool` | ✅ | Tetap dipakai: **`ToolPage` generik** memakai komponen baru (header, DropZone, ExportBar, ActionBar) dan form parameter lama yang di-restyle |

**Keputusan arsitektur halaman:** 4 halaman tool memakai layout khusus Figma (Gabung, Pisah, Kompres, Konversi). Tool lain memakai satu `ToolPage` generik dengan pola visual yang sama, sehingga **seluruh 32 tool tetap berfungsi dan konsisten dengan desain**.

### 1.1 Pemetaan kategori Figma → 32 tool

| Tab Figma | Tool backend |
|---|---|
| Organisasi | MergePdf, SplitPdf, RemovePages, ExtractPages, OrganizePdf, ScanToPdf, RotatePdf |
| Optimasi | CompressPdf, RepairPdf, OcrPdf |
| Konversi | JpgToPdf, WordToPdf, PptToPdf, ExcelToPdf, HtmlToPdf, PdfToJpg, PdfToWord, PdfToPpt, PdfToExcel, PdfToPdfA |
| Edit & keamanan | AddPageNumbers, AddWatermark, EditPdf, CropPdf, UnlockPdf, ProtectPdf, SignPdf, RedactPdf |
| Tambahan (tab baru 🎨) | ComparePdf, CreateForms, ValidatePdf, TranslatePdf |

12 kartu unggulan halaman 02 (urutan Figma): Gabung, Pisah, Kompres, Putar, PDF→Word, PDF→Excel, PDF→JPG, Watermark, Nomor halaman, Tanda tangan, OCR, Proteksi. Tab “Semua” menampilkan 12 unggulan + tombol “Tampilkan semua 32 alat” (🎨).

---

## 2. Komponen frontend yang perlu dibuat

Semua berupa fungsi Rust/struct egui di modul `ui/`. Tidak ada komponen yang butuh crate baru.

### 2.1 Fondasi

| Komponen | Isi | Bergantung pada |
|---|---|---|
| `Palette` + `ThemeMode` | Token Light/Dark dari `DESIGN_ANALYSIS.md` §5.1; `apply(ctx)` menyetel `Visuals`, `Style.spacing`, `text_styles` | — |
| `fonts::install(ctx)` | Muat Inter Regular/Medium/SemiBold/Bold; family bernama (`inter-semibold`, dst.) karena egui tidak punya weight; fallback font default | file TTF (⚠️ aset baru) |
| `icons` | enum `Icon` + `paint_icon(painter, icon, rect, color)` berbasis garis/lingkaran/rect (home, grid, clock, star, search, help, sun, moon, gear, upload, arrow, plus, split, download, rotate, hash, stamp, pen, lock, folder, doc…) | — |
| `assets` | `load_png_texture(ctx, name, bytes)` via crate `image` (sudah ada); logo 34/88 px & ikon folder sebagai PNG di `assets/ui/` | PNG hasil export Figma |
| `text` helper | `rich(text, size, weight, color)` → `RichText` dengan family Inter; `eyebrow()` dengan letter-spacing manual (LayoutJob) | fonts |

### 2.2 Shell & navigasi

| Komponen | Spesifikasi (px dari Figma) |
|---|---|
| `Sidebar` | `SidePanel::left` 232; logo+nama, label WORKSPACE, 4 `NavItem`, `StorageWidget`, `UserFooter` |
| `NavItem` | baris 48 / area aktif 204×40 r8; aktif: bg `accent_tint`, ikon+teks `accent` |
| `StorageWidget` | tile 32, teks 2 baris, track 180×4, caption (data §6.5) |
| `TopBar` | `TopBottomPanel::top` 72; `Breadcrumb`, `SearchField` 268×38, `HelpButton` 38, `ThemeSwitch` 112×36 |
| `SearchPopup` 🎨 | dropdown hasil di bawah SearchField: filter 32 tool + file terbaru; ↑/↓/Enter/Esc |
| `PageScaffold` | header halaman (eyebrow/H1/subtitle) + `ScrollArea` + lebar maks 1136 + `ActionBar` sticky (bottom panel) |

### 2.3 Komponen konten

| Komponen | Dipakai di | Catatan |
|---|---|---|
| `Card` / `Panel` | semua | fill+stroke 1 px, r10/12, tanpa shadow |
| `PrimaryButton` / `SecondaryButton` / `IconButton` / `TextLink` | semua | state hover/pressed/focus/disabled 🎨 (warna usulan di `DESIGN_ANALYSIS.md` §8.1) |
| `SectionHeader` | 01–10 | judul + link kanan |
| `ToolCard` (270×94, 267×104) | 01, 02 | klik → `Page::Tool(t)` |
| `DropZone` | 01, 03, 04, 05, 06 + ToolPage | klik/tombol/`dropped_files`; state drag-over 🎨; validasi ekstensi |
| `FileList` 🎨 | 03 (+ ToolPage multi-file) | baris: badge, nama, ukuran (`human_size`), tombol ↑ ↓ ×; empty state sesuai Figma |
| `ExportBar` | 03–07 + ToolPage | lihat §7 |
| `OptionCard` | 04, 05 | tambah indikator terpilih di 04 🎨 |
| `TextField` | 04 + form | label + frame r7 + fokus/error |
| `TextTabs` | 02, 06, 08 | tab teks, aktif merah |
| `ConversionRow` | 07 | tile 42, label, panah |
| `RecentTable` / `RecentRow` | 01, 08 | badge ikon, nama, meta, waktu, menu `···` 🎨 |
| `SettingsNav`, `SettingsRow`, `Toggle` (58×28), `ComboField` 🎨 | 09 | `ComboField` untuk bahasa/aksi selesai (lebih tepat daripada toggle) |
| `InfoCard`, `Badge`, `PrivacyPill` | 01, 10 | statis |
| `ParamForm` helpers | ToolPage | restyle `pages_row`, DragValue, Slider, ComboBox, color picker dengan palette baru |

### 2.4 Umpan balik status

| Komponen | Fungsi |
|---|---|
| `JobPanel` | status Running/Success/Error di bawah ActionBar (§9) |
| `Toast` | notifikasi sementara (sukses/galat ringan) di kanan bawah |
| `ConfirmDialog` | `egui::Modal` untuk konfirmasi timpa file & keluar saat job berjalan |
| `EmptyState` | seragam untuk riwayat/favorit/hasil pencarian kosong |
| `ToolStatusBadge` | status Tesseract/LibreOffice/Argos/PDFium (cache) |

### 2.5 Editor (fase terakhir)

`EditorToolbar`, `PageThumbnailList`, `EditorCanvas` (zoom-to-fit, klik → koordinat PDF), `AnnotationOverlay`, `TextureCache` (LRU per halaman/skala).

---

## 3. API / Rust commands yang **sudah bisa dipakai** (tanpa perubahan)

Semua sinkron, menerima `&Path`, mengembalikan `Result<String, String>` (pesan Indonesia siap tampil). Aman dipanggil dari thread kerja karena tidak memegang state global (PDFium dimuat per panggilan di dalam `with_pdfium`).

| Kebutuhan UI | Fungsi | Dipakai oleh |
|---|---|---|
| Gabung | `pdf_ops::merge_pdfs(&[PathBuf], &Path)` | 03 |
| Pisah | `pdf_ops::split_pdf(&Path, &Path, &SplitMode)` | 04 |
| Hapus/Ekstrak/Atur | `remove_pages`, `extract_pages`, `organize_pdf` | ToolPage |
| Kompres (lossless) | `compress_pdf` | 05 (tingkat Ringan) |
| Perbaiki | `repair_pdf` | ToolPage |
| Putar | `rotate_pdf(in,out,pages,angle)` | 01/02, ToolPage |
| Nomor halaman | `add_page_numbers(in,out,pages,pos,format,start,size)` | ToolPage |
| Watermark | `add_watermark(in,out,pages,text,size,opacity,angle,color)` | ToolPage |
| Teks (editor) | `add_text(in,out,page,text,x,y,size,color)` | 06 mode Teks |
| TTD visual | `sign_pdf(in,out,img,page,name,width)` | 06 mode TTD, ToolPage |
| Crop/Unlock/Protect | `crop_pdf`, `unlock_pdf`, `protect_pdf` | ToolPage |
| Banding/validasi | `compare_pdfs`, `validate_pdf`, `pdf_to_pdfa` | ToolPage |
| Gambar → PDF | `create::images_to_pdf(inputs,out,fit_a4,margin,gray)` | 07 “Gambar ke PDF”, Scan |
| Formulir | `create::create_form_pdf(out,title,fields)` | ToolPage |
| Office/HTML → PDF | `convert::office_to_pdf`, `html_to_pdf` | 07 |
| PDF → Word/Excel/PPT | `convert::pdf_to_docx/xlsx/pptx` | 07 |
| Terjemah | `convert::translate_pdf(in,out,from,to)` | ToolPage |
| PDF → JPG | `render::pdf_to_jpg(in,dir,dpi,quality,gray)` | 07 |
| OCR | `render::ocr_pdf(in,out,lang)` | 02 kartu OCR |
| Redaksi | `render::redact_pdf(in,out,page,x,y,w,h)` | ToolPage |
| Preview | `render::render_pages(path, scale) -> Vec<DynamicImage>` | 06 (terbatas, lihat A5) |
| Utilitas | `pdf_ops::human_size`, `load_doc`, `parse_pages`, `doc.get_pages().len()` (jumlah halaman) | validasi, FileList |
| Deteksi komponen | `render::pdfium_path/find_tesseract`, `convert::find_soffice/find_argos/find_browser` | badge status, tombol disabled |

**Catatan teknis penting:** `execute()` di `app.rs` sudah memetakan seluruh 32 tool ke fungsi di atas. Logika ini **dipindah (bukan ditulis ulang)** menjadi `run_job(spec: JobSpec) -> Result<String,String>` yang tidak bergantung pada `&mut App`, sehingga dapat berjalan di thread (§9).

---

## 4. API yang perlu ditambahkan

Semua **additive**. Tidak ada signature fungsi yang sudah ada diubah. Tanda: 🆕 modul/fungsi baru · 🔧 menyentuh file backend yang ada (dengan alasan teknis).

### 4.1 Backend tambahan (fitur Figma yang belum didukung)

| ID | Fitur Figma | Masalah | Solusi teknis | Lokasi | Prioritas |
|---|---|---|---|---|---|
| A1 | Riwayat, favorit, pengaturan, storage | Tidak ada persistensi | Modul `store` (§6), format teks buatan sendiri, tanpa crate | 🆕 `src/store/*.rs` | Wajib |
| A2 | Pisah: “Nama file keluaran” | `split_pdf` memakai `{stem}_bagian{n}`/`{stem}_hal{n}` | Tambah `split_pdf_named(input, out_dir, mode, prefix: Option<&str>)`; `split_pdf` lama dibiarkan. 🔧 Alasan menyentuh `pdf_ops.rs`: logika pengelompokan halaman ada di dalam `split_pdf`; menyalinnya menggandakan ±40 baris. Cara paling aman: ekstrak badan menjadi fungsi privat bersama, `split_pdf` memanggilnya dengan `prefix=None` (perilaku identik, diverifikasi `selftest`). **Alternatif tanpa menyentuh file:** rename file hasil setelah `split_pdf` (kurang rapi, rawan tabrakan nama). | `pdf_ops.rs` | Sedang |
| A3 | Kompres 3 tingkat | `compress_pdf` hanya lossless | 🆕 `compress_pdf_level(in,out,level)`: **Ringan** = `compress_pdf` apa adanya. **Seimbang/Kuat** = tambahan: iterasi XObject gambar berfilter `DCTDecode`, decode (`image`), skala turun (mis. 0.75/0.5) + re-encode JPEG kualitas 75/55, perbarui `Width/Height/Length`, lalu jalankan jalur lossless. Hanya efektif pada PDF yang berisi JPEG; PDF teks murni hasilnya sama dengan Ringan → UI **wajib menampilkan ukuran sebelum/sesudah** (sudah ada di pesan backend) dan catatan “efek bergantung isi dokumen”. Pembatasan jujur: gambar dengan SMask/ICC diskip. | 🆕 `src/compress.rs` | Sedang |
| A4 | Konversi “JPG / PNG” | Hanya JPG | 🆕 `render::pdf_to_images(in,dir,dpi,format,quality,gray)` di modul baru `src/render_ext.rs` memakai `render_pages` + `image` (PNG tersedia di crate `image`). `pdf_to_jpg` tetap. | 🆕 `src/render_ext.rs` | Rendah |
| A5 | Preview editor & thumbnail | `render_pages` merender **semua** halaman sekaligus (berat untuk PDF besar) | 🆕 `render_page(path, index, scale)` dan `page_count(path)` (satu halaman, via `with_pdfium`). Tambahan baru, `render_pages` tidak diubah. Dipanggil di thread kerja + cache texture. | 🆕 `src/render_ext.rs` | Wajib untuk editor |
| A6 | Editor: Sorot/Gambar/Bentuk | Tidak ada backend overlay | 🆕 `annot::apply(in,out,&[Annot])` dengan `enum Annot { Text{..}, Highlight{page,rect,color,alpha}, Rect{..}, Image{page,rect,path} }` memakai teknik yang sama dengan `add_watermark`/`sign_pdf` (content stream tambahan + ExtGState alpha + XObject). `Text` meneruskan ke logika `add_text`; **Tanda tangan** ditempatkan bebas (posisi dari klik) — `sign_pdf` lama hanya kanan-bawah. Teks tetap Helvetica ASCII. | 🆕 `src/annot.rs` | Rendah (fase akhir) |
| A7 | Konfirmasi timpa file | `save_doc` & lainnya menimpa langsung | Dilakukan **di sisi UI sebelum job** (cek `path.exists()`), tanpa mengubah backend (§7.4) | UI | Wajib |
| A8 | Hitung penyimpanan | Tidak ada API | `store::usage::scan(paths)` menjumlah ukuran file hasil dari riwayat (§6.5) | 🆕 | Sedang |
| A9 | Buka folder / tampilkan file | Tidak ada | `platform::reveal_in_explorer(path)` → `Command::new("explorer").arg(format!("/select,{}", path))` | 🆕 `src/platform.rs` | Sedang |
| A10 | Job runner | Semua sinkron di UI thread | Modul `jobs` (§9). Tidak mengubah fungsi backend; hanya membungkus pemanggilan | 🆕 `src/jobs.rs` | Wajib |
| A11 | Progress nyata | Backend tak punya callback | **Fase 1:** indeterminate (spinner + teks tahap). **Fase 2 opsional:** varian `*_with_progress(…, &dyn Fn(u32,u32))` untuk `pdf_to_jpg`, `split_pdf_named`, `ocr_pdf`, `translate_pdf`, `images_to_pdf`. 🔧 Alasan: satu-satunya cara progress per halaman tanpa polling; varian lama tetap sebagai pembungkus. Hanya dikerjakan bila disetujui. | `render.rs`, `pdf_ops.rs`, `convert.rs` | Rendah |
| A12 | Cache deteksi komponen | `find_*` dipanggil tiap frame (spawn `where` berulang) | `env_check::Cache` (🆕) dihitung sekali di thread saat start + tombol “Cek ulang” | 🆕 `src/env_check.rs` | Wajib (performa) |
| A13 | Judul/deskripsi tool Indonesia | `Tool::title()` Inggris | 🆕 `ui/registry.rs`: tabel `ToolMeta{tool,title_id,desc_id,category,icon,featured}`; `Tool::title()` lama tetap | 🆕 | Wajib |

### 4.2 Fitur yang **tidak** didukung & jalan keluarnya

| Fitur Figma | Status | Solusi / keputusan |
|---|---|---|
| Editor: pilih/geser objek, edit teks lama | 🔴 Tidak realistis dengan lopdf | Dinyatakan di UI; mode “Pilih” = pilih halaman/area saja. Edit teks lama tidak dijanjikan |
| Editor: undo/redo | 🔴 | Daftar `Vec<Annot>` di memori dengan undo sederhana (pop); “Simpan perubahan” menulis sekali lewat `annot::apply` |
| Kompres lossy untuk PDF tanpa JPEG | 🔴 | Tidak ada solusi pasti di lopdf; opsi lanjutan ⚠️: rasterisasi via PDFium (seperti `redact_pdf`) — **ditolak sebagai default** karena menghilangkan teks |
| Tanda tangan digital PKI | 🔴 | Tetap “visual”; label UI jujur (sudah ada di hint lama) |
| Bahasa aplikasi selain Indonesia | 🔴 | Dropdown hanya “Indonesia”; opsi lain disabled “Segera hadir” |
| `PDF/A` tervalidasi, PDF→Word dengan tata letak | ⚠️ Keterbatasan lama | Tetap disertai catatan keterbatasan di UI (teks hint lama dipertahankan) |
| Favorit | 🔴 → 🟡 | Dibuat lewat modul `store` (flag di entri riwayat) |

### 4.3 Struktur modul target

```text
src/
├── main.rs            # window options (opsional naik ke 1280×800; lihat §13)
├── app.rs             # DIPERKECIL: hanya App + update() + routing; Tool enum & execute dipindah
├── tools.rs           # 🆕 Tool, GROUPS (dipindah apa adanya) + JobSpec + run_job()
├── jobs.rs            # 🆕 JobRunner, JobState
├── env_check.rs       # 🆕 cache deteksi komponen
├── platform.rs        # 🆕 explorer reveal, path utils
├── store/             # 🆕 settings.rs, history.rs, kv.rs (parser), usage.rs
├── ui/
│   ├── theme.rs  fonts.rs  icons.rs  assets.rs  registry.rs
│   ├── components/   (buttons, cards, dropzone, export_bar, tabs, toggle, table, toast, dialog …)
│   └── pages/        (dashboard, all_tools, merge, split, compress, editor, convert, recent, settings, about, tool_generic)
├── compress.rs  render_ext.rs  annot.rs   # 🆕 backend tambahan (additive)
└── pdf_ops.rs convert.rs create.rs render.rs  # TIDAK diubah, kecuali 🔧 A2/A11 bila disetujui
assets/ui/ (logo.png, folder.png, Inter-*.ttf)
```

---

## 5. Menghubungkan setiap tombol dengan backend

Pola umum untuk semua tombol aksi:

```text
klik tombol → validasi UI (input lengkap, ekstensi, jumlah halaman)
            → resolve_output() (§7) → cek timpa (ConfirmDialog bila perlu)
            → JobRunner::start(JobSpec) → thread memanggil run_job() → Result<String,String>
            → update(): try_recv() → JobState::Success/Error → JobPanel + Toast
            → sukses: history.add(), settings.on_done (tampilkan lokasi)
```

### 5.1 Tombol shell

| Tombol | Aksi | Backend/State |
|---|---|---|
| Nav Beranda/Semua alat/File terbaru/Favorit | `app.page = …` | state |
| Logo | ke Dashboard | state |
| Search (`Ctrl K`, ketik) | buka `SearchPopup`; Enter → buka tool/file hasil | registri tool + riwayat |
| `?` (Help) | buka halaman Tentang (usulan 🎨; Figma tak menjelaskan) | state |
| Theme switch | `settings.theme = Light/Dark` → `palette.apply(ctx)` → simpan | `store::settings` |
| Gear footer | ke Pengaturan | state |
| Storage widget | tidak interaktif (opsional klik → Pengaturan › Penyimpanan) | `store::usage` |

### 5.2 Dashboard (01)

| Tombol | Aksi |
|---|---|
| `Pilih PDF` / drop | `rfd pick_file(pdf)` → simpan ke `app.pending_file` → tampil `ChooseToolSheet` 🎨 (daftar tool yang menerima PDF: Gabung, Pisah, Kompres, …); pilih → buka tool dengan file terisi |
| Kartu tool ×8 | `page = Tool(t)` |
| `Lihat semua alat →` / `Lihat riwayat →` | `page = AllTools` / `Recent` |
| Baris recent / `···` | buka tool “Lihat/Proses ulang” dengan file itu; menu: Buka folder, Favorit, Hapus dari riwayat 🎨 |

### 5.3 Tombol per halaman tool

| Halaman | Tombol | Validasi | Backend |
|---|---|---|---|
| 03 Gabung | `Pilih file PDF` | multi-pilih, ekstensi `.pdf` | `rfd pick_files` → `FileList` |
| | ↑ ↓ × per baris | — | reorder `Vec<PathBuf>` |
| | `Gabungkan PDF` | ≥ 2 file, semua terbaca `load_doc` | `pdf_ops::merge_pdfs(inputs, out)` |
| 04 Pisah | kartu `Rentang halaman` / `Setiap halaman` (+ 🎨 `Setiap N`) | — | memilih `SplitMode` |
| | `Pisahkan PDF` | file ada; rentang valid via `parse_pages` (pratinjau error di bawah input) | `split_pdf(in, dir, mode)` atau `split_pdf_named` (A2) bila nama kustom diisi |
| 05 Kompres | kartu Ringan/Seimbang/Kuat | — | memilih `CompressLevel` |
| | `Kompres PDF` | file ada | `compress_pdf` (Ringan) / `compress::compress_pdf_level` (A3) |
| 06 Editor | tab mode, thumbnail, kanvas | PDF termuat | `render_ext::render_page` (A5) |
| | `Simpan perubahan` | ≥ 1 anotasi | `annot::apply` (A6); mode Teks sederhana → `add_text`; TTD → `sign_pdf` |
| 07 Konversi | baris PDF→Word/Excel/PPT | `pick_file(pdf)` | `convert::pdf_to_docx/xlsx/pptx` |
| | baris PDF→JPG/PNG | DPI/kualitas default 150/85; dialog kecil 🎨 | `pdf_to_jpg` / `pdf_to_images` (A4) |
| | baris Word/Excel/PPT→PDF | `pick_file(docx/xlsx/pptx)`; badge “Perlu LibreOffice” bila `find_soffice()==None` (tetap jalan via fallback teks) | `convert::office_to_pdf` |
| | baris Gambar→PDF | multi-pilih gambar | `create::images_to_pdf(fit_a4=false)` |
| 08 Terbaru | tab, baris, `···` | — | `store::history` |
| 09 Pengaturan | toggle/combo, `Simpan pengaturan` | — | `store::settings.save()` |
| semua | `Pilih folder` (ExportBar) | — | `rfd pick_folder` → `export_dir` (§7) |
| ToolPage generik | `Jalankan` (label per tool: “Hapus halaman”, “Putar”, dst.) | sama seperti `execute()` lama | `run_job(JobSpec)` — seluruh pemetaan 32 tool dari `execute()` |

### 5.4 Tabel JobSpec (menggantikan `execute()` tanpa menghapus logika)

`JobSpec` = enum satu varian per kelompok parameter (di-clone dari field `App` saat ini, mis. `Merge{inputs,out}`, `Split{input,dir,mode,prefix}`, `Watermark{input,out,pages,text,size,opacity,angle,color}` …). `run_job` berisi persis pemanggilan fungsi dari `execute()` (app.rs 444–543). Alasan: struct `App` dengan 40 field datar tidak bisa dipindah ke thread dan `reset_for_tool` menghapus draft saat ganti tool (temuan F3 audit).

---

## 6. Logika penyimpanan lokal

### 6.1 Lokasi & format

- Folder: `%APPDATA%\PDF Studio\` (via `std::env::var("APPDATA")`, fallback ke folder EXE bila tidak tersedia/tidak bisa ditulis → mode portable). Dibuat dengan `create_dir_all` saat pertama menyimpan.
- File: `settings.ini`, `history.tsv`, `favorites` disimpan sebagai flag di `history.tsv`.
- **Format buatan sendiri, tanpa crate** (`Cargo.toml` tidak berubah): `settings.ini` = baris `kunci=nilai`; `history.tsv` = satu entri per baris, kolom dipisah TAB, field di-escape (`\t`→`\\t`, `\n`→`\\n`, `\\`→`\\\\`).
- Header versi: `# pdfstudio-settings v1` agar migrasi mudah.
- ⚠️ Alternatif bila Anda setuju menambah dependensi: `serde` + `serde_json` (lebih rapi, +±1 crate). Rencana dasar **tidak** memerlukannya. Fitur `persistence` eframe juga butuh `serde`, jadi tidak dipakai.

### 6.2 Model data

```text
Settings {
  theme: Light|Dark,           // default: sistem (ctx.system_theme()) → fallback Light
  language: "id",
  export_dir_default: Option<PathBuf>,   // None = "Sama dengan file sumber"
  use_default_export_dir: bool,
  after_done: ShowLocation | Nothing | OpenFolder,
  confirm_overwrite: bool (default true),
  window_size: Option<(f32,f32)>, last_dir: Option<PathBuf>,
  history_limit: usize (default 200)
}
HistoryEntry {
  id: u64 (timestamp ms), tool: String (kode stabil, mis. "merge"),
  input_names: Vec<String>, input_paths: Vec<PathBuf>,
  output_path: Option<PathBuf>, size_bytes: u64, favorite: bool,
  ok: bool, finished_at: unix secs
}
```

### 6.3 Aturan baca/tulis

| Aturan | Detail |
|---|---|
| Muat | sekali saat `App::new`; baris rusak dilewati (bukan crash); file hilang → default |
| Simpan settings | saat tombol `Simpan pengaturan`; **tema langsung tersimpan** saat switch diklik (debounce 500 ms) |
| Simpan riwayat | setelah job **sukses** (dan opsional gagal, `ok=false`, tidak ditampilkan di “Semua file” kecuali tab “Pernah diproses”) |
| Atomik | tulis ke `*.tmp` lalu `rename` (hindari file korup bila aplikasi tertutup) |
| Batas | max `history_limit` entri; yang paling lama dibuang |
| Validasi saat tampil | `output_path.exists()` dicek lazy (di thread/pada saat tabel dibuka); yang hilang diberi tanda “file tidak ditemukan” dan tidak bisa dibuka, bukan dihapus diam-diam |
| Privasi | hanya path & nama; **tidak menyimpan isi dokumen**; tombol `Hapus riwayat` di Pengaturan › Privasi 🎨 |
| Kegagalan tulis | tampilkan Toast “Pengaturan tidak bisa disimpan: …”, aplikasi tetap jalan |

### 6.4 Pemetaan tab File terbaru

| Tab | Filter |
|---|---|
| Semua file | semua entri `ok=true` terbaru dulu |
| Pernah diproses | entri hasil job (ada `tool`) |
| Favorit | `favorite=true` (diatur dari menu `···` / bintang 🎨) |

Format waktu: “Hari ini, HH:MM”, “Kemarin, HH:MM”, selain itu “DD Mon YYYY” (nama bulan Indonesia). Waktu disimpan sebagai UNIX detik (UTC). Library standar Rust tidak menyediakan zona waktu lokal, jadi rencana dasar memakai **offset tetap +07:00 (WIB) yang bisa diubah di Pengaturan**, tanpa dependensi baru. ⚠️ Alternatif akurat: crate `windows-sys`/`chrono` (butuh persetujuan).

### 6.5 Widget Storage (“Ruang digunakan”)

Data Figma statis 34%. Rencana tanpa angka palsu:

- Teks atas: “File tersimpan di perangkat” (tetap).
- Caption: **“Hasil olahan: 128 MB · 42 file”** (jumlah ukuran file keluaran dari riwayat yang masih ada).
- Bar: proporsi terhadap **kuota lunak** dari pengaturan (default 1 GB) — bukan kapasitas disk. Dihitung di thread (stat file), di-cache 60 detik.
- Bila riwayat kosong: bar kosong dan caption “Belum ada file hasil”.
- ⚠️ Opsi presisi disk sebenarnya: `windows-sys` `GetDiskFreeSpaceExW` (dependensi baru) — hanya bila disetujui. Tanpa itu, **tidak ada persentase disk**; ini penyimpangan sadar dari desain (“34%”).

---

## 7. Logika pemilihan folder ekspor

### 7.1 State

```text
ExportTarget { custom_dir: Option<PathBuf> }   // per-halaman/per-job, default None
resolve: custom_dir  >  settings.export_dir_default (bila use_default_export_dir)  >  folder file sumber
```

Label ExportBar:

| Kondisi | Nilai (12 Medium) | Helper |
|---|---|---|
| tidak ada custom & default off | “Sama dengan file sumber” | “Bisa diubah khusus untuk ekspor ini” |
| default pengaturan aktif | “Folder default: …\nama” | “Bisa diubah khusus untuk ekspor ini” |
| custom dipilih | path dipotong tengah (`C:\…\Hasil`), tooltip path penuh | “Folder khusus untuk ekspor ini” + tombol kecil `×` 🎨 untuk reset |

### 7.2 Alur `Pilih folder`

1. `rfd::FileDialog::new().set_directory(start).pick_folder()` — `start` = custom → default → folder file sumber → `settings.last_dir`.
2. `Some(p)` → `custom_dir = Some(p)`, `settings.last_dir = p`.
3. `None` (batal) → tidak ada perubahan.
4. Dialog `rfd` memblokir UI sesaat (sama dengan perilaku app saat ini, singkat). Tidak ada dialog kustom.

### 7.3 `resolve_output(tool, inputs, target, naming) -> OutputPlan`

Memindahkan logika `refresh_output()` (app.rs 364–394) apa adanya, hanya mengganti folder:

| Jenis | Hasil |
|---|---|
| Single-output (Merge, Compress, Rotate…) | `<dir>\<stem>_<suffix>.<ext>` dengan `output_suffix()/output_ext()` lama |
| Office/HTML→PDF (suffix kosong) | `<dir>\<stem>.pdf` — **berisiko menimpa**; dipaksa lewat §7.4 |
| Multi-output (Split, PDF→JPG) | folder `dir` (+ subfolder `<stem>_hasil` bila ≥ 10 file 🎨); nama dari backend (`_hal{n}`/`_bagian{n}` atau prefix A2) |
| Compare | `<dir>\<A>_vs_<B>.txt` |
| CreateForms | `<dir>\formulir.pdf` (bukan cwd seperti sekarang) |
| Validate | tanpa output |

Tombol lama “Ubah…” (save_file per tool) dipertahankan di `ToolPage` sebagai `Ganti nama file…` 🎨 karena Figma hanya punya folder; nama dapat diedit lewat TextField kecil di ToolPage.

### 7.4 Validasi & konflik

| Pemeriksaan (sebelum job) | Perlakuan |
|---|---|
| Folder tidak ada | `create_dir_all`; gagal → error “Folder tidak bisa dibuat: …” |
| Folder tak bisa ditulis | coba buat file `.pdfstudio_probe` lalu hapus; gagal → error |
| Output == salah satu input | **blok** dengan pesan “Hasil akan menimpa file sumber. Pilih folder lain.” |
| Output sudah ada & `confirm_overwrite=true` | `ConfirmDialog` “File … sudah ada. Timpa / Simpan sebagai … (2) / Batal” |
| Output sudah ada & `confirm_overwrite=false` | otomatis `nama (2).pdf` (tidak menimpa diam-diam) — lebih aman daripada perilaku backend sekarang |
| Path > 250 karakter | peringatan |

Semua dilakukan di UI; backend tetap menimpa seperti sebelumnya (A7).

### 7.5 Sesudah selesai (`after_done`)

`ShowLocation` → `platform::reveal_in_explorer(output)`; `OpenFolder` → buka folder; `Nothing` → hanya Toast. Tombol “Tampilkan lokasi” juga ada di JobPanel selalu.

---

## 8. Logika Light & Dark theme

### 8.1 Sumber kebenaran

`Palette::light()` / `Palette::dark()` (token `DESIGN_ANALYSIS.md` §5.1/§6). Tidak ada hex di komponen; semua lewat `palette`. `ThemeMode` disimpan di `App` dan `Settings`.

### 8.2 Penerapan

```text
App::new:  settings = load(); theme = settings.theme ?? ctx.system_theme() ?? Light
           fonts::install(ctx); apply_theme(ctx, theme)
apply_theme(ctx, mode):
   visuals = if dark { Visuals::dark() } else { Visuals::light() }
   override: panel_fill=canvas, window_fill=surface, extreme_bg_color=surface_alt,
             widgets.*.bg_fill/bg_stroke/fg_stroke/corner_radius, selection=accent_tint/accent,
             hyperlink_color=accent, window_stroke=border, window_shadow=NONE, popup_shadow=NONE
   style.spacing, style.text_styles (Inter 11/12/13/…)
   ctx.set_visuals(visuals)         // sekali per perubahan tema, bukan tiap frame
```

### 8.3 Aturan

| Aspek | Aturan |
|---|---|
| Ganti tema | klik ThemeSwitch → `apply_theme` → simpan; efek di frame berikutnya (`request_repaint`) |
| Animasi | transisi pill 150 ms dengan `ctx.animate_bool`; tanpa cross-fade seluruh layar |
| Warna aksen | Light `#d1333d`, Dark `#e8454f` — **jangan hardcode satu merah** |
| Pill tema | Light: pill putih kiri; Dark: pill merah kanan, ikon `#1b1d22` |
| State turunan 🎨 | hover = surface_alt/border lebih gelap; pressed = `#b2212e`; focus ring 2 px aksen; disabled = bg `#f0f0ed`/`#24282e`, teks muted |
| Dialog native (`rfd`) | mengikuti tema Windows, tidak bisa dikontrol — dicatat |
| Logo | tetap tile merah `#d1333d` di kedua tema (sesuai Figma) |
| Uji | checklist 20 frame: bandingkan tiap halaman Light & Dark dengan `design_reference/*.png` |

---

## 9. Loading, error, dan progress

### 9.1 Model

```text
enum JobState { Idle, Running{ title, started: Instant, stage: String }, Success{ message, outputs }, Error{ message } }
struct JobRunner { rx: Option<Receiver<JobDone>>, ctx: Context, state: JobState }
```

- Satu job aktif pada satu waktu (sederhana, aman untuk PDFium/LibreOffice/Tesseract). Job kedua ditolak: tombol disabled dengan tooltip “Menunggu proses sebelumnya selesai”.
- `start(spec)`: `thread::spawn` → `catch_unwind(run_job(spec))` → `tx.send` → `ctx.request_repaint()`.
- Di `update()`: `try_recv()`; selama Running panggil `ctx.request_repaint_after(100 ms)` untuk animasi spinner.
- **Panic aman**: `catch_unwind` → `Error("Terjadi kesalahan internal pada proses ini.")` sehingga UI tidak crash.

### 9.2 Tampilan per state

| State | Tampilan |
|---|---|
| Idle | tombol primer aktif/disabled sesuai validasi |
| Running | tombol primer → “Memproses…” + `Spinner`, disabled; seluruh input halaman `ui.disable()`; JobPanel: judul tool, waktu berjalan (mm:ss), tahap (“Merender halaman…”). Navigasi sidebar tetap boleh; job tetap jalan di latar dan hasil muncul sebagai Toast di halaman mana pun |
| Success | JobPanel hijau (`success`): pesan backend (monospace, scroll), tombol `Tampilkan lokasi`, `Buka file` 🎨, `Proses lagi`; Toast 4 s; riwayat bertambah |
| Error | JobPanel merah (`accent`): pesan backend apa adanya (sudah Indonesia & jelas); tombol `Salin pesan`, `Coba lagi` |

### 9.3 Validasi sebelum job (error dini, tanpa menjalankan backend)

| Kasus | Pesan UI |
|---|---|
| Belum ada file | “Pilih file PDF terlebih dahulu.” (tombol disabled, hint di bawah DropZone) |
| Gabung < 2 file | “Pilih minimal 2 file PDF.” |
| Rentang halaman salah | pratinjau error dari `parse_pages` langsung di bawah input (border merah) |
| Ekstensi salah (drop) | “Hanya file .pdf yang didukung.” — file ditolak, bukan masuk antrean |
| PDF terenkripsi | pesan `load_doc` ditampilkan; arahkan ke tool Buka kunci 🎨 |
| Komponen eksternal hilang | OCR tanpa Tesseract, Translate tanpa Argos: tombol disabled + banner panduan (teks sudah ada di `app.rs` & README) |
| `pdfium.dll` hilang | fitur preview/JPG/Redaksi disabled + pesan dari `with_pdfium` |

### 9.4 Progress

| Fase | Perilaku |
|---|---|
| 1 (dasar) | **indeterminate**: spinner + waktu berjalan + nama tahap statis per tool. Jujur: backend tak melaporkan progres |
| 2 (opsional, A11) | `ProgressSink = Arc<AtomicU32>`/callback `(done,total)` untuk `pdf_to_jpg`, `split`, `ocr`, `translate`, `images_to_pdf` → `ProgressBar` determinate |
| Batal | Fase 1: **tidak ada pembatalan sejati** (thread tak bisa dihentikan aman). Tombol `Sembunyikan` memindahkan job ke latar. Fase 2: `Arc<AtomicBool>` cancel dicek di loop per halaman |
| Preview/thumbnail | job terpisah ringan (`PreviewLoader`), hasil di-cache; placeholder garis (desain Figma) saat memuat |

### 9.5 Penanganan error lain

- Hasil `Err(String)` ditampilkan apa adanya; hanya di-wrap judul “Gagal”.
- Error simpan settings/riwayat → Toast non-blokir.
- Error muat texture/font → fallback (font default egui / placeholder).
- Log diagnostik opsional ke `%APPDATA%\PDF Studio\log.txt` (hanya pesan error, tanpa isi dokumen) 🎨.

---

## 10. Urutan implementasi & dependensi antarfitur

Setiap fase berakhir dengan **`cargo build` hijau, `cargo test` (selftest) lulus, dan aplikasi tetap bisa menjalankan seluruh 32 tool**. Fase dikerjakan berurutan; satu fase = satu titik persetujuan/ tinjauan.

```text
F0 ─▶ F1 ─▶ F2 ─▶ F3 ─▶ F4 ─┬▶ F5 ─┬▶ F8
                            ├▶ F6 ─┤
                            └▶ F7 ─┘
                    F9 (editor) bergantung F1,F3,F4 + A5/A6
```

| Fase | Isi | Bergantung pada | Hasil yang bisa diverifikasi |
|---|---|---|---|
| **F0 Persiapan aset** | Export logo (PNG 2×), ikon folder dari Figma; unduh Inter (OFL); letakkan di `assets/ui/` | persetujuan font/aset | file aset ada; tidak ada kode |
| **F1 Fondasi refactor aman** | Pindahkan `Tool`/`GROUPS`/`execute` ke `tools.rs` sebagai `JobSpec`+`run_job` **tanpa mengubah perilaku**; `env_check` cache; `selftest` tetap lulus | — | UI lama identik, tapi `run_job` bisa dipanggil terpisah; deteksi tak lagi per frame |
| **F2 Tema & komponen dasar** | `Palette`, `apply_theme`, fonts, icons, Button/Card/Toggle/Tabs/TextField, `ThemeSwitch` | F0, F1 | galeri komponen internal (halaman debug) Light/Dark cocok Figma |
| **F3 Shell** | Sidebar, TopBar, Breadcrumb, `PageScaffold`, routing `Page`, Storage (placeholder data), registri tool Indonesia | F2 | navigasi 10 halaman kosong; tema berpindah; layout responsif 900–1440 px |
| **F4 Job runner & umpan balik** | `JobRunner`, `JobPanel`, `Toast`, `ConfirmDialog`, validasi dini, `platform::reveal` | F1, F3 | job berjalan di thread, UI tak membeku; error/sukses tampil |
| **F5 Penyimpanan lokal** | `store` (settings, history, usage), Pengaturan (09), File terbaru (08), Favorit | F3, F4 | restart aplikasi → tema, pengaturan, riwayat bertahan |
| **F6 ExportBar & output logic** | `ExportTarget`, `resolve_output`, konflik/timpa, integrasi `after_done` | F4, F5 (default folder) | folder khusus bekerja untuk semua tool |
| **F7 Halaman tool Figma** | `DropZone`, `FileList`; Gabung (03) → Pisah (04, nama prefix A2 opsional) → Kompres (05, level A3) → Konversi (07, PNG A4) | F4, F6 (+ backend A2–A4) | 4 halaman cocok Figma; merge/split/compress/convert lewat job |
| **F8 Halaman pendukung** | Dashboard (01), Semua alat (02) + tab kategori + pencarian `Ctrl K`, `ToolPage` generik untuk 28 tool lainnya, Tentang (10) | F5, F7 | seluruh 32 tool terjangkau dari UI baru |
| **F9 PDF Editor** | `render_ext::render_page`, thumbnail & kanvas; mode Teks/TTD → `add_text`/`sign_pdf`; lalu `annot` Sorot/Bentuk/Gambar | F4, F6, A5, A6 | pratinjau nyata; simpan perubahan; mode tanpa backend ditandai |
| **F10 Penyempurnaan** | progress determinate (A11), pembatalan, a11y/keyboard, polish state, QA 20 frame, build release, perbarui README & `PDF Studio` deploy | semua | checklist §12 lulus |

### 10.1 Dependensi fitur (ringkas)

| Fitur | Butuh |
|---|---|
| Riwayat/Favorit | store, job success hook, F4 |
| Dashboard recent | store.history |
| Storage widget | store.history + `usage` |
| Tema tersimpan | store.settings |
| Folder default (09) | store.settings + ExportBar |
| Konfirmasi timpa | ConfirmDialog + `resolve_output` + settings |
| Search `Ctrl K` | registri tool + store.history |
| Drag-drop | DropZone + validasi ekstensi |
| Editor | A5 (render satu halaman), job runner, TextureCache, A6 |
| Progress determinate | A11 (opsional) |

### 10.2 Strategi menjaga aplikasi tetap berfungsi

- **Strangler pattern:** UI lama tetap dapat dibuka (`Page::Legacy(Tool)` / flag `--legacy`) sampai F8 selesai; baru dihapus setelah semua tool terverifikasi di UI baru dan disetujui.
- Setiap fase: simpan salinan `src/` sebelum mulai (tidak ada git; salin ke `backup\F<n>\`).
- Tidak ada penghapusan fungsi backend (termasuk `_unused`, `make_text_page_ops` — dibiarkan).

---

## 11. Risiko & mitigasi

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Glyph/ikon font berbeda | ikon hilang/beda | ikon vektor via `Painter`, bukan glyph unicode |
| Inter tidak dibundel | tampilan beda | fallback default egui; ukuran tetap |
| Layout absolut Figma vs jendela 1120×780 | konten terpotong | layout responsif: konten `min(avail, 1136)`, grid kolom adaptif, ActionBar sticky |
| PDFium tak thread-safe lintas panggilan | crash | `Pdfium` dibuat **di dalam** thread kerja per panggilan (sudah begitu di `with_pdfium`); satu job pada satu waktu |
| Texture besar (PDF banyak halaman) | memori | render per halaman, cache LRU maks ~8 texture, skala sesuai kanvas |
| Kompres Seimbang/Kuat tak mengecilkan PDF teks | ekspektasi pengguna | tampilkan ukuran sebelum/sesudah + catatan jujur; jangan klaim kualitas |
| Timpa file tak sengaja | kehilangan data | cek di UI; default tidak menimpa tanpa konfirmasi/auto-rename |
| Frame time tinggi saat banyak teks custom paint | lag | cache galley, `request_repaint_after` hanya saat perlu |
| Tanpa git | sulit rollback | backup folder per fase |
| Regresi tool lama | fungsi hilang | `selftest` + checklist 32 tool manual tiap fase |

---

## 12. Strategi verifikasi

1. `cargo build --release` + `cargo test` setiap fase (PowerShell: tambahkan `$env:USERPROFILE\.cargo\bin` ke PATH, cek `$LASTEXITCODE`).
2. Checklist **32 tool**: satu PDF contoh per tool, bandingkan output sebelum/sesudah refactor (ukuran & jumlah halaman).
3. Visual: jalankan aplikasi pada 1440×900, 1120×780, 900×600; cocokkan dengan 20 PNG di `design_reference/` (Light & Dark).
4. Persistensi: ubah tema/pengaturan → tutup → buka lagi; file `settings.ini` korup → aplikasi tetap menyala dengan default.
5. Konkurensi: jalankan job panjang (OCR/PDF→JPG besar), pindah halaman, pastikan UI tak membeku dan hasil tiba.
6. Ekspor: folder custom, folder tanpa izin, nama bentrok, path panjang, output=input.

---

## 13. Keputusan yang saya butuhkan sebelum mulai

Rekomendasi saya ditandai ✅.

| # | Keputusan | Opsi | Rekomendasi |
|---|---|---|---|
| 1 | Cakupan | (a) semua 32 tool lewat UI baru; (b) hanya yang ada di Figma | ✅ (a) |
| 2 | Dependensi baru | tanpa crate baru vs `serde_json`/`windows-sys`/`chrono` | ✅ tanpa crate baru (format teks sendiri, offset WIB tetap, storage = kuota lunak) |
| 3 | Boleh menyentuh `pdf_ops.rs` untuk A2 (prefix Split) 🔧? | ya / tidak (rename setelah split) | ✅ ya, refactor minimal + selftest |
| 4 | Kompres 3 tingkat (A3) | implementasi JPEG-recompress / satu mode saja | ✅ implementasi, dengan catatan jujur di UI |
| 5 | PDF → PNG (A4) | tambah / tunda | ✅ tambah (kecil) |
| 6 | PDF Editor | bertahap F9 (preview+Teks+TTD, lalu anotasi) / tunda | ✅ bertahap, setelah F8 |
| 7 | Ukuran jendela | default 1280×800 (min 900×600) dengan layout responsif / tetap 1120×780 | ✅ 1280×800, min tetap (ubah `main.rs` kecil) |
| 8 | Font Inter | bundle 4 TTF (OFL, ±1 MB) / default egui | ✅ bundle |
| 9 | Progress determinate (A11) 🔧 | F10 / lewati | ✅ F10, bila waktu ada |
| 10 | Tema default | ikuti sistem, fallback Light / selalu Light / selalu Dark | ✅ ikuti sistem |
| 11 | Tombol `?` | buka Tentang / bantuan singkat | ✅ buka Tentang |
| 12 | UI lama | dipertahankan sampai F8 (`--legacy`) lalu dihapus dengan persetujuan | ✅ |

## 14. Estimasi

| Fase | Ukuran relatif |
|---|---|
| F0–F1 | kecil |
| F2–F3 | sedang |
| F4–F6 | sedang |
| F7 | besar |
| F8 | besar |
| F9 | besar (opsional bertahap) |
| F10 | sedang |

---

**Status:** rencana selesai; tidak ada file di `src/`, `Cargo.toml`, atau backend yang diubah. **Menunggu persetujuan Anda** (terutama §13) sebelum F0/F1 dimulai.
