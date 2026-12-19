use super::{Desktop, hint, section};
use crate::{
    i18n::{self, Lang, Text},
    settings::{self, HistoryEntry},
    ui::{button::Button, input::Input, progress::Progress, switch::Switch},
};
use rune::{Cx, El, GrowthSpec, Key, KeyEvent, ScrollSpec, TextEdit, Tx, col, el, row, text};
use rune_kit::{ScrollBar as _, ScrollBarStyle};
use rune_ui_style::{ButtonVariant, Size, Theme, weight};
use std::{
    borrow::Cow,
    cell::{Ref, RefCell},
    collections::HashMap,
    path::PathBuf,
    time::{Duration, Instant},
};

const AUDIO: &[&str] = &["mp3", "wav", "m4a", "aac", "mp4", "flac", "ogg", "oga"];
/// Below this content width the History list and details share one column.
const COMPACT_WIDTH: f32 = 580.;
/// A deleted entry stays undoable for this long.
const UNDO: Duration = Duration::from_secs(10);
/// Estimated height of one History row, in points; layout measures the real one.
const ROW_HEIGHT: f32 = 60.;

/// The filtered History list, kept until the query or the entries change.
#[derive(Default)]
struct Shown {
    /// False until the first filter pass, so an empty list still counts as built.
    valid: bool,
    /// The lowercased query the indices were filtered with.
    query: String,
    /// The entries revision the haystacks and indices belong to.
    revision: u64,
    /// Bumped on every refilter; the virtual list uses it as its keys version.
    generation: u64,
    /// One lowercased search text per entry, built once per entries revision.
    hay: Vec<String>,
    /// The start of each row's first line, for letter type-ahead.
    prefixes: Vec<String>,
    /// Indices into `entries`, newest first.
    indices: Vec<usize>,
    /// Entry id to its position in `indices`, so selection is a lookup.
    positions: HashMap<String, usize>,
}

/// How an arrow key moves the History record.
enum Step {
    Next,
    Previous,
    First,
    Last,
    Page(bool),
}

struct PendingDelete {
    entry: HistoryEntry,
    due: Instant,
    /// Where the entry was in the newest-first list, so Undo puts it back.
    index: usize,
}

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
    /// Bumped on every change to `entries`; the shown cache checks it.
    revision: u64,
    shown: RefCell<Shown>,
    /// The newest history load; a result from an older one is stale.
    load: u64,
    loading: bool,
    /// Rows visible in the list's viewport, for Page Up and Page Down.
    visible_rows: usize,
    /// Letters typed on a row, for type-ahead across the whole list.
    typed: String,
    typed_at: Option<Instant>,
    query: TextEdit,
    confirming: bool,
    pending: Option<PendingDelete>,
    /// The History record in view, by entry id. It survives reorders and refreshes.
    record: Option<String>,
    /// At a narrow width the details replace the list until Back.
    showing_details: bool,
    /// A preview scene works on fixtures and never reads or writes personal history.
    preview: bool,
}

