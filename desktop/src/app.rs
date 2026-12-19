//! Typed application core for recording, models, and transcription.
use crate::{
    audio::{self, Recording},
    i18n::{self, Lang, Text},
    llm::Llm,
    logger, models,
    pipeline::{self, Stage},
    platform::{self, Platform},
    settings::{self, HistoryEntry, Settings},
    stt::Stt,
};
use anyhow::{Result, anyhow};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex, RwLock, TryLockError,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    time::{Duration, Instant},
};
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
const TAP_MAX: Duration = Duration::from_millis(350);

pub enum Event {
    Show,
    Quit,
    Settings,
    Status,
    History,
    Pipeline {
        stage: String,
        message: Option<String>,
        language: Lang,
    },
    Level(f32),
    Speech(models::SpeechModel, u64, u64),
    Cleanup(models::CleanupModel, u64, u64),
    File(String, f32),
    Result(Result<HistoryEntry, String>),
    Error(String),
}
#[derive(Clone)]
pub struct ComponentStatus {
    pub state: &'static str,
    /// App-owned text, translated when it is shown.
    pub hint: Option<Text>,
    /// Technical detail that stays as it is.
    pub message: Option<String>,
}

impl ComponentStatus {
    /// The line shown for this component in the given interface language.
    pub fn detail(&self, lang: Lang) -> Option<String> {
        match (self.hint, &self.message) {
            (Some(hint), Some(message)) => Some(format!("{} {message}", i18n::t(lang, hint))),
            (Some(hint), None) => Some(i18n::t(lang, hint).into()),
            (None, message) => message.clone(),
        }
    }
}

fn component(state: &'static str, message: &str) -> ComponentStatus {
    ComponentStatus {
        state,
        hint: None,
        message: (!message.is_empty()).then(|| message.to_string()),
    }
}

fn component_hint(state: &'static str, hint: Text) -> ComponentStatus {
    ComponentStatus {
        state,
        hint: Some(hint),
        message: None,
    }
}

fn component_error(state: &'static str, hint: Text, detail: &str) -> ComponentStatus {
    ComponentStatus {
        state,
        hint: Some(hint),
        message: (!detail.is_empty()).then(|| detail.to_string()),
    }
}

#[derive(Clone)]
pub struct Status {
    pub stt: ComponentStatus,
    pub llm: ComponentStatus,
    pub stt_device_active: String,
    pub llm_device: String,
    /// Language codes the loaded speech model accepts as a hint.
    pub speech_languages: Vec<String>,
    pub models_missing: bool,
}

