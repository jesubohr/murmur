mod vocabulary;

use super::{Desktop, hint, section};
use crate::{
    i18n::{self, Text},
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

pub(super) fn import_file(s: &mut Desktop) {
    let lang = s.lang;
    let Some(path) = rfd::FileDialog::new()
        .set_title(i18n::t(lang, Text::ImportVocabulary))
        .add_filter(i18n::t(lang, Text::VocabularyFilter), &["txt", "csv", "json"])
        .pick_file()
    else {
        return;
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            return s.notice(i18n::with_detail(
                lang,
                Text::CouldNotReadFile,
                &error.to_string(),
            ));
        }
    };
    let terms = match vocabulary::parse(&path, &text) {
        Ok(terms) => terms,
        Err(error) => {
            return s.notice(i18n::with_detail(
                lang,
                Text::CouldNotImportVocabulary,
                &error,
            ));
        }
    };
    let imported = merge_terms(&mut s.settings.vocabulary, terms);
    let added = imported.added;
    s.notice(i18n::import_notice(lang, added, imported.duplicates));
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
        s.notice(i18n::t(s.lang, Text::EnterWordsToReplace));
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
    let lang = s.lang;
    let mut page = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(section(t, i18n::t(lang, Text::VocabularyFilter)))
                .child(rune::spacer())
                .child(
                    row()
                        .gap(8.)
                        .center_y()
                        .child(
                            Button::new("import-vocabulary-file", i18n::t(lang, Text::ImportFile))
                                .variant(ButtonVariant::Secondary)
                                .size(rune_ui_style::Size::Sm)
                                .on_press(import_file)
                                .build(t),
                        )
                        .child(
                            Button::new(
                                "find-terms",
                                i18n::t(
                                    lang,
                                    if s.dictionary.importing {
                                        Text::CloseImport
                                    } else {
                                        Text::FindTermsInText
                                    },
                                ),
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
        .child(hint(t, i18n::t(lang, Text::VocabularyHint)))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    Input::new("vocabulary-term", &s.dictionary.term, |s: &mut Desktop| {
                        &mut s.dictionary.term
                    })
                    .name(i18n::t(lang, Text::VocabularyFilter))
                    .placeholder(i18n::t(lang, Text::AddWordPlaceholder))
                    .on_submit(submit_term)
                    .build(t)
                    .grow(1.0)
                    .shrink(),
                )
                .child(
                    Button::new("add-vocabulary", i18n::t(lang, Text::Add))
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
                    Button::new(format!("remove-term-{index}"), i18n::t(lang, Text::Remove))
                        .icon_only(&icons::CLOSE)
                        .size(rune_ui_style::Size::Sm)
                        .name(i18n::remove_term(lang, term))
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
                .name(i18n::t(lang, Text::FindTermsInText))
                .placeholder(i18n::t(lang, Text::PasteTermsPlaceholder))
                .rows(4, 8)
                .build(t),
            )
            .child(
                Button::new("import-text-file", i18n::t(lang, Text::OpenTextFile))
                    .variant(ButtonVariant::Secondary)
                    .on_press(|s: &mut Desktop| {
                        let lang = s.lang;
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter(i18n::t(lang, Text::TextFilter), &["txt", "md", "srt", "vtt"])
                            .pick_file()
                        {
                            match std::fs::read_to_string(path) {
                                Ok(text) => s.dictionary.source = TextEdit::new(text),
                                Err(error) => s.notice(i18n::with_detail(
                                    lang,
                                    Text::CouldNotReadFile,
                                    &error.to_string(),
                                )),
                            }
                        }
                    })
                    .build(t),
            );
        let suggestions = find_terms(&s.dictionary.source.text, &s.settings.vocabulary);
        if suggestions.is_empty() && !s.dictionary.source.text.is_empty() {
            page = page.child(hint(t, i18n::t(lang, Text::NoNewTerms)));
        }
        for (index, term) in suggestions.into_iter().enumerate() {
            page = page.child(
                Button::new(
                    format!("suggest-term-{index}"),
                    i18n::add_term(lang, &term),
                )
                .variant(ButtonVariant::Secondary)
                .on_press(move |s: &mut Desktop| add_term(s, term.clone()))
                .build(t),
            );
        }
    }
    page = page
        .child(rune::el().w_full().h(1.).my(10.).fill(t.c.line))
        .child(section(t, i18n::t(lang, Text::Replacements)))
        .child(hint(t, i18n::t(lang, Text::ReplacementsHint)));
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
                        i18n::t(lang, Text::RemoveTheseWords).into()
                    } else {
                        replacement.to.clone()
                    },
                ))
                .child(
                    row()
                        .gap(8.0)
                        .child(
                            Button::new(format!("edit-replacement-{index}"), i18n::t(lang, Text::Edit))
                                .name(i18n::edit_replacement(lang, index + 1))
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
                            Button::new(format!("remove-replacement-{index}"), i18n::t(lang, Text::Remove))
                                .name(i18n::remove_replacement(lang, index + 1))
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
        .child(hint(t, i18n::t(lang, Text::WhenISay)))
        .child(
            Input::new("replacement-from", &s.dictionary.from, |s: &mut Desktop| {
                &mut s.dictionary.from
            })
            .name(i18n::t(lang, Text::WhenISay))
            .placeholder(i18n::t(lang, Text::WordsToReplace))
            .build(t),
        )
        .child(hint(t, i18n::t(lang, Text::Write)))
        .child(
            Textarea::new("replacement-to", &s.dictionary.to, |s: &mut Desktop| {
                &mut s.dictionary.to
            })
            .name(i18n::t(lang, Text::Write))
            .placeholder(i18n::t(lang, Text::WriteThisInstead))
            .rows(2, 6)
            .build(t),
        )
        .child(
            row().w_full().child(
                Button::new(
                    "save-replacement",
                    i18n::t(
                        lang,
                        if s.dictionary.editing.is_some() {
                            Text::SaveReplacement
                        } else {
                            Text::AddReplacement
                        },
                    ),
                )
                .disabled(s.dictionary.from.text.trim().is_empty())
                .on_press(save_replacement)
                .build(t),
            ),
        );
    if s.dictionary.editing.is_some() {
        page = page.child(
            Button::new("cancel-replacement", i18n::t(lang, Text::CancelEdit))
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
    use super::{Imported, find_terms, merge_terms};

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
