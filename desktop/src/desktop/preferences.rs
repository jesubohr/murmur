use super::{Desktop, Page, hint, section};
use crate::{
    models::{CleanupModel, SpeechModel, DownloadedModel},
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
    let (model, title, active) = if cleanup {
        (
            cleanup_info(s.settings.cleanup_model).0,
            "Text cleanup",
            s.settings.cleanup_enabled,
        )
    } else {
        (
            s.settings.speech_model.metadata().0,
            "Speech recognition",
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
        "ready" => ("Ready", t.c.accent.fg),
        "off" => ("Off", t.ink_muted()),
        "missing" => ("Missing", t.ink_muted()),
        "error" => ("Error", t.c.danger.fg),
        _ => ("Loading", t.ink_muted()),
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
            action(t, "setup-download", "Download", |s| {
                s.get_speech(s.settings.speech_model)
            })
        };
    }
    let detail = component
        .filter(|_| active)
        .and_then(|c| c.message.as_deref())
        .unwrap_or(model);
    line(t, title, detail, right)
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

pub(super) fn general(s: &Desktop, t: &Theme, layer: &mut Vec<El>) -> El {
    let prefs = &s.settings;
    let mic = select(
        s,
        "mic",
        "Microphone",
        &s.microphones,
        prefs.input_device.as_deref().unwrap_or("System default"),
    )
    .on_choose(|s, value| {
        s.menu = None;
        s.settings.input_device = (value != "System default").then(|| value.into());
        s.save();
    })
    .build(t, layer);
    let delivery = [
        "Paste into active app".to_string(),
        "Copy to clipboard".to_string(),
    ];
    let output = select(
        s,
        "delivery",
        "After dictation",
        &delivery,
        &delivery[(prefs.paste_mode == "clipboard") as usize],
    )
    .on_choose(|s, value| {
        s.menu = None;
        s.settings.paste_mode = if value == "Copy to clipboard" {
            "clipboard"
        } else {
            "paste"
        }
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
        if s.capturing { "Cancel" } else { "Change" },
        |s| s.capture(!s.capturing),
    ));
    let shortcut = row()
        .w_full()
        .center_y()
        .gap(12.)
        .min_h(54.)
        .child(section(
            t,
            if s.capturing {
                "Press a shortcut"
            } else {
                "Shortcut"
            },
        ))
        .child(rune::spacer())
        .child(keys);
    let sounds = Switch::new("sounds", "Recording sounds", prefs.sounds)
        .on_toggle(|s: &mut Desktop| {
            s.settings.sounds = !s.settings.sounds;
            s.save()
        })
        .build(t);
    let launch = Switch::new("launch", "Launch at login", prefs.launch_at_login)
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
                .child(hint(
                    t,
                    "Hold to talk, tap for hands-free recording, or press Esc to cancel.",
                )),
        )
        .child(group(
            t,
            [
                line(t, "Microphone", "", mic),
                line(t, "After dictation", "", output),
                line(
                    t,
                    "Recording sounds",
                    "Play a tone when recording starts and stops.",
                    sounds,
                ),
                line(
                    t,
                    "Launch at login",
                    "Start Murmur in the background.",
                    launch,
                ),
            ],
        ))
}

pub(super) fn cleanup_info(model: CleanupModel) -> (&'static str, &'static str) {
    match model {
        CleanupModel::Eloq => ("Eloq", "Included with Murmur"),
        CleanupModel::Qwen => ("Qwen3 4B Instruct", "2.5 GB"),
        CleanupModel::Gemma => ("Gemma 3 1B", "806 MB"),
    }
}

impl Desktop {
    pub(super) fn get_speech(&mut self, model: SpeechModel) {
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
            .child(text("Selected").font(t.ty.base).color(t.c.accent.fg));
    }
    Button::new(id, if installed { "Use" } else { "Download" })
        .size(Size::Sm)
        .variant(ButtonVariant::Secondary)
        .disabled(busy && !installed)
        .on_press(apply)
        .build(t)
}

