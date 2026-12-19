//! History performance checks (test builds only).
//!
//! The checks drive the real `view` through a headless `rune::Runtime`, the
//! path the debug preview uses, with synthetic entries. They never read or
//! write personal history: the fixture sets `preview`.

use super::{HistoryEntry, Transcripts};
use crate::desktop::{Desktop, Page, view};
use crate::i18n::Lang;
use rune::{Env, Key, KeyEvent, Runtime, TextEdit};
use std::time::{Duration, Instant};

fn sample(id: &str) -> HistoryEntry {
    HistoryEntry {
        id: id.into(),
        timestamp: "2026-12-13T10:00:00Z".into(),
        raw: format!("raw dictation {id} with a few filler words and the deploy window"),
        cleaned: format!(
            "Cleaned dictation {id} about the quarterly planning notes and the customer call"
        ),
        stt_ms: 420,
        llm_ms: 180,
        total_ms: 600,
        cleanup_used: true,
        speech_model: Some("Cohere Transcribe 2 Nano".into()),
    }
}

fn seeded(n: usize) -> Transcripts {
    let mut f = Transcripts::default();
    f.preview = true;
    f.entries = (0..n).map(|i| sample(&format!("{i:06}"))).collect();
    f.changed();
    f.record = f.entries.first().map(|entry| entry.id.clone());
    f
}

fn listed(ids: &[&str]) -> Transcripts {
    let mut history = Transcripts::default();
    history.entries = ids.iter().map(|id| sample(id)).collect();
    history.changed();
    history.record = history.entries.first().map(|entry| entry.id.clone());
    history
}

fn runtime(n: usize) -> Runtime<Desktop> {
    let mut desktop = Desktop::new();
    desktop.page = Page::History;
    desktop.transcripts = seeded(n);
    let mut rt = Runtime::new(desktop, view, (924., 664.), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn built_rows(rt: &Runtime<Desktop>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|element| !element.exiting)
        .filter_map(|element| element.key)
        .filter(|key| key.starts_with("history-row-"))
        .collect()
}

fn find(rt: &Runtime<Desktop>, key: &str) -> Option<rune::ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|element| !element.exiting && element.key.as_deref() == Some(key))
}

