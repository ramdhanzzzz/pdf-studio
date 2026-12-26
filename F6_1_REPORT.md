# F6.1 — Gabung PDF melalui shell

Jalankan `pdf-studio --shell --page=merge`, atau buka Gabung PDF dari Semua Alat. Form menerima drop dan native picker multi-file, menampilkan ukuran, menyediakan Naik/Turun/Hapus, dan menolak duplikat berdasarkan path kanonik. Ekstensi nama keluaran `.pdf` ditambahkan bila belum ada. Tombol Gabungkan PDF nonaktif saat jumlah input kurang dari dua, nama tidak valid, atau operasi sedang menunggu konfirmasi/antrean.

## Perubahan

- `src/ui/shell/workflow.rs` (baru): draft Gabung, input dan hasil, validasi header PDF, pemeriksaan target dan publikasi aman dari staging, serta tes fixture.
- `src/ui/shell/mod.rs`: native picker, snapshot `JobSpec::Merge` melalui `ExportSelection`/`ExportPlan`, pemeriksaan F5 dan dialog konfirmasi, submit F4, hasil berdasarkan `JobId`, serta tes integrasi.
- `src/ui/shell/content.rs`: render form Gabung sebagai pengganti placeholder dan gunakan kembali kontrol lokasi ekspor.
- `design_reference/f6_1_merge/`: bukti visual dari build aktual.

Merge diproses oleh worker F4 melalui backend yang ada. Override lebih tinggi dari default Settings, dengan folder file pertama sebagai fallback; override tidak menulis ulang Settings. Setelah preflight, worker memeriksa target sebelum dan sesudah backend membuat PDF staging. Publikasi menggunakan hard link tanpa mengganti path yang sudah ada. Target yang dikonfirmasi diperiksa ulang dan dipindahkan ke backup terlebih dahulu; konflik terdeteksi memicu preflight lagi. Hasil memuat nama, lokasi, ukuran aktual, dan aksi tampilkan di Explorer. File yang tidak tersedia tidak dicatat sebagai sukses oleh integrasi Gabung.

## Bukti pengujian

| Skenario | Hasil |
|---|---|
| Native picker, pembatalan picker, multi-select dua PDF, tambah file ketiga, urutkan dan hapus | Dijalankan di shell Windows. Setelah reorder dan hapus, daftar berisi `b.pdf`, `a.pdf`. |
| Dua PDF dari form shell | Berhasil; PDF dibuka dengan PyMuPDF, 2 halaman dengan teks `BRAVO`, `ALPHA` secara berurutan. |
| Tiga PDF, pindah halaman dan cegah submit ganda | Tes integrasi shell + worker nyata: 3 halaman, teks `CHARLIE`, `ALPHA`, `BRAVO`; hasil terikat ID yang benar setelah pindah ke Pengaturan. |
| Override, default, fallback sumber, target sama dengan input | Tes integrasi memeriksa file di ketiga lokasi, default tidak berubah, serta blokir input=output. |
| Target sudah ada; Batal dan Timpa | GUI: Esc membatalkan tanpa mengubah file asli; Timpa menghasilkan PDF 965 B dengan urutan yang diverifikasi. Tes worker juga mencakup target muncul tanpa persetujuan dan target berubah setelah snapshot; keduanya tidak tertimpa. |
| Folder invalid/tidak dapat ditulis | Jalur F5 `validate_output_dir` dipakai dan tes regresi F5 lulus. ACL folder tidak diulang lewat form Gabung. |
| Restart dan riwayat | GUI dimulai ulang dengan APPDATA uji yang sama; File Terbaru menunjukkan Gabung PDF. JSON mencatat `merge_pdf`, `success`, path, daftar hasil dan ukuran 965 B. Tes juga memuat ulang `StoreManager` dari fixture terisolasi. |
| Format dan daftar | Tes memeriksa duplikat, file hilang, dan nama yang mengandung traversal; empty state memperlihatkan submit nonaktif. |

`cargo fmt --check`, `cargo check --locked`, build debug dan release berhasil. Suite `cargo test --locked` melaporkan **153 lulus, 0 gagal**. Smoke legacy tanpa flag keluar dengan kode 0. Shell membuka Gabung dan menghasilkan capture pada dua tema dan dua ukuran; pengujian persistence memakai APPDATA terisolasi.

## Screenshot dan batas verifikasi

