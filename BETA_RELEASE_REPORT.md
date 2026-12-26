# PDF Studio 0.1.0 — Beta Release Report

Tanggal build/verifikasi: 25 Desember 2026
Status: **LIMITED BETA — NOT READY untuk rilis final tanpa batasan**

Laporan ini mencatat perubahan build beta (pembaruan halaman **Semua Alat** + fitur multi-file yang sudah ada), verifikasi artefak final di host Windows ini, bukti, batasan, risiko, dan SHA-256. Status F0–F8 tidak diubah/diklaim ulang melebihi bukti yang ada.

> Build 24 Desember 2026 (172 test, ZIP `A67DDA09...`, Setup `9F748718...`, EXE `8C2B5E7B...`) **sudah digantikan** oleh build 25 Desember 2026 di laporan ini. Checksum lama tidak berlaku untuk artefak terbaru.

---

## 1. Ringkasan perubahan

1. **Halaman “Semua Alat” (desain 02) diperbarui di Shell UI — Light & Dark**
   - `src/ui/shell/content.rs`: halaman `Page::AllTools` kini memakai baris filter 5 tab (**Semua**, **Organisasi**, **Optimasi**, **Konversi**, **Edit & keamanan**) dan grid kartu responsif 4 kolom (pada lebar 1440: 4×3 kartu 267×104, jarak 18 px horizontal / 20 px vertikal, radius 10, permukaan `surface` + border 1 px).
   - Tab **Semua** menampilkan **12 kartu unggulan** persis urutan, judul, dan deskripsi desain 02: Gabung PDF, Pisah PDF, Kompres PDF, Putar PDF, PDF ke Word, PDF ke Excel, PDF ke JPG, Watermark, Nomor halaman, Tanda tangan, OCR PDF, Proteksi PDF.
   - **20 alat backend lainnya** tetap dapat dijangkau lewat tab kategori: Organisasi (7 total), Optimasi (3), Konversi (10), Edit & keamanan (12). Seluruh **32 `Tool`** tercakup tepat satu kali (dijaga unit test).
   - `src/ui/icons.rs`: 17 ikon baru (`Plus`, `SortArrows`, `Download`, `Rotate`, `WordGlyph`, `ExcelGlyph`, `Image`, `Watermark`, `Hash`, `Signature`, `Ocr`, `Protect`, `PptGlyph`, `FileText`, `Edit`, `Crop`, `Unlock`); total 33 ikon. Glyph W/X/P digambar memakai font Inter yang sudah di-bundle.
   - Kartu memakai state hover/pressed/focus dari komponen kartu Shell; tab memakai state aktif (aksen SemiBold) / hover / focus ring dan `WidgetInfo::selected`.
   - **Favorit**: bintang 22×22 di pojok kanan atas kartu hanya muncul saat kartu di-hover/difokus atau saat alat sudah favorit; klik bintang hanya mengubah favorit (tidak membuka tool). Saat istirahat tampilan kartu identik dengan desain.
   - Geometri header (eyebrow, H1, subtitle) dan posisi baris filter (y≈216, tinggi 48, jarak ke grid ≈26 px) sudah sesuai target; `page_header` + jarak halaman disetel agar filter tepat di y=216.
   - **Keputusan yang disengaja** (tidak dirombak, karena konvensi/functional Shell yang sudah ada): sidebar & top bar tetap memakai Shell saat ini (logo, penyimpanan dihitung otomatis bukan hardcode “34%”, gear membuka Pengaturan, pemilih tema, tombol bantuan); breadcrumb tetap `PDF Studio / Semua Alat` tanpa nomor frame (`SHOW_FRAME_NUMBERS=false`); footer profil tetap ada. Perbedaan ini kosmetik di luar konten halaman Semua Alat dan tidak mengubah fungsi.
