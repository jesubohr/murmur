package dev.murmur.keyboard

import android.content.Context
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import android.os.Handler
import android.os.Looper
import java.util.concurrent.Executors
import android.content.res.AssetManager
import org.json.JSONArray
import kotlin.math.abs

class Speech(private val context: Context) {
    private val main = Handler(Looper.getMainLooper())
    @Volatile private var generation = 0
    @Volatile private var stopping = false

    fun start(onLevel: (Float) -> Unit, onResult: (String) -> Unit, onError: (String) -> Unit) {
        val id = ++generation
        stopping = false

        val language = context.getSharedPreferences("murmur", 0).getString("language", "auto")
        fun error(message: String) { main.post { if (id == generation) onError(message) } }

        TinyAsr.worker.execute {
            if (id != generation) return@execute
            try {
                val audio = ShortArray(16000 * 60)
                val channel = AudioFormat.CHANNEL_IN_MONO
                val encoding = AudioFormat.ENCODING_PCM_16BIT
                val size = AudioRecord.getMinBufferSize(16000, channel, encoding)
                val mic = AudioRecord(MediaRecorder.AudioSource.VOICE_RECOGNITION, 16000, channel, encoding, maxOf(size, 8192))
                var offset = 0
                var peak = 0
                try {
                    mic.startRecording()
                    check(mic.recordingState == AudioRecord.RECORDSTATE_RECORDING)
                    while (generation == id && !stopping && offset < audio.size) {
                        val n = mic.read(audio, offset, minOf(800, audio.size - offset))
                        check(n > 0)
                        var level = 0
                        for (i in offset until offset + n) level = maxOf(level, abs(audio[i].toInt()))
                        offset += n
                        peak = maxOf(peak, level)
                        main.post { if (id == generation && !stopping) onLevel(level / 32768f) }
                    }
                } finally { mic.release() }
                if (generation != id) return@execute
                if (offset < 4800 || peak < 492) return@execute error("No speech detected")
                val text = TinyAsr.transcribe(context, audio.copyOf(offset), language)
                if (text.isBlank()) error("No speech detected")
                else main.post { if (generation == id) onResult(text) }
            } catch (_: SecurityException) { error("Allow microphone access in Murmur") }
            catch (_: Exception) { error("Dictation failed. Check the microphone and model.") }
            catch (_: LinkageError) { error("Speech engine unavailable") }
        }
    }

    fun stop() { stopping = true }
    fun cancel() { generation++ }
    fun close() = cancel()
}

object TinyAsr {
    val worker = Executors.newSingleThreadExecutor()
    private external fun decode(assets: AssetManager, samples: FloatArray, language: Int): ByteArray

    @Synchronized fun transcribe(context: Context, audio: ShortArray, language: String?): String {
        System.loadLibrary("murmur_asr")
        val choice = when (language) { "en" -> 1; "es" -> 2; else -> 0 }
        val pcm = FloatArray(audio.size) { audio[it] / 32768f }
        val chunks = JSONArray(decode(context.assets, pcm, choice).toString(Charsets.UTF_8))
        return buildString {
            for (i in 0 until chunks.length()) {
                val words = chunks.getJSONArray(i)
                for (j in 0 until words.length()) {
                    val word = words.getJSONObject(j)
                    if (isNotEmpty() && !word.optBoolean("join")) append(' ')
                    append(word.getString("text"))
                }
            }
        }.trim()
    }
}
