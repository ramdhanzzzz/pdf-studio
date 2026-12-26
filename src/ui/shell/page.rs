// Model halaman & routing untuk application shell.
//
// 10 halaman Figma (01–10) + Favorit (ada di sidebar tetapi TIDAK punya frame Figma) +
// halaman tool generik (28 tool lain yang tidak digambar di Figma). Isi halaman dikerjakan
// di fase berikutnya; fase ini hanya shell: sidebar, top bar, header halaman, routing.
use crate::tools::Tool;

/// Nomor frame Figma di breadcrumb ("02 — Semua Alat") adalah artefak penomoran mockup.
/// Keputusan produk: breadcrumb memakai nama halaman saja ("Semua Alat").
pub const SHOW_FRAME_NUMBERS: bool = false;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Dashboard,
    AllTools,
    Tool(Tool),
    Editor,
    Convert,
    Recent,
    Favorites,
    Settings,
    About,
}

/// Item sidebar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavId {
    Home,
    AllTools,
    Recent,
    Favorites,
}

pub const NAV_ITEMS: [NavId; 4] = [
    NavId::Home,
    NavId::AllTools,
    NavId::Recent,
    NavId::Favorites,
];

impl NavId {
    pub fn label(self) -> &'static str {
        match self {
            NavId::Home => "Beranda",
            NavId::AllTools => "Semua alat",
            NavId::Recent => "File terbaru",
            NavId::Favorites => "Favorit",
        }
    }

    pub fn icon(self) -> crate::ui::icons::Icon {
        use crate::ui::icons::Icon;
        match self {
            NavId::Home => Icon::Home,
            NavId::AllTools => Icon::Grid,
            NavId::Recent => Icon::History,
            NavId::Favorites => Icon::Star,
        }
    }

    pub fn target(self) -> Page {
        match self {
            NavId::Home => Page::Dashboard,
            NavId::AllTools => Page::AllTools,
            NavId::Recent => Page::Recent,
            NavId::Favorites => Page::Favorites,
        }
    }
}

/// Teks header halaman & bantuan.
#[derive(Clone, Debug, PartialEq)]
pub struct PageMeta {
    /// Nomor frame Figma (1–10); `None` untuk halaman di luar desain.
    pub number: Option<u8>,
    pub name: String,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub help: String,
    /// ID frame Figma (Light, Dark) bila ada.
    pub figma: Option<(&'static str, &'static str)>,
}

/// Judul Indonesia tool yang digambar di Figma. Tool lain memakai judul bawaan sampai
/// registri tool Indonesia dibuat (fase halaman Semua alat).
pub fn tool_title_id(t: Tool) -> Option<&'static str> {
    match t {
        Tool::MergePdf => Some("Gabung PDF"),
        Tool::SplitPdf => Some("Pisah PDF"),
        Tool::CompressPdf => Some("Kompres PDF"),
        _ => None,
    }
}

impl Page {
    /// Semua halaman shell yang dapat dipilih tanpa parameter (+ satu contoh tool generik).
    pub fn figma_pages() -> [Page; 10] {
        [
            Page::Dashboard,
            Page::AllTools,
            Page::Tool(Tool::MergePdf),
            Page::Tool(Tool::SplitPdf),
            Page::Tool(Tool::CompressPdf),
            Page::Editor,
            Page::Convert,
            Page::Recent,
            Page::Settings,
            Page::About,
        ]
    }

    /// Item sidebar yang disorot untuk halaman ini (`None` = tidak ada, mis. Pengaturan/Tentang).
    pub fn nav(self) -> Option<NavId> {
        match self {
            Page::Dashboard => Some(NavId::Home),
            Page::AllTools | Page::Tool(_) | Page::Editor | Page::Convert => Some(NavId::AllTools),
            Page::Recent => Some(NavId::Recent),
            Page::Favorites => Some(NavId::Favorites),
            Page::Settings | Page::About => None,
        }
    }

