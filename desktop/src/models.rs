//! Model files: where they live and how to download them.

use crate::settings;
use anyhow::{bail, Result};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::PathBuf,
};

const PARAKEET_URL: &str =
    "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/main";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CleanupModel {
    Eloq,
    #[default]
    Qwen,
    Gemma,
}

impl CleanupModel {
    pub fn file(self) -> Option<ModelFile> {
        let (repo, name, size) = match self {
            Self::Eloq => return None,
            Self::Qwen => (
                "bartowski/Qwen_Qwen3-4B-Instruct-2507-GGUF",
                "Qwen_Qwen3-4B-Instruct-2507-Q4_K_M.gguf",
                2497280736,
            ),
            Self::Gemma => (
                "ggml-org/gemma-3-1b-it-GGUF",
                "gemma-3-1b-it-Q4_K_M.gguf",
                806058240,
            ),
        };
        Some(ModelFile {
            path: settings::models_dir().join(name),
            url: format!("https://huggingface.co/{repo}/resolve/main/{name}"),
            size: Some(size),
            archive: None,
        })
    }

    pub fn installed(self) -> bool {
        self.file()
            .is_none_or(|f| f.path.metadata().is_ok_and(|m| Some(m.len()) == f.size))
    }
}

#[test]
fn cleanup_selection_round_trips_and_defaults_to_qwen() {
    let mut settings: settings::Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(settings.cleanup_model, CleanupModel::Qwen);
    assert!(CleanupModel::Eloq.file().is_none());
    for (id, model) in [("qwen", CleanupModel::Qwen), ("gemma", CleanupModel::Gemma)] {
        settings.cleanup_model = model;
        let value = serde_json::to_value(&settings).unwrap();
        assert_eq!(value["cleanupModel"], id);
        assert_eq!(
            serde_json::from_value::<settings::Settings>(value)
                .unwrap()
                .cleanup_model,
            model
        );
        assert!(model.file().unwrap().url.ends_with(".gguf"));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SpeechModel {
    #[serde(rename = "parakeet")]
    Parakeet,
    #[serde(rename = "cohere-transcribe-2.0")]
    Cohere2,
    #[default]
    #[serde(rename = "cohere-transcribe-2.0-nano")]
    Cohere2Nano,
    #[serde(rename = "kirinki-global")]
    KirinkiGlobal,
    #[serde(rename = "whisper-large-v3-turbo")]
    WhisperTurbo,
    #[serde(rename = "whisper-tiny")]
    WhisperTiny,
    #[serde(rename = "whisper-base")]
    WhisperBase,
    #[serde(rename = "whisper-small")]
    WhisperSmall,
    #[serde(rename = "whisper-medium")]
    WhisperMedium,
    #[serde(rename = "whisper-large-v3")]
    WhisperLarge,
    #[serde(rename = "qwen3-asr-0.6b")]
    QwenSmall,
    #[serde(rename = "qwen3-asr-1.7b")]
    QwenLarge,
    #[serde(rename = "canary-180m-flash")]
    Canary,
    #[serde(rename = "moonshine-base")]
    Moonshine,
}

impl SpeechModel {
    pub const ALL: [Self; 14] = [
        Self::Parakeet,
        Self::Cohere2,
        Self::Cohere2Nano,
        Self::KirinkiGlobal,
        Self::WhisperTurbo,
        Self::WhisperTiny,
        Self::WhisperBase,
        Self::WhisperSmall,
        Self::WhisperMedium,
        Self::WhisperLarge,
        Self::QwenSmall,
        Self::QwenLarge,
        Self::Canary,
        Self::Moonshine,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Parakeet => "parakeet",
            Self::Cohere2 => "cohere-transcribe-2.0",
            Self::Cohere2Nano => "cohere-transcribe-2.0-nano",
            Self::KirinkiGlobal => "kirinki-global",
            Self::WhisperTurbo => "whisper-large-v3-turbo",
            Self::WhisperTiny => "whisper-tiny",
            Self::WhisperBase => "whisper-base",
            Self::WhisperSmall => "whisper-small",
            Self::WhisperMedium => "whisper-medium",
            Self::WhisperLarge => "whisper-large-v3",
            Self::QwenSmall => "qwen3-asr-0.6b",
            Self::QwenLarge => "qwen3-asr-1.7b",
            Self::Canary => "canary-180m-flash",
            Self::Moonshine => "moonshine-base",
        }
    }

    pub fn metadata(self) -> (&'static str, &'static str, u64) {
        match self {
            Self::Parakeet => ("Parakeet v3", "25 languages", 670_000_000),
            Self::Cohere2 => ("Cohere Transcribe 2", "14 languages", 2352361856),
            Self::Cohere2Nano => ("Cohere Transcribe 2 Nano", "14 languages", 527797280),
            Self::KirinkiGlobal => ("Kirinki Global", "12 languages", 133233274),
            Self::WhisperTurbo => ("Whisper Turbo", "Multilingual", 886381728),
            Self::WhisperTiny => ("Whisper Tiny", "Multilingual", 45981088),
            Self::WhisperBase => ("Whisper Base", "Multilingual", 84962880),
            Self::WhisperSmall => ("Whisper Small", "Multilingual", 269751136),
            Self::WhisperMedium => ("Whisper Medium", "Multilingual", 831538144),
            Self::WhisperLarge => ("Whisper Large v3", "Multilingual", 1668741440),
            Self::QwenSmall => ("Qwen3 ASR 0.6B", "Multilingual", 850423456),
            Self::QwenLarge => ("Qwen3 ASR 1.7B", "Multilingual", 2185030624),
            Self::Canary => ("Canary 180M Flash", "English", 218447648),
            Self::Moonshine => ("Moonshine Base", "English", 77476480),
        }
    }

    pub fn uses_native(self) -> bool {
        !matches!(self, Self::Parakeet | Self::KirinkiGlobal)
    }

    pub fn file(self) -> Option<ModelFile> {
        if self == Self::KirinkiGlobal {
            return Some(ModelFile {
                path: settings::models_dir().join("speech/kirinki-global-v1.kbin"),
                url: "https://huggingface.co/FeanorLabs/Kirinki-Global/resolve/89ee3f888432076d31830bc5373405cdd62b317a/portable/kirinki-global-v1.zip".into(),
                size: Some(138551104),
                archive: Some(&KIRINKI_ARCHIVE),
            });
        }
        if !self.uses_native() {
            return None;
        }
        let stem = match self {
            Self::QwenSmall => "Qwen3-ASR-0.6B",
            Self::QwenLarge => "Qwen3-ASR-1.7B",
            _ => self.id(),
        };
        let name = format!("{stem}-Q8_0.gguf");
        Some(ModelFile {
            path: settings::models_dir().join("speech").join(&name),
            url: format!(
                "https://huggingface.co/handy-computer/{}-gguf/resolve/main/{name}",
                self.id()
            ),
            size: Some(self.metadata().2),
            archive: None,
        })
    }

    pub fn missing(self) -> Vec<ModelFile> {
        let files = if self == Self::Parakeet {
            all_files()
        } else {
            self.file().into_iter().collect()
        };
        files.into_iter().filter(|file| !file.installed()).collect()
    }

    pub fn installed(self) -> bool {
        self.missing().is_empty()
    }
}

/// Languages Parakeet TDT 0.6B v3 recognizes. Its runtime takes no language
/// hint, so it detects the language itself.
const PARAKEET_LANGUAGES: &[&str] = &[
    "bg", "hr", "cs", "da", "nl", "en", "et", "fi", "fr", "de", "el", "hu", "it", "lv", "lt",
    "mt", "pl", "pt", "ro", "ru", "sk", "sl", "es", "sv", "uk",
];

/// Languages Cohere Transcribe 2 recognizes. The runtime reports the same
/// list as language hints.
const COHERE_LANGUAGES: &[&str] = &[
    "en", "fr", "de", "it", "es", "pt", "el", "nl", "pl", "zh", "ja", "ko", "vi", "ar",
];

pub const KIRINKI_LANGUAGES: &[&str] = &[
    "en", "es", "fr", "de", "it", "pt", "pl", "zh", "ja", "ko", "ar", "vi",
];

/// What a catalog entry says about language coverage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Coverage {
    /// The model recognizes exactly these languages.
    Exact(&'static [&'static str]),
    /// The model is multilingual, but no local contract or document
    /// verifies its exact languages.
    Unknown,
}

