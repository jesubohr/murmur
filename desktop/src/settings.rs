//! Settings, history and well-known folders.

use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
};

const APP_ID: &str = "com.murmur.app";

pub fn test_dir() -> Option<PathBuf> {
    if cfg!(debug_assertions) {
        return std::env::var_os("MURMUR_TEST_DIR").map(PathBuf::from);
    }
    None
}

/// `%APPDATA%\com.murmur.app`: settings, history and models.
pub fn app_dir() -> PathBuf {
    test_dir().unwrap_or_else(default_dir)
}

fn default_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(APP_ID)
}

pub fn models_dir() -> PathBuf {
    default_dir().join("models")
}

/// `%LOCALAPPDATA%\com.murmur.app\logs`
pub fn log_dir() -> PathBuf {
    if let Some(dir) = test_dir() {
        return dir.join("logs");
    }
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default())
        .join(APP_ID)
        .join("logs")
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Replacement {
    pub from: String,
    pub to: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub hotkey: String,
    /// `None` means the system default microphone.
    pub input_device: Option<String>,
    /// "gpu" or "cpu"
    pub stt_device: String,
    pub speech_model: crate::models::SpeechModel,
    /// Preferred speech language code, or "auto" to let the model detect it.
    pub speech_language: String,
    /// Interface language: "system", "en", or "es".
    pub interface_language: String,
    pub cleanup_model: crate::models::CleanupModel,
    pub cleanup_enabled: bool,
    pub vocabulary: Vec<String>,
    pub replacements: Vec<Replacement>,
    /// "paste" or "clipboard"
    pub paste_mode: String,
    pub sounds: bool,
    pub launch_at_login: bool,
    /// False while first-launch onboarding is pending. A settings file written
    /// before onboarding existed has no such field and belongs to a set-up
    /// profile, so it reads as true.
    #[serde(default = "onboarding_done")]
    pub onboarding_completed: bool,
}

fn onboarding_done() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: "Ctrl+Shift+Space".into(),
            input_device: None,
            stt_device: "gpu".into(),
            speech_model: Default::default(),
            speech_language: crate::language::AUTO.into(),
            interface_language: crate::i18n::SYSTEM.into(),
            cleanup_model: Default::default(),
            cleanup_enabled: true,
            vocabulary: vec![],
            replacements: vec![],
            paste_mode: "paste".into(),
            sounds: true,
            launch_at_login: false,
            onboarding_completed: false,
        }
    }
}

impl Settings {
    fn path() -> PathBuf {
        app_dir().join("settings.json")
    }

    pub fn exists() -> bool {
        Self::path().exists()
    }

