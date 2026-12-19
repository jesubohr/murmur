use super::{Desktop, Page, hint, section};
use crate::{
    i18n::{self, Lang, Text},
    language,
    models::{CleanupModel, DownloadedModel, LanguageFit, SpeechModel},
    settings,
    ui::{
        base::glyph, button::Button, icons, kbd::Kbd, progress::Progress,
        segmented_control::SegmentedControl, select::Select, switch::Switch,
    },
};
use rune::{El, Key, KeyEvent, col, el, row, text};
use rune_ui_style::{ButtonVariant, Size, Theme, weight};

pub(super) fn shortcut(ev: &KeyEvent) -> Option<String> {
    let mut parts = Vec::new();
    for (held, name) in [
        (ev.mods.ctrl || ev.mods.cmd, "Ctrl"),
        (ev.mods.alt, "Alt"),
        (ev.mods.shift, "Shift"),
        (ev.mods.logo, "Super"),
    ] {
        if held {
            parts.push(name.to_owned());
        }
    }
    let key = match &ev.key {
        Key::Function(n @ 1..=24) => format!("F{n}"),
        _ if parts.is_empty() => return None,
        Key::Command(c) => c.to_string(),
        Key::Text(s) => s.clone(),
        _ => return None,
    };
    parts.push(match key.as_str() {
        " " => "Space".into(),
        k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => k.to_uppercase(),
        _ if matches!(ev.key, Key::Function(_)) => key,
        _ => return None,
    });
    Some(parts.join("+"))
}

fn group(t: &Theme, items: impl IntoIterator<Item = El>) -> El {
    let mut g = col().w_full().px(16.).radius(11.).border(1., t.c.line);
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            g = g.child(el().w_full().h(1.).fill(t.c.line));
        }
        g = g.child(item);
    }
    g
}

fn line(t: &Theme, title: &str, detail: &str, control: El) -> El {
    let mut label = col().grow(1.).min_w(0.).shrink().gap(3.).child(
        text(title.to_owned())
            .font(weight(t.ty.base, 580.))
            .color(t.ink())
            .wrap(),
    );
    if !detail.is_empty() {
        label = label.child(hint(t, detail));
    }
    row()
        .w_full()
        .center_y()
        .min_h(52.)
        .py(9.)
        .gap(16.)
        .child(label)
        .child(control)
}

fn action(t: &Theme, key: &str, label: &str, on_press: impl Fn(&mut Desktop) + 'static) -> El {
    Button::new(key, label)
        .variant(ButtonVariant::Secondary)
        .size(Size::Sm)
        .on_press(on_press)
        .build(t)
}

fn status(s: &Desktop, t: &Theme, cleanup: bool) -> El {
    let lang = s.lang;
    let (model, title, active) = if cleanup {
        (
            cleanup_info(s.settings.cleanup_model, lang).0,
            i18n::t(lang, Text::TextCleanup),
            s.settings.cleanup_enabled,
        )
    } else {
        (
            s.settings.speech_model.metadata().0,
            i18n::t(lang, Text::SpeechRecognition),
            true,
        )
    };
    let component = s
        .status
        .as_ref()
        .map(|st| if cleanup { &st.llm } else { &st.stt });
    let state = if active {
        component.map_or("ready", |c| c.state)
    } else {
        "off"
    };
    let (label, color) = match state {
        "ready" => (i18n::t(lang, Text::Ready), t.c.accent.fg),
        "off" => (i18n::t(lang, Text::Off), t.ink_muted()),
        "missing" => (i18n::t(lang, Text::Missing), t.ink_muted()),
        "error" => (i18n::t(lang, Text::Error), t.c.danger.fg),
        _ => (i18n::t(lang, Text::Loading), t.ink_muted()),
    };
    let mut right = row()
        .center_y()
        .gap(7.)
        .child(el().size(7., 7.).radius(4.).fill(color))
        .child(text(label).font(weight(t.ty.sm, 570.)).color(color));
    if !cleanup && s.status.as_ref().is_some_and(|st| st.models_missing) {
        right = if let Some((_, value)) = s.speech {
            Progress::new("setup", value).width(110.).build(t)
        } else {
            action(t, "setup-download", i18n::t(lang, Text::Download), |s| {
                s.get_speech(s.settings.speech_model)
            })
        };
    }
    let detail = component
        .filter(|_| active)
        .and_then(|c| c.detail(lang))
        .unwrap_or_else(|| model.to_string());
    line(t, title, &detail, right)
}

