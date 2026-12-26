# F7 — Refinement (parsial)

`src/ui/shell/{mod,content,editor}.rs` memperbarui penemuan alat, pesan riwayat, halaman Tentang, serta kontrol editor dengan layout yang bisa digulir. Shell memakai komponen tema yang ada. [Bukti 900×600 Light/Dark](design_reference/f6_f8/); [contoh 1280×800](design_reference/f6_2/).

Build debug/release dan suite 156/156 lulus. Tes layout yang diperluas ke 32 rute alat, enam ukuran, dan dua tema lulus saat dijalankan terpisah. Tes ini hanya memeriksa batas layout yang dicatat oleh shell, bukan akses setiap kontrol. Audit visual semua halaman terhadap Figma, audit fokus/kontras, dan verifikasi semua state interaktif belum selesai. F7 belum memenuhi acceptance.

### Audit lanjutan: Pisah PDF

- [Figma Dark, node 9:479](design_reference/acceptance/figma-split-dark.png) vs [shell Dark](design_reference/f6_2/pisah-dark.png): struktur navigasi dan hierarki judul sejalan. Area unggah berupa kartu dan tombol utama merah pada referensi, sedangkan shell memakai tombol kecil tanpa area drop untuk Pisah. Metode pada referensi memakai kartu; shell memakai radio (dengan opsi tambahan setiap N halaman). Letak tombol submit dan perlakuan visual folder ekspor juga berbeda.
- Windows UI Automation, Dark 900×600, form kosong: 26 node. `Pilih PDF`, tiga radio, dan `Pisah PDF` memiliki nama. Dua node `Edit` tidak memiliki nama; sejumlah elemen kustom juga muncul tanpa nama atau peran yang bermakna. Ini temuan dari pohon UIA, bukan verifikasi Narrator atau urutan fokus lengkap.
- Setelah label rentang ditautkan, inspeksi ulang Windows UIA menampilkan nama `Rentang halaman`. Kolom pencarian dan tombol hapus pencarian juga diberi metadata aksesibilitas; empat tes pencarian lulus, tetapi perubahan pencarian belum diperiksa ulang melalui UIA.
