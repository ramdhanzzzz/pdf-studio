# F8 — Optimasi (parsial)

`src/ui/shell/editor.rs` merender satu halaman PDFium di luar thread UI, membatasi dimensi render, dan menyimpan satu tekstur. Bila dokumen diganti sewaktu render, hasil lama dibuang dan hanya permintaan terbaru dilanjutkan. Zoom memakai tekstur aktif. Job F4 tetap tidak menawarkan pembatalan job aktif.

[Bukti preview](design_reference/f6_f8/editor-preview-dark.png). Build debug/release, smoke shell/legacy, dan suite 156/156 lulus sebelum perluasan matriks layout. Fixture editor yang diuji native: tiga halaman, 1.046 byte sebelum edit dan 1.326 byte sesudah edit. Angka ini adalah verifikasi keluaran, bukan benchmark performa.

## Benchmark responsivitas

Tes `ui_stays_responsive_during_a_real_heavy_pdf_operation` lulus pada kedua profil. Fixture PDF 118.400 byte dikonversi menjadi 24 JPG pada 200 DPI. Durasi job termasuk pembuatan fixture; waktu frame mengukur harness egui, bukan rendering GPU Windows.

| Profil | Durasi job | Frame p95 | Frame terlama |
|---|---:|---:|---:|
| Debug | 31,85 s | 2,07 ms | 12,03 ms |
| Release | 3,18 s | 0,42 ms | 11,61 ms |

Tes berpindah dari Beranda ke File Terbaru dan Settings serta beralih tema saat job masih berjalan. Ini perbandingan profil build, bukan pengukuran sebelum/sesudah perubahan. Ukuran total keluaran dan penggunaan memori tidak direkam. Benchmark PDF besar, OCR, antrean beruntun, dan pergantian dokumen saat preview masih terbuka; acceptance F8 belum terpenuhi.

### OCR dan working set Windows

OCR dijalankan dari picker dan form shell native (release, Tesseract tersedia, APPDATA terisolasi). Fixture scan tanpa layer teks terdiri dari 10 halaman dan berukuran 60.126.753 byte. PDF hasil berukuran 10.154.000 byte; PyMuPDF mengonfirmasi teks penanda dapat diekstrak dari seluruh 10 halaman hasil. Dari klik Jalankan hingga history tertulis: **16,64 detik**. Working set proses PDF Studio: **105,3 MiB** sebelum submit dan puncak sampel **502,8 MiB** selama operasi, interval 150 ms. Angka tidak mencakup proses anak Tesseract dan tidak menjamin puncak yang terjadi di antara sampel terukur. [Data mentah](design_reference/acceptance/ocr-release.json). Benchmark antrean beruntun, peak seluruh process tree, dan perbandingan OCR debug/release masih terbuka.

Pengulangan dengan build debug: **41,98 detik**, working set awal **107,5 MiB**, puncak sampel **452,3 MiB**. Jumlah halaman yang dapat dicari serta ukuran input dan output sama dengan release. [Data debug](design_reference/acceptance/ocr-debug.json). Per profil baru satu eksekusi; belum ada pengukuran process tree atau antrean beruntun.

Pengukuran process tree OCR kemudian dilakukan pada kedua profil dan dicatat di [benchmark Windows](F8_PERFORMANCE_BENCHMARK.md), termasuk urutan native OCR → Word → Hapus Halaman gagal → Argos dan penggantian preview di kedua profil.

Pada acceptance lanjutan, trace UIA Release menemukan fokus berpindah ke jendela konsol Tesseract saat OCR aktif. `src/render.rs` kini menjalankan Tesseract dan lookup `where` tanpa jendela konsol Windows. Ini perubahan peluncuran proses OCR; alur render, eksekusi job dan penyimpanan hasil tidak berubah. Lihat [benchmark Windows](F8_PERFORMANCE_BENCHMARK.md) untuk hasil native dan status gate.

Setelah perbaikan, respons native dan antrean saat OCR aktif terbukti di Debug dan Release. Namun penutupan saat OCR, LibreOffice, atau Argos aktif pada Release meninggalkan staging; proses turunan bertahan sementara sesudah parent keluar. Ini temuan cleanup terpisah dari respons UI dan berbeda dari penutupan normal setelah terminal. [Rincian dan bukti](F8_PERFORMANCE_BENCHMARK.md#penutupan-aktif--fail-cleanup-pada-windows-release).
