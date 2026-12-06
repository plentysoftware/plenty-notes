package org.plentysoftware.notes

import android.content.Context
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.plentysoftware.connect.Connect
import org.plentysoftware.share.ShareSheet
import org.plentysoftware.share.Sharing
import org.plentysoftware.sync.FileRef
import org.plentysoftware.sync.PlentySync
import org.plentysoftware.sync.PlentySyncSource
import org.plentysoftware.sync.SyncWire
import java.io.File

/**
 * "Sync with your other phone" and "Sync through a folder" (Settings > Plenty Connect > Other ways to sync): your
 * notes, folders and templates, with their photos and files, kept the same on your own phones without a server.
 *
 * Each record is named by its path (the same note at the same place on both phones is one note: the last change
 * wins, and what the other one said is kept in Old versions). Notes shared with you, Household and notes kept on
 * this phone only never go. A locked note goes sealed, as it is, and its files sealed too: nothing is ever opened
 * to sync it.
 */
object NotesPhoneSync : PlentySyncSource {
    override val collections = listOf(NotesSync.NOTES)

    private const val NOTE = "n/"
    private const val FOLDER = "f/"
    private const val TEMPLATE = "t/"

    /** hash -> where a file with that hash is here (found by the last [records]), for [openFile]. */
    @Volatile
    private var here: Map<String, String> = emptyMap()

    override fun records(context: Context, collection: String): Map<String, JsonObject> {
        if (collection != NotesSync.NOTES) return emptyMap()
        val store = NoteStore(context)
        val out = LinkedHashMap<String, JsonObject>()
        val found = HashMap<String, String>()
        val expected = NotesPairFiles.load(context)
        val homes = HashSet<String>()
        // notes too big to go to the other phone (the sync sends them in pages and leaves out any that can't fit one)
        val big = ArrayList<String>()
        // folders first (the engine sorts containers first too)
        for (f in store.folders()) {
            if (NotesSync.isTheirs(context, f)) continue
            // kept on this phone only: listed (so it isn't taken for deleted) but never sent (see [include])
            if (NoteShares.isLocal(context, f)) {
                out[FOLDER + f] = buildJsonObject { put("kind", "folder"); put("path", f); put("local", true) }
                continue
            }
            val key = NoteShares.folderKey(f)
            val home = NotesHome.forRecord(context, NotesHome.folderKey(f))
            homes.add(NotesHome.folderKey(f))
            out[FOLDER + f] = buildJsonObject {
                put("kind", "folder")
                put("name", f.substringAfterLast('/'))
                put("path", f)
                NoteShares.shareOf(context, key).takeIf { Sharing.isShared(it) }?.let { put("share", it) }
                home?.let { put("home", it) }
            }
        }
        val pinned = store.pinned()
        for (n in store.all()) {
            if (NotesSync.isTheirs(context, n.path)) continue
            if (NoteShares.isLocal(context, n.path)) {
                out[NOTE + n.path] = buildJsonObject { put("kind", "note"); put("path", n.path); put("local", true) }
                continue
            }
            val text = store.read(n.path)
            val homeKey = NotesHome.keyFor(context, n.path)
            homes.add(homeKey)
            val home = NotesHome.forRecord(context, homeKey)
            val files = filesOf(context, store, n.path, text, expected, found)
            out[NOTE + n.path] = buildJsonObject {
                put("kind", "note")
                put("path", n.path)
                put("text", text)
                if (n.path in pinned) put("pinned", true)
                NoteShares.shareOf(context, n.path).takeIf { Sharing.isShared(it) }?.let { put("share", it) }
                home?.let { put("home", it) }
                if (files.isNotEmpty()) put("files", files)
            }
            if (tooBigToSend(out[NOTE + n.path]!!, text.length)) big.add(n.title)
        }
        for (t in NoteTemplates.list(store)) {
            val text = store.read(t.path)
            val homeKey = NotesHome.templateKey(t.path)
            homes.add(homeKey)
            val home = NotesHome.forRecord(context, homeKey)
            val files = filesOf(context, store, t.path, text, expected, found)
            out[TEMPLATE + t.path] = buildJsonObject {
                put("kind", "template")
                put("path", t.path)
                put("text", text)
                home?.let { put("home", it) }
                if (files.isNotEmpty()) put("files", files)
            }
            if (tooBigToSend(out[TEMPLATE + t.path]!!, text.length)) big.add(t.name)
        }
        here = found
        saveTooBig(context, big)
        // files that came, or that no note links any more, aren't waited for
        NotesPairFiles.tidy(context, store, out.keys.filter { !it.startsWith(FOLDER) }.map { it.substringAfter('/') }.toSet())
        NotesHome.keepOnly(context, homes)
        return out
    }

