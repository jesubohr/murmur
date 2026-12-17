//! Reads vocabulary terms from TXT, CSV and JSON files.

use serde_json::Value;
use std::path::Path;

/// Terms in a vocabulary file, or a message that says why the file is not usable.
pub(super) fn parse(path: &Path, text: &str) -> Result<Vec<String>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_lowercase();
    match extension.as_str() {
        "txt" => Ok(parse_txt(text)),
        "csv" => parse_csv(text),
        "json" => parse_json(text),
        _ => Err("Choose a TXT, CSV, or JSON file.".into()),
    }
}

fn parse_txt(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

fn parse_csv(text: &str) -> Result<Vec<String>, String> {
    let rows = csv_rows(text)?;
    let Some(first) = rows.first() else {
        return Ok(Vec::new());
    };
    let header = first
        .iter()
        .position(|cell| matches!(cell.trim().to_lowercase().as_str(), "word" | "term"));
    let (column, rows) = match header {
        Some(column) => (column, &rows[1..]),
        None => (0, &rows[..]),
    };
    Ok(rows
        .iter()
        .filter_map(|row| row.get(column))
        .map(|cell| cell.trim())
        .filter(|cell| !cell.is_empty())
        .map(str::to_owned)
        .collect())
}

fn csv_rows(text: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = text.chars().peekable();
    let mut quoted = false;
    let mut closed_quote = false;
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    field.push('"');
                    chars.next();
                }
                '"' => {
                    quoted = false;
                    closed_quote = true;
                },
                _ => field.push(c),
            }
        } else {
            if closed_quote && !matches!(c, ',' | '\n' | '\r') {
                return Err("The CSV has text after a closing quote.".into());
            }
            if matches!(c, ',' | '\n') {
                closed_quote = false;
            }
            match c {
                '"' if field.is_empty() => quoted = true,
                '"' => return Err("The CSV has a quote inside an unquoted value.".into()),
                ',' => row.push(std::mem::take(&mut field)),
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                '\r' => {}
                _ => field.push(c),
            }
        }
    }
    if quoted {
        return Err("The CSV has a quoted value that does not end.".into());
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

fn parse_json(text: &str) -> Result<Vec<String>, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|error| format!("The JSON is not valid: {error}"))?;
    let items = match value {
        Value::Array(items) => items,
        Value::Object(mut object) => match object.remove("vocabulary") {
            Some(Value::Array(items)) => items,
            Some(_) => return Err("The \"vocabulary\" value must be a list.".into()),
            None => {
                return Err(
                    "The JSON must be a list of terms or an object with a \"vocabulary\" list."
                        .into(),
                );
            }
        },
        _ => {
            return Err(
                "The JSON must be a list of terms or an object with a \"vocabulary\" list.".into(),
            );
        }
    };
    items.into_iter().map(json_term).collect()
}

fn json_term(value: Value) -> Result<String, String> {
    match value {
        Value::String(term) => Ok(term),
        Value::Object(object) => ["word", "term"]
            .iter()
            .find_map(|key| object.get(*key).and_then(Value::as_str))
            .map(str::to_owned)
            .ok_or_else(|| "Each JSON object needs a \"word\" or \"term\" string.".into()),
        _ => Err("Each JSON item must be a string or an object with \"word\" or \"term\".".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::parse;
    use std::path::Path;

    fn terms(name: &str, text: &str) -> Result<Vec<String>, String> {
        parse(Path::new(name), text)
    }

    #[test]
    fn txt_keeps_phrases_accents_and_case() {
        let text = "\u{feff}Murmur\r\n  señor García  \n\nKubernetes cluster\n";
        assert_eq!(
            terms("terms.txt", text).unwrap(),
            ["Murmur", "señor García", "Kubernetes cluster"]
        );
    }

    #[test]
    fn csv_uses_a_word_or_term_header() {
        let text = "notes,Term\nfirst,Murmur\nsecond,\"Kubernetes, cluster\"\n";
        assert_eq!(
            terms("terms.csv", text).unwrap(),
            ["Murmur", "Kubernetes, cluster"]
        );
    }

    #[test]
    fn csv_header_without_rows_has_no_terms() {
        assert_eq!(terms("terms.csv", "word\n").unwrap(), Vec::<String>::new());
    }

    #[test]
    fn csv_without_a_header_uses_the_first_column() {
        let text = "Murmur,note one\nseñor García,note two\n";
        assert_eq!(
            terms("terms.csv", text).unwrap(),
            ["Murmur", "señor García"]
        );
    }

    #[test]
    fn csv_handles_quotes_crlf_and_blank_rows() {
        let text = "word\r\n\"Say \"\"hi\"\", now\"\r\n\r\n";
        assert_eq!(terms("terms.csv", text).unwrap(), ["Say \"hi\", now"]);
    }

    #[test]
    fn csv_rejects_an_unterminated_quote() {
        let error = terms("terms.csv", "word\n\"Murmur\n").unwrap_err();
        assert!(error.contains("does not end"), "{error}");
    }

    #[test]
    fn csv_rejects_misplaced_quotes() {
        for text in ["word\n\"Murmur\"extra", "word\nMur\"mur"] {
            assert!(terms("terms.csv", text).is_err());
        }
    }

    #[test]
    fn json_reads_strings_and_word_or_term_objects() {
        let text = r#"["Murmur", {"word": "señor García"}, {"term": "Kubernetes cluster"}]"#;
        assert_eq!(
            terms("terms.json", text).unwrap(),
            ["Murmur", "señor García", "Kubernetes cluster"]
        );
    }

    #[test]
    fn json_reads_a_murmur_vocabulary_array() {
        let text = r#"{"hotkey": "Ctrl+Shift+Space", "vocabulary": ["Murmur", "K8s"]}"#;
        assert_eq!(terms("settings.json", text).unwrap(), ["Murmur", "K8s"]);
    }

    #[test]
    fn json_rejects_values_that_are_not_terms() {
        for text in [
            "{\"word\": 3}",
            "[\"ok\", 3]",
            "[{\"name\": \"Murmur\"}]",
            "{\"vocabulary\": \"Murmur\"}",
            "not json",
        ] {
            assert!(terms("terms.json", text).is_err(), "{text}");
        }
    }

    #[test]
    fn unknown_extensions_are_rejected() {
        assert!(terms("terms.pdf", "Murmur").is_err());
    }
}
