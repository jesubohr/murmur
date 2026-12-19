//! First-launch onboarding: introduction, model choice, dictionary import, ready.
//!
//! The flow is linear and every step is a plain state machine, so the preview
//! scene and the desktop window render the same code. Downloads start only when
//! the person continues from the model step, and the later steps do not wait
//! for them.

use super::{Desktop, hint, section};
use crate::{
    i18n::{self, Text},
    models::{CleanupModel, SpeechModel},
    ui::{
        base::{glyph, overlay_root},
        button::Button,
        icons,
        kbd::Kbd,
        progress::Progress,
    },
};
use rune::{El, col, el, row, text};
use rune_ui_style::{ButtonVariant, Theme, weight};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Step {
    #[default]
    Welcome,
    Models,
    Dictionary,
    Ready,
}

const STEPS: [Step; 4] = [Step::Welcome, Step::Models, Step::Dictionary, Step::Ready];

impl Step {
    fn position(self) -> usize {
        STEPS.iter().position(|step| *step == self).unwrap_or(0)
    }

    fn next(self) -> Step {
        STEPS[(self.position() + 1).min(STEPS.len() - 1)]
    }

    fn previous(self) -> Option<Step> {
        self.position().checked_sub(1).map(|index| STEPS[index])
    }
}

#[derive(Default)]
pub(super) struct Onboarding {
    step: Step,
    file_format: usize,
    downloads_started: bool,
}

impl Desktop {
    pub(super) fn start_onboarding(&mut self) {
        self.menu = None;
        self.onboarding = Some(Onboarding::default());
    }

    /// Persists onboarding choices. The normal save path rejects models that
    /// are not installed yet, but here they may still be downloading.
    fn save_onboarding(&mut self) -> bool {
        if let Some(core) = &self.core {
            if let Err(error) = core.save_onboarding(self.settings.clone()) {
                self.settings = core.settings();
                self.notice(error);
                return false;
            }
        }
        true
    }
}

fn next(s: &mut Desktop) {
    if let Some(onboarding) = &mut s.onboarding {
        onboarding.step = onboarding.step.next();
    }
}

fn back(s: &mut Desktop) {
    if let Some(onboarding) = &mut s.onboarding {
        if let Some(previous) = onboarding.step.previous() {
            onboarding.step = previous;
        }
    }
}

/// Keeps the model choice, starts any missing downloads, and moves on without
/// waiting for them. In-progress downloads are left alone, so going back and
/// continuing again starts nothing twice.
fn start_downloads(s: &mut Desktop) {
    if !s.save_onboarding() {
        return;
    }
    let speech = s.settings.speech_model;
    if !speech.installed() && s.speech.is_none() {
        s.get_speech(speech);
    }
    let cleanup = s.settings.cleanup_model;
    if !cleanup.installed() && s.cleanup.is_none() {
        s.get_cleanup(cleanup);
    }
    if let Some(onboarding) = &mut s.onboarding { onboarding.downloads_started = true; }
    next(s);
}

fn finish(s: &mut Desktop) {
    s.settings.onboarding_completed = true;
    if s.save_onboarding() {
        s.onboarding = None;
    }
}

pub(super) fn view(s: &Desktop, t: &Theme) -> El {
    let Some(onboarding) = &s.onboarding else {
        return col();
    };
    let step = onboarding.step;
    let mut layer = vec![];
    let content = match step {
        Step::Welcome => welcome(s, t),
        Step::Models => models(s, t, &mut layer),
        Step::Dictionary => dictionary(s, t),
        Step::Ready => ready(s, t),
    };
    let mut card = col()
        .w(620.)
        .gap(18.)
        .padding(28.)
        .radius(13.)
        .fill(t.c.surface.bg)
        .border(1., t.c.line)
        .child(header(s, t, step))
        .child(content);
    if let Some((message, _)) = &s.notice {
        card = card.child(
            row()
                .w_full()
                .px(12.)
                .py(9.)
                .radius(8.)
                .fill(t.c.accent.bg)
                .child(
                    text(message.clone())
                        .role("status")
                        .font(t.ty.base)
                        .color(t.c.accent.fg)
                        .wrap(),
                ),
        );
    }
    card = card.child(footer(s, t, step));
    let mut body = col().w_full().h_full().fill(t.c.page.bg)
        .child(col().w_full().grow(1.).min_h(0.)
            .scroll(rune::ScrollSpec { stick_bottom: false })
            .padding(24.)
            .child(row().w_full().center().child(card)));
    if onboarding.downloads_started {
        body = body.child(download_control(s, t, &mut layer));
    }
    overlay_root(body, layer)
}

