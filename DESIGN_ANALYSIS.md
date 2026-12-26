# DESIGN_ANALYSIS.md — Analisis Desain Figma PDF Studio

Dokumen ini adalah hasil analisis **read-only** desain Figma PDF Studio sebagai acuan implementasi antarmuka dengan **Rust + egui/eframe 0.31.1 native** (tanpa HTML/CSS/React/WebView). Tidak ada file source Rust, `Cargo.toml`, atau backend yang diubah pada tahap ini.

- **Sumber desain:** Figma file `CFMRGUEZZUoCn55SJjLlWa` — page `0:1` ("Page 1")
- **URL:** https://www.figma.com/design/CFMRGUEZZUoCn55SJjLlWa/
- **Jumlah frame:** 20 frame (10 halaman × 2 tema: Light & Dark), semuanya **1440 × 900 px**
- **Screenshot referensi:** `design_reference/` (20 PNG, 1440×900)
- **Metode:** Figma MCP `get_design_context`, `get_metadata`, `download_assets` (bukan hanya membaca screenshot)
- **Status:** analisis desain selesai; belum ada implementasi kode

> **Catatan keterbacaan:** `get_variable_defs` gagal karena tool meminta layer dipilih terlebih dahulu ("You currently have nothing selected..."). Karena itu token warna/tipografi di bawah **diturunkan dari nilai kelas di `get_design_context`** dan diverifikasi lewat `get_metadata` + sampling piksel PNG. Tidak ada koleksi Figma Variables yang berhasil dibaca.

---

## 1. Ringkasan eksekutif

Desain Figma adalah **design system lengkap untuk aplikasi desktop 1440×900** dengan bahasa visual bersih, datar (flat), dan padat informasi:

- **Shell:** sidebar kiri 232 px, top bar 72 px, area konten dengan margin kiri 38 px dan lebar konten utama 1136 px.
- **Warna:** tema terang berbasis off-white `#f6f6f3` + kartu putih + aksen merah `#d1333d`; tema gelap berbasis `#111317` + permukaan `#1b1d22` + aksen merah lebih terang `#e8454f`.
- **Tipografi:** hanya **Inter** (Regular, Medium, Semi Bold, Bold), skala 9–28 px.
- **Bentuk:** kartu datar dengan border 1 px dan radius 7–12 px; **tanpa shadow**.
- **Halaman:** Dashboard, Semua Alat, Gabung PDF, Pisah PDF, Kompres PDF, PDF Editor, Konversi Dokumen, File Terbaru, Pengaturan, Tentang.
- **State yang digambar:** aktif/nonaktif navigasi sidebar, tema aktif/nonaktif pada theme switch, tab aktif, kartu kompresi terpilih, toggle on/off. **Tidak ada** desain hover, focus, pressed, disabled, dialog/modal, dropdown, tooltip, toast, loading, maupun error.
- **Temuan penting untuk implementasi:**
  1. Desain memakai **20 frame statis** (bukan komponen/variant Figma yang bisa dibaca via MCP); banyak state interaksi harus dirancang sendiri saat implementasi.
  2. Figma menampilkan **12 tool** di "Semua alat" dan **8 tool** di Dashboard, sedangkan backend memiliki **32 tool** dalam 6 grup (lihat `FRONTEND_AUDIT.md`).
  3. Beberapa fitur desain belum punya backend: **PDF Editor visual**, **File terbaru/Favorit**, **Pengaturan persisten**, **tingkat kompresi Ringan/Seimbang/Kuat**, **Storage widget**, dan **pemilihan folder per-ekspor** (folder picker native sudah bisa memakai `rfd`).
  4. Font **Inter tidak ada di repo** (tidak ada file `.ttf/.otf` di `assets/` atau `src/`); perlu dibundel atau memakai fallback font egui.
  5. Jendela aplikasi saat ini **1120×780 (min 900×600)**, bukan 1440×900; layout Figma harus diadaptasi menjadi responsif, bukan absolute positioning.

---

## 2. Metodologi & sumber

| Langkah | Tool | Hasil |
|---|---|---|
| Inisialisasi sesi Figma | `create_session` | session `8f180cc6-8d6a-45b2-9b6c-e7bf5bdd55f0` |
| Membaca struktur file | `get_metadata` | 20 frame top-level 1440×900; Light di y=80 (x=80..13760), Dark di y=1120 |
| Membaca kode/desain tiap frame | `get_design_context` (20 frame) | JSX + Tailwind berisi posisi absolute, `data-node-id`, `data-name`, warna, ukuran font, radius |
| Export screenshot | `download_assets` (PNG scale 1) | 20 PNG 1440×900 di `design_reference/` |
| Verifikasi piksel | sampling PNG (System.Drawing) | Konfirmasi warna dark/light yang ambigu (mis. kanvas editor, export bar) |
| Cek token Figma | `get_variable_defs` | Gagal: "You currently have nothing selected" |
| Cek state/komponen | pencarian kata kunci di seluruh `get_design_context` | `hover`, `focus`, `pressed`, `disabled`, `dialog`, `modal`, `dropdown`, `popover`, `tooltip`, `toast`, `spinner`, `loading`, `error`, `selected`, `state`, `variant` = **0 kemunculan** |

**Batasan pembacaan:**

- `get_design_context` mengembalikan representasi React/Tailwind, bukan file sumber asli; koordinat dan warna akurat, tetapi beberapa koordinat anak elemen bersifat **relatif terhadap parent** (mis. isi export bar, isi settings content). Dokumen ini menandai mana yang absolut dan mana yang relatif bila penting.
- Tidak ada layer `COMPONENT`/`INSTANCE` yang terdeteksi dari `data-name`; desain berupa frame/text/SVG. Jadi "komponen reusable" di dokumen ini adalah **pola visual yang berulang**, bukan komponen Figma yang terverifikasi.
- Beberapa teks/ikon berupa glyph font (mis. `⌕`, `◐`, `▧`, `⌑`, `✎`) sehingga bentuk aslinya bergantung pada font Inter/fallback di Figma; di egui glyph ini belum tentu tersedia dengan bentuk sama.

---

## 3. Daftar seluruh halaman & frame

Semua frame berukuran **1440 × 900**, radius luar 14 px, border 1 px. Light frame berada di baris atas (`y=80`), Dark di baris bawah (`y=1120`).

| No | Halaman | Frame Light | Frame Dark | Screenshot Light | Screenshot Dark |
|---|---|---|---|---|---|
| 01 | Dashboard | `2:2` | `9:17` | `design_reference/01-dashboard-light.png` | `design_reference/01-dashboard-dark.png` |
| 02 | Semua Alat | `5:2` | `9:204` | `design_reference/02-semua-alat-light.png` | `design_reference/02-semua-alat-dark.png` |
| 03 | Gabung PDF | `5:104` | `9:367` | `design_reference/03-gabung-pdf-light.png` | `design_reference/03-gabung-pdf-dark.png` |
| 04 | Pisah PDF | `5:155` | `9:479` | `design_reference/04-pisah-pdf-light.png` | `design_reference/04-pisah-pdf-dark.png` |
| 05 | Kompres PDF | `5:214` | `9:599` | `design_reference/05-kompres-pdf-light.png` | `design_reference/05-kompres-pdf-dark.png` |
| 06 | PDF Editor | `5:274` | `9:720` | `design_reference/06-pdf-editor-light.png` | `design_reference/06-pdf-editor-dark.png` |
| 07 | Konversi PDF / Konversi dokumen | `5:346` | `9:853` | `design_reference/07-konversi-pdf-light.png` | `design_reference/07-konversi-pdf-dark.png` |
| 08 | File Terbaru | `5:421` | `9:989` | `design_reference/08-file-terbaru-light.png` | `design_reference/08-file-terbaru-dark.png` |
| 09 | Pengaturan | `5:490` | `9:1119` | `design_reference/09-pengaturan-light.png` | `design_reference/09-pengaturan-dark.png` |
| 10 | Tentang | `5:558` | `9:1248` | `design_reference/10-tentang-light.png` | `design_reference/10-tentang-dark.png` |

**Peta navigasi yang terlihat di desain:**

| Halaman | Item sidebar aktif | Breadcrumb top bar |
|---|---|---|
| 01 Dashboard | Beranda | `PDF Studio / Beranda` |
| 02 Semua Alat | Semua alat | `PDF Studio / 02 — Semua Alat` |
| 03 Gabung PDF | Semua alat | `PDF Studio / 03 — Gabung PDF` |
| 04 Pisah PDF | Semua alat | `PDF Studio / 04 — Pisah PDF` |
| 05 Kompres PDF | Semua alat | `PDF Studio / 05 — Kompres PDF` |
| 06 PDF Editor | Semua alat | `PDF Studio / 06 — PDF Editor` |
| 07 Konversi dokumen | Semua alat | `PDF Studio / 07 — Konversi PDF` |
| 08 File Terbaru | File terbaru | `PDF Studio / 08 — File Terbaru` |
| 09 Pengaturan | **tidak ada** item aktif | `PDF Studio / 09 — Pengaturan` |
| 10 Tentang | **tidak ada** item aktif | `PDF Studio / 10 — Tentang` |

> Catatan: halaman 09 dan 10 tidak menyorot item sidebar apa pun. Tidak ada frame halaman untuk **Favorit**, hasil **pencarian**, atau sub-tab Pengaturan selain "Umum".

---

## 4. Arsitektur layout global (app shell)

### 4.1 Dimensi kanvas & pembagian area

```text
Frame 1440 × 900 (radius 14, border 1)
├── Sidebar kiri: 232 × 900 (x 0..232), divider kanan 1 px di x≈231
└── Area kanan: 1208 × 900 (x 231..1439)
    ├── Top bar: 1208 × 72 (y 0..72), divider bawah 1 px di y≈71
    └── Konten: mulai x=269 (38 px dari sidebar), lebar maksimum 1136 (x 269..1405)
        ├── Header halaman: eyebrow y=102, H1 y=127, subtitle y=173
        ├── Body: mulai y≈215–229 (tergantung halaman)
        └── Aksi/export bar: y≈651–798; tombol primer kanan bawah x=1229
```

| Area | Ukuran | Light | Dark |
|---|---|---|---|
| Frame/canvas | 1440 × 900, radius 14, border 1 | bg `#f6f6f3`, border `#dbdedb` | bg `#111317`, border `#333842` |
| Sidebar | 232 × 900 | bg `#ffffff`, divider kanan `#e3e5e3` | bg `#1b1d22`, divider `#333842` |
| Top bar | 1208 × 72 (mulai x=231) | bg `#ffffff`, divider bawah `#e3e5e3` | bg `#1b1d22`, divider `#333842` |
| Konten | margin kiri 38, lebar maks 1136, margin kanan ±35 | bg `#f6f6f3` | bg `#111317` |

> Radius 14 dan border luar frame adalah **chrome mockup Figma**, bukan bingkai jendela OS. Di egui, jendela native sudah punya bingkai OS; tidak perlu menggambar rounded outer frame.

### 4.2 Grid & ritme vertikal

- **Grid dasar:** kelipatan 4 px; mayoritas padding kartu 16–32 px.
- **Header halaman standar (01–10):**
  - Eyebrow: `y=102`, 10 px Bold uppercase, aksen merah.
  - H1: `y=127`, 27 px Bold (di Tentang hero judul 28 px).
  - Subtitle: `y=173`, 13 px Regular secondary.
  - Body pertama: `y=215` (filter bar 02), `y=217` (toolbar editor 06), `y=219` (panel/dropzone/card 01, 03, 04, 05, 09), `y=229` (card konversi 07, hero Tentang 10).
- **Jarak antar-section:** 22–34 px; tinggi section title 18–19 px Bold.
- **Dashboard:** panel import `y=219..367`; judul alat `y=401`; grid alat `y=439..641`; judul file terbaru `y=665`; 3 baris terbaru `y=723..855`; footer `y=871`.
- **Halaman alat (03–06):** dropzone di atas, section pengaturan di tengah, export bar di bawah, tombol primer di kanan bawah.
- **Tombol primer kanan bawah** konsisten di `x=1229`, lebar 176 (kecuali Simpan perubahan 186), tinggi 38, radius 7; posisi y bervariasi: 785 (03, 04, 05), 809 (06), 759 (09).

### 4.3 Komponen shell: Sidebar (232 px)

| Elemen | Posisi/ukuran | Detail Light | Detail Dark |
|---|---|---|---|
| Logo tile | (25, 24), 34×34 | logo SVG dalam kotak merah `#d1333d`, huruf "P" putih 20 Bold | logo sama, tile tetap merah |
| Nama aplikasi | x=69, y=26, 17 Bold | `PDF Studio`, teks primer | teks primer `#e8ecf1` |
| Tagline | x=69, y=48, 9 Medium | `TOOLS FOR DOCUMENTS`, muted | `#7d8591` |
| Label section | x=25, y=111, 10 Bold | `WORKSPACE`, `#9ea3a6` | `#7d8591` |
| Item nav | tinggi baris 48; area aktif 204×40 (x=13), radius 8 | ikon 17 px + label 13 Medium | sama |
| Nav aktif | bg `#fceded`, ikon & teks `#d1333d` (Semi Bold) | — | bg `#111317`, ikon & teks `#e8454f` |
| Nav nonaktif | ikon `#6b7378`, teks `#1b1f24` | — | ikon `#adb2bd`, teks `#e8ecf1` |
| Divider storage | x=24, y=360, 184×1 | `#e0e3e5` | `#404754` |
| Storage widget | lihat §9 | label `PENYIMPANAN LOKAL` 10 Semi Bold `#8c949e`; tile 32×32 `#f5f5f2` r8; judul 11 Medium/Regular `#292e36`; track 180×4 `#e0e3e5` r2; fill 61 px (34%) `#d1333d`; teks `Ruang digunakan 34%` 10 `#8c949e` | label `#a6adb8`; tile `#242930`; teks `#edf0f5`; track `#3d4552`; fill `#e8454f`; teks `#a6adb8` |
| Footer user | avatar 34×34 di (26, 822) | lingkaran `#edf0f0`, huruf `R` 15 Bold `#6b7378`; `Pengguna` 12 Semi Bold `#1b1f24`; `Versi desktop` 10 `#6b7378`; ikon gear ⚙ 16 px di kanan (x≈189, y=829) | avatar bg `#111317`; teks `#e8ecf1`/`#adb2bd`; gear `#adb2bd` |

**Urutan item nav:** `Beranda` (⌂), `Semua alat` (▦), `File terbaru` (◷), `Favorit` (☆). Jarak vertikal item 48 px (ikon di y=147, 195, 243, 291).

### 4.4 Komponen shell: Top bar (72 px)

Tersusun horizontal rata kanan; urutan visual: breadcrumb (kiri) — search — help — theme switch (kanan).

| Elemen | Ukuran & posisi | Detail |
|---|---|---|
| Breadcrumb | x=269, y=26, 12 Medium | `PDF Studio / <halaman>`; Light `#6b7378`, Dark `#adb2bd` |
| Search field | 268×38, radius 8; x≈1009, y=16 | bg `#fbfbfa` / Dark `#111317`; border `#e8ebe8` / `#333842`; ikon `⌕` 19 px di kiri; placeholder `Cari alat atau file...` 11 Regular `#9ea3a6` / `#7d8591`; hint `Ctrl K` 10 Medium di kanan |
| Help button | 38×38, radius 8; di antara search dan theme switch | bg `#fbfbfa` / `#111317`; border `#e8ebe8` / `#333842`; glyph `?` 17 Semi Bold `#6b7378` / `#adb2bd` |
| Theme switch | 112×36, radius 9, y=17; menempel kanan (x≈1321–1433) | track bg `#fbfbfa` border `#e3e5e3` (Light) / bg `#24282e` border `#333842` (Dark); dua area 52×28; Light: pill putih aktif di kiri dengan `☼` gelap, `◐` nonaktif `#9ea3a6` di kanan; Dark: pill merah `#e8454f` aktif di kanan dengan `◐` gelap `#1b1d22`, `☼` nonaktif `#7d8591` di kiri |

> Koordinat layer `Theme switch` di Figma relatif terhadap Top bar (x=1090 → absolut ±1321). Karena itu implementasi sebaiknya memakai layout horizontal rata kanan, bukan absolute coordinate, agar tidak tumpang tindih dengan tombol help.

### 4.5 Header halaman standar

- **Eyebrow:** 10 px Bold, uppercase, warna aksen merah, lebar 600, `y=102`.
- **Judul H1:** 27 px Bold, teks primer, `y=127`, tinggi 36.
- **Subtitle:** 13 px Regular, teks sekunder, `y=173`, tinggi 21.

---

## 5. Design tokens

### 5.1 Palet warna Light & Dark (pemetaan semantik)

Tabel ini adalah pemetaan **role → nilai hex** yang diturunkan dari pasangan node Light/Dark yang sama. Kolom "Pemakaian" menyebut elemen utama.

