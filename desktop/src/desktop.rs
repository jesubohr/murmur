mod dictionary;
mod onboarding;
mod overlay;
mod preferences;
mod speech;
mod transcripts;
mod updates;

use crate::{
    app::{self, Event},
    i18n::{self, Lang, Text},
    models::{CleanupModel, SpeechModel},
    settings::Settings,
    ui::{
        self,
        base::{glyph, overlay_root},
        icons,
        sidebar::{Sidebar, SidebarItem},
    },
};
use rune::{
    App, AppHandle, AppSpec, Cx, El, Icon, Key, KeyEvent, Pixels, ScrollSpec, Tx, col, el, row,
    text,
};
use rune_ui_style::{Role, Theme, ThemeFile, hex, weight};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Page {
    #[default]
    General,
    Transcribe,
    History,
    Cleanup,
    Dictionary,
    Engine,
}

impl Page {
    /// A stable key that does not change with the interface language.
    fn id(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Transcribe => "Transcribe",
            Page::History => "History",
            Page::Cleanup => "AI cleanup",
            Page::Dictionary => "Dictionary",
            Page::Engine => "Engine",
        }
    }
}

const PAGES: [(Page, Text, &Icon); 6] = [
    (Page::General, Text::PageGeneral, &icons::GEAR),
    (Page::Transcribe, Text::PageTranscribe, &icons::FILE_TEXT),
    (Page::History, Text::PageHistory, &icons::CLOCK),
    (Page::Cleanup, Text::PageCleanup, &icons::SPARKLE),
    (Page::Dictionary, Text::PageDictionary, &icons::TAG),
    (Page::Engine, Text::PageEngine, &icons::PLUG),
];

struct Desktop {
    core: Option<Arc<app::App>>,
    /// Delivers background work to this window; none in preview scenes and tests.
    handle: Option<AppHandle<Desktop>>,
    settings: Settings,
    lang: Lang,
    status: Option<app::Status>,
    page: Page,
    menu: Option<&'static str>,
    deleting_model: Option<crate::models::DownloadedModel>,
    capturing: bool,
    notice: Option<(String, Instant)>,
    update: Option<semver::Version>,
    last_check: Option<Instant>,
    microphones: Vec<String>,
    dictionary: dictionary::Dictionary,
    transcripts: transcripts::Transcripts,
    onboarding: Option<onboarding::Onboarding>,
    speech: Option<(SpeechModel, f32)>,
    speech_error: Option<SpeechModel>,
    model_picker: bool,
    cleanup: Option<(CleanupModel, f32)>,
    #[cfg(debug_assertions)]
    hud_preview: Option<f32>,
    logo: Pixels,
    themes: [Theme; 2],
}

fn theme(dark: bool) -> Theme {
    let mut file = ThemeFile::parse(rune_ui_themes::DEFAULT).unwrap();
    file.base.font = ui::font_dm_sans::FONT;
    file.base.type_scale = 1.04;
    let m = if dark {
        &mut file.dark
    } else {
        &mut file.light
    };
    let (page, panel, accent, primary) = if dark {
        ("#101013", "#19191e", "#c1a6ff", "#7850df")
    } else {
        ("#f4f3f8", "#ffffff", "#6540c9", "#6943d5")
    };
    m.roles.get_mut("page").unwrap().bg = hex(page);
    m.roles.get_mut("surface").unwrap().bg = hex(panel);
    m.roles.insert(
        "primary".into(),
        Role {
            bg: hex(primary),
            fg: hex("#ffffff"),
        },
    );
    m.roles.insert(
        "accent".into(),
        Role {
            bg: hex(accent).alpha(0.13),
            fg: hex(accent),
        },
    );
    m.ring = hex(accent);
    m.component.insert("ink-top".into(), hex("#8860ef"));
    m.component.insert("ink-bottom".into(), hex("#6740cd"));
    Theme::from_file(&file, dark)
}

impl Desktop {
    fn new() -> Self {
        let logo = Pixels::new();
        let image = image::load_from_memory(include_bytes!("../icons/128x128.png"))
            .unwrap()
            .into_rgba8();
        logo.set(image.width(), image.height(), image.into_raw());
        Self {
            core: None,
            handle: None,
            settings: Settings::default(),
            lang: Lang::system(),
            status: None,
            page: Page::General,
            menu: None,
            deleting_model: None,
            capturing: false,
            notice: None,
            update: None,
            last_check: None,
            microphones: Vec::new(),
            dictionary: Default::default(),
            transcripts: Default::default(),
            onboarding: None,
            speech: None,
            speech_error: None,
            model_picker: false,
            cleanup: None,
            #[cfg(debug_assertions)]
            hud_preview: None,
            logo,
            themes: [theme(false), theme(true)],
        }
    }

