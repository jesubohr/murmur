//! The speech model picker: model cards ranked for the chosen speech language.

use super::{Desktop, hint};
use crate::{
    i18n::{self, Text},
    language,
    models::{self, LanguageFit, SpeechChoice, SpeechModel},
    ui::{button::Button, icons, progress::Progress},
};
use rune::{Color, El, ScrollSpec, col, el, row, text};
use rune_ui_style::{ButtonVariant, Size, Theme, weight};

/// The control a card shows for its model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum CardAction {
    InUse,
    Use,
    Download,
    Retry,
    Progress(f32),
}

/// Picks the card control from the saved choice, the files on disk, and any
/// running download. A failed download leaves the Download button as Retry.
pub(super) fn card_action(
    selected: bool,
    installed: bool,
    progress: Option<f32>,
    failed: bool,
) -> CardAction {
    if let Some(value) = progress {
        return CardAction::Progress(value);
    }
    if selected && installed {
        return CardAction::InUse;
    }
    if installed {
        return CardAction::Use;
    }
    if failed {
        return CardAction::Retry;
    }
    CardAction::Download
}

fn close_picker(s: &mut Desktop) {
    s.model_picker = false;
}

pub(super) fn model_picker(s: &Desktop, t: &Theme, layer: &mut Vec<El>) {
    if !s.model_picker {
        return;
    }
    let lang = s.lang;
    let hints = s
        .status
        .as_ref()
        .map(|status| status.speech_languages.as_slice())
        .unwrap_or(&[]);
    let choices = models::speech_choices(
        &s.settings.speech_language,
        hints,
        s.settings.speech_model,
        |model| model.installed(),
    );
    let language = i18n::language_name(lang, &s.settings.speech_language);
    let subtitle = i18n::model_picker_subtitle(
        lang,
        (!language::is_auto(&s.settings.speech_language)).then_some(language.as_str()),
    );
    let header = row()
        .w_full()
        .center_y()
        .gap(12.)
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .gap(3.)
                .child(
                    text(i18n::t(lang, Text::ModelPickerTitle))
                        .font(weight(t.ty.lg, 680.))
                        .color(t.ink()),
                )
                .child(hint(t, subtitle).key("model-picker-subtitle")),
        )
        .child(
            Button::new("model-picker-close", i18n::t(lang, Text::Close))
                .variant(ButtonVariant::Ghost)
                .icon_only(&icons::CLOSE)
                .on_press(close_picker)
                .build(t),
        );
    let mut cards = row().w_full().gap(12.).flex_wrap().items_start();
    for choice in &choices {
        cards = cards.child(card(s, t, choice));
    }
    let panel = col()
        .key("model-picker")
        .role("dialog")
        .label(i18n::t(lang, Text::ModelPickerTitle).to_owned())
        .w_full()
        .max_w(860.)
        .gap(14.)
        .padding(20.)
        .radius(13.)
        .fill(t.c.surface.bg)
        .border(1., t.c.line)
        .child(header)
        .child(el().w_full().h(1.).fill(t.c.line))
        .child(cards)
        .focus_return("choose-model")
        .modal(true, close_picker);
    layer.push(rune_kit::scrim("model-picker-scrim", close_picker).fill(t.scrim()));
    layer.push(
        col()
            .absolute(0., 0.)
            .w_full()
            .h_full()
            .padding(20.)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .items_center()
            .child(panel),
    );
}

fn card(s: &Desktop, t: &Theme, choice: &SpeechChoice) -> El {
    let lang = s.lang;
    let model = choice.model;
    let (name, description, size) = model.metadata();
    let installed = model.installed();
    let selected = s.settings.speech_model == model;
    let progress = s.speech.filter(|(m, _)| *m == model).map(|(_, p)| p);
    let failed = s.speech_error == Some(model);
    let control = card_action(selected, installed, progress, failed);
    // Every card keeps this line, so the rows below stay aligned.
    let badge = row().w_full().h(t.ty.xs.size * 1.5).center_y().child(
        if choice.recommended {
            text(i18n::t(lang, Text::Recommended))
                .font(weight(t.ty.xs, 600.))
                .color(t.c.accent.fg)
                .nowrap()
        } else {
            el()
        },
    );
    let head = text(name)
        .font(weight(t.ty.base, 600.))
        .color(t.ink())
        .truncate()
        .min_w(0.)
        .w_full();
    let language_label = if language::is_auto(&s.settings.speech_language) {
        i18n::t(lang, Text::Auto).to_owned()
    } else {
        i18n::language_name(lang, &s.settings.speech_language)
    };
    col()
        .key(format!("model-card-{}", model.id()))
        .w(248.)
        .shrink()
        .gap(9.)
        .padding(14.)
        .radius(11.)
        .fill(t.c.page.bg)
        .border(
            1.,
            if choice.recommended {
                t.c.accent.fg
            } else {
                t.c.line
            },
        )
        .child(badge)
        .child(head)
        .child(
            text(i18n::model_description(lang, description))
                .font(t.ty.sm)
                .color(t.ink_muted())
                .wrap()
                .max_lines(2)
                .h(t.ty.sm.size * 2.5),
        )
        .child(el().w_full().h(1.).fill(t.c.line))
        .child(capability(
            t,
            i18n::t(lang, Text::LanguageHint),
            hint_value(t, lang, model),
        ))
        .child(capability(
            t,
            &language_label,
            fit_value(t, lang, model, choice.fit),
        ))
        .child(capability(
            t,
            i18n::t(lang, Text::Size),
            value_text(t, &models::size_label(size), t.ink_muted()),
        ))
        .child(card_control(s, t, model, control))
}

