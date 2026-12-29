//! Interface language: the saved choice, the Windows UI language, and UI text.
//!
//! This is separate from the speech language in `language`: the interface
//! language changes Murmur's own words, not the language it transcribes.

use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

/// Saved values for the interface language setting.
pub const SYSTEM: &str = "system";
pub const ENGLISH: &str = "en";
pub const SPANISH: &str = "es";

/// A supported interface language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    English,
    Spanish,
}

impl Lang {
    /// The saved choice. An unknown value follows Windows.
    pub fn resolve(preference: &str) -> Lang {
        resolve(preference, Lang::system())
    }

    /// The Windows user UI language. English is the fallback for every
    /// locale that Murmur does not translate yet.
    pub fn system() -> Lang {
        static SYSTEM_LANG: std::sync::OnceLock<Lang> = std::sync::OnceLock::new();
        *SYSTEM_LANG.get_or_init(|| from_language_id(unsafe { GetUserDefaultUILanguage() }))
    }
}

/// The language for a saved choice: an explicit supported language wins,
/// anything else follows the system.
pub fn resolve(preference: &str, system: Lang) -> Lang {
    match preference {
        ENGLISH => Lang::English,
        SPANISH => Lang::Spanish,
        _ => system,
    }
}

/// Maps a Windows LANGID to a supported language. The low 10 bits are the
/// primary language.
fn from_language_id(id: u16) -> Lang {
    const SPANISH_ID: u16 = 0x0A;
    if id & 0x3FF == SPANISH_ID {
        Lang::Spanish
    } else {
        Lang::English
    }
}

macro_rules! texts {
    ($($key:ident => ($en:literal, $es:literal)),* $(,)?) => {
        /// App-owned interface text. Every key has an English and a Spanish value.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Text { $($key),* }

        impl Text {
            /// Every text, for completeness checks.
            #[cfg(test)]
            pub const ALL: &'static [Text] = &[$(Text::$key),*];

            pub fn get(self, lang: Lang) -> &'static str {
                match (self, lang) {
                    $((Text::$key, Lang::English) => $en, (Text::$key, Lang::Spanish) => $es,)*
                }
            }
        }
    };
}