enum Msg {
    Platform(platform::Event),
    ProcessingDone,
    Shutdown,
}
pub struct App {
    settings: RwLock<Settings>,
    stt: Mutex<Option<Stt>>,
    llm: Mutex<Option<Llm>>,
    status: Mutex<Status>,
    messages: Sender<Msg>,
    overlay_generation: AtomicU64,
    downloading: AtomicBool,
    cancel_file: AtomicBool,
    eloq_dir: PathBuf,
    platform: Platform,
    emit: Box<dyn Fn(Event) + Send + Sync>,
}
pub fn start(
    eloq_dir: PathBuf,
    emit: impl Fn(Event) + Send + Sync + 'static,
) -> Result<Option<Arc<App>>> {
    let initial = Settings::load();
    let onboarding_pending = !initial.onboarding_completed;
    if let Some(dir) = settings::test_dir() {
        anyhow::ensure!(
            dir.is_absolute() && Settings::exists(),
            "Test profile needs an absolute path and settings.json"
        );
        anyhow::ensure!(
            std::env::var_os("MURMUR_FAKE_WAV").is_some(),
            "Test profile needs MURMUR_FAKE_WAV"
        );
        anyhow::ensure!(
            initial.speech_model.installed(),
            "Install the models before testing"
        );
    }
    let (messages, inbox) = mpsc::channel();
    let sender = messages.clone();
    let language = Lang::resolve(&initial.interface_language);
    let Some(platform) = platform::start(
        &initial.hotkey,
        initial.cleanup_enabled,
        language,
        move |event| {
            let _ = sender.send(Msg::Platform(event));
        },
    )?
    else {
        return Ok(None);
    };
    let first_run = !Settings::exists();
    if first_run {
        let _ = Settings::default().save();
    }
    let app = Arc::new(App {
        settings: RwLock::new(initial),
        stt: Mutex::new(None),
        llm: Mutex::new(None),
        status: Mutex::new(Status {
            stt: component("loading", ""),
            llm: component("loading", ""),
            stt_device_active: String::new(),
            llm_device: String::new(),
            speech_languages: Vec::new(),
            models_missing: false,
        }),
        messages,
        overlay_generation: AtomicU64::new(0),
        downloading: AtomicBool::new(false),
        cancel_file: AtomicBool::new(false),
        eloq_dir,
        platform,
        emit: Box::new(emit),
    });
    log::info!(
        "Murmur {} setup started {} ms after main",
        env!("CARGO_PKG_VERSION"),
        logger::since_main_ms()
    );
    let worker = app.clone();
    std::thread::spawn(move || hotkey_worker(worker, inbox));
    let engines = app.clone();
    std::thread::spawn(move || {
        let model = engines.settings().speech_model;
        if engines.settings().speech_model == model {
            load_stt(&engines);
        }
    });
    let cleanup = app.clone();
    std::thread::spawn(move || load_llm(&cleanup));
    (app.emit)(Event::Status);
    if let Some(error) = app.platform.startup_error() {
        (app.emit)(Event::Error(error.into()));
    }
    if first_run
        || onboarding_pending
        || app.platform.startup_error().is_some()
        || !app.settings().speech_model.installed()
    {
        (app.emit)(Event::Show);
    }
    Ok(Some(app))
}
fn set_pipeline_state(state: &Arc<App>, stage: &str, message: Option<&str>, mode: Option<&str>) {
    if settings::test_dir().is_some() {
        log::info!("Pipeline {stage} {}", mode.unwrap_or_default());
    }
    let generation = state.overlay_generation.fetch_add(1, Ordering::SeqCst) + 1;
    (state.emit)(Event::Pipeline {
        stage: stage.into(),
        message: message.map(str::to_owned),
        language: state.language(),
    });
    let linger = match stage {
        "done" | "cancelled" => Duration::from_millis(600),
        "error" => Duration::from_millis(1800),
        _ => return,
    };
    let state = state.clone();
    std::thread::spawn(move || {
        std::thread::sleep(linger);
        if state.overlay_generation.load(Ordering::SeqCst) == generation {
            set_pipeline_state(&state, "idle", None, None);
        }
    });
}

fn show_error(state: &Arc<App>, message: &str) {
    log::error!("{message}");
    set_pipeline_state(state, "error", Some(message), None);
}

// ---------------------------------------------------------------- hotkey and dictation flow

enum Phase {
    Idle,
    Recording {
        recording: Recording,
        since: Instant,
        hands_free: bool,
    },
    Busy,
}

fn hotkey_worker(state: Arc<App>, inbox: Receiver<Msg>) {
    let mut phase = Phase::Idle;
    for msg in inbox {
        match &msg {
            Msg::Shutdown => {
                state.platform.escape(false);
                break;
            }
            Msg::Platform(platform::Event::Show) => {
                (state.emit)(Event::Show);
                continue;
            }
            Msg::Platform(platform::Event::Quit) => {
                (state.emit)(Event::Quit);
                continue;
            }
            Msg::Platform(platform::Event::Cleanup(enabled)) => {
                let mut settings = state.settings();
                settings.cleanup_enabled = *enabled;
                if let Err(error) = state.save(settings) {
                    state.platform.cleanup(state.settings().cleanup_enabled);
                    (state.emit)(Event::Error(error));
                }
                continue;
            }
            _ => {}
        }
        phase = match (std::mem::replace(&mut phase, Phase::Idle), msg) {
            (Phase::Idle, Msg::Platform(platform::Event::Hotkey(true))) => start_recording(&state),
            (
                Phase::Recording {
                    recording, since, ..
                },
                Msg::Platform(platform::Event::Hotkey(false)),
            ) if since.elapsed() < TAP_MAX => {
                set_pipeline_state(&state, "listening", None, Some("toggle"));
                Phase::Recording {
                    recording,
                    since,
                    hands_free: true,
                }
            }
            (Phase::Recording { recording, .. }, Msg::Platform(platform::Event::Hotkey(false))) => {
                stop_recording(&state, recording)
            }
            (
                Phase::Recording {
                    recording,
                    hands_free: true,
                    ..
                },
                Msg::Platform(platform::Event::Hotkey(true)),
            ) => stop_recording(&state, recording),
            (Phase::Recording { recording, .. }, Msg::Platform(platform::Event::Escape)) => {
                state.platform.escape(false);
                drop(recording.finish());
                log::info!("Recording cancelled");
                set_pipeline_state(&state, "cancelled", None, None);
                Phase::Idle
            }
            (Phase::Busy, Msg::ProcessingDone) => Phase::Idle,
            (other, _) => other,
        };
    }
}