    pub fn meta(self) -> PageMeta {
        let m = |number: Option<u8>,
                 name: &str,
                 eyebrow: &str,
                 title: &str,
                 subtitle: &str,
                 help: &str,
                 figma| PageMeta {
            number,
            name: name.into(),
            eyebrow: eyebrow.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            help: help.into(),
            figma,
        };
        match self {
            Page::Dashboard => m(
                Some(1), "Dashboard", "RUANG KERJA DOKUMEN", "Semua urusan PDF, satu tempat.",
                "Kelola dokumen langsung dari perangkatmu. Sederhana, cepat, dan privat.",
                "Mulai dengan memilih sebuah PDF, atau buka salah satu alat yang sering dipakai. Semua file diproses di perangkat ini.",
                Some(("2:2", "9:17")),
            ),
            Page::AllTools => m(
                Some(2), "Semua Alat", "PUSAT PERALATAN", "Temukan alat yang kamu butuhkan",
                "Semua kebutuhan dokumen PDF tersusun rapi dalam kategori yang mudah dijelajahi.",
                "Pilih kategori di bagian atas untuk menyaring alat, lalu klik kartu alat untuk membukanya.",
                Some(("5:2", "9:204")),
            ),
            Page::Tool(Tool::MergePdf) => m(
                Some(3), "Gabung PDF", "ORGANISASI DOKUMEN", "Gabung PDF",
                "Satukan beberapa file PDF menjadi satu dokumen sesuai urutan yang kamu tentukan.",
                "Tambahkan minimal dua file PDF, atur urutannya, pilih folder simpan, lalu klik Gabungkan PDF.",
                Some(("5:104", "9:367")),
            ),
            Page::Tool(Tool::SplitPdf) => m(
                Some(4), "Pisah PDF", "ORGANISASI DOKUMEN", "Pisah PDF",
                "Pilih halaman atau rentang halaman yang ingin dijadikan file terpisah.",
                "Pilih sebuah PDF, tentukan metode pemisahan (rentang atau setiap halaman), lalu klik Pisahkan PDF.",
                Some(("5:155", "9:479")),
            ),
            Page::Tool(Tool::CompressPdf) => m(
                Some(5), "Kompres PDF", "OPTIMASI DOKUMEN", "Kompres PDF",
                "Kurangi ukuran file agar lebih mudah disimpan dan dibagikan.",
                "Pilih sebuah PDF lalu klik Kompres PDF. Kompresi saat ini lossless: isi dokumen tidak berubah.",
                Some(("5:214", "9:599")),
            ),
            Page::Tool(t) => {
                let title = tool_title_id(t).unwrap_or(t.title());
                PageMeta {
                    number: None,
                    name: title.into(),
                    eyebrow: "ALAT PDF".into(),
                    title: title.into(),
                    subtitle: t.desc().into(),
                    help: format!("{} Pilih file, tentukan folder simpan, lalu jalankan.", t.desc()),
                    figma: None,
                }
            }
            Page::Editor => m(
                Some(6), "PDF Editor", "RUANG EDITOR", "PDF Editor",
                "Edit PDF dengan kotak teks, gambar, bentuk, tautan, dan pengaturan halaman.",
                "Buka PDF lalu tambah teks, gambar, bentuk, header/footer, watermark, atau tautan di atas halaman; putar, urutkan, duplikat, atau hapus halaman lalu simpan salinan. Memakai font standar PDF (Sans/Serif/Mono) dan menambah overlay: teks lama di bawah kotak pengganti tidak dihapus (bukan redaksi).",
                Some(("5:274", "9:720")),
            ),
            Page::Convert => m(
                Some(7), "Konversi PDF", "KONVERSI FORMAT", "Konversi dokumen",
                "Ubah PDF ke format kerja lain, atau buat PDF dari dokumen yang kamu miliki.",
                "Pilih jenis konversi, tentukan folder simpan, lalu pilih file. Konversi dari PDF mengekspor teksnya saja.",
                Some(("5:346", "9:853")),
            ),
            Page::Recent => m(
                Some(8), "File Terbaru", "RIWAYAT AKTIVITAS", "File terbaru",
                "Lanjutkan pekerjaan dari dokumen yang terakhir kamu buka.",
                "Daftar file yang baru diproses di perangkat ini. Riwayat hanya menyimpan nama dan lokasi file.",
                Some(("5:421", "9:989")),
            ),
            Page::Favorites => m(
                None, "Favorit", "KOLEKSI", "Favorit",
                "Halaman ini belum punya desain di Figma.",
                "Favorit belum tersedia: tidak ada frame desain untuk halaman ini.",
                None,
            ),
            Page::Settings => m(
                Some(9), "Pengaturan", "PREFERENSI APLIKASI", "Pengaturan",
                "Atur PDF Studio agar sesuai dengan cara kerjamu.",
                "Ubah preferensi aplikasi seperti folder keluaran dan konfirmasi sebelum menimpa file. Tema diganti lewat switch di bilah atas.",
                Some(("5:490", "9:1119")),
            ),
            Page::About => m(
                Some(10), "Tentang", "INFORMASI APLIKASI", "Tentang PDF Studio",
                "Kenali aplikasi pengelola PDF lokal yang kamu gunakan.",
                "PDF Studio memproses semua file secara lokal di perangkat ini, tanpa mengirim dokumen ke internet.",
                Some(("5:558", "9:1248")),
            ),
        }
    }

    /// Teks breadcrumb setelah "PDF Studio / ".
    pub fn crumb(self) -> String {
        let meta = self.meta();
        match (SHOW_FRAME_NUMBERS, meta.number) {
            (true, Some(n)) => format!("{:02} — {}", n, meta.name),
            _ => meta.name,
        }
    }

    /// Argumen CLI (`--page=settings`) → halaman; dipakai untuk screenshot/tes.
    pub fn all_tools_with_stable_ids() -> Vec<(crate::tools::Tool, &'static str)> {
        let mut out = Vec::new();
        for (_, tools) in crate::tools::GROUPS {
            for t in tools.iter() {
                out.push((*t, t.stable_id()));
            }
        }
        out
    }