/// How well a model fits the chosen speech language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LanguageFit {
    /// The loaded model lists this language as an explicit hint.
    HintExact,
    /// The model takes a language hint and is known to cover the language.
    Hint,
    /// The model recognizes the language but detects it itself.
    Recognize,
    /// The model may support the language, but no local source verifies it.
    Unknown,
    /// The model does not recognize this language.
    Unsupported,
    /// Auto with a model that handles language detection.
    Auto,
    /// Auto with an English-only model.
    AutoEnglishOnly,
}

impl LanguageFit {
    fn rank(self) -> u8 {
        match self {
            Self::HintExact => 6,
            Self::Hint => 5,
            Self::Recognize => 4,
            Self::Unknown | Self::Auto => 3,
            Self::AutoEnglishOnly => 1,
            Self::Unsupported => 0,
        }
    }

    /// Whether the model can handle the language at all. Unknown stays in the
    /// picker because the model may still recognize the language.
    pub fn supports(self) -> bool {
        self != Self::Unsupported
    }

    /// Whether the evidence is strong enough to recommend the model. An
    /// unknown model stays listed but never wins on a guess.
    fn verified(self) -> bool {
        matches!(
            self,
            Self::HintExact | Self::Hint | Self::Recognize | Self::Auto | Self::AutoEnglishOnly
        )
    }
}

