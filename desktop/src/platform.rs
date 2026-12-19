//! Windows services stay on one thread because tray icons and hotkeys own message windows.
use crate::i18n::{self, Lang, Text};
use anyhow::{Result, anyhow};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::HotKey};
use std::{
    hash::{Hash, Hasher},
    ptr,
    sync::mpsc::{self, Sender},
    time::Duration,
};
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE},
    System::{
        LibraryLoader::GetModuleHandleW,
        Threading::{CreateMutexW, GetCurrentThreadId},
    },
    UI::WindowsAndMessaging::*,
};

pub fn set_window_icon(window: &rune::WindowHandle) {
    if let Err(error) = window.with_raw_handle(|handle| {
        let rune::raw_window_handle::RawWindowHandle::Win32(win) = handle.as_raw() else {
            return;
        };
        // winresource embeds the application icon as resource 1. Windows owns shared icons.
        unsafe {
            let module = GetModuleHandleW(ptr::null());
            for (kind, size) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
                let pixels = GetSystemMetrics(size);
                let icon = LoadImageW(module, 1 as *const u16, IMAGE_ICON, pixels, pixels, LR_SHARED);
                if !icon.is_null() {
                    SendMessageW(win.hwnd.get() as _, WM_SETICON, kind as _, icon as _);
                }
            }
        }
    }) {
        log::warn!("Cannot access Settings window: {error}");
    }
}

pub enum Event {
    Show,
    Quit,
    Cleanup(bool),
    Hotkey(bool),
    Escape,
}

enum Command {
    Hotkey(String, Sender<Result<()>>),
    Capture(bool, Sender<Result<()>>),
    Escape(bool),
    Cleanup(bool),
    Language(Lang),
    Stop,
}

pub struct Platform {
    commands: Sender<Command>,
    thread_id: u32,
    startup_error: Option<String>,
}

impl Platform {
    pub fn startup_error(&self) -> Option<&str> {
        self.startup_error.as_deref()
    }
    fn send(&self, command: Command) -> Result<()> {
        self.commands.send(command)?;
        if unsafe { PostThreadMessageW(self.thread_id, WAKE, 0, 0) } == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(())
    }
    pub fn set_hotkey(&self, value: &str) -> Result<()> {
        let (tx, rx) = mpsc::channel();
        self.send(Command::Hotkey(value.into(), tx))?;
        rx.recv()?
    }
    pub fn capture(&self, active: bool) -> Result<()> {
        let (tx, rx) = mpsc::channel();
        self.send(Command::Capture(active, tx))?;
        rx.recv()?
    }
    pub fn escape(&self, active: bool) {
        let _ = self.send(Command::Escape(active));
    }
    pub fn cleanup(&self, active: bool) {
        let _ = self.send(Command::Cleanup(active));
    }
    pub fn language(&self, lang: Lang) {
        let _ = self.send(Command::Language(lang));
    }
}
impl Drop for Platform {
    fn drop(&mut self) {
        let _ = self.send(Command::Stop);
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}
struct Instance(HANDLE);
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
struct Window(windows_sys::Win32::Foundation::HWND);
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}
const SHOW: u32 = WM_APP + 1;
const QUIT: u32 = WM_APP + 2;
const WAKE: u32 = WM_APP + 3;

