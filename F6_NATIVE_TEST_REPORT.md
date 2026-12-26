# F6 — Verifikasi native Windows

Inventaris per alat dan kondisi dependensi: [matriks utama](F6_F8_VERIFICATION_MATRIX.md#f6--32-workflow). Bukti Gabung, Pisah, Kompres, Editor, dan OCR yang sudah sah dipertahankan.

## Validasi PDF

Release, shell Dark 900×600, APPDATA terisolasi. Dari Beranda: Ctrl+K, ketik `Validate PDF`, Enter, `Pilih PDF...`, pilih fixture lewat dialog Windows, lalu `Jalankan`. Dua skenario yang menghasilkan bukti dijalankan pada instance terpisah.

| Input | Ekspektasi | Aktual | Bukti |
|---|---|---|---|
| `valid.pdf`, satu halaman dengan teks sintetis | VALID, tanpa file keluaran | `VALID`, satu halaman; history tanpa output | [History](design_reference/acceptance/validate-valid.pdf.json) |
| `broken.pdf`, teks biasa 14 byte | TIDAK VALID, tanpa file keluaran | `TIDAK VALID` dengan `invalid file header`; history tanpa output | [History](design_reference/acceptance/validate-broken.pdf.json) |

History memberi status job `success` pada keduanya karena pekerjaan menghasilkan verdict; verdict dokumen disimpan di `message`. Percobaan awal mengganti fixture dan submit ulang pada instance yang sama tidak menghasilkan catatan kedua. Penyebab belum terbukti; skenario berturut-turut belum dapat dinyatakan lulus. Belum ada verifikasi pengumuman verdict melalui Narrator.

## Eksekusi dan artefak tambahan

Shell release 1280×800 Dark; setiap eksekusi memakai APPDATA tersendiri. Buka alat lewat Ctrl+K dan Enter, pilih `valid.pdf` melalui picker Windows, lalu klik `Jalankan` dengan opsi bawaan. Fixture satu halaman berisi `NATIVE ACCEPTANCE`. File hasil berada di folder fixture; lokasi absolut dan status `success` tersimpan dalam setiap rekaman history.

| Alat | Hasil yang diperiksa | History |
|---|---|---|
| Perbaiki PDF | PDF 779 byte dapat dibuka; satu halaman dan teks tetap utuh. Ini membuktikan penulisan ulang dokumen valid. | [JSON](design_reference/acceptance/repair_pdf-native.json) |
| PDF ke Word | DOCX 1.007 byte, ZIP tanpa kesalahan, teks ada di XML dokumen. | [JSON](design_reference/acceptance/pdf_to_word-native.json) |
| PDF ke Excel | XLSX 1.667 byte, ZIP tanpa kesalahan, teks ditemukan pada bagian worksheet/shared strings. | [JSON](design_reference/acceptance/pdf_to_excel-native.json) |
| PDF ke PowerPoint | PPTX 4.752 byte, ZIP tanpa kesalahan, teks ditemukan di XML slide pertama. | [JSON](design_reference/acceptance/pdf_to_ppt-native.json) |
| PDF ke JPG | Satu JPEG 63.345 byte dapat didekode; 1240×1754, piksel gelap terdeteksi. | [JSON](design_reference/acceptance/pdf_to_jpg-native.json) |
| PDF ke PDF/A | PDF 1.520 byte dapat dibuka, teks cocok, dan XMP memuat `pdfaid`. Konformitas tidak dinilai. | [JSON](design_reference/acceptance/pdf_to_pdfa-native.json) |
| Putar PDF | PDF 780 byte dapat dibuka; halaman berotasi 90° dan teks tetap cocok. | [JSON](design_reference/acceptance/rotate_pdf-native.json) |

[Rekap pemeriksaan artefak](design_reference/acceptance/f6-artefact-checks.json). Pemeriksaan Office dilakukan terhadap paket dan isi XML, belum melalui aplikasi Office. Percobaan Add Page Numbers belum menghasilkan history dan belum cukup untuk membedakan masalah otomatisasi dari masalah aplikasi. Kriteria negatif, dependensi yang tersisa, dan status per alat tetap dilacak di matriks.

## Pemeriksaan lanjutan atas artefak yang sudah ada

- **Word, Excel, PowerPoint:** LibreOffice dengan profil terisolasi berhasil mengimpor ketiga hasil native dan mengekspor masing-masing menjadi satu halaman PDF. PyMuPDF menemukan teks `NATIVE ACCEPTANCE` pada ketiganya. [Log impor dan pemeriksaan](design_reference/acceptance/f6-office-import.json). Pemeriksaan mencakup keterbacaan satu halaman dan struktur paket yang sebelumnya diperiksa; batas konversi text-only tetap berlaku.
- **PDF/A:** veraPDF dengan profil PDF/A-1b menolak artefak yang sebelumnya dihasilkan melalui shell. Empat aturan gagal: DeviceGray tanpa output intent, font tidak tertanam, dan metadata `Producer` serta `Creator` berbeda antara Info dan XMP. Hasil dapat dibaca sebagai PDF biasa; konformitas PDF/A-1b berstatus **FAIL**. [Laporan XML veraPDF](design_reference/acceptance/pdfa-verapdf-1b.xml).

## Batch native 19 workflow

Windows release shell Dark 900×600; APPDATA terisolasi per skenario. Otomasi menggunakan Ctrl+K dan Enter untuk membuka form, klik tombol picker Windows, mengisi opsi, scroll sampai `Jalankan` terlihat, dan menunggu history. Buat Formulir tidak memerlukan picker. History merekam fixture, opsi halaman yang diketik, Job ID, status, dan lokasi output. [Rekap isi dan ukuran](design_reference/acceptance/f6-batch/checks.json) · [rekaman per alat](design_reference/acceptance/f6-batch/).

- Hapus `2`, ekstrak `1,3`, dan susun `3,1,2` diperiksa dengan label teks berbeda di setiap halaman. Scan dan JPG memakai dua gambar berorientasi berbeda, merah lalu biru; parser memeriksa urutan warna dan ukuran halaman.
- Word, PPT, dan Excel memakai fixture Office satu halaman/slide/sheet. LibreOffice menghasilkan PDF dengan teks yang diharapkan. HTML memakai satu heading dan paragraf; kedua teks muncul pada keluaran Edge.
- Tambah Nomor Halaman: percobaan lama memilih titik klik di luar area scroll. Dengan batas viewport yang diperiksa, klik memicu job dan history mencatat tiga halaman. Parser menemukan `1 / 3`, `2 / 3`, `3 / 3` dan memeriksa koordinat bawah tengah. Uji manual independen belum dilakukan. Watermark diuji dengan teks bawaan ditambah `F6 WATERMARK`, pada tiga halaman dengan opacity 20% dan sudut 45°. Crop mengubah CropBox namun mempertahankan MediaBox.
- Tampilan tanda tangan memakai gambar uji di kanan bawah halaman tiga. Bandingkan memakai dua PDF dan menghasilkan TXT dengan baris tambahan dan hilang yang benar. Redaksi menghasilkan tiga halaman raster, tanpa teks yang dapat diekstrak, dengan sampel piksel hitam pada area target halaman satu.
- Proteksi diuji dengan kredensial fixture; parser menolak kredensial salah dan dapat membuka semua teks dengan kredensial benar. Buka Proteksi menerima keluaran tersebut lewat picker, menghasilkan PDF tanpa password dan menolak password salah tanpa publikasi. Fixture PyMuPDF yang berbeda dilaporkan tidak terenkripsi oleh aplikasi walaupun PyMuPDF meminta password; [history awal](design_reference/acceptance/f6-batch/unlock_pdf.json) dipertahankan sebagai perbedaan interoperabilitas yang belum dijelaskan.
- Buat Formulir semula menghasilkan footer `Halaman 1 dari 38` pada satu halaman karena argumen koordinat dan nomor halaman tertukar. Perbaikan lokal di `src/create.rs`, dengan asersi regresi di `src/tools.rs`. [PDF sebelum perbaikan](design_reference/acceptance/f6-batch/create-forms-before-fix.pdf) · [history sesudah perbaikan](design_reference/acceptance/f6-batch/create_forms-fixed.json). Hasil terbaru memiliki dua kotak statis, label yang benar, tanpa widget interaktif, dan footer `Halaman 1 dari 1`.

### Dependensi batch

Argos menerjemahkan `Hello world.` menjadi `Halo dunia.`. Profil deteksi terisolasi memberi kegagalan [CLI hilang](design_reference/acceptance/f6-batch/translate_pdf-missing.json); CLI nyata dengan lokasi paket kosong memberi [model hilang](design_reference/acceptance/f6-batch/translate_pdf-missing-model.json); override ke fixture file yang bukan executable memberi [gagal memulai](design_reference/acceptance/f6-batch/translate_pdf-broken.json). Instalasi tidak diubah. LibreOffice tersedia dan berhasil pada tiga form Office; uji executable hilang belum tersedia untuk LibreOffice maupun Tesseract karena pencarian lokasi instalasi tetap.

### Skenario negatif dan lanjutan

- Hapus `1–3` dari tiga halaman ditolak. Indeks `99` ditolak secara terpisah oleh Ekstrak, Organisasi, dan Nomor Halaman. Tidak ada keluaran pada keempat kasus. Bandingkan PDF tanpa jalur laporan menghasilkan diff di history dan `output_path: null`. [Data skenario](design_reference/acceptance/f6-batch/scenario-checks.json).
- Word ke PDF menerbitkan PDF berisi `invalid data` untuk file teks yang hanya dinamai `broken.docx`, dengan status `success`. Ini gagal memenuhi validasi jenis dokumen, walaupun alur untuk DOCX asli berhasil. Belum ada bukti kegagalan executable LibreOffice.
- Putar halaman `2` mengubah orientasi menjadi `[0°, 90°, 0°]` dengan teks yang sama; halaman `99` gagal tanpa publikasi. PDF ke JPG menerbitkan tiga file dan pemeriksaan visual menunjukkan label `FIRST SOURCE`, `SECOND SOURCE`, `THIRD SOURCE` berurutan tanpa terpotong. [Gambar](design_reference/acceptance/f6-batch/pdf-to-jpg-three-pages.png) · [data pemeriksaan](design_reference/acceptance/f6-batch/followup-checks.json).
- Perbaiki PDF tidak memulihkan [fixture `startxref` rusak](design_reference/acceptance/f6-batch/repair-broken-startxref.pdf) yang bisa dipulihkan oleh PyMuPDF; file tanpa header juga ditolak. Keduanya tidak memublikasikan output. Perbaikan untuk kerusakan xref ini masih berstatus FAIL.

Regresi perbaikan footer: format, locked check, build debug/release dan suite **158 lulus, 0 gagal**. Smoke Windows shell dan launcher legacy lulus pada debug dan release. Hasil F6 secara keseluruhan masih terbuka.

## Remediasi F6

- **Perbaiki PDF:** lopdf hanya mencoba membaca ulang sampai EOF pada versi lama; pointer `startxref` yang salah tetap salah. Fallback memakai save-copy PDFium ke memori, memuat ulang hasil lewat lopdf dan memeriksa jumlah halaman sebelum ekspor. Native release Dark 900×600: melalui picker dan `Jalankan`, PDF valid dan fixture `startxref=0` menghasilkan masing-masing tiga halaman dengan teks asli; file tanpa header gagal dan tidak diterbitkan. PyMuPDF membaca hasil pemulihan tanpa melakukan perbaikan sendiri. [History, hash sumber dan artefak](design_reference/acceptance/f6-batch/repair-remediation-checks.json). Regresi operasi inti juga memeriksa byte sumber tidak berubah.
- **PDF/A, evaluasi konverter:** LibreOffice Draw dengan `SelectPdfVersion=1` lolos veraPDF [satu halaman](design_reference/acceptance/f6-batch/pdfa-libreoffice-evaluation.xml) dan [tiga halaman](design_reference/acceptance/f6-batch/pdfa-libreoffice-multipage-evaluation.xml), tetapi menyeragamkan ukuran tiga halaman berbeda. Ghostscript 10.08.1 dengan ICC sRGB dan kebijakan abort lolos [veraPDF PDF/A-1b](design_reference/acceptance/f6-batch/pdfa-ghostscript-evaluation.xml) pada fixture tiga halaman sambil mempertahankan ukuran dan teks. Evaluasi konverter ini bukan bukti submit UI.
- **Word ke PDF:** sebelumnya LibreOffice mendeteksi isi teks secara otomatis. Validasi kini memeriksa signature ZIP, relasi dokumen utama, tipe konten dan struktur XML (`document` dan `body`) sebelum LibreOffice maupun fallback. Native release: satu DOCX valid mempertahankan `NATIVE ACCEPTANCE`, sementara TXT berkedok DOCX, ZIP rusak, dokumen utama hilang atau invalid, dan `[Content_Types].xml` invalid tercatat `failed` tanpa output. [History dan verifikasi](design_reference/acceptance/f6-batch/word-remediation-checks.json). Parser `xml-rs` 0.8.29 sudah ada di lockfile; dengan persetujuan pengguna kini dipakai langsung. Uji akses ditolak oleh OS dan fallback tanpa instalasi masih terbuka.
- **PDF/A, build remediasi:** native release melalui picker Windows dan `Jalankan`, Ghostscript 10.08.1 memakai PDF/A-1b, output intent dengan ICC sRGB, font tertanam dan metadata yang diselaraskan oleh konverter. Hasil diterbitkan melalui staging yang sama; **veraPDF 129 aturan dan 582 pemeriksaan lulus, 0 gagal**. PyMuPDF membuka ulang tiga halaman, memeriksa teks, ukuran 595/615/635 × 842 pt dan warna merah pada area fixture. Tanpa konfigurasi Ghostscript, job `failed` tanpa keluaran. [Verifikasi, XML dan artefak](design_reference/acceptance/f6-batch/pdfa-remediation-checks.json). Aplikasi tidak menyatakan bahwa hasil arbitrer sudah divalidasi ISO.

### Pengujian tambahan via shell Windows

Dengan picker dan submit release seperti [batch awal](#batch-native-19-workflow): Scan grayscale terukur dari piksel kedua halaman; Scan dan JPG menolak JPEG palsu. Ekspor PDF→Office menolak PDF tanpa header. Fixture tiga halaman menghasilkan PPT tiga slide terurut dan Excel sembilan sel di kolom A; struktur ZIP/XML dan keterbacaan teks dari semua halaman dikonfirmasi lewat LibreOffice. Pemenggalan baris mengikuti hasil ekstraksi teks backend. Pada Terjemahkan, tombol `Tukar` menetapkan arah id→en: `Halo dunia.` menghasilkan `Hello world.`. PDF kosong memunculkan petunjuk OCR tanpa file. [History dan pemeriksaan](design_reference/acceptance/f6-batch/closure-artifact-checks.json).

Pisah `Setiap N halaman` dengan N=2 menghasilkan dua berkas berisi halaman `[1,2]` dan `[3]`, tanpa menyentuh sentinel di `Pisah PDF 1`; hasil masuk ke `Pisah PDF 2`. Urutan `3,1,3` mempertahankan pengulangan halaman yang diminta. Putar 180° dan 270° hanya mengubah halaman 2. Formulir 15 field menghasilkan 12+3 kotak, footer benar, dan tidak ada widget; form tanpa field gagal tanpa file. [History dan pemeriksaan](design_reference/acceptance/f6-batch/closure-page-checks.json).

**Validasi ulang dalam satu instance:** picker menerima `valid.pdf` lalu `broken.pdf`. Setelah job pertama panel Proses mengurangi tinggi viewport; scroll sampai tombol sepenuhnya terlihat membuat klik kedua masuk. Kedua job tercatat dengan ID berbeda dan tanpa output. Ringkasan selesai sebelumnya mengambil dua baris identitas file, sehingga verdict tidak muncul. Perbaikan toast menampilkan baris `Status`; UI Automation membaca `VALID` dan `TIDAK VALID – … invalid file header` langsung dari UI. [Rekaman history dan UI](design_reference/acceptance/f6-batch/validate-same-instance.json).

**Konflik dan penolakan:** pilih Batal pada dialog konflik untuk Hapus/Ekstrak: sentinel lama tetap utuh tanpa history baru. PDF→JPG menolak PDF tanpa header di preflight; Bandingkan menolak satu input sebelum antrean. Tanda tangani dengan halaman `2` menempatkan satu gambar tepat pada halaman itu; JPEG palsu gagal. Redaksi halaman `99` ditolak. Temuan baru: area di X=5000 sepenuhnya di luar halaman, tetapi backend lama merasterisasi tanpa kotak dan melaporkan sukses. [Bukti awal](design_reference/acceptance/f6-batch/closure-scenario-checks.json).

**Uji ulang Redaksi:** backend sekarang menolak area tanpa irisan dengan halaman sebelum publikasi. Rilis mencatat `failed` untuk X=5000 dan tidak menerbitkan PDF; pada kontrol positif, ketiga halaman dirasterisasi, piksel target `(120,100)` hitam dan teks tidak bisa diekstrak. [Bukti](design_reference/acceptance/f6-batch/closure-scenario-checks.json).

**Uji negatif dependensi dan parser:** salinan release di folder tanpa DLL mencatat `pdfium.dll tidak ditemukan` untuk PDF yang memerlukan pemulihan; tidak ada output. PDF/A dengan Ghostscript dikonfigurasi menolak sumber tanpa header sebelum memanggil konverter. [Repair](design_reference/acceptance/f6-batch/repair-remediation-checks.json) · [PDF/A](design_reference/acceptance/f6-batch/pdfa-remediation-checks.json).

Regresi setelah perbaikan Redaksi: `cargo fmt --check`, `cargo check --locked`, build debug/release terkunci, dan `cargo test --locked` dengan Ghostscript aktif (**160 lulus, 0 gagal**). Smoke launcher shell dan legacy lulus pada debug dan release, dengan APPDATA sementara.

**PDF/A saat proses konverter gagal:** salinan asli `gswin64c.exe` dengan ICC sRGB tetapi tanpa DLL pendamping keluar dengan kode 1 dan pesan `LoadLibrary error code 126`. Job tercatat gagal tanpa penerbitan. [Bukti](design_reference/acceptance/f6-batch/pdfa-remediation-checks.json).

**Opsi halaman dan impor:** nomor `Halaman 7` terukur di kanan atas halaman 2 saja. Watermark subset hanya terlihat di halaman 2; teks kosong ditolak. Crop dengan MediaBox nonaktif mempertahankan MediaBox sambil mengubah CropBox; margin berlebih ditolak. Impor PPT tiga slide dan Excel dua sheet dengan LibreOffice mempertahankan semua marker; kedua paket ZIP rusak ditolak. Percobaan isolasi HTML tetap memakai Chrome, sehingga tidak membuktikan fallback; input encoding rusak diterima Chrome. [History dan verifikasi](design_reference/acceptance/f6-batch/closure-options-checks.json).

**Bandingkan tiga input:** native membuktikan bahwa form lama diam-diam membandingkan dua dari tiga file. Form sekarang mempertahankan seluruh pilihan dan memerlukan tepat dua file. Uji ulang tiga file menampilkan penolakan tanpa history; dengan dua file, UI dan history mencatat tiga halaman berbeda. Dua salinan identik memberi nol perbedaan tanpa output. [Bukti awal](design_reference/acceptance/f6-batch/compare_pdf-closure-three-input.json) · [penolakan](design_reference/acceptance/f6-batch/compare_pdf-remediation-three-input.json) · [berbeda](design_reference/acceptance/f6-batch/compare_pdf-fixed-different.json) · [identik](design_reference/acceptance/f6-batch/compare_pdf-closure-identical.json).

**File terkunci, konflik Kompres dan history Editor:** Windows menolak pembacaan DOCX yang dikunci eksklusif setelah pemilihan (`os error 32`), tanpa output. Kompres menolak target yang sudah ada, dan sentinel tidak berubah. Editor menyimpan salinan melalui F4/F5; PyMuPDF menemukan teks tambahan di halaman 2 saja dan ukuran history cocok. [Bukti](design_reference/acceptance/f6-batch/closure-scenario-checks.json).

Regresi build akhir setelah perbaikan Bandingkan: format, locked check, build debug/release terkunci, **161 tes lulus, 0 gagal** dengan Ghostscript dikonfigurasi, dan smoke shell/legacy pada kedua profil lulus.

**Proteksi PDF:** input password pengguna kosong menghasilkan `failed` tanpa output. Opsi owner terpisah menghasilkan dokumen tiga halaman; PyMuPDF mengonfirmasi password pengguna dan owner benar dapat membuka PDF, password salah ditolak, dan seluruh teks bertahan. [Bukti](design_reference/acceptance/f6-batch/closure-scenario-checks.json).

**Interoperabilitas Buka Proteksi:** kontrol PDF biasa ditolak dengan benar. Uji ulang pada PDF dari PyMuPDF kembali melaporkan `PDF ini tidak terenkripsi/terkunci`, meskipun pembaca independen meminta password dan menerima password fixture yang benar. Kedua penolakan tanpa output. [Bukti](design_reference/acceptance/f6-batch/unlock-interop-checks.json). Round-trip internal yang sebelumnya terbukti tetap dicatat.

**Remediasi Buka Proteksi:** lopdf 0.36 mengharapkan referensi ke kamus `Encrypt`, sedangkan fixture PyMuPDF menyimpan kamus langsung. Form kini meneruskan fixture ke autentikasi lopdf yang sama setelah normalisasi representasi di memori. Uji Windows: password benar menghasilkan tiga halaman dengan teks utuh dan tanpa password; password salah gagal tanpa output. [Verifikasi](design_reference/acceptance/f6-batch/unlock-interop-checks.json).

**Penggantian Editor dan fallback HTML:** UI masih menampilkan `Memuat pratinjau` untuk PDF berat saat picker pengganti dibuka; hasil dan history kemudian mengacu ke PDF kedua, dengan edit hanya di halaman 2. Untuk HTML, profil Edge diarahkan ke bawah file biasa. Proses Edge terisolasi tetap aktif lebih dari 20 detik dan dihentikan; job lalu menerbitkan PDF fallback. PyMuPDF menemukan judul dan paragraf. [Editor](design_reference/acceptance/f6-batch/closure-scenario-checks.json) · [HTML](design_reference/acceptance/f6-batch/html_to_pdf-closure-profile-failure.json).

**HTML dengan sumber tak terbaca:** sebelumnya fallback mengubah kegagalan baca menjadi PDF kosong dengan status sukses. Sekarang kesalahan baca diteruskan sebagai kegagalan job; decoding toleran tetap dipakai untuk file yang dapat dibaca. Uji ulang native dengan sumber dikunci mencatat `os error 32` tanpa keluaran. Kontrol positif Edge dan fallback pada build yang sama tetap mempertahankan judul dan paragraf. [Bukti sebelum dan sesudah](design_reference/acceptance/f6-batch/closure-options-checks.json).

**Fallback Office dengan LibreOffice terpasang:** Windows mengarahkan folder kerja LibreOffice ke bawah file biasa, sehingga profil baru tidak dapat dibuat. Ketiga submit akhirnya menghasilkan PDF lewat ekstraksi teks; PyMuPDF mengonfirmasi `NATIVE ACCEPTANCE`. Ini membuktikan perilaku saat backend tidak menghasilkan file, dengan LibreOffice tetap terpasang. [History dan verifikasi](design_reference/acceptance/f6-batch/closure-options-checks.json).

**Gate F6 terkini:** 31 PASS evidence, 1 PARTIAL, 0 FAIL. LibreOffice dan Tesseract absence sudah diverifikasi pada guest Windows terisolasi; Add Page Numbers custom native UI masih PARTIAL. Lihat matrix terkini dan bukti guest.

**Regresi setelah perbaikan HTML dan interoperabilitas:** `cargo fmt --check`, `cargo check --locked`, build debug/release terkunci, smoke Windows shell dan legacy pada kedua profil, dan `cargo test --locked` dengan Ghostscript aktif (**162 lulus, 0 gagal**). APPDATA pengujian terisolasi.

## Penutupan F6 — bukti yang masih dibutuhkan

- **Nomor Halaman:** PDF Studio 0.1.0 Release disiapkan dengan APPDATA baru, shell 1280×800, dan dua fixture sintetis berisi tiga halaman A4 (`default.pdf`, `custom.pdf`). Operator memilih masing-masing PDF lewat picker Windows. `default.pdf`: setelan bawaan, hasil yang diharapkan `1 / 3` hingga `3 / 3` di bawah tengah. `custom.pdf`: hanya halaman `2`, posisi `Atas kanan`, format `Halaman 1`, mulai dari `7`; hasil yang diharapkan `Halaman 7` hanya di halaman 2. Rekam form, buka ulang kedua PDF, lalu cocokkan lokasi dan ukuran keluaran dengan history. Bukti manual belum diterima; [bukti otomasi sebelumnya](design_reference/acceptance/f6-batch/closure-options-checks.json) tetap berlaku.
- **LibreOffice dan Tesseract:** Windows host masih memiliki kedua executable pada lokasi standar. VirtualBox 7.2.22 tersedia; VM baru dengan 4 vCPU, RAM 4 GiB, disk virtual, dan NIC nonaktif disiapkan di direktori temporer. Verifikasi perlu dilakukan di guest dari desktop Windows: periksa kedua lokasi standar dan `where` untuk setiap executable, serta `TESSERACT_PATH`. Uji DOCX/PPTX/XLSX valid dan paket rusak, lalu OCR dari PDF scan valid. Cocokkan hasil dengan history dan buka PDF fallback di pembaca independen. Fallback hanya menjamin ekstraksi teks; format, gambar, dan tata letak Office tidak dipertahankan. Penyiapan VM belum merupakan bukti bahwa skenario lulus.

### Audit lanjutan — batch F6

Build yang disiapkan untuk host dan guest adalah PDF Studio 0.1.0 Release, SHA-256 `a4fc4fa04cc79430af7df42bb9d74f446b0322251ff10901f13d9615a00d1554`. Audit kode mengonfirmasi LibreOffice menggunakan kedua lokasi standar Windows dan `where soffice`; Tesseract memeriksa `TESSERACT_PATH`, kedua lokasi standar, lalu `where tesseract`.

Kasus model `eng` hilang tetap terpisah: executable berhasil ditemukan, tetapi model tidak tersedia. Kasus profil LibreOffice tidak bisa dibuat membuktikan fallback saat backend tidak menerbitkan hasil; pesan fallback `LibreOffice tidak terdeteksi` pada run itu tidak membuktikan executable absen atau gagal diluncurkan. Tidak ada status dependensi yang dinaikkan berdasarkan kedua kasus tersebut.

Pengunduhan ISO evaluasi Windows pertama berhenti pada 3.589.102.249 dari 5.112.850.432 byte karena batas waktu. Pengunduhan dilanjutkan sampai ukuran lengkap; instalasi guest dimulai di proses PowerShell terpisah tanpa mengubah kebijakan host. Belum ada hasil acceptance dari guest pada saat audit. Bukti manual independen Nomor Halaman juga belum diterima.

Audit kode fallback Excel menunjukkan bahwa parser memilih satu worksheet, sedangkan LibreOffice sebelumnya menghasilkan dua halaman dari fixture dua sheet. Run guest disiapkan dengan marker berbeda pada tiap worksheet untuk mencatat cakupan teks aktual. Tidak ada klaim bahwa fallback mempertahankan seluruh isi atau format workbook.

Regresi ulang dengan APPDATA terisolasi: `cargo fmt --check`, `cargo check --locked`, build Debug dan Release terkunci, `cargo test --locked` dengan Ghostscript (**162 lulus, 0 gagal**), serta smoke launcher shell dan legacy pada kedua profil lulus. Tidak ada perubahan kode aplikasi pada batch audit ini.

### Final acceptance — status terbuka

- **Status sejarah—guest awal:** VirtualBox menjalankan installer dari ISO Windows 11 Enterprise LTSC Evaluation build 26100.1742 dan pada saat itu guest desktop/Guest Additions belum siap. Pernyataan NOT TESTED pada bagian ini adalah status historis, bukan status saat ini. Guest final kini memiliki Guest Additions 7.2.22 dan evidence genuine absence/t fallback tersimpan di `design_reference/acceptance/f6-office-absence-final/`; LibreOffice/Tesseract absence kini PASS.
- **BLOCKER bukti manual:** kit PDF Studio 0.1.0 Release belum menghasilkan output manual, screenshot, atau history. Hasil otomatis sebelumnya untuk `1 / 3`–`3 / 3` dan `Halaman 7` tetap valid; Nomor Halaman tetap **PARTIAL** sampai kedua run manual tersedia.
- **ACCEPTED LIMITATION:** fallback Office hanya mengekstrak teks; hasil tidak menjamin tata letak, gambar, atau format. Parser Excel membaca satu worksheet. Ini batas cakupan fallback, bukan bukti bahwa pengujian guest lulus.

Rekap terkini: **31 PASS evidence, 1 PARTIAL**; custom native Add Page Numbers terbuka. Bukti LibreOffice/Tesseract absence supersedes status historical NOT TESTED.

### Lanjutan pemulihan guest

Build Release untuk kit guest diverifikasi ulang: SHA-256 `A4FC4FA04CC79430AF7DF42BB9D74F446B0322251FF10901F13D9615A00D1554`. Semua NIC guest masih `none`. Input keyboard tidak memulihkan layar awal. Reset guest memunculkan [layar boot](design_reference/acceptance/f6-guest-recovery/after-reset.png), kemudian [Windows Installing 0%](design_reference/acceptance/f6-guest-recovery/guest-post-reset-status.png). [Cuplikan log VirtualBox](design_reference/acceptance/f6-guest-recovery/virtualbox-log-excerpt.txt) menunjukkan keterlambatan timer; penyebab layar hitam belum terkonfirmasi. Belum ada hasil harness yang membuktikan kedua dependency absen. Bukti manual independen Nomor Halaman tetap menunggu dua run oleh operator manusia.

Penungguan desktop pasca-reset berakhir tanpa Guest Additions; [layar kembali hitam](design_reference/acceptance/f6-guest-recovery/guest-latest.png). Boot dingin dengan dua vCPU dan paravirtualisasi guest `none` mencapai [layar finalisasi Windows](design_reference/acceptance/f6-guest-recovery/guest-two-vcpu-current.png); semua NIC tetap `none`. Perubahan hanya pada VM. Layar finalisasi belum membuktikan desktop berfungsi atau harness lulus.