/// A model in the picker with its fit and whether it is the best fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeechChoice {
    pub model: SpeechModel,
    pub fit: LanguageFit,
    pub recommended: bool,
}

impl SpeechModel {
    /// Whether the model accepts an explicit language hint.
    pub fn language_hint(self) -> bool {
        self != Self::Parakeet
    }

    fn coverage(self) -> Coverage {
        match self {
            Self::Parakeet => Coverage::Exact(PARAKEET_LANGUAGES),
            Self::Cohere2 | Self::Cohere2Nano => Coverage::Exact(COHERE_LANGUAGES),
            Self::KirinkiGlobal => Coverage::Exact(KIRINKI_LANGUAGES),
            Self::Canary | Self::Moonshine => Coverage::Exact(&["en"]),
            // Whisper and Qwen are multilingual, but the local contract does
            // not list their languages. The loaded runtime list is used for
            // the current model only.
            Self::WhisperTurbo
            | Self::WhisperTiny
            | Self::WhisperBase
            | Self::WhisperSmall
            | Self::WhisperMedium
            | Self::WhisperLarge
            | Self::QwenSmall
            | Self::QwenLarge => Coverage::Unknown,
        }
    }

    /// How this model fits `code`. `hint_languages` is the loaded runtime's
    /// exact list, so it only applies to `current`.
    pub fn language_fit(self, code: &str, current: Self, hint_languages: &[String]) -> LanguageFit {
        let coverage = self.coverage();
        if crate::language::is_auto(code) {
            return match coverage {
                Coverage::Exact(["en"]) => LanguageFit::AutoEnglishOnly,
                _ => LanguageFit::Auto,
            };
        }
        if self == current && hint_languages.iter().any(|language| language == code) {
            return LanguageFit::HintExact;
        }
        match coverage {
            Coverage::Exact(languages) if languages.contains(&code) => {
                if self.language_hint() { LanguageFit::Hint } else { LanguageFit::Recognize }
            }
            Coverage::Exact(_) => LanguageFit::Unsupported,
            // A missing hint is not proof that the model cannot recognize the
            // language, so do not turn it into Unsupported.
            Coverage::Unknown => LanguageFit::Unknown,
        }
    }
}

