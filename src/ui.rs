use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use eframe::egui;

use crate::model::HistoryStore;
use crate::storage;

const WINDOW_WIDTH: f32 = 420.0;
const WINDOW_HEIGHT: f32 = 520.0;
const PREVIEW_MAX_CHARS: usize = 60;

/// Launches the floating dark-themed clipboard history popup.
pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .with_always_on_top()
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "dclip",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(DclipApp::new()))
        }),
    )
}

struct DclipApp {
    history_path: PathBuf,
    store: HistoryStore,
    query: String,
    selected: usize,
    first_frame: bool,
}

impl DclipApp {
    fn new() -> Self {
        let history_path = storage::history_path();
        let store = storage::load_history(&history_path);
        Self {
            history_path,
            store,
            query: String::new(),
            selected: 0,
            first_frame: true,
        }
    }

    fn persist(&self) {
        if let Err(err) = storage::save_history(&self.history_path, &self.store) {
            eprintln!("dclip ui: failed to save history: {err}");
        }
    }
}

enum RowAction {
    Copy(String),
    TogglePin(u64),
    Delete(u64),
}

impl eframe::App for DclipApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let entries: Vec<_> = self
            .store
            .ordered_entries(&self.query)
            .into_iter()
            .cloned()
            .collect();
        let entry_count = entries.len();
        if entry_count == 0 {
            self.selected = 0;
        } else if self.selected >= entry_count {
            self.selected = entry_count - 1;
        }

        let mut close_requested = false;
        let mut copy_text: Option<String> = None;

        ctx.input(|i| {
            if i.key_pressed(egui::Key::Escape) {
                close_requested = true;
            } else if i.key_pressed(egui::Key::ArrowUp) {
                self.selected = self.selected.saturating_sub(1);
            } else if i.key_pressed(egui::Key::ArrowDown) && entry_count > 0 {
                self.selected = (self.selected + 1).min(entry_count - 1);
            } else if i.key_pressed(egui::Key::Enter) {
                if let Some(entry) = entries.get(self.selected) {
                    copy_text = Some(entry.content.clone());
                    close_requested = true;
                }
            }
        });

        let mut row_action: Option<RowAction> = None;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Search clipboard history...")
                        .desired_width(ui.available_width() - 75.0),
                );
                if self.first_frame {
                    search.request_focus();
                    self.first_frame = false;
                }
                if search.changed() {
                    self.selected = 0;
                }

                if ui.button("Clear all").clicked() {
                    self.store.clear_unpinned();
                    self.persist();
                    self.selected = 0;
                }
            });

            ui.separator();

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if entries.is_empty() {
                        ui.centered_and_justified(|ui| {
                            ui.label("No clipboard entries");
                        });
                        return;
                    }

                    for (idx, entry) in entries.iter().enumerate() {
                        let is_selected = idx == self.selected;
                        let preview = truncate_preview(&entry.content, PREVIEW_MAX_CHARS);

                        ui.horizontal(|ui| {
                            let label = if entry.pinned {
                                format!("📌 {preview}")
                            } else {
                                preview
                            };

                            let response = ui.selectable_label(is_selected, label);
                            if response.clicked() {
                                row_action = Some(RowAction::Copy(entry.content.clone()));
                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Delete").clicked() {
                                        row_action = Some(RowAction::Delete(entry.id));
                                    }
                                    let pin_label = if entry.pinned { "Unpin" } else { "Pin" };
                                    if ui.small_button(pin_label).clicked() {
                                        row_action = Some(RowAction::TogglePin(entry.id));
                                    }
                                },
                            );
                        });
                    }
                });
        });

        if let Some(action) = row_action {
            match action {
                RowAction::Copy(text) => {
                    copy_text = Some(text);
                    close_requested = true;
                }
                RowAction::TogglePin(id) => {
                    self.store.toggle_pin(id);
                    self.persist();
                }
                RowAction::Delete(id) => {
                    self.store.delete(id);
                    self.persist();
                }
            }
        }

        if let Some(text) = copy_text {
            copy_to_clipboard(&text);
        }

        if close_requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn truncate_preview(text: &str, max_chars: usize) -> String {
    let single_line: String = text
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .take(max_chars + 1)
        .collect();

    if single_line.chars().count() > max_chars {
        let truncated: String = single_line.chars().take(max_chars).collect();
        format!("{truncated}...")
    } else {
        single_line
    }
}

fn copy_to_clipboard(text: &str) {
    let Ok(mut child) = Command::new("wl-copy").stdin(Stdio::piped()).spawn() else {
        eprintln!("dclip ui: failed to spawn wl-copy");
        return;
    };

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }

    let _ = child.wait();
}