    pub fn load() -> Self {
        fs::read_to_string(Self::path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> anyhow::Result<()> {
        fs::create_dir_all(app_dir())?;
        fs::write(Self::path(), serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    /// RFC 3339, UTC
    pub timestamp: String,
    pub raw: String,
    pub cleaned: String,
    pub stt_ms: u64,
    pub llm_ms: u64,
    pub total_ms: u64,
    pub cleanup_used: bool,
    /// The speech model that produced this entry. Entries written before this
    /// field existed have none, and the History details leave the row out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speech_model: Option<String>,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Formats the Unix time in milliseconds as RFC 3339 (UTC).
pub fn rfc3339(ms: u64) -> String {
    let secs = (ms / 1000) as i64;
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest % 3600 / 60, rest % 60)
}

/// Formats the current time as RFC 3339 (UTC) and returns it with the Unix time in milliseconds.
pub fn now_rfc3339() -> (String, u64) {
    let ms = now_ms();
    (rfc3339(ms), ms)
}

/// Reads an RFC 3339 timestamp in UTC (`2026-12-13T10:00:00Z`, with an
/// optional fraction or `+00:00`) as Unix time in milliseconds. Other
/// offsets and malformed text return `None`.
pub fn parse_rfc3339_ms(text: &str) -> Option<u64> {
    let bytes = text.as_bytes();
    if bytes.len() < 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year: i64 = text.get(0..4)?.parse().ok()?;
    let month: i64 = text.get(5..7)?.parse().ok()?;
    let day: i64 = text.get(8..10)?.parse().ok()?;
    let hour: i64 = text.get(11..13)?.parse().ok()?;
    let minute: i64 = text.get(14..16)?.parse().ok()?;
    let second: i64 = text.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    let rest = &text[19..];
    let rest = match rest.strip_prefix('.') {
        Some(fraction) => fraction.trim_start_matches(|c: char| c.is_ascii_digit()),
        None => rest,
    };
    if rest != "Z" && rest != "+00:00" {
        return None;
    }
    let days = days_from_civil(year, month, day);
    let secs = days * 86_400 + hour * 3600 + minute * 60 + second;
    (secs >= 0).then(|| secs as u64 * 1000)
}

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let year_of_era = y - era * 400;
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn history_path() -> PathBuf {
    app_dir().join("history.jsonl")
}

pub fn append_history(entry: &HistoryEntry) -> anyhow::Result<()> {
    fs::create_dir_all(app_dir())?;
    let mut file = OpenOptions::new().create(true).append(true).open(history_path())?;
    writeln!(file, "{}", serde_json::to_string(entry)?)?;
    Ok(())
}

/// Newest first.
pub fn read_history(limit: usize) -> std::io::Result<Vec<HistoryEntry>> {
    Ok(parse_history(&fs::read_to_string(history_path())?, limit))
}

fn parse_history(text: &str, limit: usize) -> Vec<HistoryEntry> {
    text.lines()
        .rev()
        .filter_map(|line| serde_json::from_str(line).ok())
        .take(limit)
        .collect()
}

pub fn clear_history() -> std::io::Result<()> {
    match fs::remove_file(history_path()) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

/// Removes the entry with this id. Lines that do not parse stay in the file.
pub fn delete_history(id: &str) -> anyhow::Result<()> {
    let Ok(text) = fs::read_to_string(history_path()) else { return Ok(()) };
    fs::write(history_path(), without_entry(&text, id))?;
    Ok(())
}

fn without_entry(text: &str, id: &str) -> String {
    let is_entry = |line: &&str| {
        serde_json::from_str::<serde_json::Value>(line).is_ok_and(|value| value["id"].as_str() == Some(id))
    };
    text.lines().filter(|line| !is_entry(line)).map(|line| format!("{line}\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::{HistoryEntry, Settings, parse_history};

    #[test]
    fn onboarding_is_pending_only_for_a_saved_pending_state() {
        // A profile saved before onboarding existed is already set up.
        let existing: Settings = serde_json::from_str(r#"{"hotkey":"Ctrl+Shift+Space"}"#).unwrap();
        assert!(existing.onboarding_completed);
        // A fresh profile starts pending and resumes until it finishes.
        assert!(!Settings::default().onboarding_completed);
        let pending: Settings = serde_json::from_str(r#"{"onboardingCompleted":false}"#).unwrap();
        assert!(!pending.onboarding_completed);
        let finished: Settings = serde_json::from_str(r#"{"onboardingCompleted":true}"#).unwrap();
        assert!(finished.onboarding_completed);
    }

    #[test]
    fn interface_language_defaults_to_system_and_round_trips() {
        let old: Settings = serde_json::from_str(r#"{"hotkey":"Ctrl+Shift+Space"}"#).unwrap();
        assert_eq!(old.interface_language, "system");
        let mut settings = old;
        settings.interface_language = "es".into();
        let json = serde_json::to_value(&settings).unwrap();
        assert_eq!(json["interfaceLanguage"], "es");
        let back: Settings = serde_json::from_value(json).unwrap();
        assert_eq!(back.interface_language, "es");
    }

    #[test]
    fn speech_language_defaults_for_old_settings_and_round_trips() {
        let old: Settings = serde_json::from_str(r#"{"hotkey":"Ctrl+Shift+Space"}"#).unwrap();
        assert_eq!(old.speech_language, "auto");
        let mut settings = old;
        settings.speech_language = "es".into();
        let json = serde_json::to_value(&settings).unwrap();
        assert_eq!(json["speechLanguage"], "es");
        let back: Settings = serde_json::from_value(json).unwrap();
        assert_eq!(back.speech_language, "es");
    }

    fn entry(id: usize) -> HistoryEntry {
        HistoryEntry {
            id: id.to_string(),
            timestamp: "2026-12-13T10:00:00Z".into(),
            raw: format!("raw {id}"),
            cleaned: format!("cleaned {id}"),
            stt_ms: 1200,
            llm_ms: 800,
            total_ms: 2000,
            cleanup_used: true,
            speech_model: None,
        }
    }

    #[test]
    fn parse_history_reads_newest_first_beyond_the_display_limit() {
        let text: String = (0..250)
            .map(|id| format!("{}\n", serde_json::to_string(&entry(id)).unwrap()))
            .collect();
        let shown = parse_history(&text, 200);
        let all = parse_history(&text, usize::MAX);
        assert_eq!(shown.len(), 200);
        assert_eq!(shown[0].id, "249");
        assert_eq!(all.len(), 250);
        assert_eq!(all[0].id, "249");
        assert_eq!(all[249].id, "0");
    }

    #[test]
    fn history_entries_from_before_model_metadata_still_read() {
        let old = r#"{"id":"1","timestamp":"2026-12-13T10:00:00Z","raw":"r","cleaned":"c","sttMs":1,"llmMs":2,"totalMs":3,"cleanupUsed":true}"#;
        let entry: HistoryEntry = serde_json::from_str(old).unwrap();
        assert_eq!(entry.speech_model, None);
        // An older app reading a newer entry ignores what it does not know.
        let new = HistoryEntry { speech_model: Some("Parakeet v3".into()), ..entry };
        let json = serde_json::to_string(&new).unwrap();
        assert!(json.contains(r#""speechModel":"Parakeet v3""#));
        let back: HistoryEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(back.speech_model.as_deref(), Some("Parakeet v3"));
    }

    #[test]
    fn timestamps_round_trip_and_reject_other_offsets() {
        for text in [
            "1970-01-01T00:00:00Z",
            "2026-12-13T10:00:00Z",
            "2024-02-29T23:59:59Z",
        ] {
            let ms = super::parse_rfc3339_ms(text).unwrap();
            assert_eq!(super::rfc3339(ms), text);
        }
        assert_eq!(
            super::parse_rfc3339_ms("2026-12-13T10:00:00.250Z"),
            super::parse_rfc3339_ms("2026-12-13T10:00:00Z")
        );
        assert_eq!(
            super::parse_rfc3339_ms("2026-12-13T12:00:00+02:00"),
            None
        );
        for bad in ["", "2026-12-13", "not a time", "2026-13-01T00:00:00Z"] {
            assert_eq!(super::parse_rfc3339_ms(bad), None, "{bad}");
        }
    }
}
