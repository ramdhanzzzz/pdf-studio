# F8 — Benchmark Windows: process tree OCR

Windows 11 Home 10.0.26300, AMD Ryzen 7 4800H, RAM fisik 16.505.966.592 byte. Shell native 1280×800, APPDATA terisolasi, satu run per profil. Scan 10 halaman (60.126.753 byte, tanpa layer teks); file keluaran 10.154.000 byte dan teks penanda diverifikasi pada 10 halaman untuk kedua profil.

| Profil | Klik sampai history | Peak working set tree | Working set parent awal → idle | CPU kumulatif parent di akhir | PID turunan terlihat | Handle / thread parent awal → idle |
|---|---:|---:|---:|---:|---|---|
| Debug | 42,10 s | 627,9 MiB | 107,4 → 119,5 MiB | 80,63 s | 10 Tesseract, 1 conhost | 781/25 → 773/39 |
| Release | 16,88 s | 615,5 MiB | 105,2 → 105,9 MiB | 11,92 s | 10 Tesseract, 10 conhost | 776/25 → 789/42 |

Data: [debug CSV](design_reference/acceptance/ocr-tree-debug.csv) · [debug metadata](design_reference/acceptance/ocr-tree-debug.json) · [release CSV](design_reference/acceptance/ocr-tree-release.csv) · [release metadata](design_reference/acceptance/ocr-tree-release.json) · [sampler](design_reference/acceptance/sample-process-tree.py).

Sampler membaca PID turunan, working set, CPU kumulatif, handle, dan thread pada interval nominal 100 ms ditambah waktu sampling. Jumlah working set dapat menghitung halaman bersama lebih dari sekali. Proses yang berlangsung di antara sampel bisa terlewat; CPU parent mencakup startup dan idle. Semua Tesseract yang terlihat hilang dari sampel sebelum aplikasi ditutup normal. Satu `conhost.exe` pada debug masih terlihat pada sampel shutdown terakhir; sampler tetap menunggu turunan yang teramati dan berakhir dalam batas tunggu, tetapi CSV tidak merekam timestamp exit eksplisit. Thread parent masih lebih banyak saat idle; satu job per profil tidak cukup untuk menyimpulkan leak atau retensi permanen.

**Terbuka:** LibreOffice/Argos, kegagalan dan penutupan saat aktif, CPU seluruh tree yang dapat dijumlahkan secara andal, urutan sukses–sukses–gagal–pulih, perpindahan halaman saat benchmark, inventaris staging/temp, dan beberapa siklus idle. Angka debug/release membandingkan profil build, bukan optimasi sebelum–sesudah.

Hasil OCR di atas tetap menjadi baseline. Status berikut mencatat pengukuran final yang berhasil dikumpulkan.

## Final acceptance — rangkaian Release parsial

PDF Studio 0.1.0 Release menjalankan OCR scan satu halaman, DOCX ke PDF dengan LibreOffice, lalu Hapus Halaman pada PDF dengan header invalid. APPDATA dan TEMP tersendiri. [Riwayat dan snapshot resource](design_reference/acceptance/f8-final/release-partial/run.json) · [Process tree](design_reference/acceptance/f8-final/release-partial/tree.csv).

| Job | Terminal | Submit → history | Working set setelah 2 detik idle | Keluaran |
|---|---|---:|---:|---|
| OCR | Sukses | 1,16 s | 109,7 MiB | [49.060 byte](design_reference/acceptance/f8-final/release-partial/scan_ocr.pdf); PyMuPDF membaca marker pada 1 halaman. |
| Word → PDF | Sukses | 6,00 s | 111,3 MiB | [PDF satu halaman](design_reference/acceptance/f8-final/release-partial/office.pdf); PyMuPDF membaca `NATIVE ACCEPTANCE`, ukuran cocok dengan history. |
| Hapus Halaman | Gagal | 0,19 s | 112,6 MiB | Header invalid; tidak ada PDF pada path hasil yang tercatat. |

TEMP dan staging kosong setelah tiga job. Sampel teramati mencakup Tesseract (puncak 162,1 MiB), `soffice.exe` dan dua PID `soffice.bin` (puncak satu proses 280,8 MiB), serta `opencltest.exe` dan `conhost.exe`. CSV mencatat PID, PPID, waktu pembuatan, CPU kumulatif, working set, dan sampel pertama setelah PID hilang. **ACCEPTED LIMITATION:** interval nominal 60 ms ditambah overhead; proses singkat mungkin terlewat, waktu exit dibatasi interval sampel, dan penjumlahan working set dapat menghitung shared pages berulang.

