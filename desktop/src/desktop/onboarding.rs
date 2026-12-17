//! First-launch onboarding: introduction, model choice, dictionary import, ready.
//!
//! The flow is linear and every step is a plain state machine, so the preview
//! scene and the desktop window render the same code. Downloads start only when
//! the person continues from the model step, and the later steps do not wait
//! for them.

use super::{Desktop, hint, section};
use crate::{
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
            text(format!("Step {} of {}", step.position() + 1, STEPS.len()))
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
        .child(title(t, "Welcome to Murmur"))
        .child(hint(
            t,
            "Private dictation for every app. Speak, and the words appear where you type.",
        ))
        .child(feature(
            &icons::KEY_COMMAND,
            "Dictate anywhere",
            &format!(
                "Hold {} in any app. Tap it for hands-free recording.",
                s.settings.hotkey.replace('+', " ")
            ),
        ))
        .child(feature(
            &icons::SPARKLE,
            "Clean text as you go",
            "Filler words go away and punctuation is fixed before the text is pasted.",
        ))
        .child(feature(
            &icons::FILE_TEXT,
            "Transcribe recordings",
            "Choose an audio file to turn a meeting or voice memo into text.",
        ))
        .child(feature(
            &icons::SHIELD,
            "Stays on your PC",
            "Speech and cleanup run locally. No audio or text is sent to a server.",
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

fn cleanup_label(model: CleanupModel) -> String {
    let (name, size) = super::preferences::cleanup_info(model);
    format!("{name} - {size}")
}

fn speech_options() -> Vec<String> {
    SpeechModel::ALL.into_iter().map(speech_label).collect()
}

fn cleanup_options() -> Vec<String> {
    [CleanupModel::Eloq, CleanupModel::Qwen, CleanupModel::Gemma]
        .into_iter()
        .map(cleanup_label)
        .collect()
}

fn models(s: &Desktop, t: &Theme, layer: &mut Vec<El>) -> El {
    let speech_options = speech_options();
    let cleanup_options = cleanup_options();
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
        "Speech model",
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
        "Cleanup model",
        &cleanup_options,
        &cleanup_label(cleanup),
    )
    .width(380.)
    .disabled(s.cleanup.is_some())
    .on_choose(|s: &mut Desktop, value: &str| {
        s.menu = None;
        if let Some(model) = [CleanupModel::Eloq, CleanupModel::Qwen, CleanupModel::Gemma]
            .into_iter()
            .find(|model| cleanup_label(*model) == value)
        {
            s.settings.cleanup_model = model;
        }
    })
    .build(t, layer);
    col()
        .w_full()
        .gap(14.)
        .child(title(t, "Choose your models"))
        .child(hint(
            t,
            "Murmur runs the models on your PC. The defaults suit most people.",
        ))
        .child(section(t, "Speech recognition"))
        .child(speech_select)
        .child(download_state(
            t,
            "onboarding-speech-state",
            known_installed(s, speech.installed()),
            speech_progress,
        ))
        .child(section(t, "AI cleanup"))
        .child(cleanup_select)
        .child(download_state(
            t,
            "onboarding-cleanup-state",
            known_installed(s, cleanup.installed()),
            cleanup_progress,
        ))
        .child(hint(t, "You can change models later in Settings."))
}

fn download_state(t: &Theme, id: &str, installed: bool, progress: Option<f32>) -> El {
    if let Some(value) = progress {
        return Progress::new(id, value)
            .width(260.)
            .figure(format!("{:.0}%", value * 100.))
            .build(t);
    }
    if installed {
        row().gap(6.).center_y()
            .child(glyph(&icons::CHECK, 14., t.c.accent.fg))
            .child(text("Downloaded").font(t.ty.sm).color(t.c.accent.fg))
    } else {
        text("Not downloaded yet")
            .font(t.ty.sm)
            .color(t.ink_muted())
    }
}

fn download_label(installed: bool, progress: Option<f32>) -> String {
    if installed { "Ready".into() }
    else if let Some(progress) = progress { format!("{:.0}%", progress * 100.) }
    else { "Needs retry".into() }
}

fn close_downloads(s: &mut Desktop) { s.menu = None; }

fn download_control(s: &Desktop, t: &Theme, layer: &mut Vec<El>) -> El {
    let speech = download_label(known_installed(s, s.settings.speech_model.installed()),
        s.speech.filter(|(m, _)| *m == s.settings.speech_model).map(|(_, p)| p));
    let cleanup = download_label(known_installed(s, s.settings.cleanup_model.installed()),
        s.cleanup.filter(|(m, _)| *m == s.settings.cleanup_model).map(|(_, p)| p));
    let title = if speech == "Ready" && cleanup == "Ready" { "Models ready" }
        else if speech == "Needs retry" || cleanup == "Needs retry" { "Download needs attention" }
        else { "Downloading models" };
    let open = s.menu == Some("onboarding-download-toggle");
    let trigger = row().key("onboarding-download-toggle").role("button")
        .label(format!("{title}. Speech {speech}, Cleanup {cleanup}. Show download details"))
        .expanded(open).focusable(true).focus_ring(2., 2., t.c.accent.fg).w(280.).h(48.).px(12.).gap(8.)
        .center_y().radius(11.).fill(t.c.surface.bg).border(1., t.c.line)
        .child(col().grow(1.).gap(2.)
            .child(text(title).font(t.ty.base).color(t.ink()))
            .child(text(format!("Speech {speech}, Cleanup {cleanup}")).font(t.ty.sm).color(t.ink_muted())))
        .child(glyph(if open { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_UP }, 16., t.ink_muted()))
        .on_press_tx(|s: &mut Desktop, tx: &mut rune::Tx| {
            tx.instant();
            s.menu = if s.menu == Some("onboarding-download-toggle") { None } else { Some("onboarding-download-toggle") };
        });
    if open {
        let panel = col().key("onboarding-download-panel").role("region").label("Model downloads")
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
    let speech = s.settings.speech_model;
    let cleanup = s.settings.cleanup_model;
    let mut panel = col().w_full().gap(8.)
        .key("onboarding-downloads")
        .child(section(t, "Model downloads"));
    for (id, name, installed, progress, speech_model) in [
        ("onboarding-speech-download", speech.metadata().0,
            known_installed(s, speech.installed()),
            s.speech.filter(|(model, _)| *model == speech).map(|(_, p)| p), true),
        ("onboarding-cleanup-download", super::preferences::cleanup_info(cleanup).0,
            known_installed(s, cleanup.installed()),
            s.cleanup.filter(|(model, _)| *model == cleanup).map(|(_, p)| p), false),
    ] {
        let mut item = col().w_full().gap(4.)
            .child(text(name).font(t.ty.base).color(t.ink()))
            .child(download_state(t, id, installed, progress));
        if !installed && progress.is_none() {
            item = item.child(Button::new(format!("{id}-retry"), "Retry download")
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
    let count = s.settings.vocabulary.len();
    let mut content = col()
        .w_full()
        .gap(14.)
        .child(title(t, "Teach Murmur your words"))
        .child(hint(
            t,
            "Names, acronyms, and product terms are often misheard. Import them so Murmur writes them exactly.",
        ))
        .child(
            row().w_full().gap(8.).child(
                Button::new("onboarding-import", "Import dictionary")
                    .variant(ButtonVariant::Secondary)
                    .instant()
                    .on_press(|s: &mut Desktop| super::dictionary::import_file(s))
                    .build(t),
            ),
        );
    if count > 0 {
        content = content.child(hint(t, format!("{count} vocabulary terms ready.")));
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
        1 => "Use a word or term column:\nword\nChatGPT\nKubernetes cluster",
        2 => "Use a list of words or phrases:\n[\"ChatGPT\", \"Kubernetes cluster\"]",
        _ => "Use one word or phrase per line:\nChatGPT\nKubernetes cluster",
    };
    content = content.child(formats).child(hint(t, example));
    content.child(hint(
        t,
        "Optional. Import a TXT, CSV, or JSON file. You can add more later in Dictionary.",
    ))
}

fn ready(s: &Desktop, t: &Theme) -> El {
    let speech = s.settings.speech_model;
    let cleanup = s.settings.cleanup_model;
    let missing = s.core.is_some() && (!speech.installed() || !cleanup.installed());
    let mut content = col()
        .w_full()
        .gap(14.)
        .child(title(t, "You're ready"))
        .child(hint(
            t,
            "Press and hold this shortcut in any app, then speak. Release to type the text.",
        ))
        .child(
            row().w_full().center().py(4.).child(
                Kbd::new(
                    "onboarding-shortcut",
                    s.settings.hotkey.replace('+', " "),
                )
                .build(t),
            ),
        )
        .child(section(t, "Your setup"))
        .child(summary_line(t, "Speech", speech.metadata().0))
        .child(summary_line(
            t,
            "Cleanup",
            super::preferences::cleanup_info(cleanup).0,
        ));
    if missing {
        content = content.child(hint(
            t,
            "You can finish setup while downloads continue. Dictation works once the speech model is ready.",
        ));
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
    let primary = match step {
        Step::Welcome => Button::new("onboarding-next", "Get started")
            .instant()
            .on_press(next),
        Step::Models => {
            let missing = !known_installed(s, s.settings.speech_model.installed())
                || !known_installed(s, s.settings.cleanup_model.installed());
            Button::new(
                "onboarding-start-downloads",
                if missing {
                    "Download and continue"
                } else {
                    "Continue"
                },
            )
            .instant()
            .on_press(start_downloads)
        }
        Step::Dictionary => Button::new("onboarding-next", "Continue")
            .instant()
            .on_press(next),
        Step::Ready => Button::new("onboarding-finish", "Start using Murmur")
            .instant()
            .on_press(finish),
    };
    let mut bar = row().w_full().center_y().gap(8.);
    if step.previous().is_some() {
        bar = bar.child(
            Button::new("onboarding-back", "Back")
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
    use super::{Onboarding, STEPS, Step, download_label};

    #[test]
    fn download_summary_distinguishes_progress_completion_and_retry() {
        assert_eq!(download_label(false, Some(0.35)), "35%");
        assert_eq!(download_label(false, None), "Needs retry");
        assert_eq!(download_label(true, None), "Ready");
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