texts! {
    // Navigation and page titles.
    PageGeneral => ("General", "General"),
    PageTranscribe => ("Transcribe", "Transcribir"),
    PageHistory => ("History", "Historial"),
    PageCleanup => ("AI cleanup", "Limpieza con IA"),
    PageDictionary => ("Dictionary", "Diccionario"),
    PageEngine => ("Engine", "Motor"),

    // Common actions and states.
    Cancel => ("Cancel", "Cancelar"),
    Delete => ("Delete", "Eliminar"),
    Download => ("Download", "Descargar"),
    Retry => ("Retry", "Reintentar"),
    Close => ("Close", "Cerrar"),
    Use => ("Use", "Usar"),
    Selected => ("Selected", "Seleccionado"),
    Yes => ("Yes", "Sí"),
    Copy => ("Copy", "Copiar"),
    Undo => ("Undo", "Deshacer"),
    Add => ("Add", "Agregar"),
    Remove => ("Remove", "Quitar"),
    Edit => ("Edit", "Editar"),
    Back => ("Back", "Atrás"),
    Continue => ("Continue", "Continuar"),
    Ready => ("Ready", "Listo"),
    Off => ("Off", "Desactivado"),
    Missing => ("Missing", "Faltante"),
    Error => ("Error", "Error"),
    Loading => ("Loading", "Cargando"),
    Automatic => ("Automatic", "Automático"),
    Auto => ("Auto", "Automático"),
    System => ("System", "Sistema"),
    English => ("English", "English"),
    Spanish => ("Español", "Español"),

    // General settings.
    TextCleanup => ("Text cleanup", "Limpieza de texto"),
    SpeechRecognition => ("Speech recognition", "Reconocimiento de voz"),
    Microphone => ("Microphone", "Micrófono"),
    SystemDefault => ("System default", "Predeterminado"),
    InterfaceLanguage => ("Interface language", "Idioma de la interfaz"),
    InterfaceLanguageHint => (
        "Applies to Murmur's windows and menus. System follows Windows.",
        "Se aplica a las ventanas y menús de Murmur. Sistema sigue el idioma de Windows."
    ),
    SpeechLanguage => ("Speech language", "Idioma del habla"),
    ChooseModel => ("Choose model", "Elegir modelo"),
    DetectsSpokenLanguage => ("Detects the spoken language.", "Detecta el idioma que hablas."),
    EnglishOnlyModel => (
        "This speech model only supports English.",
        "Este modelo de voz solo admite inglés."
    ),
    TranscriptStaysInLanguage => (
        "The transcript stays in the spoken language.",
        "La transcripción queda en el idioma que hablas."
    ),
    ModelDetectsAutomatically => (
        "This speech model detects the language automatically.",
        "Este modelo de voz detecta el idioma automáticamente."
    ),
    AfterDictation => ("After dictation", "Después del dictado"),
    PasteIntoActiveApp => ("Paste into active app", "Pegar en la app activa"),
    CopyToClipboard => ("Copy to clipboard", "Copiar al portapapeles"),
    Shortcut => ("Shortcut", "Atajo"),
    PressShortcut => ("Press a shortcut", "Presiona un atajo"),
    Change => ("Change", "Cambiar"),
    HoldToTalkHint => (
        "Hold to talk, tap for hands-free recording, or press Esc to cancel.",
        "Mantén para hablar, toca para grabar sin manos o presiona Esc para cancelar."
    ),
    RecordingSounds => ("Recording sounds", "Sonidos de grabación"),
    RecordingSoundsHint => (
        "Play a tone when recording starts and stops.",
        "Reproduce un tono cuando la grabación empieza y termina."
    ),
    LaunchAtLogin => ("Launch at login", "Iniciar al iniciar sesión"),
    LaunchAtLoginHint => ("Start Murmur in the background.", "Inicia Murmur en segundo plano."),
    ShortcutNeedsModifier => (
        "Use Ctrl, Alt, Shift or Win with a key, or press a function key.",
        "Usa Ctrl, Alt, Shift o Win con una tecla, o presiona una tecla de función."
    ),
    DownloadSpeechModelInEngine => (
        "Download the selected speech model in Engine",
        "Descarga el modelo de voz seleccionado en Motor"
    ),
    DownloadCleanupModelInCleanup => (
        "Download the selected model in AI Cleanup",
        "Descarga el modelo seleccionado en Limpieza con IA"
    ),
    IncludedWithMurmur => ("Included with Murmur", "Incluido con Murmur"),

    // Cleanup page.
    CleanUpDictation => ("Clean up dictation", "Limpiar el dictado"),
    CleanUpDictationHint => (
        "Remove filler words and false starts, then fix punctuation.",
        "Quita muletillas y comienzos falsos, y corrige la puntuación."
    ),
    CleanupModel => ("Cleanup model", "Modelo de limpieza"),
    VocabularyAndReplacements => ("Vocabulary and replacements", "Vocabulario y reemplazos"),
    OpenDictionary => ("Open dictionary", "Abrir diccionario"),

    // Engine page.
    SpeechRecognitionDevice => (
        "Speech recognition device",
        "Dispositivo de reconocimiento de voz"
    ),
    CleanupDevice => ("Cleanup device", "Dispositivo de limpieza"),
    SpeechModels => ("Speech models", "Modelos de voz"),
    Diagnostics => ("Diagnostics", "Diagnóstico"),
    OpenLogFolder => ("Open log folder", "Abrir carpeta de registros"),
    Languages25 => ("25 languages", "25 idiomas"),
    Languages14 => ("14 languages", "14 idiomas"),
    Languages12 => ("12 languages", "12 idiomas"),
    Multilingual => ("Multilingual", "Multilingüe"),
    EnglishLanguage => ("English", "Inglés"),

    // Speech model picker.
    ModelPickerTitle => ("Choose a speech model", "Elige un modelo de voz"),
    Recommended => ("Recommended", "Recomendado"),
    InUse => ("In use", "En uso"),
    LanguageHint => ("Language hint", "Sugerencia de idioma"),
    AutoOnly => ("Auto only", "Solo auto"),
    HintSupported => ("Supported", "Compatible"),
    CoverageUnknown => ("Unknown", "Desconocido"),
    AutoDetected => ("Auto", "Auto"),
    DetectsAutomatically => ("Auto", "Auto"),
    EnglishOnly => ("English", "Inglés"),
    NotSupported => ("Not supported", "No compatible"),
    Size => ("Size", "Tamaño"),

    // Model deletion.
    DeleteSpeechDetail => (
        "You can download it again. If this is your selected model, dictation will be unavailable until you download or select a speech model.",
        "Puedes descargarlo de nuevo. Si es tu modelo seleccionado, el dictado no estará disponible hasta que descargues o selecciones un modelo de voz."
    ),
    DeleteCleanupDetail => (
        "You can download it again. If this is your selected model, cleanup will be unavailable until you download or select a cleanup model.",
        "Puedes descargarlo de nuevo. Si es tu modelo seleccionado, la limpieza no estará disponible hasta que descargues o selecciones un modelo de limpieza."
    ),
    CouldNotDeleteModel => (
        "Could not delete the model.",
        "No se pudo eliminar el modelo."
    ),

    // Transcribe page.
    UnreadableFile => (
        "Murmur cannot read this file type.",
        "Murmur no puede leer este tipo de archivo."
    ),
    TranscriptionCanceled => ("Transcription canceled", "Transcripción cancelada"),
    CouldNotDeleteTranscript => (
        "Could not delete the transcript.",
        "No se pudo eliminar la transcripción."
    ),
    CopiedToClipboard => ("Copied to clipboard", "Copiado al portapapeles"),
    CouldNotCopyToClipboard => (
        "Could not copy to the clipboard.",
        "No se pudo copiar al portapapeles."
    ),
    ChooseAudioFile => ("Choose an audio file", "Elige un archivo de audio"),
    AudioFilter => ("Audio", "Audio"),
    ChangeFile => ("Change file", "Cambiar archivo"),
    DropAudioFile => ("Drop an audio file here", "Suelta un archivo de audio aquí"),
    ChooseAudioFileButton => ("Choose audio file", "Elegir archivo de audio"),
    CleanUpWithAi => ("Clean up with AI", "Limpiar con IA"),
    CleaningUp => ("Cleaning up", "Limpiando"),
    Transcribing => ("Transcribing", "Transcribiendo"),
    Canceling => ("Canceling", "Cancelando"),
    Transcribe => ("Transcribe", "Transcribir"),
    TranscriptionUnavailablePreview => (
        "Transcription is unavailable in preview",
        "La transcripción no está disponible en la vista previa"
    ),
    Transcript => ("Transcript", "Transcripción"),
    SaveAsText => ("Save as text", "Guardar como texto"),
    SaveTranscript => ("Save transcript", "Guardar transcripción"),
    TextFilter => ("Text", "Texto"),
    CouldNotSaveFile => ("Could not save the file.", "No se pudo guardar el archivo."),
    HideOriginal => ("Hide original", "Ocultar original"),
    ShowOriginal => ("Show original", "Mostrar original"),

    // History.
    SearchTranscripts => ("Search transcripts", "Buscar transcripciones"),
    HistoryList => ("History list", "Lista del historial"),
    TranscriptDetails => ("Transcript details", "Detalles de la transcripción"),
    TranscriptDeleted => ("Transcript deleted", "Transcripción eliminada"),
    NoDictations => ("No dictations yet.", "Aún no hay dictados."),
    NoMatches => (
        "No matches. Try a different word.",
        "Sin coincidencias. Prueba con otra palabra."
    ),
    DeleteWholeHistory => ("Delete the whole history?", "¿Eliminar todo el historial?"),
    DeleteAll => ("Delete all", "Eliminar todo"),
    ClearHistory => ("Clear history", "Borrar historial"),
    CouldNotClearHistory => (
        "Could not clear the history.",
        "No se pudo borrar el historial."
    ),
    ExportCsv => ("Export CSV", "Exportar CSV"),
    CouldNotReadHistory => ("Could not read history.", "No se pudo leer el historial."),
    NoHistoryToExport => (
        "There is no history to export.",
        "No hay historial para exportar."
    ),
    ExportHistory => ("Export history", "Exportar historial"),
    CouldNotExportHistory => (
        "Could not export the history.",
        "No se pudo exportar el historial."
    ),
    Dictation => ("Dictation", "Dictado"),
    RawTranscription => ("Raw transcription", "Transcripción sin procesar"),
    SpeechModel => ("Speech model", "Modelo de voz"),
    SpeechToText => ("Speech to text", "Voz a texto"),
    Processing => ("Processing", "Procesamiento"),
    Latency => ("Latency", "Latencia"),
    CleanupApplied => ("AI cleanup", "Limpieza con IA"),
    CleanupSkipped => ("Not cleaned", "Sin limpieza"),
    SelectDictation => ("Select a dictation.", "Selecciona un dictado."),
    CopyTranscript => ("Copy transcript", "Copiar transcripción"),
    DeleteTranscript => ("Delete transcript", "Eliminar transcripción"),
    CopyUnavailablePreview => (
        "Copy is unavailable in preview",
        "Copiar no está disponible en la vista previa"
    ),

    // Onboarding.
    WelcomeToMurmur => ("Welcome to Murmur", "Bienvenido a Murmur"),
    WelcomeHint => (
        "Private dictation for every app. Speak, and the words appear where you type.",
        "Dictado privado para cada aplicación. Habla y las palabras aparecen donde escribes."
    ),
    DictateAnywhere => ("Dictate anywhere", "Dicta en cualquier lugar"),
    CleanTextAsYouGo => ("Clean text as you go", "Limpia el texto sobre la marcha"),
    CleanTextAsYouGoHint => (
        "Filler words go away and punctuation is fixed before the text is pasted.",
        "Las muletillas desaparecen y la puntuación se corrige antes de pegar el texto."
    ),
    TranscribeRecordings => ("Transcribe recordings", "Transcribe grabaciones"),
    TranscribeRecordingsHint => (
        "Choose an audio file to turn a meeting or voice memo into text.",
        "Elige un archivo de audio para convertir una reunión o una nota de voz en texto."
    ),
    StaysOnPc => ("Stays on your PC", "Se queda en tu PC"),
    StaysOnPcHint => (
        "Speech and cleanup run locally. No audio or text is sent to a server.",
        "El reconocimiento de voz y la limpieza se ejecutan localmente. No se envía audio ni texto a un servidor."
    ),
    ChooseYourModels => ("Choose your models", "Elige tus modelos"),
    ChooseYourModelsHint => (
        "Murmur runs the models on your PC. The defaults suit most people.",
        "Murmur ejecuta los modelos en tu PC. Los valores predeterminados le sirven a la mayoría."
    ),
    ChangeModelsLater => (
        "You can change models later in Settings.",
        "Puedes cambiar los modelos después en Configuración."
    ),
    Downloaded => ("Downloaded", "Descargado"),
    NotDownloaded => ("Not downloaded yet", "Aún no se ha descargado"),
    NeedsRetry => ("Needs retry", "Requiere reintento"),
    ModelsReady => ("Models ready", "Modelos listos"),
    DownloadNeedsAttention => (
        "Download needs attention",
        "La descarga necesita atención"
    ),
    DownloadingModels => ("Downloading models", "Descargando modelos"),
    ModelDownloads => ("Model downloads", "Descargas de modelos"),
    RetryDownload => ("Retry download", "Reintentar descarga"),
    TeachMurmurYourWords => ("Teach Murmur your words", "Enséñale tus palabras a Murmur"),
    TeachMurmurYourWordsHint => (
        "Names, acronyms, and product terms are often misheard. Import them so Murmur writes them exactly.",
        "Los nombres, acrónimos y términos de productos se suelen oír mal. Impórtalos para que Murmur los escriba exactamente."
    ),
    ImportDictionary => ("Import dictionary", "Importar diccionario"),
    UseWordColumn => ("Use a word or term column:", "Usa una columna de palabra o término:"),
    UseWordList => ("Use a list of words or phrases:", "Usa una lista de palabras o frases:"),
    UseOnePerLine => (
        "Use one word or phrase per line:",
        "Usa una palabra o frase por línea:"
    ),
    DictionaryOptionalHint => (
        "Optional. Import a TXT, CSV, or JSON file. You can add more later in Dictionary.",
        "Opcional. Importa un archivo TXT, CSV o JSON. Puedes agregar más después en Diccionario."
    ),
    YoureReady => ("You're ready", "Estás listo"),
    ReadyHint => (
        "Press and hold this shortcut in any app, then speak. Release to type the text.",
        "Mantén presionado este atajo en cualquier aplicación y habla. Suelta para escribir el texto."
    ),
    YourSetup => ("Your setup", "Tu configuración"),
    Speech => ("Speech", "Voz"),
    Cleanup => ("Cleanup", "Limpieza"),
    FinishWhileDownloading => (
        "You can finish setup while downloads continue. Dictation works once the speech model is ready.",
        "Puedes terminar la configuración mientras las descargas continúan. El dictado funciona cuando el modelo de voz esté listo."
    ),
    GetStarted => ("Get started", "Comenzar"),
    DownloadAndContinue => ("Download and continue", "Descargar y continuar"),
    StartUsingMurmur => ("Start using Murmur", "Empezar a usar Murmur"),

    // Recording HUD.
    Polishing => ("Polishing", "Puliendo"),
    Canceled => ("Canceled", "Cancelado"),
    Done => ("Done", "Listo"),

    // Dictionary.
    ImportFile => ("Import file", "Importar archivo"),
    FindTermsInText => ("Find terms in text", "Buscar términos en el texto"),
    CloseImport => ("Close import", "Cerrar importación"),
    VocabularyHint => (
        "Add names and terms you want Murmur to spell exactly.",
        "Agrega nombres y términos que quieres que Murmur escriba exactamente."
    ),
    AddWordPlaceholder => ("Add a word or phrase", "Agrega una palabra o frase"),
    PasteTermsPlaceholder => (
        "Paste text that contains names or technical terms",
        "Pega texto que contenga nombres o términos técnicos"
    ),
    OpenTextFile => ("Open text file", "Abrir archivo de texto"),
    NoNewTerms => ("No new terms found.", "No se encontraron términos nuevos."),
    Replacements => ("Replacements", "Reemplazos"),
    ReplacementsHint => (
        "Replace spoken words with the text you want to write.",
        "Reemplaza palabras habladas con el texto que quieres escribir."
    ),
    RemoveTheseWords => ("Remove these words", "Quitar estas palabras"),
    WhenISay => ("When I say", "Cuando digo"),
    WordsToReplace => ("Words to replace", "Palabras a reemplazar"),
    Write => ("Write", "Escribir"),
    WriteThisInstead => ("Write this instead", "Escribe esto en su lugar"),
    SaveReplacement => ("Save replacement", "Guardar reemplazo"),
    AddReplacement => ("Add replacement", "Agregar reemplazo"),
    CancelEdit => ("Cancel edit", "Cancelar edición"),
    EnterWordsToReplace => (
        "Enter the words to replace.",
        "Escribe las palabras a reemplazar."
    ),
    ImportVocabulary => ("Import vocabulary", "Importar vocabulario"),
    VocabularyFilter => ("Vocabulary", "Vocabulario"),
    CouldNotReadFile => ("Could not read this file.", "No se pudo leer este archivo."),
    CouldNotImportVocabulary => (
        "Could not import the vocabulary file.",
        "No se pudo importar el archivo de vocabulario."
    ),
    NoVocabularyTerms => (
        "The file has no vocabulary terms.",
        "El archivo no tiene términos de vocabulario."
    ),

    // Tray menu.
    TraySettings => ("Settings", "Configuración"),
    TrayCleanup => ("Clean up text", "Limpiar texto"),
    TrayQuit => ("Quit", "Salir"),

    // Messages from the application core.
    MurmurTranscribingFile => (
        "Murmur is transcribing a file",
        "Murmur está transcribiendo un archivo"
    ),
    SpeechModelStillLoading => (
        "Speech model is still loading",
        "El modelo de voz aún se está cargando"
    ),
    MicrophonePrefix => ("Microphone:", "Micrófono:"),
    SpeechModelNotLoaded => (
        "Speech model is not loaded",
        "El modelo de voz no está cargado"
    ),
    PasteFailed => ("Paste failed:", "No se pudo pegar:"),
    TranscriptionFailed => ("Transcription failed:", "No se pudo transcribir:"),
    ModelDownloadsDisabledTest => (
        "Model downloads are disabled in the test profile",
        "Las descargas de modelos están desactivadas en el perfil de prueba"
    ),
    SpeechDownloadInProgress => (
        "A speech model download is in progress",
        "Hay una descarga de modelo de voz en curso"
    ),
    ModelDownloadFailed => ("Model download failed:", "No se pudo descargar el modelo:"),
    CouldNotReadAudioFile => (
        "Could not read the audio file:",
        "No se pudo leer el archivo de audio:"
    ),
    NoSpeechFound => ("No speech found in this file", "No se encontró voz en este archivo"),
    DownloadThisSpeechModelFirst => (
        "Download this speech model first.",
        "Descarga primero este modelo de voz."
    ),
    DownloadThisCleanupModelFirst => (
        "Download this cleanup model first.",
        "Descarga primero este modelo de limpieza."
    ),
    LaunchAtLoginPrefix => ("Launch at login:", "Iniciar al iniciar sesión:"),
    ModelDeletionDisabledTest => (
        "Model deletion is disabled in the test profile",
        "La eliminación de modelos está desactivada en el perfil de prueba"
    ),
    EloqIncluded => (
        "Eloq is included with Murmur and cannot be deleted.",
        "Eloq viene incluido con Murmur y no se puede eliminar."
    ),
    WaitForSpeechDownload => (
        "Wait for the speech download to finish.",
        "Espera a que termine la descarga del modelo de voz."
    ),
    SpeechModelInUse => (
        "The speech model is in use. Try again when it is idle.",
        "El modelo de voz está en uso. Inténtalo de nuevo cuando esté inactivo."
    ),
    WaitForCleanupDownload => (
        "Wait for the cleanup download to finish.",
        "Espera a que termine la descarga del modelo de limpieza."
    ),
    CleanupModelInUse => (
        "The cleanup model is in use. Try again when it is idle.",
        "El modelo de limpieza está en uso. Inténtalo de nuevo cuando esté inactivo."
    ),
    CleanupDownloadInProgress => (
        "A cleanup download is in progress",
        "Hay una descarga de limpieza en curso"
    ),
    CleanupModelDownloadFailed => (
        "Cleanup model download failed:",
        "No se pudo descargar el modelo de limpieza:"
    ),
    ChooseValidShortcut => ("Choose a valid shortcut", "Elige un atajo válido"),
}

