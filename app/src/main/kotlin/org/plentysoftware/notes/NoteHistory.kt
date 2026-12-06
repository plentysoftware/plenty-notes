package org.plentysoftware.notes

import android.content.Context
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import org.plentysoftware.connect.Connect
import java.io.File

/**
 * Old versions of a note, to look at or put back.
 *
 * Two places keep them: this phone (a copy of the note as it was, at most every 10 minutes while you write, kept
 * 30 days, 50 per note, in the app's own files where nothing else can read them), and Plenty Connect, which keeps
 * every version it's sent for 30 days. A locked note's old versions are locked too.
 */
object NoteHistory {
    private const val DIR = "note_history"
    private const val EVERY = 10 * 60 * 1000L
    private const val KEEP = 50
    private const val DAYS = 30L

    /**
     * One old version: when it was saved, its text, and who changed it (null: this phone). From Plenty Connect 0.20.0
     * the server also says who that was and on which phone ([byName], [deviceName]: "Sarah", "Pixel 8"); older servers
     * leave them out.
     */
    class Version(
        val at: Long, val text: String, val by: String?, val fromServer: Boolean,
        val byName: String? = null, val deviceName: String? = null,
    )

    private fun dir(context: Context, path: String) = File(File(context.filesDir, DIR), NotesSync.idOf(path))

    /**
     * Before a note is saved with new text: what it said until now is kept, if the last copy is more than 10 minutes
     * old (so a long writing session keeps a few, not hundreds). [always]: kept whatever the time (a change from your
     * other phone replacing what this one had). Call from a background thread.
     */
    fun keep(context: Context, path: String, before: String, now: Long = System.currentTimeMillis(), always: Boolean = false) {
        if (before.isBlank()) return
        try {
            val d = dir(context, path)
            val old = d.listFiles()?.filter { it.name.endsWith(".md") }?.sortedByDescending { it.name } ?: emptyList()
            val last = old.firstOrNull()
            val lastAt = last?.name?.removeSuffix(".md")?.toLongOrNull() ?: 0L
            if (!always && now - lastAt < EVERY) return
            if (last != null && last.readText() == before) return
            d.mkdirs()
            File(d, "$now.md").writeText(before)
            val cutoff = now - DAYS * 24 * 3600_000L
            (listOf(File(d, "$now.md")) + old).drop(KEEP).forEach { it.delete() }
            old.filter { (it.name.removeSuffix(".md").toLongOrNull() ?: 0L) < cutoff }.forEach { it.delete() }
        } catch (_: Exception) {
        }
    }

    /** The copies kept on this phone, newest first. */
    fun onPhone(context: Context, path: String): List<Version> {
        val cutoff = System.currentTimeMillis() - DAYS * 24 * 3600_000L
        return dir(context, path).listFiles()?.mapNotNull { f ->
            val at = f.name.removeSuffix(".md").toLongOrNull() ?: return@mapNotNull null
            if (at < cutoff) {
                f.delete()
                return@mapNotNull null
            }
            Version(at, f.readText(), null, false)
        }?.sortedByDescending { it.at } ?: emptyList()
    }

    /**
     * What Plenty Connect has kept, newest first. Empty when this phone isn't joined or the note isn't on the server
     * (kept on this phone only, or not sent yet). Throws when the server can't be reached. Call from a background thread.
     */
    fun onServer(context: Context, path: String): List<Version> {
        val client = Connect.client(context)
        if (!client.isJoined) return emptyList()
        val id = NotesSync.serverId(context, path) ?: return emptyList()
        val answer = try {
            client.call("GET", "/api/v1/history/${NotesSync.NOTES}/$id").jsonObject
        } catch (e: org.plentysoftware.connect.ConnectClient.ConnectException) {
            // not on the server (yet): nothing kept there
            if (e.status == 404) return emptyList()
            throw e
        }
        val me = client.deviceId
        return answer["versions"]?.jsonArray?.mapNotNull { e ->
            val v = e as? JsonObject ?: return@mapNotNull null
            val data = v["data"] as? JsonObject ?: return@mapNotNull null
            val text = data["text"]?.jsonPrimitive?.contentOrNull ?: return@mapNotNull null
            val saved = v["saved"]?.jsonPrimitive?.longOrNull ?: return@mapNotNull null
            val by = v["by"]?.jsonPrimitive?.contentOrNull
            val byName = (v["byName"] as? kotlinx.serialization.json.JsonPrimitive)?.contentOrNull?.trim()?.take(60)?.ifEmpty { null }
            val deviceName = (v["deviceName"] as? kotlinx.serialization.json.JsonPrimitive)?.contentOrNull?.trim()?.take(60)?.ifEmpty { null }
            Version(if (saved < 100_000_000_000L) saved * 1000 else saved, text, if (by == me) null else by, true, byName, deviceName)
        }.orEmpty()
    }

    /**
     * Who made a version, in words: "this phone", "Sarah, on Pixel 8", "you, on Work phone", "the Plenty Connect page",
     * or (a server older than 0.20.0) "another phone".
     */
    fun who(context: Context, v: Version): String = when {
        !v.fromServer || v.by == null -> context.getString(R.string.nh_this_phone)
        v.by == "web" -> context.getString(R.string.nh_web)
        // you, on your other phone
        v.byName != null && v.deviceName != null && v.byName == Connect.client(context).personName -> context.getString(R.string.nh_you_on, v.deviceName)
        v.byName != null && v.deviceName != null -> context.getString(R.string.nh_by_on, v.byName, v.deviceName)
        v.byName != null -> v.byName
        else -> context.getString(R.string.nh_other)
    }

    /** Both together, newest first, the same text only once. */
    fun all(local: List<Version>, server: List<Version>): List<Version> {
        val seen = HashSet<String>()
        return (local + server).sortedByDescending { it.at }.filter { seen.add(it.text) }
    }

    /** The note was renamed or moved: its old versions go with it. */
    fun moved(context: Context, from: String, to: String) {
        try {
            val a = dir(context, from)
            if (!a.exists()) return
            val b = dir(context, to)
            if (b.exists()) b.deleteRecursively()
            a.renameTo(b)
        } catch (_: Exception) {
        }
    }

    /** Everything kept on this phone (Reset, or what's stored). */
    fun size(context: Context): Long = File(context.filesDir, DIR).walkTopDown().filter { it.isFile }.sumOf { it.length() }

    fun clear(context: Context) {
        File(context.filesDir, DIR).deleteRecursively()
    }
}

/** Dates and times the way Settings > Format says (each starts from the region, and can be changed there). */
object NotesFormat {
    fun dateTime(context: Context, ms: Long): String {
        val region = org.plentysoftware.theme.PlentyRegion
        val pattern = region.dateFormat(context) + ", " + if (region.use24Hour(context)) "HH:mm" else "h:mm a"
        return try {
            java.text.SimpleDateFormat(pattern, java.util.Locale.getDefault()).format(java.util.Date(ms))
        } catch (_: Exception) {
            java.text.DateFormat.getDateTimeInstance(java.text.DateFormat.MEDIUM, java.text.DateFormat.SHORT).format(java.util.Date(ms))
        }
    }
}
