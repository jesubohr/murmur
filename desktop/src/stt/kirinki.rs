use anyhow::{Context, Result, anyhow, ensure};
use libloading::Library;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    path::Path,
    ptr,
};

#[repr(C)]
struct Options {
    struct_size: u32,
    language: i32,
    mode: i32,
    lid_callback: Option<unsafe extern "C" fn(*const c_char, *mut c_void) -> i32>,
    lid_user_data: *mut c_void,
    return_token_ids: u32,
}

#[repr(C)]
#[derive(Default)]
struct Transcription {
    text: *mut c_char,
    raw_text: *mut c_char,
    language: i32,
    mode: i32,
    audio_duration_sec: f64,
    timings: [f64; 6],
    num_chunks: i32,
    token_ids: *mut i32,
    num_token_ids: usize,
}

type Open = unsafe extern "C" fn(*const c_char, *const c_void, *mut *mut c_void) -> i32;
type Destroy = unsafe extern "C" fn(*mut c_void);
type Transcribe =
    unsafe extern "C" fn(*mut c_void, *const f32, usize, *const Options, *mut Transcription) -> i32;
type GpuRun = unsafe extern "C" fn(
    *mut c_void,
    *mut c_void,
    *const f32,
    usize,
    *const Options,
    *mut Transcription,
) -> i32;
type FreeResult = unsafe extern "C" fn(*mut Transcription);
type LastError = unsafe extern "C" fn() -> *const c_char;

pub struct Kirinki {
    _library: Library,
    handle: *mut c_void,
    gpu: *mut c_void,
    gpu_run: GpuRun,
    gpu_destroy: Destroy,
    destroy: Destroy,
    transcribe: Transcribe,
    free_result: FreeResult,
    last_error: LastError,
    languages: Vec<String>,
}

// Murmur moves the handle between threads and holds a mutex during inference.
unsafe impl Send for Kirinki {}

impl Kirinki {
    pub fn load(path: &Path, use_gpu: bool) -> Result<Self> {
        let installed = std::env::current_exe()?
            .parent()
            .ok_or_else(|| anyhow!("missing executable directory"))?
            .join("kirinki/kirinki.dll");
        let library_path = if installed.is_file() {
            installed
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/kirinki/kirinki.dll")
        };
        unsafe {
            let library: Library = libloading::os::windows::Library::load_with_flags(
                &library_path,
                0x00000100 | 0x00001000,
            )
            .context("loading Kirinki runtime; run tools/fetch_binaries.ps1")?
            .into();
            let version =
                *library.get::<unsafe extern "C" fn() -> *const c_char>(b"kirinki_version\0")?;
            ensure!(
                read_text(version())? == "1.0.0",
                "unsupported Kirinki runtime version"
            );
            let create =
                *library.get::<unsafe extern "C" fn() -> *mut c_void>(b"murmur_gpu_create")?;
            let gpu_run = *library.get::<GpuRun>(b"murmur_gpu_run")?;
            let gpu_destroy = *library.get::<Destroy>(b"murmur_gpu_destroy")?;
            let open = *library.get::<Open>(b"kirinki_global_open\0")?;
            let destroy = *library.get::<Destroy>(b"kirinki_global_destroy\0")?;
            let transcribe = *library.get::<Transcribe>(b"kirinki_global_transcribe_f32\0")?;
            let free_result = *library.get::<FreeResult>(b"kirinki_result_free\0")?;
            let last_error = *library.get::<LastError>(b"kirinki_last_error\0")?;
            let path = CString::new(path.to_str().context("Kirinki model path is not UTF-8")?)?;
            let mut handle = ptr::null_mut();
            let status = open(path.as_ptr(), ptr::null(), &mut handle);
            if status != 0 {
                if !handle.is_null() {
                    destroy(handle);
                }
                return Err(anyhow!(
                    "loading Kirinki model: {} ({status})",
                    read_text(last_error()).unwrap_or("unknown error")
                ));
            }
            ensure!(!handle.is_null(), "Kirinki returned a null model handle");
            Ok(Self {
                _library: library,
                handle,
                gpu: if use_gpu { create() } else { ptr::null_mut() },
                gpu_run,
                gpu_destroy,
                destroy,
                transcribe,
                free_result,
                last_error,
                languages: crate::models::KIRINKI_LANGUAGES
                    .iter()
                    .map(|code| (*code).into())
                    .collect(),
            })
        }
    }

    pub fn uses_gpu(&self) -> bool {
        !self.gpu.is_null()
    }

    pub fn supported_languages(&self) -> &[String] {
        &self.languages
    }

    pub fn warm_up(&mut self) -> Result<()> {
        self.transcribe(&[0.0; 32000], None, |_| Ok(())).map(|_| ())
    }