    fn save(&mut self) {
        if let Some(core) = &self.core {
            if let Err(error) = core.save(self.settings.clone()) {
                self.settings = core.settings();
                self.lang = Lang::resolve(&self.settings.interface_language);
                self.notice(error);
            }
        }
    }

    fn notice(&mut self, message: impl Into<String>) {
        self.notice = Some((message.into(), Instant::now() + Duration::from_secs(5)));
    }

    fn capture(&mut self, active: bool) {
        if self.capturing == active {
            return;
        }
        if let Some(core) = &self.core {
            if let Err(error) = core.capture(active) {
                self.notice(error);
                self.capturing = false;
                return;
            }
        }
        self.capturing = active;
    }

    fn navigate(&mut self, page: Page) {
        self.capture(false);
        self.menu = None;
        self.page = page;
        if page == Page::History && self.core.is_some() {
            self.load_history();
        }
    }

    /// Loads history off the UI thread when the window can deliver the result.
    /// A result from an older request, or from before a local change, is dropped.
    fn load_history(&mut self) {
        let Some(load) = self.transcripts.begin_load() else {
            return;
        };
        let Some(handle) = self.handle.clone() else {
            self.transcripts.finish_load(load, crate::settings::read_history(usize::MAX));
            return;
        };
        std::thread::spawn(move || {
            let entries = crate::settings::read_history(usize::MAX);
            handle.update(move |s, _| s.transcripts.finish_load(load, entries));
        });
    }

    fn event(&mut self, event: Event) {
        match event {
            Event::Settings => {
                self.settings = self.core.as_ref().unwrap().settings();
                self.lang = Lang::resolve(&self.settings.interface_language);
            }
            Event::Status => self.status = Some(self.core.as_ref().unwrap().status()),
            Event::History if self.page == Page::History => self.load_history(),
            Event::Speech(model, done, total) => {
                // A finished run without the files on disk failed, so the
                // card offers the download again as Retry.
                if total == 0 && done == 0 {
                    self.speech_error = (!model.installed()).then_some(model);
                } else {
                    self.speech_error = None;
                }
                self.speech = progress(model, done, total);
            }
            Event::Cleanup(model, done, total) => self.cleanup = progress(model, done, total),
            Event::File(stage, amount) => self.transcripts.progress(stage, amount),
            Event::Result(result) => self.transcripts.finish(result, self.lang),
            Event::Error(e) => self.notice(e),
            _ => {}
        }
    }
}

fn progress<T>(model: T, done: u64, total: u64) -> Option<(T, f32)> {
    (total != 0 || done != 0).then(|| (model, done as f32 / total.max(1) as f32))
}

fn poll(s: &mut Desktop, _now: f64, tx: &mut Tx) -> bool {
    let mut changed = s.transcripts.tick(tx, s.lang);
    if let Some((_, until)) = &s.notice {
        if let Some(wait) = until.checked_duration_since(Instant::now()) {
            tx.wake_after(wait);
        } else {
            s.notice = None;
            changed = true;
        }
    }
    #[cfg(debug_assertions)]
    if s.hud_preview.is_some() {
        // The preview follows the frame clock, so its flow matches the overlay's speed.
        s.hud_preview = Some(_now as f32);
        tx.wake_after(Duration::from_millis(33));
        changed = true;
    }
    changed
}

fn key(s: &mut Desktop, ev: &KeyEvent, _: &mut Tx) -> bool {
    if !s.capturing {
        return false;
    }
    if ev.key == Key::Escape {
        s.capture(false);
        return true;
    }
    if let Some(shortcut) = preferences::shortcut(ev) {
        s.notice = None;
        s.settings.hotkey = shortcut;
        s.save();
        s.capture(false);
    } else {
        s.notice(i18n::t(s.lang, Text::ShortcutNeedsModifier));
    }
    true
}