fn start_recording(state: &Arc<App>) -> Phase {
    let lang = state.language();
    // A file transcription holds the lock for minutes, so never wait for it here.
    let problem = match state.stt.try_lock() {
        Ok(stt) if stt.is_some() => None,
        Err(TryLockError::WouldBlock) => Some(i18n::t(lang, Text::MurmurTranscribingFile)),
        _ => Some(i18n::t(lang, Text::SpeechModelStillLoading)),
    };
    if let Some(message) = problem {
        show_error(state, message);
        return Phase::Idle;
    }
    let (device, sounds) = {
        let settings = state.settings.read().unwrap();
        (settings.input_device.clone(), settings.sounds)
    };
    let level_state = state.clone();
    match Recording::start(device.as_deref(), move |level| {
        (level_state.emit)(Event::Level(level));
    }) {
        Ok(recording) => {
            if sounds {
                play_sound(include_bytes!("../assets/sounds/start.wav"));
            }
            set_pipeline_state(state, "listening", None, Some("hold"));
            state.platform.escape(true);
            Phase::Recording {
                recording,
                since: Instant::now(),
                hands_free: false,
            }
        }
        Err(error) => {
            show_error(
                state,
                &format!("{} {error:#}", i18n::t(lang, Text::MicrophonePrefix)),
            );
            Phase::Idle
        }
    }
}

fn stop_recording(state: &Arc<App>, recording: Recording) -> Phase {
    state.platform.escape(false);
    if state.settings.read().unwrap().sounds {
        play_sound(include_bytes!("../assets/sounds/stop.wav"));
    }
    let samples = recording.finish();
    let state = state.clone();
    std::thread::spawn(move || {
        process(&state, &samples);
        let _ = state.messages.send(Msg::ProcessingDone);
    });
    Phase::Busy
}

fn process(state: &Arc<App>, samples: &[f32]) {
    let settings = state.settings.read().unwrap().clone();
    let lang = Lang::resolve(&settings.interface_language);
    let mut stt = state.stt.lock().unwrap();
    let mut llm = state.llm.lock().unwrap();
    let Some(stt) = stt.as_mut() else {
        return show_error(state, i18n::t(lang, Text::SpeechModelNotLoaded));
    };

    let result = pipeline::run(stt, llm.as_mut(), &settings, samples, |stage, progress| {
        // Later values of the same stage would only repeat the overlay event.
        if progress == 0.0 {
            match stage {
                Stage::Transcribing => set_pipeline_state(state, "transcribing", None, None),
                Stage::Polishing => set_pipeline_state(state, "polishing", None, None),
            }
        }
        Ok(())
    });
    match result {
        Ok(Some(output)) => {
            log::info!(
                "Dictated {:.1}s: stt {} ms, llm {} ms: {:?}",
                output.audio_s,
                output.stt_ms,
                output.llm_ms,
                output.cleaned
            );
            add_history(state, &output);
            if let Err(error) = deliver(&output.cleaned, &settings.paste_mode) {
                return show_error(
                    state,
                    &i18n::with_detail(lang, Text::PasteFailed, &format!("{error:#}")),
                );
            }
            set_pipeline_state(state, "done", None, None);
        }
        Ok(None) => {
            log::info!("Nothing to paste (too short, silent or empty)");
            set_pipeline_state(state, "idle", None, None);
        }
        Err(error) => show_error(
            state,
            &i18n::with_detail(lang, Text::TranscriptionFailed, &format!("{error:#}")),
        ),
    }
}

