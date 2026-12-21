use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_UNPINNED: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub id: u64,
    pub content: String,
    pub timestamp: u64,
    pub pinned: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryStore {
    pub entries: Vec<ClipboardEntry>,
    pub next_id: u64,
}

impl HistoryStore {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 1,
        }
    }

    /// Add a new clipboard entry.
    ///
    /// Ignores empty or whitespace-only content. If an entry with the same
    /// content already exists, its `pinned` status is preserved, it is moved
    /// to the front, and its timestamp is updated. Unpinned entries are capped
    /// at `MAX_UNPINNED`, while all pinned entries are preserved.
    pub fn add_entry(&mut self, content: String) {
        if content.trim().is_empty() {
            return;
        }

        let now = current_timestamp();

        let existing_pinned = if let Some(pos) = self.entries.iter().position(|e| e.content == content)
        {
            let existing = self.entries.remove(pos);
            existing.pinned
        } else {
            false
        };

        let id = if self.next_id == 0 { 1 } else { self.next_id };
        self.next_id = id.saturating_add(1);

        let entry = ClipboardEntry {
            id,
            content,
            timestamp: now,
            pinned: existing_pinned,
        };

        self.entries.insert(0, entry);
        self.enforce_unpinned_limit();
    }

    /// Toggle the `pinned` state of the entry with the given `id`.
    pub fn toggle_pin(&mut self, id: u64) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.pinned = !entry.pinned;
        }
    }

    /// Delete the entry with the given `id`.
    pub fn delete(&mut self, id: u64) {
        self.entries.retain(|e| e.id != id);
    }

    /// Remove all unpinned entries while keeping pinned ones.
    pub fn clear_unpinned(&mut self) {
        self.entries.retain(|e| e.pinned);
    }

    /// Return entries ordered with pinned items first, then most recent,
    /// filtered by a case-insensitive substring match on `query`.
    pub fn ordered_entries(&self, query: &str) -> Vec<&ClipboardEntry> {
        let query_lower = query.to_lowercase();
        let mut result: Vec<&ClipboardEntry> = self
            .entries
            .iter()
            .filter(|e| {
                query_lower.is_empty() || e.content.to_lowercase().contains(&query_lower)
            })
            .collect();

        result.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.timestamp.cmp(&a.timestamp))
        });

        result
    }

    fn enforce_unpinned_limit(&mut self) {
        let mut unpinned_count = 0usize;
        self.entries.retain(|e| {
            if e.pinned {
                true
            } else {
                unpinned_count += 1;
                unpinned_count <= MAX_UNPINNED
            }
        });
    }
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_empty_and_whitespace() {
        let mut store = HistoryStore::new();
        store.add_entry("".to_string());
        store.add_entry("   \n\t  ".to_string());
        assert!(store.entries.is_empty());
    }

    #[test]
    fn deduplicates_and_preserves_pinned() {
        let mut store = HistoryStore::new();
        store.add_entry("first".to_string());
        let id = store.entries[0].id;
        store.toggle_pin(id);
        store.add_entry("second".to_string());
        store.add_entry("first".to_string());

        assert_eq!(store.entries.len(), 2);
        assert_eq!(store.entries[0].content, "first");
        assert!(store.entries[0].pinned);
        assert_eq!(store.entries[1].content, "second");
    }

    #[test]
    fn caps_unpinned_at_max_while_preserving_pinned() {
        let mut store = HistoryStore::new();
        store.add_entry("pinned-item".to_string());
        let pinned_id = store.entries[0].id;
        store.toggle_pin(pinned_id);

        for i in 0..60 {
            store.add_entry(format!("item-{i}"));
        }

        let pinned_count = store.entries.iter().filter(|e| e.pinned).count();
        let unpinned_count = store.entries.iter().filter(|e| !e.pinned).count();
        assert_eq!(pinned_count, 1);
        assert_eq!(unpinned_count, MAX_UNPINNED);
    }

    #[test]
    fn ordered_entries_pinned_first_and_filtered() {
        let mut store = HistoryStore::new();
        store.add_entry("Alpha".to_string());
        store.add_entry("Beta".to_string());
        let alpha_id = store.entries.iter().find(|e| e.content == "Alpha").unwrap().id;
        store.toggle_pin(alpha_id);

        let all = store.ordered_entries("");
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].content, "Alpha");
        assert_eq!(all[1].content, "Beta");

        let filtered = store.ordered_entries("bet");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].content, "Beta");
    }
}
