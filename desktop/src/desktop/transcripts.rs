use super::{Desktop, hint, section};
use crate::{
    settings::{self, HistoryEntry},
    ui::{button::Button, input::Input, progress::Progress, switch::Switch},
};
use rune::{El, TextEdit, Tx, col, row, text};
use rune_ui_style::{ButtonVariant, Size, Theme};
use std::{
    collections::HashSet,
    path::PathBuf,
    time::{Duration, Instant},
};

const AUDIO: &[&str] = &["mp3", "wav", "m4a", "aac", "mp4", "flac", "ogg", "oga"];

#[derive(Default)]
pub(super) struct Transcripts {
    selected: Option<PathBuf>,
    busy: bool,
    canceling: bool,
    cleanup: Option<bool>,
    stage: String,
    amount: f32,
    result: Option<HistoryEntry>,
    original: bool,
    error: Option<String>,
    entries: Vec<HistoryEntry>,
    query: TextEdit,
    expanded: HashSet<String>,
    confirming: bool,
    pending: Option<(HistoryEntry, Instant)>,
}

impl Transcripts {
    pub(super) fn select(&mut self, path: PathBuf) {
        if self.busy {
            return;
        }
        if !path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| AUDIO.contains(&s.to_lowercase().as_str()))
        {
            self.error = Some("Murmur cannot read this file type.".into());
            return;
        }
        self.selected = Some(path);
        self.result = None;
        self.error = None;
    }
    pub(super) fn progress(&mut self, stage: String, amount: f32) {
        if self.busy {
            self.stage = stage;
            self.amount = amount.clamp(0.0, 1.0);
        }
    }
    pub(super) fn finish(&mut self, result: Result<HistoryEntry, String>) {
        self.busy = false;
        self.canceling = false;
        self.original = false;
        match result {
            Ok(entry) => {
                self.result = Some(entry);
                self.error = None;
                self.refresh();
            }
            Err(error) => {
                self.error = Some(if error == "Cancelled" {
                    "Transcription canceled".into()
                } else {
                    error
                })
            }
        }
    }
    pub(super) fn refresh(&mut self) {
        let mut entries = settings::read_history(200).unwrap_or_default();
        self.exclude_pending(&mut entries);
        self.entries = entries;
    }
    fn exclude_pending(&self, entries: &mut Vec<HistoryEntry>) {
        if let Some((entry, _)) = &self.pending {
            entries.retain(|item| item.id != entry.id);
        }
    }
    pub(super) fn tick(&mut self, tx: &mut Tx) -> bool {
        if let Some((_, due)) = &self.pending {
            if let Some(remaining) = due.checked_duration_since(Instant::now()) {
                tx.wake_after(remaining);
            } else {
                self.commit_delete();
                return true;
            }
        }
        false
    }
    pub(super) fn commit_delete(&mut self) {
        if let Some((entry, _)) = self.pending.take() {
            if let Err(error) = settings::delete_history(&entry.id) {
                self.error = Some(format!("Could not delete the transcript. {error}"));
                self.refresh();
            }
        }
    }
    pub(super) fn undo(&mut self) {
        if self.pending.take().is_some() {
            self.refresh();
        }
    }
    fn delete(&mut self, id: &str) {
        self.commit_delete();
        if let Some(index) = self.entries.iter().position(|entry| entry.id == id) {
            let entry = self.entries.remove(index);
            self.expanded.remove(id);
            self.pending = Some((entry, Instant::now() + Duration::from_secs(10)));
        }
    }
}

fn words(t: &Theme, value: impl Into<String>) -> El {
    text(value)
        .font(t.ty.md)
        .color(t.ink())
        .wrap()
        .min_w(0.0)
        .w_full()
}
fn button(key: impl Into<String>, label: impl Into<String>) -> Button<Desktop> {
    Button::new(key, label)
        .variant(ButtonVariant::Secondary)
        .size(Size::Sm)
}
fn copy(s: &mut Desktop, value: &str) {
    match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(value.to_owned())) {
        Ok(()) => s.notice("Copied to clipboard"),
        Err(error) => s.notice(format!("Could not copy to the clipboard. {error}")),
    }
}
fn pick(s: &mut Desktop) {
    if let Some(path) = rfd::FileDialog::new()
        .set_title("Choose an audio file")
        .add_filter("Audio", AUDIO)
        .pick_file()
    {
        s.transcripts.select(path);
    }
}

