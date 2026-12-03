package org.plentysoftware.notes

import android.content.Context
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectProtocol
import org.plentysoftware.connect.ConnectPull
import org.plentysoftware.connect.ConnectPush
import org.plentysoftware.share.Sharing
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
 * Each is shared the way you pick (see [NoteShares]): private to you unless you share it, or the folder it's in,
 * with the household or some people, each able to edit or only view. Notes kept on this phone only never go up.
 *
 * What's shared with you comes down as ordinary notes: a shared folder as its own folder ("Recipes · Emily"), a
 * note shared on its own into "From Emily", and the household's notes (made on the server's web page) into
 * Household. Change one you can edit and the change goes back up; the last change wins, and the server keeps the
 * one it replaced. A new note in someone's shared folder goes into their folder (if you can edit it), and one you
 * put in Household is the household's. View only ones can be read but not changed (a change made anyway is put back).
 */
object NotesSync {
    const val NOTES = "notes"
    const val HOUSEHOLD = "Household"
    private const val EVERY = 10 * 60 * 1000L
    private const val PULL = "notes-shared-v07"
    private val running = AtomicBoolean(false)
    private val json = Json { ignoreUnknownKeys = true }

    /**
     * Something shared with you, here: which record, where it is on this phone, the revision and text last in step,
     * whether it's view only, and (for their notes and folders) the server's copy, so a change keeps their folder.
     */
    @Serializable
    private data class Shared(
        val id: String, val path: String, val rev: Long, val hash: String, val view: Boolean, val owner: String, val share: String,
        val kind: String = "note", val folder: String? = null, val data: String = "",
    )

    fun isHousehold(path: String) = path == HOUSEHOLD || path.startsWith("$HOUSEHOLD/")

    /** Is this note (or folder) someone else's, shared with you? Those aren't sent up as yours. */
    fun isTheirs(context: Context, path: String): Boolean = isTheirs(load(context), path)

    private fun isTheirs(shared: Map<String, Shared>, path: String): Boolean =
        isHousehold(path) || shared.values.any { if (it.kind == "folder") path == it.path || path.startsWith(it.path + "/") else it.path == path }

    /** Whose it is, for notes and folders shared with you: their name, or null when it's yours. */
    fun ownerOf(context: Context, path: String): String? {
        val shared = load(context)
        val s = shared.values.firstOrNull { it.kind == "note" && it.path == path }
            ?: shared.values.firstOrNull { it.kind == "folder" && (path == it.path || path.startsWith(it.path + "/")) }
            ?: return if (isHousehold(path)) HOUSEHOLD else null
        if (s.owner == Connect.client(context).personId) return null
        return ownerName(context, s.owner)
    }

    /** Is this note view only (shared with you, but you can't change it)? A note in a view only folder is too. */
    fun viewOnly(context: Context, path: String): Boolean {
        val shared = load(context)
        shared.values.firstOrNull { it.kind == "note" && it.path == path }?.let { return it.view }
        return shared.values.any { it.kind == "folder" && it.view && path.startsWith(it.path + "/") }
    }

    /** Can new notes go in this folder? Not in someone's folder you can only view. */
    fun canAddTo(context: Context, folder: String): Boolean =
        load(context).values.none { it.kind == "folder" && it.view && (folder == it.path || folder.startsWith(it.path + "/")) }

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
                    shared(app, store)
                    pushOwn(app, store)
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

    // the server's ids can't hold every character a file name can, so name each note (and folder) by its path's hash
    private fun idOf(path: String) = ConnectProtocol.b64u(ConnectProtocol.sha256(path.toByteArray())).take(32)
    private fun folderIdOf(folder: String) = "f" + idOf(NoteShares.folderKey(folder)).take(31)