/// Appends the result to the history file and tells the windows.
fn add_history(state: &App, output: &pipeline::Output) -> HistoryEntry {
    let (timestamp, time_ms) = settings::now_rfc3339();
    let entry = HistoryEntry {
        id: time_ms.to_string(),
        timestamp,
        raw: output.raw.clone(),
        cleaned: output.cleaned.clone(),
        stt_ms: output.stt_ms,
        llm_ms: output.llm_ms,
        total_ms: output.total_ms,
        cleanup_used: output.cleanup_used,
        speech_model: Some(state.settings().speech_model.metadata().0.to_string()),
    };
    let _ = settings::append_history(&entry);
    (state.emit)(Event::History);
    entry
}

/// Puts the text on the clipboard and, in paste mode, sends Ctrl+V and restores the old clipboard.
fn deliver(text: &str, paste_mode: &str) -> Result<()> {
    if let Some(dir) = settings::test_dir() {
        std::fs::write(dir.join("delivery.txt"), text)?;
        return Ok(());
    }
    use enigo::{Direction, Enigo, Key, Keyboard};
    let mut clipboard = arboard::Clipboard::new()?;
    let previous = clipboard.get_text().ok();
    clipboard.set_text(text)?;
    if paste_mode != "paste" {
        return Ok(());
    }
    std::thread::sleep(Duration::from_millis(60));
    let mut keyboard = Enigo::new(&enigo::Settings::default())?;
    keyboard.key(Key::Control, Direction::Press)?;
    keyboard.key(Key::Other(0x56), Direction::Click)?;
    keyboard.key(Key::Control, Direction::Release)?;
    std::thread::sleep(Duration::from_millis(300));
    if let Some(previous) = previous {
        clipboard.set_text(previous)?;
    }
    Ok(())
}

fn play_sound(sound: &'static [u8]) {
    unsafe {
        PlaySoundW(
            sound.as_ptr().cast(),
            std::ptr::null_mut(),
            SND_ASYNC | SND_MEMORY | SND_NODEFAULT,
        );
    }
}

fn current_status(state: &App) -> Status {
    let mut status = state.status.lock().unwrap().clone();
    status.models_missing = !state.settings.read().unwrap().speech_model.installed();
    status
}
fn set_status(state: &App, update: impl FnOnce(&mut Status)) {
    update(&mut state.status.lock().unwrap());
    (state.emit)(Event::Status);
}
fn download(state: &Arc<App>, model: models::SpeechModel) -> bool {
    let lang = state.language();
    if settings::test_dir().is_some() {
        (state.emit)(Event::Speech(model, 0, 0));
        (state.emit)(Event::Error(
            i18n::t(lang, Text::ModelDownloadsDisabledTest).into(),
        ));
        return false;
    }
    if state.downloading.swap(true, Ordering::SeqCst) {
        (state.emit)(Event::Error(
            i18n::t(lang, Text::SpeechDownloadInProgress).into(),
        ));
        return false;
    }
    (state.emit)(Event::Speech(model, 0, 1));
    let mut last = Instant::now() - Duration::from_secs(1);
    let result = models::download(model.missing(), |_, downloaded, total| {
        if last.elapsed() >= Duration::from_millis(150) || downloaded == total {
            (state.emit)(Event::Speech(model, downloaded, total));
            last = Instant::now();
        }
    });
    state.downloading.store(false, Ordering::SeqCst);
    (state.emit)(Event::Speech(model, 0, 0));
    if let Err(error) = result {
        let message = i18n::with_detail(
            lang,
            Text::ModelDownloadFailed,
            &format!("{error:#}"),
        );
        log::error!("{message}");
        if state.settings().speech_model == model {
            set_status(state, |s| {
                s.stt = component_error("error", Text::ModelDownloadFailed, &format!("{error:#}"))
            });
        }
        (state.emit)(Event::Error(message));
        return false;
    }
    true
}
fn load_stt(state: &Arc<App>) {
    let mut active = state.stt.lock().unwrap();
    set_status(state, |s| {
        s.stt = component("loading", "");
        s.stt_device_active.clear();
        s.speech_languages.clear();
    });
    active.take();
    let settings = state.settings.read().unwrap().clone();
    let device = settings.stt_device;
    let model = settings.speech_model;
    if !model.installed() {
        set_status(state, |s| {
            s.stt = component_hint("missing", Text::DownloadSpeechModelInEngine)
        });
        return;
    }
    let loaded = Stt::load_model(model, &device).or_else(|error| {
        log::warn!("Loading STT on {device} failed ({error:#}), trying the CPU");
        Stt::load_model(model, "cpu")
    });
    match loaded {
        Ok(mut stt) => {
            let started = Instant::now();
            if let Err(error) = stt.warm_up() {
                log::warn!("STT warm-up failed: {error:#}");
            }
            log::info!(
                "STT ready on {} (warm-up {} ms), {} ms after main",
                stt.device_label,
                started.elapsed().as_millis(),
                logger::since_main_ms()
            );
            let label = stt.device_label.clone();
            let languages = stt.supported_languages().to_vec();
            *active = Some(stt);
            set_status(state, |s| {
                s.stt = component("ready", "");
                s.stt_device_active = label;
                s.speech_languages = languages;
            });
        }
        Err(error) => {
            log::error!("STT failed to load: {error:#}");
            set_status(state, |s| {
                s.stt = component("error", &format!("{error:#}"));
                s.speech_languages.clear();
            });
        }
    }
}

