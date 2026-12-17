mod vocabulary;

use super::{Desktop, hint, section};
use crate::{
    settings::Replacement,
    ui::{base::ButtonVariant, button::Button, icons, input::Input, textarea::Textarea},
};
use rune::{El, TextEdit, col, row, text};
use rune_ui_style::Theme;
use std::collections::HashSet;

#[derive(Default)]
pub(super) struct Dictionary {
    term: TextEdit,
    source: TextEdit,
    from: TextEdit,
    to: TextEdit,
    editing: Option<usize>,
    importing: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Imported {
    added: usize,
    duplicates: usize,
}

fn add_term(s: &mut Desktop, term: String) {
    let term = term.trim();
    if term.is_empty()
        || s.settings
            .vocabulary
            .iter()
            .any(|known| known.to_lowercase() == term.to_lowercase())
    {
        return;
    }
    s.settings.vocabulary.push(term.into());
    s.save();
}

fn merge_terms(existing: &mut Vec<String>, terms: impl IntoIterator<Item = String>) -> Imported {
    let mut known: HashSet<String> = existing.iter().map(|term| term.to_lowercase()).collect();
    let mut imported = Imported::default();
    for term in terms {
        let term = term.trim();
        if term.is_empty() {
            continue;
        }
        if !known.insert(term.to_lowercase()) {
            imported.duplicates += 1;
            continue;
        }
        existing.push(term.to_owned());
        imported.added += 1;
    }
    imported
}

fn import_notice(imported: Imported) -> String {
    if imported.added == 0 {
        return if imported.duplicates == 0 {
            "The file has no vocabulary terms.".into()
        } else {
            format!("No new terms. Skipped {} duplicates.", imported.duplicates)
        };
    }
    let noun = if imported.added == 1 { "term" } else { "terms" };
    let mut message = format!("Added {} vocabulary {noun}", imported.added);
    if imported.duplicates > 0 {
        message.push_str(&format!(" and skipped {} duplicates", imported.duplicates));
    }
    message.push('.');
    message
}

pub(super) fn import_file(s: &mut Desktop) {
    let Some(path) = rfd::FileDialog::new()
        .set_title("Import vocabulary")
        .add_filter("Vocabulary", &["txt", "csv", "json"])
        .pick_file()
    else {
        return;
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => return s.notice(format!("Could not read this file: {error}")),
    };
    let terms = match vocabulary::parse(&path, &text) {
        Ok(terms) => terms,
        Err(error) => return s.notice(format!("Could not import the vocabulary file. {error}")),
    };
    let imported = merge_terms(&mut s.settings.vocabulary, terms);
    let added = imported.added;
    s.notice(import_notice(imported));
    if added > 0 {
        s.save();
    }
}

fn submit_term(s: &mut Desktop) {
    let term = s.dictionary.term.text.clone();
    add_term(s, term);
    s.dictionary.term = TextEdit::new("");
}

fn save_replacement(s: &mut Desktop) {
    let from = s.dictionary.from.text.trim().to_owned();
    if from.is_empty() {
        s.notice("Enter the words to replace.");
        return;
    }
    let replacement = Replacement {
        from,
        to: s.dictionary.to.text.clone(),
    };
    if let Some(index) = s
        .dictionary
        .editing
        .filter(|&i| i < s.settings.replacements.len())
    {
        s.settings.replacements[index] = replacement;
    } else {
        s.settings.replacements.push(replacement);
    }
    s.dictionary.from = TextEdit::new("");
    s.dictionary.to = TextEdit::new("");
    s.dictionary.editing = None;
    s.save();
}

pub(super) fn view(s: &Desktop, t: &Theme) -> El {
    let mut page = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(section(t, "Vocabulary"))
                .child(rune::spacer())
                .child(
                    row()
                        .gap(8.)
                        .center_y()
                        .child(
                            Button::new("import-vocabulary-file", "Import file")
                                .variant(ButtonVariant::Secondary)
                                .size(rune_ui_style::Size::Sm)
                                .on_press(import_file)
                                .build(t),
                        )
                        .child(
                            Button::new(
                                "find-terms",
                                if s.dictionary.importing {
                                    "Close import"
                                } else {
                                    "Find terms in text"
                                },
                            )
                            .variant(ButtonVariant::Secondary)
                            .size(rune_ui_style::Size::Sm)
                            .on_press(|s: &mut Desktop| {
                                s.dictionary.importing = !s.dictionary.importing;
                                if !s.dictionary.importing {
                                    s.dictionary.source = TextEdit::new("");
                                }
                            })
                            .build(t),
                        ),
                ),
        )
        .child(hint(
            t,
            "Add names and terms you want Murmur to spell exactly.",
        ))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    Input::new("vocabulary-term", &s.dictionary.term, |s: &mut Desktop| {
                        &mut s.dictionary.term
                    })
                    .name("Vocabulary term")
                    .placeholder("Add a word or phrase")
                    .on_submit(submit_term)
                    .build(t)
                    .grow(1.0)
                    .shrink(),
                )
                .child(
                    Button::new("add-vocabulary", "Add")
                        .disabled(s.dictionary.term.text.trim().is_empty())
                        .on_press(submit_term)
                        .build(t),
                ),
        );
    let mut terms = row().w_full().flex_wrap().gap(7.);
    for (index, term) in s.settings.vocabulary.iter().enumerate() {
        terms = terms.child(
            row()
                .pl(10.)
                .radius(8.)
                .fill(t.c.accent.bg)
                .gap(4.)
                .center_y()
                .child(
                    text(term.clone())
                        .font(t.ty.base)
                        .color(t.c.accent.fg)
                        .max_w(300.)
                        .truncate(),
                )
                .child(
                    Button::new(format!("remove-term-{index}"), "Remove")
                        .icon_only(&icons::CLOSE)
                        .size(rune_ui_style::Size::Sm)
                        .name(format!("Remove {term}"))
                        .variant(ButtonVariant::Ghost)
                        .on_press(move |s: &mut Desktop| {
                            s.settings.vocabulary.remove(index);
                            s.save();
                        })
                        .build(t),
                ),
        );
    }
    if !s.settings.vocabulary.is_empty() {
        page = page.child(terms);
    }
    if s.dictionary.importing {
        page = page
            .child(
                Textarea::new(
                    "vocabulary-source",
                    &s.dictionary.source,
                    |s: &mut Desktop| &mut s.dictionary.source,
                )
                .name("Text to find vocabulary terms")
                .placeholder("Paste text that contains names or technical terms")
                .rows(4, 8)
                .build(t),
            )
            .child(
                Button::new("import-text-file", "Open text file")
                    .variant(ButtonVariant::Secondary)
                    .on_press(|s: &mut Desktop| {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Text", &["txt", "md", "srt", "vtt"])
                            .pick_file()
                        {
                            match std::fs::read_to_string(path) {
                                Ok(text) => s.dictionary.source = TextEdit::new(text),
                                Err(error) => {
                                    s.notice(format!("Could not read this file: {error}"))
                                }
                            }
                        }
                    })
                    .build(t),
            );
        let suggestions = find_terms(&s.dictionary.source.text, &s.settings.vocabulary);
        if suggestions.is_empty() && !s.dictionary.source.text.is_empty() {
            page = page.child(hint(t, "No new terms found."));
        }
        for (index, term) in suggestions.into_iter().enumerate() {
            page = page.child(
                Button::new(format!("suggest-term-{index}"), format!("Add {term}"))
                    .variant(ButtonVariant::Secondary)
                    .on_press(move |s: &mut Desktop| add_term(s, term.clone()))
                    .build(t),
            );
        }
    }
    page = page
        .child(rune::el().w_full().h(1.).my(10.).fill(t.c.line))
        .child(section(t, "Replacements"))
        .child(hint(
            t,
            "Replace spoken words with the text you want to write.",
        ));
    for (index, replacement) in s.settings.replacements.iter().enumerate() {
        page = page.child(
            col()
                .w_full()
                .gap(4.0)
                .child(
                    text(replacement.from.clone())
                        .font(t.ty.base)
                        .color(t.ink()),
                )
                .child(hint(
                    t,
                    if replacement.to.is_empty() {
                        "Remove these words".into()
                    } else {
                        replacement.to.clone()
                    },
                ))
                .child(
                    row()
                        .gap(8.0)
                        .child(
                            Button::new(format!("edit-replacement-{index}"), "Edit")
                                .name(format!("Edit replacement {}", index + 1))
                                .variant(ButtonVariant::Secondary)
                                .on_press(move |s: &mut Desktop| {
                                    let item = &s.settings.replacements[index];
                                    s.dictionary.from = TextEdit::new(item.from.clone());
                                    s.dictionary.to = TextEdit::new(item.to.clone());
                                    s.dictionary.editing = Some(index);
                                })
                                .build(t),
                        )
                        .child(
                            Button::new(format!("remove-replacement-{index}"), "Remove")
                                .name(format!("Remove replacement {}", index + 1))
                                .variant(ButtonVariant::Ghost)
                                .on_press(move |s: &mut Desktop| {
                                    s.settings.replacements.remove(index);
                                    if let Some(editing) = s.dictionary.editing {
                                        if editing == index {
                                            s.dictionary.editing = None;
                                            s.dictionary.from = TextEdit::new("");
                                            s.dictionary.to = TextEdit::new("");
                                        } else if editing > index {
                                            s.dictionary.editing = Some(editing - 1);
                                        }
                                    }
                                    s.save();
                                })
                                .build(t),
                        ),
                ),
        );
    }
    page = page
        .child(hint(t, "When I say"))
        .child(
            Input::new("replacement-from", &s.dictionary.from, |s: &mut Desktop| {
                &mut s.dictionary.from
            })
            .name("When I say")
            .placeholder("Words to replace")
            .build(t),
        )
        .child(hint(t, "Write"))
        .child(
            Textarea::new("replacement-to", &s.dictionary.to, |s: &mut Desktop| {
                &mut s.dictionary.to
            })
            .name("Write")
            .placeholder("Write this instead")
            .rows(2, 6)
            .build(t),
        )
        .child(
            row().w_full().child(
                Button::new(
                    "save-replacement",
                    if s.dictionary.editing.is_some() {
                        "Save replacement"
                    } else {
                        "Add replacement"
                    },
                )
                .disabled(s.dictionary.from.text.trim().is_empty())
                .on_press(save_replacement)
                .build(t),
            ),
        );
    if s.dictionary.editing.is_some() {
        page = page.child(
            Button::new("cancel-replacement", "Cancel edit")
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut Desktop| {
                    s.dictionary.editing = None;
                    s.dictionary.from = TextEdit::new("");
                    s.dictionary.to = TextEdit::new("");
                })
                .build(t),
        );
    }
    page
}

