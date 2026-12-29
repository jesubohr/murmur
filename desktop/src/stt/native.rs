use anyhow::{Context, Result, anyhow, bail, ensure};
use libloading::Library;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    path::{Path, PathBuf},
    ptr,
};

const RUNTIME_DIR: &str = "transcribe-native-windows-x86_64-cpu-vulkan";

#[repr(C)]
struct LoadParams {
    size: u64,
    backend: i32,
    device: *mut c_void,
    no_mmap: bool,
    metadata_only: bool,
}

#[repr(C)]
struct Capabilities {
    size: usize,
    sample_rate: u32,
    language_count: u32,
    languages: *const *const c_char,
    flags: u64,
    reserved: [u64; 3],
}

/// Matches the runtime ABI. Only `language` is set after initialization.
#[repr(C)]
struct RunParams {
    size: usize,
    task: u32,
    flag: u32,
    field16: *const c_void,
    field24: *const c_void,
    language: *const c_char,
    field40: *const c_void,
    field48: *const c_void,
    field56: *const c_void,
    max_tokens: i32,
    field68: i32,
    field72: u64,
    field80: *const c_void,
    field88: u64,
    field96: *const c_void,
    field104: u64,
}

type Init = unsafe extern "C" fn(*const c_char) -> i32;
type ParamsInit = unsafe extern "C" fn(*mut LoadParams);
type RunParamsInit = unsafe extern "C" fn(*mut RunParams);
type CapabilitiesInit = unsafe extern "C" fn(*mut Capabilities);
type ModelCapabilities = unsafe extern "C" fn(*const c_void, *mut Capabilities);
type Open =
    unsafe extern "C" fn(*const c_char, *const LoadParams, *const c_void, *mut *mut c_void) -> i32;
type Run = unsafe extern "C" fn(*mut c_void, *const f32, i32, *const c_void) -> i32;
type Text = unsafe extern "C" fn(*const c_void) -> *const c_char;
type Close = unsafe extern "C" fn(*mut c_void);
type Status = unsafe extern "C" fn(i32) -> *const c_char;

struct Api {
    _library: Library,
    init: Init,
    params_init: ParamsInit,
    open: Open,
    run: Run,
    text: Text,
    close: Close,
    status: Status,
    get_model: unsafe extern "C" fn(*const c_void) -> *const c_void,
    backend: Text,
    run_params_init: RunParamsInit,
    capabilities_init: CapabilitiesInit,
    get_capabilities: ModelCapabilities,
}

impl Api {
    unsafe fn load(path: &Path) -> Result<Self> {
        unsafe {
            // Search for dependencies beside this DLL, not in the process working directory.
            let library: Library =
                libloading::os::windows::Library::load_with_flags(path, 0x00000100 | 0x00001000)?
                    .into();
            let init = *library.get(b"transcribe_init_backends\0")?;
            let params_init = *library.get(b"transcribe_model_load_params_init\0")?;
            let open = *library.get(b"transcribe_open\0")?;
            let run = *library.get(b"transcribe_run\0")?;
            let text = *library.get(b"transcribe_full_text\0")?;
            let close = *library.get(b"transcribe_session_free\0")?;
            let status = *library.get(b"transcribe_status_string\0")?;
            let get_model = *library.get(b"transcribe_get_model\0")?;
            let backend = *library.get(b"transcribe_model_backend\0")?;
            let run_params_init = *library.get(b"transcribe_run_params_init\0")?;
            let capabilities_init = *library.get(b"transcribe_capabilities_init\0")?;
            let get_capabilities = *library.get(b"transcribe_model_get_capabilities\0")?;
            let version: unsafe extern "C" fn() -> *const c_char =
                *library.get(b"transcribe_version\0")?;
            ensure!(
                c_text(version())? == "0.6.0",
                "unsupported transcribe runtime version"
            );
            Ok(Self {
                _library: library,
                init,
                params_init,
                open,
                run,
                text,
                close,
                status,
                get_model,
                backend,
                run_params_init,
                capabilities_init,
                get_capabilities,
            })
        }
    }

