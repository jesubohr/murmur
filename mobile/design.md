# Android interaction design

Murmur keeps the system keyboard visible. The floating icon and quiet notification share one session. Both can be enabled at once. See [setup and test cases](README.md).

- Setup explains accessibility access before opening Android settings. Request microphone and notification permissions separately. The [TinyASR model](speech.md) ships with the app.
- The floating icon stays translucent while idle. Drag it to either edge. A tap starts dictation in the active text field. Tap again to stop.
- The notification provides Start dictation, Stop and Cancel. It never displays a transcript.
- Locking the phone removes both shortcuts and cancels capture. Unlocking restores the enabled shortcuts.
- If the field or selection changes, discard the result. Never paste from the clipboard, press Enter or send a message.
- Keep setup and practice accessible with large text, screen reader labels and light and dark themes.

The [original concept](concept.html) records the earlier keyboard-based interaction. The Android app now uses the accessibility input connection instead.