    /**
     * Whether a record can't go to the other phone: bigger, as it's sent, than one page of the phone-to-phone sync
     * ([SyncWire.PAGE_BYTES], with room for its id and time). Only a very long note ([textLength] characters) can be,
     * so shorter ones aren't measured. A folder sync (one file of up to 64 MB) still takes it.
     */
    internal fun tooBigToSend(record: JsonObject, textLength: Int): Boolean {
        // in JSON a character is at most 6 bytes ("\u0001"): shorter notes always fit
        if (textLength.toLong() * 6 + SLACK < SyncWire.PAGE_BYTES) return false
        return record.toString().toByteArray().size.toLong() + SLACK > SyncWire.PAGE_BYTES
    }

    /** Room for what goes round a record in a page (its sync id, time and collection). */
    private const val SLACK = 1024L

    private const val BIG_PREFS = "plenty_notes_sync"
    private const val BIG = "phone_too_big"

    private fun saveTooBig(context: Context, names: List<String>) {
        val now = names.sorted().joinToString("\n")
        val prefs = context.getSharedPreferences(BIG_PREFS, Context.MODE_PRIVATE)
        if (prefs.getString(BIG, "") != now) prefs.edit().putString(BIG, now).apply()
    }

    /**
     * Plain words about notes too big to go to your other phone (they stay on this phone, the rest syncs), or null when
     * there are none or no phone is paired. Shown on Sync with your other phone.
     */
    fun tooBigWords(context: Context): String? {
        val names = context.getSharedPreferences(BIG_PREFS, Context.MODE_PRIVATE).getString(BIG, "").orEmpty()
            .split('\n').filter { it.isNotBlank() }
        if (names.isEmpty() || PlentySync.phones(context).isEmpty()) return null
        return if (names.size == 1) context.getString(R.string.ns_too_big_for_phone_one, names[0])
        else context.getString(R.string.ns_too_big_for_phone_more, names[0], names.size - 1)
    }