2. **Multi-file → satu PDF dipertahankan dari build sebelumnya**
   - Word/PowerPoint/Excel/HTML to PDF memilih beberapa file sekaligus dari dialog Explorer (`Ctrl`/`Shift`), tiap file dikonversi berurutan lalu digabung menjadi satu PDF; JPG/Scan to PDF juga multi-file (satu gambar = satu halaman).
   - `JobSpec::OfficeToPdf`/`HtmlToPdf` memakai `inputs: Vec<PathBuf>`; `convert_many_to_pdf()` memakai folder kerja sementara terdaftar cleanup; satu file gagal → seluruh job gagal tanpa PDF hasil.
3. **Dokumentasi & artefak dibangun ulang**
   - `README.md`, `RELEASE_NOTES.md`, laporan status, checklist, dan checksum diperbarui untuk build 25 Desember 2026.
   - `dist/` ZIP dan installer Inno Setup dibangun ulang; checksum baru tercatat di `dist/FINAL_ARTIFACT_SHA256.json`, `dist/PDF-Studio-0.1.0-Windows-x64.zip.sha256`, dan laporan ini.
4. **Pemulihan source (latar belakang, tidak berubah di build ini)**
   - Project direkonstruksi dari riwayat sesi OpenCode pada 24 Desember 2026; aset biner dipulihkan (`pdfium.dll` SHA-256 `11D98455...`, font Inter + lisensi OFL, logo PNG/SVG/ICO, lisensi third-party).

---

## 2. Artefak final dan SHA-256 (build 25 Desember 2026)

| Artefak | Ukuran | SHA-256 |
|---|---|---|
| `dist/PDF-Studio-0.1.0-Windows-x64.zip` | 17,053,902 byte | `35439217CD34796642A3A01633C6335463A6170B1E26AC3AE5857068E5C20354` |
| `dist/PDF-Studio-0.1.0-Setup.exe` | 13,072,465 byte | `9F64EA392C6137CEA71C14151B4B1BFF41990DEF210D5889EE51E4FAFBA42E36` |
| `pdf-studio.exe` (Release, di ZIP & terpasang) | 35,439,984 byte | `6FF195E9B7C808F25E1C12326189A32F29DF6A0F4B5574C38B7B8CFEBEC26DD1` |
| `pdfium.dll` | 7,904,768 byte | `11D98455FB929224AE006EE7FF4166ACD8E251A76BD258938E8BAF8A4458D710` |

- `dist/PDF-Studio-0.1.0-Windows-x64.zip.sha256` berisi hash ZIP dan sudah dicocokkan (`zip_match=true`).
- `dist/FINAL_ARTIFACT_SHA256.json` berisi seluruh hash di atas (build_date `2026-12-25`).
- Hash ZIP di dalam paket juga tercatat di `SHA256.json` bersama hash EXE dan PDFium.
- Artefak historis sebelum build ini (24 Desember 2026): ZIP `A67DDA097A8B9E777364D584AEB2C6FD0B4FC0B592E5134B2E00E5A7DE79A476`, Setup `9F748718D4F848A42DCC0FA61742BC30CE541CED1493549AD9CBA3BAD70060B4`, EXE `8C2B5E7B5DF6F10C027A99B28768E094BDF1BF82F8C281F26C931D24F6F520FF` — **tidak berlaku** untuk build 25 Desember 2026. Artefak lama sebelum fitur multi-file (`F827E17E...`, `9378332E...`, `E061078C...`) juga historis.

### Isi ZIP (ringkas)

- `pdf-studio.exe`, `pdfium.dll` (satu folder, wajib berdampingan)
- `README.md`, `RELEASE_NOTES.md`, `SHA256.json`
- `assets/logo.png`, `logo.svg`, `logo.ico`
- `fonts/Inter-{Regular,Medium,SemiBold,Bold}.ttf`, `fonts/Inter-LICENSE-OFL.txt`
- `licenses/` (PDFium, Abseil, Brotli, FreeType, HarfBuzz, ICU, LCMS, libjpeg-turbo, libuv, LLVM libc, simdutf, zlib, dll., termasuk `rust-library.html`)

---