    pub fn transcribe(
        &mut self,
        samples: &[f32],
        language: Option<&str>,
        mut on_progress: impl FnMut(f32) -> Result<()>,
    ) -> Result<String> {
        if samples.is_empty() {
            return Ok(String::new());
        }
        let options = Options {
            struct_size: std::mem::size_of::<Options>() as u32,
            language: language_id(language),
            // Keep raw dictation intact; Murmur applies the user's cleanup choice later.
            mode: 1,
            lid_callback: None,
            lid_user_data: ptr::null_mut(),
            return_token_ids: 0,
        };
        let mut texts = Vec::new();
        let mut rest = samples;
        on_progress(0.0)?;
        while !rest.is_empty() {
            let end = if rest.len() <= 320_000 {
                rest.len()
            } else {
                super::native::split_point(rest)
            };
            let (chunk, tail) = rest.split_at(end);
            let mut result = Transcription::default();
            let status = unsafe {
                if self.uses_gpu() {
                    (self.gpu_run)(
                        self.gpu,
                        self.handle,
                        chunk.as_ptr(),
                        chunk.len(),
                        &options,
                        &mut result,
                    )
                } else {
                    (self.transcribe)(
                        self.handle,
                        chunk.as_ptr(),
                        chunk.len(),
                        &options,
                        &mut result,
                    )
                }
            };
            if status == -1 {
                unsafe {
                    (self.free_result)(&mut result);
                    (self.gpu_destroy)(self.gpu);
                }
                self.gpu = ptr::null_mut();
                log::warn!("Kirinki GPU failed, retrying on CPU");
                continue;
            }
            let text = if status == 0 {
                unsafe { read_text(result.text) }.map(|text| text.trim().to_owned())
            } else {
                Err(anyhow!(
                    "Kirinki transcription: {} ({status})",
                    unsafe { read_text((self.last_error)()) }.unwrap_or("unknown error")
                ))
            };
            unsafe {
                (self.free_result)(&mut result);
            }
            let text = text?;
            if !text.is_empty() {
                texts.push(text);
            }
            rest = tail;
            on_progress((samples.len() - rest.len()) as f32 / samples.len() as f32)?;
        }
        Ok(texts.join(if matches!(language, Some("zh" | "ja")) {
            ""
        } else {
            " "
        }))
    }
}

fn language_id(code: Option<&str>) -> i32 {
    code.and_then(|code| {
        crate::models::KIRINKI_LANGUAGES
            .iter()
            .position(|supported| *supported == code)
    })
    .map_or(0, |index| index as i32 + 1)
}

unsafe fn read_text<'a>(text: *const c_char) -> Result<&'a str> {
    ensure!(!text.is_null(), "Kirinki returned a null string");
    unsafe { CStr::from_ptr(text) }
        .to_str()
        .context("Kirinki returned invalid UTF-8")
}

impl Drop for Kirinki {
    fn drop(&mut self) {
        unsafe {
            (self.gpu_destroy)(self.gpu);
            (self.destroy)(self.handle);
        }
    }
}

#[test]
fn language_hints_follow_the_core12_abi_and_unknown_uses_auto() {
    for (code, id) in [("en", 1), ("es", 2), ("zh", 8), ("vi", 12)] {
        assert_eq!(language_id(Some(code)), id);
    }
    for code in [None, Some("auto"), Some("nl"), Some("el")] {
        assert_eq!(language_id(code), 0);
    }
}

#[test]
fn structs_match_the_kirinki_x64_abi() {
    assert_eq!(std::mem::size_of::<Options>(), 40);
    assert_eq!(std::mem::offset_of!(Options, lid_callback), 16);
    assert_eq!(std::mem::size_of::<Transcription>(), 104);
    assert_eq!(std::mem::offset_of!(Transcription, token_ids), 88);
}

#[test]
#[ignore = "downloads the 133 MB Kirinki bundle and runs CPU recognition"]
fn kirinki_global_recognizes_a_question_and_honors_cancellation() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut file = crate::models::SpeechModel::KirinkiGlobal.file().unwrap();
    file.path = root.join("target/verification/kirinki-model/kirinki-global-v1.kbin");
    let path = file.path.clone();
    if !file.installed() {
        crate::models::download(vec![file], |_, _, _| {})?;
    }
    let mut model = Kirinki::load(&path, false)?;
    assert_eq!(model.supported_languages().len(), 12);
    model.warm_up()?;
    let samples = crate::audio::read_file(&root.join("../tests/audio/04_question.wav"))?;
    let text = model.transcribe(&samples, Some("en"), |_| Ok(()))?;
    println!("Kirinki question: {text}");
    assert!(text.to_lowercase().contains("capital of france"));
    let cancelled = model.transcribe(&samples, None, |_| Err(anyhow!("cancelled")));
    assert_eq!(cancelled.unwrap_err().to_string(), "cancelled");
    assert_eq!(model.transcribe(&[], None, |_| Ok(()))?, "");
    Ok(())
}