/// The models for the picker, best fit first. Unsupported models are left
/// out unless they are the current one, so the current choice stays visible.
pub fn speech_choices(
    language: &str,
    hint_languages: &[String],
    current: SpeechModel,
    installed: impl Fn(SpeechModel) -> bool,
) -> Vec<SpeechChoice> {
    let order = |model: SpeechModel| SpeechModel::ALL.iter().position(|m| *m == model).unwrap_or(0);
    let default = SpeechModel::default();
    let mut choices: Vec<(SpeechModel, LanguageFit)> = SpeechModel::ALL
        .into_iter()
        .filter_map(|model| {
            let fit = model.language_fit(language, current, hint_languages);
            (fit.supports() || model == current).then_some((model, fit))
        })
        .collect();
    // Strongest evidence first. On equal evidence, prefer a model that is
    // already installed (no download), then the saved model (keeps an equal
    // choice stable), then the default, then catalog order.
    choices.sort_by_key(|(model, fit)| {
        (
            std::cmp::Reverse(fit.rank()),
            std::cmp::Reverse(installed(*model)),
            std::cmp::Reverse(*model == current),
            std::cmp::Reverse(*model == default),
            order(*model),
        )
    });
    let best = choices
        .iter()
        .find(|(_, fit)| fit.verified())
        .map(|(model, _)| *model);
    choices
        .into_iter()
        .map(|(model, fit)| SpeechChoice { model, fit, recommended: Some(model) == best })
        .collect()
}

/// A short download size for model cards and rows.
pub fn size_label(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f32 / 1e9)
    } else {
        format!("{} MB", bytes / 1_000_000)
    }
}

#[test]
fn language_fit_separates_hint_support_from_recognition() {
    let no_hints: &[String] = &[];
    let auto = crate::language::AUTO;
    // Parakeet recognizes Spanish but takes no hint; it misses Japanese.
    assert_eq!(SpeechModel::Parakeet.language_fit("es", SpeechModel::Parakeet, no_hints), LanguageFit::Recognize);
    assert_eq!(SpeechModel::Parakeet.language_fit("ja", SpeechModel::Parakeet, no_hints), LanguageFit::Unsupported);
    // Cohere covers the 14 languages from its runtime list.
    assert_eq!(SpeechModel::Cohere2.language_fit("es", SpeechModel::Cohere2, no_hints), LanguageFit::Hint);
    assert_eq!(SpeechModel::Cohere2.language_fit("uk", SpeechModel::Cohere2, no_hints), LanguageFit::Unsupported);
    // Whisper and Qwen are multilingual, but their coverage is not verified.
    assert_eq!(SpeechModel::WhisperTiny.language_fit("es", SpeechModel::WhisperTiny, no_hints), LanguageFit::Unknown);
    assert_eq!(SpeechModel::QwenSmall.language_fit("uk", SpeechModel::QwenSmall, no_hints), LanguageFit::Unknown);
    // English-only models cover English and nothing else.
    assert_eq!(SpeechModel::Canary.language_fit("en", SpeechModel::Canary, no_hints), LanguageFit::Hint);
    assert_eq!(SpeechModel::Canary.language_fit("es", SpeechModel::Canary, no_hints), LanguageFit::Unsupported);
    // Auto does not send a hint, so English-only models rank last.
    assert_eq!(SpeechModel::Parakeet.language_fit(auto, SpeechModel::Parakeet, no_hints), LanguageFit::Auto);
    assert_eq!(SpeechModel::Canary.language_fit(auto, SpeechModel::Canary, no_hints), LanguageFit::AutoEnglishOnly);
}

#[test]
fn a_loaded_hint_list_only_changes_its_own_model() {
    let hints = vec!["es".to_string()];
    assert_eq!(SpeechModel::Cohere2.language_fit("es", SpeechModel::Cohere2, &hints), LanguageFit::HintExact);
    assert_eq!(SpeechModel::WhisperTiny.language_fit("es", SpeechModel::Cohere2, &hints), LanguageFit::Unknown);
    assert_eq!(SpeechModel::Parakeet.language_fit("es", SpeechModel::Cohere2, &hints), LanguageFit::Recognize);
    // A language outside the loaded list keeps its catalog answer. For an
    // unknown model that is Unknown, not Unsupported.
    assert_eq!(SpeechModel::WhisperTiny.language_fit("uk", SpeechModel::WhisperTiny, &hints), LanguageFit::Unknown);
}