- Empty: [Light 1280×800](design_reference/f6_1_merge/empty-light-1280x800.png), [Dark 1280×800](design_reference/f6_1_merge/empty-dark-1280x800.png), [Light 900×600](design_reference/f6_1_merge/empty-light-900x600.png), [Dark 900×600](design_reference/f6_1_merge/empty-dark-900x600.png).
- Interaksi Light: [Tiga file](design_reference/f6_1_merge/three-inputs-light-1280x800.png), [Reorder dan hapus](design_reference/f6_1_merge/reordered-light-1280x800.png), [Overwrite](design_reference/f6_1_merge/overwrite-light-1280x800.png), [Hasil](design_reference/f6_1_merge/success-light-1280x800.png), [Riwayat setelah restart](design_reference/f6_1_merge/history-restart-light-1280x800.png).
- Pada 900×600, kontrol ekspor ada lebih bawah dan membutuhkan scroll. Bukti GUI belum mencakup setiap kombinasi state/tema/ukuran; capture khusus running, validasi error, dan hasil gagal belum tersedia. Drag-and-drop OS dan peluncuran Explorer belum diuji manual.
- Publikasi membutuhkan filesystem yang mendukung hard link. Jika Windows menolak hard link, operasi gagal dengan pesan; bila rollback juga ditolak, path backup dipertahankan dan dilaporkan. Pemeriksaan versi target memakai metadata waktu dan ukuran, sehingga perubahan in-place yang mempertahankan metadata tersebut tidak dapat dibedakan. Validasi awal memeriksa akses dan header; struktur PDF diperiksa di worker.

Scope hanya F6.1. Backend, manifest, lockfile, launcher default, dan data F5 asli dipertahankan.

## F6.1.1 — Hardening dan verifikasi Windows

- **Overwrite:** tes membuktikan isi dapat berubah dengan ukuran, waktu pembuatan, dan waktu modifikasi yang sama. Identitas file saja tidak mendeteksi edit in-place. Hash akan mengurangi memori dibanding snapshot penuh; implementasi ini memilih perbandingan byte persis agar tidak bergantung pada collision atau dependensi baru. Target diperiksa lagi di worker sebelum dan sesudah merge, serta setelah dipindahkan ke backup. Konflik konten membatalkan publikasi dan memicu pemeriksaan ulang sebelum overwrite. Hard link tetap mencegah publikasi menimpa path yang muncul selama operasi.
- **Rollback:** tes injeksi kegagalan pada jalur publikasi membuktikan file lama kembali jika nama target kosong. Jika path sudah ditempati, file baru tidak disentuh; backup dipertahankan dan pesan menyebut lokasi pemulihan.
- **Drag-and-drop:** diuji di Windows Explorer asli dengan automasi mouse/keyboard, Dark 900×600. [Batal dengan Esc](design_reference/f6_1_merge/hardening-drop-cancel.png), [satu PDF](design_reference/f6_1_merge/hardening-drop-single.png), [multi-select](design_reference/f6_1_merge/hardening-drop-multiple.png), [duplikat](design_reference/f6_1_merge/hardening-drop-duplicate.png), dan [file palsu berekstensi PDF](design_reference/f6_1_merge/hardening-drop-invalid.png). Setelah multi-drop, tiga PDF valid menghasilkan satu PDF di folder tujuan.
- **Explorer:** [Buka folder hasil](design_reference/f6_1_merge/hardening-explorer-open.png) membuka folder ekspor; path Explorer diverifikasi terhadap folder tujuan. Setelah PDF uji dihapus, form [menampilkan file hilang](design_reference/f6_1_merge/hardening-explorer-missing.png), dan klik **Tampilkan lokasi** pada panel Proses [menampilkan toast error dengan path](design_reference/f6_1_merge/hardening-explorer-missing-action.png).
- **Regresi final:** `cargo fmt --check`, build debug/release `--locked`, smoke legacy tanpa flag (exit 0), dan `cargo test --locked` (**155 lulus, 0 gagal**). Perubahan source terbatas pada `src/ui/shell/{workflow,mod}.rs`.
- **Batas:** snapshot isi masih membaca target secara sinkron pada preflight dan memakai memori sebanding ukuran file; target besar atau lokasi lambat dapat menunda dialog. Publikasi tetap membutuhkan filesystem yang mendukung hard link. Pemeriksaan berkala bukan penguncian penulis eksternal sepanjang operasi.
