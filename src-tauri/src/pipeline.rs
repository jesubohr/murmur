//! Samples in, text out: speech to text, optional LLM cleanup, replacements.

use crate::{audio, llm::Llm, settings::Settings, stt::Stt};
use anyhow::Result;
use serde::Serialize;
use std::time::Instant;

/// The LLM context holds 4096 tokens and the few-shot prompt uses a big part of it.
const CLEANUP_CHUNK_CHARS: usize = 1200;

#[derive(Clone, Copy)]
pub enum Stage {
    Transcribing,
    Polishing,
}

#[derive(Serialize, Clone, Debug)]
pub struct Output {
    pub raw: String,
    pub cleaned: String,
    pub audio_s: f32,
    pub cleanup_used: bool,
    pub stt_ms: u64,
    pub llm_ms: u64,
    pub total_ms: u64,
    pub llm_tokens_per_s: f64,
}

/// Returns `None` when there is nothing to paste (too short, silent or empty).
/// `on_progress` gets each stage with a 0..1 value. Every stage starts with 0.0. An error from it stops the work.
pub fn run(stt: &mut Stt, llm: Option<&mut Llm>, settings: &Settings, samples: &[f32], on_progress: impl Fn(Stage, f32) -> Result<()>) -> Result<Option<Output>> {
    if !audio::has_speech(samples) {
        return Ok(None);
    }
    let start = Instant::now();

    on_progress(Stage::Transcribing, 0.0)?;
    let raw = stt.transcribe(samples, |progress| on_progress(Stage::Transcribing, progress))?;
    let stt_ms = start.elapsed().as_millis() as u64;
    if raw.is_empty() {
        return Ok(None);
    }

    let mut output = polish(llm, settings, &raw, |progress| on_progress(Stage::Polishing, progress))?;
    if output.cleaned.trim().is_empty() {
        return Ok(None);
    }
    output.audio_s = samples.len() as f32 / audio::SAMPLE_RATE as f32;
    output.stt_ms = stt_ms;
    output.total_ms = start.elapsed().as_millis() as u64;
    Ok(Some(output))
}

/// Cleans a raw transcript with the LLM (when enabled) and applies the replacements.
/// `on_progress` gets 0..1 before each part of the transcript, only when the LLM runs. An error from it stops the work.
pub fn polish(llm: Option<&mut Llm>, settings: &Settings, raw: &str, on_progress: impl Fn(f32) -> Result<()>) -> Result<Output> {
    let start = Instant::now();
    let mut cleaned = raw.to_string();
    let mut speeds = vec![];
    if let (true, Some(llm), true) = (settings.cleanup_enabled, llm, !raw.trim().is_empty()) {
        if only_hesitations(raw) {
            return Ok(Output { raw: raw.to_string(), cleaned: String::new(), audio_s: 0.0, cleanup_used: true, stt_ms: 0, llm_ms: 0, total_ms: 0, llm_tokens_per_s: 0.0 });
        }
        let parts = split_for_cleanup(raw);
        let mut cleaned_parts = Vec::with_capacity(parts.len());
        for (i, part) in parts.iter().enumerate() {
            on_progress(i as f32 / parts.len() as f32)?;
            let context = i.checked_sub(1).map(|previous| context_tail(parts[previous]));
            match llm.cleanup(part, &settings.vocabulary, context) {
                Ok(result) => {
                    speeds.push(result.tokens_per_s);
                    cleaned_parts.push(result.text);
                    continue;
                }
                Err(error) => log::warn!("LLM cleanup failed, using the raw text: {error:#}"),
            }
            cleaned_parts.push(part.to_string());
        }
        cleaned = cleaned_parts.join("\n\n");
    }
    let cleanup_used = !speeds.is_empty();
    let llm_tokens_per_s = speeds.iter().fold(0.0, |total, speed| total + speed) / speeds.len().max(1) as f64;
    let llm_ms = start.elapsed().as_millis() as u64;

    for replacement in settings.replacements.iter().filter(|r| !r.from.is_empty()) {
        cleaned = cleaned.replace(&replacement.from, &replacement.to);
    }
    Ok(Output { raw: raw.to_string(), cleaned, audio_s: 0.0, cleanup_used, stt_ms: 0, llm_ms, total_ms: llm_ms, llm_tokens_per_s })
}

fn context_tail(text: &str) -> &str {
    let start = text.char_indices().rev().nth(299).map_or(0, |(i, _)| i);
    &text[start..]
}

/// Splits the text into parts of at most `CLEANUP_CHUNK_CHARS` characters, after a sentence end when possible.
fn split_for_cleanup(text: &str) -> Vec<&str> {
    let mut parts = vec![];
    let mut rest = text;
    while let Some((limit, _)) = rest.char_indices().nth(CLEANUP_CHUNK_CHARS) {
        let window = &rest[..limit];
        let sentence_end = [". ", "? ", "! "].iter().filter_map(|end| window.rfind(end)).max().map(|i| i + 2);
        let cut = sentence_end.or_else(|| window.rfind(' ').map(|i| i + 1)).unwrap_or(limit);
        let (part, tail) = rest.split_at(cut);
        parts.push(part.trim());
        rest = tail.trim_start();
    }
    parts.push(rest);
    parts.retain(|part| !part.is_empty());
    parts
}

fn only_hesitations(text: &str) -> bool {
    let mut words = text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).peekable();
    words.peek().is_some() && words.all(|word| matches!(word.to_lowercase().as_str(), "uh" | "um" | "mhm" | "mm" | "hmm" | "er"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_tail_respects_unicode_boundaries() {
        let text = format!("{} end", "ñ".repeat(300));
        let tail = context_tail(&text);
        assert_eq!(tail.chars().count(), 300);
        assert!(tail.ends_with(" end"));
    }

    #[test]
    fn split_preserves_transcript_at_sentence_boundaries() {
        let text = format!("{}Next sentence.", "First sentence. ".repeat(100));
        let parts = split_for_cleanup(&text);
        assert!(parts.len() > 1);
        assert_eq!(parts.join(" "), text);
    }

    #[test]
    fn split_preserves_long_unbroken_unicode() {
        let text = "ñ界".repeat(CLEANUP_CHUNK_CHARS + 1);
        let parts = split_for_cleanup(&text);
        assert!(parts.iter().all(|part| part.chars().count() <= CLEANUP_CHUNK_CHARS));
        assert_eq!(parts.concat(), text);
    }

    #[test]
    fn only_standalone_hesitations_are_empty() {
        assert!(only_hesitations("Um, uh. Mhm!"));
        assert!(!only_hesitations("Say uh"));
        assert!(!only_hesitations("..."));
        assert!(!only_hesitations("uh 42"));
    }

    #[test]
    fn unavailable_or_disabled_cleanup_preserves_hesitations() {
        for enabled in [false, true] {
            let mut settings = Settings::default();
            settings.cleanup_enabled = enabled;
            let output = polish(None, &settings, "uh", |_| Ok(())).unwrap();
            assert_eq!(output.cleaned, "uh");
            assert!(!output.cleanup_used);
        }
    }
}
