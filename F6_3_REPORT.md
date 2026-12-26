# F6.3 — ToolPage dan konversi

Shell memakai kembali form dan pembentukan `JobSpec` dari `src/app.rs`, dengan dispatch, ekspor, dan riwayat melalui `src/ui/shell/{mod,content}.rs`. Halaman Konversi membuka form tiap alat. Compare dapat berjalan tanpa laporan; Validate tidak memerlukan output. Batas masing-masing backend dan dependensi tetap berlaku.

[Screenshot Konversi Light/Dark](design_reference/f6_f8/). `fmt`, `check --locked`, build debug/release, dan suite 156/156 lulus sebelum perluasan matriks layout. Belum ada verifikasi native per alat maupun matriks ketersediaan dependensi; keberhasilan konversi individual belum diklaim.