fn csv_field(value: &str) -> std::borrow::Cow<'_, str> {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\"")).into()
    } else {
        value.into()
    }
}

fn history_csv(entries: &[HistoryEntry]) -> String {
    use std::fmt::Write;
    let mut csv =
        String::from("\u{feff}id,timestamp,raw,cleaned,sttMs,llmMs,totalMs,cleanupUsed\r\n");
    for entry in entries {
        write!(
            csv,
            "{},{},{},{},{},{},{},{}\r\n",
            csv_field(&entry.id),
            csv_field(&entry.timestamp),
            csv_field(&entry.raw),
            csv_field(&entry.cleaned),
            entry.stt_ms,
            entry.llm_ms,
            entry.total_ms,
            entry.cleanup_used,
        )
        .unwrap();
    }
    csv
}

pub(super) fn export_button(s: &Desktop, t: &Theme) -> El {
    button("history-export", "Export CSV")
        .disabled(s.transcripts.entries.is_empty())
        .on_press(export)
        .build(t)
}

fn export(s: &mut Desktop) {
    let mut entries = match settings::read_history(usize::MAX) {
        Ok(entries) => entries,
        Err(error) => return s.notice(format!("Could not read history. {error}")),
    };
    s.transcripts.exclude_pending(&mut entries);
    if entries.is_empty() {
        s.notice("There is no history to export.");
        return;
    }
    let (now, _) = settings::now_rfc3339();
    let name = format!("murmur-history-{}.csv", now.get(..10).unwrap_or("export"));
    let Some(path) = rfd::FileDialog::new()
        .set_title("Export history")
        .add_filter("CSV", &["csv"])
        .set_file_name(name)
        .save_file()
    else {
        return;
    };
    match std::fs::write(&path, history_csv(&entries)) {
        Ok(()) => s.notice(format!(
            "Exported {} transcripts to {}",
            entries.len(),
            path.display()
        )),
        Err(error) => s.notice(format!("Could not export the history. {error}")),
    }
}

pub(super) fn transcribe(s: &Desktop, t: &Theme) -> El {
    let f = &s.transcripts;
    let cleanup = f.cleanup.unwrap_or(s.settings.cleanup_enabled);
    let mut page = col().w_full().gap(24.0);
    if let Some(path) = &f.selected {
        page = page.child(
            col()
                .w_full()
                .gap(8.0)
                .child(words(
                    t,
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                ))
                .child(hint(t, path.to_string_lossy().into_owned()))
                .child(
                    button("file-change", "Change file")
                        .disabled(f.busy)
                        .on_press(pick)
                        .build(t),
                ),
        );
    } else {
        page = page.child(
            col()
                .w_full()
                .gap(12.0)
                .center()
                .py(48.)
                .radius(12.)
                .fill(t.c.accent.bg)
                .child(section(t, "Drop an audio file here"))
                .child(
                    Button::new("file-pick", "Choose audio file")
                        .on_press(pick)
                        .build(t),
                ),
        );
    }
    page = page.child(
        Switch::new("file-cleanup", "Clean up with AI", cleanup)
            .show_label()
            .disabled(f.busy)
            .on_toggle(move |s: &mut Desktop| s.transcripts.cleanup = Some(!cleanup))
            .build(t),
    );
    if f.busy {
        let stage = if f.stage == "polishing" {
            "Cleaning up"
        } else {
            "Transcribing"
        };
        page = page
            .child(
                Progress::new("file-progress", f.amount)
                    .label(stage)
                    .figure(format!("{}%", (f.amount * 100.0).round() as u32))
                    .build(t),
            )
            .child(
                button(
                    "file-cancel",
                    if f.canceling { "Canceling" } else { "Cancel" },
                )
                .disabled(f.canceling)
                .on_press(|s: &mut Desktop| {
                    if let Some(core) = &s.core {
                        core.cancel();
                        s.transcripts.canceling = true;
                    }
                })
                .build(t),
            );
    } else if f.selected.is_some() {
        page = page.child(
            Button::new("file-start", "Transcribe")
                .on_press(move |s: &mut Desktop| {
                    let Some(core) = &s.core else {
                        s.notice("Transcription is unavailable in preview");
                        return;
                    };
                    if let Some(path) = s.transcripts.selected.clone() {
                        s.transcripts.busy = true;
                        s.transcripts.canceling = false;
                        s.transcripts.result = None;
                        s.transcripts.error = None;
                        s.transcripts.stage = "transcribing".into();
                        s.transcripts.amount = 0.0;
                        core.transcribe(path, cleanup);
                    }
                })
                .build(t),
        );
    }
    if let Some(error) = &f.error {
        page = page.child(hint(t, error.clone()));
    }
    if let Some(entry) = &f.result {
        let copy_text = entry.cleaned.clone();
        let save_text = entry.cleaned.clone();
        let name = f
            .selected
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "transcript".into());
        page = page.child(
            col()
                .w_full()
                .gap(16.0)
                .child(section(t, "Transcript"))
                .child(words(t, entry.cleaned.clone()))
                .child(
                    row()
                        .gap(8.0)
                        .child(
                            button("result-copy", "Copy")
                                .on_press(move |s: &mut Desktop| copy(s, &copy_text))
                                .build(t),
                        )
                        .child(
                            button("result-save", "Save as text")
                                .on_press(move |s: &mut Desktop| {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .set_title("Save transcript")
                                        .add_filter("Text", &["txt"])
                                        .set_file_name(format!("{name}.txt"))
                                        .save_file()
                                    {
                                        match std::fs::write(&path, &save_text) {
                                            Ok(()) => {
                                                s.notice(format!("Saved as {}", path.display()))
                                            }
                                            Err(error) => s.notice(format!(
                                                "Could not save the file. {error}"
                                            )),
                                        }
                                    }
                                })
                                .build(t),
                        ),
                ),
        );
        if entry.cleanup_used && entry.raw != entry.cleaned {
            page = page.child(
                button(
                    "result-original",
                    if f.original {
                        "Hide original"
                    } else {
                        "Show original"
                    },
                )
                .on_press(|s: &mut Desktop| s.transcripts.original = !s.transcripts.original)
                .build(t),
            );
            if f.original {
                page = page.child(words(t, entry.raw.clone()));
            }
        }
    }
    page
}