fn starts_sentence(text: &str, index: usize) -> bool {
    text[..index]
        .chars()
        .rev()
        .find(|c| {
            !matches!(
                c,
                ' ' | '\t' | '\r' | '"' | '\'' | '(' | '[' | '*' | '-' | '•'
            )
        })
        .map_or(true, |c| matches!(c, '.' | '!' | '?' | '¿' | '¡' | '\n'))
}

fn find_terms(text: &str, known: &[String]) -> Vec<String> {
    let mut counts: Vec<(String, String, usize)> = Vec::new();
    let mut words = text.char_indices().peekable();
    while let Some((start, ch)) = words.next() {
        if !ch.is_alphanumeric() {
            continue;
        }
        let mut end = start + ch.len_utf8();
        while let Some(&(index, next)) = words.peek() {
            if next.is_alphanumeric() || matches!(next, '.' | '_' | '-' | '+' | '#') {
                end = index + next.len_utf8();
                words.next();
            } else {
                break;
            }
        }
        let word = text[start..end].trim_end_matches(['.', '_', '-']);
        let key = word.to_lowercase();
        if word.chars().count() < 2
            || !word.chars().any(char::is_alphabetic)
            || known.iter().any(|term| term.to_lowercase() == key)
        {
            continue;
        }
        let chars: Vec<char> = word.chars().collect();
        let name = chars[0].is_uppercase() && !starts_sentence(text, start);
        let unusual = chars
            .windows(2)
            .any(|pair| pair[0].is_lowercase() && pair[1].is_uppercase())
            || (chars[0].is_uppercase()
                && chars.iter().all(|c| c.is_uppercase() || c.is_numeric()))
            || chars.iter().any(|c| c.is_numeric());
        if !name && !unusual {
            continue;
        }
        if let Some(entry) = counts.iter_mut().find(|entry| entry.0 == key) {
            entry.2 += 1;
        } else {
            counts.push((key, word.into(), 1));
        }
    }
    counts.sort_by(|a, b| b.2.cmp(&a.2));
    counts.into_iter().take(20).map(|entry| entry.1).collect()
}

