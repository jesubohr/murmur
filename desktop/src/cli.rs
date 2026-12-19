//! Command line test modes (no window):
//!   murmur.exe --test <audio file>... [--stt cpu|gpu] [--speech-model id] [--no-llm] [--out file.json]
//!   murmur.exe --bench <audio file> [--out file.json]

use crate::{audio, llm::Llm, pipeline, settings::Settings, stt::Stt};
use anyhow::{bail, Result};
use serde_json::{json, Value};
use std::{path::Path, time::Instant};
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};

pub fn run(args: &[String], eloq_dir: &Path) -> Result<()> {
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
    let flag_value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let files: Vec<String> = args[1..]
        .iter()
        .enumerate()
        .filter(|(i, a)| !(a.starts_with("--") || *i > 0 && matches!(args[*i].as_str(), "--stt" | "--out" | "--speech-model")))
        .map(|(_, a)| a.clone())
        .collect();
    if files.is_empty() {
        bail!("Pass at least one audio file");
    }

    let mut settings = Settings::load();
    if let Some(id) = flag_value("--speech-model") {
        settings.speech_model = serde_json::from_value(json!(id))?;
    }
    let result = if args[0] == "--bench" {
        bench(&files[0], &settings)?
    } else {
        test(&files, eloq_dir, settings, &flag_value("--stt"), !args.iter().any(|a| a == "--no-llm"))?
    };
    let text = serde_json::to_string_pretty(&result)?;
    if let Some(out) = flag_value("--out") {
        std::fs::write(out, &text)?;
    }
    println!("{text}");
    Ok(())
}

fn test(files: &[String], eloq_dir: &Path, mut settings: Settings, device: &Option<String>, use_llm: bool) -> Result<Value> {
    if let Some(device) = device {
        settings.stt_device = device.clone();
    }

    let audio: Vec<_> = files.iter().map(|file| Path::new(file).is_file()).collect();
    let started = Instant::now();
    let mut stt = if audio.contains(&true) {
        let mut model = Stt::load_model(settings.speech_model, &settings.stt_device)?;
        model.warm_up()?;
        Some(model)
    } else {
        None
    };
    let stt_load_ms = started.elapsed().as_millis();

    let started = Instant::now();
    let mut llm = if use_llm { Some(Llm::start(eloq_dir, settings.cleanup_model)?) } else { None };
    let llm_start_ms = started.elapsed().as_millis();

    let mut clips = vec![];
    for (file, is_audio) in files.iter().zip(audio) {
        // Anything that is not an audio file is used as a typed transcript, which skips the speech model.
        let output = if is_audio {
            let samples = audio::read_file(Path::new(file))?;
            let model = stt.as_mut().expect("audio inputs require a speech model");
            pipeline::run(model, llm.as_mut(), &settings, &samples, |_, _| Ok(()))?
        } else {
            Some(pipeline::polish(llm.as_mut(), &settings, file, |_| Ok(()))?)
        };
        clips.push(json!({ "file": file, "result": output }));
    }
    Ok(json!({
        "speech_model": settings.speech_model,
        "stt_device": stt.map(|model| model.device_label),
        "stt_load_and_warmup_ms": stt_load_ms,
        "llm_device": llm.as_ref().map(Llm::device),
        "llm_start_ms": llm_start_ms,
        "clips": clips,
    }))
}

/// Compares the encoder on CPU and on the GPU.
fn bench(file: &str, settings: &Settings) -> Result<Value> {
    let samples = audio::read_file(Path::new(file))?;
    let mut runs = vec![];
    for device in ["cpu", "gpu"] {
        let started = Instant::now();
        let mut stt = Stt::load_model(settings.speech_model, device)?;
        let load_ms = started.elapsed().as_millis();
        let started = Instant::now();
        stt.transcribe(&samples, None, |_| Ok(()))?;
        let first_ms = started.elapsed().as_millis();
        let mut times = vec![];
        let mut text = String::new();
        for _ in 0..5 {
            let started = Instant::now();
            text = stt.transcribe(&samples, None, |_| Ok(()))?;
            times.push(started.elapsed().as_millis());
        }
        runs.push(json!({
            "device": stt.device_label,
            "audio_s": samples.len() as f32 / audio::SAMPLE_RATE as f32,
            "load_ms": load_ms,
            "first_run_ms": first_ms,
            "warm_runs_ms": times,
            "text": text,
        }));
    }
    Ok(json!(runs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_input_skips_speech_model() {
        let result = test(&["A typed question?".into()], Path::new("."), Settings::default(), &None, false).unwrap();
        assert!(result["stt_device"].is_null());
        assert_eq!(result["clips"][0]["result"]["raw"], "A typed question?");
    }
}
