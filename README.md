# Murmur 🎙️

https://github.com/user-attachments/assets/92e044a7-1013-4eb3-a006-fe1544a38dc2

<div align="center">Murmur types for you. Hold a key, speak, and let go. Murmur turns your speech into clean text and pastes it into the app you are using.</div>
<div align="center">Everything runs on your own computer. Your voice and your text never leave it. Murmur is for Windows 10.</div>

## Getting started 🚀

1. Download `Murmur_x.y.z_x64-setup.exe` from the [Releases page](https://github.com/jesubohr/murmur/releases/latest) and run it. The installer is not signed, so Windows can show "Windows protected your PC". Click **More info**, then **Run anyway**. You do not need administrator rights.
2. Start Murmur. It opens in the system tray (the small icons near the clock).
3. Murmur downloads about 670 MB of speech recognition files on first use. The installer includes Eloq for offline cleanup.
4. Click into any text box, such as an email, a chat, or a document.
5. Hold `Ctrl+Shift+Space`, speak, and release the keys. Your text appears in the text box.

## How to use it 🎛️

| Action | Result |
| --- | --- |
| Hold `Ctrl+Shift+Space` | Push to talk. Recording stops when you release the keys. |
| Tap the hotkey (under 350 ms) | Hands-free. Recording continues until you tap again. |
| `Esc` while recording | Cancel. Nothing is pasted. |
| Tray icon, left click | Open Settings. |
| Tray icon, right click | Settings, AI cleanup on/off, Quit. |
| Start `murmur.exe` again | Open Settings. |
| `murmur.exe --quit` | Stop the running Murmur. |

A small overlay at the bottom of the screen shows what Murmur is doing:

- **Listening**: Murmur hears you. A live bar shows your microphone level.
- **Transcribing**: Murmur turns your speech into text.
- **Polishing**: Murmur cleans up the text.
- **Error**: Something went wrong. The overlay shows a short message.

Murmur ignores clips that are shorter than 0.3 seconds or have no sound.

## Transcribe an audio file 📄

You can also get text from a recording, such as a meeting or a voice memo.

1. Open Settings and go to **Transcribe**.
2. Choose if Murmur cleans up the text. Turn off **Clean up with AI** to keep the exact words from the speech recognition.
3. Click **Choose audio file**, or drop a file on the window. Murmur reads MP3, WAV, M4A, AAC, MP4, FLAC, and OGG (Vorbis) files. This only selects the file. Click **Change** or drop another file to select a different one.
4. Click **Transcribe**. To stop, click **Cancel**. Murmur stops after the current speech recognition or cleanup request finishes and keeps the file selected.
5. When Murmur is done, copy the text or save it as a `.txt` file. A short message confirms the copy or the save. The result is also in the History. The file stays selected, so you can click **Transcribe** again, for example with **Clean up with AI** turned off.

Murmur splits long files into parts, so a long recording can take some minutes. While Murmur transcribes a file, the hotkey does not record.

## How it works 🧠

Murmur works in three steps:

1. **Listen.** Murmur records your voice from the microphone.
2. **Write.** A speech recognition model turns the recording into text. Murmur uses NVIDIA Parakeet TDT 0.6B v3 by default. In **Settings > Engine**, choose from 13 local speech models: Parakeet, Cohere Transcribe 2 and Nano, Whisper Turbo, Whisper Tiny through Large v3, Qwen3 ASR 0.6B and 1.7B, Canary 180M Flash, and Moonshine Base. Click **Download**, then **Use** to switch. Each row shows the download size and language coverage. Murmur keeps your choice after restart.
3. **Clean up.** Eloq edits your transcript on the CPU by default. In **Settings > AI Cleanup**, you can download Qwen3 4B Instruct (2.5 GB) or Gemma 3 1B (806 MB). Click **Use** to switch. Qwen and Gemma use your GPU through Vulkan when available. Murmur falls back to the CPU if GPU startup fails. Check **Settings > Engine** to see the active device. Murmur reuses existing downloads. Murmur then pastes the result.

Both models run **locally**. This means they run on your computer, not on a server on the internet. Your audio and your text stay private.

Murmur can use your graphics card (GPU) to work faster. The GPU is the chip that draws images on your screen. It is also good at the kind of math that models need. If you have no suitable GPU, you can use the processor (CPU) for speech recognition instead. Change this in Settings.

## What the cleanup does ✨

When you speak, you say "um", repeat words, and change your mind. Murmur fixes this for you.

- It removes fillers (um, uh, mhm, filler "like", "you know"), stutters, and repeated words.
- It applies self-corrections. "At 5, no wait, at 6" becomes "at 6".
- It fixes grammar and punctuation.
- It writes spoken forms the written way. "github dot com" becomes `github.com`, and "five hundred megabytes" becomes `500 MB`.
- It fixes the casing of technical terms (JavaScript, PostgreSQL, macOS).
- It can format spoken dates, amounts, and addresses.
- It turns "new line" and "new paragraph" into line breaks.
- Murmur detects Spanish using common words and uses the experimental Spanish pack for light cleanup.
- It cleans up questions and commands without answering them.

If cleanup fails, you get the raw transcript. The raw transcript is the text exactly as the speech recognition wrote it.

## Settings ⚙️

Open Settings from the tray icon.

- **Hotkey**: record a new key combination in the Settings window.
- **Microphone**: the system default or a chosen input device.
- **Speech recognition model**: download and select a model in **Engine**. Downloads stay on your computer for reuse.
- **STT device**: GPU or CPU. STT means speech to text, the speech recognition step. Parakeet uses DirectML on the discrete GPU. The other speech models use Vulkan when available and fall back to the CPU. A discrete GPU is a separate graphics card. DirectML is a Microsoft technology that runs models on the GPU.
- **AI cleanup**: on or off. You can also change this in the tray menu.
- **Vocabulary**: names and terms that the language model must spell exactly. "Find terms in your text" suggests terms from text you paste or open (`.txt`, `.md`, `.srt`, `.vtt`). Murmur does not keep that text.
- **Replacements**: exact text replacements that Murmur applies after the cleanup.
- **Paste mode**: paste (Murmur presses Ctrl+V, then restores your clipboard) or clipboard only.
- **Sounds**: start and stop beeps.
- **Launch at login**: off by default.
- **History**: the last results with a copy button, the raw text, and the timings. Delete an item with the X button. For 10 seconds you can restore it with **Undo** or Ctrl+Z.

## Where Murmur keeps its files 📁

Settings are stored in `%APPDATA%\com.murmur.app\settings.json`. History is stored in `%APPDATA%\com.murmur.app\history.jsonl`.

- **Speech models**: Murmur saves Parakeet in `%APPDATA%\com.murmur.app\models\parakeet` and other speech models in `%APPDATA%\com.murmur.app\models\speech`.
- **Cache**: Murmur stores speech processing data in %APPDATA%\com.murmur.app\cache.
- **Logs**: `%LOCALAPPDATA%\com.murmur.app\logs` (`murmur.log`). `murmur.log` has millisecond timestamps (UTC). Murmur cuts it at 1 MB on start.

## Limits ⚠️

- After pasting, Murmur restores only text on the clipboard. It does not restore images or files.
- While Murmur processes a clip, it ignores a new hotkey press.
- The first start after an install loads the models and builds the cache. This takes about 10 seconds. Later starts take about 3 seconds. If you record before that, you see "Speech model is still loading".

---

# Developer reference 🛠️

This part is for people who build, test, or change Murmur.

Pipeline: hotkey, microphone, 16 kHz mono, speech to text with the selected local model, cleanup with the selected local model, paste.

## Rebuild

Needs Python 3.11 or newer with pip, Rust (MSVC), Node.js, and Visual Studio Build Tools.

```
npm install
powershell -File tools/fetch_binaries.ps1     # Eloq, llama.cpp, transcribe.cpp and DirectML, use -Force to download again
npx tauri build          # NSIS installer: src-tauri/target/release/bundle/nsis/
```

Install per user: `Murmur_0.1.0_x64-setup.exe /S`. The app goes to `%LOCALAPPDATA%\Murmur`.

## Release

1. Set the same new version in `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`.
2. Commit, then push a tag: `git tag v0.3.0 && git push origin v0.3.0`.
3. `.github/workflows/release.yml` builds the installer and attaches it to a draft release. Write the notes and publish the draft on GitHub.

The fetch script verifies the Python, Eloq, llama.cpp, transcribe.cpp, and DirectML archives and installs the Python dependencies into the app resources. End users do not need Python.

Run `powershell -File tools/make_icon.ps1` to regenerate the desktop and website icons from `tools/app-icon.png`.

## Verification

Run `pnpm test` for the Rust suite. See the [Windows test guide](tests/README.md)
for isolated desktop tests, model checks, screenshots, and CPU/GPU benchmarks.

## Test modes (same binary, no window)

```
murmur.exe --test clip1.wav "typed transcript" [--stt cpu|gpu] [--no-llm] [--out result.json]
murmur.exe --bench clip.wav [--out result.json]     # encoder on CPU and on the GPU
```

`--test` prints raw text, cleaned text and timings as JSON. Log lines go to stderr in these modes. Murmur treats arguments that do not name existing files as typed transcripts. For typed-only runs, it skips loading the speech model and reports `null` for `stt_device`.

## Design notes

- **Speech recognition** uses [transcribe.cpp 0.6.0](https://github.com/handy-computer/transcribe.cpp/releases/tag/v0.6.0) with Q8_0 weights on CPU or Vulkan for the optional models. Murmur splits recordings near quiet points every 18 to 20 seconds.
- **Parakeet** uses `ort` 2.0.0-rc.12 with the DirectML provider on the DXGI adapter with the most dedicated memory (the RX 6600). The mel preprocessor and the small decoder run on the CPU. DirectML recompiles the encoder for every new input length and keeps only one compiled shape, so on the GPU the encoder always gets 1280 frames (padded), and longer audio is split at the quietest point into chunks of at most 12 s. On the CPU, audio longer than 60 s is split the same way. Audio files are decoded with `symphonia`. The cleanup gets long transcripts in parts of at most 1200 characters.
- **Cleanup**: With Eloq selected, Murmur starts the bundled Eloq process and sends JSON Lines through private pipes. Eloq uses style 0.5, the configured vocabulary, and the English or Spanish editor. For Qwen and Gemma, Murmur starts llama.cpp on the loopback interface. A Windows job ends the process when Murmur exits.
- **Start**: `main` starts the logger first. When the models exist and no other Murmur runs (named mutex), the models load before Tauri builds its windows. The Settings window is created when it is first opened. The saved encoder graph makes later starts faster.
- **Threads**: the hotkey handler only sends messages. One worker thread owns the recording state machine; STT and cleanup run on separate threads.

## UI contract (backend to frontend)

The frontend is in `ui/` (plain HTML, CSS and JS, `withGlobalTauri`). Windows: `settings` (`settings.html`) and `overlay` (`overlay.html`, transparent, always on top, no focus, ignores the mouse, shown only while the pipeline is active).

Commands (call with `window.__TAURI__.core.invoke`, arguments in camelCase):

- `get_settings() -> Settings`
- `save_settings({ settings }) -> Settings` (applies live: hotkey, microphone, STT device, autostart; error string for an invalid hotkey)
- `get_status() -> Status`
- `list_input_devices() -> string[]`
- `get_history({ limit }) -> HistoryEntry[]` (newest first)
- `clear_history()`
- `delete_history({ id })` (removes one entry; error string when the file cannot be written)
- `set_hotkey_capture({ active })` (while true, the global hotkey is unregistered so the UI can record a key combination)
- `installed_cleanup_models()` and `download_cleanup_model({ model })`
- `download_models()` (progress through events)
- `open_log_folder()`
- `pick_audio_file() -> string|null` (native file dialog, audio files only)
- `save_text_file({ name, text }) -> string|null` (native Save dialog; returns the saved file name, or null when cancelled)
- `transcribe_file({ path, cleanup }) -> HistoryEntry` (`cleanup` applies to this file only; error string when the file has no speech or cannot be read; rejects with `"Cancelled"` after `cancel_transcription()`, and then adds nothing to the history)
- `cancel_transcription()` (stops the running `transcribe_file` after the current speech recognition or cleanup request finishes)

Types (camelCase):

```
Settings { hotkey, inputDevice: string|null, sttDevice: "gpu"|"cpu", cleanupEnabled, cleanupModel: "eloq"|"qwen"|"gemma", vocabulary: string[],
           replacements: { from, to }[], pasteMode: "paste"|"clipboard", sounds, launchAtLogin }
Status { stt: ComponentStatus, llm: ComponentStatus, sttDeviceActive, llmDevice, modelsMissing, version }
ComponentStatus { state: "loading"|"ready"|"error"|"missing", message: string|null }
HistoryEntry { id, timestamp /* RFC 3339, UTC */, raw, cleaned, sttMs, llmMs, totalMs, cleanupUsed }
```

Events (to all windows):

- `pipeline-state`: `{ state: "idle"|"listening"|"transcribing"|"polishing"|"done"|"error"|"cancelled", message, mode: "hold"|"toggle"|null }`
- `mic-level`: number 0 to 1, about 20 per second, only while listening
- `status-changed`: `Status`
- `cleanup-progress`: `{ model, downloaded, total }`
- `download-progress`: `{ file, downloaded, total, done, error }` (`done` is true when one file is complete; all models are present when `status-changed` reports `modelsMissing: false`)
- `history-added`: `HistoryEntry`
- `settings-changed`: `Settings` (for example when the tray toggles AI cleanup)
- `file-progress`: `{ stage: "transcribing"|"polishing", progress }` (`progress` is 0 to 1, only during `transcribe_file`)

## Third-party components

| Component | License |
| --- | --- |
| [Python](https://www.python.org/) and [NumPy](https://numpy.org/) | PSF and BSD |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) through the [`ort`](https://github.com/pykeio/ort) crate | MIT (ONNX Runtime), MIT or Apache-2.0 (`ort`) |
| [DirectML](https://www.nuget.org/packages/Microsoft.AI.DirectML/1.15.4) (Microsoft) | Microsoft Software License Terms, which allow redistribution in applications that run on Windows |
| [NVIDIA Parakeet TDT 0.6B v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) (ONNX conversion by istupakov) | CC-BY-4.0 |
| [Eloq](https://github.com/jesubohr/Eloq) | Apache-2.0, see bundled notices |

Murmur includes Eloq and [llama.cpp](https://github.com/ggml-org/llama.cpp). It downloads speech files on first run and [Qwen](https://huggingface.co/bartowski/Qwen_Qwen3-4B-Instruct-2507-GGUF) or [Gemma](https://huggingface.co/ggml-org/gemma-3-1b-it-GGUF) only on request.

## License

MIT. See [LICENSE](LICENSE). The third-party components keep their own licenses.