## 3. Cara instalasi dan pemakaian portable

### Portable (ZIP)
1. Ekstrak `dist/PDF-Studio-0.1.0-Windows-x64.zip`.
2. Jalankan `pdf-studio.exe` tanpa argumen dari folder hasil ekstrak (pastikan `pdfium.dll` di folder yang sama).
3. Fallback legacy hanya bila diperlukan: `pdf-studio.exe --legacy`.

### Installer
1. Jalankan `dist/PDF-Studio-0.1.0-Setup.exe` (per-user, `PrivilegesRequired=lowest`, tanpa administrator).
2. Install ke `%LOCALAPPDATA%\Programs\PDF Studio`; shortcut Start Menu dibuat, shortcut Desktop tersedia melalui task `desktopicon` (tercentang saat instalasi interaktif; pada silent install tambahkan `/TASKS=desktopicon`).
3. Uninstaller ada di folder aplikasi; tidak menghapus `%APPDATA%\PDF Studio`.

### Versi & argumen
- Versi 0.1.0, build date 25 Desember 2026.
- `--legacy`: UI legacy. `--gallery`: galeri komponen (pengujian visual). `--page=<nama>`/`--shot=<png>`: utilitas screenshot untuk verifikasi. `--theme=light|dark` untuk pemeriksaan visual.

---

## 4. Fitur yang dapat diuji

- 32 tool workflow PDF pada Shell UI (Dashboard, Semua Alat, Favorit, File terbaru, Pengaturan, Tentang, Gabung, Pisah, Kompres, Editor, Konversi dan tool lainnya).
- **Semua Alat**: tab filter berfungsi, 12 kartu unggulan pada tab Semua, seluruh 32 tool melalui tab kategori, navigasi kartu, favorit via bintang.
- **Multi-file → satu PDF**: Word/PowerPoint/Excel/HTML (`Ctrl`/`Shift`/`Ctrl+A` di dialog file, klik **Jalankan**), JPG/Scan (satu gambar per halaman; Scan A4 margin 24 pt, opsi grayscale).
- Overwrite protection native, staging publikasi, job runner, history, favorites, settings, export priority.
- OCR, konversi Office/HTML, PDF/A, Editor, Sign, Redact, Protect/Unlock, Create Forms, Compare, Validate, Translate.

### Perilaku multi-file penting
- Urutan bagian mengikuti urutan file yang dikembalikan dialog pemilih.
- Jika salah satu file gagal dikonversi, seluruh job gagal, tidak ada PDF hasil yang ditulis, dan folder kerja sementara dibersihkan.
- Nama output default mengikuti stem file pertama di folder ekspor default (dapat diubah di kolom "Simpan ke:").
- Konversi Office memakai LibreOffice bila ada; tanpa LibreOffice fallback ekstrak teks (`.doc/.ppt/.xls` lama butuh LibreOffice). HTML memakai Edge/Chrome headless; fallback teks biasa.

---

## 5. Verifikasi yang dijalankan pada build ini

Semua perintah dijalankan di `D:\Semester 5\PAI\pdf-studio` pada host Windows x64 ini, 25 Desember 2026.