    /** Your own notes, and the folders you've shared, each shared its own way. */
    private fun pushOwn(context: Context, store: NoteStore) {
        val client = Connect.client(context)
        val prefix = (client.deviceId ?: return).take(12) + "."
        val shared = load(context)
        val pinned = store.pinned()
        val records = LinkedHashMap<String, JsonObject>()
        val shares = HashMap<String, String>()
        val folders = store.folders().toSet()
        // folders first, so the notes in them find them
        for (f in NoteShares.sharedFolders(context)) {
            if (f !in folders || isTheirs(shared, f) || NoteShares.isLocal(context, f)) continue
            val id = folderIdOf(f)
            records[id] = buildJsonObject {
                put("kind", "folder")
                put("name", f.substringAfterLast('/'))
                put("path", f)
            }
            shares[id] = NoteShares.shareOf(context, NoteShares.folderKey(f))
        }
        for (note in store.all()) {
            if (isTheirs(shared, note.path) || NoteShares.isLocal(context, note.path)) continue
            val id = idOf(note.path)
            val inFolder = NoteShares.sharedFolderOf(context, note.path)?.takeIf { folderIdOf(it) in records }
            val text = store.read(note.path)
            records[id] = buildJsonObject {
                put("title", note.path.substringAfterLast('/').removeSuffix(".md"))
                put("path", note.path)
                put("text", text)
                put("tags", buildJsonArray { note.tags.forEach { add(JsonPrimitive(it)) } })
                put("pinned", note.path in pinned)
                put("modified", note.modified)
                if (inFolder != null) put("folder", prefix + folderIdOf(inFolder))
            }
            shares[id] = if (inFolder != null) NoteShares.shareOf(context, NoteShares.folderKey(inFolder)) else NoteShares.shareOf(context, note.path)
        }
        ConnectPush(context, client).push(NOTES, records) { shares[it] ?: Sharing.PRIVATE }
        // what each of yours said when it went up, so a change someone else makes to it can come back down
        saveSent(context, records.filterKeys { !it.startsWith("f") }.map { (id, d) -> prefix + id to hash(d["text"]?.jsonPrimitive?.contentOrNull.orEmpty()) }.toMap())
    }

    private fun sentFile(context: Context) = File(context.filesDir, "notes_sent.json")

    private fun loadSent(context: Context): MutableMap<String, String> = try {
        val f = sentFile(context)
        if (!f.exists()) HashMap() else json.parseToJsonElement(f.readText()).jsonObject.mapValues { it.value.jsonPrimitive.content }.toMutableMap()
    } catch (_: Exception) {
        HashMap()
    }

    private fun saveSent(context: Context, map: Map<String, String>) {
        val f = sentFile(context)
        val tmp = File(f.parentFile, f.name + ".tmp")
        tmp.writeText(JsonObject(map.mapValues { JsonPrimitive(it.value) }).toString())
        tmp.renameTo(f)
    }

    /**
     * One of your own notes, changed or deleted by someone you shared it with (or its folder): the same here, unless
     * you've changed it since it last went up (then yours goes up and wins).
     */
    private fun theirChangeToYours(context: Context, store: NoteStore, ch: org.plentysoftware.connect.ConnectPull.Change, prefix: String, sent: MutableMap<String, String>) {
        val note = store.all().firstOrNull { prefix + idOf(it.path) == ch.id } ?: return
        val was = sent[ch.id] ?: return
        val local = store.read(note.path)
        if (hash(local) != was) return
        if (ch.deleted || ch.data == null) {
            store.trash(note.path)
            sent.remove(ch.id)
            return
        }
        val text = ch.data!!["text"]?.jsonPrimitive?.contentOrNull ?: return
        if (text == local) return
        store.write(note.path, text)
        sent[ch.id] = hash(text)
    }

    private fun hash(text: String) = ConnectProtocol.b64u(ConnectProtocol.sha256(text.toByteArray())).take(22)

    private fun ownerName(context: Context, owner: String): String = when (owner) {
        "household" -> HOUSEHOLD
        else -> Connect.client(context).people.toMap()[owner] ?: context.getString(R.string.nt_someone)
    }

    /** A folder name not taken by one of yours (yours keep their names; theirs get " 2"). */
    private fun freeFolder(store: NoteStore, wanted: String, mine: Set<String>): String {
        if (wanted !in mine) return wanted
        var n = 2
        while ("$wanted $n" in mine) n++
        return "$wanted $n"
    }

    private fun obj(s: String): JsonObject? = try {
        if (s.isEmpty()) null else json.parseToJsonElement(s).jsonObject
    } catch (_: Exception) {
        null
    }

