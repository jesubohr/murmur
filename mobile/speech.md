# Offline speech on Android

Murmur bundles [Telegram TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) with Silero VAD and TinyLID. The three included models cover English, Spanish, Italian and Portuguese (en-es-it-pt), French and German (fr-de), and English, Russian and Ukrainian (en-ru-uk). Auto-detect chooses among the languages in the active model. Picking a language bypasses detection. Switching models keeps a supported choice and otherwise restores Auto-detect.

The pinned [upstream revision](https://github.com/dkaraush/tinyasr/tree/c2e03f26442ab2e4b9e14c3919a85eede2f86d84) supplies the Rust runtime and compressed model files. The build fetches only the files listed in [tinyasr.lock](tinyasr.lock) and checks their Git object IDs. The Android app requires no model download. The model is removed with the app. Desktop models are independent.

Murmur captures up to 60 seconds of 16 kHz mono audio. On Stop, the worker converts PCM16 to normalized float samples. The JNI bridge loads the assets on first use and keeps only the active speech model in memory. TinyASR splits the recording into utterances and returns timed words. Murmur inserts the resulting text only if the session is still active. Cancel suppresses delivery. Inference already in progress may finish in the background.

Use [the emulator check](DEVELOPMENT.md) for raw recognition. Review the actual words and punctuation. Test real speech in each language on a phone before release. Also test short phrases, silence, accents, repeated recordings, memory pressure and app switching.