pub(super) fn select<'a>(
    s: &Desktop,
    key: &'static str,
    name: &str,
    options: &'a [String],
    value: &str,
) -> Select<'a, Desktop> {
    Select::new(key, name, options)
        .current(value)
        .width(232.)
        .open(s.menu == Some(key))
        .on_toggle(move |s: &mut Desktop| {
            s.menu = if s.menu == Some(key) { None } else { Some(key) }
        })
        .on_close(|s| s.menu = None)
}

fn microphone_options(lang: Lang, devices: &[String]) -> Vec<String> {
    let mut options = vec![i18n::t(lang, Text::SystemDefault).to_string()];
    options.extend(devices.iter().cloned());
    options
}

/// Maps a microphone choice to the saved device. The first choice is the
/// system default and saves as `None`.
fn microphone_choice(lang: Lang, value: &str) -> Option<String> {
    (value != i18n::t(lang, Text::SystemDefault)).then(|| value.to_owned())
}

/// The line under Speech language. The loaded model's exact hint list is the
/// best evidence. Without it, the catalog says whether the model recognizes
/// the language at all, detects it itself, or is unverified.
fn language_detail(
    lang: Lang,
    code: &str,
    model: SpeechModel,
    hint_languages: &[String],
) -> String {
    if language::is_auto(code) {
        return match model.language_fit(code, model, hint_languages) {
            LanguageFit::AutoEnglishOnly => i18n::t(lang, Text::EnglishOnlyModel).into(),
            _ => i18n::t(lang, Text::DetectsSpokenLanguage).into(),
        };
    }
    let name = i18n::language_name(lang, code);
    match model.language_fit(code, model, hint_languages) {
        LanguageFit::Unsupported => {
            i18n::unsupported_speech_language(lang, model.metadata().0, &name)
        }
        LanguageFit::Unknown => {
            i18n::unverified_speech_language(lang, model.metadata().0, &name)
        }
        // Parakeet recognizes languages but takes no hint, so it detects them.
        LanguageFit::Recognize => i18n::t(lang, Text::ModelDetectsAutomatically).into(),
        _ => i18n::t(lang, Text::TranscriptStaysInLanguage).into(),
    }
}

