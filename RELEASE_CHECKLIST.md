# Release Checklist

Checkpoint: 25 Desember 2026 — build beta 0.1.0 (LIMITED BETA)

## Build and integrity

- [x] `cargo fmt --check` (exit 0)
- [x] `cargo check --locked`
- [x] `cargo test --locked` — **176 passed, 0 failed, 0 ignored** (414.49 dtk; log `beta-evidence/cargo-test-2026-12-25.out`; riwayat: 166 baseline → 172 build 24 Dec → 176 build 25 Dec)
- [x] Multi-file tests: 8 DOCX → 1 PDF 8 halaman berurutan; 2 HTML → 1 PDF; mapping UI → JobSpec; cleanup kegagalan
- [x] Semua Alat tests: katalog 32 tool tepat sekali; urutan/teks 12 kartu unggulan; geometri filter/kartu; layout 1440×900, klik 5 tab (12/7/3/10/12 kartu), favorit, navigasi
- [x] Release build (25-12-2026) — EXE SHA-256 `6FF195E9B7C808F25E1C12326189A32F29DF6A0F4B5574C38B7B8CFEBEC26DD1` (35,439,984 byte)
- [x] ZIP rebuilt — SHA-256 `35439217CD34796642A3A01633C6335463A6170B1E26AC3AE5857068E5C20354` (17,053,902 byte)
- [x] Inno Setup installer built — SHA-256 `9F64EA392C6137CEA71C14151B4B1BFF41990DEF210D5889EE51E4FAFBA42E36` (13,072,465 byte)
- [x] ZIP/EXE/PDFium/installer SHA-256 recorded (`dist/FINAL_ARTIFACT_SHA256.json`, `BETA_RELEASE_REPORT.md`); hash ZIP cocok dengan `.sha256`
- [x] README + RELEASE_NOTES build 25 Desember 2026 (termasuk bagian Semua Alat) disertakan di ZIP; halaman Semua Alat & 176 test tercantum

## Portable / default entry (dari ZIP build 25-12-2026)

- [x] ZIP diekstrak bersih (`beta-evidence/portable`); EXE/DLL hash cocok dengan build
- [x] `pdf-studio.exe` tanpa argumen membuka Shell Dashboard (jendela `PDF Studio`) dan exit 0 setelah WM_CLOSE
- [x] `--legacy` membuka UI legacy; `--gallery` membuka galeri komponen
- [x] Matriks 12 halaman Shell dari exe ZIP tanpa `--shell` (dashboard, tools, merge, split, compress, editor, convert, recent, settings, about, word_to_pdf, jpg_to_pdf) — 12/12 PNG valid, plus `tools_dark.png`, `_contact_sheet.png` terbaru

## Halaman Semua Alat (desain 02)

- [x] Baris filter 5 tab berfungsi: Semua, Organisasi, Optimasi, Konversi, Edit & keamanan
- [x] Tab Semua: 12 kartu unggulan 4×3 (267×104, gap 18/20, radius 10, tile ikon 40×40) urut & teks sesuai desain
- [x] 20 tool backend lain tetap terjangkau via tab kategori (total 32 tool)
- [x] 17 ikon baru (total 33); test semua ikon paints shapes & nama unik lulus
- [x] Bintang favorit: tersembunyi saat istirahat, tampil saat hover/fokus/favorit; klik tidak menavigasi
- [x] Screenshot Light & Dark dari exe ZIP (`beta-evidence/screens/tools.png`, `tools_dark.png`; capture 1440 request + comparison di `beta-evidence/all-tools-release/`)
- [x] Keputusan dipertahankan: sidebar/topbar Shell saat ini, breadcrumb tanpa nomor frame, penyimpanan dihitung otomatis
- [ ] Interaksi klik/fokus manual di jendela live + Narrator — NOT TESTED (tercakup test harness egui, bukan audit native)

## Installer smoke (host ini)

- [x] Silent per-user install (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /TASKS=desktopicon`) exit 0
- [x] PDF Studio EXE dan PDFium terpasang, SHA-256 cocok
- [x] Shortcut Start Menu dan Desktop ada; metadata target/args/workdir/ikon benar; launch via masing-masing shortcut membuka Shell `PDF Studio` dan exit 0
- [x] Silent uninstall exit 0; folder aplikasi, shortcut, dan registry uninstall terhapus
- [x] APPDATA (`%APPDATA%\PDF Studio`: config, favorites, history, sentinel uji) preserved byte & SHA-256; sentinel uji dihapus setelah verifikasi
- [x] Tidak ada proses atau folder `pdfstudio_combine_*` tersisa

## Fitur multi-file → satu PDF

- [x] Word/PowerPoint/Excel/HTML picker multi-select (`pick_files`) + hint UI; JPG/Scan multi-select dengan label baru
- [x] `JobSpec::OfficeToPdf`/`HtmlToPdf` memuat semua input; konversi berurutan lalu merge ke satu PDF
- [x] 8 DOCX asli → 1 PDF 8 halaman berurutan (test + output evidence)
- [x] 2 HTML → 1 PDF 2 halaman berurutan
- [x] Satu file gagal → seluruh job gagal, tanpa output, folder sementara dibersihkan
- [ ] Interaksi manual dialog file native (Ctrl/Shift multi-select di Explorer) — NOT TESTED (tidak diotomasi pada run ini)

## Remaining release gates

- [ ] Clean-machine VM untuk artefak 25 Desember 2026: install/uninstall/launch/shortcut/dependency — NOT TESTED (bukti guest sebelumnya PARTIAL untuk artefak lama)
- [~] LibreOffice/Tesseract absence — PASS historis di guest untuk artefak lama; tidak diuji ulang
- [~] Custom Add Page Numbers native UI — PARTIAL (backend + default native PASS; native kustom belum)
- [ ] Narrator actual audio/transcript dan audit fokus native lengkap — NOT TESTED
- [~] End-to-end F9 native workflow audit — 31/32 workflow evidence historis (kustom page numbers terbuka)
- [ ] Interaksi manual halaman Semua Alat (klik tab/favorit, fokus keyboard) + dialog multi-select — NOT TESTED

## Current release decision

LIMITED BETA — NOT READY untuk release final tanpa batasan sampai gate clean-machine, native manual dialog multi-select, verifikasi manual/Narrator halaman Semua Alat, custom native Add Page Numbers, Narrator/F7, dan F9 native lengkap diselesaikan atau diterima eksplisit oleh pemilik rilis.
