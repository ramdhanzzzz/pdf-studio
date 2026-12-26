# F6.4 — Editor PDF

`src/ui/shell/editor.rs` menambahkan editor PDFium dengan picker, pratinjau satu halaman, navigasi, zoom, pesan loading/error, dan penyimpanan teks ke salinan. `src/ui/shell/{mod,content}.rs` menyambungkan ekspor dan dispatch F4. Posisi dan ukuran teks saat ini tetap (72, 72 pt; 14 pt).

Uji Windows native pada Dark 900×600 membuka fixture 1.046 byte, berpindah ke halaman 2, dan menyimpan salinan 1.326 byte. PyMuPDF mengonfirmasi tiga halaman serta teks `EDITOR CHECK` pada halaman 2 dan tidak pada halaman 1. [Bukti pratinjau](design_reference/f6_f8/editor-preview-dark.png). Build debug/release dan suite 156/156 lulus. Skenario pergantian dokumen saat render dan PDFium hilang belum diuji native.
