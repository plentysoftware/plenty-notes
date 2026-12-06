package org.plentysoftware.notes

import android.content.Context
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectProblem
import org.plentysoftware.connect.ConnectProtocol
import org.plentysoftware.connect.ConnectPull
import org.plentysoftware.connect.ConnectPush
import org.plentysoftware.connect.ConnectRestore
import org.plentysoftware.share.ShareSheet
import org.plentysoftware.share.Sharing
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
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
 * What's shared with you comes down as ordinary notes: a shared folder as its own folder ("Recipes · Sarah"), a
 * note shared on its own into "From Sarah", and the household's notes (made on the server's web page) into
 * Household. Change one you can edit and the change goes back up; the last change wins, and the server keeps the
 * one it replaced. A new note in someone's shared folder goes into their folder (if you can edit it), and one you
 * put in Household is the household's. View only ones can be read but not changed (a change made anyway is put back).
 */
object NotesSync {
    const val NOTES = "notes"
    const val HOUSEHOLD = "Household"
    /** The ids of notes you put in Household or in someone's shared folder (not named after a phone). */
    private const val NEW_IN_THEIRS = "note_"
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
    fun isTheirs(context: Context, path: String): Boolean = isTheirs(cached(context), path)

    private fun isTheirs(shared: Map<String, Shared>, path: String): Boolean =
        isHousehold(path) || shared.values.any { if (it.kind == "folder") path == it.path || path.startsWith(it.path + "/") else it.path == path }

    /** Whose it is, for notes and folders shared with you: their name, or null when it's yours. */
    fun ownerOf(context: Context, path: String): String? {
        val shared = cached(context)
        val s = shared.values.firstOrNull { it.kind == "note" && it.path == path }
            ?: shared.values.firstOrNull { it.kind == "folder" && (path == it.path || path.startsWith(it.path + "/")) }
            ?: return if (isHousehold(path)) HOUSEHOLD else null
        if (s.owner == Connect.client(context).personId) return null
        return ownerName(context, s.owner)
    }

    /** Is this note view only (shared with you, but you can't change it)? A note in a view only folder is too. */
    fun viewOnly(context: Context, path: String): Boolean {
        val shared = cached(context)
        shared.values.firstOrNull { it.kind == "note" && it.path == path }?.let { return it.view }
        return shared.values.any { it.kind == "folder" && it.view && path.startsWith(it.path + "/") }
    }

