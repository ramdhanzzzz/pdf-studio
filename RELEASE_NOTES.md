# PDF Studio 0.1.0 — Limited Beta Release Notes

Tanggal build: 25 Desember 2026

Status: LIMITED BETA — belum siap untuk rilis final tanpa batasan. Lihat `BETA_RELEASE_REPORT.md` untuk matriks verifikasi, bukti, batasan, risiko, dan SHA-256 artefak.

## Perubahan utama build ini

- **Halaman Semua Alat diperbarui sesuai desain 02 (Light & Dark).** Baris filter 5 tab (`Semua`, `Organisasi`, `Optimasi`, `Konversi`, `Edit & keamanan`) yang berfungsi menyaring grid; tab `Semua` menampilkan 12 kartu unggulan 4 kolom × 3 baris persis urutan dan teks desain; 20 alat backend lainnya tetap dapat dijangkau lewat tab kategori. Kartu memakai ikon garis baru, state hover/pressed/focus, dan bintang favorit yang hanya tampil saat hover/fokus atau sudah favorit.
- **Default launch = Shell UI terbaru.** `pdf-studio.exe` tanpa argumen membuka Shell. Launcher legacy hanya lewat `--legacy`; `--gallery` tetap galeri komponen untuk pemeriksaan visual dan bukan tampilan default.
- **Konversi banyak file menjadi satu PDF.** Word to PDF, PowerPoint to PDF, Excel to PDF, HTML to PDF, JPG to PDF, dan Scan to PDF menerima multiple selection dari dialog file Explorer (`Ctrl`/`Shift`). Setiap file dikonversi berurutan lalu seluruh hasil digabung menjadi satu PDF; urutan mengikuti urutan file terpilih. Contoh: 8 file Word → 1 PDF berisi 8 bagian berurutan.
- **Label & petunjuk UI diperbarui** pada tool konversi (tombol "Pilih Satu atau Beberapa ...", petunjuk multiple select, alias halaman `--page=word_to_pdf`, `jpg_to_pdf`, dll. untuk pengujian visual).
- **Artefak dibangun ulang** (EXE, ZIP, installer) dengan checksum baru; checksum lama dari riwayat sebelumnya tidak berlaku untuk build ini.
- **176 unit/regression test lulus**, termasuk test baru multi-file dan halaman Semua Alat:
  - `tools::tests::convert_many_combines_eight_files_into_one_pdf_in_order`
  - `tools::tests::convert_many_single_file_uses_direct_conversion`
  - `tools::tests::convert_many_failure_cleans_up_and_creates_no_output`
  - `tools::tests::office_and_html_jobspecs_track_all_selected_inputs`
  - `app::tests::word_and_html_multiselect_map_to_combined_jobspec_in_order`
  - `selftest::test_multiple_word_and_html_files_combine_to_one_pdf` (8 DOCX asli → 1 PDF 8 halaman berurutan; 2 HTML → 1 PDF)
  - `ui::shell::content::tests::all_tools_catalog_covers_32_backend_tools_exactly_once`
  - `ui::shell::content::tests::featured_cards_match_design_02_texts_and_order`
  - `ui::shell::content::tests::all_tools_geometry_constants_match_design`
  - `ui::shell::tests::all_tools_page_layout_tabs_navigation_and_favorites`

## Fitur yang dapat diuji

- 32 workflow PDF pada Shell UI dan UI legacy.
- Multi-file → satu PDF untuk Word/PPT/Excel/HTML/JPG/Scan dengan multiple selection di dialog file native.
- Native Windows overwrite protection dan staging publikasi.
- Job runner, history, favorites, settings, dan export priority.
- Shutdown active-job dengan Windows Job Object dan cleanup staging/temp.
- OCR, Office conversion, HTML, PDF/A, Editor, dan utilitas PDF.

## Verifikasi build ini

- `cargo fmt --check`: lulus.
- `cargo check --locked`: lulus.
- `cargo test --locked`: **176 passed, 0 failed**.
- Release build: lulus.
- Rincian bukti native/portable/installer dan status per area ada di `BETA_RELEASE_REPORT.md`.

## Batasan yang diketahui

- LibreOffice/Tesseract absence sudah terbukti pada guest sebelumnya; pengujian ulang pada mesin bersih untuk build ini belum dilakukan (clean-machine VM acceptance PARTIAL/NOT TESTED untuk artefak baru).
- Add Page Numbers kustom native masih PARTIAL (backend dan default native terbukti; run native kustom belum PASS).
- Figma visual/focus/Narrator acceptance sebagian masih terbuka; audio/transkrip Narrator NOT TESTED.
- PDF/A result is not universally certified.
- Office fallback text-only; Excel fallback reads one worksheet.
- Multi-file: bila salah satu file gagal dikonversi, seluruh operasi dibatalkan tanpa PDF hasil; konversi dilakukan berurutan sehingga banyak file besar membutuhkan waktu lebih lama.

## Checksum binary

- `pdf-studio.exe` SHA-256: `6FF195E9B7C808F25E1C12326189A32F29DF6A0F4B5574C38B7B8CFEBEC26DD1`
- `pdfium.dll` SHA-256: `11D98455FB929224AE006EE7FF4166ACD8E251A76BD258938E8BAF8A4458D710`
- SHA-256 ZIP dan installer final: lihat `BETA_RELEASE_REPORT.md` / `dist/FINAL_ARTIFACT_SHA256.json`.
