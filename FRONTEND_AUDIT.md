# FRONTEND_AUDIT.md — Audit Project PDF Studio

Tanggal audit: 21 Desember 2026
Lokasi project: `D:\Semester 5\PAI\pdf-studio`
Sifat audit: read-only. Tidak ada kode yang diubah, dihapus, atau di-refactor.
Tujuan: memetakan kondisi project saat ini, seluruh kemampuan backend, kontrak
frontend–backend, serta bagian yang perlu dikembangkan sebelum implementasi UI baru.

---

## 1. Ringkasan eksekutif

| Aspek | Kondisi saat ini |
|---|---|
| Bahasa & framework | 100% Rust (single crate `pdf-studio` v0.1.0, edition 2021), GUI **egui/eframe 0.31.1** dengan renderer **OpenGL (egui_glow/glow)** di atas **winit 0.30.13** |
| Pola aplikasi | Monolitik: satu binary desktop, satu struct `App` (40 field), satu layar, sidebar 6 grup tool + panel kanan |
| Jumlah tool | **32 tool** dalam 6 grup (Organize, Optimize, Convert to PDF, Convert from PDF, Edit PDF, Additional Tools) |
| Frontend ↔ backend | **Pemanggilan fungsi Rust langsung (in-process, sinkron, single-thread)** dari dalam handler tombol di UI thread. Tidak ada IPC, command bus, channel, async, atau progress |
| Backend PDF inti | `lopdf 0.36` (murni Rust) untuk manipulasi struktur PDF; `pdfium-render 0.8.37` + `pdfium.dll` untuk rendering; `image 0.25` untuk encode/decode gambar |
| Backend eksternal (opsional) | Tesseract (OCR), LibreOffice (Office→PDF), Argos Translate (Translate PDF), Edge/Chrome headless (HTML→PDF) — dipanggil lewat `std::process::Command` |
| Konfigurasi & penyimpanan | **Tidak ada** file konfigurasi, tidak ada persistensi state/pengaturan, tidak ada database. Path tool eksternal di-hardcode + beberapa env var override |
| Build & distribusi | `cargo build --release` (toolchain GNU `stable-x86_64-pc-windows-gnu`), hasil satu EXE ~30,4 MB + `pdfium.dll` 7,5 MB disalin manual ke folder Desktop `PDF Studio` + shortcut `.lnk`. Tidak ada installer, icon exe, version resource, atau CI |
| Tes | 4 tes otomatis backend di `src/selftest.rs` (`cargo test`), terakhir lulus 4/4 (~35 detik). Tidak ada tes UI |
| Komponen terpasang tapi belum terintegrasi | veraPDF 1.30.4 (`C:\Users\ramdh\pdf-studio-tools\verapdf\app`) dan sertifikat uji `.pfx` — **tidak ada satu baris pun di `src/` yang menyentuhnya** |

Kesimpulan singkat: backend sudah matang sebagai kumpulan fungsi murni
(`Result<String, String>`), tetapi frontend masih berupa form generik
"satu tool = satu halaman input + tombol Jalankan + kotak hasil teks".
Seluruh pekerjaan berat berjalan **memblokir UI thread**. Untuk UI baru,
lapisan yang paling perlu dibangun adalah: pemisahan state per tool, task
runner asinkron (thread + channel), cache deteksi tool eksternal, komponen
file picker/drag-drop yang konsisten, preview/thumbnail, serta akses ke
beberapa fungsi backend yang sudah ada tetapi belum diekspos ke UI.

---

## 2. Cakupan audit & file yang diperiksa

File yang dibaca lengkap:

- `Cargo.toml`, `Cargo.lock`
- `src/main.rs` (27 baris)
- `src/app.rs` (1.137 baris)
- `src/pdf_ops.rs` (1.060 baris)
- `src/convert.rs` (832 baris)
- `src/create.rs` (387 baris)
- `src/render.rs` (221 baris)
- `src/selftest.rs` (351 baris)
- `README.txt`
- Folder `assets/` (header & library PDFium, metadata build, lisensi)
- Folder instalasi `C:\Users\ramdh\OneDrive\Desktop\PDF Studio\`
- Metadata dependency (`cargo tree`) dan status tool eksternal di PC ini

Total kode Rust: **4.015 baris** dalam 7 file. Tidak ada `build.rs`,
`rust-toolchain.toml`, `.cargo/config.toml`, atau file konfigurasi tersembunyi
lain di project. Project **bukan** repository git (tidak ada folder `.git`).

---

## 3. Struktur folder project

```text
D:\Semester 5\PAI\pdf-studio\
├── Cargo.toml                 348 B     manifest crate
├── Cargo.lock                 133.040 B  lockfile (520 paket, lock version 4)
├── README.txt                 8.380 B   dokumentasi pengguna (salinan Desktop)
├── FRONTEND_AUDIT.md          (dokumen ini)
├── src\
│   ├── main.rs                614 B     entry point, deklarasi modul, opsi jendela
│   ├── app.rs                 51.625 B  seluruh GUI (Tool enum, App state, layout, aksi)
│   ├── pdf_ops.rs             38.074 B  operasi PDF inti (lopdf)
│   ├── convert.rs             37.968 B  konversi Office/HTML/PDF/terjemahan
│   ├── create.rs              13.658 B  pembuatan PDF baru (gambar, teks, formulir)
│   ├── render.rs              9.323 B   PDFium: render, JPG, redaksi, OCR
│   └── selftest.rs            13.394 B  tes otomatis (modul test-only)
├── assets\                    (tidak dikompilasi; sumber pdfium.dll & referensi)
│   ├── VERSION                MAJOR=161 MINOR=0 BUILD=8218 PATCH=0
│   ├── args.gn, revinfo.json, PDFiumConfig.cmake, LICENSE, pdfium.tgz
│   ├── bin\pdfium.dll         7.904.768 B  (identik dengan yang di Desktop)
│   ├── include\*.h            header C PDFium (fpdfview, fpdf_edit, fpdf_formfill, ...)
│   │   └── fpdfview.h.orig    salinan lama (sisa pemrosesan, tidak dipakai)
│   ├── lib\pdfium.dll.lib     115.006 B  import library (tidak dipakai build)
│   └── licenses\*.txt         lisensi pihak ketiga PDFium/Chromium
└── target\                    ~3.000,7 MB  hasil build debug + release (242 folder build)
    └── release\pdf-studio.exe 31.845.447 B
```

Catatan struktur:

- `assets/include`, `assets/lib`, `assets/pdfium.tgz` **tidak terlibat saat
  kompilasi**. Tidak ada `build.rs` maupun `bindgen`; `pdfium.dll` dimuat
  dinamis saat runtime. Folder `assets` hanya dibutuhkan di mesin developer
  sebagai sumber/cadangan `pdfium.dll` (dan salah satu kandidat pencarian path).
- Folder instalasi di Desktop saat audit:
  `PDF Studio.exe` (31.845.447 B, build 21/12/2026 18:50), `pdfium.dll`,
  `README.txt`, `About logo.svg`, plus shortcut `Desktop\PDF Studio.lnk`.
- Tidak ada pemisahan `frontend/` dan `backend/`; semuanya modul datar di `src/`.

---

## 4. Cargo.toml dan Cargo.lock

### 4.1 Manifest (`Cargo.toml`)

```toml
[package]
name = "pdf-studio"
version = "0.1.0"
edition = "2021"

[dependencies]
eframe = "0.31"
rfd = "0.15"
lopdf = "0.36"
image = "0.25"
pdfium-render = { version = "0.8", features = ["image"] }
flate2 = "1.0"
zip = { version = "2", default-features = false, features = ["deflate"] }
md-5 = "0.10"
similar = "2"