    /**
     * A note's photos and files as { name, hash, size, type }: the ones here by what's in them, and ones still on
     * their way from the other phone as the other phone said (so the record reads the same on both phones meanwhile).
     */
    private fun filesOf(
        context: Context, store: NoteStore, notePath: String, text: String,
        expected: Map<String, NotesPairFiles.Expected>, found: MutableMap<String, String>,
    ): JsonArray {
        val names = NoteFiles.linked(text)
        if (names.isEmpty()) return JsonArray(emptyList())
        return buildJsonArray {
            for (name in names) {
                val p = NoteFiles.pathOf(notePath, name)
                val size = store.size(p)
                val entry: Triple<String, Long, String>? = if (size > 0) {
                    NotesSync.hashOf(context, store, p)?.let { Triple(it, size, NoteFiles.mime(name)) }
                } else expected[NotesPairFiles.key(notePath, name)]?.let { Triple(it.hash, it.size, it.type) }
                entry ?: continue
                if (size > 0) found[entry.first] = p
                add(buildJsonObject {
                    put("name", name)
                    put("hash", entry.first)
                    put("size", entry.second)
                    put("type", entry.third)
                })
            }
        }
    }

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject): String? {
        if (collection != NotesSync.NOTES) return null
        val store = NoteStore(context)
        val kind = data.str("kind")
        val share = data.str("share")?.takeIf { Sharing.isShared(it) }
        val home = data.str("home")
        return when (kind) {
            "folder" -> {
                val path = NotesSync.safePath(data.str("path"), note = false) ?: return null
                if (NotesSync.isTheirs(context, path) || NoteShares.isLocal(context, path)) return null
                store.makeFolder(path)
                NoteShares.set(context, NoteShares.folderKey(path), share ?: Sharing.PRIVATE, if (share != null) ShareSheet.Place.FAMILY else ShareSheet.Place.ACCOUNT)
                NotesHome.set(context, NotesHome.folderKey(path), home)
                FOLDER + path
            }
            "template" -> {
                val name = NotesSync.safePath(data.str("path")?.substringAfterLast('/'), note = true) ?: return null
                val path = "${NoteTemplates.DIR}/$name"
                val text = data.str("text") ?: return null
                if (!store.exists(path) || store.read(path) != text) store.write(path, text)
                expect(context, path, data)
                NotesHome.set(context, NotesHome.templateKey(path), home)
                TEMPLATE + path
            }
            else -> {
                val path = NotesSync.safePath(data.str("path"), note = true) ?: return null
                val text = data.str("text") ?: return null
                // never over someone else's note, Household, or a note kept on this phone only
                if (NotesSync.isTheirs(context, path) || NoteShares.isLocal(context, path)) return null
                if (localId == null && store.exists(path)) return null
                if (store.exists(path)) {
                    val before = store.read(path)
                    if (before != text) {
                        // what this phone had is kept in Old versions
                        NoteHistory.keep(context, path, before, always = true)
                        store.write(path, text)
                        // a locked note's password may have changed on the other phone: asked for again
                        NoteLock.forget(path)
                    }
                } else store.write(path, text)
                val pin = data["pinned"]?.jsonPrimitive?.booleanOrNull == true
                if (pin != (path in store.pinned())) store.setPinned(path, pin)
                if (NoteShares.sharedFolderOf(context, path) == null || share != null) {
                    NoteShares.set(context, path, share ?: Sharing.PRIVATE, if (share != null) ShareSheet.Place.FAMILY else ShareSheet.Place.ACCOUNT)
                }
                expect(context, path, data)
                NotesHome.set(context, NotesHome.keyFor(context, path), home)
                NOTE + path
            }
        }
    }

    /**
     * What goes to the other phone: not notes kept on this phone only (nor deleted there when they become so), and
     * not notes whose names the other phone couldn't use as they are (they'd come back as a second note).
     */
    override fun include(context: Context, collection: String, localId: String, data: JsonObject): Boolean =
        data["local"] == null && sendable(localId)

    /** Whether the other phone can keep it under the same name (else it'd come back as a second one). */
    internal fun sendable(localId: String): Boolean = when {
        localId.startsWith(NOTE) -> localId.removePrefix(NOTE).let { NotesSync.safePath(it, note = true) == it }
        localId.startsWith(FOLDER) -> localId.removePrefix(FOLDER).let { NotesSync.safePath(it, note = false) == it }
        localId.startsWith(TEMPLATE) -> localId.removePrefix(TEMPLATE).let {
            it.startsWith(NoteTemplates.DIR + "/") && it.substringAfter('/').let { n -> '/' !in n && NotesSync.safePath(n, note = true) == n }
        }
        else -> false
    }

    /** The files a note from the other phone links to that aren't here yet: waited for (they come after the records). */
    private fun expect(context: Context, notePath: String, data: JsonObject) {
        val list = (data["files"] as? JsonArray).orEmpty().mapNotNull { e ->
            val f = e as? JsonObject ?: return@mapNotNull null
            val name = f.str("name")?.let { NoteFiles.safeName(it) } ?: return@mapNotNull null
            val hash = f.str("hash")?.takeIf { FileRef.HASH.matches(it) } ?: return@mapNotNull null
            val size = (f["size"] as? JsonPrimitive)?.longOrNull ?: -1
            NotesPairFiles.Expected(notePath, name, hash, size, f.str("type") ?: NoteFiles.mime(name))
        }
        NotesPairFiles.expect(context, notePath, list)
    }

    override fun delete(context: Context, collection: String, localId: String) {
        val store = NoteStore(context)
        when {
            localId.startsWith(NOTE) -> localId.removePrefix(NOTE).let { if (store.exists(it)) store.trash(it) }
            localId.startsWith(FOLDER) -> store.deleteFolderIfEmpty(localId.removePrefix(FOLDER))
            localId.startsWith(TEMPLATE) -> {
                // templates have no recycle bin (deleting one here does the same): its files go with it
                val path = localId.removePrefix(TEMPLATE)
                if (store.exists(path)) {
                    NoteFiles.linked(store.read(path)).forEach { NoteFiles.remove(store, path, it) }
                    store.delete(path)
                }
            }
        }
    }

    /** The same note at the same place on both phones is one note (and so is a folder or a template). */
    override fun sharedIdOf(context: Context, collection: String, localId: String, data: JsonObject): String? = syncIdOf(localId)

    /** The id every phone knows it by: from its place in the notes folder, so the same note is one note everywhere. */
    internal fun syncIdOf(localId: String): String? = when {
        localId.startsWith(NOTE) -> "note." + NotesSync.idOf(localId.removePrefix(NOTE))
        localId.startsWith(FOLDER) -> "folder." + NotesSync.idOf(NoteShares.folderKey(localId.removePrefix(FOLDER)))
        localId.startsWith(TEMPLATE) -> "template." + NotesSync.idOf(localId.removePrefix(TEMPLATE))
        else -> null
    }

    /** The local id of a note, folder or template (for tests and the other side of [records]). */
    internal fun noteId(path: String) = NOTE + path
    internal fun folderId(path: String) = FOLDER + path
    internal fun templateId(path: String) = TEMPLATE + path

    override fun files(context: Context, collection: String, data: JsonObject): List<FileRef> =
        (data["files"] as? JsonArray).orEmpty().mapNotNull { e ->
            val f = e as? JsonObject ?: return@mapNotNull null
            val hash = f.str("hash")?.takeIf { FileRef.HASH.matches(it) } ?: return@mapNotNull null
            FileRef(hash, (f["size"] as? JsonPrimitive)?.longOrNull ?: -1, f.str("type") ?: "application/octet-stream")
        }

    override fun openFile(context: Context, collection: String, ref: FileRef): java.io.InputStream? {
        val path = here[ref.hash] ?: return null
        return NoteStore(context).open(path)
    }

    override fun saveFile(context: Context, collection: String, ref: FileRef, file: File): Boolean {
        val store = NoteStore(context)
        val wanted = NotesPairFiles.waitingFor(context, ref.hash)
        if (wanted.isEmpty()) return false
        var kept = false
        for (w in wanted) {
            val p = NoteFiles.pathOf(w.note, w.name)
            try {
                if (store.size(p) == file.length() && NotesSync.hashOf(context, store, p) == ref.hash) {
                    kept = true
                    continue
                }
                file.inputStream().use { store.writeStream(p, it) }
                kept = true
            } catch (_: Exception) {
            }
        }
        if (kept) NotesPairFiles.came(context, ref.hash)
        return kept
    }

    override fun synced(context: Context, changed: Int) {
        if (changed <= 0) return
        NotesWidgets.refresh(context)
        // what came from the other phone goes on to Plenty Connect (from the phone that sends it there)
        org.plentysoftware.connect.ConnectSync.soon(context)
    }

    private fun JsonObject.str(key: String): String? = (this[key] as? JsonPrimitive)?.contentOrNull
}

