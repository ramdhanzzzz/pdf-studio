// Sistem warna terpusat (Palette) + penerapan tema Light/Dark ke egui.
//
// Sumber nilai: DESIGN_ANALYSIS.md §5.1/§6 (diturunkan dari 20 frame Figma).
// Token yang TIDAK ada di Figma (hover, pressed, disabled, focus ring, warning,
// error) ditandai "USULAN" di bawah; itu keputusan implementasi, bukan desain.
use eframe::egui::{
    self, epaint::Shadow, style::Selection, Color32, Context, CornerRadius, FontFamily, FontId,
    Stroke, TextStyle, Visuals,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn is_dark(self) -> bool {
        self == ThemeMode::Dark
    }

    pub fn toggled(self) -> Self {
        match self {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        }
    }

    /// Kode stabil untuk disimpan di pengaturan.
    pub fn code(self) -> &'static str {
        match self {
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "light" | "terang" => Some(ThemeMode::Light),
            "dark" | "gelap" => Some(ThemeMode::Dark),
            _ => None,
        }
    }

    /// Pilihan tersimpan > tema sistem > Light.
    pub fn resolve(saved: Option<ThemeMode>, system: Option<egui::Theme>) -> ThemeMode {
        saved
            .or(system.map(|t| match t {
                egui::Theme::Dark => ThemeMode::Dark,
                egui::Theme::Light => ThemeMode::Light,
            }))
            .unwrap_or(ThemeMode::Light)
    }
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Semua warna aplikasi. Komponen tidak boleh memakai hex langsung.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub mode: ThemeMode,
    // --- permukaan ---
    pub canvas: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub subtle: Color32,
    pub accent_tint: Color32,
    pub neutral_tint: Color32,
    pub export_bar: Color32,
    pub export_btn: Color32,
    pub export_tile: Color32,
    pub editor_canvas: Color32,
    pub editor_paper: Color32,
    pub thumb: Color32,
    pub toggle_off: Color32,
    pub theme_track: Color32,
    pub theme_active: Color32,
    pub track: Color32,
    pub avatar_bg: Color32,
    // --- garis ---
    pub border: Color32,
    pub border_field: Color32,
    pub border_export: Color32,
    pub border_selected: Color32,
    // --- teks ---
    pub text_primary: Color32,
    pub text_value: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub text_subtle: Color32,
    pub on_accent: Color32,
    pub on_selected_soft: Color32,
    pub on_selected_muted: Color32,
    // --- aksen & status ---
    pub accent: Color32,
    /// Isi permukaan beraksen (tombol primer, kartu terpilih, pill aksen) dengan teks putih.
    /// Dibuat terpisah dari ccent agar teks putih memenuhi WCAG AA (>= 4,5:1) di kedua tema.
    pub fill: Color32,
    pub fill_hover: Color32,
    pub fill_pressed: Color32,
    pub success: Color32,
    // --- USULAN (tidak ada di Figma) ---
    pub accent_hover: Color32,
    pub accent_pressed: Color32,
    pub hover_bg: Color32,
    pub pressed_bg: Color32,
    pub border_hover: Color32,
    pub disabled_bg: Color32,
    pub disabled_fg: Color32,
    pub disabled_border: Color32,
    pub warning: Color32,
    pub error: Color32,
    pub error_tint: Color32,
}

impl Palette {
    pub const fn light() -> Self {
        Palette {
            mode: ThemeMode::Light,
            canvas: hex(0xf6f6f3),
            surface: hex(0xffffff),
            surface_alt: hex(0xfbfbfa),
            subtle: hex(0xf5f5f2),
            accent_tint: hex(0xfceded),
            neutral_tint: hex(0xf0f2f5),
            export_bar: hex(0xfefefc),
            export_btn: hex(0xffffff),
            export_tile: hex(0xf2f2ed),
            editor_canvas: hex(0xe8ebe8),
            editor_paper: hex(0xffffff),
            thumb: hex(0xfbfbfa),
            toggle_off: hex(0xfbfbfa),
            theme_track: hex(0xfbfbfa),
            theme_active: hex(0xffffff),
            track: hex(0xe0e3e5),
            avatar_bg: hex(0xedf0f0),
            border: hex(0xe3e5e3),
            border_field: hex(0xe8ebe8),
            border_export: hex(0xdee0e3),
            border_selected: hex(0xb2212e),
            text_primary: hex(0x1b1f24),
            text_value: hex(0x292e36),
            text_secondary: hex(0x6b7378),
            text_muted: hex(0x656b70),
            text_subtle: hex(0x68717c),
            on_accent: hex(0xffffff),
            on_selected_soft: hex(0xffe8eb),
            on_selected_muted: hex(0xffd1d6),
            accent: hex(0xd1333d),
            fill: hex(0xd1333d),
            fill_hover: hex(0xbd2c36),
            fill_pressed: hex(0xa8232f),
            success: hex(0x297d59),
            accent_hover: hex(0xbd2c36),
            accent_pressed: hex(0xb2212e),
            hover_bg: hex(0xf3f3f0),
            pressed_bg: hex(0xebebe7),
            border_hover: hex(0xcfd4d1),
            disabled_bg: hex(0xf0f0ed),
            disabled_fg: hex(0x9ea3a6),
            disabled_border: hex(0xe3e5e3),
            warning: hex(0xa8620a),
            error: hex(0xbe2935),
            error_tint: hex(0xfceded),
        }
    }

