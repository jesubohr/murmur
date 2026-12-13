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
    #[default]
    Eloq,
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
        })
    }

    pub fn installed(self) -> bool {
        self.file()
            .is_none_or(|f| f.path.metadata().is_ok_and(|m| Some(m.len()) == f.size))
    }
}

#[test]
fn cleanup_selection_round_trips_and_defaults_to_bundled_editor() {
    let mut settings: settings::Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(settings.cleanup_model, CleanupModel::Eloq);
    assert!(settings.cleanup_model.file().is_none());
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
    #[default]
    #[serde(rename = "parakeet")]
    Parakeet,
    #[serde(rename = "cohere-transcribe-2.0")]
    Cohere2,
    #[serde(rename = "cohere-transcribe-2.0-nano")]
    Cohere2Nano,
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
    pub const ALL: [Self; 13] = [
        Self::Parakeet,
        Self::Cohere2,
        Self::Cohere2Nano,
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
        self != Self::Parakeet
    }

    pub fn file(self) -> Option<ModelFile> {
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

#[test]
fn speech_selection_preserves_old_settings_and_round_trips_every_model() {
    let settings: settings::Settings =
        serde_json::from_str(r#"{"sttDevice":"cpu","cleanupModel":"gemma"}"#).unwrap();
    assert_eq!(settings.speech_model, SpeechModel::Parakeet);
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
            assert!(file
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
}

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
        let total = file.size.or(response.content_length()).unwrap_or(0);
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
        fs::rename(&partial, &file.path)?;
    }
    Ok(())
}

#[test]
fn incomplete_speech_download_is_not_installed() {
    let path = std::env::temp_dir().join(format!("murmur-model-test-{}.gguf", std::process::id()));
    let file = ModelFile {
        path: path.clone(),
        url: String::new(),
        size: Some(4),
    };
    std::fs::write(&path, [0u8; 2]).unwrap();
    assert!(!file.installed());
    std::fs::write(&path, [0u8; 4]).unwrap();
    assert!(file.installed());
    std::fs::remove_file(path).unwrap();
}