pub fn t(lang: Lang, text: Text) -> &'static str {
    text.get(lang)
}

/// A translated sentence followed by a technical detail that stays as it is.
pub fn with_detail(lang: Lang, text: Text, detail: &str) -> String {
    format!("{} {detail}", t(lang, text))
}

pub fn step_of(lang: Lang, step: usize, total: usize) -> String {
    match lang {
        Lang::English => format!("Step {step} of {total}"),
        Lang::Spanish => format!("Paso {step} de {total}"),
    }
}

pub fn dictate_anywhere(lang: Lang, hotkey: &str) -> String {
    match lang {
        Lang::English => {
            format!("Hold {hotkey} in any app. Tap it for hands-free recording.")
        }
        Lang::Spanish => {
            format!("Mantén {hotkey} en cualquier aplicación. Tócalo para grabar sin manos.")
        }
    }
}

pub fn terms_ready(lang: Lang, count: usize) -> String {
    match lang {
        Lang::English => format!(
            "{count} vocabulary {} ready.",
            if count == 1 { "term" } else { "terms" }
        ),
        Lang::Spanish => format!(
            "{count} {} de vocabulario {}.",
            if count == 1 { "término" } else { "términos" },
            if count == 1 { "listo" } else { "listos" }
        ),
    }
}

