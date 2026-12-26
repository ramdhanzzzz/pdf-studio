// Fungsi khusus platform (Windows): menampilkan file/folder di File Explorer.
// Tidak dipanggil dari tes (membuka jendela Explorer).
use std::path::Path;
use std::process::Command;

/// Tampilkan `target` di Explorer: file → disorot di foldernya, folder → dibuka.
/// Mengembalikan pesan Indonesia bila gagal.
pub fn reveal_in_explorer(target: &Path) -> Result<(), String> {
    if !target.exists() {
        // Bila file belum/tidak ada, buka folder induknya bila ada.
        if let Some(parent) = target.parent().filter(|p| p.exists()) {
            return spawn_explorer(&[parent.as_os_str().to_owned()]);
        }
        return Err(format!("Lokasi tidak ditemukan: {}", target.display()));
    }
    if target.is_dir() {
        spawn_explorer(&[target.as_os_str().to_owned()])
    } else {
        let mut arg = std::ffi::OsString::from("/select,");
        arg.push(target.as_os_str());
        spawn_explorer(&[arg])
    }
}

fn spawn_explorer(args: &[std::ffi::OsString]) -> Result<(), String> {
    Command::new("explorer.exe")
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Gagal membuka File Explorer: {e}"))
}