    /** Can new notes go in this folder? Not in someone's folder you can only view. */
    fun canAddTo(context: Context, folder: String): Boolean =
        cached(context).values.none { it.kind == "folder" && it.view && (folder == it.path || folder.startsWith(it.path + "/")) }

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY) || !running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                // notes the server didn't keep, and why (too big, your space is full...): said on the Plenty Connect page
                val notKept = ArrayList<NotKept>()
                if (Connect.sends(app, NOTES)) {
                    val store = NoteStore(app)
                    // your own notes from an old install (a reinstall, the new app ID) or an old phone, back here first
                    ConnectRestore.run(app, client, Restore(app, store))
                    shared(app, store, notKept)
                    pushOwn(app, store, notKept)
                }
                Connect.setLastSync(app, System.currentTimeMillis())
                // notes that came down show on the home screen too
                NotesWidgets.refresh(app)
                notKeptWords(app, notKept)
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
        }
    }

    /** A note (or folder, or template) the server didn't keep: its name here and the server's reason. */
    internal class NotKept(val name: String, val problem: ConnectProblem)

    /**
     * What the server didn't keep, in plain words for the Plenty Connect page, or null when it kept everything:
     * "Not synced: “Trip”. This is too big to keep on your Plenty Connect server." (or "“Trip” and 2 more").
     */
    internal fun notKeptWords(context: Context, notKept: List<NotKept>): String? = notKeptWords(notKept,
        one = { name, why -> context.getString(R.string.ns_not_kept_one, name, why) },
        more = { name, others, why -> context.getString(R.string.ns_not_kept_more, name, others, why) },
    )

    /** [one]: (name, why). [more]: (a name, how many others, why), with the reason most of them share. */
    internal fun notKeptWords(notKept: List<NotKept>, one: (String, String) -> String, more: (String, Int, String) -> String): String? {
        if (notKept.isEmpty()) return null
        if (notKept.size == 1) return one(notKept[0].name, notKept[0].problem.words)
        val first = notKept.groupBy { it.problem.code }.maxBy { it.value.size }.value.first()
        return more(first.name, notKept.size - 1, first.problem.words)
    }

    /** A record's name for people: a note's or template's title, a folder's name. */
    private fun nameOf(data: JsonObject?, fallback: String): String =
        (data?.get("title") ?: data?.get("name"))?.let { (it as? JsonPrimitive)?.contentOrNull }?.takeIf { it.isNotBlank() }
            ?: (data?.get("path") as? JsonPrimitive)?.contentOrNull?.substringAfterLast('/')?.removeSuffix(".md")?.removeSuffix(".txt")?.takeIf { it.isNotBlank() }
            ?: fallback

    /**
     * Something changed here: Plenty Connect soon, and your other phone (Other ways to sync) if one is paired.
     * Cheap when neither is set up.
     */
    fun soon(context: Context) {
        org.plentysoftware.connect.ConnectSync.soon(context)
        org.plentysoftware.sync.PlentySync.soon(context)
    }

    // the server's ids can't hold every character a file name can, so name each note (and folder) by its path's hash
    internal fun idOf(path: String) = ConnectProtocol.b64u(ConnectProtocol.sha256(path.toByteArray())).take(32)
    internal fun folderIdOf(folder: String) = "f" + idOf(NoteShares.folderKey(folder)).take(31)

    /**
     * A path from the server (or an import) made safe for the notes folder: no "." or ".." parts and nothing hidden
     * (like the recycle bin's ".trash"), and a note's file ends in .md (or .txt). Null when nothing usable is left.
     */
    internal fun safePath(path: String?, note: Boolean): String? {
        // characters some folders (a memory card, a cloud folder) can't hold become spaces
        val parts = path.orEmpty().split('/').map { p -> p.map { if (it in "\\:*?\"<>|\n\r\t" || it.code < 32) ' ' else it }.joinToString("").trim() }.filter { it.isNotEmpty() }
        if (parts.isEmpty() || parts.any { it == "." || it == ".." || it.startsWith(".") || it.length > 120 }) return null
        val p = parts.joinToString("/")
        if (note && !p.endsWith(".md", true) && !p.endsWith(".txt", true)) return null
        return p
    }

    /**
     * Your own notes and shared folders coming back from an old install or phone ([ConnectRestore]). Each is put back
     * where it was, with its sharing and pin. A note already here at the same place with the same text is the same
     * note (nothing doubled). One with different text there is kept, and the server's comes back next to it ("Shopping 2"),
     * so nothing is lost. Nothing on the phone is changed or deleted, and notes you keep on this phone only are left
     * alone (they'd be taken off the server otherwise).
     */
    private class Restore(private val context: Context, private val store: NoteStore) : ConnectRestore.App {
        override val collections = listOf(NOTES)
        private val shared by lazy { load(context) }
        private val made = HashSet<String>() // what this made (notes and folders), so a refused move takes back only those
        private val sharedHere = HashSet<String>() // sharing this put back, taken back with a refused move
        private val here by lazy {
            store.all().map { idOf(it.path) }.toHashSet().apply {
                store.folders().forEach { add(folderIdOf(it)) }
                NoteTemplates.list(store).forEach { add(templateIdOf(it.path)) }
            }
        }

        override fun isHere(change: ConnectPull.Change, localId: String) = localId in here

        override fun restore(change: ConnectPull.Change): String? {
            val d = change.data ?: return null
            if (d["kind"]?.jsonPrimitive?.contentOrNull == "template") {
                val text = d["text"]?.jsonPrimitive?.contentOrNull ?: return null
                val name = safePath(d["path"]?.jsonPrimitive?.contentOrNull?.substringAfterLast('/'), note = true) ?: return null
                val wanted = "${NoteTemplates.DIR}/$name"
                val path = when {
                    !store.exists(wanted) -> wanted
                    store.read(wanted).trimEnd() == text.trimEnd() -> return templateIdOf(wanted)
                    else -> store.unique(wanted)
                }
                store.write(path, text)
                made.add(path)
                fetchFiles(context, store, path, d)
                return templateIdOf(path)
            }
            if (d["kind"]?.jsonPrimitive?.contentOrNull == "folder") {
                val path = safePath(d["path"]?.jsonPrimitive?.contentOrNull, note = false) ?: return null
                if (isTheirs(shared, path) || NoteShares.isLocal(context, path)) return null
                if (path !in store.folders()) {
                    store.makeFolder(path)
                    made.add("$path/")
                }
                val key = NoteShares.folderKey(path)
                if (Sharing.isShared(change.share) && NoteShares.shareOf(context, key) == Sharing.PRIVATE) {
                    NoteShares.set(context, key, change.share, ShareSheet.Place.FAMILY)
                    sharedHere.add(key)
                }
                return folderIdOf(path)
            }
            val text = d["text"]?.jsonPrimitive?.contentOrNull ?: return null
            val title = d["title"]?.jsonPrimitive?.contentOrNull ?: "Note"
            var wanted = safePath(d["path"]?.jsonPrimitive?.contentOrNull, note = true) ?: NoteStore.fileName(title)
            // never into Household or a folder someone shared with you: yours go at the top instead
            if (isTheirs(shared, wanted)) wanted = wanted.substringAfterLast('/')
            if (NoteShares.isLocal(context, wanted)) return null
            val path = when {
                !store.exists(wanted) -> wanted
                store.read(wanted).trimEnd() == text.trimEnd() -> return mergeWith(wanted, change, d) // the same note
                else -> store.unique(wanted)
            }
            store.write(path, text)
            made.add(path)
            fetchFiles(context, store, path, d)
            (d["modified"]?.jsonPrimitive?.longOrNull)?.let { store.setModified(path, it) }
            return mergeWith(path, change, d)
        }

        /** Its pin and sharing back (a note in a shared folder has the folder's), and its id. */
        private fun mergeWith(path: String, change: ConnectPull.Change, d: JsonObject): String {
            if (d["pinned"]?.jsonPrimitive?.booleanOrNull == true) store.setPinned(path, true)
            val inFolder = d["folder"]?.jsonPrimitive?.contentOrNull != null && NoteShares.sharedFolderOf(context, path) != null
            if (!inFolder && Sharing.isShared(change.share) && NoteShares.shareOf(context, path) == Sharing.PRIVATE) {
                NoteShares.set(context, path, change.share, ShareSheet.Place.FAMILY)
                sharedHere.add(path)
            }
            return idOf(path)
        }

        override fun discard(change: ConnectPull.Change, localId: String) {
            val d = change.data ?: return
            if (d["kind"]?.jsonPrimitive?.contentOrNull == "folder") {
                val path = store.folders().firstOrNull { folderIdOf(it) == localId } ?: return
                val key = NoteShares.folderKey(path)
                if (sharedHere.remove(key)) NoteShares.set(context, key, Sharing.PRIVATE, ShareSheet.Place.ACCOUNT)
                if (made.remove("$path/")) store.deleteFolderIfEmpty(path)
                return
            }
            val path = (made + sharedHere).firstOrNull { !it.endsWith("/") && (idOf(it) == localId || templateIdOf(it) == localId) } ?: return
            if (sharedHere.remove(path)) NoteShares.set(context, path, Sharing.PRIVATE, ShareSheet.Place.ACCOUNT)
            if (made.remove(path)) store.delete(path)
        }
    }

    /** Your own notes, the folders you've shared and your templates, each shared its own way. */
    private fun pushOwn(context: Context, store: NoteStore, notKept: MutableList<NotKept>) {
        val client = Connect.client(context)
        val prefix = (client.deviceId ?: return).take(12) + "."
        val shared = load(context)
        val pinned = store.pinned()
        val records = LinkedHashMap<String, JsonObject>()
        val shares = HashMap<String, String>()
        // what isn't a note (folders, templates): not looked at for changes made by someone else
        val notNotes = HashSet<String>()
        val folders = store.folders().toSet()
        // folders first, so the notes in them find them
        for (f in NoteShares.sharedFolders(context)) {
            if (f !in folders || isTheirs(shared, f) || NoteShares.isLocal(context, f)) continue
            // your other phone sends this one (the two phones keep it in step): not sent twice
            if (!NotesHome.sendsHere(context, NotesHome.folderKey(f))) continue
            val id = folderIdOf(f)
            records[id] = buildJsonObject {
                put("kind", "folder")
                put("name", f.substringAfterLast('/'))
                put("path", f)
            }
            shares[id] = NoteShares.shareOf(context, NoteShares.folderKey(f))
            notNotes.add(id)
        }
        for (note in store.all()) {
            if (isTheirs(shared, note.path) || NoteShares.isLocal(context, note.path)) continue
            if (!NotesHome.sendsHere(context, NotesHome.keyFor(context, note.path))) continue
            val id = idOf(note.path)
            val inFolder = NoteShares.sharedFolderOf(context, note.path)?.takeIf { folderIdOf(it) in records }
            val text = store.read(note.path)
            val files = filesFor(context, store, note.path, text)
            records[id] = buildJsonObject {
                put("title", note.title)
                put("path", note.path)
                put("text", text)
                put("tags", buildJsonArray { note.tags.forEach { add(JsonPrimitive(it)) } })
                put("pinned", note.path in pinned)
                put("modified", note.modified)
                if (note.locked) put("locked", true)
                putFiles(context, this, id, files)
                if (inFolder != null) put("folder", prefix + folderIdOf(inFolder))
            }
            shares[id] = if (inFolder != null) NoteShares.shareOf(context, NoteShares.folderKey(inFolder)) else NoteShares.shareOf(context, note.path)
        }
        // templates: yours only, so a new phone gets them back
        for (t in NoteTemplates.list(store)) {
            if (!NotesHome.sendsHere(context, NotesHome.templateKey(t.path))) continue
            val id = templateIdOf(t.path)
            val text = store.read(t.path)
            val files = filesFor(context, store, t.path, text)
            records[id] = buildJsonObject {
                put("kind", "template")
                put("name", t.name)
                put("path", t.path)
                put("text", text)
                putFiles(context, this, id, files)
            }
            shares[id] = Sharing.PRIVATE
            notNotes.add(id)
        }
        val result = ConnectPush(context, client).push(NOTES, records) { shares[it] ?: Sharing.PRIVATE }
        result.problems.forEach { p -> notKept.add(NotKept(nameOf(records[p.localId], p.localId), p)) }
        // what each of yours said when it went up, so a change someone else makes to it can come back down
        saveSent(context, records.filterKeys { it !in notNotes }.map { (id, d) -> prefix + id to hash(d["text"]?.jsonPrimitive?.contentOrNull.orEmpty()) }.toMap())
    }

    internal fun templateIdOf(path: String) = "t" + idOf(path).take(31)

    /**
     * A record's "files": the list, or (once it has had some) null when the last one was taken out. The server
     * (0.20.0) keeps the files it has when a record leaves "files" out, so an older phone can't wipe them: null is
     * how a phone says "none now". Records that never had files leave it out, as before.
     */
    private fun putFiles(context: Context, b: kotlinx.serialization.json.JsonObjectBuilder, id: String, files: JsonArray) {
        val prefs = filePrefs(context)
        val had = prefs.getStringSet(HAD_FILES, emptySet())!!
        if (files.isNotEmpty()) {
            b.put("files", files)
            if (id !in had) prefs.edit().putStringSet(HAD_FILES, had + id).apply()
        } else if (id in had) {
            b.put("files", JsonNull)
        }
    }

    private const val HAD_FILES = "had_files"

    /** Refusals that are how sharing works (a view only note put back), not problems to tell anyone about. */
    private val QUIET = setOf(ConnectProblem.VIEW_ONLY, ConnectProblem.NOT_OWNER, "conflict")

    /**
     * The server's name for a note's record, for its old versions: someone else's (shared with you) or your own
     * (once it's been sent). Null when the server hasn't got it.
     */
    fun serverId(context: Context, path: String): String? {
        cached(context).values.firstOrNull { it.kind == "note" && it.path == path }?.let { return it.id }
        if (isTheirs(context, path)) return null
        val mine = Connect.client(context).prefix ?: return null
        // sent by your other phone (the two keep it in step): its record
        val home = NotesHome.prefixOn(context, NotesHome.keyFor(context, path))
        if (home != null && home != mine) return home + idOf(path)
        val id = mine + idOf(path)
        return id.takeIf { it in ConnectPush.sentIds(context, NOTES) }
    }

    // ------------------------------------------------------------------ photos and files in notes

    private fun filePrefs(context: Context) = context.getSharedPreferences("plenty_notes_files", Context.MODE_PRIVATE)

    /**
     * A note's photos and files, sent to the server once each (it keeps them by their sha256), as the note's "files":
     * [{ name, hash, size, type }]. Big ones go in pieces (a server older than 0.12 takes 8 MB at most: bigger ones
     * stay on this phone). One that can't be sent now is tried again next time.
     */
    private fun filesFor(context: Context, store: NoteStore, notePath: String, text: String): JsonArray {
        val names = NoteFiles.linked(text)
        if (names.isEmpty()) return JsonArray(emptyList())
        val prefs = filePrefs(context)
        val client = Connect.client(context)
        val out = ArrayList<JsonObject>()
        for (name in names) {
            val p = NoteFiles.pathOf(notePath, name)
            val size = store.size(p)
            if (size <= 0 || size > NoteFiles.MAX_FILE) continue
            val sha = hashOf(context, store, p) ?: continue
            val key = "sent_$sha"
            if (!prefs.getBoolean(key, false)) {
                if (size > NoteFiles.SMALL && System.currentTimeMillis() - prefs.getLong(OLD_SERVER, 0) < DAY) continue
                try {
                    val got = if (size <= NoteFiles.SMALL) {
                        val up = store.readBytes(p) ?: continue
                        client.upload("/api/v1/files", up, NoteFiles.mime(name)).jsonObject["hash"]?.jsonPrimitive?.contentOrNull
                    } else {
                        // a copy to send from (the notes folder may be a cloud folder), sent in pieces
                        val tmp = File(context.cacheDir, "upload-${System.nanoTime()}")
                        try {
                            store.open(p)?.use { input -> tmp.outputStream().use { input.copyTo(it, 256 * 1024) } } ?: continue
                            client.uploadFile(tmp, NoteFiles.mime(name))
                        } finally {
                            tmp.delete()
                        }
                    }
                    if (got != sha) continue
                    prefs.edit().putBoolean(key, true).apply()
                } catch (e: org.plentysoftware.connect.ConnectClient.ConnectException) {
                    // an older server: big files wait (a day before asking again)
                    if (e.code == "old-server") prefs.edit().putLong(OLD_SERVER, System.currentTimeMillis()).apply()
                    continue
                } catch (_: Exception) {
                    continue
                }
            }
            out.add(buildJsonObject {
                put("name", name)
                put("hash", sha)
                put("size", size)
                put("type", NoteFiles.mime(name))
            })
        }
        return JsonArray(out)
    }

    private const val OLD_SERVER = "old_server"
    private const val DAY = 24 * 60 * 60 * 1000L

    /** A file's hash (SHA-256, base64url), read once: known after that by its size and when it last changed. */
    internal fun hashOf(context: Context, store: NoteStore, path: String): String? {
        val prefs = filePrefs(context)
        val seen = "${store.size(path)}:${store.modified(path)}"
        prefs.getString("m_$path", null)?.takeIf { it.startsWith("$seen:") }?.substringAfterLast(':')?.let { return it }
        val sha = try {
            store.open(path)?.use { org.plentysoftware.sync.FileRef.hashOf(it) }
        } catch (_: Exception) {
            null
        } ?: return null
        prefs.edit().putString("m_$path", "$seen:$sha").apply()
        return sha
    }

    /** A note's files from the server, put next to it here (ones already here are left as they are). */
    private fun fetchFiles(context: Context, store: NoteStore, notePath: String, data: JsonObject) {
        val files = (data["files"] as? JsonArray) ?: return
        val client = Connect.client(context)
        for (e in files) {
            val f = e as? JsonObject ?: continue
            val name = f["name"]?.jsonPrimitive?.contentOrNull?.let { NoteFiles.safeName(it) } ?: continue
            val hash = f["hash"]?.jsonPrimitive?.contentOrNull?.takeIf { Regex("[A-Za-z0-9_-]{43}").matches(it) } ?: continue
            val size = f["size"]?.jsonPrimitive?.longOrNull ?: -1
            if (size > NoteFiles.MAX_FILE) continue
            val p = NoteFiles.pathOf(notePath, name)
            if (store.exists(p)) continue
            val tmp = File(context.cacheDir, "download-${System.nanoTime()}")
            try {
                // checked against its hash on the way: only what was promised
                client.downloadFile(hash, tmp)
                if (tmp.length() > NoteFiles.MAX_FILE) continue
                tmp.inputStream().use { store.writeStream(p, it) }
                filePrefs(context).edit().putBoolean("sent_$hash", true).apply()
            } catch (_: Exception) {
            } finally {
                tmp.delete()
                File(tmp.path + ".part").delete()
            }
        }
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
        fetchFiles(context, store, note.path, ch.data!!)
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
    private fun shared(context: Context, store: NoteStore, notKept: MutableList<NotKept>) {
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
        // yours, put in a folder someone shared with you, that came before the folder did: looked at again at the end
        val later = ArrayList<ConnectPull.Change>()
        fun handle(ch: ConnectPull.Change, mine: Set<String>, last: Boolean) {
            val known = shared[ch.id]
            var inYourFolder: String? = null
            if (ch.owner == me && known == null) {
                if (prefix == null) return
                // your own, from this phone: the files here already, unless someone you shared it with changed it
                if (ch.id.startsWith(prefix)) {
                    theirChangeToYours(context, store, ch, prefix, sent)
                    return
                }
                val folder = ch.data?.get("folder")?.jsonPrimitive?.contentOrNull
                val theirPath = ch.data?.get("path")?.jsonPrimitive?.contentOrNull
                if (ch.id.startsWith(NEW_IN_THEIRS)) {
                    // one of yours in Household or in someone's shared folder (made before a reinstall, or on your
                    // other phone): it comes down like theirs, and stays in step from now on
                    if (ch.deleted || ch.data == null) return
                    val inTheirs = folder != null && shared[folder]?.kind == "folder"
                    val household = ch.data!!["household"]?.jsonPrimitive?.booleanOrNull == true
                    if (!inTheirs && !household) {
                        if (folder != null && !last) later.add(ch)
                        return
                    }
                } else {
                    // a note someone added to one of your shared folders: it goes in that folder here
                    if (ch.deleted || folder == null || !folder.startsWith(prefix) || theirPath == null) return // your other phones' notes
                    inYourFolder = theirPath.substringBeforeLast('/', "")
                }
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
                return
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
                return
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
                    val sub = (if (top.isNotEmpty() && theirs.startsWith("$top/")) theirs.removePrefix("$top/").substringBeforeLast('/', "") else "")
                        .let { safePath(it, note = false).orEmpty() } // nothing odd from someone else's path: no "..", nothing hidden
                    if (sub.isEmpty()) parent.path else "${parent.path}/$sub"
                }
                ch.owner == "household" -> HOUSEHOLD
                // made in Household by someone who isn't an admin (theirs, shared with everyone): in Household too
                d["household"]?.jsonPrimitive?.booleanOrNull == true && (known == null || isHousehold(known.path)) -> HOUSEHOLD
                known != null && isHousehold(known.path) -> HOUSEHOLD // shared with you before 0.7: stays where it was
                else -> context.getString(R.string.nt_from_person, ownerName(context, ch.owner))
            }
            val wanted = "$dir/${NoteStore.fileName(title)}"
            val localChanged = known != null && store.exists(known.path) && hash(store.read(known.path)) != known.hash
            if (localChanged && !view) return // yours goes up below, and wins
            // new here: the same note already in that place (a notes folder you picked kept it through a reinstall) is it
            val same = wanted.takeIf { known == null && inYourFolder == null && store.exists(it) && shared.values.none { s -> s.path == it } && store.read(it).trimEnd() == text.trimEnd() }
            var path = known?.path ?: same ?: store.unique(wanted)
            if (known != null && wanted != known.path) {
                // renamed or moved by its owner: the same here
                if (store.exists(known.path)) store.delete(known.path)
                path = store.unique(wanted)
            }
            store.write(path, text)
            fetchFiles(context, store, path, d)
            shared[ch.id] = Shared(ch.id, path, ch.rev, hash(text), view, ch.owner, ch.share, "note", folderId, d.toString())
        }
        ConnectPull(context, client, PULL).pull(listOf(NOTES)) { changes ->
            val mine = store.folders().filter { !isTheirs(shared, it) }.toSet()
            for (ch in changes) handle(ch, mine, last = false)
            save(context, shared)
        }
        if (later.isNotEmpty()) {
            val mine = store.folders().filter { !isTheirs(shared, it) }.toSet()
            later.forEach { handle(it, mine, last = true) }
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
                put("data", noteData(s.path, text, obj(s.data), filesFor(context, store, s.path, text)))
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
                    noteFields(this, top + n.path.removePrefix(folder.path), text, filesFor(context, store, n.path, text))
                    put("folder", folder.id)
                }
            } else noteData(n.path, text, null, filesFor(context, store, n.path, text))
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
                // refused (view only, or not yours to delete): the server's copy comes back next time. A change it
                // couldn't keep for another reason (too big, your space is full) is said on the Plenty Connect page.
                else -> {
                    if (s.rev == 0L) shared.remove(id) else shared[id] = s.copy(hash = "")
                    ConnectPull(context, client, PULL).reset()
                    ConnectProblem.of(r, id, NOTES, "")?.takeIf { it.code !in QUIET }?.let { p ->
                        notKept.add(NotKept(nameOf(changes[i]["data"] as? JsonObject, s.path.substringAfterLast('/').removeSuffix(".md").removeSuffix(".txt")), p))
                    }
                }
            }
        }
        save(context, shared)
    }

    private fun noteFields(b: kotlinx.serialization.json.JsonObjectBuilder, path: String, text: String, files: JsonArray, hadFiles: Boolean = false) = with(b) {
        put("title", path.substringAfterLast('/').removeSuffix(".md").removeSuffix(".txt"))
        put("path", path)
        put("text", text)
        put("tags", buildJsonArray { NoteStore.tags(text).forEach { add(JsonPrimitive(it)) } })
        if (NoteLock.isLocked(text)) put("locked", true)
        // the last file taken out: null says so (left out, the server keeps the files it had)
        if (files.isNotEmpty()) put("files", files) else if (hadFiles) put("files", JsonNull)
    }

    /** A note to send: the server's copy (so it stays in their folder, laid out their way) with the new title, text and files. */
    private fun noteData(path: String, text: String, theirs: JsonObject?, files: JsonArray) = buildJsonObject {
        val title = path.substringAfterLast('/').removeSuffix(".md").removeSuffix(".txt")
        theirs?.forEach { (k, v) -> if (k !in setOf("title", "path", "text", "tags", "files", "locked")) put(k, v) }
        val theirPath = theirs?.get("path")?.jsonPrimitive?.contentOrNull
        val hadFiles = (theirs?.get("files") as? JsonArray)?.isNotEmpty() == true
        noteFields(this, if (theirPath != null) theirPath.substringBeforeLast('/', "").let { if (it.isEmpty()) "$title.md" else "$it/$title.md" } else path, text, files, hadFiles)
        if (theirs == null) put("household", true)
    }

    private fun admin(context: Context) = context.getSharedPreferences("plenty_notes_sync", Context.MODE_PRIVATE).getBoolean("admin", false)

    /** From the last hello: whether you're an admin (admins can change every household note). */
    fun learnAdmin(context: Context, hello: JsonObject) {
        val admin = ((hello["you"] as? JsonObject)?.get("person") as? JsonObject)?.get("admin")?.jsonPrimitive?.booleanOrNull == true
        context.getSharedPreferences("plenty_notes_sync", Context.MODE_PRIVATE).edit().putBoolean("admin", admin).apply()
    }

    private fun file(context: Context) = File(context.filesDir, "household_notes.json")

    /**
     * What's shared with you, read once and kept until it changes (the list asks for every note, and with thousands
     * of notes reading the file each time was slow). Only for looking: change a copy from [load] and [save] it.
     */
    @Volatile
    private var cache: Map<String, Shared>? = null

    private fun cached(context: Context): Map<String, Shared> = cache ?: load(context).also { cache = it }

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
        cache = null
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
        cache = null
        ConnectPull(context, Connect.client(context), PULL).reset()
        NoteShares.forgetShares(context)
        // your other phone sends what this one did
        NotesHome.forgetMine(context)
    }
}