pub fn download_trigger(lang: Lang, title: &str, speech: &str, cleanup: &str) -> String {
    match lang {
        Lang::English => format!(
            "{title}. Speech {speech}, Cleanup {cleanup}. Show download details"
        ),
        Lang::Spanish => format!(
            "{title}. Voz {speech}, Limpieza {cleanup}. Mostrar detalles de la descarga"
        ),
    }
}

pub fn speech_cleanup(lang: Lang, speech: &str, cleanup: &str) -> String {
    match lang {
        Lang::English => format!("Speech {speech}, Cleanup {cleanup}"),
        Lang::Spanish => format!("Voz {speech}, Limpieza {cleanup}"),
    }
}

pub fn download_label(lang: Lang, installed: bool, progress: Option<f32>) -> String {
    if installed {
        return t(lang, Text::Ready).into();
    }
    match progress {
        Some(value) => format!("{:.0}%", value * 100.),
        None => t(lang, Text::NeedsRetry).into(),
    }
}

pub fn unsupported_speech_language(lang: Lang, model: &str, language: &str) -> String {
    match lang {
        Lang::English => {
            format!("{model} does not support {language}. Murmur uses Auto.")
        }
        Lang::Spanish => {
            format!("{model} no admite {language}. Murmur usa Automático.")
        }
    }
}