#[cfg(test)]
mod tests {
    use super::{Imported, find_terms, import_notice, merge_terms};

    #[test]
    fn merge_keeps_existing_terms_and_dedupes_case_insensitively() {
        let mut vocabulary = vec!["Murmur".to_owned()];
        let imported = merge_terms(
            &mut vocabulary,
            ["murmur".to_owned(), "señor García".to_owned()],
        );
        assert_eq!(vocabulary, ["Murmur", "señor García"]);
        assert_eq!(
            imported,
            Imported {
                added: 1,
                duplicates: 1
            }
        );
    }

    #[test]
    fn merge_counts_duplicates_within_the_file() {
        let mut vocabulary = Vec::new();
        let imported = merge_terms(
            &mut vocabulary,
            ["K8s".to_owned(), "k8s".to_owned(), "K8S".to_owned()],
        );
        assert_eq!(vocabulary, ["K8s"]);
        assert_eq!(
            imported,
            Imported {
                added: 1,
                duplicates: 2
            }
        );
    }

    #[test]
    fn import_notice_reports_counts_and_empty_files() {
        assert_eq!(
            import_notice(Imported {
                added: 1,
                duplicates: 0
            }),
            "Added 1 vocabulary term."
        );
        assert_eq!(
            import_notice(Imported {
                added: 2,
                duplicates: 3
            }),
            "Added 2 vocabulary terms and skipped 3 duplicates."
        );
        assert_eq!(
            import_notice(Imported {
                added: 0,
                duplicates: 2
            }),
            "No new terms. Skipped 2 duplicates."
        );
        assert_eq!(
            import_notice(Imported::default()),
            "The file has no vocabulary terms."
        );
    }

    #[test]
    fn finds_names_acronyms_mixed_case_and_digit_terms() {
        let terms = find_terms(
            "Start with PgBouncer and K8s. We use NASA with Alice. NASA works.",
            &[],
        );
        assert_eq!(terms, ["NASA", "PgBouncer", "K8s", "Alice"]);
    }

    #[test]
    fn skips_known_terms_and_sentence_starts() {
        let terms = find_terms(
            "Alice writes. Bob uses pGAdmin and K8s.",
            &["pgadmin".into()],
        );
        assert_eq!(terms, ["K8s"]);
    }
}