fn header(s: &Desktop, t: &Theme, step: Step) -> El {
    row()
        .w_full()
        .center_y()
        .gap(9.)
        .child(el().size(26., 26.).pixels(&s.logo))
        .child(text("Murmur").font(weight(t.ty.lg, 740.)).color(t.ink()))
        .child(rune::spacer())
        .child(
            text(i18n::step_of(s.lang, step.position() + 1, STEPS.len()))
                .font(t.ty.sm)
                .color(t.ink_muted()),
        )
}

fn title(t: &Theme, label: &str) -> El {
    text(label.to_owned())
        .font(weight(t.ty.xl, 740.))
        .color(t.ink())
}

/// A preview has no engine, so it shows the not-downloaded state for a stable
/// snapshot. The live window reports what is on disk.
fn known_installed(s: &Desktop, installed: bool) -> bool {
    s.core.is_some() && installed
}

fn welcome(s: &Desktop, t: &Theme) -> El {
    let lang = s.lang;
    let feature = |icon: &'static rune::Icon, title: &str, detail: &str| {
        row()
            .w_full()
            .gap(12.)
            .center_y()
            .child(glyph(icon, 18., t.c.accent.fg))
            .child(
                col()
                    .grow(1.)
                    .min_w(0.)
                    .gap(2.)
                    .child(
                        text(title.to_owned())
                            .font(weight(t.ty.base, 580.))
                            .color(t.ink()),
                    )
                    .child(hint(t, detail)),
            )
    };
    col()
        .w_full()
        .gap(14.)
        .child(title(t, i18n::t(lang, Text::WelcomeToMurmur)))
        .child(hint(t, i18n::t(lang, Text::WelcomeHint)))
        .child(feature(
            &icons::KEY_COMMAND,
            i18n::t(lang, Text::DictateAnywhere),
            &i18n::dictate_anywhere(lang, &s.settings.hotkey.replace('+', " ")),
        ))
        .child(feature(
            &icons::SPARKLE,
            i18n::t(lang, Text::CleanTextAsYouGo),
            i18n::t(lang, Text::CleanTextAsYouGoHint),
        ))
        .child(feature(
            &icons::FILE_TEXT,
            i18n::t(lang, Text::TranscribeRecordings),
            i18n::t(lang, Text::TranscribeRecordingsHint),
        ))
        .child(feature(
            &icons::SHIELD,
            i18n::t(lang, Text::StaysOnPc),
            i18n::t(lang, Text::StaysOnPcHint),
        ))
}

fn size_label(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f32 / 1e9)
    } else {
        format!("{} MB", bytes / 1_000_000)
    }
}

fn speech_label(model: SpeechModel) -> String {
    let (name, _, size) = model.metadata();
    format!("{name} - {}", size_label(size))
}

fn cleanup_label(model: CleanupModel, lang: i18n::Lang) -> String {
    let (name, size) = super::preferences::cleanup_info(model, lang);
    format!("{name} - {size}")
}

fn speech_options() -> Vec<String> {
    SpeechModel::ALL.into_iter().map(speech_label).collect()
}

fn cleanup_options(lang: i18n::Lang) -> Vec<String> {
    [CleanupModel::Eloq, CleanupModel::Qwen, CleanupModel::Gemma]
        .into_iter()
        .map(|model| cleanup_label(model, lang))
        .collect()
}

