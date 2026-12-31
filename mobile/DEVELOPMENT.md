# Android development

The preview build bundles JavaScript and uses a local debug signing key. Do not distribute it as a production release.

## Build on Windows

Use Node 25, pnpm 12, JDK 21, Android SDK and build tools 37, NDK 27.1.12297006 and CMake 3.22.1. Set ANDROID_HOME and JAVA_HOME. From this directory run the following commands.

```powershell
pnpm install --frozen-lockfile
rustup target add aarch64-linux-android x86_64-linux-android
node fetch-tinyasr.mjs
pnpm exec tsc --noEmit
Set-Location android
.\gradlew.bat :app:assemblePreview
adb install -r app/build/outputs/apk/preview/app-preview.apk
```

For an ARM64 phone build, run `.\gradlew.bat :app:assemblePreview -PreactNativeArchitectures=arm64-v8a` from the Android directory. This writes to the same preview APK path. Omit the architecture option to include x86_64 for the emulator.

The fetch script verifies the pinned TinyASR source and model files. The APK includes the speech model, language detector and voice activity detector for offline use.

## Test recognition in isolation

Install a debug build on a disposable emulator. The check sends a 16 kHz PCM fixture to the debug app and invokes the same TinyASR bridge used by the accessibility service. The check exercises model changes, language fallback and history retention with isolated preferences. Review the printed words. The French and German model uses the debug-only french.pcm fixture (16 kHz mono PCM16). It uses Windows SpeechSynthesizer with the English voice reading “Bone jour, jeuh voo dray. Mare see bow coo. Bone jour nay.” The test checks for “merci”. Use native speech for accuracy testing.

```powershell
.\android\gradlew.bat -p android :app:assembleDebug -PreactNativeArchitectures=x86_64
adb -s emulator-5580 install -r android/app/build/outputs/apk/debug/app-debug.apk
.\check-speech.ps1 -Serial emulator-5580
```

For interactive debug builds run `pnpm start` and `adb reverse tcp:8081 tcp:8081`. Use the preview variant to test with Metro disconnected. Check permission denial, keeping the same keyboard, cancellation and duplicate actions against the [test matrix](README.md#device-checks).