#[test]
fn catalog_coverage_excludes_known_unsupported_models() {
    let none = |_: SpeechModel| false;
    // Spanish is one of Cohere's 14 languages.
    let choices = speech_choices("es", &[], SpeechModel::WhisperTiny, none);
    let cohere = choices.iter().find(|choice| choice.model == SpeechModel::Cohere2Nano).unwrap();
    assert_eq!(cohere.fit, LanguageFit::Hint);
    assert_eq!(choices[0].model, SpeechModel::Cohere2Nano);
    assert!(choices[0].recommended);

    // Ukrainian and Bulgarian are not, so Cohere is left out.
    for code in ["uk", "bg"] {
        for current in [SpeechModel::WhisperTiny, SpeechModel::Cohere2Nano] {
            let choices = speech_choices(code, &[], current, none);
            let cohere: Vec<_> = choices
                .iter()
                .filter(|choice| matches!(choice.model, SpeechModel::Cohere2 | SpeechModel::Cohere2Nano))
                .collect();
            if current == SpeechModel::Cohere2Nano {
                // The current model stays visible with an honest label.
                assert_eq!(cohere.len(), 1, "{code}");
                assert_eq!(cohere[0].fit, LanguageFit::Unsupported, "{code}");
                assert!(!cohere[0].recommended, "{code}");
            } else {
                assert!(cohere.is_empty(), "{code}");
            }
        }
    }

    // Japanese is outside Parakeet's 25 languages.
    let choices = speech_choices("ja", &[], SpeechModel::Cohere2Nano, none);
    assert!(!choices.iter().any(|choice| choice.model == SpeechModel::Parakeet));
    let choices = speech_choices("ja", &[], SpeechModel::Parakeet, none);
    let current = choices.iter().find(|choice| choice.model == SpeechModel::Parakeet).unwrap();
    assert_eq!(current.fit, LanguageFit::Unsupported);
}

#[test]
fn unknown_coverage_is_not_recommended_over_known_support() {
    let none = |_: SpeechModel| false;
    // Thai has no known catalog support. Unknown models stay listed, but
    // none is presented as the best fit.
    let choices = speech_choices("th", &[], SpeechModel::WhisperTiny, none);
    assert!(!choices.is_empty());
    assert!(choices.iter().all(|choice| choice.fit == LanguageFit::Unknown));
    assert!(!choices.iter().any(|choice| choice.recommended));

    // An installed or current unknown model does not beat known support.
    let installed = |model: SpeechModel| model == SpeechModel::WhisperTiny;
    let choices = speech_choices("es", &[], SpeechModel::WhisperTiny, installed);
    assert_eq!(choices[0].model, SpeechModel::Cohere2Nano);
    assert!(choices[0].recommended);
}

#[test]
fn choices_filter_unsupported_models_and_rank_the_best_fit() {
    let none = |_: SpeechModel| false;
    let choices = speech_choices("es", &[], SpeechModel::Cohere2Nano, none);
    assert_eq!(choices[0].model, SpeechModel::Cohere2Nano);
    assert!(choices[0].recommended);
    assert!(!choices.iter().any(|choice| choice.model == SpeechModel::Canary));
    assert_eq!(choices.iter().filter(|choice| choice.recommended).count(), 1);

    // The current model stays visible even when it does not fit.
    let choices = speech_choices("ja", &[], SpeechModel::Canary, none);
    let current = choices.iter().find(|choice| choice.model == SpeechModel::Canary).unwrap();
    assert_eq!(current.fit, LanguageFit::Unsupported);
    assert!(!current.recommended);
    assert!(choices[0].fit.supports());

    // Installed models win ties among equally supported models.
    let installed = |model: SpeechModel| model == SpeechModel::WhisperTiny;
    let choices = speech_choices("th", &[], SpeechModel::Canary, installed);
    assert_eq!(choices[0].model, SpeechModel::WhisperTiny);

    // An exact hint from the loaded model makes it the recommendation.
    let hints = vec!["es".to_string()];
    let choices = speech_choices("es", &hints, SpeechModel::Cohere2Nano, none);
    assert_eq!(choices[0].model, SpeechModel::Cohere2Nano);
    assert!(choices[0].recommended);

    // Auto keeps the current model when every broad model is equal.
    let choices = speech_choices(crate::language::AUTO, &[], SpeechModel::Cohere2Nano, none);
    assert_eq!(choices[0].model, SpeechModel::Cohere2Nano);
    assert_eq!(choices.last().unwrap().fit, LanguageFit::AutoEnglishOnly);
}