pub(super) fn general(s: &Desktop, t: &Theme, layer: &mut Vec<El>) -> El {
    let lang = s.lang;
    let prefs = &s.settings;
    let mic_options = microphone_options(lang, &s.microphones);
    let current_microphone = prefs
        .input_device
        .clone()
        .unwrap_or_else(|| mic_options[0].clone());
    let mic = select(
        s,
        "mic",
        i18n::t(lang, Text::Microphone),
        &mic_options,
        &current_microphone,
    )
    .on_choose(move |s, value| {
        s.menu = None;
        s.settings.input_device = microphone_choice(lang, value);
        s.save();
    })
    .build(t, layer);
    // Every language stays selectable, even when the current speech model
    // does not take it as a hint: the model picker recommends a model after.
    let language_codes: Vec<String> = std::iter::once(language::AUTO.to_owned())
        .chain(language::ALL.iter().map(|code| (*code).to_owned()))
        .collect();
    let language_options: Vec<String> = language_codes
        .iter()
        .map(|code| i18n::language_name(lang, code))
        .collect();
    let hint_languages: Vec<String> = s
        .status
        .as_ref()
        .map(|status| status.speech_languages.clone())
        .unwrap_or_default();
    let language_detail = language_detail(
        lang,
        &prefs.speech_language,
        prefs.speech_model,
        &hint_languages,
    );
    let current_language = i18n::language_name(lang, &prefs.speech_language);
    let language = select(
        s,
        "speech-language",
        i18n::t(lang, Text::SpeechLanguage),
        &language_options,
        &current_language,
    )
    .on_choose(move |s, value| {
        s.menu = None;
        s.settings.speech_language = language_codes
            .iter()
            .find(|code| i18n::language_name(lang, code) == value)
            .cloned()
            .unwrap_or_else(|| language::AUTO.into());
        s.save();
    })
    .build(t, layer);
    let choose_model = action(
        t,
        "choose-model",
        i18n::t(lang, Text::ChooseModel),
        |s| s.model_picker = true,
    );
    let interface_codes = [i18n::SYSTEM, i18n::ENGLISH, i18n::SPANISH];
    let interface_options = [
        i18n::t(lang, Text::System).to_string(),
        i18n::t(lang, Text::English).to_string(),
        i18n::t(lang, Text::Spanish).to_string(),
    ];
    let current_interface = match prefs.interface_language.as_str() {
        i18n::ENGLISH => interface_options[1].clone(),
        i18n::SPANISH => interface_options[2].clone(),
        _ => interface_options[0].clone(),
    };
    let interface_labels = interface_options.to_vec();
    let interface = select(
        s,
        "interface-language",
        i18n::t(lang, Text::InterfaceLanguage),
        &interface_options,
        &current_interface,
    )
    .on_choose(move |s, value| {
        s.menu = None;
        let preference = interface_labels
            .iter()
            .position(|option| option == value)
            .map(|index| interface_codes[index])
            .unwrap_or(i18n::SYSTEM);
        s.settings.interface_language = preference.into();
        s.lang = Lang::resolve(preference);
        s.save();
    })
    .build(t, layer);
    let delivery = [
        (
            "paste",
            i18n::t(lang, Text::PasteIntoActiveApp).to_string(),
        ),
        (
            "clipboard",
            i18n::t(lang, Text::CopyToClipboard).to_string(),
        ),
    ];
    let delivery_options: Vec<String> =
        delivery.iter().map(|(_, label)| label.clone()).collect();
    let current_delivery = delivery[(prefs.paste_mode == "clipboard") as usize].1.clone();
    let output = select(
        s,
        "delivery",
        i18n::t(lang, Text::AfterDictation),
        &delivery_options,
        &current_delivery,
    )
    .on_choose(move |s, value| {
        s.menu = None;
        s.settings.paste_mode = delivery
            .iter()
            .find(|(_, label)| label == value)
            .map(|(code, _)| *code)
            .unwrap_or("paste")
            .into();
        s.save();
    })
    .build(t, layer);
    let mut keys = row().center_y().gap(10.);
    if !s.capturing {
        keys = keys.child(
            Kbd::new(
                "shortcut-keys",
                prefs.hotkey.replace('+', " ").replace("Super", "Win"),
            )
            .build(t),
        );
    }
    keys = keys.child(action(
        t,
        "change-shortcut",
        i18n::t(
            lang,
            if s.capturing {
                Text::Cancel
            } else {
                Text::Change
            },
        ),
        |s| s.capture(!s.capturing),
    ));
    let shortcut = row()
        .w_full()
        .center_y()
        .gap(12.)
        .min_h(54.)
        .child(section(
            t,
            i18n::t(
                lang,
                if s.capturing {
                    Text::PressShortcut
                } else {
                    Text::Shortcut
                },
            ),
        ))
        .child(rune::spacer())
        .child(keys);
    let sounds = Switch::new(
        "sounds",
        i18n::t(lang, Text::RecordingSounds),
        prefs.sounds,
    )
    .on_toggle(|s: &mut Desktop| {
        s.settings.sounds = !s.settings.sounds;
        s.save()
    })
    .build(t);
    let launch = Switch::new(
        "launch",
        i18n::t(lang, Text::LaunchAtLogin),
        prefs.launch_at_login,
    )
    .on_toggle(|s: &mut Desktop| {
        s.settings.launch_at_login = !s.settings.launch_at_login;
        s.save()
    })
    .build(t);
    col()
        .w_full()
        .gap(20.)
        .child(group(t, [status(s, t, false), status(s, t, true)]))
        .child(
            col()
                .w_full()
                .px(16.)
                .pb(14.)
                .radius(11.)
                .fill(t.c.accent.bg)
                .child(shortcut)
                .child(hint(t, i18n::t(lang, Text::HoldToTalkHint))),
        )
        .child(group(
            t,
            [
                line(t, i18n::t(lang, Text::Microphone), "", mic),
                line(
                    t,
                    i18n::t(lang, Text::InterfaceLanguage),
                    i18n::t(lang, Text::InterfaceLanguageHint),
                    interface,
                ),
                line(
                    t,
                    i18n::t(lang, Text::SpeechLanguage),
                    &language_detail,
                    row()
                        .center_y()
                        .gap(8.)
                        .child(language)
                        .child(choose_model),
                ),
                line(t, i18n::t(lang, Text::AfterDictation), "", output),
                line(
                    t,
                    i18n::t(lang, Text::RecordingSounds),
                    i18n::t(lang, Text::RecordingSoundsHint),
                    sounds,
                ),
                line(
                    t,
                    i18n::t(lang, Text::LaunchAtLogin),
                    i18n::t(lang, Text::LaunchAtLoginHint),
                    launch,
                ),
            ],
        ))
}

