// Aset bitmap: logo PDF Studio asli (assets/ui/logo.png, export Figma node 13:552)
// dengan latar transparan. Bentuk logo adalah persegi membulat penuh kanvas
// 352x352 (radius sudut 80 px / rx=20 pada viewBox 88); piksel di luar bentuk
// itu sudah alpha=0 di aset (tidak ada latar putih lagi), tepi anti-alias
// dipertahankan. Warna dan gradasi di dalam logo tidak diubah. Tekstur dibuat
// pada beberapa ukuran (Lanczos3) agar tajam saat diperkecil, karena egui tidak
// punya mipmap.
use eframe::egui::{self, Color32, ColorImage, Context, TextureHandle, TextureOptions, Ui, Vec2};

static LOGO_PNG: &[u8] = include_bytes!("../../assets/ui/logo.png");

/// Ukuran sisi tekstur logo yang disiapkan (px).
const LOGO_SIZES: [u32; 4] = [72, 136, 176, 352];

/// Decode logo asli (sudah transparan di luar bentuk persegi membulat).
pub fn logo_rgba() -> image::RgbaImage {
    image::load_from_memory(LOGO_PNG)
        .expect("logo.png valid")
        .to_rgba8()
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
            logos.push((
                s,
                ctx.load_texture(format!("logo-{s}"), ci, TextureOptions::LINEAR),
            ));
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
        ui.add(
            egui::Image::new(egui::load::SizedTexture::new(tex.id(), Vec2::splat(size)))
                .tint(Color32::WHITE),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_corners_transparent_center_opaque_and_colors_preserved() {
        let img = logo_rgba();
        assert_eq!(img.dimensions(), (352, 352));
        // empat sudut + area di luar persegi membulat transparan penuh
        for (x, y) in [
            (0, 0),
            (351, 0),
            (0, 351),
            (351, 351),
            (5, 5),
            (346, 5),
            (5, 346),
            (346, 346),
        ] {
            assert_eq!(img.get_pixel(x, y)[3], 0, "sudut ({x},{y})");
        }
        // pusat dan tepi lurus tetap opak
        assert_eq!(img.get_pixel(176, 176)[3], 255);
        assert_eq!(img.get_pixel(176, 20)[3], 255);
        assert_eq!(img.get_pixel(176, 0)[3], 255);
        assert_eq!(img.get_pixel(0, 176)[3], 255);
        assert_eq!(img.get_pixel(351, 176)[3], 255);
        assert_eq!(img.get_pixel(176, 351)[3], 255);
        // ada piksel anti-alias di sekitar busur sudut (0 < alpha < 255)
        let mut aa = 0;
        for y in 0..80 {
            for x in 0..80 {
                let a = img.get_pixel(x, y)[3];
                if a > 0 && a < 255 {
                    aa += 1;
                }
            }
        }
        assert!(aa > 20, "tepi melengkung harus anti-alias, dapat {aa} piksel");
        // merah logo tetap terjaga (bukan latar putih)
        let c = img.get_pixel(40, 176);
        assert!(c[0] > 150 && c[1] < 80, "merah logo {:?}", c);
        // gradasi di dalam logo tidak ikut berubah: dua titik interior berbeda warna
        let a = img.get_pixel(176, 176);
        let b = img.get_pixel(100, 300);
        assert_ne!(&a.0[0..3], &b.0[0..3], "gradasi logo harus beragam");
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