fn timing(ms: u64) -> String {
    if ms < 1000 {
        format!("{ms} ms")
    } else {
        format!("{:.1} s", ms as f64 / 1000.0)
    }
}

pub(super) fn history(s: &Desktop, t: &Theme) -> El {
    let f = &s.transcripts;
    let needle = f.query.text.trim().to_lowercase();
    let mut page = col().w_full().gap(20.0).child(
        Input::search("history-search", &f.query, |s: &mut Desktop| {
            &mut s.transcripts.query
        })
        .placeholder("Search transcripts")
        .name("Search transcripts")
        .build(t),
    );
    if let Some(error) = &f.error {
        page = page.child(hint(t, error.clone()));
    }
    if f.pending.is_some() {
        page = page.child(
            row()
                .w_full()
                .center_y()
                .gap(12.0)
                .child(hint(t, "Transcript deleted"))
                .child(
                    button("history-undo", "Undo")
                        .on_press(|s: &mut Desktop| s.transcripts.undo())
                        .build(t),
                ),
        );
    }
    let shown: Vec<_> = f
        .entries
        .iter()
        .filter(|entry| {
            needle.is_empty()
                || entry.cleaned.to_lowercase().contains(&needle)
                || entry.raw.to_lowercase().contains(&needle)
        })
        .collect();
    if shown.is_empty() {
        page = page.child(hint(
            t,
            if f.entries.is_empty() {
                "No dictations yet."
            } else {
                "No matches. Try a different word."
            },
        ));
    }
    for entry in shown {
        let id = entry.id.clone();
        let toggle_id = id.clone();
        let delete_id = id.clone();
        let copied = entry.cleaned.clone();
        let expanded = f.expanded.contains(&id);
        let mut item = col()
            .key(format!("history-{id}"))
            .w_full()
            .gap(10.0)
            .py(16.0)
            .child(words(t, entry.cleaned.clone()))
            .child(
                row()
                    .w_full()
                    .center_y()
                    .gap(6.0)
                    .child(hint(
                        t,
                        entry.timestamp.replace('T', " ").replace('Z', " UTC"),
                    ))
                    .child(rune::spacer())
                    .child(
                        button(format!("copy-{id}"), "Copy")
                            .on_press(move |s: &mut Desktop| copy(s, &copied))
                            .build(t),
                    )
                    .child(
                        button(
                            format!("details-{id}"),
                            if expanded {
                                "Hide details"
                            } else {
                                "Show details"
                            },
                        )
                        .on_press(move |s: &mut Desktop| {
                            if !s.transcripts.expanded.remove(&toggle_id) {
                                s.transcripts.expanded.insert(toggle_id.clone());
                            }
                        })
                        .build(t),
                    )
                    .child(
                        button(format!("delete-{id}"), "Delete")
                            .icon_only(&crate::ui::icons::TRASH)
                            .variant(ButtonVariant::Ghost)
                            .on_press(move |s: &mut Desktop| s.transcripts.delete(&delete_id))
                            .build(t),
                    ),
            );
        if expanded {
            item = item.child(words(t, entry.raw.clone())).child(hint(
                t,
                format!(
                    "Speech to text: {}   Cleanup: {}   Total: {}",
                    timing(entry.stt_ms),
                    if entry.cleanup_used {
                        timing(entry.llm_ms)
                    } else {
                        "Skipped".into()
                    },
                    timing(entry.total_ms)
                ),
            ));
        }
        page = page.child(item);
    }
    if f.confirming {
        page = page.child(
            col()
                .gap(8.0)
                .child(words(t, "Delete the whole history?"))
                .child(
                    row()
                        .gap(8.0)
                        .child(
                            button("history-clear-cancel", "Cancel")
                                .on_press(|s: &mut Desktop| s.transcripts.confirming = false)
                                .build(t),
                        )
                        .child(
                            Button::new("history-clear-confirm", "Delete all")
                                .variant(ButtonVariant::Destructive)
                                .on_press(|s: &mut Desktop| match settings::clear_history() {
                                    Ok(()) => {
                                        s.transcripts.entries.clear();
                                        s.transcripts.pending = None;
                                        s.transcripts.expanded.clear();
                                        s.transcripts.confirming = false;
                                    }
                                    Err(error) => {
                                        s.notice(format!("Could not clear the history. {error}"))
                                    }
                                })
                                .build(t),
                        ),
                ),
        );
    } else if !f.entries.is_empty() {
        page = page.child(
            button("history-clear", "Clear history")
                .on_press(|s: &mut Desktop| s.transcripts.confirming = true)
                .build(t),
        );
    }
    page
}

