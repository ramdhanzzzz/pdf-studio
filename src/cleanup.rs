// Daftar folder staging/temporary milik job yang sedang berjalan. Bila
// aplikasi ditutup paksa saat job aktif, `on_exit` menghentikan proses anak
// lalu menghapus path yang terdaftar agar tidak ada sisa folder sementara.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static PATHS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);

pub fn register(path: &Path) {
    if let Ok(mut paths) = PATHS.lock() {
        if !paths.iter().any(|p| p == path) {
            paths.push(path.to_path_buf());
        }
    }
}

pub fn unregister(path: &Path) {
    if let Ok(mut paths) = PATHS.lock() {
        paths.retain(|p| p != path);
    }
}

pub fn begin_shutdown() {
    SHUTTING_DOWN.store(true, Ordering::SeqCst);
}

pub fn reset_for_new_app() {
    SHUTTING_DOWN.store(false, Ordering::SeqCst);
}

pub fn is_shutting_down() -> bool {
    SHUTTING_DOWN.load(Ordering::SeqCst)
}

/// Hapus semua path terdaftar dengan beberapa percobaan singkat; proses anak
/// yang baru dihentikan kadang masih melepas handle file beberapa milidetik.
pub fn remove_all_registered() {
    let paths: Vec<PathBuf> = match PATHS.lock() {
        Ok(mut paths) => std::mem::take(&mut *paths),
        Err(_) => return,
    };
    for path in paths {
        remove_with_retry(&path);
    }
}

fn remove_with_retry(path: &Path) {
    for attempt in 0..20 {
        let removed = match std::fs::remove_dir_all(path) {
            Ok(()) => true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
            Err(_) if path.is_file() => match std::fs::remove_file(path) {
                Ok(()) => true,
                Err(error) => error.kind() == std::io::ErrorKind::NotFound,
            },
            Err(_) => false,
        };
        if removed {
            return;
        }
        if attempt < 19 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registered_paths_are_removed_and_unregistered_paths_stay() {
        let base =
            std::env::temp_dir().join(format!("pdfstudio_cleanup_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let stage = base.join("stage");
        let keep = base.join("keep");
        std::fs::create_dir_all(&stage).unwrap();
        std::fs::write(stage.join("partial.pdf"), b"partial").unwrap();
        std::fs::create_dir_all(&keep).unwrap();
        register(&stage);
        register(&keep);
        unregister(&keep);
        remove_all_registered();
        assert!(
            !stage.exists(),
            "registered stage directory must be removed"
        );
        assert!(keep.is_dir(), "unregistered path must stay untouched");
        let _ = std::fs::remove_dir_all(&base);
    }
}