/**
 * Which phone sends a note (or a shared folder, or a template) to Plenty Connect when you have two phones that sync
 * with each other: the one it was first sent from ("its home"). The other phone keeps it in step with the home phone
 * and doesn't send its own copy, so the people you share it with see it once, not twice. A phone that isn't joined
 * has no say; if the home phone leaves, the other one takes over.
 */
object NotesHome {
    private const val PREFS = "plenty_notes_home"
    private const val ME = "\u0000me"

    private fun prefs(c: Context) = c.applicationContext.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun noteKey(path: String) = "n:$path"
    fun folderKey(folder: String) = "f:" + NoteShares.folderKey(folder)
    fun templateKey(path: String) = "t:$path"

    /** A note in a shared folder goes with its folder. */
    fun keyFor(c: Context, notePath: String): String =
        if (NoteTemplates.isTemplate(notePath)) templateKey(notePath)
        else NoteShares.sharedFolderOf(c, notePath)?.let { folderKey(it) } ?: noteKey(notePath)

    /** This phone, as a home: "<server>|<device prefix>.", or null when it isn't joined. */
    fun mine(c: Context): String? {
        val client = Connect.client(c)
        val dev = client.deviceId ?: return null
        return (client.serverId ?: "") + "|" + dev.take(12) + "."
    }

    fun get(c: Context, key: String): String? = prefs(c).getString(key, null)

    fun set(c: Context, key: String, home: String?) {
        if (get(c, key) == home) return
        prefs(c).edit().apply { if (home == null) remove(key) else putString(key, home) }.apply()
    }

    /** For a record to the other phone: the home it has, or this phone (when joined) if it has none yet. */
    fun forRecord(c: Context, key: String): String? {
        get(c, key)?.let { return it }
        val me = mine(c) ?: return null
        claim(c, key, me)
        return me
    }

    private fun claim(c: Context, key: String, me: String) {
        prefs(c).edit().putString(key, me).putString(ME, me).apply()
    }

