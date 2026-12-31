package dev.murmur.keyboard

import android.Manifest.permission.*
import android.content.*
import android.net.Uri
import android.os.Build
import android.provider.Settings

import android.app.NotificationManager

import com.facebook.react.ReactPackage
import com.facebook.react.bridge.*
import com.facebook.react.uimanager.ViewManager



class MurmurPackage : ReactPackage {
    override fun createNativeModules(c: ReactApplicationContext) = listOf(MurmurModule(c))
    override fun createViewManagers(c: ReactApplicationContext) = emptyList<ViewManager<*, *>>()
}

class MurmurModule(private val c: ReactApplicationContext) : ReactContextBaseJavaModule(c) {
    override fun getName() = "Murmur"
    private val prefs = c.getSharedPreferences("murmur", 0)

    @ReactMethod fun status(p: Promise) {

        p.resolve(Arguments.createMap().apply {
            putBoolean("connected", DictationService.connected)

            putBoolean("microphone", c.checkSelfPermission(RECORD_AUDIO) == 0)

            putBoolean("notifications", c.getSystemService(NotificationManager::class.java).areNotificationsEnabled())
            for (key in listOf("floating", "notification")) putBoolean(key, prefs.getBoolean(key, false))
            putString("model", "ready")
            putString("language", prefs.getString("language", "auto"))
        })
    }
    @ReactMethod fun setOption(key: String, value: String) {
        when(key) {
            "language" -> prefs.edit().putString(key, value).apply()
            "floating", "notification" -> prefs.edit().putBoolean(key, value.toBoolean()).apply()
        }
    }
    @ReactMethod fun action(name: String) {
        val a = c.currentActivity ?: return
        a.runOnUiThread {
            val uri = Uri.parse("package:" + c.packageName)
            when(name) {
                "accessibility" -> a.startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))


                "microphone" -> a.requestPermissions(arrayOf(RECORD_AUDIO), 91)
                "notifications" -> if (Build.VERSION.SDK_INT >= 33 && c.checkSelfPermission(POST_NOTIFICATIONS) != 0)
                    a.requestPermissions(arrayOf(POST_NOTIFICATIONS), 92)
                    else a.startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, c.packageName))
                "settings" -> a.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, uri))

            }
        }
    }
}