| Token semantik | Light | Dark | Pemakaian |
|---|---|---|---|
| `bg.canvas` | `#f6f6f3` | `#111317` | latar frame/halaman |
| `bg.surface` | `#ffffff` | `#1b1d22` | sidebar, top bar, kartu, panel, tabel, toolbar |
| `bg.surfaceAlt` | `#fbfbfa` | `#111317` | search field, help button, icon tile tool, tab? (lihat catatan), version pill, privacy pill |
| `bg.surfaceInset` | `#fbfbfa` | `#242930` | ikon tile kecil / format tile (07) — **cek:** format tile Light `#fbfbfa` → Dark `#242930`? Dari agregasi: tile format 07 dan tile tool 01/02 memakai `#fbfbfa` → `#111317`; tile storage `#f5f5f2` → `#242930` |
| `bg.subtle` | `#f5f5f2` | `#242930` | tile ikon storage (sidebar) |
| `bg.accentTint` | `#fceded` | `#111317` | nav aktif, badge PDF, upload tile, active settings nav, recent icon PDF |
| `bg.accent` | `#d1333d` | `#e8454f` | tombol primer, pill tema aktif (dark), kartu kompresi terpilih, progress storage |
| `bg.exportBar` | `#fefefc` | `#1b1f25` | export bar / per-export destination selector |
| `bg.exportButton` | `#ffffff` | `#262b33` | tombol "Pilih folder" |
| `bg.exportTile` | `#f2f2ed` | `#292e36` | tile ikon folder di export bar |
| `bg.editorCanvas` | `#e8ebe8` | `#333842` | kanvas abu-abu editor PDF |
| `bg.editorPaper` | `#ffffff` | `#1b1d22` | "kertas" pratinjau PDF |
| `bg.thumb` | `#fbfbfa` | `#111317` | thumbnail halaman editor |
| `bg.toggleOff` | `#fbfbfa` | `#111317` | track toggle off (settings) |
| `bg.themeTrack` | `#fbfbfa` | `#24282e` | track theme switch |
| `bg.themeActive` | `#ffffff` | `#e8454f` | pill aktif theme switch |
| `bg.dangerTint` | `#f0f2f5` | `#111317` | badge DOC di recent dashboard (catatan: di Light `#f0f2f5`, Dark `#111317`) |
| `border.default` | `#e3e5e3` | `#333842` | kartu, tabel, divider, input, toggle, toolbar |
| `border.strong` | `#dbdedb` | `#333842` | frame luar |
| `border.panel` | `#e0e3e0` | `#333842` | panel import dashboard |
| `border.field` | `#e8ebe8` | `#333842` | search field, help button |
| `border.export` | `#dee0e3` | `#38404a` | export bar & tombol "Pilih folder" |
| `border.selected` | `#b2212e` | `#b2212e` | border kartu kompresi terpilih (sama di kedua tema) |
| `text.primary` | `#1b1f24` | `#e8ecf1` | H1, judul, label utama, nama file |
| `text.primaryAlt` | `#292e36` | `#ebeef4` / `#edf0f5` | teks nilai di export bar (`Sama dengan file sumber`) dan storage widget; catatan: dua nilai sangat dekat di Dark |
| `text.secondary` | `#6b7378` | `#adb2bd` | subtitle, deskripsi, ikon nav nonaktif |
| `text.muted` | `#9ea3a6` | `#7d8591` | helper, meta, label uppercase, placeholder |
| `text.subtle` | `#8c949e` | `#a6adb8` | label `WORKSPACE`, `PENYIMPANAN LOKAL`, `Ruang digunakan`; di export bar Light `#858f99` → Dark `#a6adb8` |
| `text.onAccent` | `#ffffff` | `#f0f2f7` (teks tombol/logo) | teks di atas merah; judul kartu kompresi terpilih tetap `#ffffff` di kedua tema |
| `accent` | `#d1333d` | `#e8454f` | link, eyebrow, ikon aksen, tab aktif, progress |
| `accent.hover` (usulan) | `#bd2c36` | `#f15a63` | **tidak ada di Figma**; usulan state hover |
| `accent.pressed` | `#b2212e` | `#b2212e` | ada di border kartu terpilih; usulan untuk pressed |
| `success` | `#297d59` | `#57b887` | titik "Diproses secara lokal", catatan konversi |
| `text.onSelectedSoft` | `#ffe8eb` | `#ffe8eb` | baris deskripsi 1 pada kartu kompresi terpilih |
| `text.onSelectedMuted` | `#ffd1d6` | `#ffd1d6` | baris deskripsi 2 pada kartu kompresi terpilih |
| `transparent`/hitam | `#000000` | `#000000` | tidak dipakai eksplisit; tidak ada shadow |

**Catatan warna penting:**

- Aksen merah **berubah** antar tema: `#d1333d` (Light) → `#e8454f` (Dark). Jangan hardcode satu merah untuk kedua tema.
- Di Dark, `bg.canvas` (`#111317`) juga dipakai untuk nav aktif, icon tile, search field, input, dan track toggle; `bg.surface` (`#1b1d22`) dipakai sidebar/top bar/kartu. Ini membuat hierarki Dark mengandalkan **border `#333842`** dan perbedaan `#111317` vs `#1b1d22`.
- `bg.exportBar` Dark `#1b1f25` sedikit berbeda dari kartu `#1b1d22`; border `#38404a` juga berbeda dari border umum `#333842`.
- Warna `#b2212e`, `#ffe8eb`, `#ffd1d6` hanya muncul pada kartu "Seimbang" (05) yang terpilih; bukan token global state.
- Warna lain yang terlihat di agregasi dan sudah tercakup: `#f2f2ed` (tile folder export Light), `#f0f2f5` (badge DOC Light), `#fefefc` (export bar Light), `#858f99` (label export Light), `#edf0f0` (avatar Light), `#e0e3e5` (divider/track storage Light), `#404754` (divider storage Dark), `#3d4552` (track storage Dark), `#38404a` (border export Dark), `#242930` (tile storage Dark), `#24282e` (theme track Dark), `#262b33` (tombol export Dark), `#1b1f25` (export bar Dark), `#ebeef4`/`#edf0f5`/`#f0f2f7` (varian teks primer Dark), `#a6adb8` (teks subtle Dark).

### 5.2 Tipografi

- **Font family:** `Inter` untuk seluruh teks.
- **Weight:** Regular (400), Medium (500), Semi Bold (600), Bold (700).
- **Ukuran (px):** 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 24, 27, 28.

| Skala | Ukuran | Weight umum | Pemakaian |
|---|---|---|---|
| Display/Hero | 28 | Bold | judul hero Tentang (`PDF Studio`) |
| H1 | 27 | Bold | judul halaman (01–09) |
| Glyph besar | 24 | Bold | panah upload `↑` |
| Logo | 20 | Bold | huruf `P` di logo sidebar |
| Section title | 18–19 | Bold | `Alat yang sering dipakai` (19), `Daftar file` (18), `File terbaru` (18), `Pilih tingkat kompresi` (18), `PDF ke format lain` (18), `Detail aplikasi` (18), `Pratinjau dokumen` (18), `Umum` (19), dropzone title `Seret file PDF ke sini` (19) |
| Brand/heading | 17 | Bold/Semi Bold | `PDF Studio` sidebar (17 Bold), `Mulai dengan sebuah PDF` (17 Semi Bold), `Umum` settings (19 Bold) |
| Sub-heading | 16 | Bold | `···` menu recent (16) |
| Empty state | 15 | Medium | `Belum ada file yang ditambahkan` |
| Opsi/title | 14 | Semi Bold | `Ringan`, `Seimbang`, `Kuat`; subtitle hero Tentang (14 Regular) |
| Body | 13 | Regular/Medium | subtitle halaman (13 Regular), item nav (13 Medium), judul tool card (13 Semi Bold), panah format (13 Medium) |
| Body kecil | 12 | Regular/Medium/Semi Bold | breadcrumb (12 Medium), input (11 Regular — lihat baris 11), nama file (12 Medium), label settings (12 Medium), tombol (11–12 Semi Bold), deskripsi panel (12 Regular), teks export bar (12 Medium) |
| Label/tab/helper | 11 | Regular/Medium/Semi Bold | tab (11 Semi Bold/Medium), tombol kecil (11 Semi Bold), helper export (11 Regular), meta (10), dsb. |
| Caption | 10 | Regular/Medium/Semi Bold/Bold | eyebrow (10 Bold), helper (10 Regular), meta (10 Regular), label input (10 Medium), label uppercase (`NAMA FILE`, `TERAKHIR DIBUKA`, `HALAMAN`) 10 Bold |
| Micro | 9 | Medium/Bold/Regular | badge `PDF` (9 Bold), `TOOLS FOR DOCUMENTS` (9 Medium), nomor halaman thumbnail (9 Medium), footer dashboard (9 Regular) |

**Detail gaya teks:**

- Eyebrow & label uppercase memakai **letter-spacing** (terlihat renggang di screenshot) dan warna aksen untuk eyebrow; label section sidebar/editor/header tabel memakai muted/subtle.
- Tidak ada italic; tidak ada font monospace di desain.
- Tinggi baris di Figma relatif normal (leading normal); di egui atur `line_height`/spacing manual untuk jarak baris yang rapat (mis. deskripsi 2 baris di kartu kompresi).

### 5.3 Spacing, sizing, radius, border, elevasi

| Token | Nilai | Contoh |
|---|---|---|
| Grid dasar | 4 px | semua padding/offset utama |
| Lebar sidebar | 232 px | shell |
| Tinggi top bar | 72 px | shell |
| Margin kiri konten | 38 px | x=269 dari x=231 |
| Lebar konten | 1136 px | mayoritas panel |
| Padding kartu standar | 20–32 px | kartu tool 16–20; kartu konversi 24; settings 30 |
| Gap grid dashboard | 18 px horizontal, 14 px vertikal | 4 kolom × 2 baris |
| Gap grid Semua alat | 18 px horizontal, 20 px vertikal | 4 kolom × 3 baris |
| Gap kartu konversi | 30 px | 2 kartu 550 px |
| Gap settings nav–konten | 20 px | 250 + 866 |
| Gap kartu detail Tentang | 25 px | 2×2 kartu 550 px |
| Radius kecil | 2–4 px | kertas PDF (2), thumbnail (4) |
| Radius tombol/input/badge | 7 px | tombol primer, input, badge PDF, nav settings aktif |
| Radius field/tab/panel kecil | 8 px | search, help, toolbar, filter bar, panel halaman editor, nav aktif sidebar (8), icon tile format (8), tile storage (8) |
| Radius medium | 9–10 px | theme switch (9), kartu tool/opsi/tabel/export bar (10), hero Tentang (10) |
| Radius besar | 12 px | panel import, dropzone, kartu konversi, kartu kompresi terpilih, upload tile |
| Radius pill | 13–17 px | version pill (13), toggle track (14), privacy pill (16) |
| Radius logo | 20 px | About logo 88×88; logo sidebar 34×34 memakai SVG rounded |
| Border | 1 px | semua kartu, input, divider, tombol sekunder |
| Shadow/elevasi | **tidak ada** | desain flat; kedalaman dari border dan kontras permukaan |

**Ukuran kontrol kunci (dari `get_design_context`):**

| Kontrol | Ukuran | Radius |
|---|---|---|
| Tombol primer standar | 176×38 | 7 |
| Tombol "Simpan perubahan" | 186×38 | 7 |
| Tombol "Pilih file PDF" | 136×38 | 7 |
| Tombol "Pilih PDF" (dashboard) | 126×36 | 7 |
| Tombol "Pilih folder" (export) | 130×36 | 8 |
| Search field | 268×38 | 8 |
| Help button | 38×38 | 8 |
| Theme switch | 112×36 (pill 52×28) | 9 (pill 8?) |
| Toggle settings | 58×28 (knob 20×20) | 14 (knob 10) |
| Input teks (04) | 220×40 dan 330×40 | 7 |
| Export bar | 920×58 (07: 1090×58) | 10 |
| Dropzone | 1136×180 (04), 1136×190 (05), 1136×220 (03), 1136×148 (01 panel import) | 12 |
| Kartu tool dashboard | 270×94 | 10 |
| Kartu tool Semua alat | 267×104 | 10 |
| Kartu opsi Pisah | 350×100 | 10 |
| Kartu opsi Kompres | 350×130 (terpilih radius 12) | 10/12 |
| Kartu konversi | 550×460 | 10 |
| Tabel File terbaru | 1136×490 | 10 |
| Settings nav / konten | 250×500 / 866×500 | 10 |
| Hero Tentang | 1136×220 | 10 |
| Kartu detail Tentang | 550×72 | 10 |
| Toolbar editor | 1136×54 | 8 |
| Panel halaman editor | 176×500 | 8 |
| Kanvas editor | 940×500 | 8 |
| Kertas pratinjau | 410×460 | 2 |

### 5.4 Ikonografi

- Sebagian besar ikon di Figma adalah **glyph teks** Inter/fallback, bukan vektor khusus:
  - Shell: `⌂` (Beranda), `▦` (Semua alat), `◷` (File terbaru), `☆` (Favorit), `⌕` (search), `?` (help), `☼` / `◐` (tema), `⚙` (gear footer), `R` (avatar), `···` (menu recent).
  - Upload & aksi: `↑`, `→`, `↗`, `+`/`＋`, `⇅`, `↓`, `↻`, `W`, `X`, `P`, `#`, `✎`, `▧`, `◩`, `⌑`, `◉` (titik hijau).
  - Badge: teks `PDF` / `DOC`.