    fn check(&self, status: i32, operation: &str) -> Result<()> {
        if status != 0 {
            let message = unsafe { c_text((self.status)(status)) }.unwrap_or("unknown error");
            bail!("{operation}: {message} ({status})");
        }
        Ok(())
    }
}

unsafe fn c_text<'a>(value: *const c_char) -> Result<&'a str> {
    ensure!(!value.is_null(), "native runtime returned a null string");
    unsafe { CStr::from_ptr(value) }
        .to_str()
        .context("native runtime returned invalid UTF-8")
}

fn runtime_dir() -> Result<PathBuf> {
    let installed = std::env::current_exe()?
        .parent()
        .ok_or_else(|| anyhow!("missing executable directory"))?
        .join("transcribe")
        .join(RUNTIME_DIR);
    if installed.join("transcribe.dll").exists() {
        return Ok(installed);
    }
    Ok(Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("resources/transcribe")
        .join(RUNTIME_DIR))
}

pub struct Native {
    api: &'static Api,
    session: *mut c_void,
    languages: Vec<String>,
    pub device_label: String,
}

// Sessions move between threads but never run concurrently.
unsafe impl Send for Native {}

impl Native {
    pub fn load(path: &Path, device: &str) -> Result<Self> {
        let dir = runtime_dir()?;
        validate_contract(
            &std::fs::read(dir.join("contract.json")).context("reading speech runtime contract")?,
        )?;
        static API: std::sync::OnceLock<std::result::Result<Api, String>> =
            std::sync::OnceLock::new();
        let api = API
            .get_or_init(|| {
                let load = || -> Result<Api> {
                    let api = unsafe { Api::load(&dir.join("transcribe.dll")) }
                        .context("loading speech runtime")?;
                    let dir_utf8 = CString::new(
                        dir.to_str()
                            .ok_or_else(|| anyhow!("speech runtime path is not UTF-8"))?,
                    )?;
                    api.check(
                        unsafe { (api.init)(dir_utf8.as_ptr()) },
                        "initializing speech runtime",
                    )?;
                    Ok(api)
                };
                load().map_err(|e| format!("{e:#}"))
            })
            .as_ref()
            .map_err(|e| anyhow!("{e}"))?;
        let path_utf8 = CString::new(
            path.to_str()
                .ok_or_else(|| anyhow!("model path is not UTF-8"))?,
        )?;
        let mut params = std::mem::MaybeUninit::<LoadParams>::uninit();
        unsafe { (api.params_init)(params.as_mut_ptr()) };
        let mut params = unsafe { params.assume_init() };
        params.backend = if device == "gpu" { 0 } else { 1 };
        let mut session = ptr::null_mut();
        api.check(
            unsafe { (api.open)(path_utf8.as_ptr(), &params, ptr::null(), &mut session) },
            "loading speech model",
        )?;
        ensure!(!session.is_null(), "speech runtime returned a null session");
        let backend =
            unsafe { c_text((api.backend)((api.get_model)(session))) }.unwrap_or("unknown");
        let device_label = if backend.eq_ignore_ascii_case("cpu") {
            "CPU".to_owned()
        } else {
            backend.to_owned()
        };
        let languages = model_languages(api, session);
        Ok(Self {
            api,
            session,
            languages,
            device_label,
        })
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
        if let Some(code) = language
            && !self.languages.iter().any(|supported| supported == code)
        {
            log::warn!("Speech language {code} is not supported by this model, using Auto");
        }
        let language = pick_language(&self.languages, language)
            .and_then(|code| CString::new(code).ok());
        let mut params = std::mem::MaybeUninit::<RunParams>::uninit();
        unsafe { (self.api.run_params_init)(params.as_mut_ptr()) };
        let mut params = unsafe { params.assume_init() };
        params.language = language.as_ref().map_or(ptr::null(), |code| code.as_ptr());
        let mut texts = Vec::new();
        let mut rest = samples;
        while !rest.is_empty() {
            let end = if rest.len() <= 320_000 {
                rest.len()
            } else {
                split_point(rest)
            };
            let (chunk, tail) = rest.split_at(end);
            self.api.check(
                unsafe {
                    (self.api.run)(
                        self.session,
                        chunk.as_ptr(),
                        chunk.len() as i32,
                        &params as *const RunParams as *const c_void,
                    )
                },
                "transcribing audio",
            )?;
            let text = unsafe { c_text((self.api.text)(self.session))? }.trim();
            if !text.is_empty() {
                texts.push(text.to_owned());
            }
            rest = tail;
            on_progress((samples.len() - rest.len()) as f32 / samples.len() as f32)?;
        }
        Ok(texts.join(" "))
    }
}