#[test]
fn sizes_are_short_and_stable() {
    assert_eq!(size_label(45_981_088), "45 MB");
    assert_eq!(size_label(527_797_280), "527 MB");
    assert_eq!(size_label(2_352_361_856), "2.4 GB");
}

#[test]
fn speech_selection_preserves_old_settings_and_round_trips_every_model() {
    let settings: settings::Settings =
        serde_json::from_str(r#"{"sttDevice":"cpu","cleanupModel":"gemma"}"#).unwrap();
    assert_eq!(settings.speech_model, SpeechModel::Cohere2Nano);
    assert_eq!(settings.cleanup_model, CleanupModel::Gemma);
    for model in SpeechModel::ALL {
        let mut settings = settings.clone();
        settings.speech_model = model;
        let json = serde_json::to_value(&settings).unwrap();
        assert_eq!(json["speechModel"], model.id());
        assert_eq!(
            serde_json::from_value::<settings::Settings>(json)
                .unwrap()
                .speech_model,
            model
        );
        if let Some(file) = model.file() {
            assert!(file.archive.is_some() || file
                .url
                .ends_with(file.path.file_name().unwrap().to_str().unwrap()));
            assert!(file.size.unwrap() > 0);
        }
    }
    assert!(serde_json::from_str::<settings::Settings>(r#"{"speechModel":"unknown"}"#).is_err());
}

pub struct ModelFile {
    size: Option<u64>,
    pub path: PathBuf,
    pub url: String,
    archive: Option<&'static ModelArchive<'static>>,
}

struct ModelArchive<'a> {
    entry: &'a str,
    size: u64,
    sha256: &'a str,
    model_sha256: &'a str,
}

const KIRINKI_ARCHIVE: ModelArchive<'static> = ModelArchive {
    entry: "kirinki-global-v1.kbin",
    size: 133233274,
    sha256: "ac0e9efac7337aac28cd6973a9b3bb8741a36a7e578417e9153ed451063d39e9",
    model_sha256: "d306e155b15787e1377e360eee16c978c4688ed9dd666cf6cd9229a87d32049e",
};

impl ModelFile {
    pub fn installed(&self) -> bool {
        self.path.metadata().is_ok_and(|m| {
            m.is_file() && m.len() > 0 && self.size.is_none_or(|size| m.len() == size)
        })
    }
}

pub fn parakeet_dir() -> PathBuf {
    settings::models_dir().join("parakeet")
}

fn all_files() -> Vec<ModelFile> {
    let parakeet = |name: &str| ModelFile {
        size: None,
        archive: None,
        path: parakeet_dir().join(name),
        url: format!("{PARAKEET_URL}/{name}"),
    };
    vec![
        parakeet("encoder-model.int8.onnx"),
        parakeet("decoder_joint-model.int8.onnx"),
        parakeet("nemo128.onnx"),
        parakeet("vocab.txt"),
    ]
}

pub fn download(files: Vec<ModelFile>, mut on_progress: impl FnMut(&str, u64, u64)) -> Result<()> {
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(20))
        .build()?;
    for file in files {
        let name = file.path.file_name().unwrap().to_string_lossy().to_string();
        let mut response = client.get(&file.url).send()?;
        if !response.status().is_success() {
            bail!("Download of {name} failed: HTTP {}", response.status());
        }
        let total = file.archive.map(|archive| archive.size).or(file.size).or(response.content_length()).unwrap_or(0);
        fs::create_dir_all(file.path.parent().unwrap())?;
        let partial = file.path.with_extension("part");
        let mut out = File::create(&partial)?;
        let (mut done, mut buf) = (0u64, vec![0u8; 256 * 1024]);
        loop {
            let n = response.read(&mut buf)?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])?;
            done += n as u64;
            on_progress(&name, done, total);
        }
        if total > 0 && done != total {
            bail!("Download of {name} was cut short");
        }
        drop(out);
        if let Some(archive) = file.archive {
            install_archive(&partial, &file.path, file.size.unwrap(), archive)?;
        } else {
            fs::rename(&partial, &file.path)?;
        }
    }
    Ok(())
}

