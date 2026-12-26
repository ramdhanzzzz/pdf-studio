use super::SCHEMA_VERSION;
use serde::{Deserialize, Serialize};

/// Tool favorit memakai ID stabil (UUID internal), bukan nama tampilan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FavoriteTool {
    pub tool_id: String,
    pub favorited_at: String,
}

impl Default for FavoriteTool {
    fn default() -> Self {
        Self {
            tool_id: String::new(),
            favorited_at: chrono::Utc::now().to_rfc3339(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FavoritesStore {
    pub schema_version: u32,
    pub favorites: Vec<FavoriteTool>,
}

impl Default for FavoritesStore {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            favorites: Vec::new(),
        }
    }
}

impl FavoritesStore {
    pub fn normalize(&mut self) {
        if self.schema_version == 0 {
            self.schema_version = SCHEMA_VERSION;
        }
        // ID yang tidak dikenal (mis. dari versi lain / data rusak) diabaikan, bukan ditampilkan.
        self.favorites
            .retain(|f| !f.tool_id.is_empty() && crate::tools::is_known_tool_id(&f.tool_id));
        let mut seen = std::collections::HashSet::new();
        self.favorites.retain(|f| seen.insert(f.tool_id.clone()));
    }

    pub fn is_favorite(&self, tool_id: &str) -> bool {
        self.favorites.iter().any(|f| f.tool_id == tool_id)
    }

    pub fn toggle(&mut self, tool_id: &str) -> bool {
        if !crate::tools::is_known_tool_id(tool_id) {
            return false;
        }
        if let Some(i) = self.favorites.iter().position(|f| f.tool_id == tool_id) {
            self.favorites.remove(i);
            false
        } else {
            self.favorites.push(FavoriteTool {
                tool_id: tool_id.to_string(),
                favorited_at: chrono::Utc::now().to_rfc3339(),
            });
            true
        }
    }

    pub fn remove(&mut self, tool_id: &str) {
        self.favorites.retain(|f| f.tool_id != tool_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_add_remove_and_duplicate_normalization() {
        let mut f = FavoritesStore::default();
        assert!(f.toggle("merge_pdf"));
        assert!(f.is_favorite("merge_pdf"));
        assert!(!f.toggle("merge_pdf"));
        assert!(!f.is_favorite("merge_pdf"));
        f.toggle("compress_pdf");
        f.toggle("compress_pdf");
        f.toggle("compress_pdf");
        assert_eq!(f.favorites.len(), 1);
        f.normalize();
        assert_eq!(f.favorites.len(), 1);
    }

    #[test]
    fn unknown_tool_ids_are_ignored_on_toggle_and_normalize() {
        let mut f = FavoritesStore::default();
        assert!(!f.toggle("tidak_dikenal"));
        assert!(f.favorites.is_empty());
        f.favorites.push(FavoriteTool {
            tool_id: "tool_masa_depan".into(),
            favorited_at: "2026-01-01T00:00:00Z".into(),
        });
        f.favorites.push(FavoriteTool {
            tool_id: "merge_pdf".into(),
            favorited_at: "2026-01-01T00:00:00Z".into(),
        });
        f.normalize();
        assert_eq!(f.favorites.len(), 1);
        assert!(f.is_favorite("merge_pdf"));
        assert!(!f.is_favorite("tool_masa_depan"));
    }

    #[test]
    fn favorites_add_remove_survive_reload_through_manager() {
        use crate::store::StoreManager;
        let dir = std::env::temp_dir().join(format!("pdfstudio_fav_reload_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut m = StoreManager::load_from(dir.clone());
        assert!(m.toggle_favorite("split_pdf").unwrap());
        assert!(m.toggle_favorite("merge_pdf").unwrap());
        assert!(m.remove_favorite("split_pdf").is_ok());
        // Simulasi restart: manager baru membaca file yang sama.
        let m2 = StoreManager::load_from(dir.clone());
        assert!(!m2.favorites.is_favorite("split_pdf"));
        assert!(m2.favorites.is_favorite("merge_pdf"));
        let raw = std::fs::read_to_string(dir.join("favorites.json")).unwrap();
        assert!(raw.contains("merge_pdf"));
        assert!(!raw.contains("split_pdf"));
        // Hapus semua lalu reload: tetap kosong.
        let mut m3 = StoreManager::load_from(dir.clone());
        m3.remove_favorite("merge_pdf").unwrap();
        let m4 = StoreManager::load_from(dir.clone());
        assert!(m4.favorites.favorites.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
