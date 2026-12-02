package family.plenty.notes

import android.content.Context
import family.plenty.connect.Connect
import family.plenty.connect.ConnectProtocol
import family.plenty.connect.ConnectPull
import family.plenty.connect.ConnectPush
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.fossify.commons.helpers.ensureBackgroundThread
import java.io.File
import java.util.UUID
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Notes and Plenty Connect.
 *
 * Your own notes go up (only what changed), so the household server keeps a copy, with old versions kept 30 days.
 * They're private to you on the server.
 *
 * The household's notes (made on the server's web page, or shared with you) come down into a Household folder, as
 * ordinary notes. Change one and the change goes back up; the last change wins, and the server keeps the one it
 * replaced. A note you put in the Household folder yourself is shared with the household too. Notes shared view only
 * can be read here but not changed (a change made anyway is put back to the server's copy).
 */
object NotesSync {
    const val NOTES = "notes"
    const val HOUSEHOLD = "Household"
    private const val EVERY = 10 * 60 * 1000L
    private val running = AtomicBoolean(false)
    private val json = Json { ignoreUnknownKeys = true }

    /** A household note here: which record it is, the revision and text last in step, and whether it's view only. */
    @Serializable
    private data class Shared(val id: String, val path: String, val rev: Long, val hash: String, val view: Boolean, val owner: String, val share: String)

    fun isHousehold(path: String) = path == HOUSEHOLD || path.startsWith("$HOUSEHOLD/")

    /** Is this note view only (shared with you, but you can't change it)? */
    fun viewOnly(context: Context, path: String) = load(context).values.any { it.path == path && it.view }

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY) || !running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                if (Connect.sends(app, NOTES)) {
                    val store = NoteStore(app)
                    household(app, store)
                    val pinned = store.pinned()
                    val records = store.all().filter { !isHousehold(it.path) }.associate { note ->
                        // the server's ids can't hold every character a file name can, so name each note by its path's hash
                        ConnectProtocol.b64u(ConnectProtocol.sha256(note.path.toByteArray())).take(32) to buildJsonObject {
                            put("path", note.path)
                            put("text", store.read(note.path))
                            put("tags", buildJsonArray { note.tags.forEach { add(JsonPrimitive(it)) } })
                            put("pinned", note.path in pinned)
                            put("modified", note.modified)
                        }
                    }
                    ConnectPush(app, Connect.client(app)).push(NOTES, records)
                }
                Connect.setLastSync(app, System.currentTimeMillis())
                null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
        }
    }

    private fun hash(text: String) = ConnectProtocol.b64u(ConnectProtocol.sha256(text.toByteArray())).take(22)

    /** The Household folder: what changed on the server comes down, then what changed here goes up. */
    private fun household(context: Context, store: NoteStore) {
        val client = Connect.client(context)
        val me = client.personId
        try {
            learnAdmin(context, client.hello())
        } catch (_: Exception) {
        }
        val shared = load(context)

        // 1. down: the household's notes, and anyone else's shared with you
        ConnectPull(context, client, "notes-household").pull(listOf(NOTES)) { changes ->
            for (ch in changes) {
                val known = shared[ch.id]
                if (ch.owner == me && known == null) continue // your own: they're the files here already
                if (ch.deleted || ch.data == null) {
                    if (known != null) {
                        // gone from the server (or not shared with you any more): only kept if you changed it since
                        if (store.exists(known.path) && hash(store.read(known.path)) == known.hash) store.delete(known.path)
                        shared.remove(ch.id)
                    }
                    continue
                }
                val d = ch.data!!
                val text = d["text"]?.jsonPrimitive?.contentOrNull.orEmpty()
                val title = d["title"]?.jsonPrimitive?.contentOrNull ?: d["path"]?.jsonPrimitive?.contentOrNull?.substringAfterLast('/')?.removeSuffix(".md") ?: "Note"
                val view = ch.share.endsWith(":view") && !(ch.owner == "household" && admin(context))
                var path = known?.path ?: store.unique("$HOUSEHOLD/${NoteStore.fileName(title).removeSuffix(".md")}.md")
                // renamed on the server: rename here (unless you've changed it since)
                val wanted = "$HOUSEHOLD/${NoteStore.fileName(title)}"
                val localChanged = known != null && store.exists(known.path) && hash(store.read(known.path)) != known.hash
                if (localChanged && !view) continue // yours goes up below, and wins
                if (known != null && wanted != known.path) {
                    if (store.exists(known.path)) store.delete(known.path)
                    path = store.unique(wanted)
                }
                store.write(path, text)
                shared[ch.id] = Shared(ch.id, path, ch.rev, hash(text), view, ch.owner, ch.share)
            }
            save(context, shared)
        }

        // 2. up: household notes changed (or deleted) here, and new notes put in the Household folder
        val changes = ArrayList<JsonObject>()
        val order = ArrayList<String>()
        for (s in shared.values.toList()) {
            val exists = store.exists(s.path)
            if (!exists) {
                if (!s.view) {
                    changes.add(buildJsonObject { put("c", NOTES); put("id", s.id); put("base", s.rev); put("deleted", true) })
                    order.add(s.id)
                }
                continue
            }
            val text = store.read(s.path)
            if (hash(text) == s.hash) continue
            if (s.view) {
                // view only: put the server's copy back next time
                ConnectPull(context, client, "notes-household").reset()
                continue
            }
            changes.add(buildJsonObject {
                put("c", NOTES)
                put("id", s.id)
                put("base", s.rev)
                if (s.owner == "household") put("owner", "household")
                put("data", noteData(s.path, text))
            })
            order.add(s.id)
        }
        val knownPaths = shared.values.map { it.path }.toSet()
        val fresh = store.all().filter { isHousehold(it.path) && it.path !in knownPaths }
        for (n in fresh) {
            val id = "note_" + UUID.randomUUID().toString().replace("-", "").take(16)
            val text = store.read(n.path)
            changes.add(buildJsonObject {
                put("c", NOTES)
                put("id", id)
                put("owner", "household") // the household's when you're an admin; otherwise yours, shared with everyone
                put("share", "household")
                put("data", noteData(n.path, text))
            })
            order.add(id)
            shared[id] = Shared(id, n.path, 0, "", false, "household", "household")
        }
        if (changes.isEmpty()) {
            save(context, shared)
            return
        }
        val body = buildJsonObject {
            put("lastWins", true)
            put("changes", JsonArray(changes))
        }
        val results = client.call("POST", "/api/v1/sync", body).jsonObject["results"]?.jsonArray ?: JsonArray(emptyList())
        results.forEachIndexed { i, e ->
            val r = e.jsonObject
            val id = order.getOrNull(i) ?: return@forEachIndexed
            val s = shared[id] ?: return@forEachIndexed
            val ok = r["ok"]?.jsonPrimitive?.booleanOrNull == true
            val wasDelete = (changes[i]["deleted"] as? JsonPrimitive)?.booleanOrNull == true
            when {
                ok && wasDelete -> shared.remove(id)
                ok -> shared[id] = s.copy(
                    rev = r["rev"]?.jsonPrimitive?.longOrNull ?: s.rev,
                    hash = hash(store.read(s.path)),
                    owner = r["owner"]?.jsonPrimitive?.contentOrNull ?: s.owner,
                    share = r["share"]?.jsonPrimitive?.contentOrNull ?: s.share,
                )
                // refused (view only, or not yours to delete): the server's copy comes back next time
                else -> {
                    if (s.rev == 0L) shared.remove(id) else shared[id] = s.copy(hash = "")
                    ConnectPull(context, client, "notes-household").reset()
                }
            }
        }
        save(context, shared)
    }

    private fun noteData(path: String, text: String) = buildJsonObject {
        val title = path.substringAfterLast('/').removeSuffix(".md")
        put("title", title)
        put("path", path)
        put("text", text)
        put("tags", buildJsonArray { NoteStore.tags(text).forEach { add(JsonPrimitive(it)) } })
        put("household", true)
    }

    private fun admin(context: Context) = context.getSharedPreferences("plenty_notes_sync", Context.MODE_PRIVATE).getBoolean("admin", false)

    /** From the last hello: whether you're an admin (admins can change every household note). */
    fun learnAdmin(context: Context, hello: JsonObject) {
        val admin = ((hello["you"] as? JsonObject)?.get("person") as? JsonObject)?.get("admin")?.jsonPrimitive?.booleanOrNull == true
        context.getSharedPreferences("plenty_notes_sync", Context.MODE_PRIVATE).edit().putBoolean("admin", admin).apply()
    }

    private fun file(context: Context) = File(context.filesDir, "household_notes.json")

    private fun load(context: Context): MutableMap<String, Shared> = try {
        val f = file(context)
        if (!f.exists()) HashMap() else json.decodeFromString<List<Shared>>(f.readText()).associateBy { it.id }.toMutableMap()
    } catch (_: Exception) {
        HashMap()
    }

    private fun save(context: Context, map: Map<String, Shared>) {
        val f = file(context)
        val tmp = File(f.parentFile, f.name + ".tmp")
        tmp.writeText(json.encodeToString(kotlinx.serialization.builtins.ListSerializer(Shared.serializer()), map.values.toList()))
        tmp.renameTo(f)
    }

    /** Left the server: the household notes stay as your own notes; nothing is in step any more. */
    fun forget(context: Context) {
        file(context).delete()
        ConnectPull(context, Connect.client(context), "notes-household").reset()
    }
}