| Pemeriksaan | Hasil | Bukti |
|---|---|---|
| `cargo fmt --check` | PASS | exit 0 (sebelum packaging dan setelahnya) |
| `cargo check --locked` | PASS (warning pre-existing) | `scripts/package-release.ps1` |
| `cargo test --locked` | **PASS — 176 passed, 0 failed, 0 ignored** (414.49 dtk) | `beta-evidence/cargo-test-2026-12-25.out` (SHA-256 `EF7BEE5801D96539E46CCE391504AC2EC7831DB8DB6D24CD789EE4DBF872BA5F`) |
| Release build + packaging ZIP | PASS | `scripts/package-release.ps1`, exit 0; hash ZIP/EXE di atas |
| Inno Setup compile | PASS | `ISCC.exe scripts\PDFStudio.iss`, exit 0 (12.8 dtk) |
| Test baru halaman Semua Alat (4 test) | PASS | katalog 32 tool unik, urutan/teks 12 unggulan, konstanta geometri, tes integrasi Shell (tab, grid, klik, favorit, navigasi) |
| ZIP portable: ekstrak bersih | PASS | `beta-evidence/portable/PDF-Studio-0.1.0-Windows-x64`; EXE/DLL hash cocok dengan build; README/RELEASE_NOTES build 25 Dec ada di dalam ZIP |
| ZIP portable: launch default tanpa argumen | PASS | jendela `PDF Studio` (1618×1047), PrintWindow OK, Shell Dashboard tampil, WM_CLOSE exit 0 (`beta-evidence/portable-default-launch.png`) |
| ZIP portable: `--legacy` | PASS | jendela `PDF Studio - Toolkit PDF Lokal`, exit 0 setelah close (`beta-evidence/portable-legacy-launch.png`) |
| ZIP portable: `--gallery` | PASS | jendela `PDF Studio - Galeri Komponen`, exit 0 setelah close (`beta-evidence/portable-gallery-launch.png`) |
| Matriks halaman Shell dari exe ZIP (default entry, tanpa `--shell`) | PASS 12/12 + `tools_dark` | `beta-evidence/screens/` (lihat daftar di bawah) |
| Screenshot Semua Alat Light & Dark | PASS | `beta-evidence/screens/tools.png`, `tools_dark.png`; capture 1440×900 request & perbandingan target di `beta-evidence/all-tools-release/` |
| Installer silent per-user | PASS | exit 0; `pdf-studio.exe` & `pdfium.dll` terpasang dengan SHA-256 sama; `unins000.exe` ada |
| Shortcut Start Menu | PASS | target `%LOCALAPPDATA%\Programs\PDF Studio\pdf-studio.exe`, args kosong, workdir & ikon benar; launch via shortcut → jendela `PDF Studio` (Shell), PrintWindow OK, exit 0 (`beta-evidence/installed-startmenu-launch.png`, `installed-shortcut-launch.json`) |
| Shortcut Desktop | PASS | `C:\Users\ramdh\OneDrive\Desktop\PDF Studio.lnk`; metadata sama; launch via shortcut → jendela `PDF Studio`, PrintWindow OK, exit 0 (`beta-evidence/installed-desktop-launch.png`, `installed-shortcut-launch.json`) |
| Uninstall silent | PASS | exit 0; folder aplikasi, kedua shortcut, dan registry uninstall terhapus |
| APPDATA preservation saat uninstall | PASS | sentinel uji + `config.json`/`favorites.json`/`history.json` byte & SHA-256 identik sebelum/sesudah (`beta-evidence/appdata-before-install.json`, `installed-uninstall-check.json`); sentinel uji dihapus setelah verifikasi agar APPDATA kembali seperti semula |
| Multi-file backend: 8 DOCX → 1 PDF | PASS | test `selftest::test_multiple_word_and_html_files_combine_to_one_pdf`; output `beta-evidence/generated/8_word_jadi_1.pdf` = 8 halaman, urutan `word_1`…`word_8` (PyMuPDF) |
| Multi-file backend: 2 HTML → 1 PDF | PASS | test yang sama; `beta-evidence/generated/2_html_jadi_1.pdf` = 2 halaman ("Satu", "Dua") |
| Multi-file mapping UI → JobSpec | PASS | test `app::tests::word_and_html_multiselect_map_to_combined_jobspec_in_order`, `tools::tests::office_and_html_jobspecs_track_all_selected_inputs` |
| Multi-file: gambar → PDF | PASS (fungsi lama, tetap lulus) | `selftest::test_images_render_redact_sign` memakai `images_to_pdf` dengan 2 gambar; picker JPG/Scan `multiple = true` |
| Cleanup folder sementara multi-file | PASS | test `convert_many_combines_eight_files_into_one_pdf_in_order` & `convert_many_failure_cleans_up_and_creates_no_output`; tidak ada folder `pdfstudio_combine_*` tersisa di TEMP |
| Proses tersisa | PASS | 0 proses `pdf-studio`/`soffice`/`tesseract`/`ISCC` setelah verifikasi |

