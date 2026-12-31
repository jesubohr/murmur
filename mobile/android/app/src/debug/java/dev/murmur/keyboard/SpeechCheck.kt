package dev.murmur.keyboard

import android.app.Instrumentation
import android.os.Bundle


import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder

class SpeechCheck : Instrumentation() {
    override fun onCreate(arguments: Bundle?) { start() }
    override fun onStart() {
        val report = Bundle()
        val result = runCatching {
            fun pcm(bytes: ByteArray) = ShortArray(bytes.size / 2).also {
                ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer().get(it)
            }
            val samples = pcm(File(targetContext.filesDir, "sample.pcm").readBytes())
            val french = targetContext.assets.open("french.pcm").use { pcm(it.readBytes()) }
            val prefs = targetContext.getSharedPreferences("speech-check", 0)
            prefs.edit().clear().putString("language", "es").apply()
            prefs.chooseModel("fr-de")
            check(prefs.language(prefs.model()) == "auto")
            prefs.edit().putString("language", "de").apply()
            check(prefs.language(prefs.model()) == "de")
            repeat(101) { History.append(prefs, it.toString()) }
            val history = History.read(prefs)
            check(history.length() == 100 && history.getJSONObject(0).getString("text") == "1")
            History.clear(prefs)
            prefs.edit().putBoolean("saveHistory", false).apply()
            History.append(prefs, "private")
            check(History.read(prefs).length() == 0)
            models.plus(models.first()).joinToString("\n") { id ->
                val language = if (id == models.first()) "auto" else id.substringBefore('-')
                val audio = if (id == "fr-de") french else samples
                val text = TinyAsr.transcribe(targetContext, audio, language, id)
                check(text.isNotBlank()) { "No text for $id" }
                if (id == "fr-de") check(text.contains("merci", ignoreCase = true)) { text }
                "$id ($language) $text"
            }
        }
        report.putString("stream", result.getOrElse { it.stackTraceToString() })
        finish(if (result.isSuccess) -1 else 0, report)
    }
}

