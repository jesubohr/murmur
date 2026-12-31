# Offline speech on Android

Murmur bundles [Telegram TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) with Silero VAD and TinyLID. The selected model is en-es-it-pt. Auto chooses among English, Spanish, Italian and Portuguese. The English and Spanish settings bypass language detection.

The pinned [upstream revision](https://github.com/dkaraush/tinyasr/tree/c2e03f26442ab2e4b9e14c3919a85eede2f86d84) supplies the Rust runtime and compressed model files. The build fetches only the files listed in [tinyasr.lock](tinyasr.lock) and checks their Git object IDs. The Android app requires no model download. The model is removed with the app. Desktop models are independent.

The keyboard captures up to 60 seconds of 16 kHz mono audio. On Stop, the worker converts PCM16 to normalized float samples. The JNI bridge loads the assets on first use and retains the parsed models for the process lifetime. TinyASR splits the recording into utterances and returns timed words. The keyboard inserts the resulting text only if the session is still active. Cancel suppresses delivery. Inference already in progress may finish in the background.

Use [the emulator check](DEVELOPMENT.md) for raw recognition. Review the actual words and punctuation. Test real speech in each language on a phone before release. Also test short phrases, silence, accents, repeated recordings, memory pressure and app switching.