fn verify_sha256(path: &std::path::Path, expected: &str) -> Result<()> {
    use sha2::{Digest, Sha256};
    let mut reader = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 256 * 1024];
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 { break; }
        hash.update(&buffer[..count]);
    }
    if format!("{:x}", hash.finalize()) != expected {
        bail!("Checksum mismatch for {}", path.display());
    }
    Ok(())
}

fn install_archive(archive_path: &std::path::Path, destination: &std::path::Path, size: u64, archive: &ModelArchive<'_>) -> Result<()> {
    verify_sha256(archive_path, archive.sha256)?;
    let unpacked = destination.with_extension("unpacked.part");
    let result = (|| -> Result<()> {
        let mut zip = zip::ZipArchive::new(File::open(archive_path)?)?;
        let entry = zip.by_name(archive.entry)?;
        if entry.size() != size { bail!("Unexpected model size in archive"); }
        let mut output = File::create(&unpacked)?;
        let written = std::io::copy(&mut entry.take(size + 1), &mut output)?;
        if written != size { bail!("Incomplete model archive"); }
        drop(output);
        verify_sha256(&unpacked, archive.model_sha256)?;
        fs::rename(&unpacked, destination)?;
        Ok(())
    })();
    if result.is_err() { let _ = fs::remove_file(&unpacked); }
    result?;
    fs::remove_file(archive_path)?;
    Ok(())
}

#[test]
fn kirinki_only_offers_its_twelve_trained_languages() {
    let model = SpeechModel::KirinkiGlobal;
    for code in KIRINKI_LANGUAGES {
        assert_eq!(model.language_fit(code, model, &[]), LanguageFit::Hint);
    }
    for code in ["nl", "el", "uk"] {
        assert_eq!(model.language_fit(code, model, &[]), LanguageFit::Unsupported);
        assert!(!speech_choices(code, &[], SpeechModel::Cohere2Nano, |_| false)
            .iter().any(|choice| choice.model == model));
    }
}

