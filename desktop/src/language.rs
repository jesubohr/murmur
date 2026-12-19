//! Speech language codes, labels and the Auto default.

/// Lets the speech model detect the language.
pub const AUTO: &str = "auto";

/// Every language the speech language list offers, in a stable order.
/// The speech model picker uses the same list, so a language stays
/// selectable even when the current model does not take it as a hint.
pub const ALL: &[&str] = &[
    "ar", "bg", "zh", "hr", "cs", "da", "nl", "en", "et", "fi", "fr", "de", "el", "he", "hi",
    "hu", "it", "ja", "ko", "lv", "lt", "mt", "no", "pl", "pt", "ro", "ru", "sk", "sl", "es",
    "sv", "th", "tr", "uk", "vi",
];

pub fn is_auto(code: &str) -> bool {
    code.is_empty() || code == AUTO
}

/// Returns the code to send to the model, or `None` for Auto.
pub fn requested(code: &str) -> Option<&str> {
    (!is_auto(code)).then_some(code)
}

/// A clear English label for a language code. Unknown codes stay visible.
pub fn label(code: &str) -> String {
    if is_auto(code) {
        return "Auto".into();
    }
    let name = match code {
        "ar" => "Arabic",
        "bg" => "Bulgarian",
        "cs" => "Czech",
        "da" => "Danish",
        "de" => "German",
        "el" => "Greek",
        "en" => "English",
        "es" => "Spanish",
        "et" => "Estonian",
        "fi" => "Finnish",
        "fr" => "French",
        "he" => "Hebrew",
        "hi" => "Hindi",
        "hr" => "Croatian",
        "hu" => "Hungarian",
        "it" => "Italian",
        "ja" => "Japanese",
        "ko" => "Korean",
        "lt" => "Lithuanian",
        "lv" => "Latvian",
        "mt" => "Maltese",
        "nl" => "Dutch",
        "no" => "Norwegian",
        "pl" => "Polish",
        "pt" => "Portuguese",
        "ro" => "Romanian",
        "ru" => "Russian",
        "sk" => "Slovak",
        "sl" => "Slovenian",
        "sv" => "Swedish",
        "th" => "Thai",
        "tr" => "Turkish",
        "uk" => "Ukrainian",
        "vi" => "Vietnamese",
        "zh" => "Chinese",
        _ => return code.to_uppercase(),
    };
    name.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_is_the_default_and_known_codes_have_labels() {
        assert!(is_auto(AUTO));
        assert!(is_auto(""));
        assert!(!is_auto("es"));
        assert_eq!(requested(AUTO), None);
        assert_eq!(requested("es"), Some("es"));
        assert_eq!(label("auto"), "Auto");
        assert_eq!(label("es"), "Spanish");
        assert_eq!(label("zh"), "Chinese");
        assert_eq!(label("xx"), "XX");
    }

    #[test]
    fn every_offered_language_has_a_unique_code_and_a_label() {
        for code in ALL {
            assert_eq!(code.len(), 2, "{code}");
            assert!(!is_auto(code), "{code}");
            assert_ne!(label(code), code.to_uppercase(), "{code}");
        }
        let mut sorted = ALL.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), ALL.len());
    }
}