/// Used when no local source confirms that a model covers a language. This is
/// not the same as saying the model cannot recognize it.
pub fn unverified_speech_language(lang: Lang, model: &str, language: &str) -> String {
    match lang {
        Lang::English => {
            format!("Murmur cannot verify that {model} supports {language}.")
        }
        Lang::Spanish => {
            format!("Murmur no puede verificar que {model} admita {language}.")
        }
    }
}

/// The model picker's second line: the speech language it ranks for.
/// `None` means Auto.
pub fn model_picker_subtitle(lang: Lang, language: Option<&str>) -> String {
    match (lang, language) {
        (Lang::English, Some(language)) => format!("Best fit for {language}"),
        (Lang::Spanish, Some(language)) => format!("Mejor opción para {language}"),
        (Lang::English, None) => "Best fit for automatic detection".into(),
        (Lang::Spanish, None) => "Mejor opción para la detección automática".into(),
    }
}

pub fn delete_model_question(lang: Lang, name: &str) -> String {
    match lang {
        Lang::English => format!("Delete {name}?"),
        Lang::Spanish => format!("¿Eliminar {name}?"),
    }
}

pub fn exported_transcripts(lang: Lang, count: usize, path: &str) -> String {
    match lang {
        Lang::English => format!(
            "Exported {count} {} to {path}",
            if count == 1 { "transcript" } else { "transcripts" }
        ),
        Lang::Spanish => format!(
            "Se {} {count} {} a {path}",
            if count == 1 { "exportó" } else { "exportaron" },
            if count == 1 { "transcripción" } else { "transcripciones" }
        ),
    }
}