/// A History runtime at a narrow width, where the list or the details fills
/// the page alone, with always-shown scroll bars.
fn compact_runtime(n: usize) -> Runtime<Desktop> {
    let mut desktop = Desktop::new();
    desktop.page = Page::History;
    desktop.transcripts = seeded(n);
    let mut rt = Runtime::new(desktop, view, (500., 664.), Env::new(true, 1.0));
    rt.set_system_scroll_bars(rune::ScrollBars::Always);
    rt.frame(0.0);
    rt
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

#[test]
fn ten_thousand_entries_build_only_the_viewport() {
    let rt = runtime(10_000);
    let rows = built_rows(&rt);
    assert!(rows.iter().any(|key| key == "history-row-000000"));
    assert!(
        rows.len() < 100,
        "built {} rows for a viewport of a few dozen",
        rows.len()
    );
    assert!(!rows.iter().any(|key| key == "history-row-005000"));
}

#[test]
fn end_key_reaches_the_last_record_across_unbuilt_rows() {
    let mut rt = runtime(10_000);
    rt.update(|_, tx| tx.focus("history-row-000000", false));
    rt.frame(0.0);
    rt.key(KeyEvent::from(Key::End));
    rt.frame(0.0);
    assert_eq!(rt.state.transcripts.record.as_deref(), Some("009999"));
    let rows = built_rows(&rt);
    assert!(rows.iter().any(|key| key == "history-row-009999"));
    assert!(!rows.iter().any(|key| key == "history-row-000000"));
}

#[test]
fn typeahead_reaches_a_row_outside_the_built_window() {
    let mut rt = runtime(10_000);
    rt.update(|_, tx| tx.focus("history-row-000000", false));
    rt.frame(0.0);
    rt.key(KeyEvent::from(Key::Text(
        "cleaned dictation 009999".into(),
    )));
    rt.frame(0.0);
    assert_eq!(rt.state.transcripts.record.as_deref(), Some("009999"));
    assert!(built_rows(&rt).iter().any(|key| key == "history-row-009999"));
}

#[test]
fn search_at_ten_thousand_shows_only_matches() {
    let mut rt = runtime(10_000);
    rt.update(|s, _| s.transcripts.query = TextEdit::new("009999"));
    rt.frame(0.0);
    assert_eq!(built_rows(&rt), ["history-row-009999"]);
    rt.update(|s, _| s.transcripts.query = TextEdit::default());
    rt.frame(0.0);
    assert!(built_rows(&rt).len() < 100);
}

#[test]
fn delete_and_undo_at_ten_thousand_keep_selection() {
    let mut rt = runtime(10_000);
    let first = rt.state.transcripts.entries[0].id.clone();
    let next = rt.state.transcripts.entries[1].id.clone();
    let deleted = first.clone();
    rt.update(move |s, _| s.transcripts.delete(&deleted, Lang::English));
    rt.frame(0.0);
    assert_eq!(rt.state.transcripts.entries.len(), 9_999);
    assert_eq!(rt.state.transcripts.record.as_deref(), Some(next.as_str()));
    assert!(built_rows(&rt).len() < 100);
    rt.update(|s, _| s.transcripts.undo());
    rt.frame(0.0);
    assert_eq!(rt.state.transcripts.entries.len(), 10_000);
    assert_eq!(rt.state.transcripts.record.as_deref(), Some(first.as_str()));
}

#[test]
fn search_results_are_cached_until_query_or_entries_change() {
    let mut history = listed(&["a", "b"]);
    assert_eq!(history.shown().len(), 2);
    let start = history.shown_generation();
    assert_eq!(history.shown().len(), 2);
    assert_eq!(
        history.shown_generation(),
        start,
        "a redraw does not refilter"
    );
    history.query = TextEdit::new("dictation a");
    assert_eq!(history.shown().len(), 1);
    let filtered = history.shown_generation();
    assert_ne!(filtered, start);
    history.delete("a", Lang::English);
    assert_eq!(history.shown().len(), 0, "a data change refilters");
    assert_ne!(history.shown_generation(), filtered);
    history.undo();
    assert_eq!(history.shown().len(), 1);
}

#[test]
fn stale_history_loads_are_dropped() {
    let mut history = Transcripts::default();
    let first = history.begin_load().unwrap();
    let second = history.begin_load().unwrap();
    history.finish_load(first, Ok(vec![sample("old")]));
    assert!(history.entries.is_empty(), "an older load is stale");
    history.finish_load(second, Ok(vec![sample("new")]));
    assert_eq!(history.entries[0].id, "new");

    let third = history.begin_load().unwrap();
    history.delete("new", Lang::English);
    history.finish_load(third, Ok(vec![sample("resurrected")]));
    assert!(
        history.entries.is_empty(),
        "a load from before a local delete cannot bring the entry back"
    );
}

#[test]
fn ten_thousand_first_open_and_resize_stay_bounded() {
    let mut desktop = Desktop::new();
    desktop.page = Page::History;
    desktop.transcripts = seeded(10_000);
    let mut rt = Runtime::new(desktop, view, (924., 664.), Env::new(true, 1.0));
    let t = Instant::now();
    rt.frame(0.0);
    let first = t.elapsed();
    rt.set_viewport((1200., 800.), 1.0);
    let t = Instant::now();
    rt.frame(0.0);
    let resize = t.elapsed();
    assert!(first < Duration::from_secs(5), "first open took {first:?}");
    assert!(resize < Duration::from_secs(5), "resize took {resize:?}");
}

/// Prints the timings behind the bounds above. Run with
/// `cargo test --manifest-path desktop/Cargo.toml history_performance_probe -- --ignored --nocapture`.
#[test]
#[ignore = "performance probe; run with --ignored --nocapture"]
fn history_performance_probe() {
    for n in [1_000usize, 10_000] {
        let mut desktop = Desktop::new();
        desktop.page = Page::History;
        desktop.transcripts = seeded(n);
        let mut rt = Runtime::new(desktop, view, (924., 664.), Env::new(true, 1.0));

        let t = Instant::now();
        rt.frame(0.0);
        let first = t.elapsed();
        let rows = built_rows(&rt).len();

        let t = Instant::now();
        rt.frame(0.0);
        let redraw = t.elapsed();

        rt.set_viewport((1200., 800.), 1.0);
        let t = Instant::now();
        rt.frame(0.0);
        let resize = t.elapsed();

        rt.update(|_, tx| tx.focus("history-row-000000", false));
        rt.frame(0.0);
        rt.key(KeyEvent::from(Key::End));
        let t = Instant::now();
        rt.frame(0.0);
        let jump = t.elapsed();

        rt.update(|s, _| s.transcripts.query = TextEdit::new(&format!("{n:06}")));
        let t = Instant::now();
        rt.frame(0.0);
        let search = t.elapsed();
        rt.update(|s, _| s.transcripts.query = TextEdit::default());
        rt.frame(0.0);

        let deleted = rt.state.transcripts.entries[0].id.clone();
        rt.update(move |s, _| s.transcripts.delete(&deleted, Lang::English));
        let t = Instant::now();
        rt.frame(0.0);
        let after_delete = t.elapsed();
        rt.update(|s, _| s.transcripts.undo());
        let t = Instant::now();
        rt.frame(0.0);
        let after_undo = t.elapsed();

        println!(
            "n={n}: rows={rows} first={:.1}ms redraw={:.1}ms resize={:.1}ms jump_end={:.1}ms search={:.1}ms delete={:.1}ms undo={:.1}ms",
            ms(first),
            ms(redraw),
            ms(resize),
            ms(jump),
            ms(search),
            ms(after_delete),
            ms(after_undo),
        );
    }
}

#[test]
#[ignore = "performance probe; run with --ignored --nocapture"]
fn history_resize_drag_probe() {
    for n in [1_000, 10_000] {
        let mut rt = runtime(n);
        let mut times = Vec::new();
        for frame in 0..120 {
            let step = (60 - (frame - 60_i32).abs()) as f32;
            let start = Instant::now();
            rt.set_viewport((924. + step * 6., 664. + step * 3.), 1.);
            rt.frame(frame as f64 / 60.);
            times.push(start.elapsed());
        }
        times.sort_unstable();
        println!("n={n} resize 120 frames: median={:.2}ms p95={:.2}ms max={:.2}ms",
            ms(times[60]), ms(times[113]), ms(times[119]));
    }
}

#[test]
fn dragging_the_scroll_bar_reaches_the_last_record_and_returns_to_the_top() {
    let mut rt = compact_runtime(10_000);
    let track = find(&rt, "scroll-bar").expect("scroll bar").rect;
    let thumb = find(&rt, "thumb").expect("thumb").rect;
    assert!(track[3] > 100.0, "the track spans the list: {track:?}");
    assert!(
        thumb[3] >= 32.0,
        "the thumb keeps a usable hit target: {thumb:?}"
    );
    assert!(built_rows(&rt).iter().any(|key| key == "history-row-000000"));

    // Drag from the thumb's end to the track's end in steps: every frame stays
    // virtualized, and the last record comes into view.
    let x = thumb[0] + thumb[2] / 2.0;
    let y = thumb[1] + thumb[3] - 2.0;
    let bottom = track[1] + track[3] - 1.0;
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    for step in 1..=10 {
        let at = y + (bottom - y) * step as f32 / 10.0;
        rt.pointer_move(x, at);
        rt.frame(1.0 / 60.0);
        assert!(
            built_rows(&rt).len() < 100,
            "step {step} builds only the viewport"
        );
    }
    rt.pointer_up(x, bottom);
    rt.frame(1.0 / 60.0);
    let rows = built_rows(&rt);
    assert!(
        rows.iter().any(|key| key == "history-row-009999"),
        "the drag reaches the last record"
    );
    assert!(!rows.iter().any(|key| key == "history-row-000000"));

    // Drag the thumb back to the track's start.
    let thumb = find(&rt, "thumb").expect("thumb").rect;
    let x = thumb[0] + thumb[2] / 2.0;
    let y = thumb[1] + 2.0;
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move(x, track[1] - 40.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, track[1] - 40.0);
    rt.frame(1.0 / 60.0);
    let rows = built_rows(&rt);
    assert!(
        rows.iter().any(|key| key == "history-row-000000"),
        "the drag returns to the top"
    );
    assert!(rows.len() < 100);
}

#[test]
fn the_wheel_scrolls_the_list_and_comes_back() {
    let mut rt = compact_runtime(10_000);
    let viewport = find(&rt, "history-list-scroll").expect("list viewport").rect;
    let top = find(&rt, "thumb").expect("thumb").rect[1];
    let (x, y) = (viewport[0] + viewport[2] / 2.0, viewport[1] + viewport[3] / 2.0);
    rt.wheel(x, y, -60_000.0);
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    let rows = built_rows(&rt);
    assert!(
        !rows.iter().any(|key| key == "history-row-000000"),
        "the wheel moves the window"
    );
    assert!(rows.len() < 100);
    let moved = find(&rt, "thumb").expect("thumb").rect[1];
    assert!(moved > top + 10.0, "the thumb follows the wheel: {top} -> {moved}");
    rt.wheel(x, y, 60_000.0);
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
    assert!(
        built_rows(&rt).iter().any(|key| key == "history-row-000000"),
        "the wheel comes back to the top"
    );
    let back = find(&rt, "thumb").expect("thumb").rect[1];
    assert!((back - top).abs() < 1.0, "the thumb returns: {back} vs {top}");
}

#[test]
fn the_scroll_bar_hides_without_overflow_through_search_and_resize() {
    let mut rt = compact_runtime(10_000);
    let full = find(&rt, "scroll-bar").expect("scroll bar").rect[3];
    assert!(full > 100.0);
    rt.update(|s, _| s.transcripts.query = TextEdit::new("009999"));
    rt.frame(0.0);
    assert_eq!(
        find(&rt, "scroll-bar").expect("scroll bar").rect[3],
        0.0,
        "one match fits, so the bar hides"
    );
    rt.set_viewport((500., 400.), 1.0);
    rt.frame(0.0);
    assert_eq!(
        find(&rt, "scroll-bar").expect("scroll bar").rect[3],
        0.0,
        "a resize keeps it hidden"
    );
    rt.update(|s, _| s.transcripts.query = TextEdit::default());
    rt.frame(0.0);
    let shorter = find(&rt, "scroll-bar").expect("scroll bar").rect[3];
    assert!(
        shorter > 0.0 && shorter < full,
        "clearing the search shows it in the shorter list: {shorter} of {full}"
    );

    let short = compact_runtime(5);
    assert_eq!(
        find(&short, "scroll-bar").expect("scroll bar").rect[3],
        0.0,
        "a short history has no bar"
    );
}

#[test]
fn the_thumb_is_proportional_and_keeps_a_usable_least_length() {
    let long = compact_runtime(10_000);
    let short = compact_runtime(50);
    let long_thumb = find(&long, "thumb").expect("thumb").rect[3];
    let short_thumb = find(&short, "thumb").expect("thumb").rect[3];
    assert!(
        long_thumb >= 32.0,
        "a 10k history keeps a usable thumb: {long_thumb}"
    );
    assert!(
        short_thumb > long_thumb,
        "a shorter history draws a longer thumb: {short_thumb} vs {long_thumb}"
    );
    assert!(short_thumb <= find(&short, "scroll-bar").expect("track").rect[3]);
}

#[test]
fn a_track_press_pages_toward_the_pointer_and_jumps_when_asked() {
    let mut rt = compact_runtime(10_000);
    let track = find(&rt, "scroll-bar").expect("track").rect;
    let thumb = find(&rt, "thumb").expect("thumb").rect;
    let x = track[0] + track[2] / 2.0;
    let y = track[1] + track[3] - 4.0;
    assert!(y > thumb[1] + thumb[3], "below the thumb");
    // A press below the thumb pages down, once per press.
    for _ in 0..3 {
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    let rows = built_rows(&rt);
    assert!(
        !rows.iter().any(|key| key == "history-row-000000"),
        "three pages leave the top"
    );
    assert!(rows.len() < 100);

    // With the jump preference, a press near the end jumps there.
    rt.set_system_scroller_jumps(true);
    rt.frame(0.0);
    let track = find(&rt, "scroll-bar").expect("track").rect;
    let end = track[1] + track[3] - 6.0;
    rt.pointer_move(x, end);
    rt.pointer_down(x, end);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, end);
    rt.frame(1.0 / 60.0);
    assert!(
        built_rows(&rt).iter().any(|key| key == "history-row-009999"),
        "a track jump reaches the end"
    );
}

#[test]
fn page_keys_move_the_record_and_keep_the_list_virtualized() {
    let mut rt = compact_runtime(10_000);
    rt.update(|_, tx| tx.focus("history-row-000000", false));
    rt.frame(0.0);
    rt.key(KeyEvent::from(Key::PageDown));
    rt.frame(0.0);
    let record = rt.state.transcripts.record.clone().expect("a record");
    assert_ne!(record, "000000", "Page Down moves the record");
    assert!(
        built_rows(&rt)
            .iter()
            .any(|key| key == &format!("history-row-{record}")),
        "the moved record is built"
    );
    assert!(built_rows(&rt).len() < 100);
    rt.key(KeyEvent::from(Key::PageUp));
    rt.frame(0.0);
    assert_eq!(rt.state.transcripts.record.as_deref(), Some("000000"));
}

#[test]
fn the_history_scroll_area_has_a_localized_name() {
    let mut rt = compact_runtime(10_000);
    let viewport = find(&rt, "history-list-scroll").expect("list viewport");
    assert_eq!(viewport.label.as_deref(), Some("History list"));
    rt.update(|s, _| s.lang = Lang::Spanish);
    rt.frame(0.0);
    let viewport = find(&rt, "history-list-scroll").expect("list viewport");
    assert_eq!(viewport.label.as_deref(), Some("Lista del historial"));
}

#[test]
fn details_get_the_same_bar_and_hide_it_when_the_transcript_fits() {
    let mut desktop = Desktop::new();
    desktop.page = Page::History;
    let mut f = seeded(1);
    f.showing_details = true;
    f.entries[0].cleaned = (0..200)
        .map(|i| format!("Detail line {i} with enough words to wrap in a narrow column.\n"))
        .collect();
    desktop.transcripts = f;
    let mut rt = Runtime::new(desktop, view, (500., 664.), Env::new(true, 1.0));
    rt.set_system_scroll_bars(rune::ScrollBars::Always);
    rt.frame(0.0);
    rt.frame(0.0);

    let track = find(&rt, "scroll-bar").expect("details scroll bar").rect;
    let thumb = find(&rt, "thumb").expect("thumb").rect;
    assert_eq!(
        find(&rt, "history-details-scroll")
            .expect("details viewport")
            .label
            .as_deref(),
        Some("Transcript details")
    );
    assert!(track[3] > 100.0, "long details overflow: {track:?}");
    let before = find(&rt, "history-metadata").expect("metadata");
    assert!(
        before.visible[3] <= 0.5,
        "the metadata starts below the viewport"
    );

    let x = thumb[0] + thumb[2] / 2.0;
    let y = thumb[1] + thumb[3] - 2.0;
    let bottom = track[1] + track[3] - 1.0;
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_move(x, bottom);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, bottom);
    rt.frame(1.0 / 60.0);
    let after = find(&rt, "history-metadata").expect("metadata");
    assert!(
        after.visible[3] > 0.5,
        "the drag reaches the end of the transcript: {:?}",
        after.visible
    );

    rt.update(|s, _| {
        s.transcripts.entries[0].cleaned = "short".into();
        s.transcripts.changed();
    });
    rt.frame(0.0);
    assert_eq!(
        find(&rt, "scroll-bar").expect("track").rect[3],
        0.0,
        "short details hide the bar"
    );
}