pub fn start(
    hotkey: &str,
    cleanup: bool,
    language: Lang,
    events: impl Fn(Event) + Send + Sync + 'static,
) -> Result<Option<Platform>> {
    let (commands, inbox) = mpsc::channel();
    let (ready, result) = mpsc::channel();
    let hotkey = hotkey.to_owned();
    std::thread::Builder::new()
        .name("desktop".into())
        .spawn(move || {
            let initialized = (|| -> Result<_> {
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                crate::settings::test_dir()
                    .map(|path| path.to_string_lossy().to_lowercase())
                    .hash(&mut hasher);
                let name = wide(&format!("Murmur.Desktop.{:x}", hasher.finish()));
                let quit = std::env::args().any(|arg| arg == "--quit");
                let mutex = unsafe { CreateMutexW(ptr::null(), 0, name.as_ptr()) };
                if mutex.is_null() {
                    return Err(std::io::Error::last_os_error().into());
                }
                let exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
                let instance = Instance(mutex);
                if exists {
                    for _ in 0..200 {
                        let window = unsafe { FindWindowW(name.as_ptr(), ptr::null()) };
                        if !window.is_null() {
                            unsafe {
                                PostMessageW(window, if quit { QUIT } else { SHOW }, 0, 0);
                            }
                            return Ok(None);
                        }
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    return Err(anyhow!("The running Murmur instance did not respond"));
                }
                if quit {
                    return Ok(None);
                }
                let module = unsafe { GetModuleHandleW(ptr::null()) };
                let class = WNDCLASSW {
                    lpfnWndProc: Some(DefWindowProcW),
                    hInstance: module,
                    lpszClassName: name.as_ptr(),
                    ..unsafe { std::mem::zeroed() }
                };
                unsafe {
                    RegisterClassW(&class);
                }
                let window = Window(unsafe {
                    CreateWindowExW(
                        WS_EX_TOOLWINDOW,
                        name.as_ptr(),
                        name.as_ptr(),
                        0,
                        0,
                        0,
                        0,
                        0,
                        ptr::null_mut(),
                        ptr::null_mut(),
                        module,
                        ptr::null(),
                    )
                });
                if window.0.is_null() {
                    return Err(std::io::Error::last_os_error().into());
                }
                let manager = GlobalHotKeyManager::new()?;
                let (hotkey, hotkey_registered, startup_error) = match hotkey.parse::<HotKey>() {
                    Ok(key) => match manager.register(key) {
                        Ok(()) => {
                            log::info!("Hotkey {hotkey} registered");
                            (Some(key), true, None)
                        }
                        Err(error) => (
                            Some(key),
                            false,
                            Some(i18n::could_not_register_hotkey(
                                language,
                                &hotkey,
                                &error.to_string(),
                            )),
                        ),
                    },
                    Err(error) => (
                        None,
                        false,
                        Some(i18n::invalid_hotkey(
                            language,
                            &hotkey,
                            &error.to_string(),
                        )),
                    ),
                };
                let menu = Menu::new();
                let show = MenuItem::new(i18n::t(language, Text::TraySettings), true, None);
                let cleanup_item = CheckMenuItem::new(
                    i18n::t(language, Text::TrayCleanup),
                    true,
                    cleanup,
                    None,
                );
                let quit_item = MenuItem::new(i18n::t(language, Text::TrayQuit), true, None);
                menu.append_items(&[&show, &cleanup_item, &quit_item])?;
                let image =
                    image::load_from_memory(include_bytes!("../icons/32x32.png"))?.into_rgba8();
                let (width, height) = image.dimensions();
                let icon = Icon::from_rgba(image.into_raw(), width, height)?;
                let tray = TrayIconBuilder::new()
                    .with_icon(icon)
                    .with_tooltip("Murmur")
                    .with_menu(Box::new(menu))
                    .with_menu_on_left_click(false)
                    .build()?;
                Ok(Some((
                    instance,
                    window,
                    manager,
                    hotkey,
                    hotkey_registered,
                    startup_error,
                    tray,
                    show,
                    cleanup_item,
                    quit_item,
                )))
            })();
            let resources = match initialized {
                Ok(Some(resources)) => resources,
                Ok(None) => {
                    let _ = ready.send(Ok(None));
                    return;
                }
                Err(error) => {
                    let _ = ready.send(Err(error));
                    return;
                }
            };
            let (
                _instance,
                window,
                manager,
                mut hotkey,
                mut hotkey_registered,
                startup_error,
                _tray,
                show,
                cleanup_item,
                quit_item,
            ) = resources;
            let mut language = language;
            let thread_id = unsafe { GetCurrentThreadId() };
            let (hotkey_events, hotkey_inbox) = mpsc::channel();
            GlobalHotKeyEvent::set_event_handler(Some(move |event| {
                if hotkey_events.send(event).is_ok() {
                    unsafe {
                        PostThreadMessageW(thread_id, WAKE, 0, 0);
                    }
                }
            }));
            if let Some(error) = &startup_error {
                log::error!("{error}");
            }
            let _ = ready.send(Ok(Some((thread_id, startup_error))));
            let escape: HotKey = "Escape".parse().unwrap();
            let mut escape_active = false;
            let mut escape_registered = false;
            let mut escape_down = false;
            let mut capturing = false;
            loop {
                let mut message: MSG = unsafe { std::mem::zeroed() };
                while unsafe { PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
                    if message.hwnd == window.0 && message.message == SHOW {
                        events(Event::Show);
                    } else if message.hwnd == window.0 && message.message == QUIT {
                        events(Event::Quit);
                    } else {
                        unsafe {
                            TranslateMessage(&message);
                            DispatchMessageW(&message);
                        }
                    }
                }
                if escape_active && !escape_registered {
                    let down = unsafe {
                        windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x1b)
                    } < 0;
                    if down && !escape_down {
                        events(Event::Escape);
                    }
                    escape_down = down;
                }
                while let Ok(event) = hotkey_inbox.try_recv() {
                    if hotkey_registered && hotkey.is_some_and(|key| event.id == key.id()) {
                        log::debug!("Hotkey {:?}", event.state);
                        events(Event::Hotkey(event.state == HotKeyState::Pressed));
                    } else if escape_active
                        && event.id == escape.id()
                        && event.state == HotKeyState::Pressed
                    {
                        events(Event::Escape);
                    }
                }
                while let Ok(event) = MenuEvent::receiver().try_recv() {
                    if event.id == *show.id() {
                        events(Event::Show);
                    } else if event.id == *quit_item.id() {
                        events(Event::Quit);
                    } else if event.id == *cleanup_item.id() {
                        events(Event::Cleanup(cleanup_item.is_checked()));
                    }
                }
                while let Ok(event) = TrayIconEvent::receiver().try_recv() {
                    if matches!(
                        event,
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        }
                    ) {
                        events(Event::Show);
                    }
                }
                match inbox.try_recv() {
                    Ok(Command::Stop) | Err(mpsc::TryRecvError::Disconnected) => break,
                    Err(mpsc::TryRecvError::Empty) => {
                        let timeout = if escape_active && !escape_registered {
                            10
                        } else {
                            u32::MAX
                        };
                        unsafe {
                            MsgWaitForMultipleObjectsEx(
                                0,
                                ptr::null(),
                                timeout,
                                QS_ALLINPUT,
                                MWMO_INPUTAVAILABLE,
                            );
                        }
                    }
                    Ok(Command::Cleanup(active)) => cleanup_item.set_checked(active),
                    Ok(Command::Language(next)) => {
                        language = next;
                        show.set_text(i18n::t(next, Text::TraySettings));
                        cleanup_item.set_text(i18n::t(next, Text::TrayCleanup));
                        quit_item.set_text(i18n::t(next, Text::TrayQuit));
                    }
                    Ok(Command::Escape(active)) => {
                        if active != escape_active {
                            if active {
                                escape_registered = manager.register(escape).is_ok();
                                escape_down = false;
                                if !escape_registered {
                                    log::info!("Escape is in use; checking it while recording");
                                }
                            } else if escape_registered {
                                let _ = manager.unregister(escape);
                                escape_registered = false;
                            }
                            escape_active = active;
                        }
                    }
                    Ok(Command::Capture(active, reply)) => {
                        let result = (|| -> Result<()> {
                            if active == capturing {
                                return Ok(());
                            }
                            if active {
                                if hotkey_registered {
                                    manager.unregister(hotkey.unwrap())?;
                                }
                                hotkey_registered = false;
                            } else {
                                let key = hotkey.ok_or_else(|| {
                                    anyhow!(i18n::t(language, Text::ChooseValidShortcut))
                                })?;
                                manager.register(key)?;
                                hotkey_registered = true;
                            }
                            Ok(())
                        })();
                        capturing = active && result.is_ok();
                        let _ = reply.send(result);
                    }
                    Ok(Command::Hotkey(value, reply)) => {
                        let result = (|| -> Result<()> {
                            let next: HotKey = value.parse()?;
                            if Some(next) == hotkey && hotkey_registered {
                                return Ok(());
                            }
                            manager.register(next)?;
                            if hotkey_registered {
                                if let Err(error) = manager.unregister(hotkey.unwrap()) {
                                    let _ = manager.unregister(next);
                                    return Err(error.into());
                                }
                            }
                            hotkey_registered = true;
                            capturing = false;
                            hotkey = Some(next);
                            Ok(())
                        })();
                        let _ = reply.send(result);
                    }
                }
            }
            if hotkey_registered {
                let _ = manager.unregister(hotkey.unwrap());
            }
            if escape_registered {
                let _ = manager.unregister(escape);
            }
        })?;
    Ok(result.recv()??.map(|(thread_id, startup_error)| Platform {
        commands,
        thread_id,
        startup_error,
    }))
}

pub fn autostart(enabled: bool) -> Result<()> {
    if crate::settings::test_dir().is_some() {
        return Ok(());
    }
    use winreg::{
        RegKey,
        enums::{HKEY_CURRENT_USER, KEY_SET_VALUE},
    };
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        KEY_SET_VALUE,
    )?;
    if enabled {
        key.set_value(
            "Murmur",
            &format!("\"{}\"", std::env::current_exe()?.display()),
        )?;
    } else if let Err(error) = key.delete_value("Murmur") {
        if error.kind() != std::io::ErrorKind::NotFound {
            return Err(error.into());
        }
    }
    Ok(())
}