pub fn saved_as(lang: Lang, path: &str) -> String {
    match lang {
        Lang::English => format!("Saved as {path}"),
        Lang::Spanish => format!("Guardado como {path}"),
    }
}

/// A short age for a History record: "Just now", minutes, hours and days up
/// to a week, then the date. Unreadable timestamps stay as they are.
pub fn relative_time(lang: Lang, timestamp: &str, now_ms: u64) -> String {
    let Some(ms) = crate::settings::parse_rfc3339_ms(timestamp) else {
        return timestamp.to_owned();
    };
    let seconds = now_ms.saturating_sub(ms) / 1000;
    let (minutes, hours, days) = (seconds / 60, seconds / 3600, seconds / 86_400);
    if days >= 7 {
        return crate::settings::rfc3339(ms)
            .get(..10)
            .unwrap_or(timestamp)
            .to_owned();
    }
    match lang {
        Lang::English => match (days, hours, minutes) {
            (1.., _, _) => format!("{days} d ago"),
            (_, 1.., _) => format!("{hours} h ago"),
            (_, _, 1..) => format!("{minutes} min ago"),
            _ => "Just now".into(),
        },
        Lang::Spanish => match (days, hours, minutes) {
            (1.., _, _) => format!("hace {days} d"),
            (_, 1.., _) => format!("hace {hours} h"),
            (_, _, 1..) => format!("hace {minutes} min"),
            _ => "Ahora".into(),
        },
    }
}

pub fn remove_term(lang: Lang, term: &str) -> String {
    match lang {
        Lang::English => format!("Remove {term}"),
        Lang::Spanish => format!("Quitar {term}"),
    }
}

pub fn add_term(lang: Lang, term: &str) -> String {
    match lang {
        Lang::English => format!("Add {term}"),
        Lang::Spanish => format!("Agregar {term}"),
    }
}

pub fn edit_replacement(lang: Lang, index: usize) -> String {
    match lang {
        Lang::English => format!("Edit replacement {index}"),
        Lang::Spanish => format!("Editar reemplazo {index}"),
    }
}

pub fn remove_replacement(lang: Lang, index: usize) -> String {
    match lang {
        Lang::English => format!("Remove replacement {index}"),
        Lang::Spanish => format!("Quitar reemplazo {index}"),
    }
}

/// Picks the form for a count: English and Spanish put the singular first.
fn counted(count: usize, singular: &'static str, plural: &'static str) -> &'static str {
    if count == 1 { singular } else { plural }
}