fn models(s: &Desktop, t: &Theme, layer: &mut Vec<El>) -> El {
    let lang = s.lang;
    let speech_options = speech_options();
    let cleanup_options = cleanup_options(lang);
    let speech = s.settings.speech_model;
    let cleanup = s.settings.cleanup_model;
    let speech_progress = s
        .speech
        .filter(|(model, _)| *model == speech)
        .map(|(_, value)| value);
    let cleanup_progress = s
        .cleanup
        .filter(|(model, _)| *model == cleanup)
        .map(|(_, value)| value);
    let speech_select = super::preferences::select(
        s,
        "onboarding-speech",
        i18n::t(lang, Text::SpeechModels),
        &speech_options,
        &speech_label(speech),
    )
    .width(380.)
    .disabled(s.speech.is_some())
    .on_choose(|s: &mut Desktop, value: &str| {
        s.menu = None;
        if let Some(model) = SpeechModel::ALL
            .into_iter()
            .find(|model| speech_label(*model) == value)
        {
            s.settings.speech_model = model;
        }
    })
    .build(t, layer);
    let cleanup_select = super::preferences::select(
        s,
        "onboarding-cleanup",
        i18n::t(lang, Text::CleanupModel),
        &cleanup_options,
        &cleanup_label(cleanup, lang),
    )
    .width(380.)
    .disabled(s.cleanup.is_some())
    .on_choose(move |s: &mut Desktop, value: &str| {
        s.menu = None;
        if let Some(model) = [CleanupModel::Eloq, CleanupModel::Qwen, CleanupModel::Gemma]
            .into_iter()
            .find(|model| cleanup_label(*model, lang) == value)
        {
            s.settings.cleanup_model = model;
        }
    })
    .build(t, layer);
    col()
        .w_full()
        .gap(14.)
        .child(title(t, i18n::t(lang, Text::ChooseYourModels)))
        .child(hint(t, i18n::t(lang, Text::ChooseYourModelsHint)))
        .child(section(t, i18n::t(lang, Text::SpeechRecognition)))
        .child(speech_select)
        .child(download_state(
            t,
            lang,
            "onboarding-speech-state",
            known_installed(s, speech.installed()),
            speech_progress,
        ))
        .child(section(t, i18n::t(lang, Text::PageCleanup)))
        .child(cleanup_select)
        .child(download_state(
            t,
            lang,
            "onboarding-cleanup-state",
            known_installed(s, cleanup.installed()),
            cleanup_progress,
        ))
        .child(hint(t, i18n::t(lang, Text::ChangeModelsLater)))
}

fn download_state(
    t: &Theme,
    lang: i18n::Lang,
    id: &str,
    installed: bool,
    progress: Option<f32>,
) -> El {
    if let Some(value) = progress {
        return Progress::new(id, value)
            .width(260.)
            .figure(format!("{:.0}%", value * 100.))
            .build(t);
    }
    if installed {
        row().gap(6.).center_y()
            .child(glyph(&icons::CHECK, 14., t.c.accent.fg))
            .child(
                text(i18n::t(lang, Text::Downloaded))
                    .font(t.ty.sm)
                    .color(t.c.accent.fg),
            )
    } else {
        text(i18n::t(lang, Text::NotDownloaded))
            .font(t.ty.sm)
            .color(t.ink_muted())
    }
}

fn close_downloads(s: &mut Desktop) { s.menu = None; }

fn download_control(s: &Desktop, t: &Theme, layer: &mut Vec<El>) -> El {
    let lang = s.lang;
    let speech_installed = known_installed(s, s.settings.speech_model.installed());
    let cleanup_installed = known_installed(s, s.settings.cleanup_model.installed());
    let speech_progress = s
        .speech
        .filter(|(m, _)| *m == s.settings.speech_model)
        .map(|(_, p)| p);
    let cleanup_progress = s
        .cleanup
        .filter(|(m, _)| *m == s.settings.cleanup_model)
        .map(|(_, p)| p);
    let speech = i18n::download_label(lang, speech_installed, speech_progress);
    let cleanup = i18n::download_label(lang, cleanup_installed, cleanup_progress);
    let ready = speech_installed && cleanup_installed;
    let retry = (!speech_installed && speech_progress.is_none())
        || (!cleanup_installed && cleanup_progress.is_none());
    let title = i18n::t(
        lang,
        if ready {
            Text::ModelsReady
        } else if retry {
            Text::DownloadNeedsAttention
        } else {
            Text::DownloadingModels
        },
    );
    let open = s.menu == Some("onboarding-download-toggle");
    let trigger = row().key("onboarding-download-toggle").role("button")
        .label(i18n::download_trigger(lang, title, &speech, &cleanup))
        .expanded(open).focusable(true).focus_ring(2., 2., t.c.accent.fg).w(280.).h(48.).px(12.).gap(8.)
        .center_y().radius(11.).fill(t.c.surface.bg).border(1., t.c.line)
        .child(col().grow(1.).min_w(0.).gap(2.)
            .child(text(title).font(t.ty.base).color(t.ink()).truncate().min_w(0.))
            .child(text(i18n::speech_cleanup(lang, &speech, &cleanup)).font(t.ty.sm).color(t.ink_muted()).truncate().min_w(0.)))
        .child(glyph(if open { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_UP }, 16., t.ink_muted()))
        .on_press_tx(|s: &mut Desktop, tx: &mut rune::Tx| {
            tx.instant();
            s.menu = if s.menu == Some("onboarding-download-toggle") { None } else { Some("onboarding-download-toggle") };
        });
    if open {
        let panel = col().key("onboarding-download-panel").role("region").label(i18n::t(lang, Text::ModelDownloads))
            .w(320.).padding(16.).radius(13.).fill(t.c.surface.bg).border(1., t.c.line)
            .child(downloads(s, t))
            .focus_return("onboarding-download-toggle")
            .modal(true, close_downloads)
            .anchored_fit("onboarding-download-toggle", rune::Side::Top, rune::Align::Start, 8.);
        layer.push(rune_kit::scrim("onboarding-download-scrim", close_downloads));
        layer.push(panel);
    }
    row().w_full().px(16.).pb(16.).child(trigger)
}

