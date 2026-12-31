package dev.murmur.keyboard

import android.Manifest.permission.*
import android.content.*
import android.net.Uri
import android.os.LocaleList
import android.app.LocaleManager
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

    private val locales get() = c.getSystemService(LocaleManager::class.java)

    @ReactMethod fun status(p: Promise) {

        p.resolve(Arguments.createMap().apply {
            putBoolean("connected", DictationService.connected)

            putBoolean("microphone", c.checkSelfPermission(RECORD_AUDIO) == 0)

            putBoolean("notifications", c.getSystemService(NotificationManager::class.java).areNotificationsEnabled())
            for (key in listOf("floating", "notification")) putBoolean(key, prefs.getBoolean(key, false))
            val model = prefs.model()
            putString("model", model)
            putArray("models", Arguments.fromList(models))
            putString("language", prefs.language(model))
            putString("appLanguage", locales.applicationLocales[0]?.language ?: "system")
            putString("systemLanguage", locales.systemLocales[0]?.language ?: "en")
            putBoolean("completed", prefs.getBoolean("completed", false))
            putBoolean("saveHistory", prefs.getBoolean("saveHistory", true))
            putString("history", History.read(prefs).toString())
        })
    }
    @ReactMethod fun setOption(key: String, value: String) {
        when(key) {
            "model" -> prefs.chooseModel(value)
            "appLanguage" -> locales.applicationLocales = when (value) {
                "en", "es" -> LocaleList.forLanguageTags(value)
                else -> LocaleList.getEmptyLocaleList()
            }
            "clearHistory" -> History.clear(prefs)
            "language" -> prefs.edit().putString(key, value).apply()
            "completed", "saveHistory", "floating", "notification" -> prefs.edit().putBoolean(key, value.toBoolean()).apply()
        }
    }
    @ReactMethod fun practiceFocused(focused: Boolean) {
        c.runOnUiQueueThread { DictationService.practiceFocused = focused }
    }

    @ReactMethod fun action(name: String) {
        val a = c.currentActivity ?: return
        a.runOnUiThread {
            val uri = Uri.parse("package:" + c.packageName)
            when(name) {
                "accessibility" -> a.startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))
                "notifications" -> a.startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, c.packageName))
                "settings" -> a.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, uri))

            }
        }
    }
}