pub(super) fn cleanup_info(model: CleanupModel, lang: Lang) -> (&'static str, String) {
    match model {
        CleanupModel::Eloq => ("Eloq", i18n::t(lang, Text::IncludedWithMurmur).into()),
        CleanupModel::Qwen => ("Qwen3 4B Instruct", "2.5 GB".into()),
        CleanupModel::Gemma => ("Gemma 3 1B", "806 MB".into()),
    }
}

impl Desktop {
    pub(super) fn get_speech(&mut self, model: SpeechModel) {
        self.speech_error = None;
        if let Some(core) = &self.core {
            self.speech = Some((model, 0.));
            core.download_speech(model);
        }
    }

    pub(super) fn get_cleanup(&mut self, model: CleanupModel) {
        if let Some(core) = &self.core {
            self.cleanup = Some((model, 0.));
            core.download_cleanup(model);
        }
    }
}

fn model_action(
    lang: Lang,
    t: &Theme,
    id: &str,
    selected: bool,
    installed: bool,
    busy: bool,
    progress: Option<f32>,
    apply: impl Fn(&mut Desktop) + 'static,
) -> El {
    if let Some(value) = progress {
        return Progress::new(id, value)
            .width(122.)
            .figure(format!("{:.0}%", value * 100.))
            .build(t);
    }
    if selected && installed {
        return row()
            .gap(6.)
            .center_y()
            .child(glyph(&icons::CHECK, 16., t.c.accent.fg))
            .child(
                text(i18n::t(lang, Text::Selected))
                    .font(t.ty.base)
                    .color(t.c.accent.fg),
            );
    }
    Button::new(
        id,
        i18n::t(lang, if installed { Text::Use } else { Text::Download }),
    )
        .size(Size::Sm)
        .variant(ButtonVariant::Secondary)
        .disabled(busy && !installed)
        .on_press(apply)
        .build(t)
}

pub(super) fn cleanup(s: &Desktop, t: &Theme) -> El {
    let lang = s.lang;
    let toggle = Switch::new(
        "cleanup",
        i18n::t(lang, Text::CleanUpDictation),
        s.settings.cleanup_enabled,
    )
    .on_toggle(|s: &mut Desktop| {
        s.settings.cleanup_enabled = !s.settings.cleanup_enabled;
        s.save()
    })
    .build(t);
    let models = [CleanupModel::Eloq, CleanupModel::Qwen, CleanupModel::Gemma].map(|model| {
        let (name, size) = cleanup_info(model, lang);
        let installed = model.installed();
        let button = model_action(
            lang,
            t,
            &format!("cleanup-{model:?}"),
            s.settings.cleanup_model == model,
            installed,
            s.cleanup.is_some(),
            s.cleanup.filter(|(m, _)| *m == model).map(|(_, p)| p),
            move |s| {
                if installed {
                    s.settings.cleanup_model = model;
                    s.save();
                } else {
                    s.get_cleanup(model);
                }
            },
        );
        let button = with_delete(s, t, button, DownloadedModel::Cleanup(model), DownloadedModel::Cleanup(model).has_files());
        line(t, name, &size, button)
    });
    col()
        .w_full()
        .gap(18.)
        .child(group(
            t,
            [line(
                t,
                i18n::t(lang, Text::CleanUpDictation),
                i18n::t(lang, Text::CleanUpDictationHint),
                toggle,
            )],
        ))
        .child(section(t, i18n::t(lang, Text::CleanupModel)))
        .child(group(t, models))
        .child(line(
            t,
            i18n::t(lang, Text::VocabularyAndReplacements),
            "",
            action(
                t,
                "dictionary",
                i18n::t(lang, Text::OpenDictionary),
                |s| s.navigate(Page::Dictionary),
            ),
        ))
}

