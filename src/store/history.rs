use super::SCHEMA_VERSION;
use serde::{Deserialize, Serialize};

pub const HISTORY_LIMIT: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HistoryStatus {
    Success,
    Failed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryRecord {
    pub id: String,
    pub tool_id: String,
    pub operation_name: String,
    pub source_name: Option<String>,
    pub source_path: Option<String>,
    pub output_path: Option<String>,
    /// Daftar file keluaran nyata untuk multi-output (Split/PDF→JPG); kosong untuk output tunggal.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub output_files: Vec<String>,
    pub status: HistoryStatus,
    pub timestamp: String,
    pub output_size_bytes: Option<u64>,
    pub message: String,
}

impl Default for HistoryRecord {
    fn default() -> Self {
        Self {
            id: String::new(),
            tool_id: "unknown".to_string(),
            operation_name: "Operasi".to_string(),
            source_name: None,
            source_path: None,
            output_path: None,
            output_files: Vec::new(),
            status: HistoryStatus::Failed,
            timestamp: chrono::Utc::now().to_rfc3339(),
            output_size_bytes: None,
            message: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryStore {
    pub schema_version: u32,
    pub records: Vec<HistoryRecord>,
}

impl Default for HistoryStore {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            records: Vec::new(),
        }
    }
}

impl HistoryStore {
    pub fn normalize(&mut self) {
        if self.schema_version == 0 {
            self.schema_version = SCHEMA_VERSION;
        }
        self.records
            .retain(|r| !r.id.is_empty() && !r.tool_id.is_empty());
        self.records.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        self.records.truncate(HISTORY_LIMIT);
    }

    pub fn push_newest(&mut self, mut record: HistoryRecord) {
        if record.id.is_empty() {
            record.id = chrono::Utc::now().format("%Y%m%dT%H%M%S%.9fZ").to_string();
        }
        if record.timestamp.is_empty() {
            record.timestamp = chrono::Utc::now().to_rfc3339();
        }
        self.records.insert(0, record);
        self.normalize();
    }

    pub fn set_status_and_size(&mut self, id: &str, status: HistoryStatus, size: Option<u64>) {
        if let Some(r) = self.records.iter_mut().find(|r| r.id == id) {
            r.status = status;
            r.output_size_bytes = size;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(i: usize) -> HistoryRecord {
        HistoryRecord {
            id: format!("id{i}"),
            tool_id: "merge_pdf".into(),
            operation_name: "Gabung PDF".into(),
            source_name: Some(format!("a{i}.pdf")),
            source_path: Some(format!("C:\\a{i}.pdf")),
            output_path: Some(format!("C:\\hasil{i}.pdf")),
            output_files: Vec::new(),
            status: HistoryStatus::Success,
            timestamp: chrono::TimeZone::timestamp_opt(&chrono::Utc, 1_800_000_000 + i as i64, 0)
                .unwrap()
                .to_rfc3339(),
            output_size_bytes: Some(i as u64 * 1024),
            message: format!("Berhasil {i}"),
        }
    }

    #[test]
    fn newest_is_top_and_limit_is_100() {
        let mut h = HistoryStore::default();
        for i in 0..150 {
            h.push_newest(rec(i));
        }
        assert_eq!(h.records.len(), HISTORY_LIMIT);
        assert_eq!(h.records[0].id, "id149");
        assert_eq!(h.records[99].id, "id50");
    }

    #[test]
    fn normalize_drops_invalid_records_and_invalidates_no_schema() {
        let mut h = HistoryStore {
            schema_version: 0,
            records: vec![HistoryRecord::default()],
        };
        h.normalize();
        assert_eq!(h.schema_version, SCHEMA_VERSION);
        assert!(
            h.records.is_empty(),
            "record default tidak boleh lolos tanpa id"
        );
    }
}
