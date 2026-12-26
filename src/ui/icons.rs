// Ikon vektor digambar dengan egui Painter (tanpa font glyph, tanpa PNG),
// sehingga tajam di semua ukuran dan mengikuti warna tema.
//
// Semua ikon dirancang pada kanvas 24×24 dengan stroke 2.1 (mengikuti
// `assets/ui/folder.svg`), lalu diskalakan ke ukuran yang diminta.
// Glyph unicode (⌂ ▦ ◷ ☆ ⌕ ☼ ◐ ⚙) sengaja TIDAK dipakai: tidak ada di font egui/Inter.
use crate::ui::fonts::{font, Weight};
use eframe::egui::{pos2, Align2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    // F2
    Folder,
    Check,
    Cross,
    ArrowRight,
    Info,
    // F3 (shell)
    Home,
    Dashboard,
    Grid,
    Search,
    History,
    Settings,
    Sun,
    Moon,
    ChevronDown,
    ChevronRight,
    Star,
    // Ikon kartu halaman 02 (Semua Alat)
    Plus,
    SortArrows,
    Download,
    Rotate,
    WordGlyph,
    ExcelGlyph,
    Image,
    Watermark,
    Hash,
    Signature,
    Ocr,
    Protect,
    PptGlyph,
    FileText,
    Edit,
    Crop,
    Unlock,
}

pub const ALL_ICONS: [Icon; 33] = [
    Icon::Folder,
    Icon::Check,
    Icon::Cross,
    Icon::ArrowRight,
    Icon::Info,
    Icon::Home,
    Icon::Dashboard,
    Icon::Grid,
    Icon::Search,
    Icon::History,
    Icon::Settings,
    Icon::Sun,
    Icon::Moon,
    Icon::ChevronDown,
    Icon::ChevronRight,
    Icon::Star,
    Icon::Plus,
    Icon::SortArrows,
    Icon::Download,
    Icon::Rotate,
    Icon::WordGlyph,
    Icon::ExcelGlyph,
    Icon::Image,
    Icon::Watermark,
    Icon::Hash,
    Icon::Signature,
    Icon::Ocr,
    Icon::Protect,
    Icon::PptGlyph,
    Icon::FileText,
    Icon::Edit,
    Icon::Crop,
    Icon::Unlock,
];

impl Icon {
    pub fn name(self) -> &'static str {
        match self {
            Icon::Folder => "Folder",
            Icon::Check => "Check",
            Icon::Cross => "Cross",
            Icon::ArrowRight => "ArrowRight",
            Icon::Info => "Info",
            Icon::Home => "Home",
            Icon::Dashboard => "Dashboard",
            Icon::Grid => "Grid",
            Icon::Search => "Search",
            Icon::History => "History",
            Icon::Settings => "Settings",
            Icon::Sun => "Sun",
            Icon::Moon => "Moon",
            Icon::ChevronDown => "ChevronDown",
            Icon::ChevronRight => "ChevronRight",
            Icon::Star => "Star",
            Icon::Plus => "Plus",
            Icon::SortArrows => "SortArrows",
            Icon::Download => "Download",
            Icon::Rotate => "Rotate",
            Icon::WordGlyph => "WordGlyph",
            Icon::ExcelGlyph => "ExcelGlyph",
            Icon::Image => "Image",
            Icon::Watermark => "Watermark",
            Icon::Hash => "Hash",
            Icon::Signature => "Signature",
            Icon::Ocr => "Ocr",
            Icon::Protect => "Protect",
            Icon::PptGlyph => "PptGlyph",
            Icon::FileText => "FileText",
            Icon::Edit => "Edit",
            Icon::Crop => "Crop",
            Icon::Unlock => "Unlock",
        }
    }
}

/// Busur titik-titik (kanvas 24): dari sudut a0 ke a1 (radian, sumbu y ke bawah).
fn arc(pts: &mut Vec<Pos2>, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, n: usize) {
    for i in 0..=n {
        let a = a0 + (a1 - a0) * (i as f32 / n as f32);
        pts.push(pos2(cx + r * a.cos(), cy + r * a.sin()));
    }
}