pub(super) fn engine(s: &Desktop, t: &Theme) -> El {
    let lang = s.lang;
    let device = SegmentedControl::new(
        "device",
        i18n::t(lang, Text::SpeechRecognitionDevice),
        &["GPU", "CPU"],
        (s.settings.stt_device == "cpu") as usize,
    )
    .on_change(|s: &mut Desktop, index| {
        s.settings.stt_device = if index == 0 { "gpu" } else { "cpu" }.into();
        s.save()
    })
    .build(t);
    let stt = s
        .status
        .as_ref()
        .map_or("", |st| st.stt_device_active.as_str());
    let llm = s.status.as_ref().map_or("", |st| st.llm_device.as_str());
    let models = SpeechModel::ALL.map(|model| {
        let (name, description, size) = model.metadata();
        let size = crate::models::size_label(size);
        let installed = model.installed();
        let button = model_action(
            lang,
            t,
            model.id(),
            s.settings.speech_model == model,
            installed,
            s.speech.is_some(),
            s.speech.filter(|(m, _)| *m == model).map(|(_, p)| p),
            move |s| {
                if installed {
                    s.settings.speech_model = model;
                    s.save();
                } else {
                    s.get_speech(model);
                }
            },
        );
        let button = with_delete(s, t, button, DownloadedModel::Speech(model), DownloadedModel::Speech(model).has_files());
        line(
            t,
            name,
            &format!("{}, {size}", i18n::model_description(lang, description)),
            button,
        )
    });
    col()
        .w_full()
        .gap(18.)
        .child(group(
            t,
            [
                line(t, i18n::t(lang, Text::SpeechRecognitionDevice), stt, device),
                line(
                    t,
                    i18n::t(lang, Text::CleanupDevice),
                    "",
                    hint(t, if llm.is_empty() { i18n::t(lang, Text::Automatic) } else { llm }),
                ),
            ],
        ))
        .child(
            row()
                .w_full()
                .center_y()
                .gap(10.)
                .child(section(t, i18n::t(lang, Text::SpeechModels)))
                .child(rune::spacer())
                .child(action(
                    t,
                    "choose-model",
                    i18n::t(lang, Text::ChooseModel),
                    |s| s.model_picker = true,
                )),
        )
        .child(group(t, models))
        .child(line(
            t,
            i18n::t(lang, Text::Diagnostics),
            "",
            action(t, "logs", i18n::t(lang, Text::OpenLogFolder), |s| {
                if let Err(e) = std::process::Command::new("explorer")
                    .arg(settings::log_dir())
                    .spawn()
                {
                    s.notice(e.to_string());
                }
            }),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcuts_match_windows_registration() {
        let mut e = KeyEvent::from(Key::Text(" ".into()));
        assert_eq!(shortcut(&e), None);
        e.mods.ctrl = true;
        e.mods.shift = true;
        assert_eq!(shortcut(&e).as_deref(), Some("Ctrl+Shift+Space"));
        for event in [e, KeyEvent::from(Key::Function(24))] {
            assert!(
                shortcut(&event)
                    .unwrap()
                    .parse::<global_hotkey::hotkey::HotKey>()
                    .is_ok()
            );
        }
    }

    #[test]
    fn language_detail_separates_hint_support_from_recognition() {
        let hints = vec!["es".to_string()];
        assert_eq!(
            language_detail(Lang::English, "auto", SpeechModel::Parakeet, &[]),
            "Detects the spoken language."
        );
        assert_eq!(
            language_detail(Lang::English, "auto", SpeechModel::Canary, &[]),
            "This speech model only supports English."
        );
        // Parakeet recognizes Spanish but takes no hint.
        assert_eq!(
            language_detail(Lang::English, "es", SpeechModel::Parakeet, &[]),
            "This speech model detects the language automatically."
        );
        assert_eq!(
            language_detail(Lang::English, "ja", SpeechModel::Parakeet, &[]),
            "Parakeet v3 does not support Japanese. Murmur uses Auto."
        );
        // English-only models say the same for other languages.
        assert_eq!(
            language_detail(Lang::English, "es", SpeechModel::Canary, &[]),
            "Canary 180M Flash does not support Spanish. Murmur uses Auto."
        );
        // The loaded model's exact list wins over the catalog.
        assert_eq!(
            language_detail(Lang::English, "es", SpeechModel::Cohere2Nano, &hints),
            "The transcript stays in the spoken language."
        );
        assert_eq!(
            language_detail(Lang::English, "ja", SpeechModel::Cohere2Nano, &hints),
            "The transcript stays in the spoken language."
        );
        // A language outside Cohere's 14 is unsupported with or without hints.
        for hints in [&hints[..], &[]] {
            assert_eq!(
                language_detail(Lang::English, "uk", SpeechModel::Cohere2Nano, hints),
                "Cohere Transcribe 2 Nano does not support Ukrainian. Murmur uses Auto."
            );
        }
        // An unverified multilingual model is not called unsupported.
        assert_eq!(
            language_detail(Lang::English, "es", SpeechModel::WhisperTiny, &[]),
            "Murmur cannot verify that Whisper Tiny supports Spanish."
        );
        // A missing runtime hint does not turn an unverified model into an
        // unsupported one.
        assert_eq!(
            language_detail(Lang::English, "uk", SpeechModel::WhisperTiny, &hints),
            "Murmur cannot verify that Whisper Tiny supports Ukrainian."
        );
    }

    #[test]
    fn microphone_default_is_translated_and_saves_as_none() {
        let devices = vec!["Microphone (USB Audio)".to_string()];
        assert_eq!(
            microphone_options(Lang::English, &devices)[0],
            "System default"
        );
        assert_eq!(
            microphone_options(Lang::Spanish, &devices)[0],
            "Predeterminado"
        );
        for lang in [Lang::English, Lang::Spanish] {
            let options = microphone_options(lang, &devices);
            assert_eq!(options[0], i18n::t(lang, Text::SystemDefault));
            assert_eq!(microphone_choice(lang, &options[0]), None);
            assert_eq!(options[1], devices[0]);
            assert_eq!(microphone_choice(lang, &options[1]), Some(devices[0].clone()));
        }
    }
}

fn delete_key(model: DownloadedModel) -> String {
    match model {
        DownloadedModel::Speech(m) => format!("delete-{}", m.id()),
        DownloadedModel::Cleanup(m) => format!("delete-cleanup-{m:?}"),
    }
}

fn with_delete(s: &Desktop, t: &Theme, control: El, model: DownloadedModel, installed: bool) -> El {
    if !installed { return control; }
    row().center_y().gap(10.).child(control).child(
        Button::new(delete_key(model), i18n::t(s.lang, Text::Delete))
            .variant(ButtonVariant::Secondary).size(Size::Sm)
            .disabled(s.speech.is_some() || s.cleanup.is_some())
            .on_press(move |s: &mut Desktop| s.deleting_model = Some(model)).build(t))
}

pub(super) fn delete_confirmation(s: &Desktop, t: &Theme, layer: &mut Vec<El>) {
    let Some(model) = s.deleting_model else { return; };
    let lang = s.lang;
    let (name, detail) = match model {
        DownloadedModel::Speech(m) => (m.metadata().0, i18n::t(lang, Text::DeleteSpeechDetail)),
        DownloadedModel::Cleanup(m) => (cleanup_info(m, lang).0, i18n::t(lang, Text::DeleteCleanupDetail)),
    };
    let question = i18n::delete_model_question(lang, name);
    let close = |s: &mut Desktop| s.deleting_model = None;
    let panel = col().key("delete-model-dialog").role("dialog").label(question.clone())
        .w(440.).padding(24.).gap(16.).radius(12.).fill(t.c.surface.bg).border(1., t.c.line)
        .child(section(t, &question))
        .child(hint(t, detail))
        .child(row().gap(10.)
            .child(action(t, "delete-model-cancel", i18n::t(lang, Text::Cancel), close))
            .child(Button::new("delete-model-confirm", i18n::t(lang, Text::Delete)).variant(ButtonVariant::Destructive)
                .on_press(move |s: &mut Desktop| {
                    if let Some(core) = &s.core {
                        match core.delete_model(model) {
                            Ok(()) => s.deleting_model = None,
                            Err(error) => { s.deleting_model = None; s.notice(i18n::with_detail(s.lang, Text::CouldNotDeleteModel, &error)); }
                        }
                    } else { s.deleting_model = None; }
                }).build(t)))
        .focus_return(delete_key(model)).modal(true, close);
    layer.push(rune_kit::scrim("delete-model-scrim", close).fill(t.scrim()));
    layer.push(col().absolute(0., 0.).w_full().h_full().center().child(panel));
}
