# F6 — Audit shell PDF Studio

**Kesimpulan:** shell `--shell` memiliki navigasi, tema, F4 dan persistensi F5, tetapi belum menjalankan satu pun dari 32 workflow PDF dari form pengguna. Launcher default masih UI lama, yang menyediakan form dan jalur eksekusi untuk semua tool. Panel demo F4 menguji siklus job, bukan pengganti bukti workflow shell.

## Bukti dan cakupan

- Kode: `src/ui/shell/{mod,content,page,sidebar,topbar}.rs`, `src/app.rs`, `src/tools.rs`, `src/selftest.rs`, komponen UI, job runner, overwrite, platform, dan store.
- Referensi: `design_reference/01-*` sampai `10-*` (Light/Dark). ID frame tersedia di `src/ui/shell/page.rs`. Penilaian di bawah bersifat struktural; bukan pengukuran selisih piksel atau audit kontras seluruh state.
- Capture release: 20 kombinasi halaman/tema di 1280×800 dan 24 di 900×600 (10 halaman + Favorit dan OCR, kedua tema), menggunakan APPDATA terisolasi. Launch/capture berhasil; keberhasilan capture tidak membuktikan semua aksi dapat dijangkau atau layout bebas clipping. Capture sementara: `%TEMP%\opencode\f6_audit\shots`.
- Run audit `cargo test --locked` dengan APPDATA terisolasi: **151 lulus, 0 gagal, 0 diabaikan**. Termasuk layout headless, aksi sidebar/help/search-focus, dan output backend nyata melalui submit programatik shell; ini belum membuktikan workflow dari form shell. Baseline F5: restart tema, default folder dan favorit diverifikasi; Split di UI lama menghasilkan tiga PDF, tercatat di history, dan dialog Batal/Timpa diuji. Smoke `quick,fail,panic` menguji pipeline demo/history. Data F5 dipertahankan.

## 10 halaman utama

| Halaman | Yang tersedia | Selisih dari Figma dan perilaku yang perlu dibuktikan |
|---|---|---|
| 01 Beranda | Chrome, judul, placeholder dan panel uji | Isi utama, pemilihan PDF, kartu alat dan aktivitas nyata belum ada. Pengambilan data harus memakai riwayat F5 dengan empty state; jangan pakai nama file mockup. |
| 02 Semua Alat | Direktori 32 tombol, toggle favorit, navigasi ke `Page::Tool`; grid 1/2 kolom | Tidak ada tab kategori/grid kartu Figma, pencarian atau no-results. Judul banyak yang masih Inggris. Klik kartu dan bintang harus menjadi aksi independen. |
| 03 Gabung PDF | Header, placeholder dan pilihan lokasi | Drop zone, daftar berurutan, tambah/hapus/urutkan, validasi minimal dua PDF, nama keluaran, submit dan hasil PDF belum terhubung. |
| 04 Pisah PDF | Header, placeholder dan pilihan lokasi | Pemilihan sumber, metode/rentang, validasi halaman dan daftar hasil belum terhubung. Pertahankan tiga mode backend; nama/prefix seperti desain perlu menyesuaikan kontrak yang ada. |
| 05 Kompres PDF | Header, placeholder dan pilihan lokasi | Pemilihan PDF, submit, ukuran awal/akhir dan hasil belum terhubung. Tiga tingkat dalam desain tidak setara dengan backend lossless tunggal. Jangan tampilkan tingkat fiktif atau janjikan penghematan. |
| 06 PDF Editor | Rute independen, placeholder, lokasi keluaran | Canvas, thumbnail, zoom, kontrol halaman dan simpan belum ada. Backend yang ada mendukung render, tambah teks, dan tool edit tertentu; toolbar anotasi penuh dan edit teks lama tidak punya kontrak setara. |
| 07 Konversi PDF | Rute independen, placeholder, lokasi keluaran | Pemilihan arah/format dan form belum ada. Tunjukkan batas ekspor teks dan fallback Office; gunakan tool yang sama dengan katalog agar validasi dan destinasi konsisten. |
| 08 File Terbaru | Card berisi record F5, indikator status, empty state | Format waktu masih RFC3339; keberadaan `output_path` saja tidak membuktikan anak output masih ada. Tidak ada aksi buka hasil/lokasi di daftar. Bedakan hasil pesan tanpa artefak, keluaran hilang, dan multi-file parsial. |
| 09 Pengaturan | Tema, folder default, pengaturan overwrite dan setelah selesai memakai store F5 | Bagian fungsional sudah ada; tata letak, grouping dan teks bantuan belum sepenuhnya mengikuti referensi. Verifikasi System/Light/Dark, picker batal, folder tidak valid dan save error. |
| 10 Tentang | Header dan placeholder | Kartu identitas/versi, keterangan pemrosesan lokal dan informasi kemampuan/dependensi belum ada. Hindari klaim fitur yang belum berfungsi. |