### Test baru halaman Semua Alat

- `ui::shell::content::tests::all_tools_catalog_covers_32_backend_tools_exactly_once` — 32 tool backend, tiap tool tepat sekali, semua tab kategori tidak kosong dan bersama-sama mencakup 32 tool.
- `ui::shell::content::tests::featured_cards_match_design_02_texts_and_order` — 12 kartu unggulan, teks & urutan persis desain, label 5 tab.
- `ui::shell::content::tests::all_tools_geometry_constants_match_design` — konstanta 48 px filter, 267×104 kartu, gap 18/20.
- `ui::shell::tests::all_tools_page_layout_tabs_navigation_and_favorites` — harness Shell 1440×900: lebar filter ≈1136, 5 tab berjarak 130 px, 12 kartu 4 kolom × 3 baris, ukuran & jarak kartu sesuai, jarak filter→grid 26 px, tidak ada overlap/keluar konten; klik tiap tab menyaring grid (Organisasi 7, Optimasi 3, Konversi 10, Edit & keamanan 12) dan mempertahankan halaman; tab Semua kembali 12 kartu; klik bintang men-toggle favorit tanpa navigasi; klik kartu membuka `Tool::MergePdf`.

### Screenshot halaman (dari `pdf-studio.exe` hasil ekstrak ZIP, `--page=... --shot=... --size=1280x800 --shot-delay=1.2`, APPDATA terisolasi)

