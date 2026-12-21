use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::storage;

const POLL_INTERVAL: Duration = Duration::from_millis(500);

/// Polls the Wayland clipboard every 500ms and records new text entries.
pub fn run() {
    let mut last_text: Option<String> = None;

    loop {
        match read_clipboard() {
            Ok(Some(text)) if !text.is_empty() => {
                if last_text.as_deref() != Some(text.as_str()) {
                    let path = storage::history_path();
                    let mut store = storage::load_history(&path);
                    store.add_entry(text.clone());
                    if let Err(err) = storage::save_history(&path, &store) {
                        eprintln!("dclip daemon: failed to save history: {err}");
                    }
                    last_text = Some(text);
                }
            }
            Ok(_) => {}
            Err(err) => {
                eprintln!("dclip daemon: clipboard read error: {err}");
            }
        }

        thread::sleep(POLL_INTERVAL);
    }
}

fn read_clipboard() -> std::io::Result<Option<String>> {
    let output = Command::new("wl-paste")
        .args(["--no-newline", "--type", "text/plain"])
        .output()?;

    if !output.status.success() {
        return Ok(None);
    }

    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok(Some(text))
}