    pub const fn dark() -> Self {
        Palette {
            mode: ThemeMode::Dark,
            canvas: hex(0x111317),
            surface: hex(0x1b1d22),
            surface_alt: hex(0x111317),
            subtle: hex(0x242930),
            accent_tint: hex(0x111317),
            neutral_tint: hex(0x111317),
            export_bar: hex(0x1b1f25),
            export_btn: hex(0x262b33),
            export_tile: hex(0x292e36),
            editor_canvas: hex(0x333842),
            editor_paper: hex(0x1b1d22),
            thumb: hex(0x111317),
            toggle_off: hex(0x111317),
            theme_track: hex(0x24282e),
            theme_active: hex(0xe8454f),
            track: hex(0x3d4552),
            avatar_bg: hex(0x111317),
            border: hex(0x333842),
            border_field: hex(0x333842),
            border_export: hex(0x38404a),
            border_selected: hex(0xb2212e),
            text_primary: hex(0xe8ecf1),
            text_value: hex(0xebeef4),
            text_secondary: hex(0xadb2bd),
            text_muted: hex(0x7d8591),
            text_subtle: hex(0xa6adb8),
            on_accent: hex(0xffffff),
            on_selected_soft: hex(0xffe8eb),
            on_selected_muted: hex(0xffd1d6),
            accent: hex(0xe8454f),
            fill: hex(0xd1333d),
            fill_hover: hex(0xbd2c36),
            fill_pressed: hex(0xa8232f),
            success: hex(0x57b887),
            accent_hover: hex(0xf15a63),
            accent_pressed: hex(0xb2212e),
            hover_bg: hex(0x20242b),
            pressed_bg: hex(0x181b20),
            border_hover: hex(0x4a5260),
            disabled_bg: hex(0x24282e),
            disabled_fg: hex(0x7d8591),
            disabled_border: hex(0x333842),
            warning: hex(0xe0a458),
            error: hex(0xf15863),
            error_tint: hex(0x2a1a1d),
        }
    }

    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }

    /// Cincin fokus opak agar tetap terlihat pada kedua tema.
    pub fn focus_ring(&self) -> Color32 {
        self.accent
    }
}