pub(super) fn cleanup(s: &Desktop, t: &Theme) -> El {
    let toggle = Switch::new("cleanup", "Clean up dictation", s.settings.cleanup_enabled)
        .on_toggle(|s: &mut Desktop| {
            s.settings.cleanup_enabled = !s.settings.cleanup_enabled;
            s.save()
        })
        .build(t);
    let models = [CleanupModel::Eloq, CleanupModel::Qwen, CleanupModel::Gemma].map(|model| {
        let (name, size) = cleanup_info(model);
        let installed = model.installed();
        let button = model_action(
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
        line(t, name, size, button)
    });
    col()
        .w_full()
        .gap(18.)
        .child(group(
            t,
            [line(
                t,
                "Clean up dictation",
                "Remove filler words and false starts, then fix punctuation.",
                toggle,
            )],
        ))
        .child(section(t, "Cleanup model"))
        .child(group(t, models))
        .child(line(
            t,
            "Vocabulary and replacements",
            "",
            action(t, "dictionary", "Open dictionary", |s| {
                s.navigate(Page::Dictionary)
            }),
        ))
}

pub(super) fn engine(s: &Desktop, t: &Theme) -> El {
    let device = SegmentedControl::new(
        "device",
        "Speech recognition device",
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
        let size = if size >= 1_000_000_000 {
            format!("{:.1} GB", size as f32 / 1e9)
        } else {
            format!("{} MB", size / 1_000_000)
        };
        let installed = model.installed();
        let button = model_action(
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
        line(t, name, &format!("{description}, {size}"), button)
    });
    col()
        .w_full()
        .gap(18.)
        .child(group(
            t,
            [
                line(t, "Speech recognition device", stt, device),
                line(
                    t,
                    "Cleanup device",
                    "",
                    hint(t, if llm.is_empty() { "Automatic" } else { llm }),
                ),
            ],
        ))
        .child(section(t, "Speech models"))
        .child(group(t, models))
        .child(line(
            t,
            "Diagnostics",
            "",
            action(t, "logs", "Open log folder", |s| {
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
        Button::new(delete_key(model), "Delete")
            .variant(ButtonVariant::Secondary).size(Size::Sm)
            .disabled(s.speech.is_some() || s.cleanup.is_some())
            .on_press(move |s: &mut Desktop| s.deleting_model = Some(model)).build(t))
}

pub(super) fn delete_confirmation(s: &Desktop, t: &Theme, layer: &mut Vec<El>) {
    let Some(model) = s.deleting_model else { return; };
    let (name, detail) = match model {
        DownloadedModel::Speech(m) => (m.metadata().0, "You can download it again. If this is your selected model, dictation will be unavailable until you download or select a speech model."),
        DownloadedModel::Cleanup(m) => (cleanup_info(m).0, "You can download it again. If this is your selected model, cleanup will be unavailable until you download or select a cleanup model."),
    };
    let close = |s: &mut Desktop| s.deleting_model = None;
    let panel = col().key("delete-model-dialog").role("dialog").label(format!("Delete {name}?"))
        .w(440.).padding(24.).gap(16.).radius(12.).fill(t.c.surface.bg).border(1., t.c.line)
        .child(section(t, &format!("Delete {name}?")))
        .child(hint(t, detail))
        .child(row().gap(10.)
            .child(action(t, "delete-model-cancel", "Cancel", close))
            .child(Button::new("delete-model-confirm", "Delete").variant(ButtonVariant::Destructive)
                .on_press(move |s: &mut Desktop| {
                    if let Some(core) = &s.core {
                        match core.delete_model(model) {
                            Ok(()) => s.deleting_model = None,
                            Err(error) => { s.deleting_model = None; s.notice(format!("Could not delete model. {error}")); }
                        }
                    } else { s.deleting_model = None; }
                }).build(t)))
        .focus_return(delete_key(model)).modal(true, close);
    layer.push(rune_kit::scrim("delete-model-scrim", close).fill(t.scrim()));
    layer.push(col().absolute(0., 0.).w_full().h_full().center().child(panel));
}
