// Pengambil screenshot jendela otomatis (untuk pemeriksaan visual): aktif hanya bila
// path diberikan lewat `--shot=...`. Mengambil gambar pada frame ke-`at_frame`, menyimpan PNG, lalu menutup jendela.
use eframe::egui;
use std::path::PathBuf;

pub struct ShotDriver {
    path: Option<PathBuf>,
    frame: u32,
    requested: bool,
    at_frame: u32,
}

impl ShotDriver {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self { path, frame: 0, requested: false, at_frame: 10 }
    }

    pub fn active(&self) -> bool {
        self.path.is_some()
    }

    /// Panggil di akhir `update()`.
    pub fn drive(&mut self, ctx: &egui::Context) {
        self.frame += 1;
        let Some(path) = self.path.clone() else { return };
        ctx.request_repaint();
        if self.frame == self.at_frame && !self.requested {
            self.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let events = ctx.input(|i| i.events.clone());
        for e in events {
            if let egui::Event::Screenshot { image, .. } = e {
                let (w, h) = (image.width() as u32, image.height() as u32);
                let raw: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                match image::RgbaImage::from_raw(w, h, raw) {
                    Some(img) => {
                        if let Err(err) = img.save(&path) {
                            eprintln!("gagal menyimpan screenshot: {err}");
                        }
                    }
                    None => eprintln!("ukuran screenshot tidak cocok: {w}x{h}"),
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        if self.frame > 240 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}
