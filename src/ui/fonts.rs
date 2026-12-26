// Font Inter lokal (assets/fonts/, lisensi SIL OFL 1.1 di Inter-LICENSE-OFL.txt)
// + fallback font bawaan egui untuk glyph yang tidak dimiliki Inter.
//
// egui tidak mengenal "weight", jadi tiap weight didaftarkan sebagai family
// bernama. Regular = FontFamily::Proportional.
//
// PENTING: `install()` harus dipanggil sebelum `font()`/`family()` dipakai.
// Memakai FontFamily::Name yang belum terdaftar membuat egui panic.
use eframe::egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId, RichText};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Bold,
}

pub const ALL_WEIGHTS: [Weight; 4] = [
    Weight::Regular,
    Weight::Medium,
    Weight::SemiBold,
    Weight::Bold,
];

impl Weight {
    pub fn key(self) -> &'static str {
        match self {
            Weight::Regular => "inter-regular",
            Weight::Medium => "inter-medium",
            Weight::SemiBold => "inter-semibold",
            Weight::Bold => "inter-bold",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Weight::Regular => "Regular",
            Weight::Medium => "Medium",
            Weight::SemiBold => "Semi Bold",
            Weight::Bold => "Bold",
        }
    }
}

static INTER_REGULAR: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
static INTER_MEDIUM: &[u8] = include_bytes!("../../assets/fonts/Inter-Medium.ttf");
static INTER_SEMIBOLD: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");
static INTER_BOLD: &[u8] = include_bytes!("../../assets/fonts/Inter-Bold.ttf");

fn bytes(w: Weight) -> &'static [u8] {
    match w {
        Weight::Regular => INTER_REGULAR,
        Weight::Medium => INTER_MEDIUM,
        Weight::SemiBold => INTER_SEMIBOLD,
        Weight::Bold => INTER_BOLD,
    }
}

pub fn family(w: Weight) -> FontFamily {
    match w {
        Weight::Regular => FontFamily::Proportional,
        other => FontFamily::Name(other.key().into()),
    }
}

pub fn font(w: Weight, size: f32) -> FontId {
    FontId::new(size, family(w))
}

pub fn rich(text: impl Into<String>, w: Weight, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(font(w, size)).color(color)
}

/// Definisi font: Inter lebih dulu, font bawaan egui sebagai fallback
/// (glyph yang tak ada di Inter, mis. simbol/emoji, jatuh ke font bawaan).
pub fn definitions() -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    let fallback: Vec<String> = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for w in ALL_WEIGHTS {
        defs.font_data.insert(
            w.key().to_owned(),
            Arc::new(FontData::from_static(bytes(w))),
        );
        let mut chain = vec![w.key().to_owned()];
        chain.extend(
            fallback
                .iter()
                .filter(|f| !f.starts_with("inter-"))
                .cloned(),
        );
        defs.families.insert(family(w), chain);
    }
    defs
}

pub fn install(ctx: &Context) {
    ctx.set_fonts(definitions());
}

/// Ukuran teks (px) dari Figma, untuk dipakai konsisten di komponen.
pub mod size {
    pub const MICRO: f32 = 9.0;
    pub const CAPTION: f32 = 10.0;
    pub const SMALL: f32 = 11.0;
    pub const BODY_S: f32 = 12.0;
    pub const BODY: f32 = 13.0;
    pub const TITLE_S: f32 = 14.0;
    pub const SECTION: f32 = 18.0;
    pub const H1: f32 = 27.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_weights_registered_with_fallback() {
        let d = definitions();
        for w in ALL_WEIGHTS {
            assert!(d.font_data.contains_key(w.key()), "{}", w.key());
            let chain = d.families.get(&family(w)).expect("family terdaftar");
            assert_eq!(chain[0], w.key(), "Inter harus pertama");
            assert!(chain.len() > 1, "harus ada fallback egui untuk {}", w.key());
        }
    }

    #[test]
    fn embedded_fonts_are_real_ttf() {
        for w in ALL_WEIGHTS {
            let b = bytes(w);
            assert!(b.len() > 100_000);
            assert_eq!(
                &b[0..4],
                &[0x00, 0x01, 0x00, 0x00],
                "header TTF {}",
                w.key()
            );
        }
    }

    #[test]
    fn license_file_is_shipped() {
        let lic = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/fonts/Inter-LICENSE-OFL.txt"
        ))
        .unwrap();
        assert!(lic.contains("SIL Open Font License"));
    }

    #[test]
    fn fonts_load_and_text_lays_out() {
        let ctx = Context::default();
        install(&ctx);
        let _ = ctx.run(Default::default(), |ctx| {
            for w in ALL_WEIGHTS {
                let g = ctx.fonts(|f| {
                    f.layout_no_wrap("PDF Studio → ↗".to_owned(), font(w, 13.0), Color32::WHITE)
                });
                assert!(g.size().x > 20.0);
            }
        });
    }
}
