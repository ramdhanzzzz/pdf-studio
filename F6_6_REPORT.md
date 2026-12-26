# F6.6 — Verifikasi terpadu (parsial)

Format, locked check, build debug/release, smoke shell Light/Dark, dan smoke legacy exit 0 berhasil dengan APPDATA terisolasi. Suite penuh sebelum perluasan matriks layout: 156 lulus, 0 gagal. Tes layout yang diperluas ke 32 rute alat, enam ukuran, dan dua tema lulus saat dijalankan terpisah. [Bukti visual](design_reference/f6_f8/).

## Verifikasi lanjutan

Publikasi generik satu file kini memakai staging dan snapshot target; tes konfirmasi dengan backend nyata memverifikasi Timpa, Simpan sebagai nama baru, dan penolakan target yang berubah setelah dialog terbuka. Uji tujuan ekspor memakai fixture PDF nyata. Pemeriksaan format, locked check, build debug/release, smoke shell/legacy, serta suite penuh **157 lulus, 0 gagal** berhasil dengan APPDATA terisolasi.

Publikasi multi-output generik juga memakai staging dan snapshot isi. Tes mencakup timpa, batal, folder baru, dan target kedua yang berubah sebelum publikasi tanpa menghasilkan file pertama. Suite setelah perubahan multi-output: **158 lulus, 0 gagal**; format, locked check, dan build debug/release lulus.

Acceptance belum terpenuhi: seluruh 32 alur belum dijalankan end-to-end via UI dengan fixture valid/invalid, keberadaan/ketiadaan dependensi, dan pemeriksaan hasil aktual. Launcher legacy tetap default.

OCR dengan Tesseract tersedia sekarang terverifikasi melalui form Windows dan keluaran aktual, termasuk ekstraksi teks pada seluruh 10 halaman scan. Detail bukti dan waktu ada di [F8_REPORT.md](F8_REPORT.md#ocr-dan-working-set-windows). Skenario Tesseract tidak tersedia belum dibuktikan melalui UI; hasil ini tidak digunakan untuk menandai alat lain lulus.

Uji negatif Windows dengan executable Tesseract tersedia dan `TESSDATA_PREFIX` menunjuk folder kosong: job gagal pada halaman pertama, tidak memublikasikan PDF, dan pesan menyebut `eng.traineddata` yang tidak bisa dimuat. [Log error](design_reference/acceptance/ocr-missing-data.txt). Ini memverifikasi model bahasa hilang; executable hilang belum diuji.