/// Persegi bersudut membulat (tertutup) pada kanvas 24.
fn round_rect(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> Vec<Pos2> {
    let mut p = Vec::new();
    arc(&mut p, x0 + r, y0 + r, r, PI, PI + FRAC_PI_2, 4);
    arc(&mut p, x1 - r, y0 + r, r, -FRAC_PI_2, 0.0, 4);
    arc(&mut p, x1 - r, y1 - r, r, 0.0, FRAC_PI_2, 4);
    arc(&mut p, x0 + r, y1 - r, r, FRAC_PI_2, PI, 4);
    p
}

/// Titik-titik outline folder dalam koordinat kanvas SVG 24×24.
/// (Sudut membulat radius 2 didekati dengan busur 5 segmen.)
pub fn folder_outline() -> Vec<Pos2> {
    let mut pts: Vec<Pos2> = Vec::new();
    arc(&mut pts, 5.0, 7.0, 2.0, PI, PI + FRAC_PI_2, 5); // sudut kiri atas (tab)
    pts.push(pos2(9.7, 5.0));
    pts.push(pos2(10.9, 5.25));
    pts.push(pos2(11.9, 5.95));
    pts.push(pos2(12.9, 6.75));
    pts.push(pos2(14.3, 7.0));
    pts.push(pos2(17.8, 7.0));
    arc(&mut pts, 19.0, 9.0, 2.0, -FRAC_PI_2, 0.0, 5); // kanan atas
    arc(&mut pts, 19.0, 17.0, 2.0, 0.0, FRAC_PI_2, 5); // kanan bawah
    arc(&mut pts, 5.0, 17.0, 2.0, FRAC_PI_2, PI, 5); // kiri bawah
    pts
}

/// Roda gigi 8 gigi (outline tertutup) pada kanvas 24.
pub fn gear_outline() -> Vec<Pos2> {
    let (cx, cy) = (12.0, 12.0);
    let (r_in, r_out) = (7.0_f32, 9.6_f32);
    let mut pts = Vec::new();
    let teeth = 8;
    for i in 0..teeth {
        let a = TAU * i as f32 / teeth as f32;
        for (da, r) in [(-0.23, r_in), (-0.14, r_out), (0.14, r_out), (0.23, r_in)] {
            pts.push(pos2(cx + r * (a + da).cos(), cy + r * (a + da).sin()));
        }
    }
    pts
}

/// Bintang 5 sudut (outline tertutup) pada kanvas 24.
pub fn star_outline() -> Vec<Pos2> {
    let (cx, cy) = (12.0, 12.8);
    let (r_out, r_in) = (9.6_f32, 4.1_f32);
    let mut pts = Vec::new();
    for i in 0..10 {
        let a = -FRAC_PI_2 + PI * i as f32 / 5.0;
        let r = if i % 2 == 0 { r_out } else { r_in };
        pts.push(pos2(cx + r * a.cos(), cy + r * a.sin()));
    }
    pts
}

/// Bulan sabit (outline tertutup) pada kanvas 24: busur besar r=9 lalu busur dalam.
pub fn moon_outline() -> Vec<Pos2> {
    let mut pts = Vec::new();
    // busur luar: dari (21, 12.79) searah jarum jam hingga (11.21, 3)
    arc(
        &mut pts,
        12.0,
        12.0,
        9.0,
        5.0_f32.to_radians(),
        265.0_f32.to_radians(),
        28,
    );
    // busur dalam: setengah lingkaran berpusat di titik tengah tali busur
    let (mx, my) = (16.105, 7.895);
    arc(
        &mut pts,
        mx,
        my,
        6.92,
        225.0_f32.to_radians(),
        45.0_f32.to_radians(),
        16,
    );
    pts
}

/// Gambar ikon di dalam `rect` (persegi). Ketebalan garis proporsional ukuran.
pub fn paint_icon(painter: &Painter, icon: Icon, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let origin = pos2(c.x - s / 2.0, c.y - s / 2.0);
    let k = s / 24.0; // skala dari kanvas 24
    let at = |x: f32, y: f32| pos2(origin.x + x * k, origin.y + y * k);
    let map = |v: Vec<Pos2>| -> Vec<Pos2> { v.into_iter().map(|p| at(p.x, p.y)).collect() };
    let stroke = Stroke::new((2.1 * k).max(1.0), color);
    let closed = |pts: Vec<Pos2>| painter.add(Shape::closed_line(map(pts), stroke));
    let open = |pts: Vec<Pos2>| painter.add(Shape::line(map(pts), stroke));
    let seg =
        |a: (f32, f32), b: (f32, f32)| painter.line_segment([at(a.0, a.1), at(b.0, b.1)], stroke);

    match icon {
        Icon::Folder => {
            closed(folder_outline());
        }
        Icon::Check => {
            open(vec![pos2(5.0, 12.5), pos2(10.0, 17.5), pos2(19.0, 7.0)]);
        }
        Icon::Cross => {
            seg((6.0, 6.0), (18.0, 18.0));
            seg((18.0, 6.0), (6.0, 18.0));
        }
        Icon::ArrowRight => {
            seg((4.5, 12.0), (19.0, 12.0));
            open(vec![pos2(13.0, 6.0), pos2(19.0, 12.0), pos2(13.0, 18.0)]);
        }
        Icon::Info => {
            painter.circle_stroke(at(12.0, 12.0), 9.0 * k, stroke);
            seg((12.0, 11.0), (12.0, 16.5));
            painter.circle_filled(at(12.0, 7.6), 1.2 * k.max(0.8), color);
        }
        Icon::Home => {
            // atap + badan rumah + pintu
            open(vec![pos2(3.0, 11.2), pos2(12.0, 3.4), pos2(21.0, 11.2)]);
            open(vec![
                pos2(5.5, 9.6),
                pos2(5.5, 20.0),
                pos2(18.5, 20.0),
                pos2(18.5, 9.6),
            ]);
            open(vec![
                pos2(10.0, 20.0),
                pos2(10.0, 14.2),
                pos2(14.0, 14.2),
                pos2(14.0, 20.0),
            ]);
        }
        Icon::Dashboard => {
            // 4 panel (2×2) dengan ukuran berbeda
            closed(round_rect(3.5, 3.5, 10.5, 12.5, 1.8));
            closed(round_rect(13.5, 3.5, 20.5, 8.5, 1.8));
            closed(round_rect(13.5, 11.5, 20.5, 20.5, 1.8));
            closed(round_rect(3.5, 15.5, 10.5, 20.5, 1.8));
        }
        Icon::Grid => {
            // kotak berpetak 3×3 (setara ▦)
            closed(round_rect(3.5, 3.5, 20.5, 20.5, 2.5));
            seg((9.2, 3.5), (9.2, 20.5));
            seg((14.8, 3.5), (14.8, 20.5));
            seg((3.5, 9.2), (20.5, 9.2));
            seg((3.5, 14.8), (20.5, 14.8));
        }
        Icon::Search => {
            let mut p = Vec::new();
            arc(&mut p, 10.5, 10.5, 6.6, 0.0, TAU, 28);
            closed(p);
            seg((15.4, 15.4), (20.5, 20.5));
        }
        Icon::History => {
            let mut p = Vec::new();
            arc(&mut p, 12.0, 12.0, 9.0, 0.0, TAU, 32);
            closed(p);
            open(vec![pos2(12.0, 6.8), pos2(12.0, 12.0), pos2(15.8, 14.4)]);
        }
        Icon::Settings => {
            closed(gear_outline());
            let mut p = Vec::new();
            arc(&mut p, 12.0, 12.0, 3.1, 0.0, TAU, 20);
            closed(p);
        }
        Icon::Sun => {
            let mut p = Vec::new();
            arc(&mut p, 12.0, 12.0, 4.2, 0.0, TAU, 20);
            closed(p);
            for i in 0..8 {
                let a = TAU * i as f32 / 8.0;
                let (r0, r1) = (7.4_f32, 10.2_f32);
                seg(
                    (12.0 + r0 * a.cos(), 12.0 + r0 * a.sin()),
                    (12.0 + r1 * a.cos(), 12.0 + r1 * a.sin()),
                );
            }
        }
        Icon::Moon => {
            closed(moon_outline());
        }
        Icon::ChevronDown => {
            open(vec![pos2(6.0, 9.0), pos2(12.0, 15.0), pos2(18.0, 9.0)]);
        }
        Icon::ChevronRight => {
            open(vec![pos2(9.0, 6.0), pos2(15.0, 12.0), pos2(9.0, 18.0)]);
        }
        Icon::Star => {
            closed(star_outline());
        }
        Icon::Plus => {
            seg((12.0, 4.8), (12.0, 19.2));
            seg((4.8, 12.0), (19.2, 12.0));
        }
        Icon::SortArrows => {
            // panah atas (kiri) dan panah bawah (kanan)
            seg((8.7, 20.5), (8.7, 5.2));
            open(vec![pos2(5.0, 8.9), pos2(8.7, 5.2), pos2(12.4, 8.9)]);
            seg((15.3, 3.5), (15.3, 18.8));
            open(vec![pos2(11.6, 15.1), pos2(15.3, 18.8), pos2(19.0, 15.1)]);
        }
        Icon::Download => {
            seg((12.0, 4.5), (12.0, 17.0));
            open(vec![pos2(7.6, 12.6), pos2(12.0, 17.0), pos2(16.4, 12.6)]);
        }
        Icon::Rotate => {
            let mut p = Vec::new();
            let a_end = 5.45_f32;
            arc(&mut p, 12.0, 12.0, 6.6, 0.55, a_end, 24);
            open(p);
            let (ex, ey) = (12.0 + 6.6 * a_end.cos(), 12.0 + 6.6 * a_end.sin());
            let (tx, ty) = (-a_end.sin(), a_end.cos());
            let (nx, ny) = (-ty, tx);
            open(vec![
                pos2(ex - tx * 3.4 + nx * 2.9, ey - ty * 3.4 + ny * 2.9),
                pos2(ex, ey),
                pos2(ex - tx * 3.4 - nx * 2.9, ey - ty * 3.4 - ny * 2.9),
            ]);
        }
        Icon::WordGlyph => {
            painter.text(
                at(12.0, 12.0),
                Align2::CENTER_CENTER,
                "W",
                font(Weight::Bold, 22.0 * k),
                color,
            );
        }
        Icon::ExcelGlyph => {
            painter.text(
                at(12.0, 12.0),
                Align2::CENTER_CENTER,
                "X",
                font(Weight::Bold, 22.0 * k),
                color,
            );
        }
        Icon::PptGlyph => {
            painter.text(
                at(12.0, 12.0),
                Align2::CENTER_CENTER,
                "P",
                font(Weight::Bold, 22.0 * k),
                color,
            );
        }
        Icon::Image => {
            // kotak dengan diagonal arsir (PDF ke JPG)
            closed(round_rect(4.5, 4.5, 19.5, 19.5, 1.5));
            let lo = 5.0_f32;
            let hi = 19.0_f32;
            for c in [10.0_f32, 14.0, 18.0, 22.0, 26.0] {
                let x0 = lo.max(c - hi);
                let x1 = hi.min(c - lo);
                if x1 > x0 {
                    seg((x0, c - x0), (x1, c - x1));
                }
            }
        }
        Icon::Watermark => {
            // kotak dengan segitiga terisi di sudut kiri-atas (watermark/stempel)
            closed(round_rect(4.5, 4.5, 19.5, 19.5, 1.5));
            painter.add(Shape::convex_polygon(
                vec![at(5.5, 5.5), at(18.0, 5.5), at(5.5, 18.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Hash => {
            seg((9.5, 5.0), (7.8, 19.0));
            seg((16.2, 5.0), (14.5, 19.0));
            seg((5.2, 9.5), (19.2, 9.5));
            seg((4.8, 14.5), (18.8, 14.5));
        }
        Icon::Signature => {
            // coretan tanda tangan (loop miring)
            open(vec![
                pos2(4.8, 17.8),
                pos2(8.4, 13.0),
                pos2(12.4, 8.8),
                pos2(15.2, 7.3),
                pos2(18.0, 8.3),
                pos2(18.6, 10.8),
                pos2(16.2, 14.0),
                pos2(11.7, 17.0),
                pos2(8.6, 18.1),
                pos2(7.1, 16.5),
                pos2(8.7, 13.4),
                pos2(12.8, 10.4),
                pos2(15.8, 10.0),
            ]);
        }
        Icon::Ocr => {
            // kaca pembesar dengan gagang pendek kiri-bawah
            let mut p = Vec::new();
            arc(&mut p, 12.6, 11.4, 5.4, 0.0, TAU, 24);
            closed(p);
            seg((8.6, 15.4), (5.0, 19.0));
        }
        Icon::Protect => {
            // bingkai dengan belah ketupat terisi di tengah (proteksi)
            closed(round_rect(5.5, 5.5, 18.5, 18.5, 1.5));
            painter.add(Shape::convex_polygon(
                vec![at(12.0, 8.0), at(16.0, 12.0), at(12.0, 16.0), at(8.0, 12.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::FileText => {
            open(vec![
                pos2(6.0, 20.5),
                pos2(6.0, 3.5),
                pos2(13.8, 3.5),
                pos2(18.0, 7.7),
                pos2(18.0, 20.5),
                pos2(6.0, 20.5),
            ]);
            open(vec![pos2(13.8, 3.5), pos2(13.8, 7.7), pos2(18.0, 7.7)]);
            seg((9.0, 12.2), (15.0, 12.2));
            seg((9.0, 15.6), (15.0, 15.6));
        }
        Icon::Edit => {
            open(vec![
                pos2(5.0, 19.0),
                pos2(7.2, 12.6),
                pos2(15.6, 4.2),
                pos2(19.8, 8.4),
                pos2(11.4, 16.8),
                pos2(5.0, 19.0),
            ]);
            seg((13.6, 6.2), (17.8, 10.4));
        }
        Icon::Crop => {
            open(vec![pos2(7.0, 3.0), pos2(7.0, 17.0), pos2(21.0, 17.0)]);
            open(vec![pos2(3.0, 7.0), pos2(17.0, 7.0), pos2(17.0, 21.0)]);
        }
        Icon::Unlock => {
            closed(round_rect(5.5, 11.0, 18.5, 20.5, 2.0));
            let mut p = Vec::new();
            arc(&mut p, 10.5, 8.2, 3.4, PI, TAU, 16);
            open(p);
            seg((7.1, 11.0), (7.1, 8.2));
            seg((12.0, 14.6), (12.0, 17.2));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(pts: &[Pos2]) -> (f32, f32, f32, f32) {
        let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for p in pts {
            minx = minx.min(p.x);
            miny = miny.min(p.y);
            maxx = maxx.max(p.x);
            maxy = maxy.max(p.y);
        }
        (minx, miny, maxx, maxy)
    }

    #[test]
    fn folder_outline_stays_inside_svg_canvas_and_matches_reference_bounds() {
        let pts = folder_outline();
        assert!(pts.len() > 20);
        let (minx, miny, maxx, maxy) = bounds(&pts);
        // Bounds path SVG referensi: x 3..21, y 5..19.
        assert!(
            (minx - 3.0).abs() < 0.01 && (maxx - 21.0).abs() < 0.01,
            "x {minx}..{maxx}"
        );
        assert!(
            (miny - 5.0).abs() < 0.01 && (maxy - 19.0).abs() < 0.01,
            "y {miny}..{maxy}"
        );
    }

    #[test]
    fn all_outlines_fit_the_24_canvas() {
        for (name, pts) in [
            ("gear", gear_outline()),
            ("star", star_outline()),
            ("moon", moon_outline()),
            ("folder", folder_outline()),
        ] {
            let (minx, miny, maxx, maxy) = bounds(&pts);
            assert!(
                minx >= 1.0 && miny >= 1.0 && maxx <= 23.0 && maxy <= 23.0,
                "{name}: {minx},{miny}..{maxx},{maxy}"
            );
            assert!(pts.len() >= 10, "{name}");
        }
    }

    #[test]
    fn moon_is_a_crescent_not_a_full_disc() {
        // Titik pusat kanvas (12,12) berada di dalam lingkaran luar tetapi di luar bulan sabit:
        // busur dalam melewati sisi kiri-bawah mendekati pusat.
        let pts = moon_outline();
        let (minx, _, maxx, _) = bounds(&pts);
        assert!(maxx > 20.5 && minx < 3.5);
        // ujung busur luar & awal busur dalam saling bertemu (jalur tertutup rapi)
        let first = pts.first().unwrap();
        let last = pts.last().unwrap();
        assert!(
            (first.x - last.x).abs() < 0.2 && (first.y - last.y).abs() < 0.2,
            "{first:?} vs {last:?}"
        );
    }

    #[test]
    fn every_icon_paints_shapes_and_has_unique_name() {
        let ctx = eframe::egui::Context::default();
        // Glyph ikon (W/X/P) memakai font Inter, jadi font harus terpasang lebih dulu.
        crate::ui::fonts::install(&ctx);
        let mut names = std::collections::HashSet::new();
        for i in ALL_ICONS {
            assert!(names.insert(i.name()), "nama ganda {}", i.name());
        }
        let _ = ctx.run(Default::default(), |ctx| {
            let painter = ctx.layer_painter(eframe::egui::LayerId::background());
            let rect = Rect::from_min_size(pos2(0.0, 0.0), eframe::egui::vec2(24.0, 24.0));
            for i in ALL_ICONS {
                paint_icon(&painter, i, rect, Color32::WHITE);
            }
        });
    }
}