/// Rasio kontras WCAG 2.x antara dua warna opak.
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    fn lin(c: u8) -> f32 {
        let c = c as f32 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    fn lum(c: Color32) -> f32 {
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }
    let (la, lb) = (lum(a), lum(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Terapkan tema ke egui: dipanggil sekali per perubahan tema (bukan tiap frame).
pub fn apply(ctx: &Context, p: &Palette) {
    let mut v = if p.mode.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    v.panel_fill = p.canvas;
    v.window_fill = p.surface;
    v.extreme_bg_color = p.surface_alt;
    v.faint_bg_color = p.subtle;
    v.code_bg_color = p.subtle;
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.hyperlink_color = p.accent;
    v.error_fg_color = p.error;
    v.warn_fg_color = p.warning;
    v.selection = Selection {
        bg_fill: p.accent.gamma_multiply(0.28),
        stroke: Stroke::new(1.0_f32, p.accent),
    };
    v.text_cursor.stroke = Stroke::new(2.0_f32, p.accent);

    let r7 = CornerRadius::same(7);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.surface;
    w.noninteractive.weak_bg_fill = p.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    w.noninteractive.corner_radius = r7;

    w.inactive.bg_fill = p.surface_alt;
    w.inactive.weak_bg_fill = p.surface_alt;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_field);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    w.inactive.corner_radius = r7;

    w.hovered.bg_fill = p.hover_bg;
    w.hovered.weak_bg_fill = p.hover_bg;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_hover);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    w.hovered.corner_radius = r7;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = p.pressed_bg;
    w.active.weak_bg_fill = p.pressed_bg;
    w.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    w.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    w.active.corner_radius = r7;
    w.active.expansion = 0.0;

    w.open.bg_fill = p.surface;
    w.open.weak_bg_fill = p.surface;
    w.open.bg_stroke = Stroke::new(1.0_f32, p.border_hover);
    w.open.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    w.open.corner_radius = r7;

    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        use crate::ui::fonts::{family, Weight};
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.text_styles
            .insert(TextStyle::Heading, FontId::new(20.0, family(Weight::Bold)));
        s.text_styles
            .insert(TextStyle::Body, FontId::new(12.0, FontFamily::Proportional));
        s.text_styles.insert(
            TextStyle::Button,
            FontId::new(11.0, family(Weight::SemiBold)),
        );
        s.text_styles.insert(
            TextStyle::Small,
            FontId::new(10.0, FontFamily::Proportional),
        );
        s.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(12.0, FontFamily::Monospace),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_helper_is_exact() {
        assert_eq!(hex(0xd1333d), Color32::from_rgb(0xd1, 0x33, 0x3d));
        assert_eq!(Palette::light().accent, Color32::from_rgb(209, 51, 61));
        assert_eq!(Palette::dark().accent, Color32::from_rgb(232, 69, 79));
    }

    #[test]
    fn figma_key_tokens_match_design_analysis() {
        let l = Palette::light();
        let d = Palette::dark();
        assert_eq!((l.canvas, d.canvas), (hex(0xf6f6f3), hex(0x111317)));
        assert_eq!((l.surface, d.surface), (hex(0xffffff), hex(0x1b1d22)));
        assert_eq!((l.border, d.border), (hex(0xe3e5e3), hex(0x333842)));
        assert_eq!(
            (l.text_primary, d.text_primary),
            (hex(0x1b1f24), hex(0xe8ecf1))
        );
        assert_eq!(
            (l.text_secondary, d.text_secondary),
            (hex(0x6b7378), hex(0xadb2bd))
        );
        assert_eq!((l.success, d.success), (hex(0x297d59), hex(0x57b887)));
        assert_eq!(l.border_selected, d.border_selected); // sama di kedua tema (Figma)
        assert_eq!((l.mode, d.mode), (ThemeMode::Light, ThemeMode::Dark));
    }

    #[test]
    fn palettes_differ_and_are_opaque() {
        for p in [Palette::light(), Palette::dark()] {
            for c in [
                p.canvas,
                p.surface,
                p.accent,
                p.text_primary,
                p.border,
                p.disabled_bg,
                p.error,
            ] {
                assert_eq!(c.a(), 255);
            }
        }
        assert_ne!(Palette::light().surface, Palette::dark().surface);
    }

    #[test]
    fn text_contrast_is_readable() {
        for p in [Palette::light(), Palette::dark()] {
            assert!(
                contrast_ratio(p.text_primary, p.surface) >= 7.0,
                "{:?}",
                p.mode
            );
            assert!(
                contrast_ratio(p.text_primary, p.canvas) >= 7.0,
                "{:?}",
                p.mode
            );
            assert!(
                contrast_ratio(p.text_secondary, p.surface) >= 4.0,
                "{:?}",
                p.mode
            );
            // Label tombol primer (teks putih di atas isi aksen): WCAG AA untuk teks normal.
            for (name, bg) in [
                ("fill", p.fill),
                ("fill_hover", p.fill_hover),
                ("fill_pressed", p.fill_pressed),
            ] {
                let r = contrast_ratio(p.on_accent, bg);
                assert!(r >= 4.5, "{:?} {} = {:.2}", p.mode, name, r);
            }
            for (name, fg, bg, minimum) in [
                ("muted text", p.text_muted, p.surface, 4.5),
                ("placeholder", p.text_muted, p.surface_alt, 4.5),
                ("subtle text", p.text_subtle, p.surface, 4.5),
                ("error text", p.error, p.surface, 4.5),
                ("error tint", p.error, p.error_tint, 4.5),
                ("idle theme icon", p.text_muted, p.theme_track, 3.0),
            ] {
                let ratio = contrast_ratio(fg, bg);
                assert!(ratio >= minimum, "{:?} {} = {:.2}", p.mode, name, ratio);
            }
        }
    }

    #[test]
    fn theme_resolution_order() {
        assert_eq!(
            ThemeMode::resolve(Some(ThemeMode::Dark), Some(egui::Theme::Light)),
            ThemeMode::Dark
        );
        assert_eq!(
            ThemeMode::resolve(None, Some(egui::Theme::Dark)),
            ThemeMode::Dark
        );
        assert_eq!(ThemeMode::resolve(None, None), ThemeMode::Light);
        assert_eq!(ThemeMode::from_code("DARK"), Some(ThemeMode::Dark));
        assert_eq!(ThemeMode::from_code("x"), None);
        assert_eq!(ThemeMode::Light.toggled(), ThemeMode::Dark);
    }

    #[test]
    fn apply_sets_visuals_for_both_themes() {
        let ctx = Context::default();
        crate::ui::fonts::install(&ctx);
        for p in [Palette::light(), Palette::dark()] {
            apply(&ctx, &p);
            let v = ctx.style().visuals.clone();
            assert_eq!(v.panel_fill, p.canvas);
            assert_eq!(v.window_fill, p.surface);
            assert_eq!(v.dark_mode, p.mode.is_dark());
            assert_eq!(v.hyperlink_color, p.accent);
        }
    }
}