    /** Whether this phone sends it to Plenty Connect (taking it on if nobody has). */
    fun sendsHere(c: Context, key: String): Boolean {
        val me = mine(c) ?: return true
        val home = get(c, key)
        if (home == null) {
            claim(c, key, me)
            return true
        }
        // its home is on another server: that's nothing to do with this one
        return home == me || home.substringBefore('|') != me.substringBefore('|')
    }

    /** The device prefix ("abc123def456.") of the phone that sends it, on this phone's server, or null. */
    fun prefixOn(c: Context, key: String): String? {
        val me = mine(c) ?: return null
        val home = get(c, key) ?: return null
        return if (home.substringBefore('|') == me.substringBefore('|')) home.substringAfter('|') else null
    }

    /** Only the keys still in use are kept. */
    fun keepOnly(c: Context, keys: Set<String>) {
        val p = prefs(c)
        val gone = p.all.keys.filter { it != ME && it !in keys }
        if (gone.isNotEmpty()) p.edit().apply { gone.forEach { remove(it) } }.apply()
    }

    /** This phone left Plenty Connect: what it was home for has no home now (the other phone takes it on). */
    fun forgetMine(c: Context) {
        val p = prefs(c)
        val me = p.getString(ME, null) ?: return
        p.edit().apply {
            p.all.forEach { (k, v) -> if (v == me) remove(k) }
            remove(ME)
        }.apply()
    }
}

/**
 * Photos and files of notes that came from the other phone before the files themselves: where each goes, and what
 * it will be (its hash, size and type), until it's here. In the app's own files.
 */
object NotesPairFiles {
    class Expected(val note: String, val name: String, val hash: String, val size: Long, val type: String)

    private const val FILE = "notes_pair_files.json"
    private val lock = Any()

    fun key(note: String, name: String) = "$note\u0000$name"

    private fun file(c: Context) = File(c.filesDir, FILE)

    fun load(c: Context): Map<String, Expected> = synchronized(lock) { read(c) }

    private fun read(c: Context): MutableMap<String, Expected> = try {
        val f = file(c)
        if (!f.exists()) HashMap() else {
            val a = org.json.JSONArray(f.readText())
            val m = HashMap<String, Expected>()
            for (i in 0 until a.length()) {
                val o = a.getJSONObject(i)
                val e = Expected(o.getString("note"), o.getString("name"), o.getString("hash"), o.optLong("size", -1), o.optString("type"))
                m[key(e.note, e.name)] = e
            }
            m
        }
    } catch (_: Exception) {
        HashMap()
    }

    private fun write(c: Context, m: Map<String, Expected>) {
        try {
            val a = org.json.JSONArray()
            m.values.forEach { e ->
                a.put(org.json.JSONObject().put("note", e.note).put("name", e.name).put("hash", e.hash).put("size", e.size).put("type", e.type))
            }
            val f = file(c)
            val tmp = File(f.parentFile, f.name + ".tmp")
            tmp.writeText(a.toString())
            tmp.renameTo(f)
        } catch (_: Exception) {
        }
    }

    /** A note from the other phone links to these files: the ones not here yet are waited for. */
    fun expect(c: Context, note: String, files: List<Expected>) = synchronized(lock) {
        val m = read(c)
        m.keys.filter { it.startsWith("$note\u0000") }.forEach { m.remove(it) }
        val store = NoteStore(c)
        files.forEach { e -> if (store.size(NoteFiles.pathOf(note, e.name)) <= 0) m[key(note, e.name)] = e }
        write(c, m)
    }

    fun waitingFor(c: Context, hash: String): List<Expected> = synchronized(lock) { read(c).values.filter { it.hash == hash } }

    fun came(c: Context, hash: String) = synchronized(lock) {
        val m = read(c)
        if (m.values.removeAll { it.hash == hash }) write(c, m)
    }

    /** Forgets files of notes that aren't here any more, or that have come. */
    fun tidy(c: Context, store: NoteStore, notes: Set<String>) = synchronized(lock) {
        val m = read(c)
        if (m.isEmpty()) return@synchronized
        val gone = m.filter { (_, e) -> e.note !in notes || store.size(NoteFiles.pathOf(e.note, e.name)) > 0 }.keys
        if (gone.isNotEmpty()) {
            gone.forEach { m.remove(it) }
            write(c, m)
        }
    }
}
