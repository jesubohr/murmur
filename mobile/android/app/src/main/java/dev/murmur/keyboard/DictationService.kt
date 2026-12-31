package dev.murmur.keyboard

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.InputMethod
import android.app.*
import android.content.*
import android.content.pm.ServiceInfo
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.os.*
import android.text.InputType.*
import android.util.Log
import android.view.*
import android.view.accessibility.AccessibilityEvent
import android.view.inputmethod.EditorInfo
import android.widget.*
import kotlin.math.*

class DictationService : AccessibilityService(), SharedPreferences.OnSharedPreferenceChangeListener {
    companion object {
        @Volatile private var instance: DictationService? = null
        val connected get() = instance != null
        var practiceFocused = false
            set(value) {
                field = value
                instance?.updateBubbleVisibility()
            }
        var appVisible = false
            set(value) {
                field = value
                instance?.updateBubbleVisibility()
            }
    }
    private val speech by lazy { Speech(this) }
    private val prefs by lazy { getSharedPreferences("murmur", 0) }
    private val notices by lazy { getSystemService(NotificationManager::class.java) }
    private val windows by lazy { getSystemService(WindowManager::class.java) }
    private val handler = Handler(Looper.getMainLooper())
    private val actionName = "dev.murmur.keyboard.CONTROL"
    private val channel = "dictation"
    private val keepAliveChannel = "background"
    private val keepAliveId = 42
    private var bubble: ImageButton? = null
    private fun updateBubbleVisibility() {
        bubble?.visibility = if (appVisible && !practiceFocused) View.GONE else View.VISIBLE
    }

    private var recording = false
    private var busy = false
    private var token = kotlin.random.Random.nextInt()
    private var selection = -1 to -1
    private val timeout = Runnable { if (recording) stop() }
    private fun dp(value: Int) = (resources.displayMetrics.density * value).roundToInt()
    private fun locked() = getSystemService(KeyguardManager::class.java).isDeviceLocked ||
        !getSystemService(PowerManager::class.java).isInteractive

    private val receiver = object : BroadcastReceiver() {
        override fun onReceive(c: Context, intent: Intent) {
            if (intent.action != actionName) { reset(); return }
            if (intent.getIntExtra("token", -1) != token) return
            if (intent.getBooleanExtra("cancel", false)) reset() else tap()
        }
    }

    override fun onServiceConnected() {
        if (instance === this) { render(); return }
        instance = this
        val filter = IntentFilter(actionName).apply {
            addAction(Intent.ACTION_SCREEN_OFF)
            addAction(Intent.ACTION_USER_PRESENT)
            addAction(Intent.ACTION_SCREEN_ON)
        }
        registerReceiver(receiver, filter, RECEIVER_NOT_EXPORTED)
        notices.createNotificationChannel(NotificationChannel(channel, getString(R.string.channel), NotificationManager.IMPORTANCE_LOW))
        keepAlive()
        prefs.registerOnSharedPreferenceChangeListener(this)
        render()
    }

