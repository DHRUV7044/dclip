use dclip::model::HistoryStore;
use dclip::storage::{load_history, save_history};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir_for(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    std::env::temp_dir().join(format!("dclip-adv-{name}-{pid}-{nanos}"))
}

#[test]
fn oversized_payload_and_empty_whitespace_entries() {
    let dir = temp_dir_for("oversized");
    let path = dir.join("history.json");

    let mut store = HistoryStore::new();

    // Empty and whitespace-only entries must be ignored
    store.add_entry(String::new());
    store.add_entry("   ".to_string());
    store.add_entry("\t\n\r\u{00A0}".to_string());
    assert!(store.entries.is_empty());

    // 2MB payload
    let two_mb = "A".repeat(2 * 1024 * 1024);
    store.add_entry(two_mb.clone());
    assert_eq!(store.entries.len(), 1);
    assert_eq!(store.entries[0].content.len(), 2 * 1024 * 1024);

    save_history(&path, &store).expect("saving 2MB payload should succeed");
    let loaded = load_history(&path);
    assert_eq!(loaded.entries.len(), 1);
    assert_eq!(loaded.entries[0].content, two_mb);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn special_chars_null_bytes_and_unicode_emoji() {
    let dir = temp_dir_for("unicode");
    let path = dir.join("history.json");

    let mut store = HistoryStore::new();
    let payloads = vec![
        "null\0byte\0inside",
        "emoji 🚀🔥🦀👨‍👩‍👧‍👦🎉",
        "rtl العربية עברית",
        "quotes \"double\" 'single' \\backslash\\ /slash/",
        "control\x01\x02\x07\x1b[31mred\x1b[0m",
        "multiline\nline2\r\nline3\ttab",
    ];

    for p in &payloads {
        store.add_entry((*p).to_string());
    }
    assert_eq!(store.entries.len(), payloads.len());

    save_history(&path, &store).expect("saving special chars should succeed");
    let loaded = load_history(&path);
    assert_eq!(loaded, store);

    // Verify case-insensitive search with unicode/special chars does not panic
    let results = loaded.ordered_entries("🦀");
    assert_eq!(results.len(), 1);
    assert!(results[0].content.contains("🚀"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn concurrent_rapid_save_and_load_history() {
    let dir = temp_dir_for("concurrent");
    fs::create_dir_all(&dir).expect("create temp dir");
    let path = Arc::new(dir.join("history.json"));

    let mut handles = Vec::new();

    for t in 0..4 {
        let p = Arc::clone(&path);
        handles.push(thread::spawn(move || {
            for i in 0..25 {
                let mut store = HistoryStore::new();
                store.add_entry(format!("thread-{t}-entry-{i}"));
                // Concurrent renames on the same .json.tmp may contend, so ignore transient
                // NotFound/AlreadyExists if another thread renamed it, but never panic.
                let _ = save_history(&p, &store);
                let loaded = load_history(&p);
                // Loaded store must always be valid (either empty fallback or a valid entry)
                if !loaded.entries.is_empty() {
                    assert!(loaded.entries[0].content.starts_with("thread-"));
                }
            }
        }));
    }

    for h in handles {
        h.join().expect("thread should not panic");
    }

    // Final sequential save & load must succeed cleanly
    let mut final_store = HistoryStore::new();
    final_store.add_entry("final-entry".to_string());
    save_history(&path, &final_store).expect("final save should succeed");
    let loaded = load_history(&path);
    assert_eq!(loaded, final_store);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn corrupt_json_recovery_in_load_history() {
    let dir = temp_dir_for("corrupt");
    fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("history.json");

    let corrupt_inputs: &[&[u8]] = &[
        b"",
        b"{",
        b"{\"entries\": [{\"id\": 1, \"content\": \"unterminated",
        b"not json at all!!!",
        b"{\"entries\": \"wrong_type\", \"next_id\": -5}",
        b"\xFF\xFE\x00\x01\x80\x99",
    ];

    for raw in corrupt_inputs {
        fs::write(&path, raw).expect("write corrupt fixture");
        let recovered = load_history(&path);
        assert!(
            recovered.entries.is_empty(),
            "corrupt input should recover to empty store"
        );
        assert_eq!(recovered.next_id, 1);
    }

    let _ = fs::remove_dir_all(&dir);
}