pub fn import_notice(lang: Lang, added: usize, duplicates: usize) -> String {
    if added == 0 {
        return if duplicates == 0 {
            t(lang, Text::NoVocabularyTerms).into()
        } else {
            match lang {
                Lang::English => format!(
                    "No new terms. Skipped {duplicates} {}.",
                    counted(duplicates, "duplicate", "duplicates")
                ),
                Lang::Spanish => format!(
                    "No hay términos nuevos. Se {} {duplicates} {}.",
                    counted(duplicates, "omitió", "omitieron"),
                    counted(duplicates, "duplicado", "duplicados")
                ),
            }
        };
    }
    let mut message = match lang {
        Lang::English => format!(
            "Added {added} vocabulary {}",
            counted(added, "term", "terms")
        ),
        Lang::Spanish => format!(
            "Se {} {added} {}",
            counted(added, "agregó", "agregaron"),
            counted(added, "término de vocabulario", "términos de vocabulario")
        ),
    };
    if duplicates > 0 {
        message.push_str(&match lang {
            Lang::English => format!(
                " and skipped {duplicates} {}",
                counted(duplicates, "duplicate", "duplicates")
            ),
            Lang::Spanish => format!(
                " y se {} {duplicates} {}",
                counted(duplicates, "omitió", "omitieron"),
                counted(duplicates, "duplicado", "duplicados")
            ),
        });
    }
    message.push('.');
    message
}

pub fn could_not_use_hotkey(lang: Lang, hotkey: &str, error: &str) -> String {
    match lang {
        Lang::English => format!("Could not use {hotkey}: {error}"),
        Lang::Spanish => format!("No se pudo usar {hotkey}: {error}"),
    }
}

pub fn could_not_register_hotkey(lang: Lang, hotkey: &str, error: &str) -> String {
    match lang {
        Lang::English => format!("Could not register {hotkey}: {error}"),
        Lang::Spanish => format!("No se pudo registrar {hotkey}: {error}"),
    }
}

pub fn invalid_hotkey(lang: Lang, hotkey: &str, error: &str) -> String {
    match lang {
        Lang::English => format!("Invalid hotkey {hotkey}: {error}"),
        Lang::Spanish => format!("Atajo no válido {hotkey}: {error}"),
    }
}

pub fn update_available(lang: Lang, version: &str) -> String {
    match lang {
        Lang::English => format!("v{version} available"),
        Lang::Spanish => format!("v{version} disponible"),
    }
}

pub fn download_update(lang: Lang, version: &str) -> String {
    match lang {
        Lang::English => format!("Download Murmur v{version}"),
        Lang::Spanish => format!("Descargar Murmur v{version}"),
    }
}

/// The speech language list in the interface language. Unknown codes stay
/// visible as technical identifiers.
pub fn language_name(lang: Lang, code: &str) -> String {
    if crate::language::is_auto(code) {
        return t(lang, Text::Auto).into();
    }
    if lang == Lang::English {
        return crate::language::label(code);
    }
    let name = match code {
        "ar" => "Árabe",
        "bg" => "Búlgaro",
        "cs" => "Checo",
        "da" => "Danés",
        "de" => "Alemán",
        "el" => "Griego",
        "en" => "Inglés",
        "es" => "Español",
        "et" => "Estonio",
        "fi" => "Finés",
        "fr" => "Francés",
        "he" => "Hebreo",
        "hi" => "Hindi",
        "hr" => "Croata",
        "hu" => "Húngaro",
        "it" => "Italiano",
        "ja" => "Japonés",
        "ko" => "Coreano",
        "lt" => "Lituano",
        "lv" => "Letón",
        "mt" => "Maltés",
        "nl" => "Neerlandés",
        "no" => "Noruego",
        "pl" => "Polaco",
        "pt" => "Portugués",
        "ro" => "Rumano",
        "ru" => "Ruso",
        "sk" => "Eslovaco",
        "sl" => "Esloveno",
        "sv" => "Sueco",
        "th" => "Tailandés",
        "tr" => "Turco",
        "uk" => "Ucraniano",
        "vi" => "Vietnamita",
        "zh" => "Chino",
        _ => return code.to_uppercase(),
    };
    name.into()
}