    /** What's shared with you: what changed on the server comes down, then what changed here goes up. */
    private fun shared(context: Context, store: NoteStore) {
        val client = Connect.client(context)
        val me = client.personId
        try {
            learnAdmin(context, client.hello())
        } catch (_: Exception) {
        }
        val shared = load(context)

        // 1. down: the household's notes, and everyone else's shared with you
        val prefix = client.deviceId?.take(12)?.plus(".")
        val sent = loadSent(context)
        ConnectPull(context, client, PULL).pull(listOf(NOTES)) { changes ->
            val mine = store.folders().filter { !isTheirs(shared, it) }.toSet()
            for (ch in changes) {
                val known = shared[ch.id]
                var inYourFolder: String? = null
                if (ch.owner == me && known == null) {
                    if (prefix == null) continue
                    // your own, from this phone: the files here already, unless someone you shared it with changed it
                    if (ch.id.startsWith(prefix)) {
                        theirChangeToYours(context, store, ch, prefix, sent)
                        continue
                    }
                    // a note someone added to one of your shared folders: it goes in that folder here
                    val folder = ch.data?.get("folder")?.jsonPrimitive?.contentOrNull
                    val theirPath = ch.data?.get("path")?.jsonPrimitive?.contentOrNull
                    if (ch.deleted || folder == null || !folder.startsWith(prefix) || theirPath == null) continue // your other phones' notes
                    inYourFolder = theirPath.substringBeforeLast('/', "")
                }
                if (ch.deleted || ch.data == null) {
                    if (known != null) {
                        // gone from the server (or not shared with you any more): only kept if you changed it since
                        if (known.kind == "folder") {
                            store.deleteFolderIfEmpty(known.path)
                        } else if (store.exists(known.path) && hash(store.read(known.path)) == known.hash) {
                            store.delete(known.path)
                            known.path.substringBeforeLast('/', "").takeIf { it.isNotEmpty() && it != HOUSEHOLD }?.let { store.deleteFolderIfEmpty(it) }
                        }
                        shared.remove(ch.id)
                    }
                    continue
                }
                val d = ch.data!!
                val view = !Sharing.canEdit(ch.share, ch.owner, me) && !(ch.owner == "household" && admin(context))
                if (d["kind"]?.jsonPrimitive?.contentOrNull == "folder") {
                    val name = NoteStore.fileName(d["name"]?.jsonPrimitive?.contentOrNull ?: "Folder").removeSuffix(".md")
                    val wanted = freeFolder(store, "$name · ${ownerName(context, ch.owner)}", mine)
                    var dir = known?.path ?: wanted
                    if (known != null && known.path != wanted && wanted !in store.folders()) {
                        // renamed by its owner: renamed here too
                        store.renameFolder(known.path, wanted)
                        dir = wanted
                    }
                    store.makeFolder(dir)
                    shared[ch.id] = Shared(ch.id, dir, ch.rev, "", view, ch.owner, ch.share, "folder", null, d.toString())
                    continue
                }
                val text = d["text"]?.jsonPrimitive?.contentOrNull.orEmpty()
                val title = d["title"]?.jsonPrimitive?.contentOrNull ?: d["path"]?.jsonPrimitive?.contentOrNull?.substringAfterLast('/')?.removeSuffix(".md") ?: "Note"
                val folderId = d["folder"]?.jsonPrimitive?.contentOrNull
                val parent = folderId?.let { shared[it] }?.takeIf { it.kind == "folder" }
                val dir = when {
                    inYourFolder != null -> inYourFolder
                    parent != null -> {
                        // a folder inside their shared folder: the same here
                        val top = obj(parent.data)?.get("path")?.jsonPrimitive?.contentOrNull.orEmpty()
                        val theirs = d["path"]?.jsonPrimitive?.contentOrNull.orEmpty()
                        val sub = if (top.isNotEmpty() && theirs.startsWith("$top/")) theirs.removePrefix("$top/").substringBeforeLast('/', "") else ""
                        if (sub.isEmpty()) parent.path else "${parent.path}/$sub"
                    }
                    ch.owner == "household" -> HOUSEHOLD
                    known != null && isHousehold(known.path) -> HOUSEHOLD // shared with you before 0.7: stays where it was
                    else -> context.getString(R.string.nt_from_person, ownerName(context, ch.owner))
                }
                val wanted = "$dir/${NoteStore.fileName(title)}"
                val localChanged = known != null && store.exists(known.path) && hash(store.read(known.path)) != known.hash
                if (localChanged && !view) continue // yours goes up below, and wins
                var path = known?.path ?: store.unique(wanted)
                if (known != null && wanted != known.path) {
                    // renamed or moved by its owner: the same here
                    if (store.exists(known.path)) store.delete(known.path)
                    path = store.unique(wanted)
                }
                store.write(path, text)
                shared[ch.id] = Shared(ch.id, path, ch.rev, hash(text), view, ch.owner, ch.share, "note", folderId, d.toString())
            }
            save(context, shared)
        }
        saveSent(context, sent)

        // 2. up: notes of theirs changed (or deleted) here, and new notes put in their folders or Household
        val changes = ArrayList<JsonObject>()
        val order = ArrayList<String>()
        for (s in shared.values.toList()) {
            if (s.kind != "note") continue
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
                ConnectPull(context, client, PULL).reset()
                continue
            }
            changes.add(buildJsonObject {
                put("c", NOTES)
                put("id", s.id)
                put("base", s.rev)
                if (s.owner == "household") put("owner", "household")
                put("data", noteData(s.path, text, obj(s.data)))
            })
            order.add(s.id)
        }
        val knownPaths = shared.values.filter { it.kind == "note" }.map { it.path }.toSet()
        val folders = shared.values.filter { it.kind == "folder" }
        val fresh = store.all().filter { it.path !in knownPaths && isTheirs(shared, it.path) }
        for (n in fresh) {
            val folder = folders.firstOrNull { n.path.startsWith(it.path + "/") }
            if (folder != null && folder.view) continue // can't add to a view only folder (it stays only here)
            val id = "note_" + UUID.randomUUID().toString().replace("-", "").take(16)
            val text = store.read(n.path)
            val data = if (folder != null) {
                // in their folder, laid out the way theirs is
                val top = obj(folder.data)?.get("path")?.jsonPrimitive?.contentOrNull ?: folder.path
                buildJsonObject {
                    noteFields(this, top + n.path.removePrefix(folder.path), text)
                    put("folder", folder.id)
                }
            } else noteData(n.path, text, null)
            changes.add(buildJsonObject {
                put("c", NOTES)
                put("id", id)
                if (folder == null) {
                    put("owner", "household") // the household's when you're an admin; otherwise yours, shared with everyone
                    put("share", "household")
                }
                put("data", data)
            })
            order.add(id)
            shared[id] = Shared(id, n.path, 0, "", false, folder?.owner ?: "household", folder?.share ?: "household", "note", folder?.id, data.toString())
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
                    data = (changes[i]["data"] as? JsonObject)?.toString() ?: s.data,
                )
                // refused (view only, or not yours to delete): the server's copy comes back next time
                else -> {
                    if (s.rev == 0L) shared.remove(id) else shared[id] = s.copy(hash = "")
                    ConnectPull(context, client, PULL).reset()
                }
            }
        }
        save(context, shared)
    }

    private fun noteFields(b: kotlinx.serialization.json.JsonObjectBuilder, path: String, text: String) = with(b) {
        put("title", path.substringAfterLast('/').removeSuffix(".md"))
        put("path", path)
        put("text", text)
        put("tags", buildJsonArray { NoteStore.tags(text).forEach { add(JsonPrimitive(it)) } })
    }

    /** A note to send: the server's copy (so it stays in their folder, laid out their way) with the new title and text. */
    private fun noteData(path: String, text: String, theirs: JsonObject?) = buildJsonObject {
        val title = path.substringAfterLast('/').removeSuffix(".md")
        theirs?.forEach { (k, v) -> if (k !in setOf("title", "path", "text", "tags")) put(k, v) }
        val theirPath = theirs?.get("path")?.jsonPrimitive?.contentOrNull
        noteFields(this, if (theirPath != null) theirPath.substringBeforeLast('/', "").let { if (it.isEmpty()) "$title.md" else "$it/$title.md" } else path, text)
        if (theirs == null) put("household", true)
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

    /** A note was renamed or moved here: still in step with the same note on the server. */
    fun moved(context: Context, from: String, to: String) {
        val shared = load(context)
        val s = shared.values.firstOrNull { it.kind == "note" && it.path == from } ?: return
        shared[s.id] = s.copy(path = to)
        save(context, shared)
    }

    /** A folder was renamed or moved here: what's in it (and it, if it's theirs) stays in step. */
    fun folderMoved(context: Context, from: String, to: String) {
        val shared = load(context)
        var changed = false
        for (s in shared.values.toList()) {
            val p = when {
                s.path == from -> to
                s.path.startsWith("$from/") -> to + s.path.removePrefix(from)
                else -> continue
            }
            shared[s.id] = s.copy(path = p)
            changed = true
        }
        if (changed) save(context, shared)
    }

    /** Left the server: what was shared with you stays as your own notes; nothing is in step any more. */
    fun forget(context: Context) {
        file(context).delete()
        ConnectPull(context, Connect.client(context), PULL).reset()
        NoteShares.forgetShares(context)
    }
}