fn spec() -> AppSpec<Desktop> {
    AppSpec {
        fonts: rune_ui_style::fonts::install(ui::FONTS),
        families: ("DM Sans", "ui-monospace"),
        min_size: Some((720., 480.)),
        on_key: Some(|s, ev, tx| {
            if key(s, ev, tx) {
                return true;
            }
            if s.page == Page::History {
                if ev.is_command('f') {
                    s.transcripts.show_list();
                    tx.focus_when_shown("history-search-input", true);
                    return true;
                }
                if ev.key == Key::Escape {
                    if s.transcripts.dismiss() {
                        return true;
                    }
                }
                if ev.is_command('z') && !ev.mods.shift && !ev.mods.alt {
                    s.transcripts.undo();
                    return true;
                }
            }
            false
        }),
        poll: Some(poll),
        scenes: &[
            ("general", |_| {}),
            ("onboarding", |s| s.start_onboarding()),
            #[cfg(debug_assertions)]
            ("onboarding-downloads", |s| {
                s.start_onboarding();
                s.speech = Some((s.settings.speech_model, 0.35));
                s.cleanup = Some((s.settings.cleanup_model, 0.62));
            }),
            #[cfg(debug_assertions)]
            ("delete-speech", |s| {
                s.page = Page::Engine;
                s.deleting_model = Some(crate::models::DownloadedModel::Speech(s.settings.speech_model));
            }),
            #[cfg(debug_assertions)]
            ("delete-cleanup", |s| {
                s.page = Page::Cleanup;
                s.deleting_model = Some(crate::models::DownloadedModel::Cleanup(s.settings.cleanup_model));
            }),
            ("model-picker", |s| {
                s.settings.interface_language = i18n::ENGLISH.into();
                s.lang = Lang::English;
                s.model_picker = true;
            }),
            ("model-picker-en", |s| {
                s.settings.interface_language = i18n::ENGLISH.into();
                s.settings.speech_language = "en".into();
                s.lang = Lang::English;
                s.model_picker = true;
            }),
            ("model-picker-es", |s| {
                s.settings.interface_language = i18n::ENGLISH.into();
                s.settings.speech_language = "es".into();
                s.lang = Lang::English;
                s.model_picker = true;
            }),
            ("model-picker-es-interface", |s| {
                s.settings.interface_language = i18n::SPANISH.into();
                s.settings.speech_language = "es".into();
                s.lang = Lang::Spanish;
                s.model_picker = true;
            }),
            ("model-picker-ja-current", |s| {
                s.settings.interface_language = i18n::ENGLISH.into();
                s.settings.speech_language = "ja".into();
                s.settings.speech_model = SpeechModel::Canary;
                s.lang = Lang::English;
                s.model_picker = true;
            }),
            #[cfg(debug_assertions)]
            ("model-picker-download", |s| {
                s.settings.interface_language = i18n::ENGLISH.into();
                s.settings.speech_language = "en".into();
                s.lang = Lang::English;
                s.model_picker = true;
                s.speech = Some((SpeechModel::Canary, 0.42));
            }),
            #[cfg(debug_assertions)]
            ("model-picker-error", |s| {
                s.settings.interface_language = i18n::ENGLISH.into();
                s.settings.speech_language = "en".into();
                s.lang = Lang::English;
                s.model_picker = true;
                s.speech_error = Some(SpeechModel::Canary);
            }),
            #[cfg(debug_assertions)]
            ("hud", |s| s.hud_preview = Some(0.)),
            ("transcribe", |s| s.page = Page::Transcribe),
            ("history", |s| {
                s.page = Page::History;
                s.transcripts.seed_preview();
            }),
            ("history-empty", |s| s.page = Page::History),
            ("history-es", |s| {
                s.page = Page::History;
                s.settings.interface_language = i18n::SPANISH.into();
                s.lang = Lang::Spanish;
                s.transcripts.seed_preview();
            }),
            #[cfg(debug_assertions)]
            ("update", |s| {
                s.page = Page::History;
                s.update = Some(semver::Version::new(2, 0, 0));
            }),
            ("cleanup", |s| s.page = Page::Cleanup),
            ("dictionary", |s| s.page = Page::Dictionary),
            ("engine", |s| s.page = Page::Engine),
        ],
        ..AppSpec::new("Murmur", (924., 664.), Desktop::new, view)
    }
}

#[cfg(debug_assertions)]
pub fn preview(args: impl Iterator<Item = String>) {
    App::new(spec()).args(args).run();
}

pub fn run(eloq_dir: PathBuf) -> anyhow::Result<()> {
    let mut shell = App::new(spec())
        .args([])
        .windowless()
        .on_window(crate::platform::set_window_icon)
        .release_gpu_when_closed()
        .on_close(|s, _| {
            s.capture(false);
            s.menu = None;
        })
        .on_focus(|s, focused, _| {
            if !focused {
                s.capture(false)
            }
        })
        .on_quit(|s, _| {
            if let Some(core) = &s.core {
                let lang = s.lang;
                s.transcripts.commit_delete(lang);
                core.shutdown()
            }
        });
    let hud = overlay::attach(&mut shell);
    let handle = shell.handle();
    let init_handle = handle.clone();
    let Some(core) = app::start(eloq_dir, move |event| match event {
        Event::Show => {
            handle.open();
            let updates = handle.clone();
            handle.update(move |s, _| {
                if crate::settings::test_dir().is_some()
                    || s.last_check
                        .is_some_and(|at| at.elapsed() < Duration::from_secs(3600))
                {
                    return;
                }
                s.last_check = Some(Instant::now());
                std::thread::spawn(move || {
                    if let Ok(version) = updates::check() {
                        updates.update(move |s, _| s.update = version);
                    }
                });
            });
            let ui = handle.clone();
            std::thread::spawn(move || {
                let mics = crate::audio::list_microphones();
                ui.update(move |s, _| s.microphones = mics);
            });
        }
        Event::Quit => handle.quit(),
        Event::Pipeline {
            stage,
            message,
            language,
        } => overlay::pipeline(&hud, stage, message, language),
        Event::Level(level) => hud.update(move |s, _| s.level(level)),
        other => handle.update(move |s, _| s.event(other)),
    })?
    else {
        return Ok(());
    };
    shell
        .init(move || {
            let mut s = Desktop::new();
            s.settings = core.settings();
            s.lang = Lang::resolve(&s.settings.interface_language);
            s.status = Some(core.status());
            s.core = Some(core);
            s.handle = Some(init_handle);
            if !s.settings.onboarding_completed {
                s.start_onboarding();
            }
            s
        })
        .try_run()
        .map_err(anyhow::Error::msg)
}