Percobaan ini berhenti saat picker untuk langkah pemulihan tidak terkonfirmasi. Bukti historisnya dipertahankan; run berikut menyelesaikan keempat job.

## Final acceptance — urutan lengkap Debug dan Release

Satu proses PDF Studio 0.1.0 per profil, shell Windows 1280×800, APPDATA/TEMP terisolasi. Keempat job disubmit melalui form dan picker Windows, dengan terminal history ditunggu sebelum job berikutnya. Rangkaian ini membuktikan pemulihan setelah kegagalan; tidak mengukur backlog dengan beberapa job menunggu bersamaan.

| Job | Hasil | Debug: detik / idle MiB | Release: detik / idle MiB |
|---|---|---:|---:|
| OCR | Sukses; satu halaman dengan teks yang bisa dicari | 2,32 / 120,8 | 1,16 / 109,9 |
| Word → PDF | Sukses via LibreOffice; `NATIVE ACCEPTANCE` | 6,19 / 122,4 | 6,01 / 111,6 |
| Hapus Halaman | Gagal karena header invalid; tanpa output | 0,19 / 123,5 | 0,20 / 112,4 |
| Terjemahkan PDF | Sukses via Argos; `Halo dunia.` | 11,25 / 124,4 | 10,69 / 113,1 |

PyMuPDF membuka ketiga PDF sukses pada tiap profil dan ukuran semua keluaran cocok dengan history. [Artefak, riwayat, dan sampel Debug](design_reference/acceptance/f8-final/debug/) · [Release](design_reference/acceptance/f8-final/release/). Respons Ctrl+K berhasil dibuktikan sementara OCR Debug belum terminal; percobaan OCR Release satu halaman tidak membuktikan respons saat aktif.

Preview diganti dari dokumen satu halaman ke tiga halaman dan kembali ke halaman pertama. Idle sesudah masing-masing preview: 125,2 → 125,4 MiB Debug; 118,1 → 118,2 MiB Release. Tidak ada staging tersisa. Satu direktori cache TorchInductor kosong tersisa di TEMP terisolasi pada masing-masing profil setelah Argos; **ACCEPTED LIMITATION** dependensi. Sampel menunjukkan kenaikan kecil dalam satu urutan dan tidak cukup untuk menyimpulkan ada atau tidaknya leak jangka panjang.

| Proses contoh | Debug: PID / PPID · durasi teramati · CPU · peak MiB | Release: PID / PPID · durasi teramati · CPU · peak MiB |
|---|---|---|
| Tesseract | 5936 / 14164 · 0,79 s · 0,70 s · 162,2 | 19624 / 20196 · 0,90 s · 0,63 s · 162,1 |
| `soffice.bin` (peak) | 17480 / 6376 · 4,77 s · 2,59 s · 280,2 | 20288 / 9404 · 4,59 s · 2,63 s · 280,9 |
| Argos CLI | 17128 / 14164 · 11,24 s · 0,02 s · 4,8 | 10628 / 20196 · 10,52 s · 0,02 s · 4,8 |
| Python turunan Argos (peak) | 18648 / 8948 · 11,19 s · 10,39 s · 472,6 | 2248 / 18596 · 10,48 s · 9,64 s · 472,3 |

Seluruh PID yang teramati hilang dari sampel saat penutupan normal. Durasi dihitung dari waktu pembuatan sampai sampel pertama tanpa PID, CPU dari sampel terakhir, dan peak dari sampel yang terlihat. Batas interval dan shared pages di atas tetap berlaku. **Status:** urutan sukses–sukses–gagal–sukses dan pengukuran process tree terbukti; coverage respons Release saat aktif, antrean menunggu, dan plateau berulang masih parsial.

## Lanjutan acceptance — fokus saat OCR aktif

[Trace Release sebelum perbaikan](design_reference/acceptance/f8-ocr-focus-before/interaction.jsonl): OCR 32 halaman masih aktif saat Ctrl+K memfokuskan pencarian. Selama langkah berikutnya, fokus teramati berada pada jendela `C:\Program Files\Tesseract-OCR\tesseract.exe`; picker Validasi tidak dapat dioperasikan oleh harness. [Process tree](design_reference/acceptance/f8-ocr-focus-before/tree.csv) menyertakan handle dan thread. Ini bukti kegagalan fokus saat aktif; percobaan tersebut tidak membuktikan backlog. Perbaikan menjalankan proses konsol OCR tanpa membuka jendela Windows.

### Respons dan backlog setelah perbaikan — PASS pada kedua profil