fn pick_language<'a>(supported: &[String], requested: Option<&'a str>) -> Option<&'a str> {
    requested.filter(|code| supported.iter().any(|language| language == code))
}

fn model_languages(api: &Api, session: *mut c_void) -> Vec<String> {
    let mut capabilities = std::mem::MaybeUninit::<Capabilities>::uninit();
    unsafe {
        (api.capabilities_init)(capabilities.as_mut_ptr());
        (api.get_capabilities)(
            (api.get_model)(session),
            capabilities.as_mut_ptr(),
        );
        let capabilities = capabilities.assume_init();
        if capabilities.languages.is_null()
            || capabilities.language_count == 0
            || capabilities.language_count > 1000
        {
            return vec![];
        }
        (0..capabilities.language_count as usize)
            .filter_map(|index| {
                let value = *capabilities.languages.add(index);
                if value.is_null() {
                    None
                } else {
                    c_text(value).ok().map(str::to_owned)
                }
            })
            .collect()
    }
}

impl Drop for Native {
    fn drop(&mut self) {
        unsafe { (self.api.close)(self.session) }
    }
}

pub(super) fn split_point(samples: &[f32]) -> usize {
    (288_000..320_000 - 800)
        .step_by(800)
        .min_by(|&a, &b| {
            let energy = |start| {
                samples[start..start + 800]
                    .iter()
                    .map(|s| s * s)
                    .sum::<f32>()
            };
            energy(a).total_cmp(&energy(b))
        })
        .unwrap_or(288_000)
        + 400
}

#[test]
fn split_selects_quiet_audio_near_limit() {
    let mut samples = vec![1.0; 350_000];
    samples[300_000..300_800].fill(0.0);
    assert_eq!(split_point(&samples), 300_400);
}

#[test]
fn language_hint_is_used_only_when_the_model_lists_it() {
    let supported = ["en".to_string(), "es".to_string()];
    assert_eq!(pick_language(&supported, Some("es")), Some("es"));
    assert_eq!(pick_language(&supported, Some("zz")), None);
    assert_eq!(pick_language(&supported, None), None);
    assert_eq!(pick_language(&[], Some("en")), None);
}

#[test]
fn runtime_structs_match_the_abi() {
    assert_eq!(std::mem::size_of::<RunParams>(), 112);
    assert_eq!(std::mem::offset_of!(RunParams, language), 32);
    assert_eq!(std::mem::size_of::<Capabilities>(), 56);
    assert_eq!(std::mem::offset_of!(Capabilities, language_count), 12);
    assert_eq!(std::mem::offset_of!(Capabilities, languages), 16);
}

fn validate_contract(bytes: &[u8]) -> Result<()> {
    let contract: serde_json::Value =
        serde_json::from_slice(bytes).context("invalid speech runtime contract")?;
    ensure!(
        contract["version"] == "0.6.0" && contract["header_hash"] == "bbf5386cbd965136",
        "incompatible speech runtime contract"
    );
    Ok(())
}

#[test]
fn runtime_contract_rejects_mismatched_or_invalid_packages() {
    assert!(
        validate_contract(br#"{ "version": "0.6.0", "header_hash": "bbf5386cbd965136" }"#).is_ok()
    );
    assert!(
        validate_contract(br#"{ "version": "0.5.0", "header_hash": "bbf5386cbd965136" }"#).is_err()
    );
    assert!(validate_contract(br#"{ "version": "0.6.0", "header_hash": "wrong" }"#).is_err());
    assert!(validate_contract(b"not json").is_err());
}
