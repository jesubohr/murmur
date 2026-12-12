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

pub struct ModelFile {
    size: Option<u64>,
    pub path: PathBuf,
    pub url: String,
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

pub fn missing() -> Vec<ModelFile> {
    all_files()
        .into_iter()
        .filter(|f| !f.path.exists())
        .collect()
}

/// Downloads every missing file. `on_progress` gets (file name, bytes done, bytes total).
pub fn download_missing(on_progress: impl FnMut(&str, u64, u64)) -> Result<()> {
    download(missing(), on_progress)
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