Windows shell 1280×800, satu instance per profil, APPDATA/TEMP terisolasi. OCR memproses 32 halaman scan sintetis tanpa text layer. Saat OCR belum terminal, Ctrl+K memfokuskan pencarian, navigasi membuka Validasi lalu Hapus Halaman, tema berubah dari Dark ke Light (tercatat di config), dan navigasi membuka Editor. Validasi valid dan Hapus Halaman invalid benar-benar disubmit saat OCR aktif; panel menunjukkan `1 berjalan` dan `2 antre`. Submit ulang Validasi memunculkan pesan duplikat; jumlah antrean tetap satu pada saat duplikat dicoba.

History terminal: OCR sukses (`job-1`) → Validasi sukses dengan verdict `VALID` dan tanpa file (`job-2`) → Hapus Halaman gagal tanpa publikasi (`job-3`). PyMuPDF mengonfirmasi 32 halaman berteks pada kedua output OCR dan ukuran cocok dengan history. Perkiraan dari trace pertama hingga history OCR: 59,89 s Release dan 182,89 s Debug pada host saat pengujian; pengukuran tersebut bukan perbandingan performa terkontrol. Polling harness Debug sempat timeout sebelum history ditulis; file history yang akhirnya tersimpan dan keluaran diperiksa ulang secara independen. [Release](design_reference/acceptance/f8-active-backlog/release/) · [Debug](design_reference/acceptance/f8-active-backlog/debug/).

### Penutupan aktif — FAIL cleanup pada Windows Release

Setiap skenario memakai proses dan APPDATA/TEMP terpisah. Harness menunggu proses anak terlihat, meminta close jendela, dan memilih `Tutup aplikasi` dalam dialog `Operasi masih berjalan`. Saat dikonfirmasi, pekerjaan belum terminal. Ketiganya menutup PDF Studio; tidak ada PDF final terbit atau record terminal pada history, tetapi proses turunan masih aktif dan staging tertinggal.

| Operasi | Sampel anak terakhir setelah parent hilang | Sisa saat inspeksi akhir |
|---|---:|---|
| OCR | Tesseract PID 2684, 0,75 s | Staging, PNG dan PDF antara OCR |
| LibreOffice (Word → PDF) | `soffice.exe` PID 20332 / `soffice.bin` PID 16488, 15,59 s | Staging, profil sementara, PDF antara, dan cache NVIDIA di APPDATA lab |
| Argos | CLI PID 18580 dan dua Python, 10,10 s | Staging dan folder cache TorchInductor di TEMP |

Seluruh anak yang teramati akhirnya hilang dari sampel dalam batas pengamatan. Selisih di tabel adalah **batas bawah** berdasarkan sampel, bukan durasi exact. [Trace dialog, daftar sisa, CSV process tree, dan pemeriksaan tiap kasus](design_reference/acceptance/f8-close-active/). Ini **BLOCKER F8** untuk cleanup saat penutupan aktif; hasil cleanup normal setelah job selesai tetap berlaku. Penutupan aktif belum diulang pada Debug.

### Empat siklus idle setelah terminal — Debug dan Release

Satu instance per profil menjalankan empat kali OCR sukses → Hapus Halaman invalid gagal → Kompres lossless sukses, mengganti preview 1 → 3 halaman, lalu idle tiga detik. Panel job selesai dibersihkan sebelum siklus berikutnya. Delapan PDF dibuka ulang per profil; 12 record terminal per profil cocok dengan urutan dan file aktual. TEMP/staging kosong pada keempat snapshot tiap profil; seluruh PID yang teramati hilang ketika aplikasi ditutup normal. [CSV, history, output dan ringkasan](design_reference/acceptance/f8-idle-cycles/).

| Profil | Working set idle MiB siklus 1–4 | Handle | Thread | CPU kumulatif (s) |
|---|---|---|---|---|
| Debug | 130,48 → 131,65 → 132,69 → 133,82 | 820 → 823 → 818 → 821 | 43 → 43 → 39 → 39 | 12,88 → 24,95 → 37,09 → 48,67 |
| Release | 118,32 → 119,82 → 120,65 → 121,78 | 816 → 817 → 815 → 815 | 43 → 43 → 42 → 39 | 8,02 → 15,06 → 23,11 → 30,41 |

**PASS plateau berulang (batas acceptance):** run 7-siklus terbaru pada Release dan Debug mencatat 21 history records/profile, 14 PDF output verified/profile, TEMP/staging 0, dan handle/thread tetap dalam rentang sempit. Working set cycle 4→7 naik sekitar 3,21 MiB Release dan 3,09 MiB Debug; tidak ada pertumbuhan resource terus-menerus dalam rentang tujuh siklus. Infinite lifetime, leak jangka sangat panjang, dan shared working-set unik tetap tidak disimpulkan. [Bukti](design_reference/acceptance/f8-idle-cycles-7/).