/// Measures the first-open disk read and JSON parse on a synthetic history file.
/// It sets the process-wide test directory, so run it alone.
#[test]
#[ignore = "performance probe; run with --ignored --nocapture"]
fn history_disk_probe() {    let n = 10_000;
    let dir = std::env::temp_dir().join("murmur-history-perf");
    std::fs::create_dir_all(&dir).unwrap();
    let mut text = String::new();
    for i in 0..n {
        text.push_str(&serde_json::to_string(&sample(&format!("{i:06}"))).unwrap());
        text.push('\n');
    }
    std::fs::write(dir.join("history.jsonl"), &text).unwrap();
    // The probe runs alone, so the process-wide test directory is safe to set.
    unsafe { std::env::set_var("MURMUR_TEST_DIR", &dir) };
    let t = Instant::now();
    let entries = crate::settings::read_history(usize::MAX).unwrap();
    println!(
        "disk n={n}: cold read_history={:.1}ms entries={} bytes={}",
        ms(t.elapsed()),
        entries.len(),
        text.len()
    );
    let t = Instant::now();
    let _ = crate::settings::read_history(usize::MAX);
    println!("disk n={n}: warm read_history={:.1}ms", ms(t.elapsed()));
    let _ = std::fs::remove_file(dir.join("history.jsonl"));
}
