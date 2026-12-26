#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod convert;
mod create;
mod env_check;
mod pdf_ops;
mod render;
mod tools;
mod ui;

#[cfg(test)]
mod selftest;

use app::App;

fn arg_value(args: &[String], key: &str) -> Option<String> {
    args.iter().find_map(|a| a.strip_prefix(key).map(|s| s.to_string()))
}

/// `--size=1280x800` → ukuran jendela (hanya untuk pemeriksaan visual/pengujian).
fn size_arg(args: &[String]) -> Option<[f32; 2]> {
    let v = arg_value(args, "--size=")?;
    let (w, h) = v.split_once('x')?;
    Some([w.parse().ok()?, h.parse().ok()?])
}

/// Opsi galeri komponen (pemeriksaan visual design system; bukan fitur pengguna).
/// Contoh: `pdf-studio --gallery --theme=dark --page=1 --shot=C:\out.png`
fn gallery_options(args: &[String]) -> Option<ui::gallery::GalleryOptions> {
    if !args.iter().any(|a| a == "--gallery") {
        return None;
    }
    Some(ui::gallery::GalleryOptions {
        mode: arg_value(args, "--theme=").and_then(|s| ui::theme::ThemeMode::from_code(&s)),
        page: arg_value(args, "--page=").and_then(|s| s.parse().ok()).unwrap_or(0),
        shot: arg_value(args, "--shot=").map(std::path::PathBuf::from),
    })
}

/// Application shell baru (F3). Default aplikasi tetap UI lama sampai fitur setara.
/// Contoh: `pdf-studio --shell --theme=dark --page=settings --size=900x600 --shot=C:\out.png`
fn shell_options(args: &[String]) -> Option<ui::shell::ShellOptions> {
    if !args.iter().any(|a| a == "--shell") {
        return None;
    }
    Some(ui::shell::ShellOptions {
        mode: arg_value(args, "--theme=").and_then(|s| ui::theme::ThemeMode::from_code(&s)),
        page: arg_value(args, "--page=").and_then(|s| ui::shell::Page::from_arg(&s)).unwrap_or(ui::shell::Page::Dashboard),
        shot: arg_value(args, "--shot=").map(std::path::PathBuf::from),
        help_open: args.iter().any(|a| a == "--help-open"),
    })
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();

    if let Some(opt) = shell_options(&args) {
        let size = size_arg(&args).unwrap_or(ui::shell::WINDOW_DEFAULT);
        let options = eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size(size)
                .with_min_inner_size(ui::shell::WINDOW_MIN)
                .with_title("PDF Studio"),
            ..Default::default()
        };
        return eframe::run_native(
            "PDF Studio Shell",
            options,
            Box::new(move |cc| Ok(Box::new(ui::shell::Shell::new(&cc.egui_ctx, opt)))),
        );
    }

    if let Some(opt) = gallery_options(&args) {
        let size = size_arg(&args).unwrap_or([1280.0, 800.0]);
        let options = eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size(size)
                .with_min_inner_size([900.0, 600.0])
                .with_title("PDF Studio - Galeri Komponen"),
            ..Default::default()
        };
        return eframe::run_native(
            "PDF Studio Gallery",
            options,
            Box::new(move |cc| Ok(Box::new(ui::gallery::Gallery::new(cc, opt)))),
        );
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 780.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("PDF Studio - Toolkit PDF Lokal"),
        ..Default::default()
    };
    eframe::run_native(
        "PDF Studio",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