    private fun keepAlive() {
        notices.createNotificationChannel(
            NotificationChannel(keepAliveChannel, getString(R.string.service), NotificationManager.IMPORTANCE_LOW).apply {
                setShowBadge(false)
                lockscreenVisibility = Notification.VISIBILITY_SECRET
            }
        )
        val notification = Notification.Builder(this, keepAliveChannel)
            .setSmallIcon(android.R.drawable.ic_btn_speak_now)
            .setContentTitle(getString(R.string.ready))
            .setContentText(getString(R.string.background))
            .setVisibility(Notification.VISIBILITY_SECRET)
            .setOngoing(true)
            .build()
        runCatching {
            startForeground(keepAliveId, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        }.onFailure {
            Log.w("Murmur", "Could not start foreground service", it)
        }
    }

    override fun onConfigurationChanged(newConfig: android.content.res.Configuration) {
        super.onConfigurationChanged(newConfig)
        if (connected) {
            keepAlive()
            render()
        }
    }

    override fun onSharedPreferenceChanged(p: SharedPreferences, key: String?) {
        if (key == "floating" || key == "notification") reset()
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) = Unit
    override fun onInterrupt() = reset()
    override fun onDestroy() {
        if (instance === this) {
            instance = null
            prefs.unregisterOnSharedPreferenceChangeListener(this)
            unregisterReceiver(receiver)
        }
        reset()
        runCatching { stopForeground(STOP_FOREGROUND_REMOVE) }
        notices.cancel(keepAliveId)
        super.onDestroy()
    }

    override fun onCreateInputMethod(): InputMethod = object : InputMethod(this) {
        override fun onStartInput(info: EditorInfo, restarting: Boolean) {
            super.onStartInput(info, restarting)
            selection = info.initialSelStart to info.initialSelEnd
            if (recording || busy) reset(getString(R.string.changed))
        }
        override fun onFinishInput() {
            if (recording || busy) reset()
            super.onFinishInput()
        }
        override fun onUpdateSelection(a: Int,b: Int,c: Int,d: Int,e: Int,f: Int) {
            if ((recording || busy) && selection != (c to d)) reset(getString(R.string.moved))
            selection = c to d
        }
    }

    private fun eligible(): Boolean {
        val type = inputMethod?.currentInputEditorInfo?.inputType ?: return false
        return type and TYPE_MASK_CLASS == TYPE_CLASS_TEXT &&
            type and TYPE_MASK_VARIATION !in listOf(TYPE_TEXT_VARIATION_PASSWORD,
                TYPE_TEXT_VARIATION_VISIBLE_PASSWORD, TYPE_TEXT_VARIATION_WEB_PASSWORD) &&
            inputMethod?.currentInputConnection != null && !locked()
    }

    private fun reset(message: String? = null) {
        speech.cancel()
        handler.removeCallbacks(timeout)
        recording = false
        busy = false
        render()
        if (message != null && connected && !locked()) Toast.makeText(this, message, Toast.LENGTH_SHORT).show()
    }

    private fun tap() {
        if (busy) { reset(); return }
        if (recording) { stop(); return }
        if (!eligible()) return reset(getString(R.string.field))
        if (checkSelfPermission(android.Manifest.permission.RECORD_AUDIO) != 0)
            return reset(getString(R.string.allow))
        recording = true
        render()
        handler.postDelayed(timeout, 60000)
        speech.start({}, { text ->
            val target = inputMethod?.currentInputConnection
            if (target != null && eligible()) {
                reset()
                target.commitText(text, 1, null)
                History.append(prefs, text)
            } else reset(getString(R.string.unavailable))
        }, { reset(it) })
    }

    private fun stop() {
        recording = false
        busy = true
        handler.removeCallbacks(timeout)
        speech.stop()
        render()
    }

    private fun render() {
        token++
        bubble?.let { runCatching { windows.removeView(it) } }
        bubble = null
        notices.cancel(41)
        if (!connected || locked()) return
        if (prefs.getBoolean("floating", false)) showBubble()
        if (prefs.getBoolean("notification", false) && notices.areNotificationsEnabled()) {
            fun control(cancel: Boolean) = PendingIntent.getBroadcast(this, token * 2 + if (cancel) 1 else 0,
                Intent(actionName).setPackage(packageName).putExtra("token", token).putExtra("cancel", cancel),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
            val builder = Notification.Builder(this, channel)
                .setSmallIcon(android.R.drawable.ic_btn_speak_now)
                .setContentTitle(if (recording) getString(R.string.listening) else if (busy) getString(R.string.transcribing) else getString(R.string.start))
                .setVisibility(Notification.VISIBILITY_SECRET)
                .setOngoing(true)
                .setContentIntent(control(busy))
            if (!busy) builder.addAction(Notification.Action.Builder(null, if (recording) getString(R.string.stop) else getString(R.string.start), control(false)).build())
            if (recording || busy) builder.addAction(Notification.Action.Builder(null, getString(R.string.cancel), control(true)).build())
            notices.notify(41, builder.build())
        }
    }

    private fun showBubble() {
        val bounds = windows.currentWindowMetrics.bounds
        val size = dp(56)
        val params = WindowManager.LayoutParams(size, size, WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE, android.graphics.PixelFormat.TRANSLUCENT).apply {
            gravity = Gravity.TOP or Gravity.START
            x = prefs.getInt("x", bounds.width() - size - dp(12))
            y = prefs.getInt("y", bounds.height() / 5)
        }
        val view = ImageButton(this).apply {
            setImageResource(if (recording || busy) android.R.drawable.ic_media_pause else R.drawable.murmur)
            setPadding(dp(5), dp(5), dp(5), dp(5))
            scaleType = ImageView.ScaleType.FIT_CENTER
            background = GradientDrawable().apply {
                shape = GradientDrawable.OVAL
                setColor(if (recording) Color.rgb(80,59,237) else Color.TRANSPARENT)
            }
            alpha = if (recording) 1f else .72f
            contentDescription = if (recording) getString(R.string.stop_dictation) else if (busy) getString(R.string.cancel_transcription) else getString(R.string.start)
            setOnClickListener { tap() }
        }
        var dx = 0f
        var dy = 0f
        var moved = false
        view.setOnTouchListener { v, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    dx = event.rawX - params.x
                    dy = event.rawY - params.y
                    moved = false
                }
                MotionEvent.ACTION_MOVE -> {
                    val x = (event.rawX - dx).roundToInt()
                    val y = (event.rawY - dy).roundToInt()
                    if (moved || abs(x - params.x) + abs(y - params.y) > ViewConfiguration.get(this).scaledTouchSlop) {
                        moved = true
                        params.x = x.coerceIn(0, max(0,bounds.width()-size))
                        params.y = y.coerceIn(0, max(0,bounds.height()-size))
                        windows.updateViewLayout(v, params)
                    }
                }
                MotionEvent.ACTION_UP -> if (!moved) v.performClick() else {
                    params.x = if (params.x < bounds.width()/2) 0 else bounds.width()-size
                    windows.updateViewLayout(v, params)
                    prefs.edit().putInt("x",params.x).putInt("y",params.y).apply()
                }
            }
            true
        }
        runCatching { windows.addView(view, params); bubble = view; updateBubbleVisibility() }
    }
}