fn capability(t: &Theme, label: impl Into<String>, value: El) -> El {
    row()
        .w_full()
        .min_h(22.)
        .center_y()
        .gap(8.)
        .child(
            text(label.into())
                .font(t.ty.sm)
                .color(t.ink_muted())
                .grow(1.)
                .min_w(0.)
                .truncate(),
        )
        .child(value)
}

fn value_text(t: &Theme, label: &str, color: Color) -> El {
    text(label.to_owned())
        .font(t.ty.sm)
        .color(color)
        .nowrap()
}

fn hint_value(t: &Theme, lang: i18n::Lang, model: SpeechModel) -> El {
    let label = if model.language_hint() {
        Text::Yes
    } else {
        Text::AutoOnly
    };
    value_text(t, i18n::t(lang, label), t.ink_muted())
}

fn fit_value(t: &Theme, lang: i18n::Lang, model: SpeechModel, fit: LanguageFit) -> El {
    let (label, color) = match fit {
        LanguageFit::HintExact | LanguageFit::Hint => (Text::HintSupported, t.c.accent.fg),
        LanguageFit::Recognize => (Text::AutoDetected, t.c.accent.fg),
        LanguageFit::Unknown => (Text::CoverageUnknown, t.ink_muted()),
        LanguageFit::Unsupported => (Text::NotSupported, t.c.danger.fg),
        LanguageFit::Auto => (Text::DetectsAutomatically, t.ink_muted()),
        LanguageFit::AutoEnglishOnly => (Text::EnglishOnly, t.ink_muted()),
    };
    value_text(t, i18n::t(lang, label), color).key(format!("fit-{}", model.id()))
}

fn card_control(s: &Desktop, t: &Theme, model: SpeechModel, action: CardAction) -> El {
    let lang = s.lang;
    let size = models::size_label(model.metadata().2);
    match action {
        CardAction::InUse => row()
            .center_y()
            .gap(6.)
            .child(el().size(7., 7.).radius(4.).fill(t.c.accent.fg))
            .child(
                text(i18n::t(lang, Text::InUse))
                    .font(t.ty.sm)
                    .color(t.c.accent.fg),
            ),
        CardAction::Use => Button::new(format!("use-{}", model.id()), i18n::t(lang, Text::Use))
            .variant(ButtonVariant::Secondary)
            .size(Size::Sm)
            .on_press(move |s: &mut Desktop| {
                s.settings.speech_model = model;
                s.save();
                if s.settings.speech_model == model {
                    s.model_picker = false;
                }
            })
            .build(t),
        CardAction::Download | CardAction::Retry => {
            let retry = matches!(action, CardAction::Retry);
            let mut button = Button::new(
                format!(
                    "{}-{}",
                    if retry { "retry" } else { "download" },
                    model.id()
                ),
                format!(
                    "{} {size}",
                    i18n::t(lang, if retry { Text::Retry } else { Text::Download })
                ),
            )
            .variant(ButtonVariant::Secondary)
            .size(Size::Sm)
            .disabled(s.speech.is_some())
            .on_press(move |s: &mut Desktop| s.get_speech(model));
            if retry {
                button = button.icon(&icons::RETRY);
            }
            button.build(t)
        }
        CardAction::Progress(value) => Progress::new(format!("progress-{}", model.id()), value)
            .width(196.)
            .figure(format!("{:.0}%", value * 100.))
            .build(t),
    }
}

#[cfg(test)]
mod tests {
    use super::{CardAction, card_action};

    #[test]
    fn card_action_follows_the_saved_choice_and_download_state() {
        assert_eq!(card_action(true, true, None, false), CardAction::InUse);
        assert_eq!(card_action(false, true, None, false), CardAction::Use);
        assert_eq!(card_action(false, false, None, false), CardAction::Download);
        assert_eq!(card_action(false, false, None, true), CardAction::Retry);
        assert_eq!(card_action(false, false, Some(0.4), false), CardAction::Progress(0.4));
        // A chosen model that is not on disk still needs its download.
        assert_eq!(card_action(true, false, None, false), CardAction::Download);
        // A running download wins over every other state.
        assert_eq!(card_action(true, true, Some(0.2), false), CardAction::Progress(0.2));
    }
}
