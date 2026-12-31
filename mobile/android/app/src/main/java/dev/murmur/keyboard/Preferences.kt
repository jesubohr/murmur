package dev.murmur.keyboard

import android.content.SharedPreferences
import org.json.JSONArray
import org.json.JSONObject

val models = listOf("en-es-it-pt", "fr-de", "en-ru-uk")

fun SharedPreferences.model() = getString("model", null)?.takeIf { it in models } ?: models.first()

fun SharedPreferences.language(model: String) =
    getString("language", null)?.takeIf { it in model.split('-') } ?: "auto"

fun SharedPreferences.chooseModel(id: String) {
    if (id in models) edit().putString("model", id).putString("language", language(id)).apply()
}

object History {
    private const val limit = 100

    fun read(prefs: SharedPreferences) = JSONArray(prefs.getString("history", "[]"))

    @Synchronized fun append(prefs: SharedPreferences, text: String) {
        if (!prefs.getBoolean("saveHistory", true) || text.isBlank()) return
        val items = read(prefs)
        while (items.length() >= limit) items.remove(0)
        items.put(JSONObject().put("time", System.currentTimeMillis()).put("text", text))
        prefs.edit().putString("history", items.toString()).apply()
    }

    @Synchronized fun clear(prefs: SharedPreferences) {
        prefs.edit().remove("history").apply()
    }
}
