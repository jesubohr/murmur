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
            val bytes = File(targetContext.filesDir, "sample.pcm").readBytes()
            val samples = ShortArray(bytes.size / 2)
            ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer().get(samples)
            TinyAsr.transcribe(targetContext, samples, "auto").also { check(it.isNotBlank()) }
        }
        report.putString("stream", result.getOrElse { it.stackTraceToString() })
        finish(if (result.isSuccess) -1 else 0, report)
    }
}