- **Aset SVG** yang dikembalikan `download_assets`: logo PDF Studio (dipakai di sidebar 34×34 dan hero Tentang 88×88) dan ikon folder (`folder-svgrepo-com.svg`, dipakai di tile storage 24×24 dan tile export 20×20). Total aset SVG per frame bervariasi (1–5 file); tidak ada nama file asli selain yang disebut di `data-name` ("PDF Studio logo — exact user SVG", "Storage folder icon — folder-svgrepo-com.svg").
- **Rekomendasi egui:** jangan bergantung pada glyph font untuk ikon utama. Buat enum `Icon` + fungsi gambar vektor memakai `egui::Painter` (line/rect/arc) atau embed PNG hasil render SVG via `include_bytes!` + `ctx.load_texture`. Logo dan folder icon sebaiknya di-embed sebagai PNG/SVG-ke-PNG di `assets/` agar EXE tetap mandiri.
- Di repo saat ini tidak ada folder aset ikon/font; `About logo.svg` hanya ada di folder deployed (`C:\Users\ramdh\OneDrive\Desktop\PDF Studio\`), bukan di sumber project.

---

## 6. Perbedaan tema Light vs Dark

Secara struktur, **semua 10 halaman identik antara Light dan Dark** (posisi, ukuran, teks, jumlah elemen sama). Perbedaan hanya pada nilai warna dan beberapa aset/glyph yang tampak berbeda karena kontras.

| Elemen | Light | Dark |
|---|---|---|
| Latar halaman | `#f6f6f3` | `#111317` |
| Sidebar & top bar | `#ffffff` | `#1b1d22` |
| Kartu/panel | `#ffffff`, border `#e3e5e3` | `#1b1d22`, border `#333842` |
| Search field | bg `#fbfbfa`, border `#e8ebe8` | bg `#111317`, border `#333842` |
| Theme switch track | bg `#fbfbfa`, border `#e3e5e3` | bg `#24282e`, border `#333842` |
| Theme switch aktif | pill putih di kiri, ikon `☼` gelap `#1b1f24` | pill merah `#e8454f` di kanan, ikon `◐` gelap `#1b1d22` |
| Nav aktif | bg `#fceded`, ikon/teks `#d1333d` | bg `#111317`, ikon/teks `#e8454f` |
| Aksen utama | `#d1333d` | `#e8454f` |
| Tombol primer | bg `#d1333d`, teks putih | bg `#e8454f`, teks putih/near-white `#f0f2f7` |
| Teks utama | `#1b1f24` | `#e8ecf1` |
| Teks sekunder | `#6b7378` | `#adb2bd` |
| Teks muted | `#9ea3a6` | `#7d8591` |
| Teks subtle/label | `#8c949e` / `#858f99` | `#a6adb8` |
| Icon tile (tool, upload, badge PDF) | `#fbfbfa` / `#fceded` | `#111317` |
| Tile storage | `#f5f5f2` | `#242930` |
| Progress storage | track `#e0e3e5`, fill `#d1333d` | track `#3d4552`, fill `#e8454f` |
| Export bar | bg `#fefefc`, border `#dee0e3` | bg `#1b1f25`, border `#38404a` |
| Tombol "Pilih folder" | bg `#ffffff`, border `#dee0e3`, teks `#292e36` | bg `#262b33`, border `#38404a`, teks `#ebeef4` |
| Tile folder export | `#f2f2ed` | `#292e36` |
| Label export `Simpan hasil ke` | `#858f99` | `#a6adb8` |
| Helper export | `#858f99` | `#a6adb8` |
| Editor kanvas | `#e8ebe8` | `#333842` |
| Editor kertas | `#ffffff`, border `#e3e5e3` | `#1b1d22`, border `#333842` |
| Editor thumbnail | `#fbfbfa`, border `#e3e5e3`, garis `#e3e5e3` | `#111317`, border `#333842`, garis `#333842` |
| Kartu kompresi terpilih | bg `#d1333d`, border `#b2212e`, judul putih, desc `#ffe8eb` / `#ffd1d6` | bg `#e8454f`, border `#b2212e`, judul putih, desc `#ffe8eb` / `#ffd1d6` |
| Toggle off | track `#fbfbfa`, border `#e3e5e3`, knob putih | track `#111317`, border `#333842`, knob gelap |
| Toggle on | track sama dengan off, knob `#d1333d` di kanan | track sama dengan off, knob `#e8454f` di kanan |
| Sukses | `#297d59` | `#57b887` |
| Badge DOC dashboard | `#f0f2f5` | `#111317` |
| Avatar footer | `#edf0f0` | `#111317` |
| Version pill | `#fbfbfa` | `#111317` |

**Konsistensi Dark:** hampir semua warna Light memiliki pasangan Dark 1:1. Satu-satunya border yang tidak berubah adalah `#b2212e` (border kartu terpilih) dan teks `#ffe8eb`/`#ffd1d6`. Perbedaan kecil yang perlu diwaspadai: beberapa teks primer Dark memakai `#e8ecf1`, `#ebeef4`, `#edf0f5`, `#f0f2f7` (semuanya near-white; bisa dipetakan ke satu token `text.primary` `#e8ecf1` dengan toleransi visual).

---

## 7. Analisis layout per halaman

Untuk setiap halaman: Light & Dark berbagi layout yang sama; perbedaan tema dijelaskan di §6 dan catatan tema tiap halaman. Koordinat dalam px relatif terhadap frame 1440×900.

### 7.1 Halaman 01 — Dashboard

- **Frame:** Light `2:2`, Dark `9:17`
- **Screenshot:** [Light](design_reference/01-dashboard-light.png) · [Dark](design_reference/01-dashboard-dark.png)
- **Sidebar aktif:** Beranda. **Breadcrumb:** `PDF Studio / Beranda`.

**Struktur:**

1. **Header halaman**
   - Eyebrow `RUANG KERJA DOKUMEN` di (269, 102), 10 Bold `#d1333d`.
   - H1 `Semua urusan PDF, satu tempat.` di (269, 127), 27 Bold, lebar 720.
   - Subtitle `Kelola dokumen langsung dari perangkatmu. Sederhana, cepat, dan privat.` di (269, 173), 13 Regular `#6b7378`, lebar 760.
2. **Panel import PDF** (`Import PDF panel`, 1136×148, radius 12, di 269,219; border `#e0e3e0` Light / `#333842` Dark)
   - Tile ikon upload 52×52 di relatif (21,27) → absolut (290,246), bg `#fceded` Light / `#111317` Dark, radius 12, glyph `↑` 24 Bold merah.
   - Judul `Mulai dengan sebuah PDF` di relatif (91,27), 17 Semi Bold.
   - Deskripsi `Pilih file dari komputer untuk mulai mengolah dokumen.` di relatif (91,56), 12 Regular sekunder.
   - Tombol primer `Pilih PDF` 126×36 radius 7 di relatif (91,84) (absolut ±360,303), merah.
   - Teks `atau seret file ke area ini` 12 Regular di sebelah kanan tombol.
   - **Privacy pill** 196×32 radius 16 di relatif (645,51) (absolut ±914? — metadata mencatat x=914 relatif terhadap panel, sehingga absolut ±1183,270; tepat di kanan dalam panel), bg `#fbfbfa`/`#111317`, berisi titik hijau `◉` `#297d59`/`#57b887` + `Diproses secara lokal` 11 Medium.
   - Seluruh panel berfungsi sebagai area drop file; tidak ada border putus-putus di desain.
3. **Section "Alat yang sering dipakai"**
   - Judul di (269, 401), 19 Bold.
   - Link `Lihat semua alat →` di kanan (x≈1259, y=407), 11 Semi Bold merah.
   - **Grid 8 kartu tool** 270×94 radius 10: kolom x = 269, 557, 845, 1133 (gap 18); baris y = 439 dan 547 (gap 14).
   - Anatomi kartu: tile ikon 42×42 radius 10 bg `#fbfbfa`/`#111317` di kiri atas dalam; judul 13 Semi Bold; deskripsi 10 Regular sekunder; panah diagonal `↗` kecil di kanan bawah (x≈kartu+225, y≈kartu+70).
   - Isi kartu:

     | # | Judul | Deskripsi | Glyph |
     |---|---|---|---|
     | 1 | Gabung PDF | Satukan beberapa file | `+` |
     | 2 | Pisah PDF | Ambil halaman tertentu | `⇅` |
     | 3 | Kompres PDF | Kurangi ukuran dokumen | `↓` |
     | 4 | PDF ke Word | Ubah ke dokumen Word | `W` |
     | 5 | Putar halaman | Atur orientasi halaman | `↻` |
     | 6 | Nomor halaman | Tambahkan nomor halaman | `#` |
     | 7 | Tanda air | Beri watermark dokumen | `◩` |
     | 8 | Tanda tangan | Tambahkan tanda tangan | `✎` |

4. **Section "File terbaru"**
   - Judul di (269, 665), 18 Bold; subtitle `File yang terakhir kamu kerjakan` di (269, 692), 11 Regular; link `Lihat riwayat →` merah di kanan (x≈1269, y=672).
   - 3 baris recent (tanpa card container, langsung di atas kanvas):
     - Baris 1 (y≈723): badge 34×34 radius 7 bg `#fceded`/`#111317`, teks `PDF` 9 Bold merah; nama `Laporan_Keuangan_Q4.pdf` 12 Medium; meta `PDF · 2,4 MB` 10; waktu `Hari ini, 14:32` 10 di x≈1109; menu `···` 16 Bold di x≈1349.
     - Baris 2 (y≈772): `Proposal_Kegiatan.pdf`, `PDF · 860 KB`, `Kemarin, 19:08`.
     - Baris 3 (y≈821): badge **DOC** bg `#f0f2f5`/`#111317`, teks `DOC` 9 Bold `#6b7378`/`#adb2bd`; nama `Panduan_Pengguna.pdf`; meta `PDF · 1,2 MB`; waktu `20 Des 2026`.
   - Footer di (269, 871), 9 Regular muted: `PDF Studio • Semua file tetap berada di perangkatmu.`

**Interaksi yang diimplikasikan:**

- Klik kartu tool → buka halaman tool terkait.
- Klik `Pilih PDF` atau drop file di panel import → buka dialog file PDF; setelah file dipilih, alur berlanjut ke tool yang sesuai (desain tidak menunjukkan langkah berikutnya).
- `Lihat semua alat →` → halaman 02; `Lihat riwayat →` → halaman 08.
- `···` pada recent → menu aksi (tidak dirancang); klik baris → buka file.
- `Diproses secara lokal` bersifat informasional.

**Catatan/inkonsistensi:**

- Baris recent ke-3 ber-badge `DOC` tetapi nama file `.pdf` dan meta `PDF · 1,2 MB` — kemungkinan sisa data dummy.
- Tidak ada state hover pada kartu tool/recent row, tidak ada state drag-over pada panel import, tidak ada state file sudah dipilih.
- Posisi absolut privacy pill perlu dihitung dari parent relatif; implementasi sebaiknya memakai layout kiri-kanan (ikon+teks+tombol di kiri, pill di kanan) dengan padding 24–28 px.

---

### 7.2 Halaman 02 — Semua Alat

- **Frame:** Light `5:2`, Dark `9:204`
- **Screenshot:** [Light](design_reference/02-semua-alat-light.png) · [Dark](design_reference/02-semua-alat-dark.png)
- **Sidebar aktif:** Semua alat. **Breadcrumb:** `PDF Studio / 02 — Semua Alat`.

**Struktur:**

1. **Header halaman:** eyebrow `PUSAT PERALATAN`; H1 `Temukan alat yang kamu butuhkan`; subtitle `Semua kebutuhan dokumen PDF tersusun rapi dalam kategori yang mudah dijelajahi.`
2. **Filter bar** 1136×48 radius 8 di (269, 215), bg kartu, border 1 px. Tab teks (tanpa pill):
   - `Semua` (aktif, merah, 11 Semi Bold) di x=289
   - `Organisasi`, `Optimasi`, `Konversi`, `Edit & keamanan` (11 Medium `#6b7378`/`#adb2bd`) di x=419, 549, 679, 809 (jarak 130 px; lebar teks 120).
3. **Grid 12 kartu tool** 4 kolom × 3 baris, ukuran 267×104 radius 10:
   - Kolom x = 269, 554, 839, 1124 (gap 18); baris y = 289, 413, 537 (gap 20).
   - Anatomi: tile ikon 40×40 radius 10 bg `#fbfbfa`/`#111317` di relatif (15,17); glyph merah 17 Bold; judul 13 Semi Bold di relatif x=68; deskripsi 10 Regular sekunder di relatif x=68, y≈44.

   | Baris | Kolom 1 | Kolom 2 | Kolom 3 | Kolom 4 |
   |---|---|---|---|---|
   | 1 | Gabung PDF (`＋`) — Satukan beberapa dokumen | Pisah PDF (`⇅`) — Ekstrak halaman tertentu | Kompres PDF (`↓`) — Perkecil ukuran file | Putar PDF (`↻`) — Ubah orientasi halaman |
   | 2 | PDF ke Word (`W`) — Konversi ke DOCX | PDF ke Excel (`X`) — Konversi tabel ke XLSX | PDF ke JPG (`▧`) — Ekspor halaman ke gambar | Watermark (`◩`) — Beri tanda pada dokumen |
   | 3 | Nomor halaman (`#`) — Tambahkan nomor halaman | Tanda tangan (`✎`) — Tanda tangani dokumen | OCR PDF (`⌕`) — Kenali teks dalam scan | Proteksi PDF (`⌑`) — Atur kata sandi dokumen |

**Interaksi yang diimplikasikan:**

- Klik tab kategori memfilter grid tool (desain hanya menampilkan tab `Semua` aktif; isi kategori lain tidak digambar).
- Klik kartu membuka halaman tool. Tidak ada tombol/link "lihat detail".

**Catatan:**

- Desain hanya memuat **12 tool**, sedangkan backend punya 32 tool (lihat §11). Tool seperti Putar PDF, Watermark, Proteksi PDF adalah penamaan UI dari fungsi backend `rotate_pdf`, `add_watermark`, `protect_pdf`.
- Kategori `Edit & keamanan` di desain tidak sama dengan 6 grup backend; perlu pemetaan kategori baru atau penyesuaian.
- Tab aktif hanya dibedakan warna teks (tanpa underline/pill); perlu state hover/focus tambahan.

---

### 7.3 Halaman 03 — Gabung PDF

- **Frame:** Light `5:104`, Dark `9:367`
- **Screenshot:** [Light](design_reference/03-gabung-pdf-light.png) · [Dark](design_reference/03-gabung-pdf-dark.png)
- **Sidebar aktif:** Semua alat. **Breadcrumb:** `PDF Studio / 03 — Gabung PDF`.

**Struktur:**

1. **Header:** eyebrow `ORGANISASI DOKUMEN`; H1 `Gabung PDF`; subtitle `Satukan beberapa file PDF menjadi satu dokumen sesuai urutan yang kamu tentukan.`
2. **Dropzone** 1136×220 radius 12 di (269, 219):
   - Tile upload 48×48 radius 12 di relatif (52,38) → absolut (321,257), bg `#fceded`/`#111317`, glyph `↑` 24 Bold merah.
   - Judul `Seret file PDF ke sini` 19 Semi Bold di relatif (117,38) → absolut (386,257).
   - Deskripsi `atau pilih file dari komputer` 12 Regular di relatif (117,70) → absolut (386,289).
   - Tombol `Pilih file PDF` 136×38 radius 7 di relatif (117,108) → absolut (386,327).
   - Helper `Format yang didukung: PDF` 10 Regular `#9ea3a6`/`#7d8591` di relatif (117,160) → absolut (386,379).
3. **Daftar file:**
   - Judul `Daftar file` 18 Bold di (269, 489); counter `0 file dipilih` 11 Regular sekunder di (269, 518).
   - **Empty state card** 1136×200 radius 10 di (269, 549): judul `Belum ada file yang ditambahkan` 15 Medium di relatif (30,70) → absolut (299,619); helper `Pilih atau seret beberapa file PDF untuk memulai.` 11 Regular muted di absolut (299,649).
4. **Export bar** (`Per-export destination selector`) 920×58 radius 10 di (271, 774), bg `#fefefc`/`#1b1f25`, border `#dee0e3`/`#38404a`:
   - Tile folder 32×32 radius 8 di relatif (13,12), bg `#f2f2ed`/`#292e36`; ikon folder outline 20×20 di dalamnya.
   - Label `Simpan hasil ke` 11 Semi Bold `#858f99`/`#a6adb8` di relatif (57,8).
   - Nilai `Sama dengan file sumber` 12 Medium `#292e36`/`#ebeef4` di relatif (57,26).
   - Helper `Bisa diubah khusus untuk ekspor ini` 11 Regular `#858f99`/`#a6adb8` di relatif (419,27).
   - Tombol `Pilih folder` 130×36 radius 8 di relatif (773,10), bg `#ffffff`/`#262b33`, border `#dee0e3`/`#38404a`, teks 11 Semi Bold `#292e36`/`#ebeef4`.
5. **Tombol primer** `Gabungkan PDF` 176×38 radius 7 di (1229, 785), merah, teks putih 11 Semi Bold.

**Interaksi yang diimplikasikan:**

- Klik `Pilih file PDF` / drop file / klik dropzone → dialog pilih file PDF (multi-select).
- File terpilih harus muncul di area "Daftar file" (menggantikan empty state) dengan urutan, tombol hapus, dan mungkin drag-reorder — **state ini tidak dirancang**.
- `Pilih folder` → dialog native pilih folder; setelah dipilih, nilai `Sama dengan file sumber` berubah menjadi path folder.
- `Gabungkan PDF` → menjalankan merge; di desain tombol tampak aktif meski 0 file (harusnya disabled sampai minimal 2 file).

**Catatan:**

- Export bar berada di atas tombol primer (bar y=774..832, tombol y=785..823); tombol primer sejajar vertikal dengan bar, di kanan bar.
- Tidak ada desain daftar file terisi, tombol hapus/urut, konfirmasi overwrite, progress, atau hasil.

---

### 7.4 Halaman 04 — Pisah PDF

- **Frame:** Light `5:155`, Dark `9:479`
- **Screenshot:** [Light](design_reference/04-pisah-pdf-light.png) · [Dark](design_reference/04-pisah-pdf-dark.png)
- **Sidebar aktif:** Semua alat. **Breadcrumb:** `PDF Studio / 04 — Pisah PDF`.

**Struktur:**

1. **Header:** eyebrow `ORGANISASI DOKUMEN`; H1 `Pisah PDF`; subtitle `Pilih halaman atau rentang halaman yang ingin dijadikan file terpisah.`
2. **Dropzone** 1136×180 radius 12 di (269, 219) — lebih pendek 40 px dari halaman Gabung:
   - Tile upload 48×48 di absolut (319,240); judul `Seret file PDF ke sini` 19 Semi Bold di (384,240); deskripsi di (384,272); tombol `Pilih file PDF` 136×38 di (384,310); helper di (384,362).
3. **Metode pemisahan:**
   - Judul `Metode pemisahan` 18 Bold di (269, 434).
   - Dua **option card** 350×100 radius 10 di y=474: kiri x=269 `Rentang halaman` (judul 13 Semi Bold di relatif 22,17; deskripsi `Tentukan halaman awal dan akhir` 10 Regular di relatif 22,44); kanan x=639 `Setiap halaman` (deskripsi `Simpan tiap halaman sebagai file`). Jarak 20 px.
   - **Tidak ada indikator terpilih** pada salah satu kartu di desain (keduanya putih dengan border sama).
4. **Input row** di y=609–669:
   - Label `Rentang halaman` 10 Medium sekunder di (269, 609); input 220×40 radius 7 di (269, 629), berisi `1–3` 11 Regular.
   - Label `Nama file keluaran` 10 Medium di (519, 609); input 330×40 radius 7 di (519, 629), berisi `dokumen_bagian` 11 Regular.
   - Jarak antar-input 30 px; total lebar sampai x=849.
5. **Export bar** 920×58 radius 10 di (269, 699) — sama seperti halaman 03 (tanpa koordinat absolut di atas; ikuti pola 03).
6. **Tombol primer** `Pisahkan PDF` 176×38 radius 7 di (1229, 785).

**Interaksi yang diimplikasikan:**

- Pilih salah satu metode (radio card). Karena desain tidak menunjukkan state terpilih, implementasi perlu menambahkan: border/aksen merah atau latar `#fceded`, dan mungkin ikon radio.
- Mode `Rentang halaman` menampilkan input rentang; mode `Setiap halaman` kemungkinan menyembunyikan/menonaktifkan input rentang. Desain menampilkan kedua input secara bersamaan.
- Input `Nama file keluaran` adalah prefix nama file; backend `split_pdf` saat ini selalu memakai `<stem>_bagian{n}.pdf` / `<stem>_hal{n}.pdf` dan tidak menerima prefix kustom.
- `Pilih folder` di export bar → dialog native.
- `Pisahkan PDF` → menjalankan split; tombol harus disabled bila file belum dipilih.

**Catatan:**

- Backend mendukung `SplitMode::EachPage`, `Ranges`, `EveryN`; desain hanya menampilkan Rentang dan Setiap halaman (tidak ada "setiap N halaman").
- Ada jarak vertikal besar antara export bar (berakhir y=757) dan tombol primer (y=785) karena tombol mengikuti posisi bawah kanan; di layar responsif sebaiknya tombol menempel pada baris export bar atau di bawahnya secara konsisten.

---

### 7.5 Halaman 05 — Kompres PDF

- **Frame:** Light `5:214`, Dark `9:599`
- **Screenshot:** [Light](design_reference/05-kompres-pdf-light.png) · [Dark](design_reference/05-kompres-pdf-dark.png)
- **Sidebar aktif:** Semua alat. **Breadcrumb:** `PDF Studio / 05 — Kompres PDF`.

**Struktur:**

1. **Header:** eyebrow `OPTIMASI DOKUMEN`; H1 `Kompres PDF`; subtitle `Kurangi ukuran file agar lebih mudah disimpan dan dibagikan.`
2. **Dropzone** 1136×190 radius 12 di (269, 219): tile upload 48×48 di (308,246); judul di (373,246); deskripsi di (373,278); tombol di (373,316); helper di (373,368).
3. **Pilih tingkat kompresi:**
   - Judul `Pilih tingkat kompresi` 18 Bold di (269, 447).
   - Tiga **option card** 350×130 di y=489: x=269, 649, 1029 (gap 30).
   - **Ringan** (tidak terpilih): bg kartu, border `#e3e5e3`/`#333842`, radius 10; judul 14 Semi Bold di relatif (18,18); baris 1 `Kualitas tetap terjaga` 10 Regular sekunder; baris 2 `Ukuran berkurang secukupnya` 10 Regular muted `#9ea3a6`.
   - **Seimbang** (terpilih): bg `#d1333d`/`#e8454f`, border `#b2212e`, radius 12; judul putih 14 Semi Bold; baris 1 `Pilihan untuk penggunaan umum` `#ffe8eb`; baris 2 `Kompresi dan kualitas seimbang` `#ffd1d6`.
   - **Kuat** (tidak terpilih): seperti Ringan; `Ukuran file lebih kecil` / `Kualitas visual dapat menurun`.
4. **Export bar** 920×58 radius 10 di (269, 651).
5. **Tombol primer** `Kompres PDF` 176×38 radius 7 di (1229, 785).

**Interaksi yang diimplikasikan:**

- Klik kartu tingkat → mengubah pilihan (hanya satu yang terpilih); kartu terpilih mendapat latar merah penuh.
- `Pilih folder`, `Kompres PDF` seperti halaman lain.

**Catatan/kesenjangan besar:**

- Backend `pdf_ops::compress_pdf(input, out)` **hanya satu mode lossless** (rekompresi Flate + buang Info/Metadata) dan tidak menerima parameter tingkat. Desain menjanjikan tiga tingkat dengan trade-off kualitas (implisit lossy untuk Kuat). Perlu keputusan: tambah backend baru untuk kompresi lossy/tingkat, atau ubah UI menjadi satu mode/opsi yang benar-benar tersedia.
- Kartu terpilih memakai radius 12 sedangkan kartu tidak terpilih radius 10 (sedikit mengubah ukuran visual); bisa diseragamkan di implementasi.
- Tidak ada state hover/focus/disabled.

---

### 7.6 Halaman 06 — PDF Editor

- **Frame:** Light `5:274`, Dark `9:720`
- **Screenshot:** [Light](design_reference/06-pdf-editor-light.png) · [Dark](design_reference/06-pdf-editor-dark.png)
- **Sidebar aktif:** Semua alat. **Breadcrumb:** `PDF Studio / 06 — PDF Editor`.

**Struktur:**

1. **Header:** eyebrow `RUANG EDITOR`; H1 `PDF Editor`; subtitle `Lihat dan anotasi dokumen dalam satu ruang kerja.`
2. **Toolbar editor** 1136×54 radius 8 di (269, 217), bg kartu, border 1 px:
   - 6 tab teks 11 px, masing-masing lebar 95, di x = 336.5, 448.5, 560.5, 672.5, 784.5, 896.5 (jarak 112):
     - `Pilih` (aktif, merah, Semi Bold), `Teks`, `Sorot`, `Gambar`, `Bentuk`, `Tanda tangan` (Medium `#6b7378`/`#adb2bd`).
   - Tidak ada ikon, tidak ada underline/pill; tab aktif hanya merah. Separuh kanan toolbar kosong.
3. **Panel halaman (kiri)** 176×500 radius 8 di (269, 289), bg kartu, border 1 px:
   - Label `HALAMAN` 10 Bold muted di relatif (18,18) → absolut (287,307).
   - 3 thumbnail halaman 94×112 radius 4 di x=309, y=344, 476, 608; bg `#fbfbfa`/`#111317`, border `#e3e5e3`/`#333842`.
   - Di dalam tiap thumbnail ada 5 garis placeholder (`Thumbnail text line`) 50×2 dan 42×2, warna `#e3e5e3` (Dark `#333842`), jarak 9 px, mulai relatif (15,28) dari thumbnail.
   - Nomor halaman `1`, `2`, `3` 9 Medium `#6b7378`/`#adb2bd` di bawah tiap thumbnail (x=359, y=460, 592, 724).
4. **Kanvas editor (kanan)** 940×500 radius 8 di (465, 289), bg `#e8ebe8` Light / `#333842` Dark. Jarak 20 px dari panel halaman.
   - **Kertas pratinjau** (`PDF page`) 410×460 radius 2 di (729, 309), bg `#ffffff`/`#1b1d22`, border `#e3e5e3`/`#333842`.
   - Teks placeholder `Pratinjau dokumen` 18 Bold di tengah-atas kertas (x≈934, y=349, lebar 310, center); deskripsi `Pilih file PDF untuk mulai mengedit.` 11 Regular sekunder di (934, 389).
5. **Export bar** 920×58 radius 10 di (269, 798) — sama seperti halaman 03.
6. **Tombol primer** `Simpan perubahan` **186×38** radius 7 di (1219, 809), merah, teks 11 Semi Bold; sejajar vertikal dengan export bar (bar 798..856, tombol 809..847).

**Interaksi yang diimplikasikan:**

- Tab toolbar mengganti mode alat editor (`Pilih`, `Teks`, `Sorot`, `Gambar`, `Bentuk`, `Tanda tangan`).
- Klik thumbnail memilih halaman aktif; kanvas menampilkan halaman terpilih.
- Klik `Pilih folder` → dialog native; `Simpan perubahan` → menyimpan hasil edit.
- Tidak ada desain halaman terpilih, kursor/selection overlay, dialog input teks/gambar, panel properti, undo/redo, zoom, atau state dokumen sudah dimuat.

**Catatan/kesenjangan besar:**

- Backend saat ini hanya punya `pdf_ops::add_text` (menambah teks Helvetica di koordinat tertentu), `sign_pdf` (gambar tanda tangan visual), `render_pages` (render halaman ke gambar via PDFium). Tidak ada backend untuk layer anotasi interaktif (Teks/Sorot/Gambar/Bentuk/Tanda tangan), memilih/menggeser objek, atau menyimpan edit visual. Halaman ini adalah **rancangan masa depan**; implementasi awal realistis: pratinjau halaman via `render_pages` + thumbnail, dan toolbar mengarah ke tool yang tersedia atau ditandai "belum tersedia".
- Kertas placeholder 410×460 (rasio ±0.89) bukan rasio A4 (0.707); saat menampilkan PDF asli, gunakan rasio halaman sebenarnya dan pusatkan di kanvas 940×500.
- Tab toolbar hanya memakai teks; tidak ada indikator fokus keyboard.

---

### 7.7 Halaman 07 — Konversi dokumen

- **Frame:** Light `5:346`, Dark `9:853`
- **Screenshot:** [Light](design_reference/07-konversi-pdf-light.png) · [Dark](design_reference/07-konversi-pdf-dark.png)
- **Sidebar aktif:** Semua alat. **Breadcrumb:** `PDF Studio / 07 — Konversi PDF` (berbeda dari H1 `Konversi dokumen`).

**Struktur:**

1. **Header:** eyebrow `KONVERSI FORMAT`; H1 `Konversi dokumen`; subtitle `Ubah PDF ke format kerja lain, atau buat PDF dari dokumen yang kamu miliki.`
2. **Dua kartu konversi** 550×460 radius 10 di y=229: kiri x=269, kanan x=849 (gap 30).
   - **Kartu kiri — "PDF ke format lain"**
     - Judul 18 Bold di relatif (24,25) → absolut (293,254); deskripsi `Ekspor isi PDF ke format yang bisa diedit.` 11 Regular di (293,285).
     - 4 baris konversi, pitch 78 px, tile 42×42 radius 8 bg `#fbfbfa`/`#111317` di x=293, y=329, 407, 485, 563; label 12 Medium di x=351; panah `→` 13 Medium `#6b7378` di x=754.
       1. `W` — `Word (.docx)`
       2. `X` — `Excel (.xlsx)`
       3. `▧` — `JPG / PNG`
       4. `P` — `PowerPoint (.pptx)`
   - **Kartu kanan — "Buat PDF dari file"**
     - Judul 18 Bold di (873,254); deskripsi `Ubah dokumen menjadi PDF.` di (873,285).
     - 4 baris, tile di x=873, y=329/407/485/563; label di x=931; panah di x=1334.
       1. `W` — `Word ke PDF`
       2. `X` — `Excel ke PDF`
       3. `P` — `PowerPoint ke PDF`
       4. `▧` — `Gambar ke PDF`
   - Tidak ada divider antar-baris; tidak ada hover state; baris kemungkinan dapat diklik.
3. **Export bar** 1090×58 radius 10 di (269, 705), bg `#fefefc`/`#1b1f25`, border `#dee0e3`/`#38404a`; isinya sama dengan halaman 03 (tile folder, `Simpan hasil ke`, `Sama dengan file sumber`, helper, tombol `Pilih folder` di kanan dalam).
4. **Catatan hijau** `File diproses secara lokal di perangkat ini.` 11 Medium `#297d59`/`#57b887` di (273, 779).
5. **Tidak ada tombol primer** di halaman ini; baris konversi berfungsi sebagai pemicu aksi.

**Interaksi yang diimplikasikan:**

- Klik baris konversi → memilih file sumber (dialog sesuai format) lalu menjalankan konversi; atau membuka halaman tool konversi terkait.
- `Pilih folder` di export bar → folder tujuan ekspor; helper `Bisa diubah khusus untuk ekspor ini`.
- Tidak ada state baris terpilih/hover, tidak ada konfirmasi, progress, atau hasil.

**Catatan/inkonsistensi:**

- Breadcrumb `07 — Konversi PDF` vs judul `Konversi dokumen` — pilih satu penamaan.
- Lebar export bar 1090 (x=269..1359) tidak sejajar dengan tepi kanan kartu (x=1399); selisih 40 px. Kemungkinan oversight; di implementasi sebaiknya samakan dengan lebar konten (1136) atau lebar dua kartu.
- Label `JPG / PNG` di desain, tetapi backend hanya `render::pdf_to_jpg` (belum ada PDF→PNG). `Gambar ke PDF` tersedia via `create::images_to_pdf`; `Word/Excel/PowerPoint ke PDF` via `convert::office_to_pdf` (butuh LibreOffice).
- Backend juga punya `HTML to PDF`, `PDF to PDF/A`, `Scan to PDF`, dll. yang tidak muncul di halaman ini.

---

### 7.8 Halaman 08 — File terbaru

- **Frame:** Light `5:421`, Dark `9:989`
- **Screenshot:** [Light](design_reference/08-file-terbaru-light.png) · [Dark](design_reference/08-file-terbaru-dark.png)
- **Sidebar aktif:** File terbaru. **Breadcrumb:** `PDF Studio / 08 — File Terbaru`.

**Struktur:**

1. **Header:** eyebrow `RIWAYAT AKTIVITAS`; H1 `File terbaru`; subtitle `Lanjutkan pekerjaan dari dokumen yang terakhir kamu buka.`
2. **Filter bar** 1136×50 radius 8 di (269, 219), bg kartu, border 1 px:
   - `Semua file` (aktif, merah, 11 Semi Bold) di x=289
   - `Pernah diproses` di x=449
   - `Favorit` di x=609 (11 Medium sekunder; jarak 160 px).
3. **Tabel recent** 1136×490 radius 10 di (269, 289), bg kartu, border 1 px:
   - Header kolom: `NAMA FILE` 10 Bold muted di relatif (24,22) → absolut (293,311); `TERAKHIR DIBUKA` di relatif (790,22) → absolut (1059,311).
   - Divider header di relatif (24,50) → absolut (293,339), lebar 1088.
   - 4 baris data, pitch 90 px:
     - Badge file 34×38 radius 7 bg `#fceded`/`#111317` di x=291, y=359/449/539/629, teks `PDF` 9 Bold merah di dalamnya.
     - Nama file 12 Medium di x=341; meta `PDF · ukuran` 10 Regular sekunder di x=341, y+21.
     - Waktu `TERAKHIR DIBUKA` 10 Regular sekunder di x=1059, sejajar vertikal dengan nama file.
     - Divider baris di x=291, y=408/498/588/678, lebar 1090.
     - Data: `Laporan_Keuangan_Q4.pdf` (`PDF · 2,4 MB`, `Hari ini, 14:32`); `Proposal_Kegiatan.pdf` (`PDF · 860 KB`, `Kemarin, 19:08`); `Panduan_Pengguna.pdf` (`PDF · 1,2 MB`, `20 Des 2026`); `Materi_Rapat.pdf` (`PDF · 3,1 MB`, `19 Des 2026`).
   - Tinggi tabel berakhir di y=779; sisa area kosong di bawah baris ke-4.
4. **Footer** `Riwayat disimpan di perangkat ini.` 10 Regular muted di (269, 809).

**Interaksi yang diimplikasikan:**

- Klik tab filter (`Semua file`, `Pernah diproses`, `Favorit`) memfilter daftar.
- Klik baris → membuka file; tidak ada tombol aksi per baris di desain ini (berbeda dari Dashboard yang punya `···`).
- Tidak ada state tabel kosong, hover, menu konteks, atau hapus riwayat.

**Catatan/kesenjangan:**

- Backend tidak menyimpan riwayat file; perlu penyimpanan lokal baru (mis. `%APPDATA%\PDF Studio\history.json`) dan pencatatan saat file dibuka/diproses.
- Tab `Pernah diproses` dan `Favorit` tidak punya konten yang digambar; fitur Favorit belum ada di backend.
- Badge di desain 34×38 (tinggi 38) berbeda dari badge dashboard 34×34; bisa diseragamkan.

---

### 7.9 Halaman 09 — Pengaturan

- **Frame:** Light `5:490`, Dark `9:1119`
- **Screenshot:** [Light](design_reference/09-pengaturan-light.png) · [Dark](design_reference/09-pengaturan-dark.png)
- **Sidebar aktif:** tidak ada. **Breadcrumb:** `PDF Studio / 09 — Pengaturan`.

**Struktur:**

1. **Header:** eyebrow `PREFERENSI APLIKASI`; H1 `Pengaturan`; subtitle `Atur PDF Studio agar sesuai dengan cara kerjamu.`
2. **Navigasi settings (kiri)** 250×500 radius 10 di (269, 219), bg kartu, border 1 px:
   - Item aktif `Umum`: area 226×40 radius 7 bg `#fceded`/`#111317` di relatif (12,24) → absolut (281,243); teks 12 Semi Bold merah di x=299, y=255.
   - Item lain 12 Medium `#1b1f24`/`#e8ecf1` di x=299, y=307 (`Tampilan`), 359 (`Pemrosesan PDF`), 411 (`Penyimpanan`), 463 (`Privasi`), 515 (`Tentang`), pitch 52 px.
3. **Konten settings (kanan)** 866×500 radius 10 di (539, 219), bg kartu, border 1 px:
   - Judul `Umum` 19 Bold di (569, 249); deskripsi `Preferensi dasar aplikasi.` 11 Regular sekunder di (569, 281).
   - **Baris 1 — Bahasa aplikasi** (y≈339): label 12 Medium; nilai `Indonesia` 10 Regular sekunder (y≈363); toggle off 58×28 radius 14 di x=1299, y=343; knob 20×20 di x=1304, y=347.
   - Divider 1 px di y=398, x=569..1369 (lebar 800).
   - **Baris 2 — Folder keluaran** (y≈421): nilai `Sama dengan file sumber` (y≈445); helper `Lokasi ini menjadi default. Kamu tetap bisa memilih folder berbeda sebelum ekspor di setiap fitur.` 10 Regular `#858f99` di y=473 (lebar 800); toggle off di x=1299, y=425.
   - Divider di y=480 (helper y=473..487 **menabrak divider** — lihat §12).
   - **Baris 3 — Saat selesai memproses** (y≈503): nilai `Tampilkan lokasi file` (y≈527); toggle off di x=1299, y=507.
   - Divider di y=562.
   - **Baris 4 — Konfirmasi sebelum menimpa file** (y≈585): nilai `Aktif` (y≈609); toggle **ON** di x=1299, y=589 dengan knob merah di x=1329, y=593 (posisi kanan).
   - Divider di y=644.
   - **Baris 5 — Tema aplikasi**: label 12 Medium di relatif (29,419) → absolut (568, 638); deskripsi `Pilih tampilan terang atau gelap melalui switch di bilah atas.` 10 Regular sekunder di relatif (29,443) → absolut (568, 662); **tidak ada toggle** di baris ini. Label ini berpotensi menabrak divider di y=644.
   - Toggle tidak memiliki track berwarna saat ON: track tetap `#fbfbfa`/`#111317` dengan border, hanya knob yang berubah merah dan bergeser ke kanan.
4. **Tombol primer** `Simpan pengaturan` 176×38 radius 7 di (1229, 759), di bawah kartu konten (kartu berakhir y=719).

**Interaksi yang diimplikasikan:**

- Klik item nav settings → menampilkan panel konten berbeda (hanya `Umum` yang digambar).
- Klik toggle → on/off; toggle `Konfirmasi sebelum menimpa file` ON secara default.
- `Simpan pengaturan` → menyimpan preferensi.
- Baris `Tema aplikasi` mengarahkan pengguna ke theme switch di top bar, bukan kontrol di sini.
- `Folder keluaran` kemungkinan butuh tombol pilih folder/dropdown (tidak digambar); `Bahasa aplikasi` dan `Saat selesai memproses` secara semantik lebih cocok dropdown/segmented control daripada toggle on/off.

**Catatan/kesenjangan:**

- Belum ada backend persistensi pengaturan; `Simpan pengaturan` belum punya tujuan penyimpanan.
- Beberapa preferensi tidak didukung backend: bahasa aplikasi (UI hanya Indonesia), folder keluaran default (saat ini `out_dir` diisi manual per tool), "Saat selesai memproses" (belum ada aksi buka folder otomatis), konfirmasi overwrite (backend langsung menimpa tanpa konfirmasi), tema (belum ada state tema).
- Ukuran toggle dari `get_design_context` adalah **58×28** (bukan 52×28 seperti perkiraan awal dari screenshot).
- Di Dark: track off `#111317` border `#333842`, knob off gelap; knob ON `#e8454f`; kartu dan bg sesuai tabel §6.

---

### 7.10 Halaman 10 — Tentang PDF Studio

- **Frame:** Light `5:558`, Dark `9:1248`
- **Screenshot:** [Light](design_reference/10-tentang-light.png) · [Dark](design_reference/10-tentang-dark.png)
- **Sidebar aktif:** tidak ada. **Breadcrumb:** `PDF Studio / 10 — Tentang`.

**Struktur:**

1. **Header:** eyebrow `INFORMASI APLIKASI`; H1 `Tentang PDF Studio`; subtitle `Kenali aplikasi pengelola PDF lokal yang kamu gunakan.`
2. **Hero brand** 1136×220 radius 10 di (269, 229), bg kartu, border 1 px:
   - Logo tile 88×88 radius 20 di relatif (40,48) → absolut (309,277), bg `#d1333d` (tetap merah di Dark), berisi logo SVG PDF Studio 88×88 (huruf `PDF` putih, aksen kuning/oranye kecil, teks `PDF Studio` di bawahnya).
   - Judul `PDF Studio` 28 Bold di relatif (160,45) → absolut (429,274).
   - Tagline `Semua urusan PDF, satu tempat.` 14 Regular sekunder di (429,322).
   - Version pill 116×25 radius 13 bg `#fbfbfa`/`#111317` di (429,359); teks `Versi desktop` 11 Medium sekunder di (439,364).
3. **Detail aplikasi:**
   - Judul `Detail aplikasi` 18 Bold di (269, 499).
   - 4 kartu info 550×72 radius 10 dalam grid 2×2:
     - Kolom x=269 dan x=844 (gap 25); baris y=539 dan y=631 (gap 20).
     - Label 10 Regular sekunder di relatif (20,11); nilai 12 Medium/Semi Bold primer di relatif (20,34).
     - Kiri atas: `Versi aplikasi` → `1.0.0`; kanan atas: `Platform` → `Windows desktop`.
     - Kiri bawah: `Mesin PDF` → `PDFium`; kanan bawah: `Pemrosesan` → `Lokal di perangkat`.
4. **Footer** `Dibuat untuk membantu pekerjaan dokumen tetap sederhana dan privat.` 11 Regular muted di (269, 759).

**Interaksi yang diimplikasikan:**

- Tidak ada tombol aksi; halaman informasional. Version pill statis.
- Di masa depan bisa ada link/cek versi, tetapi tidak dirancang.

**Catatan:**

- Logo 88×88 di hero dan 34×34 di sidebar memakai aset SVG yang sama ("PDF Studio logo — exact user SVG"); `download_assets` menyediakan SVG-nya. Saat ini belum ada aset logo di dalam repo sumber; hanya `About logo.svg` di folder deployed.
- Kartu hero 1136×220 (bukan 216 seperti perkiraan awal).
- Dark: hero card `#1b1d22`, border `#333842`, pill `#111317`; logo tetap merah `#d1333d` dengan isi SVG.

---

## 8. Komponen reusable & interaksi

Tabel berikut merangkum pola visual yang berulang di 20 frame, state yang terlihat, interaksi yang diimplikasikan, dan pendekatan egui. Detail implementasi egui ada di §10.

| Komponen | Dipakai di | Anatomi & ukuran | State di Figma | Interaksi yang diimplikasikan | Pendekatan egui |
|---|---|---|---|---|---|
| **AppShell** | semua | Sidebar 232 + Top bar 72 + konten maks 1136 | Light/Dark | — | `SidePanel::left` + `TopBottomPanel::top` + `CentralPanel` + `ScrollArea` |
| **Sidebar** | semua | Logo, label WORKSPACE, 4 nav item (204×40 aktif), storage widget, footer user | aktif/nonaktif | klik nav pindah halaman | Panel kiri `exact_width(232)`; nav item custom `allocate_exact_size` + `Sense::click`; gambar latar `#fceded`/`#111317` + teks/ikon aksen untuk aktif |
| **TopBar** | semua | Breadcrumb, Search 268×38, Help 38×38, ThemeSwitch 112×36 | tema aktif/nonaktif | klik search → fokus + Ctrl K; klik `?`; klik switch tema | Panel atas `exact_height(72)`; `TextEdit` dalam frame; custom theme switch; tombol ikon |
| **ThemeSwitch** | semua | Track 112×36 r9, 2 area 52×28, pill aktif, glyph `☼`/`◐` | Light aktif kiri (putih), Dark aktif kanan (merah) | klik sisi kiri/kanan → ganti tema | `allocate_exact_size(112×36)`; `ui.interact` per area atau deteksi klik x; paint track + pill + glyph; animasi opsional |
| **PageHeader** | 01–10 | Eyebrow 10 Bold aksen; H1 27 Bold; subtitle 13 Regular | — | — | helper `page_header(ui, palette, eyebrow, title, subtitle)` dengan spacing 6–10 px |
| **Card / Panel** | semua | bg surface, border 1 px, radius 10/12, tanpa shadow | — | kadang klik (tool/option) | `Frame::none().fill().stroke().corner_radius().inner_margin()` |
| **PrimaryButton** | 01, 03, 04, 05, 06, 09 | 176×38 r7 (kecuali 136×38, 126×36, 186×38); teks 11 Semi Bold | normal; **tidak ada hover/pressed/focus/disabled** | klik aksi utama | `Button::new(RichText)` + `min_size` + `fill(accent)`; state via `ui.style().visuals.widgets` atau custom paint; disabled via `add_enabled` |
| **SecondaryButton** | 03–07 export bar | `Pilih folder` 130×36 r8, border | normal | buka dialog folder | `Button` dengan `fill(surface)`, `stroke(border)`, `corner_radius(8)` |
| **TextLink** | 01, 02, 08 | `Lihat semua alat →`, `Lihat riwayat →` 11 Semi Bold merah | normal | navigasi | `Label` + `Sense::click` atau `Link` dengan warna aksen |
| **SearchField** | semua | 268×38 r8, ikon `⌕`, placeholder 11, hint `Ctrl K` 10 | normal (belum ada focus) | klik/`Ctrl+K` fokus; ketik mencari alat/file | custom frame + `TextEdit::singleline().frame(false).hint_text(...)`; shortcut via `ctx.input` |
| **HelpButton** | semua | 38×38 r8, glyph `?` 17 Semi Bold | normal | buka bantuan/Tentang? | `Button` ikon atau custom paint |
| **NavItem** | semua | 204×40 (aktif) / baris 48; ikon 17 + label 13 | aktif (tint + merah), nonaktif (ikon sekunder, teks primer) | klik pindah halaman | custom row `ui.horizontal` + frame hanya jika aktif; seluruh baris clickable |
| **StorageWidget** | semua | Divider 184×1; label 10; tile 32×32; teks 2 baris 11; track 180×4; fill 61 px; caption 10 | statis 34% di semua frame | klik? tidak ada indikasi | lihat §9; custom paint progress bar; data harus nyata/usulan |
| **UserFooter** | semua | Avatar 34×34, `Pengguna` 12 Semi Bold, `Versi desktop` 10, gear ⚙ | normal | klik gear → Pengaturan? (tidak eksplisit) | layout horizontal di dasar sidebar; area klik |
| **SectionHeader** | 01, 02, 03–09 | Judul 18–19 Bold + opsional subtitle 11 + link kanan | — | — | helper layout `ui.horizontal` |
| **ToolCard** | 01 (270×94), 02 (267×104) | Tile ikon 42×42 (01) / 40×40 (02), judul 13 Semi Bold, desc 10, panah `↗` (01) | normal; tidak ada hover | klik buka tool | custom `allocate_exact_size` + `interact(Sense::click)`; paint frame/tile/teks/panah; hover ubah border/bg |
| **DropZone** | 03, 04, 05, 06 | Card 1136×(180–220) r12; tile upload 48×48 r12; judul 19 Semi Bold; desc 12; tombol 136×38; helper 10 | kosong; tidak ada drag-over/terisi | klik tombol → dialog file; drop file | `Frame` + area klik; `ctx.input(\|i\| i.raw.dropped_files.clone())`; cek hover untuk drag-over; validasi ekstensi |
| **FileQueue / EmptyState** | 03 | Card 1136×200 r10; judul 15 Medium; helper 11 | hanya kosong | setelah file dipilih → daftar file (belum dirancang) | `ScrollArea`/`Grid`; baris file dengan tombol hapus/urut |
| **ExportBar** | 03, 04, 05, 06, 07 | 920×58 (07: 1090×58) r10; tile folder 32×32; label/value/helper; tombol `Pilih folder` 130×36 | default; tidak ada state folder terpilih | klik `Pilih folder` → dialog native | helper `export_bar(ui, &mut dest, max_width)`; `rfd::FileDialog::pick_folder()`; lihat §9 |
| **OptionCard** | 04 (350×100), 05 (350×130) | Judul 13/14 Semi Bold; deskripsi 10; bg kartu; terpilih merah penuh | 05: terpilih/tidak; 04: tidak ada indikator terpilih | klik memilih opsi | custom `allocate_exact_size` + paint; state `selected: bool`; border/aksen |
| **TextField** | 04 | Label 10 Medium; input 220×40 / 330×40 r7; teks 11 | normal; tidak ada focus/error | ketik nilai | `TextEdit::singleline` dalam `Frame` r7; `hint_text` untuk placeholder; fokus via border aksen |
| **FilterTabs** | 02 (48 px), 08 (50 px), 06 toolbar (54 px) | Tab teks 11; aktif merah (Semi Bold), lain Medium sekunder | aktif/nonaktif | klik tab | `ui.horizontal` + custom text button; tidak ada pill; tambah hover/focus |
| **EditorToolbar** | 06 | Card 1136×54 r8; 6 tab teks 95 px | Pilih aktif | klik ganti mode | custom tab row; state `EditorMode` |
| **PageThumbnail** | 06 | Panel 176×500 r8; label HALAMAN; thumb 94×112 r4; nomor 9 Medium | tidak ada selected | klik pilih halaman | render halaman via `render_pages` → texture; fallback placeholder garis; highlight border untuk selected |
| **EditorCanvas** | 06 | Kanvas 940×500 r8; kertas 410×460 r2; placeholder | kosong | tampilkan halaman terpilih; overlay edit (belum ada backend) | `Frame` kanvas; `ui.image` / `painter.image` dengan rasio halaman; clip |
| **ConversionCard/Row** | 07 | Card 550×460 r10; header 18 Bold + desc 11; baris pitch 78; tile 42×42 r8; label 12 Medium; panah `→` | normal | klik baris → aksi konversi | `Frame` + baris custom clickable; hover bg/border |
| **RecentTable/Row** | 08, 01 | Tabel 1136×490 r10; header 10 Bold; baris 90 px; badge 34×34/38; nama 12 Medium; meta/waktu 10 | normal | klik baris buka file; dashboard `···` | `Grid`/custom row paint; `ScrollArea` untuk banyak baris |
| **Badge** | 01, 08, 10 | 34×34 atau 34×38 r7 bg `#fceded`/`#111317`, teks `PDF` 9 Bold; DOC abu; version pill 116×25 r13 | — | — | helper `badge(ui, text, palette)` |
| **SettingsNav** | 09 | Card 250×500 r10; item 226×40 r7; aktif tint + merah | Umum aktif | klik item (panel lain belum dirancang) | custom list; state `SettingsTab` |
| **SettingsRow** | 09 | Label 12 Medium; nilai 10; helper 10; toggle kanan; divider 800×1 | toggle off/on | klik toggle; simpan | `ui.horizontal` kiri teks, kanan toggle; divider `ui.separator()` atau painter |
| **Toggle** | 09 | Track 58×28 r14, border; knob 20×20; off kiri, on kanan | off (knob netral), on (knob merah) | klik ubah boolean | custom `allocate_exact_size(58×28)`; paint track + circle; animasi knob opsional |
| **AboutHero / InfoCard** | 10 | Hero 1136×220 r10 dengan logo 88×88; kartu 550×72 r10 dengan label 10 + nilai 12 | — | — | `Frame` + `Image` logo; grid 2×2 |
| **PrivacyPill / InlineNote** | 01, 07 | Pill 196×32 r16 dengan titik hijau + teks 11 Medium; note hijau 11 Medium | — | — | custom rounded frame / label berwarna success |
| **Icon** | semua | Glyph atau SVG; ukuran 16–24 px | — | — | enum `Icon` + painter vektor / texture PNG; lihat §5.4 |

### 8.1 Matriks state: yang ada di Figma vs yang harus dibuat

| State | Ada di Figma? | Contoh di desain | Catatan implementasi |
|---|---|---|---|
| Normal | ✅ | semua komponen | — |
| Active/selected navigasi | ✅ | sidebar item aktif (01–08), settings nav `Umum`, tab aktif (02, 06, 08) | Light tint `#fceded`, Dark `#111317`/merah |
| Selected option | ✅ hanya di 05 | kartu `Seimbang` merah penuh | 04 tidak punya; 02 tab aktif hanya teks merah |
| Toggle on/off | ✅ | 09; hanya `Konfirmasi...` ON | track tidak berubah warna; knob merah saat ON |
| Theme active | ✅ | theme switch Light/Dark | Light pill putih kiri, Dark pill merah kanan |
| Hover | ❌ | — | **Usulan:** border kartu `#cfd4d1`/`#4a5260` atau bg `#fbfbfa`/`#20242b`; tombol primer `#bd2c36`/`#f15a63`; link lebih gelap; baris tabel bg `#fbfbfa`/`#20242b` |
| Pressed | ❌ (hanya warna `#b2212e` di border kartu terpilih) | — | **Usulan:** tombol primer bg `#b2212e` (kedua tema), efek inset/translate 1 px; kartu sedikit gelap |
| Focus | ❌ | — | **Usulan:** ring 2 px aksen (`#d1333d`/`#e8454f`) dengan offset 2 px pada tombol, input, tab, toggle, theme switch; `Ctrl+K` fokus ke search |
| Disabled | ❌ | — | **Usulan:** tombol primer bg `#f0f0ed`/`#24282e`, teks `#9ea3a6`/`#7d8591`, border `#e3e5e3`/`#333842`; kursor default; terapkan saat 0 file / input belum valid / job berjalan |
| Loading/progress | ❌ | — | **Usulan:** spinner egui di tombol/panel, tombol primer disabled selama job; teks status; progres tak tentu dulu (backend sinkron) |
| Error/validasi | ❌ | — | **Usulan:** border merah `#d1333d`/`#e8454f` + teks error 10–11 px di bawah input; panel pesan error |
| Dialog/modal | ❌ | — | Tidak ada frame dialog; konfirmasi overwrite (sesuai setting) perlu dialog egui baru atau langsung pakai konfirmasi native |
| Dropdown/popover/tooltip | ❌ | — | Menu `···`, pilihan bahasa/folder harus dirancang sendiri (egui `ComboBox`/`menu`/`tooltip`) |
| Drag-over dropzone | ❌ | — | **Usulan:** border aksen + bg tint `#fceded`/`#111317` + teks "Lepaskan file di sini" |
| Toast/snackbar | ❌ | — | Hasil backend saat ini teks `Result<String,String>`; tampilkan di panel hasil atau toast baru |

> Semua baris "Usulan" adalah keputusan implementasi, **bukan** bagian dari desain Figma. Warna usulan dipilih agar konsisten dengan palet yang ada.

### 8.2 Pola interaksi per halaman (ringkas)

| Halaman | Aksi utama | Aksi sekunder | Navigasi keluar |
|---|---|---|---|
| 01 Dashboard | `Pilih PDF` / drop panel import | `···` recent, link `Lihat semua alat`, `Lihat riwayat` | klik kartu tool → halaman tool; link → 02/08 |
| 02 Semua alat | klik kartu tool | klik tab kategori | kartu → 03–07 |
| 03 Gabung PDF | `Pilih file PDF` / drop; `Gabungkan PDF` | `Pilih folder` | sidebar |
| 04 Pisah PDF | `Pilih file PDF`; pilih metode; isi input; `Pisahkan PDF` | `Pilih folder` | sidebar |
| 05 Kompres PDF | `Pilih file PDF`; pilih tingkat; `Kompres PDF` | `Pilih folder` | sidebar |
| 06 PDF Editor | pilih halaman/tab; `Simpan perubahan` | `Pilih folder` | sidebar |
| 07 Konversi | klik baris konversi | `Pilih folder` | sidebar |
| 08 File terbaru | klik baris file | klik tab filter | sidebar |
| 09 Pengaturan | ubah toggle; `Simpan pengaturan` | pindah item nav settings | sidebar |
| 10 Tentang | — | — | sidebar |

---

## 9. Widget Storage & pemilihan folder sebelum ekspor

### 9.1 Widget "Penyimpanan Lokal" (sidebar)

**Desain (identik di 10 halaman, Light & Dark):**

- Divider 184×1 di (24, 360) — Light `#e0e3e5`, Dark `#404754`.
- Label `PENYIMPANAN LOKAL` 10 Semi Bold di (26, 378) — Light `#8c949e`, Dark `#a6adb8`.
- Tile ikon folder 32×32 radius 8 di (26, 408) — Light `#f5f5f2`, Dark `#242930`; ikon folder 24×24 di dalamnya (aset `folder-svgrepo-com.svg`).
- Teks 2 baris di (68, 408) dan (68, 424): `File tersimpan di` (11 Medium) / `perangkat` (11 Regular) — Light `#292e36`, Dark `#edf0f5`.
- Track progress 180×4 radius 2 di (26, 452) — Light `#e0e3e5`, Dark `#3d4552`.
- Fill progress 61×4 radius 2 (34% dari 180) — Light `#d1333d`, Dark `#e8454f`.
- Caption `Ruang digunakan 34%` 10 Regular di (26, 464) — Light `#8c949e`, Dark `#a6adb8`.

**Makna & gap data:**

- Di desain nilainya **statis 34% di semua frame**. Tidak ada definisi "ruang" apa yang diukur: apakah folder output default, folder dokumen, drive, atau kuota aplikasi.
- Backend tidak menyediakan API penggunaan penyimpanan. Agar widget tidak menampilkan angka palsu, opsi implementasi:
  1. **Usulan utama:** hitung total ukuran file pada folder yang relevan (mis. folder keluaran default / folder dokumen pengguna) dengan batas aman (hanya file yang dikenal), lalu tampilkan persentase terhadap kapasitas disk atau folder; jika tidak memungkinkan, tampilkan `Ruang digunakan —` atau persentase 0%.
  2. Sembunyikan progress bar bila data tidak tersedia, atau tampilkan informasi jumlah file yang tercatat di riwayat lokal.
  3. Jangan hardcode `34%` kecuali sebagai placeholder visual sementara yang jelas ditandai.
- Widget tidak punya indikasi interaksi (tidak ada hover/chevron); bisa dibuat non-klik atau klik membuka Pengaturan → Penyimpanan (belum dirancang).

### 9.2 Pemilihan folder sebelum ekspor

**Desain:**

- Tidak ada dialog pemilih folder di Figma. Pemilihan folder diwakili oleh **ExportBar** inline di halaman 03, 04, 05, 06, 07:
  - Tile folder 32×32 (Light `#f2f2ed`, Dark `#292e36`) dengan ikon folder 20×20.
  - Label `Simpan hasil ke` 11 Semi Bold (Light `#858f99`, Dark `#a6adb8`).
  - Nilai default `Sama dengan file sumber` 12 Medium (Light `#292e36`, Dark `#ebeef4`).
  - Helper `Bisa diubah khusus untuk ekspor ini` 11 Regular (Light `#858f99`, Dark `#a6adb8`).
  - Tombol `Pilih folder` 130×36 radius 8 (Light bg `#ffffff` border `#dee0e3`; Dark bg `#262b33` border `#38404a`).
- Lebar bar: 920 px di 03/04/05/06, 1090 px di 07; tinggi 58 px; radius 10.
- Di halaman 03/04/05/06 tombol primer berada di kanan bar (x=1229), sedangkan bar berakhir di x=1191/1189; di 07 bar membentang sampai x=1359 dan tidak ada tombol primer.
- Default "Sama dengan file sumber" berarti folder output mengikuti folder file input (perilaku saat ini di `App::out_path`/`out_dir` untuk beberapa tool).

**Usulan perilaku implementasi (native, tanpa WebView):**

1. State global/per-job: `export_dir: Option<PathBuf>` (None = "Sama dengan file sumber").
2. Klik `Pilih folder` → `rfd::FileDialog::new().set_directory(dir_awal).pick_folder()`; bila `Some(path)` → set `export_dir = Some(path)`, label nilai menjadi path (dipotong dengan ellipsis di tengah, `on_hover_text(path)` untuk path lengkap).
3. Tambahkan affordance kecil `Reset` / `×` (belum ada di desain) atau klik nilai untuk kembali ke `Sama dengan file sumber`; tampilkan tooltip "Kembalikan ke folder file sumber".
4. Helper berubah menjadi `Folder khusus untuk ekspor ini` saat path dipilih, atau tetap.
5. Semua tool yang punya output file memakai `export_dir` bila `Some`, jika tidak memakai folder input/default. Untuk tool multi-output (Pisah, PDF→JPG), `export_dir` adalah folder output; untuk tool single-output (Gabung, Kompres, dll.) folder output + nama file default.
6. Karena `rfd` sudah menjadi dependensi (`rfd 0.15.4`), tidak perlu menambah crate; dialog native berjalan blocking namun singkat dan merupakan pola yang sudah dipakai di `app.rs` saat ini.
7. Tidak perlu menggambar dialog folder kustom; jika ingin konsisten dengan tema gelap, `rfd` di Windows mengikuti tema OS.

**Catatan backend:** `split_pdf` memakai nama file `<stem>_bagian{n}.pdf` / `<stem>_hal{n}.pdf` tanpa parameter prefix, sehingga input `Nama file keluaran` di halaman 04 belum bisa diteruskan langsung tanpa perubahan backend atau wrapper penggantian nama setelah split.

---

## 10. Pemetaan desain → egui native (eframe/egui 0.31.1)

Bagian ini menjelaskan bagaimana setiap elemen desain dipetakan ke API **egui 0.31.1** (glow backend, tanpa WebView, tanpa HTML/CSS). Semua nama API di bawah mengacu pada egui 0.31 (`CornerRadius`, `Frame::new()`, `StrokeKind`, `ComboBox::from_id_salt`, `Modal`, `ViewportCommand`).

### 10.1 Prinsip umum

1. **Tidak ada absolute positioning.** Koordinat absolut Figma (1440×900) dipakai sebagai spesifikasi ukuran dan ritme; di egui semua disusun dengan `SidePanel` / `TopBottomPanel` / `CentralPanel`, lalu `ui.horizontal`, `ui.vertical`, `ui.allocate_ui_with_layout`, dan grid yang dihitung dari `ui.available_width()`.
2. **Satu sumber token warna.** Buat struct `Palette` dengan dua konstruktor `const fn light()` dan `const fn dark()`; ganti tema = ganti `Palette` + `ctx.set_visuals(...)`. Jangan hardcode hex di widget.
3. **Komponen = fungsi Rust**, bukan file terpisah wajib: `page_header`, `card`, `primary_button`, `secondary_button`, `icon_button`, `nav_item`, `tool_card`, `option_card`, `export_bar`, `text_field`, `filter_tabs`, `toggle_switch`, `theme_switch`, `badge`, `storage_widget`, `section_header`, `recent_row`, `conversion_row`, `privacy_pill`. State disimpan di struct `App`/`UiState` (halaman aktif, tema, `export_dir`, filter, opsi terpilih, dsb.).
4. **Ikon digambar sendiri.** Jangan bergantung pada glyph unicode (`⌂ ▦ ◷ ☆ ⌕ ◐ ☼ ↻ ◩ ✎ ⌑`) karena font default egui belum tentu punya bentuk yang sama. Implementasikan `fn paint_icon(painter: &Painter, icon: Icon, rect: Rect, color: Color32, stroke: f32)` memakai `painter.line_segment`, `painter.circle_stroke`, `painter.rect_stroke`, `painter.add(Shape::line(...))`; logo dan folder icon di-embed sebagai PNG (`include_bytes!`) karena crate `image` tidak merender SVG dan menambah `resvg` berarti mengubah `Cargo.toml`.
5. **Font Inter.** Bundle file `Inter-Regular.ttf`, `Inter-Medium.ttf`, `Inter-SemiBold.ttf`, `Inter-Bold.ttf` (lisensi OFL) di `assets/fonts/`, daftarkan lewat `FontDefinitions` + `FontData::from_static(include_bytes!(...))`, lalu jadikan keluarga utama `FontFamily::Proportional`. Bila belum tersedia, fallback ke font proporsional default egui dan semua ukuran di §5.2 tetap dipakai (bentuk huruf sedikit berbeda).
6. **Aksesibilitas & keyboard.** `Ctrl+K` memfokuskan search field; `Enter` menjalankan aksi utama saat fokus di input; `Esc` menutup popup/modal; semua target klik minimal 36×36 px (kecuali link teks yang diberi padding klik vertikal).
7. **Tanpa shadow.** Semua kedalaman memakai `fill` + `stroke` 1 px, sesuai desain.

### 10.2 Struktur `App` yang disarankan (tanpa menulis kode dulu)

```text
App
├── theme: ThemeMode (Light | Dark)        // default Light; belum ada persistensi di backend
├── page: Page                              // Dashboard, AllTools, Tool(Tool), Editor, Convert, Recent, Settings, About
├── export_dir: Option<PathBuf>             // None = "Sama dengan file sumber"
├── search: String, search_focused: bool
├── sidebar/editor/filter state ...
├── job: JobState                           // Idle | Running | Success(String) | Error(String)
└── per-tool draft state (enum per tool)    // menggantikan 40 field datar saat ini
```

`Palette` (contoh nilai dari §5.1):

```rust
struct Palette {
    canvas: Color32, surface: Color32, surface_alt: Color32, subtle: Color32,
    accent_tint: Color32, accent: Color32, accent_pressed: Color32,
    export_bar: Color32, export_btn: Color32, export_tile: Color32,
    editor_canvas: Color32, editor_paper: Color32, thumb: Color32,
    toggle_off: Color32, theme_track: Color32, theme_active: Color32,
    border: Color32, border_field: Color32, border_export: Color32, border_selected: Color32,
    text_primary: Color32, text_secondary: Color32, text_muted: Color32, text_subtle: Color32,
    on_accent: Color32, on_selected_soft: Color32, on_selected_muted: Color32, success: Color32,
}
// light(): canvas #f6f6f3, surface #ffffff, surface_alt #fbfbfa, subtle #f5f5f2,
//          accent_tint #fceded, accent #d1333d, export_bar #fefefc, export_btn #ffffff,
//          export_tile #f2f2ed, editor_canvas #e8ebe8, editor_paper #ffffff, thumb #fbfbfa,
//          toggle_off #fbfbfa, theme_track #fbfbfa, theme_active #ffffff,
//          border #e3e5e3, border_field #e8ebe8, border_export #dee0e3, border_selected #b2212e,
//          text_primary #1b1f24, text_secondary #6b7378, text_muted #9ea3a6, text_subtle #8c949e,
//          on_accent #ffffff, on_selected_soft #ffe8eb, on_selected_muted #ffd1d6, success #297d59
// dark():  canvas #111317, surface #1b1d22, surface_alt #111317, subtle #242930,
//          accent_tint #111317, accent #e8454f, export_bar #1b1f25, export_btn #262b33,
//          export_tile #292e36, editor_canvas #333842, editor_paper #1b1d22, thumb #111317,
//          toggle_off #111317, theme_track #24282e, theme_active #e8454f,
//          border #333842, border_field #333842, border_export #38404a, border_selected #b2212e,
//          text_primary #e8ecf1, text_secondary #adb2bd, text_muted #7d8591, text_subtle #a6adb8,
//          on_accent #f0f2f7, on_selected_soft #ffe8eb, on_selected_muted #ffd1d6, success #57b887
```

Catatan: `theme_active` di Light adalah pill putih `#ffffff` di atas track `#fbfbfa`; di Dark pill merah `#e8454f` dengan ikon `#1b1d22`. Di Light ikon aktif memakai `#1b1f24`.

### 10.3 Tabel pemetaan elemen → API egui

| Elemen Figma | API egui 0.31.1 | Catatan implementasi |
|---|---|---|
| Frame 1440×900 + border luar radius 14 | — (tidak digambar) | Itu chrome mockup Figma; jendela native memakai bingkai OS. `main.rs` saat ini 1120×780, min 900×600. |
| Sidebar 232×900 | `SidePanel::left("sidebar").exact_width(232.0).resizable(false).frame(Frame::new().fill(p.surface).inner_margin(Margin::ZERO))` | Divider kanan: `stroke` kanan 1 px `p.border` atau `painter.vline`. |
| Top bar 1208×72 | `TopBottomPanel::top("topbar").exact_height(72.0).frame(Frame::new().fill(p.surface).inner_margin(Margin::symmetric(38, 0)))` | Di dalam sidebar panel terpisah, top bar membentang di area kanan. Divider bawah `p.border`. |
| Area konten | `CentralPanel::default().frame(Frame::new().fill(p.canvas))` + `ScrollArea::vertical().auto_shrink([false, false])` | Konten dibatasi `ui.set_max_width(1136.0)`; margin kiri 38, kanan minimal 35. |
| Header halaman (eyebrow/H1/subtitle) | `fn page_header(ui, p, eyebrow, title, subtitle)` | `RichText` 10 Bold aksen + `add_space(6)` + 27 Bold `p.text_primary` + `add_space(8)` + 13 Regular `p.text_secondary`; letter-spacing eyebrow tidak didukung langsung → gunakan `FontId` + spasi manual atau `LayoutJob` dengan `extra_letter_spacing`. |
| Kartu/panel (radius 10/12, border 1) | `Frame::new().fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(20))` | `CornerRadius::same` menerima `u8` di egui 0.31. |
| Kartu yang bisa diklik (tool card, option card, recent row) | `let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());` lalu `ui.painter().rect_filled(rect, r, bg)`; teks/ikon digambar relatif terhadap `rect` | Hover: `if resp.hovered() { ... }`; klik: `resp.clicked()`; kursor: `resp.on_hover_cursor(CursorIcon::PointingHand)`. |
| Tombol primer 176×38 r7 | `ui.add(Button::new(RichText::new(label).size(11.0).strong().color(p.on_accent)).fill(p.accent).stroke(Stroke::NONE).corner_radius(CornerRadius::same(7)).min_size(vec2(176.0, 38.0)))` | State hover/pressed/focus diatur lewat `ui.style_mut().visuals.widgets` atau widget custom `primary_button(ui, p, label, enabled)`. Disabled: `ui.add_enabled(false, ...)` + warna §8.1. |
| Tombol sekunder `Pilih folder` 130×36 r8 | `Button::new(...).fill(p.export_btn).stroke(Stroke::new(1.0, p.border_export)).corner_radius(CornerRadius::same(8)).min_size(vec2(130.0, 36.0))` | Teks 11 Semi Bold `#292e36`/`#ebeef4`. |
| Tombol ikon 38×38 r8 (`?`, `⚙`) | `let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::click());` + paint frame + ikon | `?` bisa memakai teks 17 Semi Bold; gear sebaiknya vektor. |
| Search field 268×38 r8 | `Frame::new().fill(p.surface_alt).stroke(...).corner_radius(8).inner_margin(Margin::symmetric(10, 0)).show(ui, \|ui\| { ui.horizontal(\|ui\| { paint_icon(⌕); ui.add(TextEdit::singleline(&mut self.search).frame(false).hint_text("Cari alat atau file...").desired_width(150.0).font(FontId::new(11.0, family))); ui.label("Ctrl K"); }); })` | Fokus via `Ctrl+K`: `resp.request_focus()`; border fokus 2 px aksen. `TextEdit` dengan `frame(false)` agar frame digambar sendiri. |
| Link teks (`Lihat semua alat →`) | `ui.link(...)` atau `Label::new(RichText...color(p.accent)).sense(Sense::click())` | `ui.link` memakai warna hyperlink dari `Visuals`; override `visuals.hyperlink_color = p.accent`. |
| Nav item sidebar 204×40 r8 | `let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());` area aktif 40 px di tengah; paint bg `accent_tint` jika aktif; ikon 17 px + teks 13 Medium/Semi Bold | Aktif: ikon+teks `p.accent`; nonaktif: ikon `p.text_secondary`, teks `p.text_primary`. Seluruh baris 48 px clickable. |
| Storage widget | `fn storage_widget(ui, p, info: &StorageInfo)` | Divider `painter.hline`; tile 32×32 `Frame` + gambar folder; track progress: `painter.rect_filled(rect, CornerRadius::same(2), p.track)` + fill `rect.with_max_x(rect.left() + rect.width() * frac)` warna `p.accent`. Lihat §9.1 untuk sumber data. |
| Footer user | `ui.with_layout(Layout::bottom_up(Align::LEFT), ...)` atau `ui.allocate_ui_at_rect` di dasar panel | Avatar: `painter.circle_filled(center, 17.0, p.avatar_bg)` + teks `R` 15 Bold; teks `Pengguna` 12 Semi Bold, `Versi desktop` 10 Regular; gear di kanan. |
| Theme switch 112×36 r9 | `fn theme_switch(ui, p, &mut theme) -> Response` | `allocate_exact_size(112×36, Sense::click())`; paint track `p.theme_track` + border; dua area 52×28 di inset 4 px; pill aktif (Light: kiri putih; Dark: kanan merah); glyph `☼`/`◐` digambar vektor atau teks. Klik x < tengah → Light, x ≥ tengah → Dark. |
| PageHeader, SectionHeader | helper `page_header`, `section_header` | `SectionHeader` = `ui.horizontal` judul kiri + link kanan (`ui.with_layout(Layout::right_to_left(Align::Center), ...)`). |
| Tool card 270×94 / 267×104 | `fn tool_card(ui, p, tool, size) -> Response` | `allocate_exact_size` + paint; tile 42×42 (01) / 40×40 (02) r10 `p.surface_alt`/`p.accent_tint`; ikon vektor 17–20 px aksen; judul 13 Semi Bold; desc 10 Regular; panah `↗` kanan bawah (01). Grid: `ui.horizontal_wrapped` atau baris `ui.columns`/`ui.horizontal` dengan lebar kartu dihitung. |
| Dropzone 1136×(180–220) r12 | `fn drop_zone(ui, p, cfg) -> DropResponse` | `Frame` + `allocate_exact_size`; deteksi `ctx.input(\|i\| !i.raw.hovered_files.is_empty())` → gaya drag-over (border aksen, bg `accent_tint`); `ctx.input(\|i\| i.raw.dropped_files.clone())` → ambil `path` dan validasi ekstensi. Tile 48×48 r12, judul 19 Semi Bold, desc 12, tombol 136×38, helper 10. |
| Empty state card 1136×200 r10 | `Frame` + `ui.vertical_centered` / posisi relatif | Judul 15 Medium `p.text_secondary`; helper 11 Regular `p.text_muted`; padding kiri 30, atas 70. |
| Export bar 920/1090×58 r10 | `fn export_bar(ui, p, export_dir: &mut Option<PathBuf>, width: f32) -> bool` | `Frame` fill `p.export_bar`, stroke `p.border_export`, r10; isi horizontal: tile 32×32 (`p.export_tile`) + kolom label/nilai + helper + tombol `Pilih folder` di kanan (`ui.with_layout(right_to_left)`). Nilai: `export_dir.as_ref().map(short_path).unwrap_or("Sama dengan file sumber")`; `on_hover_text(full_path)`. Klik → `rfd::FileDialog::new().set_directory(start).pick_folder()`. |
| Option card (04, 05) | `fn option_card(ui, p, selected, title, desc1, desc2, size) -> Response` | 05 terpilih: fill `p.accent`, stroke `p.border_selected`, radius 12, judul `on_accent`, desc `on_selected_soft`/`on_selected_muted`; tidak terpilih: fill `p.surface`, stroke `p.border`, r10. 04: tambahkan indikator terpilih (border aksen 2 px atau latar `accent_tint`) karena Figma tidak menggambarnya. |
| Text field 220/330×40 r7 | `Frame` r7 fill `p.surface_alt` stroke `p.border_field` + `TextEdit::singleline(...).frame(false)` | Label 10 Medium `p.text_secondary` di atas; font 11 Regular; fokus: border aksen; error: border `p.accent` + teks error 10 px. |
| Filter tabs (02, 08) / Editor toolbar tabs (06) | `fn text_tabs(ui, p, &mut selected, items: &[&str], tab_width: f32) -> Response` | Tiap tab `allocate_exact_size(vec2(tab_width, 36), Sense::click())` + teks 11 (aktif Semi Bold `p.accent`, nonaktif Medium `p.text_secondary`); hover: teks `p.text_primary`. Toolbar 06 dibungkus `Frame` 1136×54 r8. |
| Panel halaman editor 176×500 r8 | `Frame` + `ScrollArea::vertical()` | Label `HALAMAN` 10 Bold; tiap thumbnail 94×112 r4: jika PDF dimuat → `ui.add(Image::new((tex.id(), vec2(94.0, 112.0))))`; jika belum → placeholder 5 garis (`painter.hline` 2 px `p.border`) + nomor 9 Medium. Klik → pilih halaman; border aksen untuk halaman aktif. |
| Kanvas editor 940×500 r8 | `Frame` fill `p.editor_canvas` + `ui.allocate_rect`/`ScrollArea` | Kertas: gambar halaman PDF asli dari `render::render_pages(&path, scale)` → `DynamicImage::to_rgba8()` → `ColorImage::from_rgba_unmultiplied([w, h], rgba.as_raw())` → `ctx.load_texture(format!("pdfpage-{path_hash}-{page}"), ci, TextureOptions::LINEAR)`; simpan cache `Vec<TextureHandle>` + path + skala. Gambar dengan `painter.image(tex.id(), paper_rect, uv_full, Color32::WHITE)`; jaga rasio asli halaman; clip ke kanvas (`painter.with_clip_rect(canvas_rect)`). Placeholder `Pratinjau dokumen` jika belum ada file. |
| Tabel recent 1136×490 r10 | `Frame` + `ScrollArea::vertical()` + baris custom | Header 10 Bold; baris pitch 90 px (08) / 49 px (01); divider `painter.hline` 1 px `p.border`; badge 34×34/38 r7; nama 12 Medium; meta & waktu 10 Regular; hover baris bg `surface_alt`. |
| Kartu konversi 550×460 r10 | `Frame` + `conversion_row` custom | Baris pitch 78 px, tile 42×42 r8, label 12 Medium, panah `→` kanan; hover bg `surface_alt`; klik memicu alur konversi. |
| Settings nav 250×500 + konten 866×500 | Dua `Frame` dalam `ui.horizontal_top` | Item nav 226×40 r7; aktif `accent_tint` + teks aksen; konten: `settings_row(ui, p, label, value, helper, &mut bool)` dengan toggle di kanan; divider 800 px `painter.hline`. |
| Toggle 58×28 r14, knob 20×20 | `fn toggle_switch(ui, p, &mut bool) -> Response` | `allocate_exact_size(58×28, Sense::click())`; track fill `p.toggle_off` + stroke `p.border`; knob `painter.circle_filled(center, 10.0, if on { p.accent } else { knob_off })`; posisi knob kiri x=+15, kanan x=+43; animasi opsional `ctx.animate_bool`. |
| Hero Tentang + logo 88×88 r20 | `Frame` + `Image::new((logo_tex.id(), vec2(88.0, 88.0)))` | Logo PNG di-embed; tile bg `#d1333d` (tetap merah di Dark). Pill 116×25 r13: `Frame` fill `surface_alt` + radius 13. |
| Info card 550×72 r10 | `Frame` + label 10 Regular + nilai 12 Medium | Grid 2×2: hitung lebar `(available - gap) / 2`, stack vertikal bila sempit. |
| Privacy pill / inline note | `Frame` r16 fill `surface_alt` + titik hijau `painter.circle_filled(center, 3.5, p.success)` + teks 11 Medium | Note 07: teks 11 Medium `p.success` tanpa frame. |
| Badge `PDF`/`DOC` | `fn badge(ui, p, text, is_pdf, size)` | 34×34 (01) / 34×38 (08) r7; PDF: bg `accent_tint`, teks aksen 9 Bold; DOC: bg `#f0f2f5`/`#111317`, teks `text_secondary`. |
| Dialog / modal (belum didesain) | `egui::Modal::new(Id::new("confirm")).show(ctx, \|ui\| ...)` atau `egui::Window::new(...).collapsible(false).resizable(false)` | Untuk konfirmasi overwrite, hasil, error detail; mengikuti `Palette` yang sama (frame fill `surface`, stroke `border`, r10). |
| Dropdown (belum didesain) | `egui::ComboBox::from_id_salt(...)` | Untuk bahasa, folder default, pilihan lain di Pengaturan. |
| Tooltip | `response.on_hover_text("...")` | Path lengkap folder, arti ikon, shortcut. |
| Progress / spinner (belum didesain) | `egui::Spinner::new()` / `ProgressBar::new(frac).animate(true)` | Ditampilkan di tombol primer/status bar saat job berjalan; tombol primer disabled. |
| Drag & drop file | `ctx.input(\|i\| i.raw.dropped_files.clone())`, `i.raw.hovered_files` | `DroppedFile { path: Option<PathBuf>, .. }`; validasi ekstensi sebelum masuk antrean. |
| Shortcut `Ctrl+K` | `ctx.input(\|i\| i.modifiers.ctrl && i.key_pressed(Key::K))` | Fokus ke search; `Esc` menghapus fokus. |

### 10.4 Strategi ukuran jendela & layout responsif

Desain 1440×900 tidak bisa dipakai begitu saja karena jendela saat ini **1120×780, min 900×600**. Tiga opsi:

| Opsi | Deskripsi | Kelebihan | Kekurangan |
|---|---|---|---|
| A. Responsif penuh (rekomendasi) | Sidebar 232 px tetap; top bar 72 px; konten `min(available, 1136)` dengan padding kiri/kanan 36–38 px; grid kartu dihitung dari lebar tersedia; body di `ScrollArea`; export bar + tombol primer di `TopBottomPanel::bottom` (sticky) | Berfungsi di 900×600 sampai 1440×900+; sesuai aplikasi desktop nyata | Perlu aturan wrap/kolom; beberapa proporsi kartu berubah dari desain |
| B. Perbesar jendela | Ubah `main.rs` ke 1440×900 (min 1180×760), konten tetap seperti desain, scroll bila kecil | Paling dekat dengan desain | Mengubah `main.rs`; di layar 1366×768 atau scaling 125% jendela tidak muat |
| C. Skala global | Layout desain 1440×900 lalu skala seluruh UI dengan `scale = (w - 232 - 76) / 1136` | Proporsi identik | Teks bisa < 9 px pada 900 px; tidak lazim di egui; blur bila diskalakan |

**Aturan responsif yang disarankan (Opsi A):**

- Lebar konten efektif `cw = ui.available_width() - 2 * 36`, dibatasi maksimum `1136.0`. Pada 1440: `1440 - 232 - 72 = 1136` → pas. Pada 1120: `1120 - 232 - 72 = 816` → konten 816. Pada 900: `900 - 232 - 72 = 596` → konten 596.
- Grid 4 kolom: `cols = if cw >= 1040 { 4 } else if cw >= 780 { 3 } else if cw >= 520 { 2 } else { 1 }`; lebar kartu = `(cw - gap * (cols - 1)) / cols`; tinggi kartu tetap (94/104) dan teks deskripsi memakai `truncate`/wrap maksimal 2 baris.
- Kartu kompresi (3 × 350) dan kartu konversi (2 × 550): jika `cw < 1100` susun vertikal atau 2+1; kartu konversi menjadi 1 kolom bila `cw < 1100`.
- Toolbar editor: panel halaman 176 px tetap; kanvas mengambil sisa lebar (`cw - 176 - 20`); tinggi kanvas mengikuti tinggi tersedia (min 320, target 500) dan kertas PDF di-fit ke dalam kanvas.
- Export bar: lebar `min(cw - 200, 1090)` di halaman dengan tombol primer; pada lebar sempit tombol primer turun ke baris bawah sendiri. Helper `Bisa diubah khusus untuk ekspor ini` disembunyikan bila lebar bar < 760 px.
- Baris input 04: dua input 220 + 330 + gap 30 = 580; jika `cw < 600` susun vertikal.
- Tabel recent: kolom waktu boleh disembunyikan atau turun ke bawah nama file bila `cw < 620`.
- Font tidak diperkecil; ukuran minimum 9 px dipertahankan.

### 10.5 Pemetaan per halaman

| Halaman | Komponen utama di egui | Catatan khusus |
|---|---|---|
| 01 Dashboard | `page_header`; `Frame` import panel (drag-drop + tombol `Pilih PDF` → `rfd::FileDialog::add_filter("PDF", &["pdf"])`); `section_header`; grid `tool_card` 8 item; daftar `recent_row`; footer `Label` 9 px | Klik `Pilih PDF` sebaiknya membuka file lalu menawarkan/mengarahkan ke tool (desain tidak mendefinisikan); recent list butuh data riwayat (belum ada backend) → tampilkan kosong/“Belum ada riwayat” bila belum ada. |
| 02 Semua alat | `page_header`; `Frame` filter bar + `text_tabs`; grid `tool_card` untuk tool yang lolos filter | Kategori Figma (`Semua`, `Organisasi`, `Optimasi`, `Konversi`, `Edit & keamanan`) harus dipetakan ke 32 tool backend; lihat §11. |
| 03 Gabung PDF | `page_header`; `drop_zone` multi-file; `section_header` + counter; empty state / daftar file; `export_bar`; `primary_button` | Daftar file terisi belum didesain: buat baris custom (badge PDF, nama, ukuran via `pdf_ops::human_size`, tombol ↑/↓/×). Tombol aktif hanya jika ≥ 2 file. Backend `pdf_ops::merge_pdfs`. |
| 04 Pisah PDF | `page_header`; `drop_zone` single-file; `option_card` ×2 (Rentang/Setiap halaman); `text_field` ×2; `export_bar`; `primary_button` | Indikator pilihan metode harus ditambahkan; `Nama file keluaran` belum didukung `split_pdf` (lihat §11). Backend `pdf_ops::split_pdf` + `SplitMode`. |
| 05 Kompres PDF | `page_header`; `drop_zone`; `option_card` ×3; `export_bar`; `primary_button` | Pilihan tingkat belum ada di backend (`compress_pdf` lossless tunggal). Sementara UI bisa menampilkan 3 kartu dengan Ringan/Seimbang/Kuat memetakan ke perilaku yang sama, atau satu opsi; keputusan di §14. |
| 06 PDF Editor | `page_header`; `Frame` toolbar + `text_tabs` 6 mode; panel halaman + thumbnail texture; kanvas + kertas texture; `export_bar`; `primary_button` | Backend hanya `render::render_pages` (preview) + `pdf_ops::add_text`/`sign_pdf`; belum ada editor visual interaktif. Implementasi awal: preview nyata + thumbnail + mode yang memetakan ke tool teks/tanda tangan atau menampilkan “belum tersedia”. |
| 07 Konversi dokumen | `page_header`; dua `Frame` kartu + `conversion_row` ×8; `export_bar` lebar penuh; catatan hijau | Tiap baris memanggil tool backend yang sesuai: PDF→Word `convert::pdf_to_word`/`pdf_ops` (cek audit §8), PDF→Excel, PDF→JPG `render::pdf_to_jpg` (PNG belum ada), PDF→PPT, Word/Excel/PPT→PDF `convert::office_to_pdf` (butuh LibreOffice), Gambar→PDF `create::images_to_pdf`. |
| 08 File terbaru | `page_header`; `text_tabs`; `Frame` tabel + baris custom; footer | Butuh sumber data riwayat lokal (belum ada). Bila kosong tampilkan empty state yang konsisten (belum didesain). |
| 09 Pengaturan | `page_header`; `Frame` nav settings + item; `Frame` konten + `settings_row` + `toggle_switch`; `primary_button` | Preferensi belum punya penyimpanan; panel selain `Umum` belum didesain → tampilkan placeholder “Segera hadir” atau hanya tab Umum. Beberapa preferensi belum didukung backend. |
| 10 Tentang | `page_header`; hero `Frame` + logo texture + pill; grid info card 2×2; footer | Statis. Versi `1.0.0` dari `CARGO_PKG_VERSION`; `Mesin PDF: PDFium`; `Platform: Windows desktop`; `Pemrosesan: Lokal di perangkat`. |

### 10.6 Penanganan pekerjaan berat (sinkron → background)

Backend saat ini dipanggil sinkron di UI thread (`run_tool` → `execute`). Agar spinner/disabled state yang diusulkan di §8.1 berfungsi dan UI tidak membeku saat OCR/render/konversi:

- Pola minimal: `std::thread::spawn(move || { let res = ...; tx.send(res); ctx.request_repaint(); })`, `App` menyimpan `Option<Receiver<Result<String, String>>>`, dan di `update()` memeriksa `try_recv()`.
- `JobState` → `Running`: tombol primer disabled + `Spinner`; `Success(msg)`: panel/toast hijau; `Error(msg)`: panel/toast merah dengan pesan Indonesia dari backend (sudah siap tampil).
- Pembatalan (opsional, tidak ada di desain): `Arc<AtomicBool>` yang dicek di loop berat; minimal cukup menonaktifkan tombol selama berjalan.
- Ini menyentuh `app.rs` pada tahap implementasi, bukan sekarang.

---

## 11. Kesenjangan desain vs backend & aplikasi saat ini

Sumber pembanding: `FRONTEND_AUDIT.md` §8–§13 dan `src/app.rs` (32 tool dalam 6 grup: Organize PDF, Optimize PDF, Convert to PDF, Convert from PDF, Edit PDF, Additional Tools).

### 11.1 Tool yang tampil di desain → fungsi backend

| Tool di desain | Muncul di halaman | Fungsi backend | Status & catatan |
|---|---|---|---|
| Gabung PDF | 01, 02, 03 | `pdf_ops::merge_pdfs` | ✅ Sesuai; output `<stem>_gabungan.pdf`; butuh ≥ 2 file. Desain hanya menampilkan state kosong. |
| Pisah PDF | 01, 02, 04 | `pdf_ops::split_pdf` + `SplitMode::{Ranges, EachPage}` | ✅ Sebagian; input `Nama file keluaran` (prefix) belum ada di backend; `SplitMode::EveryN` tidak ada di desain; opsi terpilih belum digambar. |
| Kompres PDF | 01, 02, 05 | `pdf_ops::compress_pdf` | ⚠️ Backend hanya lossless satu mode; desain menjanjikan Ringan/Seimbang/Kuat (implisit lossy untuk Kuat). |
| Putar PDF / Putar halaman | 01, 02 | `pdf_ops::rotate_pdf` | ✅ Ada; kontrol halaman & sudut (90/180/270) belum didesain. |
| PDF ke Word | 01, 02, 07 | `convert::pdf_to_docx` | ⚠️ Teks saja; tanpa gambar/tabel/tata letak. |
| PDF ke Excel | 02, 07 | `convert::pdf_to_xlsx` | ⚠️ Teks saja; semua di kolom A. |
| PDF ke JPG / JPG / PNG | 02, 07 | `render::pdf_to_jpg` | ⚠️ Hanya JPG; **PDF→PNG belum ada**; DPI/kualitas/grayscale belum didesain. |
| PowerPoint (.pptx) (PDF→PPT) | 07 | `convert::pdf_to_pptx` | ⚠️ Teks saja; tidak muncul di grid 12 tool halaman 02. |
| Watermark / Tanda air | 01, 02 | `pdf_ops::add_watermark` | ✅ Ada; parameter teks, ukuran, warna, opacity, sudut, halaman belum didesain. |
| Nomor halaman | 01, 02 | `pdf_ops::add_page_numbers` | ✅ Ada; parameter posisi (4), format (4), mulai, ukuran belum didesain. |
| Tanda tangan | 01, 02, 06 | `pdf_ops::sign_pdf` | ⚠️ Visual saja (bukan PKI); parameter gambar/lebar/halaman/nama belum didesain; di 06 hanya tab toolbar. |
| OCR PDF | 02 | `render::ocr_pdf` | 🧩 Butuh Tesseract; pilihan bahasa (`eng`/`ind`/`eng+ind`) belum didesain. |
| Proteksi PDF | 02 | `pdf_ops::protect_pdf` | ✅ Ada; field password belum didesain; backend RC4 128-bit. |
| Word / Excel / PowerPoint ke PDF | 07 | `convert::office_to_pdf` | 🧩 Butuh LibreOffice (fallback teks untuk format OOXML); output `<stem>.pdf` di folder input. |
| Gambar ke PDF | 07 | `create::images_to_pdf(fit_a4=false)` | ✅ Ada; desain tidak membedakan JPG to PDF vs Scan to PDF (`fit_a4=true, margin=24, grayscale`). |

Total tool unik yang punya representasi visual di Figma: **17 dari 32**. Sisanya (15 tool) belum punya halaman/ kartu desain:

| Tool backend (belum di desain) | Fungsi | Kemungkinan penempatan di UI baru |
|---|---|---|
| Remove Pages | `pdf_ops::remove_pages` | Grup Organisasi; varian halaman dari Pisah/Editor |
| Extract Pages | `pdf_ops::extract_pages` | Grup Organisasi |
| Organize PDF | `pdf_ops::organize_pdf` | Grup Organisasi; idealnya grid thumbnail dari `render::render_pages` |
| Scan to PDF | `create::images_to_pdf(fit_a4=true, margin=24, grayscale)` | Varian "Gambar ke PDF" atau kartu sendiri |
| Repair PDF | `pdf_ops::repair_pdf` | Grup Optimasi |
| HTML to PDF | `convert::html_to_pdf` | Grup Konversi ke PDF (butuh Edge/Chrome) |
| PDF to PDF/A | `pdf_ops::pdf_to_pdfa` | Grup Konversi dari PDF (best-effort, belum lolos veraPDF) |
| Edit PDF (tambah teks) | `pdf_ops::add_text` | Bisa menjadi aksi mode `Teks` di PDF Editor |
| Crop PDF | `pdf_ops::crop_pdf` | Grup Edit (berbasis angka) |
| Unlock PDF | `pdf_ops::unlock_pdf` | Grup Edit & keamanan (butuh field password) |
| Compare PDF | `pdf_ops::compare_pdfs` | Grup Tambahan (laporan teks) |
| Redact PDF | `render::redact_pdf` | Grup Edit & keamanan (koordinat area) |
| Create PDF Forms | `create::create_form_pdf` | Grup Tambahan |
| Validate PDF | `pdf_ops::validate_pdf` | Grup Tambahan (laporan teks) |
| Translate PDF | `convert::translate_pdf` | Grup Tambahan (Argos lokal) |

**Implikasi:** desain halaman 02 ("Semua alat") dan 07 ("Konversi dokumen") tidak cukup untuk menampung 32 tool backend. Perlu keputusan: (a) pertahankan 32 tool dan tambahkan kartu/halaman untuk 15 tool tersebut dengan pola visual yang sama, atau (b) tahap pertama hanya mengekspos 12–17 tool yang didesain dan sisanya diarsipkan/di halaman "Alat lainnya". Opsi (a) lebih setia pada prinsip "jangan menghapus fungsi yang sudah berfungsi"; opsi (b) lebih setia pada desain. Rekomendasi: (a) dengan tetap memakai 12 kartu unggulan di halaman 02 dan menambahkan bagian "Alat lainnya" atau tab kategori `Tambahan`.

### 11.2 Fitur desain yang belum punya backend/data source

| Fitur di desain | Halaman | Kondisi backend saat ini | Rekomendasi |
|---|---|---|---|
| PDF Editor visual (Teks/Sorot/Gambar/Bentuk/Tanda tangan, pilih halaman, simpan edit) | 06 | Hanya `render::render_pages` (preview), `pdf_ops::add_text`, `pdf_ops::sign_pdf`; tidak ada model anotasi/overlay interaktif | Tahap awal: preview halaman nyata + thumbnail; mode `Teks`/`Tanda tangan` memakai form parameter yang sudah ada; mode lain ditandai belum tersedia atau diarahkan ke tool terkait |
| Tingkat kompresi Ringan/Seimbang/Kuat | 05 | `compress_pdf` lossless tunggal | Sementara petakan ketiganya ke `compress_pdf` (hasil sama) atau tampilkan satu opsi; bila ingin beda nyata perlu backend baru (mis. rasterisasi/DPI via PDFium) |
| Nama file keluaran kustom di Pisah | 04 | `split_pdf` memakai `{stem}_bagian{n}` / `{stem}_hal{n}` | Opsi cepat: rename file setelah split di wrapper UI; opsi bersih: tambah parameter prefix di backend (mengubah `pdf_ops.rs` — perlu persetujuan) |
| Riwayat file terbaru & Favorit | 01, 08 | Tidak ada penyimpanan riwayat/favorit; tidak ada fitur favorit | Tambah penyimpanan lokal sederhana (mis. file JSON/teks di `%APPDATA%\\PDF Studio\\`) tanpa crate baru (format manual) atau dengan `serde` bila disetujui; catat saat file dibuka/diproses |
| Pengaturan persisten (bahasa, folder default, aksi selesai, konfirmasi overwrite, tema) | 09 | Tidak ada config/persistensi; tema belum ada; bahasa hanya Indonesia; output dir diisi per tool; tidak ada buka folder otomatis; overwrite langsung menimpa | Simpan preferensi ke file lokal; terapkan: folder default → nilai awal `export_dir`; konfirmasi overwrite → dialog egui sebelum `save_doc`; tema → `ThemeMode`; bahasa/aksi selesai → tampilkan sebagai pilihan dengan efek terbatas atau tandai belum tersedia |
| Widget Storage 34% | semua | Tidak ada API penggunaan penyimpanan | Hitung dari riwayat/folder yang diketahui, atau tampilkan "—"/0%; jangan hardcode 34% |
| Search global `Ctrl K` | semua | Tidak ada pencarian | Implementasi di UI: filter daftar tool (dan riwayat bila ada) berdasarkan judul/deskripsi; hasil ditampilkan sebagai halaman/popup hasil (belum didesain) |
| Pemilihan folder per-ekspor | 03–07 | `rfd` sudah ada; `App::out_dir`/`out_path` sudah mendukung folder kustom per tool | Tambah `export_dir: Option<PathBuf>` global per job; tombol `Pilih folder` → `rfd::FileDialog::pick_folder()` |
| Notifikasi hasil/error, loading, progress, batal | semua | `Result<String, String>` sinkron di UI thread; hasil saat ini ditampilkan di kotak hasil | Background thread + channel + `Spinner`/toast/panel status; pesan backend sudah berbahasa Indonesia |
| Ikon & logo | semua | Tidak ada aset ikon/font di repo; `About logo.svg` hanya di folder deployed | Embed logo PNG + ikon vektor yang digambar dengan `Painter`; salin logo dari `About logo.svg` yang sudah dirender ke PNG |
| Font Inter | semua | Tidak ada file font di repo; `Cargo.lock` hanya memuat font default egui | Bundle 4 file TTF Inter (OFL) di `assets/fonts/` + daftarkan di `FontDefinitions`; jika tidak, fallback default egui |
| Ukuran jendela 1440×900 | semua | `main.rs`: 1120×780, min 900×600 | Terapkan layout responsif (§10.4); bila ingin default 1440×900 ubah `main.rs` (perlu persetujuan) |
| Overwrite file | semua | `save_doc` dan tool lain langsung menimpa file yang ada | Dialog konfirmasi egui bila preferensi `Konfirmasi sebelum menimpa file` aktif (default ON di desain) |
| PDF ke PNG | 07 | Hanya `render::pdf_to_jpg` | Label desain `JPG / PNG` bisa dipertahankan dengan output JPG dulu, atau tambah ekspor PNG di backend |

### 11.3 Perbedaan label/penamaan yang perlu diselaraskan

| Desain | Backend / kode saat ini | Catatan |
|---|---|---|
| `Gabung PDF`, `Pisah PDF`, `Kompres PDF`, `Putar PDF`, `Watermark`, `Nomor halaman`, `Tanda tangan`, `OCR PDF`, `Proteksi PDF`, `PDF ke Word`, `PDF ke Excel`, `PDF ke JPG` | `Merge PDF`, `Split PDF`, `Compress PDF`, `Rotate PDF`, `Add Watermark`, `Add Page Numbers`, `Sign PDF`, `OCR PDF`, `Protect PDF`, `PDF to Word`, `PDF to Excel`, `PDF to JPG` | Desain memakai bahasa Indonesia; `Tool::title()` masih Inggris → perlu judul Indonesia di UI baru (bisa ditambah metode `title_id()` tanpa menghapus yang lama) |
| `Konversi PDF` (breadcrumb 07) | H1 `Konversi dokumen` | Pilih satu; rekomendasi ikuti H1 `Konversi dokumen` |
| `Edit PDF` | `PDF Editor` (06) | Backend `EditPdf` hanya `add_text` |
| `Gambar ke PDF` | `JpgToPdf` / `ScanToPdf` | Perlu pemetaan eksplisit |
| `PowerPoint (.pptx)` di kartu PDF→ | `PdfToPpt` | Konsisten dengan backend |
| 6 grup backend berbahasa Inggris | 5 tab kategori desain: Semua, Organisasi, Optimasi, Konversi, Edit & keamanan | Petakan: Organize PDF + sebagian Edit → Organisasi; Optimize PDF → Optimasi; Convert to/from PDF → Konversi; Edit PDF + Additional → Edit & keamanan/Tambahan |

---

## 12. Catatan bagian yang tidak terbaca, tidak didesain, dan keanehan desain

### 12.1 Keterbatasan pembacaan via Figma MCP

- **Figma Variables tidak terbaca.** `get_variable_defs` mengembalikan error "You currently have nothing selected. You need to select a layer first before using this tool." Karena itu tidak diketahui apakah file memiliki koleksi Variables/Modes; seluruh token di §5 diturunkan dari nilai literal kelas Tailwind di `get_design_context` dan diverifikasi sampling piksel PNG. Bila file Figma memiliki Variables, nilainya bisa berbeda dari tabel ini.
- **Tidak ada komponen/variant yang terdeteksi.** Frame berupa kumpulan `div`/`p`/SVG dengan `data-name` deskriptif; tidak ditemukan layer `COMPONENT`/`INSTANCE`. "Komponen reusable" di §8 adalah pola visual berulang, bukan komponen Figma terverifikasi.
- **`get_design_context` mengembalikan JSX+Tailwind**, bukan file sumber; sebagian koordinat anak relatif terhadap parent (mis. isi export bar, settings content, toolbar, panel import). Koordinat absolut di dokumen ini dihitung dari parent + offset; bila ragu, angka yang dipakai adalah angka relatif yang eksplisit disebut.
- **Ikon berupa glyph teks** (`⌂ ▦ ◷ ☆ ⌕ ? ☼ ◐ ⚙ ↑ → ↗ + ⇅ ↓ ↻ W X P # ✎ ▧ ◩ ⌑ ◉`). Bentuk pastinya bergantung pada font fallback saat Figma merender; tidak ada nama ikon resmi. Hanya logo dan folder yang berupa aset SVG.
- **Aset SVG tidak disimpan lokal.** `download_assets` mengembalikan URL sementara (berlaku ±7 hari) untuk PNG frame dan SVG logo/folder; yang diunduh ke `design_reference/` hanya PNG 1440×900 per frame. Untuk implementasi, logo tersedia di folder deployed (`About logo.svg`) dan dapat dirender ulang dari Figma selama sesi/URL masih berlaku.
- **Warna Dark yang sangat dekat.** Beberapa teks primer Dark memakai `#e8ecf1` (131×), `#f0f2f7` (20×), `#edf0f5` (20×), `#ebeef4` (10×); teks sekunder/muted Dark memakai `#adb2bd`, `#a6adb8`, `#7d8591`. Semua terbaca, tetapi sulit dipastikan apakah perbedaan ini disengaja atau hasil konversi. Dokumen ini memetakannya ke token semantik di §5.1.
- **Beberapa nilai hasil sampling piksel berbeda dari kelas Tailwind** karena antialiasing/overlap (mis. piksel di area teks/ikon); nilai kelas di `get_design_context` yang diutamakan.

### 12.2 Bagian yang tidak didesain sama sekali

| Kategori | Yang tidak ada di 20 frame |
|---|---|
| State interaksi | hover, pressed, focus (keyboard), disabled, error, loading/spinner, progress, drag-over dropzone, selected untuk kartu opsi 04, hover/selected thumbnail editor |
| Dialog & overlay | dialog pilih file/folder kustom, dialog konfirmasi overwrite, modal hasil/error, menu konteks `···` pada recent, dropdown, popover, tooltip, toast/snackbar |
| State data | daftar file terisi di Gabung (03), file terpilih di dropzone 03–06, hasil proses, error validasi input, halaman PDF nyata di editor, dokumen terbuka di editor |
| Halaman | hasil pencarian `Ctrl K`, Favorit (sidebar), sub-tab Pengaturan selain `Umum` (Tampilan, Pemrosesan PDF, Penyimpanan, Privasi, Tentang), isi tab kategori selain `Semua` di halaman 02, isi tab `Pernah diproses`/`Favorit` di halaman 08 |
| Form tool | Parameter lanjutan untuk Putar (sudut/halaman), Watermark (teks/ukuran/warna/opacity/sudut), Nomor halaman (posisi/format/mulai/ukuran), OCR (bahasa), Proteksi/Unlock (password), Tanda tangan (gambar/lebar/halaman/nama), PDF→JPG (DPI/kualitas/grayscale), Split setiap N halaman |
| Halaman tool untuk 15 tool backend | Remove Pages, Extract Pages, Organize PDF, Scan to PDF (terpisah), Repair PDF, HTML to PDF, PDF to PDF/A, Edit PDF, Crop PDF, Unlock PDF, Compare PDF, Redact PDF, Create PDF Forms, Validate PDF, Translate PDF |
| Responsif | Tidak ada frame ukuran lain (tablet/mobile/small window); semua 1440×900 |
| Aksesibilitas | Tidak ada kontras/focus order/aria yang bisa dibaca; tidak ada state keyboard |

### 12.3 Keanehan & inkonsistensi desain

| # | Temuan | Halaman | Dampak / saran |
|---|---|---|---|
| 1 | Baris recent ke-3 `Panduan_Pengguna.pdf` berbadge `DOC` (bg `#f0f2f5`) di Light, padahal ekstensi `.pdf` dan meta `PDF · 1,2 MB`; di halaman 08 file yang sama berbadge `PDF` | 01 vs 08 | Data dummy; di implementasi badge mengikuti ekstensi nyata (`PDF` untuk `.pdf`) |
| 2 | Toggle `Folder keluaran` OFF padahal nilai `Sama dengan file sumber` ditampilkan; `Bahasa aplikasi` (nilai `Indonesia`) dan `Saat selesai memproses` (nilai `Tampilkan lokasi file`) juga memakai toggle on/off | 09 | Secara semantik lebih tepat dropdown/segmented control, atau toggle berarti "pakai default vs kustom"; desain tidak konsisten. Perlu keputusan implementasi |
| 3 | Divider di y=644 berada **di antara** label `Tema aplikasi` (y=638) dan deskripsinya (y=662) | 09 | Visual janggal; di implementasi pindahkan divider ke atas baris atau hapus |
| 4 | Helper `Lokasi ini menjadi default...` (y=473–487) sangat dekat/menabrak divider y=480 | 09 | Beri jarak vertikal tambahan |
| 5 | Export bar halaman 07 lebar 1090 (x=269..1359) sedangkan kartu konversi berakhir di x=1399 | 07 | Samakan lebar dengan konten (1136) atau dua kartu |
| 6 | Breadcrumb `07 — Konversi PDF` vs H1 `Konversi dokumen` | 07 | Samakan penamaan |
| 7 | Kartu kompresi terpilih radius 12, tidak terpilih radius 10 | 05 | Seragamkan radius (mis. 10 semua) atau pertahankan sebagai aksen |
| 8 | Kartu opsi 04 (`Rentang halaman`/`Setiap halaman`) tidak punya indikator terpilih | 04 | Tambahkan state terpilih (border aksen / tint) |
| 9 | Tombol primer tampak aktif walau 0 file dipilih (03, 04, 05, 06) | 03–06 | Terapkan disabled state sampai input valid |
| 10 | Toggle ON tidak mengubah warna track, hanya knob merah | 09 | Boleh dipertahankan; pastikan kontras cukup dan konsisten Light/Dark |
| 11 | Pill tema aktif Dark berwarna merah dengan ikon `◐` gelap `#1b1d22`; Light pill putih dengan ikon `☼` gelap | semua | Perhatikan kontras; di egui gambar pill + ikon secara manual |
| 12 | Halaman 09 dan 10 tidak menyorot item sidebar apa pun | 09, 10 | Bisa jadi disengaja; atau sorot `Pengaturan`/`Tentang` bila item ditambahkan ke sidebar |
| 13 | Sidebar punya item `Favorit` tetapi tidak ada frame halamannya | semua | Buat halaman Favorit (bisa memakai pola tabel 08) atau tampilkan empty state |
| 14 | 12 tool di halaman 02 vs 32 tool backend; 8 tool di Dashboard | 01, 02 | Lihat §11.1; perlu keputusan cakupan |
| 15 | `PDF ke PowerPoint` hanya muncul di halaman 07, tidak di grid 12 tool 02 | 02 vs 07 | Konsistenkan daftar tool unggulan |
| 16 | `JPG / PNG` di 07, backend hanya PDF→JPG | 07 | Lihat §11.2 |
| 17 | Tombol `Simpan perubahan` 186×38 (x=1219) berbeda dari tombol primer lain 176×38 (x=1229) | 06 | Samakan lebar 176 atau pertahankan karena label lebih panjang |
| 18 | `get_design_context` tidak menunjukkan layer `COMPONENT`; nama layer bercampur Inggris (`Import PDF panel`, `Setting switch`) dan teks Indonesia | semua | Tidak masalah untuk implementasi; hanya catatan struktur file |
| 19 | Tidak ada frame state gelap untuk aset/ikon yang berbeda; beberapa glyph Dark terlihat berbeda dari Light di screenshot | semua | Kemungkinan karena rendering font; gunakan ikon vektor sendiri agar konsisten |
| 20 | Tombol `?` di top bar tidak jelas tujuannya (bantuan? Tentang?) | semua | Usulan: buka halaman Tentang atau panel bantuan singkat |

### 12.4 Asumsi yang dipakai dokumen ini

1. Semua teks UI berbahasa Indonesia sesuai desain; pesan error/sukses dari backend sudah Indonesia.
2. Aplikasi tetap 100% lokal/offline; tidak ada network call; dialog file/folder memakai `rfd` native.
3. Logo dan folder icon adalah aset yang sama di semua halaman (hanya ukuran berbeda).
4. Perbedaan Light/Dark murni palet; tidak ada layout yang berubah antar tema.
5. Ukuran font dalam px desain dipetakan 1:1 ke point egui pada `pixels_per_point = 1.0`; pada DPI Windows 125%/150% egui menskalakan otomatis.

---

## 13. Referensi screenshot

Semua screenshot hasil export Figma (`download_assets`, PNG skala 1, 1440×900) tersimpan di `design_reference/`. Semua sudah diperiksa secara visual.

| No | Halaman | Light | Dark |
|---|---|---|---|
| 01 | Dashboard | [01-dashboard-light.png](design_reference/01-dashboard-light.png) | [01-dashboard-dark.png](design_reference/01-dashboard-dark.png) |
| 02 | Semua Alat | [02-semua-alat-light.png](design_reference/02-semua-alat-light.png) | [02-semua-alat-dark.png](design_reference/02-semua-alat-dark.png) |
| 03 | Gabung PDF | [03-gabung-pdf-light.png](design_reference/03-gabung-pdf-light.png) | [03-gabung-pdf-dark.png](design_reference/03-gabung-pdf-dark.png) |
| 04 | Pisah PDF | [04-pisah-pdf-light.png](design_reference/04-pisah-pdf-light.png) | [04-pisah-pdf-dark.png](design_reference/04-pisah-pdf-dark.png) |
| 05 | Kompres PDF | [05-kompres-pdf-light.png](design_reference/05-kompres-pdf-light.png) | [05-kompres-pdf-dark.png](design_reference/05-kompres-pdf-dark.png) |
| 06 | PDF Editor | [06-pdf-editor-light.png](design_reference/06-pdf-editor-light.png) | [06-pdf-editor-dark.png](design_reference/06-pdf-editor-dark.png) |
| 07 | Konversi dokumen | [07-konversi-pdf-light.png](design_reference/07-konversi-pdf-light.png) | [07-konversi-pdf-dark.png](design_reference/07-konversi-pdf-dark.png) |
| 08 | File terbaru | [08-file-terbaru-light.png](design_reference/08-file-terbaru-light.png) | [08-file-terbaru-dark.png](design_reference/08-file-terbaru-dark.png) |
| 09 | Pengaturan | [09-pengaturan-light.png](design_reference/09-pengaturan-light.png) | [09-pengaturan-dark.png](design_reference/09-pengaturan-dark.png) |
| 10 | Tentang PDF Studio | [10-tentang-light.png](design_reference/10-tentang-light.png) | [10-tentang-dark.png](design_reference/10-tentang-dark.png) |

**Cara memakai referensi saat implementasi:**

- Cocokkan layout dengan frame **Light** terlebih dahulu (warna netral), lalu verifikasi **Dark** dengan tabel token §5.1/§6.
- Jangan menyalin posisi absolut 1:1 ke egui; gunakan angka sebagai ukuran komponen dan ritme spacing, lalu susun dengan layout responsif §10.4.
- Untuk warna yang tampak ambigu di screenshot (karena antialiasing/teks), rujuk nilai di tabel token, bukan sampling piksel screenshot.
- URL aset Figma dari MCP bersifat sementara (kedaluwarsa ±7 hari); file lokal di `design_reference/` adalah acuan permanen.

---

## 14. Keputusan yang dibutuhkan sebelum implementasi

Belum ada kode yang ditulis. Sebelum tahap implementasi dimulai, keputusan berikut memengaruhi struktur UI:

1. **Cakupan tool:** tetap 32 tool backend (tambah kartu/halaman untuk 15 tool yang belum didesain, mis. bagian "Alat lainnya") atau tahap pertama hanya 17 tool yang ada di desain? Rekomendasi: 32 tool dengan pola visual yang sama, 12 unggulan tetap di grid utama.
2. **Ukuran jendela:** tetap 1120×780 (min 900×600) dengan layout responsif (Opsi A), atau ubah `main.rs` ke 1440×900 (Opsi B)? Rekomendasi: Opsi A, tanpa mengubah `main.rs` dulu.
3. **Kompres PDF:** tiga tingkat di desain vs satu mode lossless backend. Rekomendasi sementara: tampilkan tiga kartu tetapi fungsikan sama (atau satu kartu) sampai backend lossy disetujui.
4. **PDF Editor:** tahap pertama berupa preview nyata (`render::render_pages`) + thumbnail + mode `Teks`/`Tanda tangan` yang memetakan ke `add_text`/`sign_pdf`, atau tunda halaman ini? Rekomendasi: preview + form parameter tool yang sudah ada, mode lain ditandai belum tersedia.
5. **Persistensi lokal:** apakah boleh menambah penyimpanan file lokal (riwayat, favorit, pengaturan, tema) di `%APPDATA%\\PDF Studio\\`? Ini menambah kode baru tetapi tidak mengubah framework/backend yang ada.
6. **Font Inter:** boleh menambah 4 file TTF Inter (OFL) di `assets/fonts/` dan memuatnya via `include_bytes!`? Jika tidak, pakai font default egui.
7. **Ikon & logo:** boleh menambah PNG logo + ikon vektor di source (hasil konversi dari `About logo.svg`/Figma)? Ini diperlukan agar EXE tetap mandiri.
8. **Background job:** boleh mengubah alur eksekusi di `app.rs` dari sinkron ke thread + channel agar UI tidak membeku dan state loading bisa diterapkan? (Tidak mengubah kontrak fungsi backend.)
9. **Perubahan backend kecil:** apakah boleh menambah parameter prefix nama file di `split_pdf` dan/atau dukungan PNG di `pdf_to_jpg`? Jika tidak, UI akan memakai perilaku yang ada (rename setelah split / hanya JPG).
10. **Judul tool berbahasa Indonesia:** menambah `title_id()`/`desc_id()` di `Tool` (atau tabel terpisah di UI) tanpa menghapus `title()`/`desc()` yang lama.

---

## 15. Status analisis

- ✅ 20 frame Figma dibaca lewat MCP (`get_design_context`, `get_metadata`, `download_assets`).
- ✅ 20 screenshot referensi 1440×900 tersimpan di `design_reference/`.
- ✅ Token warna Light/Dark, tipografi, spacing, radius, ukuran kontrol, state yang ada/tidak ada terdokumentasi.
- ✅ Analisis layout 10 halaman, widget Storage, export bar/pemilihan folder, komponen reusable, pemetaan ke egui 0.31.1, dan kesenjangan terhadap backend.
- ⛔ Tidak ada perubahan pada `src/`, `Cargo.toml`, `Cargo.lock`, atau backend.
- ➡️ Langkah berikutnya: menunggu keputusan pada §14, lalu implementasi UI native egui secara bertahap (fondasi tema + shell → Dashboard/Semua alat → halaman tool → Konversi/Editor → Pengaturan/Tentang → fitur pendukung seperti riwayat, pencarian, job background).
