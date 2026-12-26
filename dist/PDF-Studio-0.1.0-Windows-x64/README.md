# PDF Studio

PDF Studio adalah aplikasi desktop Windows lokal untuk mengelola PDF, konversi, OCR, dan utilitas dokumen.

Versi: 0.1.0 (Limited Beta) — build 25 Desember 2026.

## Persyaratan

- Windows 64-bit
- PDFium disertakan pada paket Release (`pdfium.dll` di folder yang sama dengan `pdf-studio.exe`)
- LibreOffice, Tesseract OCR, Argos Translate, Ghostscript, dan browser headless bersifat opsional sesuai tool

## Jalankan

### Portable (ZIP)

1. Ekstrak `dist/PDF-Studio-0.1.0-Windows-x64.zip`.
2. Pastikan `pdf-studio.exe` dan `pdfium.dll` berada pada folder yang sama.
3. Jalankan `pdf-studio.exe` tanpa argumen. UI Shell terbaru langsung terbuka.

### Installer

Jalankan `dist/PDF-Studio-0.1.0-Setup.exe` (per-user, tanpa administrator). Installer membuat shortcut Start Menu dan Desktop, lalu aplikasi dapat dibuka dari shortcut tersebut.

Launcher legacy hanya sebagai fallback kompatibilitas melalui `pdf-studio.exe --legacy`. Opsi `--gallery` adalah galeri komponen untuk pemeriksaan visual, bukan tampilan default pengguna.

## Halaman Semua Alat

Halaman **Semua alat** di Shell UI mengikuti desain 02 untuk Light dan Dark:

- Baris filter dengan 5 tab: **Semua**, **Organisasi**, **Optimasi**, **Konversi**, **Edit & keamanan**.
- Tab **Semua** menampilkan 12 kartu alat unggulan (4 kolom × 3 baris) sesuai desain: Gabung PDF, Pisah PDF, Kompres PDF, Putar PDF, PDF ke Word, PDF ke Excel, PDF ke JPG, Watermark, Nomor halaman, Tanda tangan, OCR PDF, Proteksi PDF.
- Tab kategori menyaring kartu dan membuka 20 alat backend lainnya, sehingga seluruh 32 tool tetap dapat diakses dari halaman ini.
- Bintang favorit muncul di pojok kartu saat kartu di-hover/difokus atau saat alat sudah difavoritkan; klik bintang tidak membuka tool.

## Konversi banyak file menjadi satu PDF

Tool yang membuat PDF dari file sumber menerima beberapa file sekaligus dari dialog file Explorer:

| Tool | File yang bisa dipilih banyak | Hasil |
|---|---|---|
| Word to PDF | `.docx`, `.doc` | Semua file dikonversi berurutan lalu digabung menjadi satu PDF |
| PowerPoint to PDF | `.pptx`, `.ppt` | Sama, satu PDF |
| Excel to PDF | `.xlsx`, `.xls` | Sama, satu PDF |
| HTML to PDF | `.html`, `.htm` | Sama, satu PDF |
| JPG to PDF | `.jpg`, `.jpeg`, `.png`, `.bmp`, `.webp` | Setiap gambar menjadi satu halaman dalam satu PDF |
| Scan to PDF | `.jpg`, `.jpeg`, `.png`, `.bmp`, `.webp`, `.tif`, `.tiff` | Setiap gambar menjadi halaman A4 dalam satu PDF |

Cara pakai: buka tool, klik tombol pilih file (misalnya **Pilih Satu atau Beberapa Dokumen Word...**), pilih beberapa file dengan `Ctrl`/`Shift` atau `Ctrl+A` di dialog Explorer, lalu klik **Jalankan** (di Shell) atau jalankan tool seperti biasa. Urutan halaman/hasil mengikuti urutan file yang dipilih. Contoh: 8 file Word terpilih → 1 PDF berisi 8 bagian berurutan.

Catatan:

- Jika salah satu file gagal dikonversi, seluruh operasi dibatalkan dan tidak ada PDF hasil yang ditulis; folder kerja sementara dibersihkan.
- Konversi Office memakai LibreOffice bila terpasang. Tanpa LibreOffice, fallback mengekstrak teks (tata letak, gambar, tabel tidak dipertahankan; format lama `.doc/.ppt/.xls` membutuhkan LibreOffice).
- HTML memakai Edge/Chrome headless bila terpasang; tanpa browser, fallback berupa teks biasa.

## Dependency

- PDFium: wajib untuk preview/Edit/operasi PDF yang memuat PDFium.
- LibreOffice: digunakan untuk konversi Office yang mempertahankan format.
- Tesseract: digunakan OCR PDF.
- Argos Translate: digunakan terjemahan PDF offline.
- Ghostscript: digunakan konversi PDF/A dengan validasi PDF/A independen apabila dikonfigurasi.
- Browser headless: meningkatkan konversi HTML; fallback teks tersedia jika browser tidak ditemukan.

## Penyimpanan

Konfigurasi, favorit, dan history disimpan di `%APPDATA%\PDF Studio`. Folder ekspor dapat dipilih melalui Pengaturan atau per operasi.

## Paket dan checksum

- ZIP Release: `dist/PDF-Studio-0.1.0-Windows-x64.zip`
- Installer Inno Setup: `dist/PDF-Studio-0.1.0-Setup.exe`
- SHA-256 seluruh artefak final dan bukti verifikasi: `BETA_RELEASE_REPORT.md` dan `dist/FINAL_ARTIFACT_SHA256.json`
- SHA-256 executable build ini: `6FF195E9B7C808F25E1C12326189A32F29DF6A0F4B5574C38B7B8CFEBEC26DD1`
- SHA-256 PDFium: `11D98455FB929224AE006EE7FF4166ACD8E251A76BD258938E8BAF8A4458D710`

Installer bekerja per-user tanpa memerlukan administrator. Uninstaller tidak menghapus folder `%APPDATA%\PDF Studio`.

## Batasan yang diketahui

- Status rilis: LIMITED BETA; belum siap untuk rilis final tanpa batasan (lihat `BETA_RELEASE_REPORT.md`).
- Konversi Office fallback hanya mempertahankan teks. PPT/Word/XLSX dapat kehilangan layout, gambar, dan format; Excel fallback memilih satu worksheet.
- PDF/A adalah konversi best-effort dan belum menjadi sertifikasi universal.
- PDF hasil OCR bergantung pada kualitas model dan bahasa Tesseract.
- Create Forms menghasilkan field statis berlabel, bukan widget interaktif.
- Pengujian native pada mesin bersih (VM guest), audio Narrator, dan penerimaan manual beberapa alur UI masih terbatas/belum diuji; lihat laporan beta untuk rincian status per area.