fn downloads(s: &Desktop, t: &Theme) -> El {
    let lang = s.lang;
    let speech = s.settings.speech_model;
    let cleanup = s.settings.cleanup_model;
    let mut panel = col().w_full().gap(8.)
        .key("onboarding-downloads")
        .child(section(t, i18n::t(lang, Text::ModelDownloads)));
    for (id, name, installed, progress, speech_model) in [
        ("onboarding-speech-download", speech.metadata().0,
            known_installed(s, speech.installed()),
            s.speech.filter(|(model, _)| *model == speech).map(|(_, p)| p), true),
        ("onboarding-cleanup-download", super::preferences::cleanup_info(cleanup, lang).0,
            known_installed(s, cleanup.installed()),
            s.cleanup.filter(|(model, _)| *model == cleanup).map(|(_, p)| p), false),
    ] {
        let mut item = col().w_full().gap(4.)
            .child(text(name).font(t.ty.base).color(t.ink()))
            .child(download_state(t, lang, id, installed, progress));
        if !installed && progress.is_none() {
            item = item.child(Button::new(format!("{id}-retry"), i18n::t(lang, Text::RetryDownload))
                .variant(ButtonVariant::Secondary)
                .on_press(move |s: &mut Desktop| {
                    if speech_model { s.get_speech(speech); } else { s.get_cleanup(cleanup); }
                }).build(t));
        }
        panel = panel.child(item);
    }
    panel
}

fn dictionary(s: &Desktop, t: &Theme) -> El {
    let lang = s.lang;
    let count = s.settings.vocabulary.len();
    let mut content = col()
        .w_full()
        .gap(14.)
        .child(title(t, i18n::t(lang, Text::TeachMurmurYourWords)))
        .child(hint(t, i18n::t(lang, Text::TeachMurmurYourWordsHint)))
        .child(
            row().w_full().gap(8.).child(
                Button::new("onboarding-import", i18n::t(lang, Text::ImportDictionary))
                    .variant(ButtonVariant::Secondary)
                    .instant()
                    .on_press(|s: &mut Desktop| super::dictionary::import_file(s))
                    .build(t),
            ),
        );
    if count > 0 {
        content = content.child(hint(t, i18n::terms_ready(lang, count)));
    }
    let selected = s.onboarding.as_ref().map_or(0, |onboarding| onboarding.file_format);
    let mut formats = row().gap(8.);
    for (index, label) in ["TXT", "CSV", "JSON"].into_iter().enumerate() {
        formats = formats.child(Button::new(format!("dictionary-format-{index}"), label)
            .variant(if selected == index { ButtonVariant::Default } else { ButtonVariant::Secondary })
            .instant()
            .on_press(move |s: &mut Desktop| {
                if let Some(onboarding) = &mut s.onboarding { onboarding.file_format = index; }
            }).build(t));
    }
    let example = match selected {
        1 => format!(
            "{}\nword\nChatGPT\nKubernetes cluster",
            i18n::t(lang, Text::UseWordColumn)
        ),
        2 => format!(
            "{}\n[\"ChatGPT\", \"Kubernetes cluster\"]",
            i18n::t(lang, Text::UseWordList)
        ),
        _ => format!(
            "{}\nChatGPT\nKubernetes cluster",
            i18n::t(lang, Text::UseOnePerLine)
        ),
    };
    content = content.child(formats).child(hint(t, example));
    content.child(hint(t, i18n::t(lang, Text::DictionaryOptionalHint)))
}

