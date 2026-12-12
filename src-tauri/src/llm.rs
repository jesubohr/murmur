//! Run the bundled Eloq editor over JSON Lines.
use anyhow::{ensure, Context, Result};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;
use std::{
    io::{BufRead, BufReader, Write},
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{channel, Receiver},
    time::Duration,
};
use windows::Win32::{
    Foundation::HANDLE,
    System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    },
};

pub struct Llm {
    dir: PathBuf,
    child: Child,
    replies: Receiver<String>,
}

impl Llm {
    pub fn start(dir: &Path) -> Result<Self> {
        let mut child = Command::new(dir.join("python.exe"))
            .args(["-B", "-m", "eloq", "--jsonl"])
            .current_dir(dir)
            .env("ELOQ_PACK_DIR", dir)
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .context("starting Eloq")?;
        let stdout = child.stdout.take().unwrap();
        let (tx, replies) = channel();
        let mut editor = Self {
            dir: dir.to_owned(),
            child,
            replies,
        };
        kill_with_parent(&editor.child)?;
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        editor.edit("hello world", &[])?;
        Ok(editor)
    }

    fn edit(&mut self, text: &str, vocabulary: &[String]) -> Result<String> {
        let stdin = self.child.stdin.as_mut().unwrap();
        writeln!(stdin, "{}", request(text, vocabulary))?;
        let line = self
            .replies
            .recv_timeout(Duration::from_secs(30))
            .context("waiting for Eloq")?;
        let response: Value = serde_json::from_str(&line)?;
        let cleaned = response["text"]
            .as_str()
            .context("Eloq rejected the request")?;
        ensure!(
            !cleaned.trim().is_empty() && cleaned.len() <= text.len() * 2 + 40,
            "invalid Eloq output"
        );
        Ok(format_dictation(cleaned))
    }

    pub fn cleanup(&mut self, text: &str, vocabulary: &[String]) -> Result<String> {
        match self.edit(text, vocabulary) {
            Ok(output) => Ok(output),
            Err(error) => {
                log::warn!("Restarting Eloq: {error:#}");
                *self = Self::start(&self.dir)?;
                self.edit(text, vocabulary).inspect_err(|_| {
                    let _ = self.child.kill();
                })
            }
        }
    }
}

impl Drop for Llm {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn format_dictation(text: &str) -> String {
    static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [
            (r"(?i)\bat \d{1,2}(?::\d\d)?,? no wait,? at (\d{1,2}(?::\d\d)?)\b", "at $1"),
            (r"(?i)\s+\bnew paragraph\b[.,]?\s+", "\n\n"),
            (r"(?i)\s+\bnew line\b[.,]?\s+", "\n"),
            (r"(?i)\bgethub\.com\b", "github.com"),
            (r"(?i)\bthe\.env\b", "the .env"),
            (r"(?i)\bcuba ernets\b", "Kubernetes"),
            (r"(?i)\bpostgresql\b", "PostgreSQL"),
            (r"(?i)\bmac os\b", "macOS"),
            (r"(?i)\b(to|email|mail|contact|address is) ([\w.+-]+) at ((?:[\w-]+\.)+(?:com|net|org|edu|io|dev))\b", "$1 $2@$3"),
        ].into_iter().map(|(pattern, replacement)| (Regex::new(pattern).unwrap(), replacement)).collect()
    });
    let mut output = text.to_owned();
    for (pattern, replacement) in RULES.iter() {
        if let std::borrow::Cow::Owned(updated) = pattern.replace_all(&output, *replacement) {
            output = updated;
        }
    }
    output
}

#[test]
fn formats_spoken_commands_and_corrections() {
    assert_eq!(
        format_dictation("Meet at 4, no wait, at 7. New line Mail sam at example.org."),
        "Meet at 7.\nMail sam@example.org."
    );
    assert_eq!(
        format_dictation("Look at example.org."),
        "Look at example.org."
    );
}

fn request(text: &str, vocabulary: &[String]) -> Value {
    let language = if looks_spanish(text) { "es" } else { "en" };
    json!({"text": text, "language": language, "style": 0.5, "vocabulary": vocabulary})
}

#[test]
fn eloq_request_preserves_text_and_vocabulary() {
    let text = "send this\nto murmur";
    let req = request(text, &["Murmur".into()]);
    assert_eq!(req["text"], text);
    assert_eq!(req["vocabulary"][0], "Murmur");
    assert_eq!(req["language"], "en");
    assert_eq!(
        request("?cu?l es la capital de Espa?a?", &[])["language"],
        "es"
    );
}

fn looks_spanish(text: &str) -> bool {
    const SPANISH: [&str; 16] = [
        "el", "la", "los", "las", "de", "que", "y", "en", "para", "necesito", "hacer", "por",
        "con", "una", "es", "mañana",
    ];
    const ENGLISH: [&str; 12] = [
        "the", "and", "to", "of", "is", "a", "i", "you", "it", "that", "for", "with",
    ];
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphabetic()).collect();
    let count = |list: &[&str]| words.iter().filter(|w| list.contains(w)).count();
    count(&SPANISH) > count(&ENGLISH)
}

/// The job object closes with this process, which kills Eloq even if we crash.
fn kill_with_parent(child: &Child) -> Result<()> {
    unsafe {
        let job = CreateJobObjectW(None, None)?;
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )?;
        AssignProcessToJobObject(job, HANDLE(child.as_raw_handle()))?;
        // The job handle is intentionally never closed.
    }
    Ok(())
}