Komponen yang sudah dapat dipakai: `Card`, `UiButton`, `page_header`, `input`, `dropdown`, `badge`, `status`, `confirm`, `job_panel`, `toast`, `progress`, `search`, `nav_item` dan `theme_switch`. Drop zone, daftar file yang dapat diurutkan, kartu tool, hasil per operasi, dan canvas editor masih perlu dirakit. Kedua tema memakai palette; untuk form yang belum ada, focus/disabled/warning/error, kontras dan clipping belum dapat dinilai. Pertahankan isian primary Dark `#d1333d`.

## Inventaris 32 tool dan bukti backend

**Cara membaca:** tiga rute khusus (Gabung/Pisah/Kompres) dan 28 rute generik ditambah `EditPdf` sebagai workflow utama Editor = 32. Saat ini `EditPdf` juga dapat dicapai sebagai `Page::Tool(EditPdf)` dari direktori; Editor dan Konversi adalah rute terpisah yang belum mengeksekusi tool. Semua baris mempunyai pola shell yang sama: judul/bantuan, placeholder, kontrol tujuan global dan kemungkinan panel uji; tidak ada input file/form, validasi per tool, submit, status hasil nyata, pesan error backend melalui form, atau buka output. UI lama memakai `JobSpec` dan F4/F5; validasi awal umumnya kelengkapan/range widget, validasi dokumen dilakukan backend. Hasil F4 berupa ringkasan/detail dan aksi lokasi bila output tersedia. Referensi detail per baris menunjuk assertion di `src/selftest.rs`; tidak berarti alur form shell telah lulus.