#[test]
fn model_archive_checks_both_hashes_and_keeps_existing_model_on_failure() {
    use sha2::{Digest, Sha256};
    let root = std::env::temp_dir().join(format!("murmur-archive-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let archive_path = root.join("download.part");
    let destination = root.join("model.kbin");
    let make_zip = || {
        let mut zip = zip::ZipWriter::new(File::create(&archive_path).unwrap());
        zip.start_file("model.kbin", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(b"model").unwrap();
        zip.finish().unwrap();
    };
    make_zip();
    let archive_hash = format!("{:x}", Sha256::digest(fs::read(&archive_path).unwrap()));
    let model_hash = format!("{:x}", Sha256::digest(b"model"));
    let mut archive = ModelArchive {
        entry: "model.kbin", size: fs::metadata(&archive_path).unwrap().len(),
        sha256: "invalid", model_sha256: "invalid",
    };
    fs::write(&destination, b"keep").unwrap();
    assert!(install_archive(&archive_path, &destination, 5, &archive).is_err());
    assert_eq!(fs::read(&destination).unwrap(), b"keep");
    archive.sha256 = &archive_hash;
    assert!(install_archive(&archive_path, &destination, 5, &archive).is_err());
    assert_eq!(fs::read(&destination).unwrap(), b"keep");
    assert!(!destination.with_extension("unpacked.part").exists());
    archive.model_sha256 = &model_hash;
    assert!(install_archive(&archive_path, &destination, 6, &archive).is_err());
    install_archive(&archive_path, &destination, 5, &archive).unwrap();
    assert_eq!(fs::read(&destination).unwrap(), b"model");
    assert!(!archive_path.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn incomplete_speech_download_is_not_installed() {
    let path = std::env::temp_dir().join(format!("murmur-model-test-{}.gguf", std::process::id()));
    let file = ModelFile {
        path: path.clone(),
        url: String::new(),
        size: Some(4),
        archive: None,
    };
    std::fs::write(&path, [0u8; 2]).unwrap();
    assert!(!file.installed());
    std::fs::write(&path, [0u8; 4]).unwrap();
    assert!(file.installed());
    std::fs::remove_file(path).unwrap();
}

#[derive(Clone, Copy)]
pub enum DownloadedModel {
    Speech(SpeechModel),
    Cleanup(CleanupModel),
}

impl DownloadedModel {
    fn files(self) -> Vec<ModelFile> {
        match self {
            Self::Speech(SpeechModel::Parakeet) => all_files(),
            Self::Speech(model) => model.file().into_iter().collect(),
            Self::Cleanup(model) => model.file().into_iter().collect(),
        }
    }

    fn deletion_paths(self, root: &std::path::Path) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        for file in self.files() {
            let current = root.join(file.path.strip_prefix(settings::models_dir()).unwrap());
            let mut locations = vec![current];
            if let Self::Speech(model) = self {
                if model.uses_native() {
                    locations.push(root.join(model.id()).join(file.path.file_name().unwrap()));
                }
            }
            for path in locations {
                if file.archive.is_some() {
                    paths.push(path.with_extension("unpacked.part"));
                }
                paths.push(path.with_extension("part"));
                paths.push(path.with_file_name(format!("{}.part", path.file_name().unwrap().to_string_lossy())));
                paths.push(path);
            }
        }
        paths
    }

    pub fn has_files(self) -> bool {
        self.deletion_paths(&settings::models_dir()).iter().any(|path| path.is_file())
    }

    pub fn delete(self) -> Result<()> {
        let paths = self.deletion_paths(&settings::models_dir());
        if paths.is_empty() { bail!("This model is included with Murmur and cannot be deleted"); }
        remove_paths(paths)
    }
}

fn remove_paths(paths: Vec<PathBuf>) -> Result<()> {
    for path in paths {
        match fs::remove_file(&path) {
            Ok(()) => (),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

#[test]
fn deleting_model_removes_only_its_files_and_allows_repeated_deletion() {
    let dir = std::env::temp_dir().join(format!("murmur-delete-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let target = dir.join("model.gguf");
    let other = dir.join("other.gguf");
    fs::write(&target, b"model").unwrap();
    fs::write(&other, b"keep").unwrap();
    for _ in 0..2 {
        remove_paths(vec![target.clone()]).unwrap();
        assert!(!target.exists());
        assert_eq!(fs::read(&other).unwrap(), b"keep");
    }
    fs::remove_dir_all(dir).unwrap();
    assert!(DownloadedModel::Cleanup(CleanupModel::Eloq).files().is_empty());
    assert_eq!(DownloadedModel::Speech(SpeechModel::Parakeet).files().len(), 4);
}

#[test]
fn deletion_removes_current_and_legacy_partial_downloads() {
    let root = std::env::temp_dir().join(format!("murmur-partial-delete-{}", std::process::id()));
    for model in [DownloadedModel::Speech(SpeechModel::Cohere2), DownloadedModel::Cleanup(CleanupModel::Gemma)] {
        let paths = model.deletion_paths(&root);
        for path in &paths {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"partial download").unwrap();
        }
        let other = root.join("keep.gguf");
        fs::write(&other, b"keep").unwrap();
        remove_paths(paths.clone()).unwrap();
        assert!(paths.iter().all(|path| !path.exists()));
        assert_eq!(fs::read(&other).unwrap(), b"keep");
        remove_paths(paths).unwrap();
    }
    assert!(DownloadedModel::Speech(SpeechModel::Cohere2).deletion_paths(&root)
        .contains(&root.join("cohere-transcribe-2.0/cohere-transcribe-2.0-Q8_0.gguf.part")));
    fs::remove_dir_all(root).unwrap();
}