/// Model descriptions are app-owned words; model names and sizes are not.
pub fn model_description(lang: Lang, description: &str) -> String {
    if lang == Lang::English {
        return description.into();
    }
    match description {
        "25 languages" => t(lang, Text::Languages25).into(),
        "14 languages" => t(lang, Text::Languages14).into(),
        "12 languages" => t(lang, Text::Languages12).into(),
        "Multilingual" => t(lang, Text::Multilingual).into(),
        "English" => t(lang, Text::EnglishLanguage).into(),
        _ => description.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_locales_map_to_supported_languages_and_fall_back_to_english() {
        // Spanish from Spain, Mexico and Colombia share the primary language.
        for id in [0x0C0A, 0x080A, 0x240A] {
            assert_eq!(from_language_id(id), Lang::Spanish, "{id:x}");
        }
        assert_eq!(from_language_id(0x0409), Lang::English);
        // French, Japanese and an unassigned locale are not translated yet.
        for id in [0x040C, 0x0411, 0x0000] {
            assert_eq!(from_language_id(id), Lang::English, "{id:x}");
        }
    }

    #[test]
    fn explicit_choices_override_the_system_and_unknown_values_follow_it() {
        assert_eq!(resolve(SYSTEM, Lang::Spanish), Lang::Spanish);
        assert_eq!(resolve(ENGLISH, Lang::Spanish), Lang::English);
        assert_eq!(resolve(SPANISH, Lang::English), Lang::Spanish);
        assert_eq!(resolve("fr", Lang::Spanish), Lang::Spanish);
        assert_eq!(resolve("", Lang::English), Lang::English);
    }

    #[test]
    fn every_text_has_english_and_spanish_words() {
        for text in Text::ALL {
            for lang in [Lang::English, Lang::Spanish] {
                let value = text.get(lang);
                assert!(!value.is_empty(), "{text:?} in {lang:?}");
                assert_eq!(value.trim(), value, "{text:?} in {lang:?}");
            }
        }
        assert_eq!(t(Lang::Spanish, Text::PageHistory), "Historial");
        assert_eq!(t(Lang::English, Text::PageHistory), "History");
    }

    #[test]
    fn counts_and_steps_follow_each_language() {
        assert_eq!(step_of(Lang::English, 2, 4), "Step 2 of 4");
        assert_eq!(step_of(Lang::Spanish, 2, 4), "Paso 2 de 4");
        assert_eq!(terms_ready(Lang::English, 1), "1 vocabulary term ready.");
        assert_eq!(terms_ready(Lang::Spanish, 2), "2 términos de vocabulario listos.");
        assert_eq!(
            import_notice(Lang::English, 2, 3),
            "Added 2 vocabulary terms and skipped 3 duplicates."
        );
        assert_eq!(
            import_notice(Lang::English, 1, 1),
            "Added 1 vocabulary term and skipped 1 duplicate."
        );
        assert_eq!(
            import_notice(Lang::Spanish, 1, 0),
            "Se agregó 1 término de vocabulario."
        );
        assert_eq!(
            import_notice(Lang::Spanish, 2, 1),
            "Se agregaron 2 términos de vocabulario y se omitió 1 duplicado."
        );
        assert_eq!(
            import_notice(Lang::Spanish, 0, 1),
            "No hay términos nuevos. Se omitió 1 duplicado."
        );
        assert_eq!(
            import_notice(Lang::Spanish, 0, 2),
            "No hay términos nuevos. Se omitieron 2 duplicados."
        );
    }

    #[test]
    fn speech_language_names_are_localized_and_unknown_codes_stay_visible() {
        assert_eq!(language_name(Lang::English, "es"), "Spanish");
        assert_eq!(language_name(Lang::Spanish, "es"), "Español");
        assert_eq!(language_name(Lang::Spanish, "auto"), "Automático");
        assert_eq!(language_name(Lang::Spanish, "bg"), "Búlgaro");
        assert_eq!(language_name(Lang::Spanish, "xx"), "XX");
    }

    #[test]
    fn the_model_picker_subtitle_names_the_language_or_auto() {
        assert_eq!(
            model_picker_subtitle(Lang::English, Some("Spanish")),
            "Best fit for Spanish"
        );
        assert_eq!(
            model_picker_subtitle(Lang::Spanish, Some("Español")),
            "Mejor opción para Español"
        );
        assert_eq!(
            model_picker_subtitle(Lang::English, None),
            "Best fit for automatic detection"
        );
        assert_eq!(
            model_picker_subtitle(Lang::Spanish, None),
            "Mejor opción para la detección automática"
        );
    }

    #[test]
    fn relative_times_switch_units_and_language() {
        let now = crate::settings::parse_rfc3339_ms("2026-12-18T12:00:00Z").unwrap();
        let en = |stamp: &str| relative_time(Lang::English, stamp, now);
        assert_eq!(en("2026-12-18T11:59:30Z"), "Just now");
        assert_eq!(en("2026-12-18T11:59:00Z"), "1 min ago");
        assert_eq!(en("2026-12-18T11:00:00Z"), "1 h ago");
        assert_eq!(en("2026-12-17T12:00:00Z"), "1 d ago");
        assert_eq!(en("2026-12-11T12:00:00Z"), "2026-12-11");
        assert_eq!(en("2026-12-18T13:00:00Z"), "Just now");
        assert_eq!(en("not a time"), "not a time");
        assert_eq!(
            relative_time(Lang::Spanish, "2026-12-18T11:55:00Z", now),
            "hace 5 min"
        );
        assert_eq!(
            relative_time(Lang::Spanish, "2026-12-15T12:00:00Z", now),
            "hace 3 d"
        );
        assert_eq!(
            relative_time(Lang::Spanish, "2026-12-18T11:59:30Z", now),
            "Ahora"
        );
    }
}