| # | Tool | Input/validasi yang perlu tampil di shell | Backend, keluaran dan bukti/limit hasil |
|---|---|---|---|
| 1 | MergePdf | ≥2 PDF terbaca, urutan, nama target | `merge_pdfs` → PDF; tes membuka dan menghitung 5 halaman. Tambah verifikasi urutan isi. |
| 2 | SplitPdf | PDF, rentang/setiap halaman/setiap N; batas dan N positif | `split_pdf` → folder PDF; tes jumlah file ketiga mode; F5 UI lama menghasilkan 3 PDF. |
| 3 | RemovePages | PDF + daftar halaman valid; jangan hapus semua | `remove_pages` → PDF, tes jumlah halaman. |
| 4 | ExtractPages | PDF + daftar/rentang valid | `extract_pages` → PDF, tes jumlah halaman. |
| 5 | OrganizePdf | PDF + urutan halaman valid | `organize_pdf` → PDF, tes jumlah dan teks halaman awal. |
| 6 | ScanToPdf | Gambar berurutan, grayscale opsional; bukan kontrol perangkat scanner | `images_to_pdf` mode scan → PDF, tes 2 halaman. |
| 7 | CompressPdf | PDF; hanya lossless | `compress_pdf` → PDF, tes file dan jumlah halaman; laporkan perubahan byte apa adanya. |
| 8 | RepairPdf | PDF terbaca sejauh yang didukung | `repair_pdf` → PDF, tes hasil dari fixture normal; pemulihan dokumen rusak belum dibuktikan oleh fixture itu. |
| 9 | OcrPdf | PDF, bahasa dan data Tesseract/PDFium | `ocr_pdf` → PDF; tes output dan jumlah halaman kondisional; cabang tanpa Tesseract menguji error. |
| 10 | JpgToPdf | Daftar gambar valid, opsi halaman/margin | `images_to_pdf` → PDF; tes 2 halaman. |
| 11 | WordToPdf | File dokumen yang didukung | `office_to_pdf` → PDF; DOCX round trip, fidelitas bergantung LibreOffice/fallback. |
| 12 | PptToPdf | File presentasi yang didukung | Dispatch sama; PPTX round trip, limit yang sama. |
| 13 | ExcelToPdf | File spreadsheet yang didukung | Dispatch sama; XLSX round trip, limit yang sama. |
| 14 | HtmlToPdf | HTML lokal terbaca | `html_to_pdf` → PDF; fixture menghasilkan PDF terbaca; batas fallback harus terlihat. |
| 15 | PdfToJpg | PDF, DPI/kualitas/grayscale, PDFium | `pdf_to_jpg` → JPEG per halaman; tes jumlah hasil, cek file dapat didekode pada gate shell. |
| 16 | PdfToWord | PDF, jelaskan ekspor teks | `pdf_to_docx` → DOCX; tes container ZIP dan round trip; bukan reproduksi layout. |
| 17 | PdfToPpt | PDF, jelaskan ekspor teks | `pdf_to_pptx` → PPTX; assertion container/round trip, batas sama. |
| 18 | PdfToExcel | PDF, jelaskan ekspor teks | `pdf_to_xlsx` → XLSX; assertion container/round trip; bukan rekonstruksi tabel. |
| 19 | PdfToPdfA | PDF; jelaskan batas konversi | `pdf_to_pdfa` → PDF; tes jumlah halaman, bukan sertifikasi PDF/A. |
| 20 | RotatePdf | PDF, halaman dan sudut tersedia | `rotate_pdf` → PDF; tes `/Rotate` 90°. |
| 21 | AddPageNumbers | PDF, halaman, posisi, format, mulai dan ukuran | `add_page_numbers` → PDF, tes struktur/isi. |
| 22 | AddWatermark | PDF, halaman, teks, ukuran, opacity, sudut, warna | `add_watermark` → PDF, tes jumlah halaman/teks. |
| 23 | EditPdf | PDF, halaman, teks baru, koordinat, ukuran, warna | `add_text` → PDF; tes teks hasil. Preview terpisah lewat PDFium; edit teks lama di luar kemampuan ini. |
| 24 | CropPdf | PDF, halaman, margin dan opsi MediaBox; area sisa positif | `crop_pdf` → PDF, tes box; crop bukan penghapusan konten. |
| 25 | UnlockPdf | PDF dan kata sandi yang sah | `unlock_pdf` → PDF; tes kata sandi salah dan file hasil terbaca dengan jumlah halaman benar. Input rahasia jangan masuk history/log. |
| 26 | ProtectPdf | PDF dan kata sandi sesuai kontrak | `protect_pdf` → PDF; tes hasil terenkripsi. Input rahasia jangan masuk history/log. |
| 27 | SignPdf | PDF, gambar tanda tangan, halaman/semua, nama dan lebar | `sign_pdf` → PDF; tes buka/jumlah halaman. Ini tanda tangan visual. |
| 28 | ComparePdf | Dua PDF, laporan opsional sesuai dukungan UI | `compare_pdfs` → pesan dan opsional laporan; tes pesan dan file laporan. Mode pesan tidak perlu tombol buka output. |
| 29 | RedactPdf | PDF, halaman, persegi valid dan sistem koordinat PDFium | `redact_pdf` → PDF, tes render dan piksel. Jelaskan efek rasterisasi sesuai backend. |
| 30 | CreateForms | Judul/definisi field; validasi baris dan jenis | `create_form_pdf` → PDF; tes satu halaman; gate shell cek field dapat diisi. |
| 31 | ValidatePdf | Satu PDF; tanpa tujuan ekspor | `validate_pdf` → pesan; tes fixture valid. PDF rusak dapat menghasilkan `Ok` dengan vonis `TIDAK VALID`; presentasikan vonis terpisah dari keberhasilan job. |
| 32 | TranslatePdf | PDF, dua bahasa berbeda, Argos/model tersedia | `translate_pdf` → PDF; tes kondisional dua arah, halaman/konten, dan bahasa sama gagal. Jangan menganggap cabang installed dijalankan tanpa log. |