fn load_llm(state: &Arc<App>) {
    set_status(state, |s| {
        s.llm = component("loading", "");
        s.llm_device.clear();
    });
    let mut active = state.llm.lock().unwrap();
    let settings = state.settings();
    let model = settings.cleanup_model;
    active.take();
    if !model.installed() {
        set_status(state, |s| {
            s.llm = component_hint("missing", Text::DownloadCleanupModelInCleanup)
        });
        return;
    }
    match Llm::start(&state.eloq_dir, model) {
        Ok(llm) => {
            log::info!("LLM ready, {} ms after main", logger::since_main_ms());
            let device = llm.device().to_owned();
            *active = Some(llm);
            set_status(state, |s| {
                s.llm = component("ready", "");
                s.llm_device = device;
            });
        }
        Err(error) => {
            log::error!("Cleanup model failed to start: {error:#}");
            set_status(state, |s| s.llm = component("error", &format!("{error:#}")));
        }
    }
}

fn transcribe_file_blocking(
    state: &Arc<App>,
    path: &std::path::Path,
    cleanup: bool,
) -> Result<HistoryEntry, String> {
    let cancelled = || state.cancel_file.load(Ordering::SeqCst);
    let mut settings = state.settings.read().unwrap().clone();
    settings.cleanup_enabled = cleanup;
    let lang = Lang::resolve(&settings.interface_language);
    let mut stt = state.stt.lock().unwrap();
    let mut llm = state.llm.lock().unwrap();
    let Some(stt) = stt.as_mut() else {
        return Err(i18n::t(lang, Text::SpeechModelStillLoading).into());
    };

    let samples = audio::read_file(path).map_err(|e| {
        i18n::with_detail(lang, Text::CouldNotReadAudioFile, &format!("{e:#}"))
    })?;
    if cancelled() {
        return Err("Cancelled".into());
    }
    let output = pipeline::run(stt, llm.as_mut(), &settings, &samples, |stage, progress| {
        let stage = match stage {
            Stage::Transcribing => "transcribing",
            Stage::Polishing => "polishing",
        };
        (state.emit)(Event::File(stage.into(), progress));
        if cancelled() {
            return Err(anyhow!("cancelled"));
        }
        Ok(())
    })
    .map_err(|e| {
        if cancelled() {
            "Cancelled".to_string()
        } else {
            i18n::with_detail(lang, Text::TranscriptionFailed, &format!("{e:#}"))
        }
    })?;
    if cancelled() {
        return Err("Cancelled".into());
    }
    let output = output.ok_or_else(|| i18n::t(lang, Text::NoSpeechFound).to_string())?;

    log::info!(
        "Transcribed file {:.1}s: stt {} ms, llm {} ms, {} characters",
        output.audio_s,
        output.stt_ms,
        output.llm_ms,
        output.cleaned.chars().count()
    );
    Ok(add_history(state, &output))
}

static CLEANUP_DOWNLOAD: Mutex<()> = Mutex::new(());

