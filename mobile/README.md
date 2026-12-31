# Murmur for Android 13 and newer

Murmur adds a floating icon and a notification shortcut to the keyboard you already use. The app bundles [Telegram TinyASR](speech.md). See [development and verification](DEVELOPMENT.md) for build instructions.

## Set up

1. Choose the app language, history preference, offline speech model and speech language. Review how accessibility access works. Open Android Accessibility settings and enable Murmur under installed or downloaded services. You can disable it there at any time.
2. Allow microphone access in Murmur. Turn on the floating icon, the notification or both. Allow notifications if you want the notification shortcut.
3. Place the cursor in a regular text field. Tap a shortcut, speak, then tap Stop. Drag the floating icon to move it. Cancel from the notification to discard a recording. Recordings end automatically after 60 seconds.
4. Check that your regular keyboard stays selected. If upgrading from the old preview with Murmur selected as your keyboard, choose your usual keyboard once in Android settings.

## Home

Use General to change the model, speech language, shortcuts or app language. System default follows Android, with English as the fallback. English and Spanish are also available in Android app language settings. Select Review setup to repeat the walkthrough.

History displays the last 100 dictations on this device, newest first. Select text to copy it. Turn off Save history to stop saving new text. Clear history removes all saved entries after confirmation. Audio is never stored. A history entry means Murmur sent text to the editor. Android does not confirm that the editor accepted it.

## How it works

The Android system binds DictationService after the user enables it. Its [accessibility input method](https://developer.android.com/reference/android/accessibilityservice/AccessibilityServiceInfo#FLAG_INPUT_METHOD_EDITOR) receives editor metadata and selection changes without replacing the selected keyboard. The service does not request window content or read surrounding text. The overlay uses TYPE_ACCESSIBILITY_OVERLAY. No draw-over-apps permission is required.

The shortcuts remain available across apps while the service is connected and the phone is unlocked. Murmur runs a low-importance foreground service with an ongoing notification so the shortcuts stay active after you swipe the app away from the recent apps view. Force stopping Murmur stops the service and removes the shortcuts until you enable accessibility access again. The microphone only starts after a user action with an eligible field. The service discards pending results when input ends, the editor restarts, the selection changes or the phone locks. It skips password and non-text fields. Some custom editors may reject insertion. Android does not return a success result from this commitText API. Murmur never retries automatically or changes the clipboard.

## Device checks

- Check the original keyboard remains selected before, during and after dictation. Test the app practice field and a separate notes app.
- Test each shortcut alone and together. Start with one and stop with the other. Check that the icon moves without activating the microphone.
- Switch fields, move the cursor, cancel, lock the phone and disable the service during capture and inference. Verify zero unintended insertions.
- Test a password field, silence, denied permissions, notification channel blocking, process recreation and airplane mode. Use synthetic text only.
- Swipe Murmur away from the recent apps view and check that the floating icon and notification shortcut stay active. Force stop the app and check that both disappear.
- Review the accessibility disclosure and Play distribution requirements before publication.
