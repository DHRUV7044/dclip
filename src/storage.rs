use crate::model::HistoryStore;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Returns the default history file path: `~/.local/share/dclip/history.json`.
pub fn history_path() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("dclip").join("history.json")
}

/// Loads `HistoryStore` from `path`, returning an empty store if the file
/// does not exist or cannot be parsed.
pub fn load_history(path: &Path) -> HistoryStore {
    let Ok(contents) = fs::read_to_string(path) else {
        return HistoryStore::new();
    };
    serde_json::from_str(&contents).unwrap_or_else(|_| HistoryStore::new())
}

/// Atomically saves `store` to `path` by writing to a `.tmp` sibling file
/// and renaming it into place.
pub fn save_history(path: &Path, store: &HistoryStore) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let tmp_path = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(store)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    fs::write(&tmp_path, json)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_history_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir()
            .join(format!("dclip-test-{nanos}"))
            .join("history.json")
    }

    #[test]
    fn save_and_load_round_trip() {
        let path = temp_history_path();
        let mut store = HistoryStore::new();
        store.add_entry("hello world".to_string());

        save_history(&path, &store).expect("save should succeed");
        let loaded = load_history(&path);
        assert_eq!(loaded, store);

        if let Some(parent) = path.parent() {
            let _ = fs::remove_dir_all(parent);
        }
    }
}