impl App {
    pub fn settings(&self) -> Settings {
        self.settings.read().unwrap().clone()
    }
    /// The interface language for the current settings.
    pub fn language(&self) -> Lang {
        Lang::resolve(&self.settings.read().unwrap().interface_language)
    }
    pub fn status(&self) -> Status {
        current_status(self)
    }
    pub fn save(self: &Arc<Self>, settings: Settings) -> Result<(), String> {
        let old = self.settings();
        let lang = Lang::resolve(&settings.interface_language);
        if settings.speech_model != old.speech_model && !settings.speech_model.installed() {
            return Err(i18n::t(lang, Text::DownloadThisSpeechModelFirst).into());
        }
        if settings.cleanup_model != old.cleanup_model && !settings.cleanup_model.installed() {
            return Err(i18n::t(lang, Text::DownloadThisCleanupModelFirst).into());
        }
        if settings.hotkey != old.hotkey {
            self.platform
                .set_hotkey(&settings.hotkey)
                .map_err(|e| i18n::could_not_use_hotkey(lang, &settings.hotkey, &e.to_string()))?;
        }
        let apply = || -> Result<(), String> {
            if settings.launch_at_login != old.launch_at_login && settings::test_dir().is_none() {
                platform::autostart(settings.launch_at_login).map_err(|e| {
                    i18n::with_detail(lang, Text::LaunchAtLoginPrefix, &e.to_string())
                })?;
            }
            settings.save().map_err(|e| e.to_string())
        };
        if let Err(error) = apply() {
            if settings.hotkey != old.hotkey {
                let _ = self.platform.set_hotkey(&old.hotkey);
            }
            if settings.launch_at_login != old.launch_at_login && settings::test_dir().is_none() {
                let _ = platform::autostart(old.launch_at_login);
            }
            return Err(error);
        }
        *self.settings.write().unwrap() = settings.clone();
        self.platform.cleanup(settings.cleanup_enabled);
        if settings.interface_language != old.interface_language {
            self.platform.language(lang);
        }
        (self.emit)(Event::Settings);
        if settings.cleanup_model != old.cleanup_model {
            let state = self.clone();
            std::thread::spawn(move || load_llm(&state));
        }
        if settings.stt_device != old.stt_device || settings.speech_model != old.speech_model {
            let state = self.clone();
            std::thread::spawn(move || load_stt(&state));
        }
        Ok(())
    }
    pub fn capture(&self, active: bool) -> Result<(), String> {
        self.platform.capture(active).map_err(|e| e.to_string())
    }
    /// Saves settings chosen in onboarding, where a selected model may still be
    /// downloading. The normal [`App::save`] path rejects uninstalled models.
    pub fn save_onboarding(self: &Arc<Self>, settings: Settings) -> Result<(), String> {
        let old = self.settings();
        settings.save().map_err(|e| e.to_string())?;
        *self.settings.write().unwrap() = settings.clone();
        (self.emit)(Event::Settings);
        if settings.cleanup_model != old.cleanup_model && settings.cleanup_model.installed() {
            let state = self.clone();
            std::thread::spawn(move || load_llm(&state));
        }
        if settings.stt_device != old.stt_device
            || (settings.speech_model != old.speech_model && settings.speech_model.installed())
        {
            let state = self.clone();
            std::thread::spawn(move || load_stt(&state));
        }
        Ok(())
    }
    pub fn delete_model(self: &Arc<Self>, model: models::DownloadedModel) -> Result<(), String> {
        let lang = self.language();
        if settings::test_dir().is_some() {
            return Err(i18n::t(lang, Text::ModelDeletionDisabledTest).into());
        }
        if matches!(model, models::DownloadedModel::Cleanup(models::CleanupModel::Eloq)) {
            return Err(i18n::t(lang, Text::EloqIncluded).into());
        }
        let result = match model {
            models::DownloadedModel::Speech(model_id) => {
                if self.downloading.swap(true, Ordering::SeqCst) {
                    return Err(i18n::t(lang, Text::WaitForSpeechDownload).into());
                }
                let result = (|| {
                    let mut active = self.stt.try_lock().map_err(|_| i18n::t(lang, Text::SpeechModelInUse).to_string())?;
                    if self.settings().speech_model == model_id { active.take(); }
                    let result = model.delete().map_err(|e| e.to_string());
                    if self.settings().speech_model == model_id {
                        set_status(self, |s| { s.stt = component_hint("missing", Text::DownloadSpeechModelInEngine); s.stt_device_active.clear(); s.speech_languages.clear(); });
                    }
                    result
                })();
                self.downloading.store(false, Ordering::SeqCst);
                result
            }
            models::DownloadedModel::Cleanup(model_id) => {
                let _download = CLEANUP_DOWNLOAD.try_lock().map_err(|_| i18n::t(lang, Text::WaitForCleanupDownload).to_string())?;
                let mut active = self.llm.try_lock().map_err(|_| i18n::t(lang, Text::CleanupModelInUse).to_string())?;
                if self.settings().cleanup_model == model_id { active.take(); }
                let result = model.delete().map_err(|e| e.to_string());
                if self.settings().cleanup_model == model_id {
                    set_status(self, |s| { s.llm = component_hint("missing", Text::DownloadCleanupModelInCleanup); s.llm_device.clear(); });
                }
                result
            }
        };
        if result.is_err() {
            let state = self.clone();
            std::thread::spawn(move || match model {
                models::DownloadedModel::Speech(_) => load_stt(&state),
                models::DownloadedModel::Cleanup(_) => load_llm(&state),
            });
        }
        (self.emit)(Event::Settings);
        result
    }

