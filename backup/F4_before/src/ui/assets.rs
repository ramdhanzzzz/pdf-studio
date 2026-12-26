// Aset bitmap: logo PDF Studio asli (assets/ui/logo.png, export Figma node 13:552).
//
// Warna dan gradasi logo dipertahankan apa adanya. Export Figma menyertakan
// latar frame di sudut (abu-abu muda, opak) sehingga sudut membulat logo tampak
// bersegi. Kita hanya menghapus piksel latar itu (alpha) di empat sudut; piksel
// logo tidak diubah warnanya. Tekstur dibuat pada beberapa ukuran (Lanczos3)
// agar tajam saat diperkecil, karena egui tidak punya mipmap.
use eframe::egui::{self, Color32, ColorImage, Context, TextureHandle, TextureOptions, Ui, Vec2};

static LOGO_PNG: &[u8] = include_bytes!("../../assets/ui/logo.png");

/// Ukuran sisi tekstur logo yang disiapkan (px).
const LOGO_SIZES: [u32; 4] = [72, 136, 176, 352];

/// Decode logo asli lalu transparankan latar di sudut.
pub fn logo_rgba() -> image::RgbaImage {
    let mut img = image::load_from_memory(LOGO_PNG).expect("logo.png valid").to_rgba8();
    mask_corner_background(&mut img);
    img
}

/// Hapus latar netral (saturasi rendah) pada kotak sudut seluas 25% sisi.
/// Tepi anti-alias dipertahankan lewat rampa alpha berdasarkan saturasi.
pub fn mask_corner_background(img: &mut image::RgbaImage) {
    let (w, h) = img.dimensions();
    let cw = w / 4;
    let ch = h / 4;
    for y in 0..h {
        for x in 0..w {
            let in_x = x < cw || x >= w - cw;
            let in_y = y < ch || y >= h - ch;
            if !(in_x && in_y) {
                continue;
            }
            let p = img.get_pixel_mut(x, y);
            let (r, g, b) = (p[0] as i32, p[1] as i32, p[2] as i32);
            let sat = r.max(g).max(b) - r.min(g).min(b);
            let a = ((sat - 12) as f32 / 48.0).clamp(0.0, 1.0);
            p[3] = (p[3] as f32 * a).round() as u8;
        }
    }
}

pub struct Assets {
    logos: Vec<(u32, TextureHandle)>,
}

impl Assets {
    pub fn load(ctx: &Context) -> Self {
        let base = logo_rgba();
        let mut logos = Vec::new();
        for s in LOGO_SIZES {
            let resized = if s == base.width() {
                base.clone()
            } else {
                image::imageops::resize(&base, s, s, image::imageops::FilterType::Lanczos3)
            };
            let ci = ColorImage::from_rgba_unmultiplied([s as usize, s as usize], resized.as_raw());
            logos.push((s, ctx.load_texture(format!("logo-{s}"), ci, TextureOptions::LINEAR)));
        }
        Self { logos }
    }

    /// Pilih tekstur terkecil yang masih >= piksel fisik yang dibutuhkan.
    pub fn logo_for(&self, logical_size: f32, pixels_per_point: f32) -> &TextureHandle {
        let need = (logical_size * pixels_per_point).ceil() as u32;
        self.logos
            .iter()
            .find(|(s, _)| *s >= need)
            .map(|(_, t)| t)
            .unwrap_or(&self.logos[self.logos.len() - 1].1)
    }

    /// Gambar logo berukuran `size` (px logis), tanpa tint (warna asli).
    pub fn logo(&self, ui: &mut Ui, size: f32) -> egui::Response {
        let tex = self.logo_for(size, ui.ctx().pixels_per_point());
        ui.add(egui::Image::new(egui::load::SizedTexture::new(tex.id(), Vec2::splat(size))).tint(Color32::WHITE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_corners_transparent_center_opaque_and_colors_preserved() {
        let original = image::load_from_memory(LOGO_PNG).unwrap().to_rgba8();
        let masked = logo_rgba();
        assert_eq!(masked.dimensions(), (352, 352));
        // sudut persis transparan
        for (x, y) in [(0, 0), (351, 0), (0, 351), (351, 351)] {
            assert_eq!(masked.get_pixel(x, y)[3], 0, "sudut ({x},{y})");
        }
        // pusat dan area logo tetap opak
        assert_eq!(masked.get_pixel(176, 176)[3], 255);
        assert_eq!(masked.get_pixel(176, 20)[3], 255);
        // RGB tidak berubah di titik mana pun (hanya alpha)
        for (x, y) in [(176, 176), (60, 200), (300, 100), (5, 5), (176, 330)] {
            let (a, b) = (original.get_pixel(x, y), masked.get_pixel(x, y));
            assert_eq!(&a.0[0..3], &b.0[0..3], "RGB ({x},{y})");
        }
        // merah logo (bukan #d1333d) tetap terjaga
        let c = masked.get_pixel(40, 176);
        assert!(c[0] > 150 && c[1] < 80, "merah logo {:?}", c);
    }

    #[test]
    fn logo_texture_size_selection() {
        let ctx = Context::default();
        let a = Assets::load(&ctx);
        assert_eq!(a.logo_for(34.0, 1.0).size()[0], 72);
        assert_eq!(a.logo_for(34.0, 2.0).size()[0], 72);
        assert_eq!(a.logo_for(88.0, 1.0).size()[0], 136);
        assert_eq!(a.logo_for(88.0, 2.0).size()[0], 176);
        assert_eq!(a.logo_for(400.0, 2.0).size()[0], 352);
    }
}
