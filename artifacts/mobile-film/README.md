# Murmur for Android

These English editions run 24 seconds at 60 fps. The landscape cut brings the input and keyboard forward. The portrait cut shows the conversation, map and checklist above them.

## Rebuild

Extract this folder to artifacts/mobile-film in the Murmur workspace. Run .\build.ps1 there with PowerShell, uv, FFmpeg, FFprobe and an OpenGL 3.3 driver. Keep the original desktop film music file at ../murmur-film/media/liquid-flame.wav. The package uses local project assets and does not download media. The script generates the mix, both masters and decoded review sheets under work. The delivered masters are separate.

For a short proof after building audio, run the following command.

    work/env/Scripts/python.exe film.py work/proof.mp4 --portrait --scale .5 --start 180 --end 530

Edit the camera and type in film.py, the cloud in cloud.frag and audio cues in score.py. Frames 0–179 introduce the Android version. Frames 180–629 show the shortcut and a reply. Frames 630–899 move from the cloud tunnel to three input fields. Frames 900–1199 bring the clouds together and turn the waveform into a lock. Frames 1200–1439 close on the meadow.

## Material and limits

Adapted from the local Murmur desktop film. The Android icon comes from mobile/icon.png. The shortcuts follow mobile/android/app/src/main/java/dev/murmur/keyboard/DictationService.kt. These are animated reconstructions with fictional content, compressed processing time and illustrative speech captions, timing cues and waveform. The app inserts the result after Stop. No message was sent. This film does not measure recognition accuracy or latency.

The meadow comes from web/img/meadow.webp. DM Sans, Geist Mono and Inter are available in desktop/src/ui. The voice uses the project’s Kokoro af_heart sample in web/audio/meet.mp3, edited at the hesitation and before the correction. See web/audio/README.md. The effects use the original film’s synthesis with new tap and speech timing.

Music is Liquid Flame by Of Far Different Nature (CC0 1.0), https://opengameart.org/content/liquid-flame. The existing local recording supplies the desktop film’s 120 BPM arrangement, with ducking, section edits and an echo tail. Third-party media is excluded from the source archive.
