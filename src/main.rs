#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cleanup;
mod convert;
mod create;
mod edit;
mod env_check;
mod jobs;
mod overwrite;
mod pdf_ops;
mod platform;
mod proc_guard;
mod render;
mod store;
mod tools;
mod ui;

#[cfg(test)]
mod selftest;

use app::App;

fn app_icon() -> eframe::egui::IconData {
    let bytes = include_bytes!("../assets/ui/logo.png");
    let image = image::load_from_memory(bytes)
        .expect("assets/ui/logo.png harus valid")
        .to_rgba8();
    let (width, height) = image.dimensions();
    eframe::egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

fn arg_value(args: &[String], key: &str) -> Option<String> {
    args.iter()
        .find_map(|a| a.strip_prefix(key).map(|s| s.to_string()))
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
        page: arg_value(args, "--page=")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0),
        shot: arg_value(args, "--shot=").map(std::path::PathBuf::from),
    })
}

/// Application shell beta (default launch).
/// Contoh: `pdf-studio --theme=dark --page=settings --size=900x600 --shot=C:\out.png`
fn shell_options(args: &[String]) -> Option<ui::shell::ShellOptions> {
    if args.iter().any(|a| a == "--legacy" || a == "--gallery") {
        return None;
    }
    Some(ui::shell::ShellOptions {
        mode: arg_value(args, "--theme=").and_then(|s| ui::theme::ThemeMode::from_code(&s)),
        page: arg_value(args, "--page=")
            .and_then(|s| ui::shell::Page::from_arg(&s))
            .unwrap_or(ui::shell::Page::Dashboard),
        shot: arg_value(args, "--shot=").map(std::path::PathBuf::from),
        help_open: args.iter().any(|a| a == "--help-open"),
        demo: arg_value(args, "--demo=")
            .map(|s| s.split(',').map(|x| x.to_string()).collect())
            .unwrap_or_default(),
        shot_delay: arg_value(args, "--shot-delay=")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0),
        open_pdf: arg_value(args, "--open=").map(std::path::PathBuf::from),
    })
}

fn main() -> eframe::Result {
    // Semua proses anak (Tesseract/LibreOffice/Argos/browser/Ghostscript) ikut
    // job object ini; bila PDF Studio keluar, anak yang masih aktif dihentikan.
    proc_guard::install();
    let args: Vec<String> = std::env::args().collect();

    if let Some(opt) = shell_options(&args) {
        let size = size_arg(&args).unwrap_or(ui::shell::WINDOW_DEFAULT);
        let options = eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size(size)
                .with_min_inner_size(ui::shell::WINDOW_MIN)
                .with_title("PDF Studio")
                .with_icon(app_icon()),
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
                .with_title("PDF Studio - Galeri Komponen")
                .with_icon(app_icon()),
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
            .with_title("PDF Studio - Toolkit PDF Lokal")
            .with_icon(app_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "PDF Studio",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
