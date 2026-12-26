<p align="center">
  <img src="assets/ui/logo.png" alt="PDF Studio" width="96" />
</p>

<h1 align="center">PDF Studio 0.1.0</h1>

<p align="center">
  Aplikasi desktop Windows untuk mengelola, mengonversi, dan mengedit PDF secara lokal — dibangun dengan <b>Rust</b>, <b>egui/eframe</b>, dan <b>PDFium</b>.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/versi-0.1.0%20(Limited%20Beta)-e11d48" alt="Versi 0.1.0 Limited Beta" />
  <img src="https://img.shields.io/badge/platform-Windows%20x64-2563eb" alt="Windows x64" />
  <img src="https://img.shields.io/badge/tes-204%20lulus-16a34a" alt="204 tes lulus" />
  <img src="https://img.shields.io/badge/bahasa-Rust-orange" alt="Rust" />
</p>

---

## 📥 Download

| Paket | Cocok untuk | Unduh |
|---|---|---|
| **Installer (Setup.exe)** | Instal sekali klik (per-user, tanpa admin) | [⬇️ Download `PDF-Studio-0.1.0-Setup.exe`](https://github.com/ramdhanzzzz/pdf-studio/releases/download/v0.1.0/PDF-Studio-0.1.0-Setup.exe) |
| **Portable (ZIP)** | Ekstrak lalu jalankan langsung tanpa instal | [⬇️ Download `PDF-Studio-0.1.0-Windows-x64.zip`](https://github.com/ramdhanzzzz/pdf-studio/releases/download/v0.1.0/PDF-Studio-0.1.0-Windows-x64.zip) |

> Semua rilis tersedia di halaman **[Releases](https://github.com/ramdhanzzzz/pdf-studio/releases)**.
> Cadangan tautan (langsung dari repo): [`dist/PDF-Studio-0.1.0-Setup.exe`](dist/PDF-Studio-0.1.0-Setup.exe) · [`dist/PDF-Studio-0.1.0-Windows-x64.zip`](dist/PDF-Studio-0.1.0-Windows-x64.zip)

### Verifikasi SHA-256

| Artefak | Ukuran | SHA-256 |
|---|---|---|
| `PDF-Studio-0.1.0-Setup.exe` | 13.072.465 byte | `9F64EA392C6137CEA71C14151B4B1BFF41990DEF210D5889EE51E4FAFBA42E36` |
| `PDF-Studio-0.1.0-Windows-x64.zip` | 17.140.774 byte | `40B21927102E1CB3FAD959B227E0476A973B9734FD2C78BC07D30CB990FC8859` |
| `pdf-studio.exe` (di dalam paket) | 35.768.752 byte | `2EF6736233C21D015A8A2E88C82817E5869D9639D3FC90D09440168FD31D9CAE` |
| `pdfium.dll` | 7.904.768 byte | `11D98455FB929224AE006EE7FF4166ACD8E251A76BD258938E8BAF8A4458D710` |

Cek di PowerShell:

```powershell
Get-FileHash .\PDF-Studio-0.1.0-Setup.exe -Algorithm SHA256
```

---

## 📸 Tampilan

### Dashboard (Dark)
<img src="docs/screenshots/dashboard-dark.png" alt="Dashboard PDF Studio mode gelap" width="100%" />

<table>
  <tr>
    <td width="50%">
      <b>Semua Alat (Light)</b><br />
      <img src="docs/screenshots/alltools-light.png" alt="Halaman Semua Alat mode terang" width="100%" />
    </td>
    <td width="50%">
      <b>Editor PDF (Dark)</b><br />
      <img src="docs/screenshots/editor-dark.png" alt="Editor PDF mode gelap" width="100%" />
    </td>
  </tr>
  <tr>
    <td width="50%">
      <b>Editor PDF (Light)</b><br />
      <img src="docs/screenshots/editor-light.png" alt="Editor PDF mode terang" width="100%" />
    </td>
    <td width="50%">
      <b>Alat Gabung PDF (Light)</b><br />
      <img src="docs/screenshots/merge-light.png" alt="Halaman alat Gabung PDF" width="100%" />
    </td>
  </tr>
</table>

Semua screenshot di atas diambil langsung dari aplikasi hasil build (folder [`docs/screenshots`](docs/screenshots)).

---

## ✨ Fitur

### 🗂️ 32 Alat PDF

| Kategori | Alat |
|---|---|
| **Organisasi** | Gabung PDF · Pisah PDF · Hapus Halaman · Ambil Halaman · Atur Urutan Halaman · Scan ke PDF |
| **Optimasi** | Kompres PDF · Perbaiki PDF · OCR PDF |
| **Konversi ke PDF** | JPG ke PDF · Word ke PDF · PowerPoint ke PDF · Excel ke PDF · HTML ke PDF |
| **Konversi dari PDF** | PDF ke JPG · PDF ke Word · PDF ke PowerPoint · PDF ke Excel · PDF ke PDF/A |
| **Edit & Keamanan** | Putar PDF · Nomor Halaman · Watermark · Edit PDF · Potong (Crop) PDF · Buka Kunci PDF · Proteksi PDF · Tanda Tangan |
| **Tambahan** | Bandingkan PDF · Redaksi PDF · Buat Formulir PDF · Validasi PDF · Terjemahkan PDF |

- **Multi-file → satu PDF** untuk Word/PowerPoint/Excel/HTML/JPG/Scan (pilih banyak file sekaligus di dialog Explorer).
- **Halaman Semua Alat** dengan 5 tab filter (Semua, Organisasi, Optimasi, Konversi, Edit & keamanan) dan kartu favorit.

### ✍️ Editor PDF (Edit Mode)

- Menambah **teks**, **gambar**, **header/footer**, **watermark**, **tautan**, dan bentuk (**kotak, elips, garis, panah**).
- **Tipografi teks**:
  - Superscript & Subscript (`Ts` / text rise)
  - Perataan justify dengan distribusi spasi per kata (`Tw`)
  - Line spacing, tracking (`Tc`), dan horizontal scaling (`Tz`)
  - Daftar bullet / bernomor otomatis
  - Underline, pilihan font & warna
- **Objek gambar**: flip horizontal/vertikal, atur z-order (ke bawah / ke atas).
- **Tautan**: toggle bingkai terlihat.
- **Halaman**: putar kiri/kanan, naik/turun urutan, duplikat, hapus, gabung file, redaksi, formulir.
- **Deteksi & seleksi teks lama**: `TextRun` / `TextParagraph` diekstrak dari content stream PDF agar teks yang sudah ada dapat dipilih dan diberi kotak pengganti di kanvas.
- **Ekspor**: simpan salinan PDF dengan overlay yang dipetakan kembali ke ruang koordinat PDF (ISO 32000).

### 🎨 UI & Pengalaman

- Tema **Light / Dark** dengan shell navigasi konsisten.
- Halaman Dashboard, Semua Alat, File Terbaru, Favorit, Pengaturan, Tentang.
- Panel job dengan progres, status, dan riwayat; penyimpanan lokal di `%APPDATA%\PDF Studio`.
- Semua pemrosesan berjalan **lokal di perangkat** — tidak ada unggah ke server.

---

## 🚀 Cara Pakai

### Opsi 1 — Installer
1. Unduh dan jalankan `PDF-Studio-0.1.0-Setup.exe`.
2. Installer berjalan per-user (tidak perlu administrator) dan membuat shortcut Start Menu & Desktop.
3. Buka **PDF Studio** dari shortcut.

### Opsi 2 — Portable (ZIP)
1. Ekstrak `PDF-Studio-0.1.0-Windows-x64.zip`.
2. Pastikan `pdf-studio.exe` dan `pdfium.dll` berada di folder yang sama.
3. Jalankan `pdf-studio.exe`.

### Persyaratan

- **Windows 10/11 64-bit**
- `pdfium.dll` sudah disertakan (wajib untuk render & editor).
- Komponen opsional sesuai tool yang dipakai:
  | Komponen | Dipakai untuk |
  |---|---|
  | LibreOffice | Konversi Word/PowerPoint/Excel dengan tata letak utuh |
  | Tesseract OCR | OCR PDF hasil scan |
  | Ghostscript | Konversi PDF/A |
  | Argos Translate | Terjemahan PDF offline |
  | Edge/Chrome | Konversi HTML ke PDF |

Tanpa komponen opsional, sebagian tool tetap berjalan dengan fallback teks sederhana.

---

## 🧱 Teknologi

| Lapisan | Teknologi |
|---|---|
| Bahasa | Rust |
| GUI | `egui` / `eframe` |
| Render & info PDF | PDFium (`pdfium.dll`) |
| Manipulasi PDF | `lopdf` |
| Gambar | `image` (JPEG/PNG) |
| Font | Inter (dibundel, lisensi OFL) |

Struktur singkat:

```
src/
├── main.rs          # Entry point & CLI (--open, --page, --theme, --shot)
├── app.rs           # Aplikasi legacy
├── tools.rs         # 32 tool + JobSpec/run_job
├── pdf_ops.rs       # Merge/split/rotate/watermark/proteksi, dll.
├── convert.rs       # Konversi Office/HTML/PDF
├── create.rs        # Pembuatan PDF dari teks/gambar
├── render.rs        # Wrapper PDFium
├── edit.rs          # Model edit + ekspor overlay + ekstraksi teks
├── store/           # Config, favorit, riwayat, penyimpanan
└── ui/
    ├── components/  # Button, card, dropdown, toast, job panel, ...
    └── shell/       # Shell, dashboard, semua alat, editor PDF
```

---

## 🛠️ Build dari Source

Prasyarat: [Rust toolchain](https://rustup.rs/) (edisi 2021).

```powershell
# Build release
cargo build --release --locked

# Jalankan semua tes
cargo test --locked

# Paketkan ulang ZIP + installer (butuh Inno Setup untuk installer)
powershell -ExecutionPolicy Bypass -File scripts/package-release.ps1
```

Binary hasil build ada di `target/release/pdf-studio.exe`. Untuk menjalankannya secara mandiri, salin `assets/bin/pdfium.dll` ke folder yang sama.

### Opsi CLI berguna

```powershell
pdf-studio.exe --open=docs\file.pdf          # Buka PDF langsung di Editor
pdf-studio.exe --theme=dark --page=alltools  # Mulai di halaman Semua Alat
pdf-studio.exe --theme=light --page=dashboard --shot=out.png
```

---

## 🧪 Pengujian

```powershell
cargo test --locked
```

Status saat ini: **204 tes lulus, 0 gagal** — mencakup unit test backend PDF, operator PDF (`Ts`/`Tc`/`Tz`/`Tw`), model edit & ekspor, konversi, penyimpanan, serta UI shell/editor.

---

## ⚠️ Batasan yang Diketahui

Status rilis: **LIMITED BETA**.

- Re-encoding font tertanam (embedded font) belum didukung — overlay memakai font Base14 dan font yang dibundel.
- OCR membutuhkan Tesseract; terjemahan membutuhkan Argos Translate; PDF/A membutuhkan Ghostscript.
- Konversi Office tanpa LibreOffice hanya mempertahankan teks (layout, gambar, tabel tidak dijamin).
- Formulir yang dibuat bersifat statis (bukan widget interaktif).
- Teks lama yang ditutup kotak pengganti tidak dihapus dari content stream asli (bukan redaksi permanen — gunakan Redaksi PDF untuk itu).
- Installer belum ditandatangani secara digital (SmartScreen dapat menampilkan peringatan).
- Belum ada Bates numbering, bookmark/outline, dan article thread.

---

## 🤝 Kontribusi

1. Fork repositori ini.
2. Buat branch fitur: `git checkout -b fitur/nama-fitur`.
3. Commit perubahan: `git commit -m "feat: deskripsi singkat"`.
4. Push dan buka Pull Request.

---

## 📄 Lisensi & Kredit

- Kode proyek: lihat [`assets/LICENSE`](assets/LICENSE) dan laporan rilis.
- Pihak ketiga: PDFium, FreeType, HarfBuzz, ICU, LCMS, libjpeg-turbo, zlib, dan lainnya — daftar lengkap di [`assets/licenses/`](assets/licenses/).
- Font Inter: SIL Open Font License 1.1 — [`assets/fonts/Inter-LICENSE-OFL.txt`](assets/fonts/Inter-LICENSE-OFL.txt).

---

<p align="center">
  Dibuat dengan ❤️ menggunakan Rust &amp; egui · <a href="https://github.com/ramdhanzzzz">ramdhanzzzz</a>
</p>