    pub fn download_speech(self: &Arc<Self>, model: models::SpeechModel) {
        let state = self.clone();
        std::thread::spawn(move || {
            if download(&state, model) && state.settings().speech_model == model {
                load_stt(&state);
            }
        });
    }
    pub fn download_cleanup(self: &Arc<Self>, model: models::CleanupModel) {
        let state = self.clone();
        std::thread::spawn(move || {
            let lang = state.language();
            let result = (|| -> Result<()> {
                let _guard = CLEANUP_DOWNLOAD
                    .try_lock()
                    .map_err(|_| anyhow!(i18n::t(lang, Text::CleanupDownloadInProgress)))?;
                if !model.installed() {
                    let mut last = Instant::now() - Duration::from_secs(1);
                    models::download(
                        model.file().into_iter().collect(),
                        |_, downloaded, total| {
                            if last.elapsed() >= Duration::from_millis(150) || downloaded == total {
                                (state.emit)(Event::Cleanup(model, downloaded, total));
                                last = Instant::now();
                            }
                        },
                    )?;
                }
                Ok(())
            })();
            (state.emit)(Event::Cleanup(model, 0, 0));
            match result {
                Ok(()) => {
                    if state.settings().cleanup_model == model {
                        load_llm(&state);
                    }
                }
                Err(error) => {
                    (state.emit)(Event::Error(i18n::with_detail(
                        lang,
                        Text::CleanupModelDownloadFailed,
                        &format!("{error:#}"),
                    )));
                }
            }
        });
    }
    pub fn transcribe(self: &Arc<Self>, path: PathBuf, cleanup: bool) {
        self.cancel_file.store(false, Ordering::SeqCst);
        let state = self.clone();
        std::thread::spawn(move || {
            let result = transcribe_file_blocking(&state, &path, cleanup);
            (state.emit)(Event::Result(result));
        });
    }
    pub fn cancel(&self) {
        self.cancel_file.store(true, Ordering::SeqCst);
    }
    pub fn shutdown(&self) {
        self.cancel();
        let _ = self.messages.send(Msg::Shutdown);
        self.llm.lock().unwrap().take();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_hints_follow_the_interface_language() {
        let status = component_hint("missing", Text::DownloadSpeechModelInEngine);
        assert_eq!(
            status.detail(Lang::English).as_deref(),
            Some("Download the selected speech model in Engine")
        );
        assert_eq!(
            status.detail(Lang::Spanish).as_deref(),
            Some("Descarga el modelo de voz seleccionado en Motor")
        );
    }

    #[test]
    fn technical_details_stay_as_they_are() {
        let status = component_error("error", Text::ModelDownloadFailed, "connection reset");
        assert_eq!(
            status.detail(Lang::Spanish).as_deref(),
            Some("No se pudo descargar el modelo: connection reset")
        );
        let raw = component("error", "device lost");
        assert_eq!(raw.detail(Lang::Spanish).as_deref(), Some("device lost"));
    }
}