    pub fn from_arg(s: &str) -> Option<Page> {
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "dashboard" | "1" | "01" => Page::Dashboard,
            "tools" | "alltools" | "2" | "02" => Page::AllTools,
            "merge" | "3" | "03" => Page::Tool(Tool::MergePdf),
            "split" | "4" | "04" => Page::Tool(Tool::SplitPdf),
            "compress" | "5" | "05" => Page::Tool(Tool::CompressPdf),
            "editor" | "6" | "06" => Page::Editor,
            "convert" | "7" | "07" => Page::Convert,
            "recent" | "8" | "08" => Page::Recent,
            "settings" | "9" | "09" => Page::Settings,
            "about" | "10" => Page::About,
            "favorites" | "favorit" => Page::Favorites,
            "ocr" => Page::Tool(Tool::OcrPdf),
            "word" | "word_to_pdf" => Page::Tool(Tool::WordToPdf),
            "ppt" | "ppt_to_pdf" => Page::Tool(Tool::PptToPdf),
            "excel" | "excel_to_pdf" => Page::Tool(Tool::ExcelToPdf),
            "html" | "html_to_pdf" => Page::Tool(Tool::HtmlToPdf),
            "jpg" | "jpg_to_pdf" | "image_to_pdf" => Page::Tool(Tool::JpgToPdf),
            "scan" | "scan_to_pdf" => Page::Tool(Tool::ScanToPdf),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_figma_pages_have_unique_numbers_one_to_ten() {
        let mut nums: Vec<u8> = Page::figma_pages()
            .iter()
            .map(|p| p.meta().number.unwrap())
            .collect();
        nums.sort();
        assert_eq!(nums, (1..=10).collect::<Vec<u8>>());
        for p in Page::figma_pages() {
            assert!(p.meta().figma.is_some(), "{:?} harus punya frame Figma", p);
        }
    }

    #[test]
    fn figma_headers_match_design() {
        let m = Page::AllTools.meta();
        assert_eq!(m.eyebrow, "PUSAT PERALATAN");
        assert_eq!(m.title, "Temukan alat yang kamu butuhkan");
        assert_eq!(Page::Settings.meta().title, "Pengaturan");
        assert_eq!(Page::About.meta().title, "Tentang PDF Studio");
        assert_eq!(Page::Convert.meta().title, "Konversi dokumen");
        // breadcrumb tanpa nomor frame; nama breadcrumb Konversi ("Konversi PDF") berbeda dari H1 (persis Figma)
        assert_eq!(Page::Convert.crumb(), "Konversi PDF");
        assert_eq!(Page::AllTools.crumb(), "Semua Alat");
        assert!(
            !Page::Settings.crumb().chars().any(|c| c.is_ascii_digit()),
            "tidak boleh ada nomor frame"
        );
    }

    #[test]
    fn sidebar_active_state_mapping() {
        assert_eq!(Page::Dashboard.nav(), Some(NavId::Home));
        for p in [
            Page::AllTools,
            Page::Editor,
            Page::Convert,
            Page::Tool(Tool::MergePdf),
            Page::Tool(Tool::OcrPdf),
        ] {
            assert_eq!(p.nav(), Some(NavId::AllTools), "{:?}", p);
        }
        assert_eq!(Page::Recent.nav(), Some(NavId::Recent));
        assert_eq!(Page::Favorites.nav(), Some(NavId::Favorites));
        // Figma: Pengaturan & Tentang tidak menyorot item sidebar
        assert_eq!(Page::Settings.nav(), None);
        assert_eq!(Page::About.nav(), None);
    }

    #[test]
    fn nav_items_route_to_their_pages_and_roundtrip() {
        for n in NAV_ITEMS {
            assert_eq!(n.target().nav(), Some(n));
        }
        assert_eq!(
            NAV_ITEMS.map(|n| n.label()),
            ["Beranda", "Semua alat", "File terbaru", "Favorit"]
        );
    }

    #[test]
    fn generic_tool_page_uses_backend_description() {
        let m = Page::Tool(Tool::RotatePdf).meta();
        assert_eq!(m.number, None);
        assert_eq!(m.subtitle, Tool::RotatePdf.desc());
        assert!(m.figma.is_none());
        assert_eq!(Page::Tool(Tool::RotatePdf).crumb(), m.name);
    }

    #[test]
    fn cli_args_parse() {
        assert_eq!(Page::from_arg("Settings"), Some(Page::Settings));
        assert_eq!(Page::from_arg("10"), Some(Page::About));
        assert_eq!(Page::from_arg("nope"), None);
    }

    #[test]
    fn every_page_has_nonempty_texts() {
        let mut all: Vec<Page> = Page::figma_pages().to_vec();
        all.push(Page::Favorites);
        all.push(Page::Tool(Tool::RotatePdf));
        for p in all {
            let m = p.meta();
            assert!(
                !m.title.is_empty()
                    && !m.eyebrow.is_empty()
                    && !m.subtitle.is_empty()
                    && !m.help.is_empty(),
                "{:?}",
                p
            );
        }
    }
}