fn section(t: &Theme, label: impl Into<String>) -> El {
    text(label.into())
        .font(weight(t.ty.md, 640.))
        .color(t.ink())
}
fn hint(t: &Theme, label: impl Into<String>) -> El {
    text(label.into()).font(t.ty.sm).color(t.ink_muted()).wrap()
}

fn view(s: &Desktop, cx: &mut Cx<Desktop>) -> El {
    let t = &s.themes[cx.system_dark() as usize];
    #[cfg(debug_assertions)]
    if let Some(at) = s.hud_preview {
        return overlay::preview(at);
    }
    if s.onboarding.is_some() {
        return onboarding::view(s, t);
    }
    let brand = row()
        .center_y()
        .gap(9.)
        .child(el().size(31., 31.).pixels(&s.logo))
        .child(text("Murmur").font(weight(t.ty.xl, 740.)).color(t.ink()));
    let items = PAGES
        .into_iter()
        .map(|(page, name, icon)| {
            let current = page == s.page;
            SidebarItem::new(
                format!("nav-{}", page.id()),
                i18n::t(s.lang, name),
            )
            .lead(glyph(
                icon,
                17.,
                if current {
                    t.c.accent.fg
                } else {
                    t.ink_muted()
                },
            ))
            .selected(current)
            .on_press(move |s: &mut Desktop| s.navigate(page))
        })
        .collect();
    let sidebar = Sidebar::new("navigation")
        .width(190.)
        .header(brand)
        .group(None, items)
        .footer(updates::footer(t, s.update.as_ref(), s.lang))
        .build(t)
        .fill(t.c.page.bg);
    let mut layer = vec![];
    let content = match s.page {
        Page::General => preferences::general(s, t, &mut layer),
        Page::Transcribe => transcripts::transcribe(s, t),
        Page::History => transcripts::history(s, t, cx),
        Page::Cleanup => preferences::cleanup(s, t),
        Page::Dictionary => dictionary::view(s, t),
        Page::Engine => preferences::engine(s, t),
    };
    let title = i18n::t(
        s.lang,
        PAGES.iter().find(|(page, _, _)| *page == s.page).unwrap().1,
    );
    let mut header = row()
        .w_full()
        .h(54.)
        .center_y()
        .px(22.)
        .child(text(title).font(weight(t.ty.lg, 680.)).color(t.ink()));
    if s.page == Page::History {
        header = header
            .child(rune::spacer())
            .child(transcripts::export_button(s, t));
    }
    let mut panel = col()
        .grow(1.)
        .min_w(0.)
        .h_full()
        .radius(13.)
        .fill(t.c.surface.bg)
        .border(1., t.c.line)
        .child(header)
        .child(el().w_full().h(1.).fill(t.c.line));
    if let Some((message, _)) = &s.notice {
        panel = panel.child(
            row().w_full().px(22.).py(9.).fill(t.c.accent.bg).child(
                text(message.clone())
                    .role("status")
                    .font(t.ty.base)
                    .color(t.c.accent.fg)
                    .wrap(),
            ),
        );
    }
    let mut area = col()
        .key(format!("scroll-{}", s.page.id()))
        .grow(1.)
        .min_h(0.)
        .w_full()
        .padding(22.)
        .child(content);
    // History fills the page with its own two scrollable panels.
    if s.page != Page::History {
        area = area.scroll(ScrollSpec {
            stick_bottom: false,
        });
    }
    panel = panel.child(area);
    let body = row()
        .w_full()
        .h_full()
        .padding(10.)
        .gap(8.)
        .fill(t.c.page.bg)
        .child(sidebar)
        .child(panel)
        .on_key_preview(key)
        .on_drop_files(|s: &mut Desktop, files, _| {
            if let Some(path) = files.first() {
                s.navigate(Page::Transcribe);
                let lang = s.lang;
                s.transcripts.select(path.clone(), lang);
            }
        });
    preferences::delete_confirmation(s, t, &mut layer);
    speech::model_picker(s, t, &mut layer);
    overlay_root(body, layer)
}
