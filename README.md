<p align="center">
  <img src="web/img/icon-128.png" width="96" height="96" alt="Murmur icon">
</p>

<p align="center">
  <strong>You speak. Murmur types.</strong><br>
  Private voice typing for Windows that runs on your computer.
</p>

<p align="center">
  <a href="https://github.com/jesubohr/murmur/releases/latest"><img alt="Download the latest release" src="https://img.shields.io/badge/Download-latest-503bed?style=flat-square"></a>
  <img alt="Windows 10 or later" src="https://img.shields.io/badge/Windows-10%20or%20later-503bed?style=flat-square">
  <img alt="Runs offline" src="https://img.shields.io/badge/Runs-offline-503bed?style=flat-square">
  <img alt="MIT license" src="https://img.shields.io/badge/License-MIT-503bed?style=flat-square">
</p>

https://github.com/user-attachments/assets/92e044a7-1013-4eb3-a006-fe1544a38dc2

## Getting started 🚀

1. Download `Murmur_x.y.z_x64-setup.exe` from the [Releases page](https://github.com/jesubohr/murmur/releases/latest) and run it. The installer is not signed, so Windows can show "Windows protected your PC". Click **More info**, then **Run anyway**. You do not need administrator rights.
2. Start Murmur. On the first launch, onboarding introduces voice typing, cleanup, file transcription, and your dictionary.
3. Choose the recommended speech and cleanup models or select alternatives from the catalog. Murmur starts downloading your choices in the background while you finish setup. You can also import a dictionary from a TXT, CSV, or JSON file. The installer includes Eloq for offline cleanup.
4. Click into any text box, such as an email, a chat, or a document.
5. Hold `Ctrl+Shift+Space`, speak, and release the keys. Your text appears in the text box.

When you open Settings, Murmur checks GitHub for updates at most once per hour. The check sends no recordings or transcripts. Select the update banner to open the [download page](https://murmur.jesubohr.dev/download).

## How to use it 🎛️

| Action | Result |
| --- | --- |
| Hold `Ctrl+Shift+Space` | Push to talk. Recording stops when you release the keys. |
| Tap the hotkey (under 350 ms) | Hands-free. Recording continues until you tap again. |
| `Esc` while recording | Cancel. Nothing is pasted. |
| History > Export CSV | Save all transcripts, including original and cleaned text, timestamps, and processing times. |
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
3. Click **Choose audio file**, or drop a file on the window. Murmur reads MP3, WAV, M4A, AAC, MP4, FLAC, and OGG (Vorbis) files. This only selects the file. Click **Change file** or drop another file to select a different one.
4. Click **Transcribe**. To stop, click **Cancel**. Murmur stops after the current speech recognition or cleanup request finishes and keeps the file selected.
5. When Murmur is done, copy the text or save it as a `.txt` file. A short message confirms the copy or the save. The result is also in the History. The file stays selected, so you can click **Transcribe** again, for example with **Clean up with AI** turned off.

Murmur splits long files into parts, so a long recording can take some minutes. While Murmur transcribes a file, the hotkey does not record.

## How it works 🧠

Murmur works in three steps:

1. **Listen.** Murmur records your voice from the microphone.
2. **Write.** A speech recognition model turns the recording into text. Murmur uses Cohere Transcribe 2 Nano by default. In **Settings > Engine**, choose from 14 local speech models: Parakeet, Cohere Transcribe 2 and Nano, Kirinki Global, Whisper Turbo, Whisper Tiny through Large v3, Qwen3 ASR 0.6B and 1.7B, Canary 180M Flash, and Moonshine Base. Click **Download**, then **Use** to switch. Each row shows the download size and language coverage. Murmur keeps your choice after restart.
3. **Clean up.** Qwen3 4B Instruct (2.5 GB) edits your transcript by default. In **Settings > AI Cleanup**, you can select the bundled Eloq editor or download Gemma 3 1B (806 MB). Click **Use** to switch. Qwen and Gemma use your GPU through Vulkan when available. Murmur falls back to the CPU if GPU startup fails. Check **Settings > Engine** to see the active device. Murmur reuses existing downloads. Murmur then pastes the result.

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
- **Interface language**: System (the Windows display language), English, or Español. It changes Murmur's windows and tray menu, not the language you dictate. Unsupported system languages fall back to English.
- **Speech language**: Auto, or the language you speak. Every supported language is in the list. **Choose model** recommends the speech models that fit it. Murmur transcribes in that language and does not translate.
- **Speech recognition model**: download and select a model in **Engine**. Downloads stay on your computer for reuse.
- **STT device**: GPU or CPU. STT means speech to text, the speech recognition step. Parakeet uses DirectML on the discrete GPU. Kirinki Global uses Direct3D 11. The other speech models use Vulkan when available and fall back to the CPU. A discrete GPU is a separate graphics card. DirectML is a Microsoft technology that runs models on the GPU.
- **AI cleanup**: on or off. You can also change this in the tray menu.
- **Dictionary > Vocabulary**: names and terms that the language model must spell exactly. "Find terms in text" suggests terms from text you paste or open (`.txt`, `.md`, `.srt`, `.vtt`). Murmur does not keep that text.
- **Dictionary > Replacements**: exact text replacements that Murmur applies after the cleanup.
- **Paste mode**: paste (Murmur presses Ctrl+V, then restores your clipboard) or clipboard only.
- **Sounds**: start and stop beeps.
- **Launch at login**: off by default.
- **History**: the last results with a copy button, the raw text, and the timings. Use the trash button to delete an item. For 10 seconds you can restore it with **Undo** or Ctrl+Z.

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

Needs Python 3.11 or newer with pip, Rust 1.99.1 (MSVC), NSIS, and Visual Studio Build Tools. Node.js runs the model report checks and optional package scripts.

```
powershell -File tools/fetch_binaries.ps1     # Eloq, llama.cpp, transcribe.cpp and DirectML, use -Force to download again
cargo build --release --locked --manifest-path desktop/Cargo.toml
powershell -File tools/package.ps1 # desktop/target/release/bundle/nsis/
```

Quit Murmur from the tray before upgrading. The installer updates the existing per-user install and preserves settings, history, models, and logs. Uninstall also keeps these data.

Install per user: `Murmur_1.2.0_x64-setup.exe /S`. The app goes to `%LOCALAPPDATA%\Murmur`.

## Release

1. Set the same new version in `package.json` and `desktop/Cargo.toml`.
2. Commit, then push a tag: `git tag v1.2.0 && git push origin v1.2.0`.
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
- **Kirinki Global** uses [Feanor Labs' portable runtime](https://github.com/Feanor-Labs/kirinki) and the original mixed-bit [Hugging Face bundle](https://huggingface.co/FeanorLabs/Kirinki-Global): 133 MB to download, 139 MB installed. It supports English, Spanish, French, German, Italian, Portuguese, Polish, Chinese, Japanese, Korean, Arabic, and Vietnamese, with Auto or an explicit language. On Windows x64 the GPU setting uses Direct3D 11 for large linear layers and caches expanded weights in video memory. The CPU setting uses scalar kernels; the published Apple and Android speed figures do not apply. Recognition uses verbatim mode, followed by Murmur's selected cleanup. The archive and extracted weights are checked against pinned SHA-256 hashes. The runtime and model use Apache-2.0; their notices ship with the app.
- **Parakeet** uses `ort` 2.0.0-rc.12 with the DirectML provider on the DXGI adapter with the most dedicated memory (the RX 6600). The mel preprocessor and the small decoder run on the CPU. DirectML recompiles the encoder for every new input length and keeps only one compiled shape, so on the GPU the encoder always gets 1280 frames (padded), and longer audio is split at the quietest point into chunks of at most 12 s. On the CPU, audio longer than 60 s is split the same way. Audio files are decoded with `symphonia`. The cleanup gets long transcripts in parts of at most 1200 characters.
- **Cleanup**: With Eloq selected, Murmur starts the bundled Eloq process and sends JSON Lines through private pipes. Eloq uses style 0.5, the configured vocabulary, and the English or Spanish editor. For Qwen and Gemma, Murmur starts llama.cpp on the loopback interface. A Windows job ends the process when Murmur exits.
- **Start**: `main` starts the logger first. When the models exist and no other Murmur runs (named mutex), the models load on worker threads as Rune starts. The Settings window is created when it is first opened. The saved encoder graph makes later starts faster.
- **Threads**: the hotkey handler only sends messages. One worker thread owns the recording state machine; STT and cleanup run on separate threads.

## Native desktop

Murmur uses [Rune](https://github.com/anomalyco/rune) with [Rune UI](https://www.nishantg.com/project/rune-ui). The Rust app starts in the system tray. Opening Settings creates a Rune window. Closing it releases the window's GPU resources. The click-through recording overlay uses Rune's CPU renderer and never takes keyboard focus.

- `desktop/src/app.rs` runs recording, downloads, and file transcription. The UI calls Rust methods and receives typed events.
- `desktop/src/platform.rs` owns the tray, global shortcuts, single-instance messages, and startup registration on Windows.
- `desktop/src/desktop.rs` defines the window, navigation, and light and dark themes. The page views and overlay live in `desktop/src/desktop/`.
- `desktop/src/ui/` contains the Rune UI registry components and fonts. Keep the Rune revision and Cargo patches aligned with the [component library](https://github.com/NishantEC/rune-ui). The registry records the installed versions in `desktop/rune-ui.lock`.

Run `pnpm run dev --preview` to open a settings preview without starting the tray or models. Add `--scene dictionary --theme dark --snap tests/dictionary.png` to render a page without opening a window. Available scenes include `general`, `transcribe`, `history`, `cleanup`, `dictionary`, and `engine`.

## Third-party components

| Component | License |
| --- | --- |
| [Geist Mono](https://github.com/vercel/geist-font) | SIL Open Font License 1.1 |
| [Rune](https://github.com/anomalyco/rune) and [Rune UI](https://github.com/NishantEC/rune-ui) | MIT |
| [Python](https://www.python.org/) and [NumPy](https://numpy.org/) | PSF and BSD |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) through the [`ort`](https://github.com/pykeio/ort) crate | MIT (ONNX Runtime), MIT or Apache-2.0 (`ort`) |
| [DirectML](https://www.nuget.org/packages/Microsoft.AI.DirectML/1.15.4) (Microsoft) | Microsoft Software License Terms, which allow redistribution in applications that run on Windows |
| [NVIDIA Parakeet TDT 0.6B v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) (ONNX conversion by istupakov) | CC-BY-4.0 |
| [Eloq](https://github.com/jesubohr/Eloq) | Apache-2.0, see bundled notices |

Murmur includes Eloq and [llama.cpp](https://github.com/ggml-org/llama.cpp). It downloads Cohere Transcribe 2 Nano (528 MB) and [Qwen](https://huggingface.co/bartowski/Qwen_Qwen3-4B-Instruct-2507-GGUF) on first run and [Gemma](https://huggingface.co/ggml-org/gemma-3-1b-it-GGUF) only on request.

## License

MIT. See [LICENSE](LICENSE). The third-party components keep their own licenses.

---

<p align="center">
  <a href="https://murmur.jesubohr.dev">Website</a> ·
  <a href="https://github.com/jesubohr/murmur/releases">Releases</a> ·
  <a href="https://github.com/jesubohr/murmur/issues">Report an issue</a>
</p>
