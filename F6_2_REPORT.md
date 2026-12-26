# F6.2 — Pisah dan Kompres PDF

**Status:** Form dan dispatch backend tersedia di shell. Verifikasi interaktif Windows belum lengkap.

## Implementasi

- `src/ui/shell/content.rs`: rute Pisah dan Kompres menggantikan placeholder dan panel demo.
- `src/ui/shell/workflow.rs`: native picker, opsi rentang/per halaman/per N halaman, staging multi-output, dan laporan byte sebelum/sesudah untuk kompresi lossless.
- `src/ui/shell/mod.rs`: penggunaan tujuan ekspor F5, antrean F4, pencatatan hasil, serta tes integrasi.

Pisah memakai subfolder bernomor baru di lokasi ekspor. Worker menjalankan backend di staging, membuka kembali setiap PDF, lalu menerbitkan hasil dengan hard link yang tidak menimpa nama yang sudah ada. Rentang diperiksa backend terhadap jumlah halaman. Kompres menggunakan backend lossless dan menolak target yang sudah ada; pilih folder ekspor lain jika nama keluaran bentrok.

## Bukti

- Tes integrasi membuka ulang PDF dari tiga mode Pisah dan memverifikasi jumlah halaman `2`, `1/1/1`, dan `2/1`. PDF kompresi tetap memiliki tiga halaman; ukuran hasil cocok dengan riwayat yang dimuat ulang dari disk.
- `cargo fmt --check`, `cargo check --locked`, debug/release build dan smoke legacy tanpa flag (exit 0) berhasil. `cargo test --locked`: **156 lulus, 0 gagal**. Pengujian memakai APPDATA terisolasi.
- Form shell 1280×800: [Pisah Light](design_reference/f6_2/pisah-light.png), [Pisah Dark](design_reference/f6_2/pisah-dark.png), [Kompres Light](design_reference/f6_2/kompres-light.png), [Kompres Dark](design_reference/f6_2/kompres-dark.png).

## Kriteria terbuka dan langkah berikutnya

Tes integrasi tambahan memverifikasi isi dan urutan halaman untuk ketiga mode. Uji Windows melalui picker dan form Pisah juga menunjukkan rentang 4–5 pada fixture tiga halaman gagal tanpa file keluaran tercatat. [Screenshot error Dark 900×600](design_reference/f6_2/pisah-invalid-dark-900x600.png). Konflik nama melalui form native masih belum diuji. Publikasi memerlukan filesystem dengan dukungan hard link.