[profile.release]
opt-level = 2
```

Tidak ada `[features]`, `[build-dependencies]`, `[workspace]`, `[lib]`,
maupun `[[bin]]` kustom (binary mengikuti nama package: `pdf-studio`).

### 4.2 Versi terkunci di `Cargo.lock`

| Crate | Versi terkunci | Dipakai di kode? | Peran |
|---|---|---|---|
| `eframe` / `egui` | 0.31.1 | Ya | Framework GUI native (immediate mode) |
| `egui_glow` / `glow` | 0.31.1 / 0.16.0 | Ya (via eframe) | Renderer OpenGL |
| `egui-winit` / `winit` | 0.31.1 / 0.30.13 | Ya (via eframe) | Window & input |
| `glutin` | 0.32.3 | Ya (via eframe) | Konteks OpenGL (WGL/EGL) |
| `rfd` | 0.15.4 | Ya | Dialog file/folder native Windows (`windows-sys`) |
| `lopdf` | 0.36.0 | Ya | Parser, manipulasi, enkripsi, ekstraksi teks PDF |
| `pdfium-render` | 0.8.37 (fitur `image`) | Ya | Binding dinamis ke `pdfium.dll` |
| `image` | 0.25.10 | Ya | Decode PNG/JPG/BMP/WebP/TIFF, encode JPEG/PNG |
| `flate2` | 1.1.11 | Ya | Kompresi ulang stream (Compress PDF) |
| `zip` | 2.6.1 (deflate) | Ya | Baca/tulis OOXML (docx/xlsx/pptx) |
| `similar` | 2.7.0 | Ya | Diff teks (Compare PDF) |
| `md-5` | 0.10.6 | **Tidak** | Deklarasi dependensi tapi tidak pernah di-`use` (kemungkinan sisa rencana enkripsi manual) |
| `libloading` | 0.8.9 | Ya (via pdfium-render) | Memuat `pdfium.dll` saat runtime |
| `accesskit` | 0.17.1 | Ya (via eframe) | Aksesibilitas |
| `wgpu` / `tokio` | 24.0.5 / 1.55.0 | **Tidak aktif** | Ada di lockfile (kemungkinan dependensi opsional), `cargo tree -i` menyatakan tidak dipakai untuk target ini |

Konsekuensi:

- Menambah UI baru **tidak wajib menambah crate baru** selama tetap memakai
  egui/eframe dan `std` (thread + `mpsc`). Kandidat crate tambahan untuk UI
  baru: `serde` + `serde_json`/`ron` (persistensi pengaturan — `serde 1.0.230`
  sudah ada di lockfile secara transitif), `egui_extras` (tabel/gambar),
  `chrono`/`time` (log), atau `winresource` (build-dependency untuk icon exe).
- `md-5` bisa dibersihkan nanti (bukan bagian audit ini).

### 4.3 Toolchain

- `rustc 1.100.1 (20ddd017c 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- Target aktif: `stable-x86_64-pc-windows-gnu` (bukan MSVC).
- Catatan lingkungan: toolchain GNU di PC ini pernah diperbaiki manual dengan
  menyalin `as.exe`, `dlltool.exe`, `libintl-8.dll`, `libz-1.dll`,
  `libzstd-1.dll`, `libwinpthread-1.dll` (binutils 2.47 dari MSYS2) ke folder
  `bin`/`self-contained` milik rustup toolchain. Ini **di luar project** dan
  tidak tercatat di repo; build di mesin bersih bisa gagal dengan error
  `dlltool could not create import library` bila tidak direplikasi.

---

## 5. Framework desktop dan frontend

### 5.1 Teknologi

- **Framework**: `eframe 0.31` (wrapper resmi `egui`), mode immediate-mode GUI.
  Tidak ada HTML/CSS/JS, tidak ada WebView (wry/tao/webview2 tidak ada di
  dependency), tidak ada framework reaktif (Tauri/Slint/iced/Dioxus tidak ada).
- **Renderer**: OpenGL melalui `egui_glow` + `glow 0.16` + `glutin` (WGL/EGL).
  `wgpu` tidak aktif.
- **Windowing**: `winit 0.30.13`.
- **Dialog file**: `rfd 0.15.4` (dialog native Windows).
- **Font**: font bawaan egui (default fonts); tidak ada font kustom yang
  di-embed. Bahasa UI: Indonesia (label tombol dan pesan), judul tool tetap
  Inggris (mis. "Merge PDF").
- **Tema**: `egui::Visuals::dark()` dengan penyesuaian `item_spacing (8,8)` dan
  `button_padding (10,6)` (`app.rs:240-244`). Tidak ada tema kustom, ikon
  toolbar, animasi, atau toast.

### 5.2 Jendela (`src/main.rs`)

- Judul: `PDF Studio - Toolkit PDF Lokal`
- Ukuran awal: 1120 × 780, minimum 900 × 600 (`main.rs:17-18`)
- Atribut `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`
  → build release tidak membuka jendela konsol; build debug membuka konsol.
- Ikon jendela/EXE belum di-embed (tidak ada `.with_icon(...)` dan tidak ada
  resource compiler; `Ikon PDF Studio.ico` hanya ada di Desktop, bukan bagian
  project).
- `main()` memanggil `eframe::run_native("PDF Studio", options, ...)` dengan
  `App::new(cc)`.

### 5.3 Struktur UI saat ini (`src/app.rs`)

```text
┌─────────────────────────────┬──────────────────────────────────────────────┐
│ SidePanel kiri (225 px,     │ CentralPanel (ScrollArea vertikal)           │
│ tidak resizable, scroll)    │                                              │
│                             │  Judul tool + deskripsi                      │
│ "PDF Studio"                │  ─────────────────────────────────────────   │
│ "Lokal • Rust • Gratis"     │  Form khusus tool (match self.tool)          │
│ ─────────────────────────   │    - section(...)                            │
│ Organize PDF                │    - input_picker / output_row / out_dir_row │
│   Merge PDF ... (6 tool)    │    - DragValue / ComboBox / checkbox / teks  │
│ Optimize PDF (3 tool)       │                                              │
│ Convert to PDF (5 tool)     │  [ Jalankan ]  (180×40, tebal)               │
│ Convert from PDF (5 tool)   │                                              │
│ Edit PDF (8 tool)           │  ─────────────────────────────────────────   │
│ Additional Tools (5 tool)   │  Hasil: "Berhasil" (hijau) / "Gagal" (merah) │
│ ─────────────────────────   │  kotak monospace scroll, max tinggi 320 px   │
│ Status komponen:            │                                              │
│  pdfium.dll: OK             │                                              │
│  Tesseract (OCR): OK        │                                              │
│  LibreOffice (Office): OK   │                                              │
│  Argos (Translate): OK      │                                              │
└─────────────────────────────┴──────────────────────────────────────────────┘
```

Detail implementasi frontend:

| Bagian | Lokasi | Keterangan |
|---|---|---|
| Enum `Tool` (32 varian) | `app.rs:10-43` | Sumber tunggal daftar tool |
| Konstanta `GROUPS` | `app.rs:45-76` | 6 grup → daftar `Tool`; menentukan urutan sidebar |
| Metadata tool | `app.rs:78-193` | `title()`, `desc()`, `output_ext()`, `output_suffix()`, `is_multi_output()` |
| Struct `App` | `app.rs:195-236` | **40 field datar** untuk semua tool: `inputs`, `signature`, `output`, `out_dir`, `pages`, `order`, `ranges`, `split_mode`, `chunk`, `rotate_angle`, `pn_pos`, `pn_format`, `start_number`, `text`, `subtext`, `font_size`, `opacity`, `angle`, `color`, `x`, `y`, `width`, `height`, `margins`, `crop_mediabox`, `password`, `owner_password`, `dpi`, `quality`, `grayscale`, `edit_page`, `sign_page`, `sign_width`, `form_title`, `form_fields`, `lang`, `trans_from`, `trans_to`, `result` |
| `App::new` | `app.rs:239-290` | Set tema gelap, style, nilai awal field, lalu `reset_for_tool(MergePdf)` |
| `reset_for_tool` | `app.rs:292-362` | **Mengosongkan semua input & hasil setiap ganti tool**, lalu mengisi default khusus tool (watermark "RAHASIA", field formulir contoh, dll.) |
| `refresh_output` | `app.rs:364-394` | Penamaan output otomatis di folder file input: `<stem>_<suffix>.<ext>`, `<stem>_vs_<stemB>.txt` untuk Compare, folder input untuk Split/PDF→JPG. Tidak jalan untuk CreateForms & Validate |
| `pick_inputs` | `app.rs:396-417` | Dialog `rfd`; Compare dibatasi 2 file; filter ekstensi hanya di dialog |
| `execute` | `app.rs:444-543` | `match self.tool` → memanggil fungsi backend; satu-satunya titik komunikasi ke backend |
| `run_tool` | `app.rs:545-548` | `let res = self.execute(); self.result = Some(res);` |
| Helper UI | `app.rs:553-622` | `section`, `hint`, `input_picker`, `output_row` (teks + tombol "Ubah..."), `out_dir_row` (teks + "Pilih Folder..."), `pages_row` |
| `show_tool` | `app.rs:624-1083` | Judul, deskripsi, form per tool (match 32 varian), tombol Jalankan, kotak hasil |
| `eframe::App::update` | `app.rs:1086-1137` | Sidebar (grup, klik ganti tool, indikator status) + CentralPanel dengan `ScrollArea` |

Pola penting yang memengaruhi desain UI baru:

1. **Satu layar, satu tool aktif.** Tidak ada routing, tab, riwayat, atau
   multi-dokumen. Klik tool lain = semua input terhapus.
2. **Form ditulis manual per tool** dalam satu `match` raksasa (~440 baris).
3. **Tidak ada state per tool yang terpisah**; semua berbagi field yang sama
   (`text`, `pages`, `x/y/width/height`, `edit_page`, dll. dipakai ulang oleh
   beberapa tool dengan makna berbeda).
4. **Tidak ada drag-and-drop file** (`dropped_files` tidak dipakai).
5. **Tidak ada preview/thumbnail halaman**, tidak ada pemilihan halaman visual
   (Organize PDF, Remove, Extract, Crop, Redact, Edit, Sign semuanya berbasis
   teks angka/point).
6. **Tidak ada dialog konfirmasi overwrite**; file output langsung ditimpa
   bila sudah ada (termasuk bila path output diarahkan ke file input sendiri).
7. **Tidak ada progress bar, spinner, tombol batal, atau antrean**; selama
   `execute()` berjalan, jendela tidak merespons (lihat bagian 10).
8. **Hasil hanya teks** (`Result<String, String>`) di kotak monospace; tidak
   ada tombol "Buka folder output", "Buka file", atau link aksi lanjutan.
9. **Indikator status komponen** di sidebar memanggil `pdfium_path()`,
   `find_tesseract()`, `find_soffice()`, `find_argos()` **di setiap frame**
   (`app.rs:1110-1115`). Di PC ini aman karena path hardcode ada, tetapi bila
   komponen tidak ada di lokasi standar, tiap pengecekan bisa menjalankan
   proses `where` → berulang puluhan kali per detik. Ini perlu di-cache di UI
   baru.
10. `egui::ComboBox::from_id_source` (API lama) dipakai di 5 tempat; masih
    jalan di egui 0.31 tetapi sudah ditandai deprecated di egui (pengganti:
    `from_id_salt`).

---

## 6. Integrasi PDFium dan `pdfium.dll`

### 6.1 Aset PDFium

| Item | Nilai |
|---|---|
| Versi (`assets/VERSION`) | `161.0.8218.0` (MAJOR=161, MINOR=0, BUILD=8218, PATCH=0) |
| Revisi sumber (`revinfo.json`) | `pdfium 5eeb6e4bd09f3bc1823edf9e27b3ef61bfb31025` |
| Ukuran `pdfium.dll` | 7.904.768 byte |
| SHA-256 | `11D98455FB929224AE006EE7FF4166ACD8E251A76BD258938E8BAF8A4458D710` (identik antara `assets\bin\pdfium.dll` dan `Desktop\PDF Studio\pdfium.dll`) |
| Konfigurasi build (`assets/args.gn`) | `is_debug=false`, `is_component_build=false`, `pdf_is_standalone=true`, `pdf_enable_v8=false`, `pdf_enable_xfa=false`, `pdf_use_partition_alloc=false`, `target_cpu="x64"`, `target_os="win"`, `enable_rust=true` |
| Implikasi | Tidak ada dukungan JavaScript form & XFA (form XFA tidak dirender/diisi); cukup untuk render, OCR pipeline, redaksi, PDF→JPG |

### 6.2 Cara pemuatan (`src/render.rs`)

- `pdfium-render 0.8.37` dengan fitur `image`; library dimuat **dinamis**
  lewat `Pdfium::bind_to_library(&path)` (di bawahnya `libloading`), bukan
  link statis. Karena itu `assets/lib/pdfium.dll.lib` dan `assets/include`
  tidak dipakai saat build.
- `pdfium_candidates()` (`render.rs:8-29`) menentukan urutan pencarian
  `pdfium.dll`:
  1. `<folder exe>\pdfium.dll`
  2. `<folder exe>\assets\bin\pdfium.dll`
  3. `<folder parent exe>\assets\bin\pdfium.dll`
  4. `<folder parent exe>\pdfium.dll`
  5. `<folder grandparent exe>\assets\bin\pdfium.dll`
  6. `<cwd>\assets\bin\pdfium.dll`
  7. `<cwd>\pdfium.dll`
  8. `<cwd>\..\assets\bin\pdfium.dll`
- `pdfium_path()` mengembalikan kandidat pertama yang `exists()`.
- `with_pdfium(|pdfium| ...)` (`render.rs:35-42`) memanggil
  `bind_to_library` + `Pdfium::new` **setiap kali** fungsi render dipanggil
  (tidak ada instance global yang di-cache). Aman tetapi ada overhead kecil
  bila nanti dipakai untuk thumbnail per halaman.
- Bila `pdfium.dll` tidak ditemukan: error
  `"pdfium.dll tidak ditemukan. Letakkan pdfium.dll di folder aplikasi atau folder assets/bin proyek."`

### 6.3 Fungsi yang memakai PDFium

| Fungsi | Lokasi | Pemakaian |
|---|---|---|
| `render_pages(path, scale)` | `render.rs:45-65` | Render semua halaman → `Vec<DynamicImage>`; `scale = 1.0` berarti 72 DPI; `render_form_data(true)` |
| `pdf_to_jpg(input, out_dir, dpi, quality, grayscale)` | `render.rs:67-103` | Validasi via lopdf → render skala `dpi/72` (clamp 36–600) → JPEG kualitas 1–100, nama `<stem>_hal01.jpg`, ... |
| `redact_pdf(input, out, page, x, y_top, w, h)` | `render.rs:107-146` | Render **semua** halaman pada skala 2.0 (144 DPI), hitamkan area di halaman target, susun ulang PDF gambar JPEG kualitas 90 |
| `ocr_pdf(input, out, lang)` | `render.rs:177-221` | Render 300 DPI → PNG per halaman → Tesseract `-l <lang> pdf` → gabung via `lopdf::assemble` |

Catatan: fungsi render mengembalikan `DynamicImage` sehingga **siap dipakai
untuk thumbnail/preview UI baru** tanpa menambah dependency.

---

## 7. Seluruh source code Rust (per modul)

| Modul | Baris | Peran | Ketergantungan utama |
|---|---:|---|---|
| `main.rs` | 27 | Entry point, deklarasi modul, opsi viewport, `run_native` | `eframe`, `app` |
| `app.rs` | 1.137 | Seluruh GUI: `Tool`, `GROUPS`, `App` state, form per tool, dispatch `execute()` | `eframe::egui`, `rfd`, semua modul backend |
| `pdf_ops.rs` | 1.060 | Operasi PDF inti berbasis `lopdf`: parse halaman, salin halaman, merge/split/remove/extract/organize, overlay teks/gambar, rotasi, nomor halaman, watermark, tambah teks, crop, enkripsi/dekripsi, tanda tangan visual, kompresi, perbaikan, ekstraksi teks, compare, validasi, PDF/A | `lopdf`, `flate2`, `image`, `similar` |
| `create.rs` | 387 | Membuat PDF baru dari nol: gambar→PDF (mode A4/scan & ukuran asli), render→PDF, teks→PDF, formulir statis | `lopdf`, `image`, `pdf_ops::save_doc` |
| `convert.rs` | 832 | Office→PDF (LibreOffice + fallback ekstraksi OOXML), HTML→PDF (browser headless + fallback teks), PDF→DOCX/XLSX/PPTX, Translate PDF (Argos CLI) | `zip`, `lopdf` (via `load_doc`), `create::text_to_pdf`, proses eksternal |
| `render.rs` | 221 | Pemuatan PDFium dinamis, render halaman, PDF→JPG, redaksi raster, OCR (Tesseract) | `pdfium-render`, `image`, `lopdf::assemble` |
| `selftest.rs` | 351 | 4 tes integrasi backend (`#[cfg(test)]`) | semua modul |

Fungsi privat penting yang perlu diketahui calon pengembang UI:

- `pdf_ops::page_box(doc, page_id)` & `crop_box(...)` (`pdf_ops.rs:477-495`) —
  **privat**; dibutuhkan bila UI ingin menampilkan ukuran halaman atau
  menempatkan overlay secara visual.
- `pdf_ops::overlay_text` (`pdf_ops.rs:498-526`) — mesin overlay teks
  (font Helvetica + ExtGState alpha + `add_page_contents`).
- `pdf_ops::effective_resources`, `add_font_resource`, `add_gs_resource`,
  `add_image_xobject`, `pdf_escape`, `parse_pages` (publik),
  `dedup`/`pages_or_all` (privat).
- `create::wrap_line`, `create::build_image_pdf`, `create::save_new`.
- `convert::path_to_file_url`, `read_zip_entry`, `zip_entry_names`,
  `write_zip`, `extract_tag_texts`, `docx_to_text`, `pptx_to_slide_texts`,
  `xlsx_to_text`, `html_to_text`, `ppt_slide_xml`, `ppt_theme_xml`,
  `argos_translate_text`.
- `render::with_pdfium`.

Kode mati / sisa yang tercatat (tidak mengganggu, kandidat pembersihan nanti):

- `pdf_ops::make_text_page_ops` (`pdf_ops.rs:1039`) — publik, tidak dipanggil.
- `pdf_ops::_unused` (`pdf_ops.rs:1060`) — placeholder.
- `convert::_keep_cursor_import` (`convert.rs:829-832`) — menjaga import `Cursor`.
- `assets/include/fpdfview.h.orig` — salinan header lama.
- Dependency `md-5` tidak terpakai.

---

## 8. Inventaris fungsi backend (API publik)

### 8.1 Kontrak umum

Hampir semua fungsi operasi memakai pola seragam:

```rust
pub fn nama_operasi(input: &Path, out: &Path, /* parameter primitif */) -> Result<String, String>
```

- `Ok(String)` = pesan sukses **berbahasa Indonesia yang siap ditampilkan**
  (biasanya diawali `"Berhasil: <path> (<ukuran>)"`, diikuti baris catatan).
  Bukan data terstruktur.
- `Err(String)` = pesan error berbahasa Indonesia yang siap ditampilkan
  (termasuk panduan pemasangan tool eksternal bila komponen tidak ada).
- Semua fungsi **blocking dan sinkron**; tidak ada callback progress, token
  pembatalan, atau streaming output.
- Semua parameter input berupa path/string/primitif (mudah dipindahkan ke
  thread lain dengan `move`), tidak ada state global yang di-share.
- PDF terenkripsi ditolak oleh `load_doc` dengan pesan untuk memakai
  "Unlock PDF" dulu (kecuali `unlock_pdf`, `validate_pdf`, `repair_pdf` yang
  memuat `Document::load` sendiri).

### 8.2 `pdf_ops.rs` — operasi PDF inti (lopdf, murni Rust)

| Fungsi | Baris | Input | Output | Catatan perilaku |
|---|---|---:|---|---|
| `human_size(n: u64) -> String` | 13 | byte | `"1.2 MB"` / `"34.5 KB"` / `"512 B"` | Helper format |
| `load_doc(path) -> Result<Document, String>` | 23 | path | `Document` | Tolak PDF terenkripsi dengan pesan terarah |
| `save_doc(doc, out) -> Result<String, String>` | 34 | `Document`, path | pesan sukses + ukuran | Membuat parent dir; **menimpa** file yang ada |
| `parse_pages(spec, total) -> Result<Vec<u32>, String>` | 48 | `"1,3,5-8"`; kosong/`"semua"`/`"all"` = semua | daftar 1-based | Mendukung rentang terbalik (`8-5`), validasi batas |
| `assemble(parts) -> Result<Document, String>` | 162 | `Vec<(Document, Vec<u32>)>` | `Document` baru | Inti merge/split/extract/organize/OCR. Menyalin seluruh objek sumber, menyetel `Parent`, mewarisi `MediaBox/CropBox/Resources/Rotate`; katalog dibuat ulang → **bookmark/outline, AcroForm, nama tujuan, metadata, lampiran tidak terbawa**; trailer `Encrypt/Prev/XRefStm/Info/ID` dibuang |
| `merge_pdfs(inputs, out)` | 227 | ≥2 path PDF | pesan | Urutan sesuai `inputs` |
| `enum SplitMode { EachPage, Ranges(String), EveryN(usize) }` | 244 | — | — | — |
| `split_pdf(input, out_dir, mode)` | 250 | path, folder, mode | pesan jumlah file | Nama file `{stem}_hal{n}.pdf` atau `{stem}_bagian{n}.pdf` |
| `remove_pages(input, out, pages_spec)` | 291 | path, path, spec | pesan | Tidak boleh menghapus semua halaman |
| `extract_pages(input, out, pages_spec)` | 305 | path, path, spec | pesan | Urutan mengikuti spec |
| `organize_pdf(input, out, order_spec)` | 316 | path, path, spec | pesan | Spec boleh mengulang halaman; duplikat tidak di-dedup di sini |
| `pdf_escape_public(text) -> String` | 473 | teks | string ter-escape | Hanya ASCII printable + spasi; karakter lain → `'?'` |
| `rotate_pdf(input, out, pages_spec, angle)` | 528 | kelipatan 90 | pesan | Menambah `/Rotate` (mod 360) |
| `add_page_numbers(input, out, pages_spec, pos, format, start, size)` | 547 | pos 0–3 (bawah-tengah, bawah-kanan, atas-tengah, atas-kanan); format 0–3 (`1`, `Halaman 1`, `1 / N`, `Halaman 1 dari N`) | pesan | Overlay Helvetica; estimasi lebar `chars * size * 0.5` |
| `add_watermark(input, out, pages_spec, text, size, opacity, angle, color)` | 585 | teks, ukuran, opacity 0.02–1.0, sudut 0–90, RGB 0–1 | pesan | Overlay dengan ExtGState alpha; 0° & 90° di tengah, sudut lain di kiri-bawah (0.12w, 0.25h) |
| `add_text(input, out, page, text, x, y, size, color)` | 627 | halaman 1-based, teks multi-baris, koordinat pt dari kiri-bawah | pesan | Overlay Helvetica; leading 1.25× ukuran; hanya menambah, tidak mengubah teks lama |
| `crop_pdf(input, out, pages_spec, margins [l,b,r,t], crop_mediabox)` | 661 | margin pt | pesan | Basis CropBox bila ada, else MediaBox; sisa area minimal 10 pt |
| `unlock_pdf(input, out, password)` | 694 | password | pesan | Error bila tidak terenkripsi / password salah |
| `protect_pdf(input, out, user_password, owner_password)` | 707 | password | pesan | RC4 128-bit (`EncryptionVersion::V2`), semua permission diizinkan (hanya mengunci pembukaan); membuat `/ID` bila belum ada |
| `sign_pdf(input, out, signature_image, page: Option<u32>, name, width)` | 747 | PNG/JPG, halaman (None = terakhir), nama opsional, lebar pt | pesan | XObject gambar `SigImg` di kanan-bawah (margin 36 pt); alpha diratakan ke latar putih; nama 9 pt di bawah gambar; **visual saja, bukan tanda tangan digital PKI** |
| `compress_pdf(input, out)` | 796 | path | pesan + ukuran sebelum/sesudah/hemat | Prune objek, re-flate stream (`Compression::best`) bila lebih kecil ≥19 byte, buang `Info` & `Metadata` dari trailer, renumber. Lossless |
| `repair_pdf(input, out)` | 837 | path | pesan | Bila gagal parse: potong sampai `%%EOF` terakhir lalu `load_mem`; prune + renumber; tolak PDF terenkripsi |
| `extract_pages_text(doc) -> Vec<String>` | 872 | `&Document` | teks per halaman | `doc.extract_text(&[p])` per halaman |
| `compare_pdfs(a, b, report_out: Option<&Path>)` | 882 | 2 PDF, opsional path laporan | ringkasan + diff per halaman | Berbasis teks (`similar::TextDiff::from_lines`), tandai `+`/`-`/spasi; menulis `.txt` bila diminta |
| `validate_pdf(path)` | 941 | path | laporan teks | Cek versi, enkripsi, jumlah halaman/objek, `MediaBox`, `Contents`, `Resources`, referensi menggantung, `/Root`; **bukan** validasi PDF/A |
| `pdf_to_pdfa(input, out)` | 1004 | path | pesan + catatan best-effort | Set versi 1.4, tambah XMP `pdfaid:part 1 / conformance B`, Info Producer/Creator. Tidak embed font / output intent. Sudah diuji dengan veraPDF 1b → **FAIL** |
| `make_text_page_ops(...) -> Vec<u8>` | 1039 | — | content stream | Tidak dipakai |
| `_unused(...)` | 1060 | — | — | Placeholder |

### 8.3 `create.rs` — pembuatan PDF baru

| Fungsi | Baris | Input | Output | Catatan |
|---|---:|---|---|---|
| `const A4_W = 595.28`, `A4_H = 841.89` | 9-10 | — | — | Ukuran A4 dalam point |
| `images_to_pdf(inputs, out, fit_a4, margin, grayscale)` | 118 | daftar path gambar, mode, margin, grayscale | pesan | `fit_a4=true` (Scan to PDF): halaman A4, gambar di tengah dengan margin (UI memakai 24 pt), opsi grayscale; `fit_a4=false` (JPG to PDF): halaman mengikuti gambar (96 px = 72 pt). JPEG kualitas 85. Format didukung mengikuti crate `image` (jpg, png, bmp, webp, tiff, dll.) |
| `images_to_pdf_from_images(images, out, px_per_pt, quality)` | 171 | `&[DynamicImage]` | pesan | Dipakai redaksi (skala 2.0, kualitas 90) |
| `text_to_pdf(pages, out)` | 238 | `&[String]` per halaman | pesan | A4, Helvetica 11 pt, leading 15.5, margin 50 pt, wrap 92 karakter, pecah otomatis ke halaman baru. **ASCII-only** (non-ASCII → `'?'`). Dipakai Translate, fallback Office/HTML, dan tes |
| `create_form_pdf(out, title, fields)` | 302 | judul, nama field | pesan | Formulir **statis**: judul, label, kotak persegi panjang, footer "Halaman X dari Y - dibuat dengan PDF Studio"; baris 54 pt; multi-halaman. Bukan AcroForm interaktif |

### 8.4 `convert.rs` — konversi & terjemahan

| Fungsi | Baris | Input | Output | Catatan |
|---|---:|---|---|---|
| `xml_escape`, `decode_entities` | 9, 25 | teks | teks | Helper XML/HTML |
| `find_soffice() -> Option<PathBuf>` | 93 | — | path `soffice.exe` | Cek `C:\Program Files\LibreOffice\program\soffice.exe`, `(x86)`, lalu `where soffice`. Tidak ada env override |
| `find_browser() -> Option<PathBuf>` | 114 | — | path browser | Urutan: Edge (x86/PF), Chrome (x86/PF), Chrome LOCALAPPDATA |
| `office_to_pdf(input, out)` | 346 | `.docx/.doc/.pptx/.ppt/.xlsx/.xls` | pesan | Bila LibreOffice ada: `--headless --norestore -env:UserInstallation=file:///<temp profile> --convert-to pdf --outdir <temp>` lalu salin hasil. Bila tidak ada: fallback ekstraksi teks OOXML (docx/pptx/xlsx) → `text_to_pdf`; format lama `.doc/.ppt/.xls` ditolak. Jika LibreOffice ada tapi gagal, **jatuh ke fallback teks** untuk docx/pptx/xlsx |
| `html_to_pdf(input, out)` | 397 | `.html/.htm` | pesan | Browser headless: `--headless=new --disable-gpu --no-first-run --no-default-browser-check --no-pdf-header-footer --user-data-dir=<temp> --print-to-pdf=<out> file:///...`. Bila gagal/tidak ada browser: `html_to_text` (buang `<script>/<style>`, ubah tag blok jadi baris) → `text_to_pdf` |
| `pdf_to_docx(input, out)` | 434 | PDF | pesan | Tulis ZIP OOXML minimal (`[Content_Types].xml`, `_rels/.rels`, `word/document.xml`). **Teks saja**, 1 paragraf per baris, page break antar halaman, A4 margin 1 inci |
| `pdf_to_xlsx(input, out)` | 487 | PDF | pesan | ZIP OOXML minimal; semua baris teks di kolom A, diawali penanda `=== Halaman N ===`. **Teks saja** |
| `pdf_to_pptx(input, out)` | 583 | PDF | pesan | ZIP OOXML lengkap (presentation, master, layout, theme). 1 halaman = 1 slide, maksimal 24 baris & 120 karakter per baris. **Teks saja** |
| `find_argos() -> Option<PathBuf>` | 700 | — | path `argos-translate.exe` | Urutan: env `ARGOS_TRANSLATE` → `%USERPROFILE%\pdf-studio-tools\argos\Scripts\argos-translate.exe` → `%LOCALAPPDATA%\Programs\argos-translate\Scripts\argos-translate.exe` → `where argos-translate` |
| `translate_pdf(input, out, from, to)` | 787 | kode bahasa `"en"`/`"id"` | pesan | Tolak `from == to` dan bahasa lain. Ekstrak teks per halaman → panggil Argos CLI **satu proses per halaman** (stdin teks, stdout terjemahan; env `PYTHONUTF8=1`, `PYTHONIOENCODING=utf-8`, `ARGOS_DEVICE_TYPE=cpu`, `KMP_DUPLICATE_LIB_OK=TRUE`, `CREATE_NO_WINDOW`) → `text_to_pdf`. PDF tanpa teks → error sarankan OCR dulu |

Catatan eksternal yang dipanggil lewat `Command`:

| Proses | Dipanggil dari | Flag jendela konsol |
|---|---|---|
| `soffice.exe` | `office_to_pdf` | Tidak diset (bisa memunculkan kilatan konsol) |
| `msedge.exe` / `chrome.exe` | `html_to_pdf` | Tidak diset |
| `tesseract.exe` | `ocr_pdf` | Tidak diset |
| `argos-translate.exe` | `argos_translate_text` | `CREATE_NO_WINDOW` (0x08000000) |

### 8.5 `render.rs` — PDFium, redaksi, OCR

| Fungsi | Baris | Catatan |
|---|---:|---|
| `pdfium_candidates()`, `pdfium_path()`, `with_pdfium()` | 8, 31, 35 | Lihat bagian 6 |
| `render_pages(path, scale)` | 45 | Lihat bagian 6 |
| `pdf_to_jpg(...)` | 67 | Lihat bagian 6 |
| `redact_pdf(...)` | 107 | Lihat bagian 6; koordinat `x, y_top, w, h` dalam point relatif terhadap kiri-atas halaman |
| `find_tesseract()` | 148 | Env `TESSERACT_PATH` → `C:\Program Files\Tesseract-OCR\tesseract.exe` → `(x86)` → `where tesseract` |
| `ocr_pdf(input, out, lang)` | 177 | 300 DPI; folder temp `%TEMP%\pdfstudio_ocr_<pid>`; `lang` kosong → `eng`; Tesseract per halaman menghasilkan PDF → digabung `assemble` → `save_doc`; folder temp dihapus di akhir (bila gagal di tengah, folder temp bisa tertinggal) |

### 8.6 Fungsi backend yang sudah ada tetapi belum dipakai UI

| Fungsi | Potensi untuk UI baru |
|---|---|
| `render::render_pages` | Thumbnail halaman, preview sebelum/sesudah, pemilihan halaman visual |
| `pdf_ops::assemble` + `parse_pages` | Organize PDF berbasis grid drag-and-drop; split visual |
| `pdf_ops::extract_pages_text` | Preview teks, pencarian, Compare berdampingan |
| `create::images_to_pdf_from_images` | Alur "gabung gambar menjadi halaman" kustom |
| `render::pdfium_candidates` / `with_pdfium` | Diagnostik lokasi DLL / render per halaman dengan kontrol penuh |
| `pdf_ops::validate_pdf` (baru dipakai) | Hasilnya masih teks bebas; UI baru bisa menampilkan kartu status jika diformat |
| `convert::find_browser` | Indikator status browser di UI |
| `pdf_ops::make_text_page_ops`, `_unused` | Tidak relevan (kandidat hapus) |

---

## 9. Pemetaan 32 tool: UI saat ini → fungsi backend

Legenda status: ✅ berfungsi lokal penuh (murni Rust) · 🧩 berfungsi, butuh komponen eksternal · ⚠️ berfungsi dengan keterbatasan yang disengaja/didokumentasikan.

### Organize PDF

| Tool | Fungsi backend | Input UI saat ini | Output | Status & batasan |
|---|---|---|---|---|
| Merge PDF | `pdf_ops::merge_pdfs` | Pilih beberapa PDF (min 2) | 1 PDF `<stem>_gabungan.pdf` | ✅ Urutan = urutan pilih; bookmark/form/metadata tidak terbawa |
| Split PDF | `pdf_ops::split_pdf` | 1 PDF; mode: per halaman / rentang (`1-3,4-6`) / setiap N; folder output | Banyak PDF di folder | ✅ Nama `_hal{n}.pdf` / `_bagian{n}.pdf` |
| Remove Pages | `pdf_ops::remove_pages` | 1 PDF; spec halaman | 1 PDF `_hapus.pdf` | ✅ |
| Extract Pages | `pdf_ops::extract_pages` | 1 PDF; spec halaman | 1 PDF `_ekstrak.pdf` | ✅ |
| Organize PDF | `pdf_ops::organize_pdf` | 1 PDF; teks urutan (`3,1,2,4-6`) | 1 PDF `_urut.pdf` | ✅ Berbasis teks, belum visual/drag-drop |
| Scan to PDF | `create::images_to_pdf(fit_a4=true, margin=24)` | Banyak gambar (jpg, jpeg, png, bmp, webp, tif, tiff); checkbox grayscale | 1 PDF `_scan.pdf` | ✅ Halaman A4, JPEG q85 |

### Optimize PDF

| Tool | Fungsi backend | Input UI | Output | Status & batasan |
|---|---|---|---|---|
| Compress PDF | `pdf_ops::compress_pdf` | 1 PDF | 1 PDF `_kompres.pdf` | ✅ Lossless; hemat tergantung struktur; `Info`/`Metadata` dibuang |
| Repair PDF | `pdf_ops::repair_pdf` | 1 PDF | 1 PDF `_perbaikan.pdf` | ✅ Hanya kerusakan ringan (truncate ke `%%EOF` terakhir); PDF berpassword ditolak |
| OCR PDF | `render::ocr_pdf` | 1 PDF; teks bahasa (`eng`, `ind`, `eng+ind`) | 1 PDF `_ocr.pdf` | 🧩 Tesseract 5.4.0 terpasang (`eng`, `ind`, `osd`); 300 DPI; hasil gambar + lapisan teks; lambat untuk dokumen banyak halaman |

### Convert to PDF

| Tool | Fungsi backend | Input UI | Output | Status & batasan |
|---|---|---|---|---|
| JPG to PDF | `create::images_to_pdf(fit_a4=false)` | Banyak gambar (jpg, jpeg, png, bmp, webp) | 1 PDF `_gambar.pdf` | ✅ Ukuran halaman mengikuti gambar (96 px = 72 pt) |
| Word to PDF | `convert::office_to_pdf` | 1 file `.docx`/`.doc` | 1 PDF `<stem>.pdf` (di folder input) | 🧩 LibreOffice 26.8.3.1 terpasang → format asli dipertahankan; fallback teks bila tidak ada |
| PowerPoint to PDF | `convert::office_to_pdf` | 1 file `.pptx`/`.ppt` | `<stem>.pdf` | 🧩 Idem |
| Excel to PDF | `convert::office_to_pdf` | 1 file `.xlsx`/`.xls` | `<stem>.pdf` | 🧩 Idem |
| HTML to PDF | `convert::html_to_pdf` | 1 file `.html`/`.htm` | `<stem>.pdf` | 🧩 Edge/Chrome headless; fallback teks |

Catatan penamaan: tool Office/HTML memakai `output_suffix() = ""` sehingga
output default adalah `<stem>.pdf` di folder yang sama dengan input. Bila file
`<stem>.pdf` sudah ada (atau input berada di folder yang sama dengan PDF
lain bernama sama), file akan **ditimpa tanpa konfirmasi**.

### Convert from PDF

| Tool | Fungsi backend | Input UI | Output | Status & batasan |
|---|---|---|---|---|
| PDF to JPG | `render::pdf_to_jpg` | 1 PDF; DPI 36–600; kualitas 1–100; grayscale; folder output | Banyak JPG `_hal01.jpg`, ... | ✅ Butuh `pdfium.dll` |
| PDF to Word | `convert::pdf_to_docx` | 1 PDF | `<stem>.docx` | ⚠️ Teks saja; gambar/tabel/tata letak hilang |
| PDF to PowerPoint | `convert::pdf_to_pptx` | 1 PDF | `<stem>.pptx` | ⚠️ Teks saja; maks 24 baris/slide |
| PDF to Excel | `convert::pdf_to_xlsx` | 1 PDF | `<stem>.xlsx` | ⚠️ Teks saja; kolom A |
| PDF to PDF/A | `pdf_ops::pdf_to_pdfa` | 1 PDF | `<stem>_pdfa.pdf` | ⚠️ Best-effort; gagal validasi veraPDF 1b; belum embed font/output intent |

### Edit PDF

| Tool | Fungsi backend | Input UI | Output | Status & batasan |
|---|---|---|---|---|
| Rotate PDF | `pdf_ops::rotate_pdf` | 1 PDF; halaman; sudut 90/180/270 | `_rotasi.pdf` | ✅ |
| Add Page Numbers | `pdf_ops::add_page_numbers` | 1 PDF; halaman; posisi (4); format (4); mulai dari; ukuran font 4–72 | `_nomor.pdf` | ✅ ASCII-only |
| Add Watermark | `pdf_ops::add_watermark` | 1 PDF; halaman; teks; ukuran 8–200; warna RGB; transparansi 0.05–1.0; sudut 0–90 | `_watermark.pdf` | ✅ ASCII-only; posisi diagonal tidak di tengah persis |
| Edit PDF | `pdf_ops::add_text` | 1 PDF; halaman; teks multiline; X, Y (dari kiri-bawah); ukuran 4–200; warna | `_edit.pdf` | ⚠️ Hanya menambah teks Helvetica; teks lama tidak bisa diubah/dihapus; non-ASCII → `?` |
| Crop PDF | `pdf_ops::crop_pdf` | 1 PDF; halaman; margin kiri/bawah/kanan/atas (pt); checkbox MediaBox | `_crop.pdf` | ✅ Berbasis angka, belum visual |
| Unlock PDF | `pdf_ops::unlock_pdf` | 1 PDF; password | `_terbuka.pdf` | ✅ |
| Protect PDF | `pdf_ops::protect_pdf` | 1 PDF; password pengguna; password owner opsional | `_terkunci.pdf` | ✅ RC4 128-bit; semua izin diberikan (hanya password buka) |
| Sign PDF | `pdf_ops::sign_pdf` | 1 PDF; gambar PNG/JPG; halaman (0 = terakhir); lebar 30–600 pt; nama opsional | `_ttd.pdf` | ⚠️ Tanda tangan **visual** di kanan-bawah; alpha PNG diratakan putih; bukan PKI |

### Additional Tools

| Tool | Fungsi backend | Input UI | Output | Status & batasan |
|---|---|---|---|---|
| Compare PDF | `pdf_ops::compare_pdfs` | 2 PDF; path laporan `.txt` | Laporan teks + `.txt` `<stemA>_vs_<stemB>.txt` | ⚠️ Berbasis teks, bukan piksel/tampilan |
| Redact PDF | `render::redact_pdf` | 1 PDF; halaman; X, Y (dari atas), lebar, tinggi (pt) | `_redaksi.pdf` | ⚠️ Semua halaman dirasterisasi 144 DPI → ukuran membesar, teks hilang; butuh `pdfium.dll` |
| Create PDF Forms | `create::create_form_pdf` | Judul; nama field (satu per baris) | `formulir.pdf` (di cwd, bisa diubah) | ⚠️ Statis, bukan field interaktif |
| Validate PDF | `pdf_ops::validate_pdf` | 1 PDF | Teks di kotak hasil (tanpa file output) | ✅ Struktur dasar; bukan validasi PDF/A |
| Translate PDF | `convert::translate_pdf` | 1 PDF; bahasa dari/ke (`en`/`id`) + tombol tukar | `_terjemahan.pdf` | 🧩 Argos 1.11.0 + model en↔id terpasang (dengan patch Stanza); hasil PDF teks baru A4, tata letak hilang; 1 proses Python per halaman (lambat) |

Ringkasan status: **32 tool** = 17 murni Rust penuh (✅), 6 butuh komponen
eksternal yang sudah terpasang (🧩: OCR via Tesseract, Word/PPT/Excel via
LibreOffice, HTML via Edge/Chrome, Translate via Argos), 9 dengan keterbatasan
yang didokumentasikan (⚠️: PDF→Word/PPT/Excel, PDF/A, Edit PDF, Sign PDF,
Compare, Redact, Create Forms).

---

## 10. Sistem komunikasi frontend ↔ backend

### 10.1 Alur aktual

```text
Klik tombol "Jalankan" (egui, di dalam App::update → show_tool)
        │
        ▼
App::run_tool()                         app.rs:545
        │  let res = self.execute();    ← sinkron, di UI thread
        ▼
App::execute() -> Result<String,String> app.rs:444
        │  match self.tool { ... }      ← memanggil fungsi backend langsung
        ▼
pdf_ops::* / create::* / convert::* / render::*
        │  (lopdf, image, pdfium.dll, atau Command ke tool eksternal)
        ▼
Ok(String) | Err(String)  berbahasa Indonesia, siap tampil
        │
        ▼
self.result = Some(res) → ditampilkan di kotak hasil (hijau/merah)
```

- **Tidak ada lapisan IPC/API**: tidak ada HTTP server lokal, tidak ada
  command pattern, tidak ada serialisasi pesan. `app.rs` adalah satu-satunya
  pemanggil backend.
- **Tidak ada komunikasi balik** dari backend ke UI selain nilai kembali.
  Backend tidak tahu apa-apa tentang egui.
- **Tidak ada threading**: `std::thread`, `mpsc`, `tokio`, `async/await`, dan
  `ctx.request_repaint()` tidak muncul di `src/`. `execute()` berjalan di UI
  thread di dalam handler klik.
- **Implikasi**: selama operasi berat (OCR 300 DPI, LibreOffice start-up,
  Argos per halaman, render banyak halaman, kompresi PDF besar), jendela
  membeku (tidak repaint, tidak bisa digeser/ditutup dengan normal, tidak ada
  indikator sibuk). Ini adalah keterbatasan terbesar frontend saat ini dan
  alasan utama perlunya task runner di UI baru.
- **Penanganan error**: semua error menjadi string yang ditampilkan apa adanya
  di kotak merah "Gagal". Tidak ada klasifikasi error (kode/jenis), tidak ada
  retry, tidak ada log ke file.
- **Hasil sukses**: string di kotak hijau "Berhasil". Pesan sering memuat path
  output dan ukuran file, tetapi UI tidak menawarkan aksi lanjutan (buka file,
  buka folder, ulangi dengan pengaturan lain).

### 10.2 Ketergantungan UI → backend per field `App`

| Field `App` | Dipakai oleh tool | Diteruskan ke |
|---|---|---|
| `inputs` | Semua | path input pertama (atau semua untuk Merge/JPG/Scan) |
| `signature` | Sign PDF | `sign_pdf(..., signature_image, ...)` |
| `output` | Semua kecuali Split, PDF→JPG, Validate | `out_path()` |
| `out_dir` | Split PDF, PDF to JPG | `out_dir_path()` |
| `pages` | Remove, Extract, Rotate, Page Numbers, Watermark, Crop | `pages_spec` |
| `order` | Organize PDF | `order_spec` |
| `ranges`, `split_mode`, `chunk` | Split PDF | `SplitMode` |
| `rotate_angle` | Rotate PDF | `angle` |
| `pn_pos`, `pn_format`, `start_number` | Add Page Numbers | `pos`, `format`, `start` |
| `text` | Add Watermark, Edit PDF | teks overlay |
| `subtext` | Sign PDF | nama di bawah tanda tangan |
| `font_size` | Page Numbers, Watermark, Edit PDF | ukuran font (dipakai ulang 3 tool) |
| `opacity`, `angle`, `color` | Watermark; `color` juga Edit PDF | parameter overlay |
| `x`, `y`, `width`, `height` | Edit PDF (x, y), Redact PDF (x, y, width, height) | koordinat |
| `margins`, `crop_mediabox` | Crop PDF | margin & flag |
| `password`, `owner_password` | Unlock / Protect PDF | password |
| `dpi`, `quality`, `grayscale` | PDF to JPG (dpi, quality, grayscale); Scan to PDF (grayscale) | parameter render/gambar |
| `edit_page` | Edit PDF, Redact PDF | nomor halaman |
| `sign_page`, `sign_width` | Sign PDF | halaman & lebar |
| `form_title`, `form_fields` | Create Forms | judul & field |
| `lang` | OCR PDF | bahasa Tesseract |
| `trans_from`, `trans_to` | Translate PDF | kode bahasa |
| `result` | Semua | kotak hasil |

---

## 11. Sistem konfigurasi dan penyimpanan lokal

### 11.1 Yang ada

- **Tidak ada file konfigurasi aplikasi** (tidak ada `settings.json`,
  registry, atau folder di `%APPDATA%`/`%LOCALAPPDATA%` milik PDF Studio).
- **Tidak ada persistensi** ukuran/posisi jendela, tool terakhir, folder
  terakhir, atau nilai form. Fitur `persistence` eframe tidak diaktifkan
  (`persistence`/`ron` tidak ada di lockfile).
- **Tidak ada riwayat pekerjaan / log** ke file.
- Semua state hidup di memori (`App`) dan hilang saat aplikasi ditutup atau
  saat ganti tool (`reset_for_tool`).

### 11.2 Konfigurasi implisit (hardcoded + environment variable)

| Komponen | Lokasi dicari | Override |
|---|---|---|
| `pdfium.dll` | Lihat urutan di bagian 6.2 | — (hanya penempatan file) |
| Tesseract | `TESSERACT_PATH` → `C:\Program Files\Tesseract-OCR\tesseract.exe` → `(x86)` → `where tesseract` | `TESSERACT_PATH` |
| LibreOffice | `C:\Program Files\LibreOffice\program\soffice.exe` → `(x86)` → `where soffice` | — |
| Browser (HTML→PDF) | Edge/Chrome di Program Files (x86)/Program Files, Chrome di LOCALAPPDATA | — |
| Argos Translate | `ARGOS_TRANSLATE` → `%USERPROFILE%\pdf-studio-tools\argos\Scripts\argos-translate.exe` → `%LOCALAPPDATA%\Programs\argos-translate\Scripts\argos-translate.exe` → `where argos-translate` | `ARGOS_TRANSLATE` |
| Model Argos | `C:\Users\ramdh\.local\share\argos-translate\packages\translate-en_id-1_9` & `translate-id_en-1_9` (dikelola Argos, bukan aplikasi) | `ARGOS_PACKAGES_DIR` (milik Argos) |
| veraPDF 1.30.4 | `C:\Users\ramdh\pdf-studio-tools\verapdf\app\verapdf.bat` | **Tidak dipanggil aplikasi** |
| Sertifikat uji `.pfx` | `C:\Users\ramdh\pdf-studio-tools\test-signer.pfx` | **Tidak dipakai aplikasi** |

Variabel lingkungan yang diset aplikasi saat memanggil Argos:
`PYTHONUTF8=1`, `PYTHONIOENCODING=utf-8`, `ARGOS_DEVICE_TYPE=cpu`,
`KMP_DUPLICATE_LIB_OK=TRUE`.

### 11.3 Penyimpanan file & folder sementara

| Lokasi | Kapan dibuat | Pembersihan |
|---|---|---|
| Folder yang sama dengan file input (default output) | Saat `refresh_output` | — (file output permanen) |
| `%TEMP%\pdfstudio_ocr_<pid>\` (PNG + PDF per halaman) | OCR PDF | Dihapus di akhir; tidak dihapus bila error di tengah proses |
| `%TEMP%\pdfstudio_lo_<pid>\` (profil LibreOffice + hasil PDF) | Office→PDF | Dihapus setelah selesai/gagal |
| `%TEMP%\pdfstudio_browser_<pid>\` (profil browser) | HTML→PDF | Dihapus setelah selesai/gagal |
| `%TEMP%\pdfstudio_test_<nama>_<pid>\` | Tes otomatis (`cargo test`) | Tidak dibersihkan otomatis (sisa folder tes di `%TEMP%`) |

Tidak ada penggunaan direktori khusus aplikasi (mis. `%LOCALAPPDATA%\PDF
Studio\`). Bila dua instance aplikasi berjalan bersamaan, folder temp
`<pid>` aman karena memakai PID, tetapi tidak ada penguncian file output.

---

## 12. Sistem build dan distribusi aplikasi Windows

### 12.1 Build

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
cargo build --release          # → target\release\pdf-studio.exe
cargo test                     # 4 tes backend, butuh pdfium.dll + tool eksternal
```

- Profil release: `opt-level = 2` (tidak ada `lto`, `codegen-units`, `strip`,
  `panic` khusus).
- Output release: `target\release\pdf-studio.exe` = **31.845.447 byte**
  (~30,4 MB), sama persis dengan `Desktop\PDF Studio\PDF Studio.exe` saat audit.
- `cargo test` terakhir: 4 lulus, 0 gagal, ~35 detik:
  1. `test_core_pdf_operations` — validate, extract, merge, remove, organize,
     split (3 mode), rotate, page numbers, watermark, add text, crop,
     compress, repair, PDF/A, compare, protect/unlock, create forms.
  2. `test_images_render_redact_sign` — JPG→PDF, Scan→PDF, pdfium tersedia,
     PDF→JPG, redaksi (verifikasi piksel hitam), sign, OCR (sukses bila
     Tesseract ada, error panduan bila tidak).
  3. `test_conversions` — PDF→docx/xlsx/pptx (validasi ZIP), Office→PDF via
     LibreOffice (docx/pptx/xlsx), HTML→PDF.
  4. `test_translate_and_ocr_when_installed` — Translate en→id & id→en via
     Argos (2 halaman dipertahankan), OCR via Tesseract `eng+ind`.
- Tidak ada tes untuk modul GUI (`app.rs`), tidak ada benchmark, tidak ada CI.
- Tidak ada `build.rs`, resource icon, atau manifest aplikasi (UAC). Metadata
  versi EXE kosong (`ProductName`, `FileVersion`, `FileDescription` = `''`).

### 12.2 Distribusi saat ini (manual)

```text
C:\Users\ramdh\OneDrive\Desktop\
├── PDF Studio.lnk                  shortcut ke "PDF Studio\PDF Studio.exe"
└── PDF Studio\
    ├── PDF Studio.exe              31.845.447 B  (salinan target\release\pdf-studio.exe)
    ├── pdfium.dll                  7.904.768 B   (wajib, satu folder dengan EXE)
    ├── README.txt                  8.380 B       (salinan dari project root)
    └── About logo.svg              12.289 B      (aset tambahan di Desktop)
```

- Tidak ada installer (MSI/NSIS/Inno Setup), tidak ada uninstaller, tidak ada
  auto-update, tidak ada code signing.
- Aplikasi tidak menulis ke registry; menghapus folder = menghapus aplikasi
  (kecuali data Argos & tool eksternal di luar folder aplikasi).
- Komponen eksternal di PC ini (status saat audit, terverifikasi terpasang):
  - Tesseract `v5.4.0.20240606` di `C:\Program Files\Tesseract-OCR\` (bahasa `eng`, `ind`, `osd`)
  - LibreOffice `26.8.3.1` di `C:\Program Files\LibreOffice\program\soffice.exe`
  - Argos Translate `1.11.0` di `C:\Users\ramdh\pdf-studio-tools\argos\` (model en↔id; patch `weights_only=False` pada Stanza `tokenization\trainer.py` dan `mwt\trainer.py`)
  - Edge & Chrome terpasang
  - veraPDF `1.30.4` di `C:\Users\ramdh\pdf-studio-tools\verapdf\app\` (belum terhubung ke aplikasi)
  - Java 21 (dipakai veraPDF) di `C:\Program Files\Eclipse Adoptium\jdk-21.0.13.10002-hotspot`

---

## 13. Kesenjangan dan risiko teknis yang ditemukan

### 13.1 Frontend

| # | Temuan | Dampak | Rekomendasi untuk UI baru |
|---|---|---|---|
| F1 | Semua operasi berjalan sinkron di UI thread (`run_tool` → `execute`) | Jendela membeku saat OCR/LibreOffice/Argos/render besar | Task runner: `std::thread::spawn` + `mpsc::channel` + `ctx.request_repaint()`; status `Idle/Running/Success/Error`; tombol batal minimal secara UI |
| F2 | Deteksi tool eksternal dipanggil tiap frame di sidebar | Bila komponen tidak ada di path standar → spawn `where` berulang tiap frame | Cache hasil deteksi sekali di awal / tombol "Cek ulang" |
| F3 | State 40 field datar + `reset_for_tool` menghapus semua input saat ganti tool | Tidak ada draft per tool, pengguna harus memilih ulang file | Enum state per tool (`ToolState::Watermark { .. }`), simpan draft terakhir per tool |
| F4 | Tidak ada drag-and-drop, tidak ada validasi ekstensi/ukuran saat file dipilih | UX kaku; file salah ekstensi baru gagal saat dijalankan | Terima `dropped_files`, validasi ekstensi + PDF bisa dibuka (via lopdf header) sebelum submit |
| F5 | Output menimpa file yang ada tanpa konfirmasi; output bisa sama dengan input | Risiko kehilangan data | Cek konflik, dialog konfirmasi, default nama unik (` (1)`) |
| F6 | Hasil hanya teks; tidak ada aksi lanjutan | Pengguna harus buka Explorer manual | Tombol "Buka file", "Buka folder", "Salin pesan", daftar file output |
| F7 | Tidak ada preview/thumbnail/pemilihan halaman visual | Organize/Remove/Extract/Crop/Redact/Edit/Sign semua berbasis angka pt | Manfaatkan `render_pages` (per halaman, cache, DPI rendah); expose ukuran halaman dari backend |
| F8 | Tidak ada indikator sibuk/progress | Pengguna mengira aplikasi hang | Spinner + nama tahap; untuk OCR/Translate bisa progress per halaman bila backend diberi callback |
| F9 | Tidak ada persistensi pengaturan/jendela | Setiap buka mulai dari nol | Simpan `settings.json` di `%APPDATA%\PDF Studio\` (ukuran jendela, tool terakhir, folder terakhir, bahasa OCR, dpi, dll.) |
| F10 | Ikon & metadata EXE kosong; `ComboBox::from_id_source` deprecated; `About logo.svg` tidak terpakai | Polish & maintenance | Embed ikon via `ViewportBuilder::with_icon` + resource EXE; ganti ke `from_id_salt` |

### 13.2 Backend (relevan untuk desain UI)

| # | Temuan | Dampak |
|---|---|---|
| B1 | `Result<String, String>` berupa teks siap tampil, bukan data terstruktur | UI baru sulit menampilkan daftar file output, ukuran, atau kartu hasil tanpa parsing string. Dapat diatasi dengan wrapper tipis di layer UI atau fungsi baru yang mengembalikan struct (tanpa mengubah fungsi lama) |
| B2 | `load_doc` menolak PDF terenkripsi | Semua tool lopdf (termasuk Compare, Translate, PDF→Office) tidak bisa memproses PDF terkunci; hanya Unlock/Validate/Repair yang bisa |
| B3 | Overlay teks hanya ASCII (`pdf_escape` → `'?'`) | Watermark, nomor halaman, Edit PDF, Sign (nama), Translate, fallback Office/HTML kehilangan huruf non-ASCII (é, ü, tanda baca tipografis, aksara non-Latin) |
| B4 | `pdf_to_pdfa` best-effort | Sudah diuji gagal di veraPDF 1b; jangan tampilkan sebagai "PDF/A valid" di UI |
| B5 | `translate_pdf` memanggil Argos satu proses per halaman | Beberapa detik per halaman; untuk dokumen panjang sangat lambat. Bisa dioptimalkan menjadi satu proses untuk semua halaman |
| B6 | `redact_pdf` merasterisasi semua halaman pada 144 DPI | Ukuran file membesar, teks hilang di seluruh dokumen; UI perlu menjelaskan konsekuensi sebelum eksekusi |
| B7 | `assemble` tidak membawa outline/bookmark, AcroForm, metadata, lampiran | Hasil Merge/Split/Organize/OCR kehilangan fitur tersebut; UI bisa menampilkan peringatan |
| B8 | `office_to_pdf`, `html_to_pdf`, `ocr_pdf` memanggil proses tanpa `CREATE_NO_WINDOW` | Potensi kilatan jendela konsol; tambahkan flag seperti pada Argos |
| B9 | `html_to_text` memakai offset byte dari `html.to_lowercase()` | Untuk karakter non-ASCII tertentu (mis. `İ`) panjang byte lowercase berbeda → potensi panic saat fallback teks HTML. Perbaiki bila menyentuh modul ini |
| B10 | Folder temp OCR tidak dibersihkan bila error di tengah proses | Sisa file di `%TEMP%` |
| B11 | `compress_pdf` membuang `Info` dan `Metadata` | Metadata dokumen hilang |
| B12 | `protect_pdf` memberi semua permission (hanya password buka) | Tidak ada opsi batasi cetak/salin |
| B13 | `find_soffice`/`find_browser` tanpa env override | Sulit dikonfigurasi bila LibreOffice/browser di lokasi non-standar |
| B14 | `render::with_pdfium` bind ulang tiap panggilan | Overhead kecil; relevan bila UI baru memanggil render per halaman untuk thumbnail |
| B15 | `md-5` tidak terpakai; `make_text_page_ops`, `_unused`, `_keep_cursor_import`, `fpdfview.h.orig` adalah sisa | Kebersihan kode |
| B16 | veraPDF & PKI belum terintegrasi | Tidak ada validasi PDF/A otomatis maupun tanda tangan digital tersertifikasi di aplikasi |

---

## 14. Bagian yang perlu dikembangkan untuk implementasi UI baru

### 14.1 Prinsip yang dipertahankan

- Framework tetap **egui/eframe 0.31** (tidak perlu ganti framework).
- Modul backend (`pdf_ops`, `create`, `convert`, `render`) **tidak diubah
  antarmukanya**: fungsi-fungsi yang ada tetap menjadi kontrak. UI baru cukup
  memanggilnya dengan cara berbeda.
- Tidak ada fungsi yang dihapus.

### 14.2 Arsitektur frontend yang disarankan

```text
src/
├── main.rs                 (tetap: deklarasi modul + run_native)
├── app.rs                  (dirampingkan: hanya App root, routing layar, layout shell)
├── ui/
│   ├── mod.rs
│   ├── theme.rs            palet warna, spacing, tipografi, style tombol/kartu
│   ├── widgets.rs          file_drop_zone, output_picker, result_panel, status_badge,
│   │                       page_thumb, progress_overlay, confirm_dialog, toast
│   ├── state.rs            AppState, Screen, ToolForm (enum per tool), Settings
│   ├── tasks.rs            Job, JobResult, spawn_job(), channel polling di update()
│   ├── detect.rs           DetectedTools (cache pdfium/tesseract/soffice/browser/argos)
│   └── tools/              satu file per grup atau per tool (form + submit)
│       ├── organize.rs, optimize.rs, convert_to.rs, convert_from.rs,
│       ├── edit.rs, additional.rs
└── (backend tetap: pdf_ops.rs, create.rs, convert.rs, render.rs)
```

### 14.3 Task runner (prioritas P0)

- `struct Job { id, tool, label, started_at }` dan
  `enum JobOutcome { Success(String), Error(String) }`.
- Jalankan `execute` di `std::thread::spawn(move || ...)` dengan salinan
  owned dari parameter (semua parameter backend sudah owned/primitif sehingga
  mudah di-`move`).
- Kanal `std::sync::mpsc::channel::<JobMessage>()`; simpan `Receiver` di
  `AppState`; di `update()` lakukan `try_recv()` dan panggil
  `ctx.request_repaint()` saat ada job berjalan.
- UI menampilkan status `Running` (spinner + tombol nonaktif/kill), lalu
  hasil sebagai kartu. Backend belum mendukung progress granular; tampilkan
  progress tak tentu dulu, atau tambahkan varian fungsi ber-callback untuk
  OCR/Translate/Office di tahap berikutnya.
- Cegah dua job berat berjalan bersamaan (atau izinkan antrean).

### 14.4 State per tool & persistensi (P0/P1)

- Ganti 40 field datar dengan `enum ToolForm` yang menyimpan state khusus per
  tool; `AppState` menyimpan `forms: HashMap<Tool, ToolForm>` agar draft tidak
  hilang saat berpindah tool.
- `Settings` yang layak disimpan di `%APPDATA%\PDF Studio\settings.json`:
  ukuran/posisi jendela, tool terakhir, folder terakhir, bahasa OCR terakhir,
  DPI/kualitas JPG, bahasa Translate terakhir, tema terang/gelap.
- Tidak wajib menambah crate: bisa memakai `serde` + `serde_json` (tambahkan
  ke `Cargo.toml`) atau format sederhana buatan sendiri.

### 14.5 Deteksi komponen & diagnosa (P1)

- Hitung `DetectedTools` sekali saat start / tombol "Cek ulang"; jangan per
  frame.
- Tampilkan panel "Komponen" berisi status + lokasi + versi (mis. jalankan
  `tesseract --version`, `soffice --version`, `argos-translate --version`
  sekali saja) + tombol salin diagnostik.
- Tambahkan indikator browser (Edge/Chrome) dan status model bahasa Argos
  (folder paket ada/tidak) karena `find_argos` hanya memeriksa executable.
- Pertimbangkan indikator terpisah untuk veraPDF (nanti bila diintegrasikan).

### 14.6 Komponen input/output yang perlu dibuat (P1)

- **Drop zone** di seluruh area konten (terima `dropped_files`, filter
  ekstensi sesuai tool, multi-file untuk Merge/JPG/Scan).
- **Daftar file** dengan tombol hapus per item, ubah urutan (Merge/Scan/JPG),
  dan info ukuran/jumlah halaman.
- **Output picker** yang menampilkan nama file otomatis, folder, dan cek
  konflik (file sudah ada → minta konfirmasi; output = input → tolak).
- **Result panel** terstruktur: judul, ringkasan, daftar file output dengan
  tombol "Buka" (ShellExecute) dan "Buka folder", tombol "Salin", serta pesan
  error dengan bagian panduan yang dapat dilipat.
- **Dialog konfirmasi** untuk operasi destruktif (Redact, Compress yang
  membuang metadata, overwrite).

### 14.7 Kemampuan backend yang perlu ditambahkan/diekspos untuk UI baru (P1/P2)

| Kebutuhan UI | Yang perlu ditambahkan |
|---|---|
| Thumbnail halaman & pemilihan halaman visual | Helper `page_count(path)` dan `page_sizes(path) -> Vec<(f32,f32,rotation)>` (atau jadikan `page_box` publik); render per halaman dengan cache (skala kecil, mis. 0.25) |
| Organize PDF drag-and-drop | UI memanggil `parse_pages` + `assemble` langsung, atau tetap `organize_pdf` dengan spec hasil susunan grid |
| Crop/Redact/Edit/Sign visual | Koordinat klik di thumbnail → konversi ke point memakai ukuran halaman; preview overlay sebelum eksekusi |
| Progress granular & batal | Callback `Fn(Progress)` pada OCR/Translate/Office, atau varian fungsi `*_with_progress`; cek token batal di loop halaman |
| Translate lebih cepat | Satu proses Argos untuk semua halaman (kirim teks per halaman dengan pemisah, atau API batch) |
| Teks non-ASCII | Embed font TTF (mis. DejaVu Sans / Noto Sans) dan encode teks dengan CMap/Identity-H, atau minimal WinAnsi untuk Latin-1 |
| Validasi PDF/A nyata | Panggil `verapdf.bat -f 1b --format json <file>` (sudah terpasang) dan parse hasilnya; perbaiki `pdf_to_pdfa` agar lolos (embed font, output intent, dsb.) |
| Tanda tangan digital PKI | Butuh crate kriptografi (mis. CMS/PKCS#7) + pembacaan `.pfx`; resource uji sudah ada di `C:\Users\ramdh\pdf-studio-tools\test-signer.pfx` |
| Form interaktif | Buat AcroForm (widget `/Annots` dengan `/FT /Tx`) atau gunakan PDFium form fill |
| Konversi PDF→Office dengan tata letak | Di luar cakupan lopdf murni; butuh parser layout/PDFium text page atau tool eksternal |
| Perbaikan kecil backend | Flag `CREATE_NO_WINDOW` untuk Tesseract/LibreOffice/browser; bersihkan temp OCR saat error; perbaiki offset lowercase di `html_to_text`; env override untuk LibreOffice; hapus `md-5` & kode mati |

### 14.8 Design system & polish (P1/P2)

- Tema: pertahankan gelap sebagai default, tambahkan opsi terang; definisikan
  warna aksen, permukaan (surface), sukses, peringatan, error di `theme.rs`.
- Komponen visual: kartu tool di halaman beranda (grid 6 grup), search bar
  tool, breadcrumb/heading konsisten, tombol primer/sekunder, badge status.
- Ikon: `egui` sudah menyertakan font ikon dasar; untuk ikon khusus bisa
  memakai `include_bytes!` PNG/SVG atau emoji. Embed ikon aplikasi di jendela
  (`ViewportBuilder::with_icon`) dan di EXE (build script `winresource`).
- Aksesibilitas: pastikan semua kontrol punya label; `accesskit` sudah aktif
  via eframe.
- Bahasa: pertahankan pesan backend berbahasa Indonesia; label UI baru
  sebaiknya konsisten Indonesia dengan judul tool tetap dikenali.

### 14.9 Build & distribusi (P2)

- Tambahkan skrip build PowerShell (mis. `scripts\build.ps1`) yang menjalankan
  `cargo build --release`, menyalin `pdf-studio.exe` → `PDF Studio.exe`,
  `assets\bin\pdfium.dll`, `README.txt` ke folder distribusi, dan (opsional)
  membuat shortcut.
- Tambahkan resource versi & ikon EXE (butuh build-dependency tambahan atau
  `windres` dari toolchain GNU).
- Dokumentasikan perbaikan toolchain GNU (binutils) atau pertimbangkan target
  MSVC untuk build yang lebih portabel.
- Opsional: installer (Inno Setup/NSIS) yang juga menawarkan deteksi
  Tesseract/LibreOffice/Argos, dan pembersihan folder temp tes di `selftest`.

### 14.10 Urutan prioritas yang disarankan

| Prioritas | Pekerjaan |
|---|---|
| **P0** | Task runner asinkron + state job (UI tidak membeku); cache deteksi komponen; state per tool; konfirmasi overwrite |
| **P1** | Drop zone & daftar file; output picker + aksi buka file/folder; thumbnail/preview halaman (pakai `render_pages`); tema & komponen visual; persistensi pengaturan; panel status komponen lengkap |
| **P2** | Editor visual (Organize grid, Crop/Redact/Edit/Sign overlay); progress granular; Translate satu proses; font non-ASCII; integrasi veraPDF; perbaikan kecil backend (B8–B13); ikon/versi EXE & skrip build |
| **P3** | Tanda tangan digital PKI; form interaktif; PDF/A yang lolos validasi; konversi PDF→Office dengan tata letak; installer |

---

## 15. Lampiran — referensi cepat

### 15.1 Perintah penting

```powershell
# Build release
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
Set-Location "D:\Semester 5\PAI\pdf-studio"
cargo build --release
cargo test

# Deploy manual ke Desktop (setelah build sukses)
$appDir = Join-Path ([Environment]::GetFolderPath('Desktop')) 'PDF Studio'
Copy-Item .\target\release\pdf-studio.exe (Join-Path $appDir 'PDF Studio.exe') -Force
Copy-Item .\assets\bin\pdfium.dll (Join-Path $appDir 'pdfium.dll') -Force
Copy-Item .\README.txt (Join-Path $appDir 'README.txt') -Force
```

### 15.2 Titik masuk kode yang paling sering disentuh UI baru

| Kebutuhan | Lokasi sekarang |
|---|---|
| Daftar tool & grup | `src/app.rs:10-76` |
| Judul/deskripsi/suffix/ekstensi tool | `src/app.rs:78-193` |
| State aplikasi | `src/app.rs:195-236` |
| Reset & default per tool | `src/app.rs:292-362` |
| Penamaan output otomatis | `src/app.rs:364-394` |
| Dialog pilih file/folder | `src/app.rs:396-417`, `576-614` |
| Dispatch tool → backend | `src/app.rs:444-543` |
| Form per tool | `src/app.rs:624-1061` |
| Layout sidebar + panel utama | `src/app.rs:1086-1137` |
| Opsi jendela | `src/main.rs:14-26` |

### 15.3 Daftar file lengkap

- `Cargo.toml`, `Cargo.lock`, `README.txt`, `FRONTEND_AUDIT.md`
- `src/main.rs`, `src/app.rs`, `src/pdf_ops.rs`, `src/convert.rs`,
  `src/create.rs`, `src/render.rs`, `src/selftest.rs`
- `assets/` (VERSION, args.gn, revinfo.json, PDFiumConfig.cmake, LICENSE,
  pdfium.tgz, bin/pdfium.dll, include/*.h, lib/pdfium.dll.lib, licenses/*)
- Instalasi: `C:\Users\ramdh\OneDrive\Desktop\PDF Studio\` dan shortcut
  `C:\Users\ramdh\OneDrive\Desktop\PDF Studio.lnk`

---

*Akhir laporan audit. Tidak ada file kode yang diubah selama audit ini;
satu-satunya file yang dibuat adalah `FRONTEND_AUDIT.md`.*