## Interaksi dan daftar gap

| Prioritas | Interaksi | Temuan |
|---|---|---|
| P0 | Submit, export, overwrite | `ExportSelection` hanya memilih tujuan pada halaman placeholder. Sambungkan tujuan final dan snapshot `JobSpec` ke submit F4. Batal, pindah folder, dan timpa harus memakai preflight F5; jangan memakai nilai Settings baru untuk job yang sudah antre. |
| P0 | Progress/status/toast/job panel | F4 menyediakan antre, dedup, spinner/bar indeterminate, error/panic dan detail. Uji dengan file sungguhan. Hapus job antre tersedia; tidak ada cancel pekerjaan berjalan. Demo tidak boleh muncul sebagai aksi workflow produksi. |
| P1 | Sidebar/topbar | Rute aktif dan breadcrumb tersedia; tool/editor/convert menyorot Semua Alat. Help terbuka dengan bantuan per halaman tetapi sebagian copy menjanjikan kontrol yang belum ada; perbaiki Favorit/All Tools dan bantuan sesuai kemampuan riil. |
| P1 | Ctrl+K/Esc | Fokus dan clear/blur ada, hasil/filter, pemilihan keyboard dan no-results belum ada. |
| P1 | Favorit | Stable ID dan persistensi tersedia; tombol nama di halaman Favorit dirender tanpa membaca klik. Tambah navigasi dan tetap pisahkan aksi hapus. |
| P1 | Riwayat | Baca store nyata dan empty state tersedia. Gunakan `output_files` jika ada, toleransi record lama, batasi aksi pada file yang ditemukan. Jangan tampilkan laporan validasi sebagai hasil file hilang. |
| P1 | Theme/Settings | F5 menguji restart eksplisit Light/Dark; jalur preferensi System dan pengulangan panggilan tema patut diuji sebelum perubahan. Screenshot F5 lama bukan bukti panel debug masih ada di Settings: `content.rs` mengecualikan empat halaman F5. |
| P1 | Ukuran/status | Batas launcher 900×600; konten scroll vertikal dan direktori adaptif. Capture awal berhasil; stress test scroll, label/path panjang, modal, file banyak, preview loading/error serta akses footer tetap diperlukan di 900×600 dan 1280×800. |
| P2 | Copy dan warning | Audit rendering `90Â°`/`â†”` sebelum perbaikan (bedakan encoding terminal dari source), lokalisasi label dan petunjuk, raw timestamp. Deprecated `ComboBox::from_id_source` dan warning lain bukan blocker workflow. |

## Kelayakan arsitektur

Shell dapat menampung seluruh workflow tanpa framework baru: rute dan chrome sudah terpisah, kontrak `JobSpec` cukup untuk submit, F4 menangani pekerjaan, F5 memilih lokasi dan mencatat hasil. Yang hilang adalah state form terisolasi per tool, pembentukan spec eksplisit, dan penghubung hasil job ke halaman. Ambil kontrak dan default dari form lama; jangan membuat `App` legacy menjadi widget di shell atau memindahkan seluruh `app.rs`. Editor membutuhkan state preview sendiri; konversi sebaiknya memilih workflow yang sama dengan katalog. Perubahan minimal, urutan dan gate persetujuan ada di [F6_IMPLEMENTATION_PLAN.md](F6_IMPLEMENTATION_PLAN.md).
