// Cache deteksi komponen eksternal (PDFium, Tesseract, LibreOffice, Argos, browser).
//
// Sebelumnya `find_*` dipanggil setiap frame dari UI (bisa men-spawn `where`
// berulang). Sekarang dideteksi sekali di thread latar saat start, dan bisa
// dicek ulang atas permintaan. Fungsi `find_*` di backend TIDAK diubah.
use crate::{convert, render};
use std::sync::{Arc, Mutex};

/// Hasil deteksi. `None` = belum selesai diperiksa.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnvStatus {
    pub pdfium: Option<bool>,
    pub tesseract: Option<bool>,
    pub soffice: Option<bool>,
    pub argos: Option<bool>,
    pub browser: Option<bool>,
}

impl EnvStatus {
    #[allow(dead_code)] // dipakai di fase shell (F3)
    pub fn is_checking(&self) -> bool {
        self.pdfium.is_none()
            || self.tesseract.is_none()
            || self.soffice.is_none()
            || self.argos.is_none()
            || self.browser.is_none()
    }
}

#[derive(Clone)]
pub struct EnvCheck {
    shared: Arc<Mutex<EnvStatus>>,
}

impl EnvCheck {
    /// Buat cache dan langsung mulai deteksi di thread latar.
    pub fn start(ctx: &eframe::egui::Context) -> Self {
        let me = Self {
            shared: Arc::new(Mutex::new(EnvStatus::default())),
        };
        me.refresh(ctx);
        me
    }

    /// Salinan status terakhir (murah; hanya membuka mutex sebentar).
    pub fn status(&self) -> EnvStatus {
        self.shared.lock().map(|s| *s).unwrap_or_default()
    }

    /// Periksa ulang semua komponen di thread latar.
    pub fn refresh(&self, ctx: &eframe::egui::Context) {
        if let Ok(mut s) = self.shared.lock() {
            *s = EnvStatus::default();
        }
        let shared = Arc::clone(&self.shared);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let pdfium = render::pdfium_path().is_some();
            set(&shared, |s| s.pdfium = Some(pdfium));
            ctx.request_repaint();
            let tesseract = render::find_tesseract().is_some();
            set(&shared, |s| s.tesseract = Some(tesseract));
            ctx.request_repaint();
            let soffice = convert::find_soffice().is_some();
            set(&shared, |s| s.soffice = Some(soffice));
            ctx.request_repaint();
            let argos = convert::find_argos().is_some();
            set(&shared, |s| s.argos = Some(argos));
            ctx.request_repaint();
            let browser = convert::find_browser().is_some();
            set(&shared, |s| s.browser = Some(browser));
            ctx.request_repaint();
        });
    }
}

fn set(shared: &Arc<Mutex<EnvStatus>>, f: impl FnOnce(&mut EnvStatus)) {
    if let Ok(mut s) = shared.lock() {
        f(&mut s);
    }
}