`dashboard`, `tools`, `merge`, `split`, `compress`, `editor`, `convert`, `recent`, `settings`, `about`, `word_to_pdf`, `jpg_to_pdf` — semuanya exit 0 dan PNG valid (243–338 KB) di `D:\Semester 5\PAI\beta-evidence\screens\`. Tambahan `tools_dark.png` (dark theme) dan `_contact_sheet.png` yang sudah diregenerasi dari screenshot build ini.

Catatan visual Semua Alat:
- Perbandingan side-by-side target Figma vs rilis ada di `beta-evidence/all-tools-release/comparison_light_target_vs_release.png` dan `comparison_dark_target_vs_release.png` (target di kiri, rilis di kanan).
- Target berukuran 1440×900; host ini memakai DPI 125% dan work area layar membatasi client height menjadi 864 logical (screenshot fisik 1800×1080) saat `--size=1440x900`, sehingga capture 1440 hanya setinggi 864 logical. Koordinat konten yang relevan (filter y≈216..263, kartu baris y≈290..393, 414..517, 538..641; kolom x≈270..537, 555..822, 840..1107, 1125..1392) terukur cocok dengan target; halaman penuh dengan sidebar/footer terverifikasi pada `tools.png` (1280×800).
- Perbedaan yang disengaja dari PNG target: sidebar/top bar Shell saat ini (penyimpanan dihitung otomatis, gear Pengaturan, pemilih tema, tombol bantuan), breadcrumb tanpa nomor frame (`PDF Studio / Semua Alat`), dan bintang favorit tersembunyi saat kartu tidak di-hover/difokus. Tidak ada perubahan pada halaman lain.

---

## 6. Status per area (jujur, tanpa klaim berlebih)

| Area | Status pada build ini | Keterangan |
|---|---|---|
| F0–F5 | PASS historis; tidak dijalankan ulang | Tidak ada perubahan pada area ini selain UI Semua Alat (frontend Shell) |
| F6.1–F6.1.1 | PASS historis; tidak dijalankan ulang | Backend/overwrite tidak diubah |
| F6 — 32 workflow | PARTIAL (31 PASS evidence historis; Add Page Numbers custom native PARTIAL; default native PASS) | Tidak dijalankan ulang native pada build ini; suite 176 test lulus |
| F7 — visual/accessibility | PARTIAL | Halaman Semua Alat Light/Dark terverifikasi visual + test harness interaksi; 12 screenshot halaman dari exe final PASS; audit native Tab/Narrator dsb. tidak diulang; **Narrator audio/transkrip NOT TESTED** |
| F8 — shutdown/idle | PASS historis; **tidak diuji ulang** sesuai instruksi | Kode F8 tidak diubah; suite regresi tetap lulus |
| F9 — finalisasi produk | PARTIAL | 32 tool tetap dan seluruhnya terjangkau dari Semua Alat; suite naik 172 → 176 test lulus; dialog native manual multi-select dan interaksi klik manual di jendela live belum diuji |
| F10 — packaging/installer | PARTIAL | ZIP, installer, default Shell, shortcut Desktop & Start Menu, uninstall + APPDATA preservation: **PASS di host ini**. **Clean-machine VM: NOT TESTED pada build ini** |
| Multi-file → satu PDF | PASS (backend & mapping); **interaksi dialog native manual: NOT TESTED** | Lihat bagian 7 |
| Halaman Semua Alat (02) | PASS (visual Light/Dark + automated layout/interaction); **audit manual/Narrator: NOT TESTED** | Desain 02 untuk header, filter, 12 kartu terpenuhi; 20 tool lain lewat tab; sidebar/topbar dipertahankan sengaja |

---

## 7. Yang BELUM diuji / PARTIAL / risiko

### Tidak diuji pada build ini
- **Interaksi manual dialog file Explorer** (multi-select `Ctrl`/`Shift` dengan mouse/keyboard di jendela live): **NOT TESTED** — mapping multi-input → JobSpec dan backend diuji otomatis; kode memakai `rfd::FileDialog::pick_files()` yang sama dengan Gabung PDF.
- **Klik tab/kartu/bintang secara manual di jendela live + pembacaan Narrator**: **NOT TESTED** — filter, navigasi, favorit, dan fokus terverifikasi lewat test harness egui dan screenshot state awal; bukan bukti audit manual native/asesibilitas penuh.
- **Clean-machine VM guest** (install/uninstall/launch/dependency pada mesin bersih): **NOT TESTED** untuk artefak 25 Desember 2026; VM mati. Bukti guest sebelumnya (PARTIAL) berlaku untuk artefak lama.
- **Narrator audio/transkrip**, audit fokus native lengkap, full F7 native state: **NOT TESTED** di build ini.
- **F8** active-close/idle: **tidak diuji ulang** (kode tidak diubah; sesuai batasan sesi).
- F0–F6 native end-to-end: tidak diuji ulang di build ini.
- Office/HTML multi-file dengan campuran format atau file rusak di UI native: hanya diuji lewat unit test kegagalan.
- Screenshot halaman Semua Alat di jendela live pada 1440×900 penuh: host membatasi client 1440×864; halaman penuh terverifikasi di 1280×800.
- Code signing / notarization: tidak ada (installer unsigned).

### Known limitations
- Tab **Semua** pada halaman Semua Alat hanya menampilkan 12 kartu unggulan sesuai desain; 20 alat lain ada di tab kategori masing-masing. Ini keputusan desain, bukan tool hilang.
- Add Page Numbers kustom native masih PARTIAL (backend + default native PASS; percobaan native kustom terakhir belum sesuai).
- Konversi Office tanpa LibreOffice hanya teks; `.doc/.ppt/.xls` butuh LibreOffice. Excel fallback membaca satu worksheet.
- PDF/A best-effort, belum sertifikasi universal.
- OCR bergantung Tesseract & model bahasa; Argos/Ghostscript/browser headless opsional.
- Create Forms menghasilkan field statis berlabel, bukan widget interaktif.
- Multi-file: satu file gagal → seluruh operasi dibatalkan (tidak ada PDF parsial). Konversi berurutan, jadi batch besar lebih lama (8 file Word = 8 proses konversi + 1 merge). Urutan mengikuti urutan file dari dialog.
- Nama output default dari stem file pertama; pengguna dapat mengubahnya.
- Figma menampilkan penyimpanan hardcode “34%” dan sidebar/topbar yang sedikit berbeda; aplikasi memakai penyimpanan terhitung dan mempertahankan Shell saat ini.

### Risiko
- Karena multi-file memanggil konversi per file berurutan dalam satu job, kegagalan satu file (mis. DOCX rusak) menggagalkan seluruh batch; pesan error menyebut file yang gagal (`Gagal mengonversi <path>: ...`).
- Library `rfd` membuka dialog native; urutan file yang dikembalikan dapat berbeda dari urutan tampilan Explorer (umumnya urutan pemilihan). Pengguna perlu memeriksa urutan di daftar file sebelum menjalankan.
- Installer tidak ditandatangani; SmartScreen dapat menampilkan peringatan.
- File sementara konversi berada di `%TEMP%\pdfstudio_combine_<pid>_<n>` dan didaftarkan ke registry cleanup; bila proses dibunuh paksa (bukan close normal), cleanup bergantung startup berikutnya/registry.
- Perubahan UI Semua Alat menambah 17 ikon baru dan layout kustom; sudah dicakup test ikon, layout 900×600/1440×900, Light/Dark, dan screenshot rilis, tetapi audit native manual tetap terbuka.

---

## 8. Bukti & lokasi

- Test log build ini: `D:\Semester 5\PAI\beta-evidence\cargo-test-2026-12-25.out` (SHA-256 `EF7BEE5801D96539E46CCE391504AC2EC7831DB8DB6D24CD789EE4DBF872BA5F`; ringkasan: `test result: ok. 176 passed; 0 failed; 0 ignored`).
- Bukti native & screenshot: `D:\Semester 5\PAI\beta-evidence\`
  - `portable-default-launch.png`, `portable-legacy-launch.png`, `portable-gallery-launch.png`
  - `installed-desktop-launch.png`, `installed-startmenu-launch.png`
  - `installed-shortcut-launch.json`, `installed-uninstall-check.json`, `appdata-before-install.json`
  - `screens\*.png` (12 halaman + `tools_dark.png` + `_contact_sheet.png`)
  - `all-tools-release\all_tools_light_1440.png`, `all_tools_dark_1440.png`, `comparison_light_target_vs_release.png`, `comparison_dark_target_vs_release.png`
  - `user-ui\0_02___Semua_Alat.png`, `user-ui\1_02___Semua_Alat___Dark.png` (target desain dari pengguna)
  - `generated\8_word_jadi_1.pdf` (8 halaman), `generated\2_html_jadi_1.pdf` (2 halaman)
  - `word8\*.docx`, `images3\*.png`, `html2\*.html` (fixture)
  - `portable\` (hasil ekstrak ZIP terbaru), `portable-appdata\`/`screens-appdata\` (store terisolasi untuk pengujian portable)
- Artefak: `D:\Semester 5\PAI\pdf-studio\dist\`
- Checksum mesin: `dist\FINAL_ARTIFACT_SHA256.json`, `dist\PDF-Studio-0.1.0-Windows-x64\SHA256.json` (di dalam paket), `dist\PDF-Studio-0.1.0-Windows-x64.zip.sha256`

---

## 9. Keputusan rilis

**LIMITED BETA — NOT READY untuk rilis final tanpa batasan.** Halaman Semua Alat (konten utama: header, filter 5 tab, 12 kartu Light/Dark, seluruh 32 tool lewat tab, favorit) lulus verifikasi visual + test otomatis; default launch Shell, installer per-user, shortcut, uninstall dengan APPDATA preservation, ZIP portable, dan fitur multi-file (backend + mapping + 8 Word → 1 PDF) lulus pada host ini. Sisa gate: verifikasi native manual dialog multi-select dan klik/fokus/Narrator halaman Semua Alat, clean-machine VM untuk artefak 25 Desember 2026, Add Page Numbers kustom native, Narrator audio, dan full F7 native state/focus.
