# F10 — Release Status

Checkpoint: 25 Desember 2026
Status: **PARTIAL** — ZIP portable, default Shell launch, installer per-user, shortcut Desktop/Start Menu, uninstall + APPDATA preservation PASS di host ini; clean-machine VM acceptance untuk artefak baru **NOT TESTED**; status rilis tetap **LIMITED BETA / NOT READY untuk rilis final tanpa batasan**.

## Artefak final build 25 Desember 2026

- Release ZIP: `dist/PDF-Studio-0.1.0-Windows-x64.zip` — SHA-256 `35439217CD34796642A3A01633C6335463A6170B1E26AC3AE5857068E5C20354` (17,053,902 byte)
- Installer Inno Setup: `dist/PDF-Studio-0.1.0-Setup.exe` — SHA-256 `9F64EA392C6137CEA71C14151B4B1BFF41990DEF210D5889EE51E4FAFBA42E36` (13,072,465 byte)
- Executable Release (`pdf-studio.exe`): SHA-256 `6FF195E9B7C808F25E1C12326189A32F29DF6A0F4B5574C38B7B8CFEBEC26DD1` (35,439,984 byte)
- PDFium (`pdfium.dll`): SHA-256 `11D98455FB929224AE006EE7FF4166ACD8E251A76BD258938E8BAF8A4458D710` (7,904,768 byte)
- Checksum gabungan: `dist/FINAL_ARTIFACT_SHA256.json`; hash ZIP juga di `dist/PDF-Studio-0.1.0-Windows-x64.zip.sha256` (sudah dicocokkan).
- Isi paket: EXE, PDFium DLL, README, RELEASE_NOTES, SHA256.json, logo PNG/SVG/ICO, font Inter + lisensi OFL, seluruh lisensi third-party.

Hash artefak build sebelumnya (24 Desember 2026, **tidak berlaku** untuk build ini): ZIP `A67DDA09...`, installer `9F748718...`, EXE `8C2B5E7B...`. Hash artefak sebelum source hilang (`F827E17E...`, `9378332E...`, `E061078C...`) juga historis.

## Verifikasi host ini (25 Desember 2026)

- `cargo fmt --check`: PASS (exit 0); `cargo check --locked`: PASS; `cargo test --locked`: **176 passed, 0 failed, 0 ignored** (414.49 dtk; log `beta-evidence/cargo-test-2026-12-25.out`); Release build PASS; Inno Setup compile PASS (exit 0).
- ZIP diekstrak bersih ke `beta-evidence/portable/PDF-Studio-0.1.0-Windows-x64`; EXE/DLL hash cocok dengan build; README/RELEASE_NOTES build 25 Desember 2026 ada di dalam ZIP.
- `pdf-studio.exe` tanpa argumen (APPDATA terisolasi): jendela `PDF Studio` hidup, menampilkan **Shell Dashboard**, WM_CLOSE exit 0 (screenshot PrintWindow `beta-evidence/portable-default-launch.png`). Tidak perlu `--shell`.
- `--legacy`: jendela `PDF Studio - Toolkit PDF Lokal`, exit 0 setelah close (`beta-evidence/portable-legacy-launch.png`).
- `--gallery`: jendela `PDF Studio - Galeri Komponen`, exit 0 setelah close (`beta-evidence/portable-gallery-launch.png`).
- Matriks halaman Shell dari exe ZIP tanpa `--shell` (via `--page=... --shot=... --size=1280x800`): dashboard, tools, merge, split, compress, editor, convert, recent, settings, about, word_to_pdf, jpg_to_pdf — 12/12 screenshot valid (`beta-evidence/screens/`), plus `tools_dark.png`; `_contact_sheet.png` sudah diregenerasi dari screenshot build ini.
- Halaman **Semua Alat** (desain 02): Light & Dark capture dari exe ZIP (`beta-evidence/all-tools-release/`), perbandingan side-by-side dengan target pengguna (`comparison_light_target_vs_release.png`, `comparison_dark_target_vs_release.png`), 4 test baru lulus (katalog 32 tool, urutan/teks 12 unggulan, geometri, interaksi tab/klik/favorit). Keputusan yang dipertahankan: sidebar/topbar Shell saat ini, breadcrumb tanpa nomor frame, penyimpanan terhitung, bintang favorit tersembunyi saat istirahat.
- Installer silent per-user (`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /TASKS=desktopicon`): exit 0; EXE & DLL terpasang dengan SHA-256 sama; folder `%LOCALAPPDATA%\Programs\PDF Studio`.
- Shortcut Start Menu (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\PDF Studio.lnk`) dan Desktop (`C:\Users\ramdh\OneDrive\Desktop\PDF Studio.lnk`): target, args kosong, working dir, ikon benar; launch masing-masing via shortcut membuka Shell `PDF Studio` dari EXE terpasang, PrintWindow OK, exit 0 setelah close (`beta-evidence/installed-*-launch.png`, `installed-shortcut-launch.json`).
- Uninstall silent: exit 0; folder aplikasi, kedua shortcut, dan registry uninstall terhapus; `%APPDATA%\PDF Studio` (`config.json`, `favorites.json`, `history.json`) + sentinel uji byte & SHA-256 identik sebelum/sesudah (`appdata-before-install.json`, `installed-uninstall-check.json`). Sentinel uji dihapus setelah verifikasi agar APPDATA kembali seperti semula.
- Fitur multi-file → satu PDF (dipertahankan): test 8 DOCX asli → 1 PDF 8 halaman berurutan PASS; 2 HTML → 1 PDF PASS; mapping UI multi-select → JobSpec PASS. Detail di `BETA_RELEASE_REPORT.md`.
- Tidak ada proses `pdf-studio`/`soffice`/`tesseract`/`ISCC` tersisa; tidak ada folder `pdfstudio_combine_*` di TEMP.
- **Tidak diuji**: interaksi manual dialog file native (multi-select `Ctrl`/`Shift`) — NOT TESTED; klik/fokus manual live + Narrator untuk halaman Semua Alat — NOT TESTED; clean-machine VM untuk artefak baru — NOT TESTED; screenshot halaman penuh 1440×900 live (host membatasi client 1440×864 pada DPI 125%; halaman penuh diverifikasi 1280×800).

## Clean-machine limitation (status keseluruhan)

- Bukti guest sebelumnya (artefak lama, sebelum source hilang): VM `PDF-Studio-F6-Windows` install/uninstall silent, folder aplikasi terhapus, APPDATA sentinel tetap; launch Shell/legacy di guest PARTIAL (bukti screenshot/proses tidak lengkap); full dependency/workflow clean-machine NOT TESTED. VM saat ini mati; tidak diverifikasi ulang untuk build 25 Desember 2026.
- LibreOffice/Tesseract absence pada guest terbukti untuk artefak lama; tidak diuji ulang pada build ini.

## Clean-machine checklist remaining

- Jalankan install, launch pertama, shortcut, uninstall, persistence, dependency, dan residual-file test di lingkungan bersih untuk artefak 25 Desember 2026.
- Verifikasi PDFium dan dependency eksternal opsional di lingkungan bersih.
- Verifikasi manual dialog multi-select (Word/PPT/Excel/HTML/JPG/Scan) di UI native.
- Verifikasi manual fokus/tab/Narrator halaman Semua Alat di UI native.
- Buat signed release artifact bila signing tersedia.