#[cfg(test)]
mod tests {
    use super::{HistoryEntry, history_csv};

    fn sample(id: &str, raw: &str, cleaned: &str) -> HistoryEntry {
        HistoryEntry {
            id: id.into(),
            timestamp: "2026-12-13T10:00:00Z".into(),
            raw: raw.into(),
            cleaned: cleaned.into(),
            stt_ms: 1200,
            llm_ms: 800,
            total_ms: 2000,
            cleanup_used: true,
        }
    }

    #[test]
    fn csv_escapes_quotes_commas_line_breaks_and_keeps_unicode() {
        let csv = history_csv(&[sample(
            "a",
            "Hola, señor. \"Bien\".\r\n日本語 🙂",
            "line one\nline two, \"quoted\"",
        )]);
        let expected = concat!(
            "\u{feff}id,timestamp,raw,cleaned,sttMs,llmMs,totalMs,cleanupUsed\r\n",
            "a,2026-12-13T10:00:00Z,\"Hola, señor. \"\"Bien\"\".\r\n日本語 🙂\",",
            "\"line one\nline two, \"\"quoted\"\"\",1200,800,2000,true\r\n",
        );
        assert_eq!(csv, expected);
    }

    #[test]
    fn export_excludes_deletions_until_undo() {
        let mut history = super::Transcripts::default();
        history.entries.push(sample("1", "deleted", "deleted"));
        history.delete("1");
        let mut entries = vec![
            sample("2", "keep", "keep"),
            sample("1", "deleted", "deleted"),
        ];
        history.exclude_pending(&mut entries);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "2");
    }

    #[test]
    fn csv_contains_every_entry_without_a_limit() {
        let entries: Vec<_> = (0..250)
            .map(|id| {
                sample(
                    &id.to_string(),
                    &format!("raw {id}"),
                    &format!("cleaned {id}"),
                )
            })
            .collect();
        let csv = history_csv(&entries);
        assert_eq!(csv.matches("\r\n").count(), 251);
        assert!(
            csv.ends_with("249,2026-12-13T10:00:00Z,raw 249,cleaned 249,1200,800,2000,true\r\n")
        );
    }
}
