# Matriks verifikasi F6–F8

PASS berarti kriteria pada baris tersebut terbukti; FAIL berarti ditemukan kegagalan, PARTIAL berarti baru sebagian terbukti, dan NOT TESTED berarti belum tersedia bukti memadai. PASS untuk satu skenario tidak meluluskan seluruh fase. Laporan terperinci: [F6 native](F6_NATIVE_TEST_REPORT.md), [F7 visual dan aksesibilitas](F7_VISUAL_ACCESSIBILITY_REPORT.md), [F8 benchmark](F8_PERFORMANCE_BENCHMARK.md).

## F6 — 32 workflow

| Alat | Status UI → hasil | Metode / bukti | Kendala dan tindak lanjut |
|---|---|---|---|
| Gabung PDF | PASS | Picker dan drop Windows, isi dan urutan PDF, overwrite, history setelah restart: [F6.1](F6_1_REPORT.md). | Bukti yang disetujui dipertahankan. |
| Pisah PDF | PASS | Form Windows `2-3,1`; rentang invalid ditolak. Setiap N=2 menghasilkan grup `[1,2]` dan `[3]`; folder bernomor yang sudah ada tetap utuh. | [Bukti lama](design_reference/acceptance/split-ranges-native.json) · [bukti N=2](design_reference/acceptance/f6-batch/closure-page-checks.json). |
| Hapus Halaman | PASS | Hapus `2` menyisakan halaman 1 dan 3; hapus semua ditolak. Batal pada konflik output mempertahankan file lama tanpa job baru. | [Konflik](design_reference/acceptance/f6-batch/closure-scenario-checks.json). |
| Ekstrak Halaman | PASS | Ekstrak `1,3` benar; `99` ditolak. Batal pada konflik output mempertahankan file lama tanpa job baru. | [Konflik](design_reference/acceptance/f6-batch/closure-scenario-checks.json). |
| Organisasi PDF | PASS | Urutan `3,1,2` benar; `3,1,3` menghasilkan dua salinan halaman 3 sesuai urutan yang diketik. `99` ditolak tanpa keluaran. | [Bukti duplikat](design_reference/acceptance/f6-batch/closure-page-checks.json) · [rentang invalid](design_reference/acceptance/f6-batch/scenario-checks.json). |
| Scan ke PDF | PASS | Dua gambar merah/biru, berurutan, pada dua halaman A4. Grayscale terukur di render; gambar dengan signature salah ditolak tanpa publikasi. | [Bukti tambahan](design_reference/acceptance/f6-batch/closure-artifact-checks.json). |
| Kompres PDF | PASS | Picker dan submit Windows; PDF satu halaman dibuka ulang dan teks cocok (812 → 777 byte). Target yang sudah ada ditolak dengan history `failed` dan isi lama tetap utuh. | [Rekaman](design_reference/acceptance/compress-native.json) · [konflik](design_reference/acceptance/f6-batch/closure-scenario-checks.json). |
| Perbaiki PDF | PASS | `startxref` rusak dipulihkan lewat PDFium, dengan tiga halaman dan teks asli; PDF valid tetap terbaca. File tanpa header, page tree hilang, dan pemulihan tanpa PDFium gagal tanpa output. | [Bukti](design_reference/acceptance/f6-batch/repair-remediation-checks.json). |
| OCR PDF | PASS | Pemilihan dan submit Windows; PDF hasil 10 halaman memiliki teks yang terverifikasi. [Benchmark dan bukti](F8_REPORT.md#ocr-dan-working-set-windows). | Kasus executable hilang terpisah di bawah. |
| JPG ke PDF | PASS | Dua warna dan urutan benar; ukuran halaman 240×150 dan 150×240 pt. JPG rusak ditolak tanpa publikasi. | [Bukti tambahan](design_reference/acceptance/f6-batch/closure-artifact-checks.json). |
| Word ke PDF | PASS | DOCX valid/invalid dan executable LibreOffice benar-benar absen diverifikasi di guest: PDF text-only 613 byte, NATIVE ACCEPTANCE; broken ZIP failed tanpa output. [Bukti guest](design_reference/acceptance/f6-office-absence-final/). | Text-only fallback: format/gambar/tabel tidak dipertahankan. |
| PPT ke PDF | PASS | PPTX tiga slide/marker diverifikasi saat LibreOffice benar-benar absen: PDF 3 halaman 1110 byte; broken ZIP failed tanpa output. [Bukti guest](design_reference/acceptance/f6-office-absence-final/). | Text-only fallback; layout/gambar tidak dipertahankan. |
| Excel ke PDF | PASS | XLSX multi-sheet diverifikasi saat LibreOffice benar-benar absen: fallback 1 halaman text-only 659 byte; broken ZIP failed tanpa output. [Bukti guest](design_reference/acceptance/f6-office-absence-final/). | Excel fallback reads one worksheet only. |
| HTML ke PDF | PASS | Edge dan Chrome mempertahankan judul/paragraf. Setelah proses Edge terisolasi gagal, fallback teks mempertahankan isi. Setelah perbaikan, sumber terkunci gagal dengan `os error 32` tanpa PDF kosong. | [Bukti](design_reference/acceptance/f6-batch/closure-options-checks.json). |
| PDF ke JPG | PASS | Tiga halaman menghasilkan tiga JPEG 1240×1754; [kontak visual](design_reference/acceptance/f6-batch/pdf-to-jpg-three-pages.png). PDF tanpa header ditolak di preflight, sebelum job konversi. | [Bukti pesan UI](design_reference/acceptance/f6-batch/pdf_to_jpg-closure-preflight-corrupt.json). |
| PDF ke Word | PASS | Struktur DOCX dan impor LibreOffice diperiksa; input PDF tanpa header ditolak tanpa publikasi. | Backend ekspor teks. [Bukti](design_reference/acceptance/f6-batch/closure-artifact-checks.json). |
| PDF ke PPT | PASS | Tiga slide XML terurut dan teks per slide bertahan melalui impor LibreOffice; PDF tanpa header ditolak tanpa publikasi. | Backend ekspor teks. [Bukti](design_reference/acceptance/f6-batch/closure-artifact-checks.json). |
| PDF ke Excel | PASS | Sembilan sel kolom A diperiksa; teks dari ketiga halaman bertahan melalui impor LibreOffice. PDF tanpa header ditolak tanpa publikasi. | Backend ekspor teks. [Bukti](design_reference/acceptance/f6-batch/closure-artifact-checks.json). |
| PDF ke PDF/A | PASS | [Empat pelanggaran lama](design_reference/acceptance/pdfa-verapdf-1b.xml) diperbaiki pada fixture native: 129 aturan veraPDF PDF/A-1b lulus, 0 gagal; tiga halaman, ukuran berbeda, warna sampel dan teks dipertahankan. Input rusak, Ghostscript tidak tersedia, dan proses yang gagal memuat DLL ditolak tanpa publikasi. | [Bukti](design_reference/acceptance/f6-batch/pdfa-remediation-checks.json). Verifikasi ISO per dokumen dilakukan dengan veraPDF. |
| Putar PDF | PASS | Halaman `2` saja diputar secara terpisah 90°, 180°, 270°; teks tetap utuh. Halaman `99` ditolak. | [Bukti 90° dan rentang invalid](design_reference/acceptance/f6-batch/followup-checks.json) · [180°/270°](design_reference/acceptance/f6-batch/closure-page-checks.json). |
| Tambah Nomor Halaman | PARTIAL | Default native lewat UI: `1 / 3`, `2 / 3`, `3 / 3` di bawah tengah, history sukses, PDF dibuka ulang. Backend custom `pages=2, format=Halaman 1, start=7, pos=top-right` diverifikasi independen. | Native custom UI latest run submitted page2/top-right but independent PDF remained `1 / 3`; format/start cannot be claimed native PASS. [Bukti](design_reference/acceptance/f6-add-page-numbers-native-custom-final/). |
| Tambah Watermark | PASS | Overlay bawaan pada tiga halaman, sudut 45° dan opacity 20%. Subset `2` hanya memberi overlay di halaman tersebut. Teks kosong gagal tanpa publikasi. | [Bukti](design_reference/acceptance/f6-batch/closure-options-checks.json). |
| Edit PDF | PASS | Buka, preview PDFium, navigasi halaman 2, simpan salinan. Teks hanya ada di halaman target; history menyimpan ukuran yang tepat. Penggantian dari preview yang masih memuat menyimpan dokumen kedua. | [F6.4](F6_4_REPORT.md) · [history dan penggantian](design_reference/acceptance/f6-batch/closure-scenario-checks.json). |
| Crop PDF | PASS | Pengaturan bawaan mengubah CropBox dan MediaBox; opsi MediaBox nonaktif hanya mengubah CropBox. Teks bertahan; margin berlebih gagal tanpa output. | [Bukti](design_reference/acceptance/f6-batch/closure-options-checks.json). |
| Buka Proteksi PDF | PASS | Round-trip internal dan fixture PyMuPDF berhasil dengan password benar; hasil dapat dibuka tanpa password dan teks utuh. Password salah dan PDF tanpa enkripsi ditolak tanpa publikasi. | [Bukti sebelum dan sesudah perbaikan](design_reference/acceptance/f6-batch/unlock-interop-checks.json). |
| Proteksi PDF | PASS | Password user kosong gagal tanpa publikasi. Dengan owner terpisah, PyMuPDF meminta password, menerima user dan owner, menolak password salah, dan mempertahankan ketiga halaman. | [Bukti](design_reference/acceptance/f6-batch/closure-scenario-checks.json). |
| Tanda Tangani PDF | PASS | Gambar tanda tangan visual di kanan bawah halaman terakhir secara bawaan, dan hanya pada halaman 2 saat dipilih. JPEG palsu gagal tanpa output. | Tanda tangan visual. [Bukti](design_reference/acceptance/f6-batch/closure-scenario-checks.json). |
| Bandingkan PDF | PASS | History dan laporan TXT memuat selisih benar; verdict selisih dan identik tampil di UI. Satu atau tiga input ditolak tanpa job; tiga input sebelumnya diam-diam dipangkas. | [Tiga input](design_reference/acceptance/f6-batch/compare_pdf-remediation-three-input.json) · [verdict selisih](design_reference/acceptance/f6-batch/compare_pdf-fixed-different.json) · [identik](design_reference/acceptance/f6-batch/compare_pdf-closure-identical.json). |
| Redaksi PDF | PASS | Setelah perbaikan, area di luar halaman dan halaman `99` ditolak tanpa output. Uji ulang kasus normal: piksel target hitam, tiga halaman dirasterisasi, teks tidak bisa diekstrak. | [Bukti awal dan uji ulang](design_reference/acceptance/f6-batch/closure-scenario-checks.json). |
| Buat Formulir | PASS | Footer satu halaman diperbaiki. Lima belas field menghasilkan dua halaman (12+3 kotak statis); footer `1 dari 2` dan `2 dari 2` benar, tanpa widget. Field kosong ditolak tanpa output. | [Bukti](design_reference/acceptance/f6-batch/closure-page-checks.json). |
| Validasi PDF | PASS | Dua submit dalam satu instance: PDF valid `job-1`, PDF rusak `job-2`. Verdict `VALID` dan `TIDAK VALID` terbaca di toast; kedua history tanpa file. | [History dan string UI](design_reference/acceptance/f6-batch/validate-same-instance.json). |
| Terjemahkan PDF | PASS | Kedua arah en↔id diverifikasi. PDF tanpa teks ditolak dengan petunjuk OCR; tiga kegagalan dependensi dicatat. | PDF keluaran berupa teks. [Bukti](design_reference/acceptance/f6-batch/closure-artifact-checks.json). |

Bukti batch untuk baris di atas: [langkah dan hasil](F6_NATIVE_TEST_REPORT.md#batch-native-19-workflow) · [rekap verifikasi artefak](design_reference/acceptance/f6-batch/checks.json).

**Rekap workflow saat ini: 31 PASS, 1 PARTIAL, 0 FAIL, 0 NOT TESTED.** Word/PPT/Excel→PDF dan Tesseract/LibreOffice absence kini lulus dengan bukti guest. Hanya Add Page Numbers custom native UI masih PARTIAL; backend custom lulus independen.

[Rencana dan bukti penutupan F6](F6_NATIVE_TEST_REPORT.md#penutupan-f6--bukti-yang-masih-dibutuhkan) memisahkan pemeriksaan manual Nomor Halaman dari pengujian tanpa executable di guest Windows.

| Dependensi / kondisi | Status | Bukti | Tindak lanjut |
|---|---|---|---|
| Tesseract + model `eng` tersedia | PASS | Release dan debug menerbitkan PDF OCR yang dapat dicari. | — |
| Model `eng` tidak tersedia | PASS | [Log](design_reference/acceptance/ocr-missing-data.txt): executable aktif, folder model kosong; gagal tanpa PDF. | — |
| Executable Tesseract tidak tersedia | PASS | Guest genuine absence: `where tesseract` exit 1, fixed paths false, OCR scan job failed with Tesseract-not-installed message, no output. [Bukti guest](design_reference/acceptance/f6-office-absence-final/). | — |
| PDFium tersedia | PASS | Preview dan salinan Editor Windows [F6.4](F6_4_REPORT.md). | — |
| PDFium tidak tersedia | PASS | Salinan release dijalankan dari direktori temporer tanpa DLL dengan APPDATA terisolasi. Picker menerima PDF valid, Editor menampilkan pesan `pdfium.dll tidak ditemukan`, dan Simpan tetap nonaktif. [Screenshot](design_reference/acceptance/editor-missing-pdfium.png). | Tidak mengubah instalasi atau DLL proyek. |
| Argos: tersedia, CLI hilang, model hilang, CLI gagal berjalan | PASS | Native menghasilkan terjemahan dengan model, serta tiga kegagalan berbeda dalam environment terisolasi. [Bukti](F6_NATIVE_TEST_REPORT.md#dependensi-batch). | — |
| Ghostscript: tersedia, tidak dikonfigurasi, atau gagal memuat DLL | PASS | Artefak native lolos veraPDF; tanpa konfigurasi atau saat proses gagal memuat DLL job gagal tanpa file. [Bukti](design_reference/acceptance/f6-batch/pdfa-remediation-checks.json). | — |
| LibreOffice tersedia | PASS | Word, PPT, dan Excel menerbitkan PDF yang dapat dibuka; ketiga history menyebut LibreOffice. | Kasus negatif dan fallback dilacak terpisah. |
| LibreOffice tidak tersedia | PASS | Guest genuine absence: `where soffice` exit 1, fixed paths false, valid DOCX/PPTX/XLSX fallback succeeded; three broken ZIP fixtures failed no output. [Bukti guest](design_reference/acceptance/f6-office-absence-final/). | Text-only fallback and Excel one worksheet limitation accepted. |

## F7 — Visual, keyboard dan aksesibilitas

Metode visual: 22 capture Windows 1280×800 (11 halaman × 2 tema), APPDATA terisolasi. Sepuluh pasang dibandingkan dengan ekspor frame Figma yang tersimpan di proyek. [Light](design_reference/acceptance/comparison-light.png) · [Dark](design_reference/acceptance/comparison-dark.png) · [Capture Windows](design_reference/acceptance/shell/).

Tambahan: [22 capture Windows 900×600](design_reference/acceptance/shell-900/). Jalur Ctrl+K → pencarian → Enter terbukti membuka form Validasi dari Beranda; fokus lintas halaman dan Narrator tetap terbuka.

| Halaman / tes | Status | Temuan di Light dan Dark / bukti | Tindak lanjut |
|---|---|---|---|
| Beranda | PASS | Picker Windows membawa PDF tiga halaman ke Editor; grid dan ringkasan F5 terlihat dengan fixture di kedua ukuran/tema. [Bukti](F7_VISUAL_ACCESSIBILITY_REPORT.md#lanjutan-acceptance--capture-fixture-f5-dan-workflow). | Fokus lintas kontrol dilacak terpisah. |
| Semua Alat | PARTIAL | [Grid kartu per kategori](design_reference/acceptance/f7-final/contact.png) menggantikan daftar datar di dua ukuran. | Uji fokus dan aksi favorit dalam state berisi. |
| Gabung | PASS | Area unggah dan daftar sejalan pada tingkat struktur; [F6.1](F6_1_REPORT.md) menyimpan bukti interaksi yang disetujui. | Paritas seluruh state dan akses keyboard tidak disimpulkan. |
| Pisah | PARTIAL | Picker dan mode rentang `1-2,3` pada layout baru menulis dua PDF dengan halaman benar. [Bukti](design_reference/acceptance/f7-split-editor/checks.json). | Validasi dan kedua mode lain pada layout baru belum diuji ulang. |
| Kompres | PASS | Picker dan submit lossless di layout baru; PDF tiga halaman dibuka ulang dan ukuran cocok dengan history. [Bukti](design_reference/acceptance/f7-final-followup/artifact-checks.json). | Lossy tidak didukung. |
| Editor | PARTIAL | [Preview halaman 2](design_reference/acceptance/f7-final/900x600-dark-editor.png), simpan salinan dengan marker hanya di halaman 2, ukuran cocok dengan history. [Bukti keluaran](design_reference/acceptance/f7-split-editor/checks.json). | Fokus lintas kontrol dan modal belum lengkap. |
| Konversi | PARTIAL | PDF to Word dari kartu direktori sukses; tiga marker dan history terverifikasi. | Rute lainnya, folder, persistensi dan keyboard masih terbuka. |
| File Terbaru | PARTIAL | Fixture empat status tampil di kedua ukuran/tema; UI saat ini merangkum riwayat tanpa aksi per baris. | Aksi pada kondisi yang relevan belum dibuktikan. |
| Pengaturan | PARTIAL | Panel Umum dan Penyimpanan dipisah pada kedua tema. | Verifikasi fokus dan persistensi ekspor. |
| Tentang | PASS | Nama, versi, dan deskripsi terpisah; [capture](design_reference/acceptance/f7-final/contact.png) kedua tema dan ukuran. | — |
| Favorit | PARTIAL | Keadaan kosong dan berisi fixture dua favorit ditangkap pada kedua ukuran/tema. | Tambah/hapus, rute, dan navigasi keyboard belum lengkap. |
| UI Automation: kolom Rentang Halaman | PASS | Windows UIA menemukan nama `Rentang halaman` [F7](F7_REPORT.md). | Jangan menggeneralisasi ke kontrol lain. |
| UI Automation: pencarian global | PASS | Inspeksi pada halaman Pisah Dark 900×600 menampilkan nama `Cari alat atau file` pada kolom. | Nama tombol hapus dan pengumuman Narrator belum diuji. |
| Urutan fokus, shortcut, focus ring, seluruh state | PARTIAL | Tab dan Shift+Tab 24 langkah × 4 profil (1280×800/900×600 × Light/Dark), 24 nama fokus, 0 tanpa nama. [Tab](design_reference/acceptance/f7-focus-native/) · [Shift+Tab](design_reference/acceptance/f7-keyboard-extra/). | Focus ring visual, activation semua state dan navigasi lintas halaman belum lengkap. |
| Pembaca layar dan keterbacaan lintas halaman | PARTIAL | [Kontras pasangan warna tertentu dan nama UIA](F7_VISUAL_ACCESSIBILITY_REPORT.md#final-acceptance--verifikasi-parsial) diperiksa. | Narrator dengan audio belum dibuktikan. |
| Kontras pasangan state tambahan | FAIL | [Audit token](design_reference/acceptance/f7-final-followup/contrast-tokens.csv) mendapati pasangan muted, placeholder, ikon tema dan error di bawah acuan. | Cakupan native seluruh state masih terbuka. |

## F8 — Performa

| Item | Status | Metode / bukti | Kendala dan tindak lanjut |
|---|---|---|---|
| OCR 60,1 MB, debug/release | PASS | Native: 41,98 s / 16,64 s; output 10 halaman pada kedua profil. [Data debug](design_reference/acceptance/ocr-debug.json) · [release](design_reference/acceptance/ocr-release.json). | Satu run per profil; bukan perbandingan sebelum/sesudah. |
| Working set PDF Studio selama OCR | PASS | Sampel 150 ms; puncak teramati 452,3 MiB debug / 502,8 MiB release. | Anak Tesseract tidak termasuk. |
| Working set seluruh process tree | PASS | [Final Debug/Release](F8_PERFORMANCE_BENCHMARK.md#final-acceptance--urutan-lengkap-debug-dan-release) mencatat PID/PPID, umur teramati, CPU dan working set untuk OCR, LibreOffice dan Argos. | Sampling dapat melewatkan proses singkat; shared pages tidak dijumlahkan sebagai memori unik. |
| Respons saat konversi 24 halaman | PASS | Harness egui: perpindahan halaman dan tema selama job nyata [F8](F8_REPORT.md#benchmark-responsivitas). | Bukan pengukuran GPU atau frame Windows native. |
| Beberapa job nyata beruntun, debug/release | PASS | Kedua profil: OCR sukses → Word sukses → Hapus Halaman gagal tanpa publikasi → Argos sukses; PDF hasil dibuka ulang. | — |
| Respons native dan backlog saat OCR aktif | PASS | Debug/Release: Ctrl+K, navigasi, perubahan tema, dua job menunggu, duplikat ditolak, history terminal berurutan. [Bukti](F8_PERFORMANCE_BENCHMARK.md#respons-dan-backlog-setelah-perbaikan--pass-pada-kedua-profil). | Durasi satu run per profil bukan perbandingan terkontrol. |
| Pelepasan resource dan temporary files | PASS | Tujuh siklus per profil, 21 history records/profile, preview 1→3 berulang, TEMP/staging 0; handle/thread stabil. [Bukti](design_reference/acceptance/f8-idle-cycles-7/). | Lifetime tak terbatas tidak disimpulkan; sampling dan shared working-set tetap dibatasi.
| Penutupan saat job aktif | PASS | Release dan Debug: close dikonfirmasi saat OCR, LibreOffice/Word, dan Argos aktif; seluruh child teramati berhenti; staging dan temp PDF Studio hilang; tidak ada history/PDF final. [Bukti fixed](design_reference/acceptance/f8-close-active-fixed/). | Sampling tetap dibatasi interval; proses singkat dapat terlewat.

**Gate:** F8 PASS untuk active-close dan idle plateau berulang. F6 dan F7 tetap terbuka: guest/absence dan manual Nomor Halaman untuk F6, serta coverage aksesibilitas/rute/narrator dan visual final untuk F7. F9 tidak dimulai. Perbaikan Beranda/Konversi terbatas pada shell; backend, launcher default, dan data F5 dipertahankan.

Regresi diulang pada [batch audit F6](F6_NATIVE_TEST_REPORT.md#audit-lanjutan--batch-f6) (APPDATA terisolasi, Ghostscript 10.08.1): `cargo fmt --check`, `cargo check --locked`, build debug dan release terkunci, **162 tes lulus, 0 gagal**, serta smoke Windows shell dan legacy pada kedua profil. Hasil regresi tidak mengubah status acceptance skenario native yang belum terbukti.

Regresi terakhir setelah kode F7: format, locked check, locked builds Debug/Release, **162 tes lulus, 0 gagal**, dan smoke Windows shell/legacy kedua profil. Linker Windows sempat mengembalikan `Permission denied` pada executable tes saat batch bertumpang-tindih; pengulangan `cargo test --locked` setelah proses sebelumnya selesai lulus.

Setelah perbaikan fokus OCR: format, locked check, locked builds Debug/Release, `cargo test --locked` (**162 lulus, 0 gagal**), serta shell dan legacy Debug/Release lulus. Build Release sempat terkena `os error 32` karena EXE sedang dipakai selama capture; percobaan ulang setelah capture selesai lulus. [Log, SHA-256, dan capture smoke](design_reference/acceptance/final-ocr-regression/).