fn ready(s: &Desktop, t: &Theme) -> El {
    let lang = s.lang;
    let speech = s.settings.speech_model;
    let cleanup = s.settings.cleanup_model;
    let missing = s.core.is_some() && (!speech.installed() || !cleanup.installed());
    let mut content = col()
        .w_full()
        .gap(14.)
        .child(title(t, i18n::t(lang, Text::YoureReady)))
        .child(hint(t, i18n::t(lang, Text::ReadyHint)))
        .child(
            row().w_full().center().py(4.).child(
                Kbd::new(
                    "onboarding-shortcut",
                    s.settings.hotkey.replace('+', " "),
                )
                .build(t),
            ),
        )
        .child(section(t, i18n::t(lang, Text::YourSetup)))
        .child(summary_line(t, i18n::t(lang, Text::Speech), speech.metadata().0))
        .child(summary_line(
            t,
            i18n::t(lang, Text::Cleanup),
            super::preferences::cleanup_info(cleanup, lang).0,
        ));
    if missing {
        content = content.child(hint(t, i18n::t(lang, Text::FinishWhileDownloading)));
    }
    content
}

fn summary_line(t: &Theme, label: &str, value: &str) -> El {
    row()
        .w_full()
        .gap(10.)
        .center_y()
        .child(
            text(format!("{label}:"))
                .font(weight(t.ty.base, 580.))
                .color(t.ink()),
        )
        .child(text(value.to_owned()).font(t.ty.base).color(t.ink_muted()))
}

fn footer(s: &Desktop, t: &Theme, step: Step) -> El {
    let lang = s.lang;
    let primary = match step {
        Step::Welcome => Button::new("onboarding-next", i18n::t(lang, Text::GetStarted))
            .instant()
            .on_press(next),
        Step::Models => {
            let missing = !known_installed(s, s.settings.speech_model.installed())
                || !known_installed(s, s.settings.cleanup_model.installed());
            Button::new(
                "onboarding-start-downloads",
                i18n::t(
                    lang,
                    if missing {
                        Text::DownloadAndContinue
                    } else {
                        Text::Continue
                    },
                ),
            )
            .instant()
            .on_press(start_downloads)
        }
        Step::Dictionary => Button::new("onboarding-next", i18n::t(lang, Text::Continue))
            .instant()
            .on_press(next),
        Step::Ready => Button::new(
            "onboarding-finish",
            i18n::t(lang, Text::StartUsingMurmur),
        )
        .instant()
        .on_press(finish),
    };
    let mut bar = row().w_full().center_y().gap(8.);
    if step.previous().is_some() {
        bar = bar.child(
            Button::new("onboarding-back", i18n::t(lang, Text::Back))
                .variant(ButtonVariant::Ghost)
                .instant()
                .on_press(back)
                .build(t),
        );
    }
    bar.child(rune::spacer()).child(primary.build(t))
}

#[cfg(test)]
mod tests {
    use super::{Onboarding, STEPS, Step};
    use crate::i18n::{self, Lang};

    #[test]
    fn download_summary_distinguishes_progress_completion_and_retry() {
        assert_eq!(i18n::download_label(Lang::English, false, Some(0.35)), "35%");
        assert_eq!(
            i18n::download_label(Lang::English, false, None),
            "Needs retry"
        );
        assert_eq!(i18n::download_label(Lang::English, true, None), "Ready");
        assert_eq!(
            i18n::download_label(Lang::Spanish, false, None),
            "Requiere reintento"
        );
    }

    #[test]
    fn onboarding_walks_forward_and_back_through_every_step() {
        let mut onboarding = Onboarding::default();
        assert_eq!(onboarding.step, Step::Welcome);
        for expected in STEPS.into_iter().skip(1) {
            onboarding.step = onboarding.step.next();
            assert_eq!(onboarding.step, expected);
        }
        assert_eq!(onboarding.step.next(), Step::Ready);
        for expected in STEPS.into_iter().rev().skip(1) {
            onboarding.step = onboarding.step.previous().unwrap();
            assert_eq!(onboarding.step, expected);
        }
        assert_eq!(onboarding.step.previous(), None);
    }
}