impl Transcripts {
    pub(super) fn select(&mut self, path: PathBuf, lang: Lang) {
        if self.busy {
            return;
        }
        if !path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| AUDIO.contains(&s.to_lowercase().as_str()))
        {
            self.error = Some(i18n::t(lang, Text::UnreadableFile).into());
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
    pub(super) fn finish(&mut self, result: Result<HistoryEntry, String>, lang: Lang) {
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
                    i18n::t(lang, Text::TranscriptionCanceled).into()
                } else {
                    error
                })
            }
        }
    }
    /// Reads history on this thread. The app uses it only without a window
    /// handle (preview scenes and tests); a running window loads in the
    /// background with [`Desktop::load_history`](super::Desktop).
    pub(super) fn refresh(&mut self) {
        self.cancel_load();
        if self.preview {
            self.keep_selection();
            return;
        }
        let entries = settings::read_history(usize::MAX).unwrap_or_default();
        self.apply_entries(entries);
    }
    /// Starts a background load, or the synchronous one when there is no
    /// window handle to deliver it.
    pub(super) fn begin_load(&mut self) -> Option<u64> {
        if self.preview {
            self.keep_selection();
            return None;
        }
        self.load = self.load.wrapping_add(1);
        self.loading = true;
        Some(self.load)
    }
    /// Applies a load result unless a newer request or a local change replaced it.
    pub(super) fn finish_load(&mut self, load: u64, entries: std::io::Result<Vec<HistoryEntry>>) {
        if load != self.load {
            return;
        }
        self.loading = false;
        self.apply_entries(entries.unwrap_or_default());
    }
    /// Drops a load in flight, so it cannot overwrite a local change.
    fn cancel_load(&mut self) {
        self.load = self.load.wrapping_add(1);
        self.loading = false;
    }
    fn apply_entries(&mut self, mut entries: Vec<HistoryEntry>) {
        self.exclude_pending(&mut entries);
        self.entries = entries;
        self.changed();
        self.keep_selection();
    }
    /// Marks the entries as changed for the shown cache.
    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
    /// Keeps the record in view by id; when it is gone, the newest entry takes over.
    fn keep_selection(&mut self) {
        let present = self
            .record
            .as_deref()
            .is_some_and(|id| self.entries.iter().any(|entry| entry.id == id));
        if !present {
            self.record = self.entries.first().map(|entry| entry.id.clone());
        }
        if self.record.is_none() {
            self.showing_details = false;
        }
    }
    fn exclude_pending(&self, entries: &mut Vec<HistoryEntry>) {
        if let Some(pending) = &self.pending {
            entries.retain(|item| item.id != pending.entry.id);
        }
    }
    /// The entries that match the search, as indices into `entries`, newest
    /// first. It filters only when the query or the entries changed, and the
    /// returned list stays alive in the cache.
    fn shown(&self) -> Ref<'_, [usize]> {
        let needle = self.query.text.trim().to_lowercase();
        // Check under a shared borrow first: a caller may already hold the
        // cached list, and taking `borrow_mut` then would panic.
        let stale = {
            let cache = self.shown.borrow();
            !cache.valid
                || cache.revision != self.revision
                || cache.hay.len() != self.entries.len()
                || cache.query != needle
        };
        if stale {
            let mut cache = self.shown.borrow_mut();
            let data_changed = !cache.valid
                || cache.revision != self.revision
                || cache.hay.len() != self.entries.len();
            if data_changed {
                let hay: Vec<String> = self.entries.iter().map(haystack).collect();
                cache.prefixes = hay.iter().map(|text| prefix(text).to_owned()).collect();
                cache.hay = hay;
                cache.revision = self.revision;
                cache.valid = true;
                // A data change can keep the same query but a different result.
                cache.query.clear();
            }
            if data_changed || cache.query != needle {
                cache.indices.clear();
                cache.positions.clear();
                for index in 0..cache.hay.len() {
                    if needle.is_empty() || cache.hay[index].contains(&needle) {
                        let position = cache.indices.len();
                        cache
                            .positions
                            .insert(self.entries[index].id.clone(), position);
                        cache.indices.push(index);
                    }
                }
                cache.query = needle;
                cache.generation = cache.generation.wrapping_add(1);
            }
        }
        Ref::map(self.shown.borrow(), |cache| cache.indices.as_slice())
    }
    /// The shown list's generation: it changes exactly when row keys or their
    /// order can change, so the virtual list skips rekeying on other frames.
    fn shown_generation(&self) -> u64 {
        self.shown.borrow().generation
    }
    fn shown_entry(&self, position: usize) -> Option<&HistoryEntry> {
        let index = *self.shown.borrow().indices.get(position)?;
        self.entries.get(index)
    }
    fn shown_id(&self, position: usize) -> Option<&str> {
        self.shown_entry(position).map(|entry| entry.id.as_str())
    }
    /// The record in view: the chosen id while it is visible, else the first
    /// match. It never reads a row by its old index.
    fn effective(&self) -> Option<&HistoryEntry> {
        let shown = self.shown();
        let cache = self.shown.borrow();
        let position = self
            .record
            .as_deref()
            .and_then(|id| cache.positions.get(id).copied())
            .unwrap_or(0);
        self.entries.get(*shown.get(position)?)
    }
    fn effective_id(&self) -> Option<String> {
        self.effective().map(|entry| entry.id.clone())
    }
    /// Moves the record by an arrow key and brings its row into view. The row
    /// may not be built yet; focus waits for it and the reveal builds it.
    fn move_record(&mut self, from: &str, step: Step, tx: &mut Tx) {
        self.typed.clear();
        self.typed_at = None;
        let shown = self.shown();
        let cache = self.shown.borrow();
        let Some(position) = cache.positions.get(from).copied() else {
            return;
        };
        let last = shown.len().saturating_sub(1);
        let page = self.visible_rows.max(1);
        let target = match step {
            Step::Next => (position + 1) % shown.len(),
            Step::Previous => (position + shown.len() - 1) % shown.len(),
            Step::First => 0,
            Step::Last => last,
            Step::Page(forward) if forward => (position + page).min(last),
            Step::Page(_) => position.saturating_sub(page),
        };
        let id = self.entries[shown[target]].id.clone();
        drop(cache);
        drop(shown);
        self.record = Some(id.clone());
        let key = format!("history-row-{id}");
        tx.focus_when_shown(key.clone(), true);
        tx.scroll_into_view(key);
    }
    /// Rune's letter type-ahead over every shown row, not only the built ones.
    /// A repeated letter cycles; the buffer resets after a pause.
    fn type_select(&mut self, typed: &str, tx: &mut Tx) {
        let now = Instant::now();
        if !self
            .typed_at
            .is_some_and(|at| now.duration_since(at) <= Duration::from_millis(700))
        {
            self.typed.clear();
        }
        self.typed_at = Some(now);
        self.typed.push_str(&typed.to_lowercase());
        let buffer = self.typed.clone();
        let Some(first) = buffer.chars().next() else {
            return;
        };
        let cycle = buffer.chars().all(|c| c == first);
        let needle = if cycle {
            first.to_string()
        } else {
            buffer
        };
        let shown = self.shown();
        let cache = self.shown.borrow();
        let len = shown.len();
        let start = self
            .record
            .as_deref()
            .and_then(|id| cache.positions.get(id).copied());
        let order = |k: usize| match start {
            Some(position) if cycle => (position + 1 + k) % len.max(1),
            _ => k,
        };
        let target = (0..len)
            .map(order)
            .find(|&position| {
                shown.get(position).is_some_and(|&index| {
                    cache
                        .prefixes
                        .get(index)
                        .is_some_and(|prefix| prefix.starts_with(&needle))
                })
            })
            .and_then(|position| shown.get(position).copied());
        drop(cache);
        drop(shown);
        let Some(index) = target else {
            return;
        };
        let id = self.entries[index].id.clone();
        self.record = Some(id.clone());
        let key = format!("history-row-{id}");
        tx.focus_when_shown(key.clone(), true);
        tx.scroll_into_view(key);
    }
    fn select_record(&mut self, id: &str) {
        self.record = Some(id.to_owned());
    }
    /// A press on a row: choose it, and at a narrow width show its details.
    fn open_record(&mut self, id: &str) {
        self.select_record(id);
        self.showing_details = true;
    }
    pub(super) fn show_list(&mut self) {
        self.showing_details = false;
    }
    /// Escape: closes the details when they are open, else clears the search.
    pub(super) fn dismiss(&mut self) -> bool {
        if self.showing_details {
            self.showing_details = false;
            return true;
        }
        if !self.query.text.is_empty() {
            self.query.clear();
            return true;
        }
        false
    }
    pub(super) fn tick(&mut self, tx: &mut Tx, lang: Lang) -> bool {
        if let Some(pending) = &self.pending {
            if let Some(remaining) = pending.due.checked_duration_since(Instant::now()) {
                tx.wake_after(remaining);
            } else {
                self.commit_delete(lang);
                return true;
            }
        }
        false
    }
    pub(super) fn commit_delete(&mut self, lang: Lang) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        if self.preview {
            return;
        }
        if let Err(error) = settings::delete_history(&pending.entry.id) {
            self.error = Some(i18n::with_detail(
                lang,
                Text::CouldNotDeleteTranscript,
                &error.to_string(),
            ));
            self.refresh();
        }
    }
    /// Puts the pending entry back where it was and selects it again.
    pub(super) fn undo(&mut self) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        let id = pending.entry.id.clone();
        let at = pending.index.min(self.entries.len());
        self.cancel_load();
        self.entries.insert(at, pending.entry);
        self.changed();
        self.record = Some(id);
    }
    fn delete(&mut self, id: &str, lang: Lang) {
        self.commit_delete(lang);
        let Some(index) = self.entries.iter().position(|entry| entry.id == id) else {
            return;
        };
        self.cancel_load();
        let entry = self.entries.remove(index);
        self.changed();
        self.pending = Some(PendingDelete {
            entry,
            due: Instant::now() + UNDO,
            index,
        });
        self.record = self
            .entries
            .get(index)
            .or_else(|| self.entries.get(index.saturating_sub(1)))
            .map(|entry| entry.id.clone());
        if self.record.is_none() {
            self.showing_details = false;
        }
    }
    fn clear_local(&mut self) {
        self.cancel_load();
        self.entries.clear();
        self.changed();
        self.pending = None;
        self.confirming = false;
        self.record = None;
        self.showing_details = false;
    }
    /// Fixtures for the History preview scenes, with ages relative to now.
    pub(super) fn seed_preview(&mut self) {
        self.preview = true;
        self.entries = preview_entries(settings::now_ms());
        self.changed();
        self.query = TextEdit::default();
        self.pending = None;
        self.confirming = false;
        self.showing_details = false;
        self.record = self.entries.first().map(|entry| entry.id.clone());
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
/// A vertical scroll viewport with a visible, draggable scroll bar and an
/// accessible name. The thumb is proportional with a usable least length, and
/// the bar hides when the content fits.
fn scroll_bar(viewport: El, t: &Theme, label: &str) -> El {
    let style = ScrollBarStyle::from_kit(t.to_kit())
        .always_visible()
        .min_thumb(32.);
    viewport.label(label).scroll_bar_styled(style)
}
fn copy(s: &mut Desktop, value: &str) {
    // A test or preview profile writes the copied text beside its artifacts and
    // leaves the person's clipboard alone.
    if let Some(dir) = settings::test_dir() {
        let _ = std::fs::write(dir.join("history-copy.txt"), value);
        s.notice(i18n::t(s.lang, Text::CopiedToClipboard));
        return;
    }
    if s.core.is_none() {
        s.notice(i18n::t(s.lang, Text::CopyUnavailablePreview));
        return;
    }
    match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(value.to_owned())) {
        Ok(()) => s.notice(i18n::t(s.lang, Text::CopiedToClipboard)),
        Err(error) => s.notice(i18n::with_detail(
            s.lang,
            Text::CouldNotCopyToClipboard,
            &error.to_string(),
        )),
    }
}
fn pick(s: &mut Desktop) {
    if let Some(path) = rfd::FileDialog::new()
        .set_title(i18n::t(s.lang, Text::ChooseAudioFile))
        .add_filter(i18n::t(s.lang, Text::AudioFilter), AUDIO)
        .pick_file()
    {
        s.transcripts.select(path, s.lang);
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
    button("history-export", i18n::t(s.lang, Text::ExportCsv))
        .disabled(s.transcripts.entries.is_empty())
        .on_press(export)
        .build(t)
}

fn export(s: &mut Desktop) {
    let lang = s.lang;
    let mut entries = if s.transcripts.preview {
        s.transcripts.entries.clone()
    } else {
        match settings::read_history(usize::MAX) {
            Ok(entries) => entries,
            Err(error) => {
                return s.notice(i18n::with_detail(
                    lang,
                    Text::CouldNotReadHistory,
                    &error.to_string(),
                ));
            }
        }
    };
    s.transcripts.exclude_pending(&mut entries);
    if entries.is_empty() {
        s.notice(i18n::t(lang, Text::NoHistoryToExport));
        return;
    }
    let (now, _) = settings::now_rfc3339();
    let name = format!("murmur-history-{}.csv", now.get(..10).unwrap_or("export"));
    let Some(path) = rfd::FileDialog::new()
        .set_title(i18n::t(lang, Text::ExportHistory))
        .add_filter("CSV", &["csv"])
        .set_file_name(name)
        .save_file()
    else {
        return;
    };
    match std::fs::write(&path, history_csv(&entries)) {
        Ok(()) => s.notice(i18n::exported_transcripts(
            lang,
            entries.len(),
            &path.display().to_string(),
        )),
        Err(error) => s.notice(i18n::with_detail(
            lang,
            Text::CouldNotExportHistory,
            &error.to_string(),
        )),
    }
}

pub(super) fn transcribe(s: &Desktop, t: &Theme) -> El {
    let lang = s.lang;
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
                    button("file-change", i18n::t(lang, Text::ChangeFile))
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
                .child(section(t, i18n::t(lang, Text::DropAudioFile)))
                .child(
                    Button::new(
                        "file-pick",
                        i18n::t(lang, Text::ChooseAudioFileButton),
                    )
                    .on_press(pick)
                    .build(t),
                ),
        );
    }
    page = page.child(
        Switch::new(
            "file-cleanup",
            i18n::t(lang, Text::CleanUpWithAi),
            cleanup,
        )
        .show_label()
        .disabled(f.busy)
        .on_toggle(move |s: &mut Desktop| s.transcripts.cleanup = Some(!cleanup))
        .build(t),
    );
    if f.busy {
        let stage = if f.stage == "polishing" {
            i18n::t(lang, Text::CleaningUp)
        } else {
            i18n::t(lang, Text::Transcribing)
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
                    i18n::t(
                        lang,
                        if f.canceling {
                            Text::Canceling
                        } else {
                            Text::Cancel
                        },
                    ),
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
            Button::new("file-start", i18n::t(lang, Text::Transcribe))
                .on_press(move |s: &mut Desktop| {
                    let Some(core) = &s.core else {
                        s.notice(i18n::t(s.lang, Text::TranscriptionUnavailablePreview));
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
                .child(section(t, i18n::t(lang, Text::Transcript)))
                .child(words(t, entry.cleaned.clone()))
                .child(
                    row()
                        .gap(8.0)
                        .child(
                            button("result-copy", i18n::t(lang, Text::Copy))
                                .on_press(move |s: &mut Desktop| copy(s, &copy_text))
                                .build(t),
                        )
                        .child(
                            button("result-save", i18n::t(lang, Text::SaveAsText))
                                .on_press(move |s: &mut Desktop| {
                                    let lang = s.lang;
                                    if let Some(path) = rfd::FileDialog::new()
                                        .set_title(i18n::t(lang, Text::SaveTranscript))
                                        .add_filter(i18n::t(lang, Text::TextFilter), &["txt"])
                                        .set_file_name(format!("{name}.txt"))
                                        .save_file()
                                    {
                                        match std::fs::write(&path, &save_text) {
                                            Ok(()) => s.notice(i18n::saved_as(
                                                lang,
                                                &path.display().to_string(),
                                            )),
                                            Err(error) => s.notice(i18n::with_detail(
                                                lang,
                                                Text::CouldNotSaveFile,
                                                &error.to_string(),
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
                    i18n::t(
                        lang,
                        if f.original {
                            Text::HideOriginal
                        } else {
                            Text::ShowOriginal
                        },
                    ),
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

/// The lowercased fields a search reads: the text people dictated and the
/// stored fields around it, never a guessed app or model. A NUL separates the
/// fields, so a needle cannot match across two of them.
/// The start of a row's first line: its cleaned text, or its raw text when the
/// cleaned one is blank, as the row preview shows it.
fn prefix(hay: &str) -> &str {
    let mut fields = hay.split('\0');
    let cleaned = fields.next().unwrap_or("");
    if cleaned.trim().is_empty() {
        fields.next().unwrap_or("")
    } else {
        cleaned
    }
}

fn haystack(entry: &HistoryEntry) -> String {
    let mut hay = String::with_capacity(
        entry.cleaned.len() + entry.raw.len() + entry.timestamp.len() + entry.id.len() + 16,
    );
    for field in [&entry.cleaned, &entry.raw, &entry.timestamp, &entry.id] {
        hay.push_str(&field.to_lowercase());
        hay.push('\0');
    }
    if let Some(model) = &entry.speech_model {
        hay.push_str(&model.to_lowercase());
    }
    hay
}

/// One line for a list row: whitespace collapsed and capped well past what the
/// row can show, so a long entry stays cheap to lay out.
fn preview_text(entry: &HistoryEntry) -> String {
    let text = if entry.cleaned.trim().is_empty() {
        &entry.raw
    } else {
        &entry.cleaned
    };
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= 160 {
        return flat;
    }
    let cut = flat
        .char_indices()
        .nth(160)
        .map_or(flat.len(), |(at, _)| at);
    format!("{}…", &flat[..cut])
}

/// The quiet second line of a row: what made the record, and the model when
/// the entry stores one.
fn subtitle(lang: Lang, entry: &HistoryEntry) -> String {
    let mut words = i18n::t(lang, Text::Dictation).to_owned();
    if let Some(model) = &entry.speech_model {
        words.push_str(" · ");
        words.push_str(model);
    }
    words
}

/// Entries for the History preview scenes. Ages are relative to `now`, and
/// one entry keeps the old shape without model metadata.
fn preview_entries(now: u64) -> Vec<HistoryEntry> {
    let at = |minutes: u64| settings::rfc3339(now.saturating_sub(minutes * 60_000));
    let entry = |id: &str,
                 minutes: u64,
                 cleaned: &str,
                 raw: &str,
                 stt: u64,
                 llm: u64,
                 cleanup: bool,
                 model: Option<&str>| HistoryEntry {
        id: id.into(),
        timestamp: at(minutes),
        raw: raw.into(),
        cleaned: cleaned.into(),
        stt_ms: stt,
        llm_ms: llm,
        total_ms: stt + llm,
        cleanup_used: cleanup,
        speech_model: model.map(str::to_owned),
    };
    vec![
        entry(
            "preview-1",
            2,
            "Let's move the release to Friday and tell the team at standup.",
            "let's move the release to friday and um tell the team at standup",
            420,
            180,
            true,
            Some("Cohere Transcribe 2 Nano"),
        ),
        entry(
            "preview-2",
            180,
            "Revisa el correo del cliente antes de enviar el informe final.",
            "revisa el correo del cliente antes de enviar el informe final",
            510,
            220,
            true,
            Some("Parakeet v3"),
        ),
        entry(
            "preview-3",
            660,
            "The build finished on the second machine, so I copied the installer to the shared folder.",
            "The build finished on the second machine, so I copied the installer to the shared folder.",
            380,
            0,
            false,
            None,
        ),
        entry(
            "preview-4",
            1440,
            "Schedule the design review for Tuesday and invite the support lead.",
            "schedule the design review for tuesday and invite the support lead",
            360,
            140,
            true,
            Some("Whisper Small"),
        ),
        entry(
            "preview-5",
            4320,
            "Remind me to renew the domain before the end of the month.",
            "remind me to renew the domain before the end of the month",
            280,
            120,
            true,
            Some("Parakeet v3"),
        ),
        entry(
            "preview-6",
            14400,
            "The notes from the customer call are in the shared drive, and I highlighted the open questions for the next meeting.",
            "the notes from the customer call are in the shared drive and i highlighted the open questions for the next meeting",
            640,
            260,
            true,
            Some("Cohere Transcribe 2 Nano"),
        ),
    ]
}

pub(super) fn history(s: &Desktop, t: &Theme, cx: &mut Cx<Desktop>) -> El {
    let lang = s.lang;
    let f = &s.transcripts;
    let now = settings::now_ms();
    let shown = f.shown();
    let current = f.effective();
    let width = cx.layout_size("history-body").map(|rect| rect[0]);
    let compact = width.is_some_and(|width| width < COMPACT_WIDTH);
    let detail = compact && f.showing_details && current.is_some();

    let mut page = col().key("history-body").w_full().grow(1.).min_h(0.);
    if let Some(error) = &f.error {
        page = page.child(hint(t, error.clone()));
    }
    if f.pending.is_some() {
        page = page.child(
            row()
                .key("history-undo-bar")
                .w_full()
                .center_y()
                .gap(12.)
                .child(hint(t, i18n::t(lang, Text::TranscriptDeleted)))
                .child(
                    button("history-undo", i18n::t(lang, Text::Undo))
                        .on_press(|s: &mut Desktop| s.transcripts.undo())
                        .build(t),
                ),
        );
    }
    if f.entries.is_empty() {
        let empty = if f.loading {
            Text::Loading
        } else {
            Text::NoDictations
        };
        return page.child(
            col()
                .key("history-empty")
                .w_full()
                .grow(1.)
                .center()
                .py(48.)
                .gap(8.)
                .child(section(t, i18n::t(lang, empty))),
        );
    }
    let dark = cx.system_dark();
    if compact {
        return if detail {
            page.child(history_details(s, t, current, now, true))
        } else {
            page.child(history_list(s, t, &shown, current, now, true, dark))
        };
    }
    let left = width.map_or(280., |width| (width * 0.42).clamp(200., 300.));
    page.child(
        row()
            .w_full()
            .grow(1.)
            .min_h(0.)
            .gap(16.)
            .child(
                history_list(s, t, &shown, current, now, false, dark)
                    .w(left)
                    .shrink(),
            )
            .child(history_details(s, t, current, now, false).grow(1.)),
    )
}

fn history_list(
    s: &Desktop,
    t: &Theme,
    shown: &[usize],
    current: Option<&HistoryEntry>,
    now: u64,
    compact: bool,
    dark: bool,
) -> El {
    let lang = s.lang;
    let f = &s.transcripts;
    let current_id = current.map(|entry| entry.id.clone());
    let search = Input::search("history-search", &f.query, |s: &mut Desktop| {
        &mut s.transcripts.query
    })
    .placeholder(i18n::t(lang, Text::SearchTranscripts))
    .name(i18n::t(lang, Text::SearchTranscripts))
    .build(t)
    .on_key(|s: &mut Desktop, ev: &KeyEvent, tx: &mut Tx| match ev.key {
        Key::Down | Key::Enter => {
            if let Some(id) = s.transcripts.effective_id() {
                let key = format!("history-row-{id}");
                tx.focus(key.clone(), true);
                tx.scroll_into_view(key);
                return true;
            }
            false
        }
        _ => false,
    });
    let count = shown.len();
    let version = f.shown_generation();
    let body = if count == 0 {
        col()
            .key("history-no-matches")
            .w_full()
            .padding(16.)
            .child(hint(t, i18n::t(lang, Text::NoMatches)))
    } else {
        col()
            .key("history-rows")
            .w_full()
            .padding(6.)
            .gap(1.)
            .role("listbox")
            .label(i18n::t(lang, Text::PageHistory))
            .focus_group()
            .growth(GrowthSpec::default())
            .virtual_rows(
                count,
                ROW_HEIGHT,
                |s: &Desktop, i| {
                    Cow::Owned(format!(
                        "history-row-{}",
                        s.transcripts.shown_id(i).unwrap_or("missing")
                    ))
                },
                move |s: &Desktop, i| {
                    let Some(entry) = s.transcripts.shown_entry(i) else {
                        return el().h(ROW_HEIGHT);
                    };
                    let selected = current_id.as_deref() == Some(entry.id.as_str());
                    history_row(
                        s,
                        &s.themes[dark as usize],
                        entry,
                        i + 1,
                        count,
                        selected,
                        now,
                        compact,
                    )
                },
            )
            .virtual_rows_version(version)
            .virtual_overscan(0.5, 0.25)
            .on_visible_rows(|s: &mut Desktop, range| {
                s.transcripts.visible_rows = range.len();
                false
            })
    };
    let mut footer = row().key("history-footer").w_full().padding(10.);
    if f.confirming {
        footer = footer.child(
            col()
                .w_full()
                .gap(8.)
                .child(
                    text(i18n::t(lang, Text::DeleteWholeHistory))
                        .font(t.ty.sm)
                        .color(t.ink())
                        .wrap(),
                )
                .child(
                    row()
                        .gap(8.)
                        .child(
                            button("history-clear-cancel", i18n::t(lang, Text::Cancel))
                                .on_press(|s: &mut Desktop| s.transcripts.confirming = false)
                                .build(t),
                        )
                        .child(
                            Button::new("history-clear-confirm", i18n::t(lang, Text::DeleteAll))
                                .variant(ButtonVariant::Destructive)
                                .size(Size::Sm)
                                .on_press(|s: &mut Desktop| {
                                    if s.transcripts.preview {
                                        s.transcripts.clear_local();
                                        return;
                                    }
                                    match settings::clear_history() {
                                        Ok(()) => s.transcripts.clear_local(),
                                        Err(error) => s.notice(i18n::with_detail(
                                            s.lang,
                                            Text::CouldNotClearHistory,
                                            &error.to_string(),
                                        )),
                                    }
                                })
                                .build(t),
                        ),
                ),
        );
    } else if !f.entries.is_empty() {
        footer = footer.child(
            button("history-clear", i18n::t(lang, Text::ClearHistory))
                .on_press(|s: &mut Desktop| s.transcripts.confirming = true)
                .build(t),
        );
    }
    col()
        .key("history-list")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .radius(11.)
        .fill(t.c.muted.bg)
        .child(row().w_full().padding(10.).child(search))
        .child(
            scroll_bar(
                col()
                    .key("history-list-scroll")
                    .w_full()
                    .grow(1.)
                    .min_h(0.)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(body),
                t,
                i18n::t(lang, Text::HistoryList),
            ),
        )
        .child(footer)
}

fn history_row(
    s: &Desktop,
    t: &Theme,
    entry: &HistoryEntry,
    position: usize,
    total: usize,
    selected: bool,
    now: u64,
    compact: bool,
) -> El {
    let lang = s.lang;
    let id = entry.id.clone();
    let press = id.clone();
    let focus = id.clone();
    let keys = id.clone();
    let time = i18n::relative_time(lang, &entry.timestamp, now);
    let under = subtitle(lang, entry);
    let preview = preview_text(entry);
    let label = format!("{preview}. {under}, {time}");
    row()
        .key(format!("history-row-{id}"))
        .role("option")
        .label(label)
        .focusable(true)
        .focus_selected(selected)
        .position_in_set(position, total)
        .press_on_return()
        .w_full()
        .gap(10.)
        .px(10.)
        .py(9.)
        .radius(8.)
        .fill(if selected {
            t.c.selected
        } else {
            rune::Color::TRANSPARENT
        })
        .hover(t.c.hover)
        // Arrow keys move across the whole list, not only its built rows.
        .on_key_preview(move |s: &mut Desktop, ev: &KeyEvent, tx: &mut Tx| {
            if ev.mods.ctrl || ev.mods.alt || ev.mods.cmd || ev.mods.logo {
                return false;
            }
            if let Key::Text(typed) = &ev.key {
                // Space presses the row, as Rune does.
                if typed.trim().is_empty() {
                    return false;
                }
                s.transcripts.type_select(typed, tx);
                return true;
            }
            let step = match ev.key {
                Key::Down => Step::Next,
                Key::Up => Step::Previous,
                Key::Home => Step::First,
                Key::End => Step::Last,
                Key::PageDown => Step::Page(true),
                Key::PageUp => Step::Page(false),
                _ => return false,
            };
            s.transcripts.move_record(&keys, step, tx);
            true
        })
        .on_focus_change(move |s: &mut Desktop, focused: bool, _: &mut Tx| {
            if focused {
                s.transcripts.select_record(&focus);
            }
        })
        .on_press_tx(move |s: &mut Desktop, tx: &mut Tx| {
            if compact {
                s.transcripts.open_record(&press);
                tx.focus_when_shown("history-back", true);
            } else {
                s.transcripts.select_record(&press);
            }
        })
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .gap(2.)
                .child(
                    text(preview)
                        .font(weight(t.ty.base, if selected { 600. } else { 500. }))
                        .color(t.ink())
                        .truncate()
                        .min_w(0.)
                        .a11y_hidden(),
                )
                .child(
                    text(under)
                        .font(t.ty.sm)
                        .color(t.ink_muted())
                        .truncate()
                        .min_w(0.)
                        .a11y_hidden(),
                ),
        )
        .child(
            text(time)
                .font(t.ty.sm)
                .color(t.ink_faint())
                .shrink()
                .a11y_hidden(),
        )
}

fn back_button(t: &Theme, lang: Lang, id: String) -> El {
    row()
        .key("history-back")
        .role("button")
        .label(i18n::t(lang, Text::Back))
        .focusable(true)
        .h(t.control.sm)
        .px(7.)
        .gap(3.)
        .center_y()
        .radius(t.radius.md)
        .hover(t.c.hover)
        .focus_ring(t.control.ring, t.control.ring_offset, t.c.ring)
        .on_press_tx(move |s: &mut Desktop, tx: &mut Tx| {
            s.transcripts.show_list();
            let key = format!("history-row-{id}");
            tx.focus_when_shown(key.clone(), true);
            tx.scroll_into_view(key);
        })
        .child(crate::ui::base::glyph(
            &crate::ui::icons::CHEVRON_LEFT,
            t.control.icon_sm,
            t.ink_muted(),
        ))
        .child(
            text(i18n::t(lang, Text::Back))
                .font(t.ty.sm)
                .color(t.ink_muted())
                .a11y_hidden(),
        )
}

fn history_details(
    s: &Desktop,
    t: &Theme,
    entry: Option<&HistoryEntry>,
    now: u64,
    compact: bool,
) -> El {
    let lang = s.lang;
    let panel = col()
        .key("history-details")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .gap(14.);
    let Some(entry) = entry else {
        return panel.child(
            col()
                .key("history-details-empty")
                .w_full()
                .grow(1.)
                .center()
                .child(hint(t, i18n::t(lang, Text::SelectDictation))),
        );
    };
    let id = entry.id.clone();
    let copy_text = entry.cleaned.clone();
    let delete_id = id.clone();
    let relative = i18n::relative_time(lang, &entry.timestamp, now);
    let mut header = row().w_full().center_y().gap(6.);
    if compact {
        header = header.child(back_button(t, lang, id));
    }
    header = header
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .gap(1.)
                .child(
                    text(i18n::t(lang, Text::Dictation))
                        .font(weight(t.ty.lg, 680.))
                        .color(t.ink())
                        .truncate()
                        .min_w(0.),
                )
                .child(
                    text(relative)
                        .font(t.ty.sm)
                        .color(t.ink_faint())
                        .help(entry.timestamp.clone())
                        .truncate()
                        .min_w(0.),
                ),
        )
        .child(
            Button::new("history-copy", i18n::t(lang, Text::CopyTranscript))
                .icon_only(&crate::ui::icons::COPY)
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .on_press(move |s: &mut Desktop| copy(s, &copy_text))
                .build(t),
        )
        .child(
            Button::new("history-delete", i18n::t(lang, Text::DeleteTranscript))
                .icon_only(&crate::ui::icons::TRASH)
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .on_press(move |s: &mut Desktop| {
                    let lang = s.lang;
                    s.transcripts.delete(&delete_id, lang);
                })
                .build(t),
        );
    let mut body = col()
        .key("history-details-scroll")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec { stick_bottom: false })
        .pr(12.)
        .gap(16.);
    body = body.child(
        text(entry.cleaned.clone())
            .key("history-cleaned")
            .font(t.ty.md)
            .color(t.ink())
            .wrap()
            .selectable(true)
            .selection_color(t.c.accent.fg.alpha(0.24)),
    );
    if entry.raw != entry.cleaned {
        body = body.child(raw_transcript(t, lang, entry));
    }
    body = body.child(metadata(t, lang, entry));
    panel
        .child(header)
        .child(scroll_bar(body, t, i18n::t(lang, Text::TranscriptDetails)))
}

fn raw_transcript(t: &Theme, lang: Lang, entry: &HistoryEntry) -> El {
    col()
        .key("history-raw")
        .w_full()
        .gap(5.)
        .child(
            text(i18n::t(lang, Text::RawTranscription))
                .font(weight(t.ty.sm, 620.))
                .color(t.ink_muted()),
        )
        .child(
            text(entry.raw.clone())
                .font(t.ty.base)
                .color(t.ink_muted())
                .wrap()
                .selectable(true)
                .selection_color(t.c.accent.fg.alpha(0.24)),
        )
}

fn metadata(t: &Theme, lang: Lang, entry: &HistoryEntry) -> El {
    let mut rows: Vec<(String, String)> = Vec::new();
    if let Some(model) = &entry.speech_model {
        rows.push((i18n::t(lang, Text::SpeechModel).into(), model.clone()));
    }
    rows.push((i18n::t(lang, Text::SpeechToText).into(), timing(entry.stt_ms)));
    rows.push((
        i18n::t(lang, Text::Processing).into(),
        if entry.cleanup_used {
            format!(
                "{} · {}",
                i18n::t(lang, Text::CleanupApplied),
                timing(entry.llm_ms)
            )
        } else {
            i18n::t(lang, Text::CleanupSkipped).into()
        },
    ));
    rows.push((i18n::t(lang, Text::Latency).into(), timing(entry.total_ms)));
    let mut table = col()
        .key("history-metadata")
        .w_full()
        .radius(10.)
        .border(1., t.c.line);
    for (index, (label, value)) in rows.into_iter().enumerate() {
        if index > 0 {
            table = table.child(rune::el().w_full().h(1.).fill(t.c.line));
        }
        table = table.child(
            row()
                .w_full()
                .px(12.)
                .py(8.)
                .gap(12.)
                .center_y()
                .child(
                    text(label)
                        .font(t.ty.sm)
                        .color(t.ink_muted())
                        .w(96.)
                        .shrink(),
                )
                .child(
                    text(value)
                        .font(t.ty.sm)
                        .color(t.ink())
                        .grow(1.)
                        .min_w(0.)
                        .wrap()
                        .selectable(true)
                        .selection_color(t.c.accent.fg.alpha(0.24)),
                ),
        );
    }
    table
}

#[cfg(test)]
#[path = "transcripts_perf.rs"]
mod perf;

#[cfg(test)]
mod tests {
    use super::{HistoryEntry, Transcripts, history_csv, preview_text};
    use crate::i18n::Lang;
    use rune::TextEdit;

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
            speech_model: None,
        }
    }

    fn listed(ids: &[&str]) -> Transcripts {
        let mut history = Transcripts {
            entries: ids
                .iter()
                .map(|id| sample(id, &format!("raw {id}"), &format!("cleaned {id}")))
                .collect(),
            record: ids.first().map(|id| (*id).to_owned()),
            ..Default::default()
        };
        history.changed();
        history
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
        history.delete("1", Lang::English);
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

    #[test]
    fn search_reads_cleaned_raw_and_stored_fields() {
        let mut history = listed(&["1", "2"]);
        history.entries[0] = sample("1", "um the deploy failed", "The deploy failed");
        history.entries[1] = sample("2", "hola cliente", "Hola cliente");
        history.changed();
        for (needle, expected) in [
            ("deploy", "1"),
            ("CLIENTE", "2"),
            ("2026-12-13", "1"),
            ("zzz", ""),
        ] {
            history.query = TextEdit::new(needle);
            let shown = history.shown();
            assert_eq!(
                shown
                    .first()
                    .and_then(|&index| history.entries.get(index))
                    .map(|entry| entry.id.as_str())
                    .unwrap_or(""),
                expected,
                "{needle}"
            );
        }
    }

    #[test]
    fn selection_keeps_its_id_and_falls_back_to_the_first_match() {
        let mut history = listed(&["a", "b"]);
        history.record = Some("b".into());
        assert_eq!(history.effective().unwrap().id, "b");
        history.query = TextEdit::new("raw a");
        assert_eq!(history.effective().unwrap().id, "a");
        history.query = TextEdit::new("missing");
        assert!(history.effective().is_none());
    }

    #[test]
    fn a_missing_selection_falls_back_to_the_newest_record() {
        let mut history = listed(&["a", "b"]);
        history.record = Some("gone".into());
        history.keep_selection();
        assert_eq!(history.record.as_deref(), Some("a"));
        history.showing_details = true;
        history.entries.clear();
        history.keep_selection();
        assert_eq!(history.record, None);
        assert!(!history.showing_details);
    }

    #[test]
    fn delete_selects_the_next_record_and_undo_restores_it_in_place() {
        let mut history = listed(&["a", "b", "c"]);
        history.record = Some("b".into());
        history.delete("b", Lang::English);
        assert_eq!(history.record.as_deref(), Some("c"));
        assert_eq!(
            history.entries.iter().map(|entry| entry.id.as_str()).collect::<Vec<_>>(),
            ["a", "c"]
        );
        history.undo();
        assert_eq!(
            history.entries.iter().map(|entry| entry.id.as_str()).collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert_eq!(history.record.as_deref(), Some("b"));
        assert!(history.pending.is_none());
    }

    #[test]
    fn deleting_the_last_record_selects_the_one_before_it() {
        let mut history = listed(&["a", "b"]);
        history.record = Some("b".into());
        history.delete("b", Lang::English);
        assert_eq!(history.record.as_deref(), Some("a"));
    }

    #[test]
    fn preview_text_collapses_lines_and_caps_long_entries() {
        let entry = sample("1", "raw", "line one\nline two   with spaces");
        assert_eq!(preview_text(&entry), "line one line two with spaces");
        let long = sample("2", "", &"x".repeat(400));
        let preview = preview_text(&long);
        assert!(preview.chars().count() <= 161);
        assert!(preview.ends_with('…'));
    }
}
