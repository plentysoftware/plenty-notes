package org.plentysoftware.notes

import android.content.Context
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import java.io.ByteArrayOutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.zip.ZipEntry
import java.util.zip.ZipInputStream
import java.util.zip.ZipOutputStream

/**
 * Your data for Plenty Notes: every note in one .zip, laid out the same as the notes folder (folders kept, each
 * folder's photos and files in its ".attachments", templates in ".templates"). Export notes picks what goes in
 * (notes, their files, templates, the recycle bin, the app's settings). Bringing one in adds its notes next to
 * yours (a note with the same name is kept twice). A single .md or .txt file, or a note sent with Send once,
 * comes in as a new note.
 */
object NotesData : PlentyDataSource {
    override val appName = "Plenty Notes"
    override val kind = "notes"
    const val SETTINGS_FILE = "plenty-notes-settings.json"

    /** What Export notes can put in the file. */
    enum class Part { NOTES, FILES, TEMPLATES, BIN, SETTINGS }

    override fun export(context: Context) = PlentyExport(
        fileName(),
        "application/zip",
        NotesBackup.zip(context),
    )

    fun fileName() = "plenty-notes-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".zip"

    /** The parts picked, in one .zip. Call from a background thread. */
    fun zip(context: Context, parts: Set<Part>): ByteArray = ByteArrayOutputStream().also { zipTo(context, parts, it) }.toByteArray()

    /** The same, written to [out] as it's made (a backup with many photos is never all in memory). */
    fun zipTo(context: Context, parts: Set<Part>, out: java.io.OutputStream) {
        val store = NoteStore(context)
        val files = Part.FILES in parts
        ZipOutputStream(out).use { zip ->
            fun put(name: String, bytes: ByteArray) {
                zip.putNextEntry(ZipEntry(name))
                zip.write(bytes)
                zip.closeEntry()
            }
            fun withFiles(path: String, text: String) {
                put(path, text.toByteArray())
                if (files) for (f in NoteFiles.linked(text)) store.readBytes(NoteFiles.pathOf(path, f))?.let { put(NoteFiles.pathOf(path, f), it) }
            }
            if (Part.NOTES in parts) store.all().forEach { n -> withFiles(n.path, store.read(n.path)) }
            if (Part.TEMPLATES in parts) NoteTemplates.list(store).forEach { t -> withFiles(t.path, store.read(t.path)) }
            if (Part.BIN in parts) {
                store.list(NoteStore.TRASH).forEach { f -> store.readBytes("${NoteStore.TRASH}/${f.name}")?.let { put("${NoteStore.TRASH}/${f.name}", it) } }
            }
            if (Part.SETTINGS in parts) {
                put(SETTINGS_FILE, org.plentysoftware.settings.PlentySettingsFile.toJson(context).toString(2).toByteArray())
            }
        }
    }

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        val store = NoteStore(context)
        val isZip = bytes.size > 4 && bytes[0] == 0x50.toByte() && bytes[1] == 0x4B.toByte()
        if (!isZip) {
            return importText(context, bytes.toString(Charsets.UTF_8), name?.substringBeforeLast('.'))
                ?: throw IllegalArgumentException(context.getString(R.string.nt_import_unknown))
        }
        var added = 0
        var templates = 0
        var settings = false
        var total = 0L
        // a note that had to get a new name ("Shopping 2"): its files go next to it, under the names it uses
        val renamed = HashMap<String, String>()
        val later = ArrayList<Pair<String, ByteArray>>()
        ZipInputStream(bytes.inputStream()).use { zip ->
            while (true) {
                val entry = zip.nextEntry ?: break
                if (entry.isDirectory) continue
                val raw = entry.name.replace('\\', '/')
                // a broken or booby-trapped file can't fill the phone: a note is at most 5 MB, a file 50 MB, all 500 MB
                val data = readUpTo(zip, if (NoteStore.isNote(raw)) MAX_NOTE else NoteFiles.MAX_FILE.toInt()) ?: continue
                total += data.size
                if (total > MAX_ALL || added >= MAX_NOTES) break
                when {
                    raw == SETTINGS_FILE -> {
                        try {
                            org.plentysoftware.settings.PlentySettingsFile.fromJson(context, org.json.JSONObject(data.toString(Charsets.UTF_8)))
                            settings = true
                        } catch (_: Exception) {
                        }
                    }
                    raw.startsWith(NoteStore.TRASH + "/") -> {
                        // the recycle bin: just its notes (named when and where they were)
                        val n = raw.removePrefix(NoteStore.TRASH + "/")
                        if ('/' !in n && NoteStore.isNote(n) && !n.startsWith(".")) store.writeBytes(store.unique("${NoteStore.TRASH}/$n"), data)
                    }
                    raw.startsWith(NoteTemplates.DIR + "/") && NoteStore.isNote(raw) -> {
                        val n = NotesSync.safePath(raw.removePrefix(NoteTemplates.DIR + "/"), note = true)?.takeIf { '/' !in it } ?: continue
                        val path = store.unique("${NoteTemplates.DIR}/$n")
                        store.write(path, data.toString(Charsets.UTF_8))
                        renamed["${NoteTemplates.DIR}/$n"] = path
                        templates++
                    }
                    fileEntry(raw) != null -> later.add(fileEntry(raw)!! to data)
                    else -> {
                        // only notes, and only inside the notes folder (no "..", nothing hidden like the recycle bin)
                        val path = NotesSync.safePath(raw, note = true) ?: continue
                        val target = store.unique(path)
                        store.write(target, data.toString(Charsets.UTF_8))
                        renamed[path] = target
                        added++
                    }
                }
            }
        }
        // photos and files, once the notes they belong to are in (each goes to the folder its note went to)
        for ((path, data) in later) {
            val folder = path.substringBeforeLast("/${NoteFiles.DIR}/", "").let { if (path.startsWith(NoteFiles.DIR + "/")) "" else it }
            val name = path.substringAfterLast('/')
            val dest = (if (folder.isEmpty()) "" else "$folder/") + "${NoteFiles.DIR}/$name"
            if (!store.exists(dest)) store.writeBytes(dest, data)
        }
        NotesSync.maybeSync(context, force = true)
        NotesWidgets.refresh(context)
        return listOfNotNull(
            context.resources.getQuantityString(R.plurals.nt_imported, added, added),
            if (templates > 0) context.resources.getQuantityString(R.plurals.tpl_imported, templates, templates) else null,
            if (settings) context.getString(R.string.nd_settings_imported) else null,
        ).joinToString(". ")
    }

    /** A note's file in a .zip ("Recipes/.attachments/photo.jpg"), made safe, or null when it isn't one. */
    fun fileEntry(raw: String): String? {
        val parts = raw.split('/').filter { it.isNotEmpty() }
        if (parts.size < 2 || parts[parts.size - 2] != NoteFiles.DIR) return null
        val name = NoteFiles.safeName(parts.last())
        val folderParts = parts.dropLast(2)
        // folders: ordinary ones, or the templates folder at the top
        if (folderParts.any { it == "." || it == ".." || (it.startsWith(".") && it != NoteTemplates.DIR) }) return null
        if (folderParts.drop(1).any { it.startsWith(".") }) return null
        return (folderParts + listOf(NoteFiles.DIR, name)).joinToString("/")
    }

    private const val MAX_NOTE = 5 * 1024 * 1024
    private const val MAX_ALL = 500L * 1024 * 1024
    private const val MAX_NOTES = 50_000

    /** The entry's bytes, or null when it's bigger than [max]. */
    private fun readUpTo(zip: ZipInputStream, max: Int): ByteArray? {
        val out = ByteArrayOutputStream()
        val buf = ByteArray(64 * 1024)
        while (true) {
            val n = zip.read(buf)
            if (n < 0) return out.toByteArray()
            if (out.size() + n > max) return null
            out.write(buf, 0, n)
        }
    }

    /** A note as text: "# Title" on the first line (as Send once sends it), or the given name. */
    override fun importText(context: Context, text: String): String? = importText(context, text, null)

    private fun importText(context: Context, text: String, name: String?): String? {
        if (text.isBlank()) return null
        val store = NoteStore(context)
        val first = text.lineSequence().firstOrNull()?.trim().orEmpty()
        val title = when {
            first.startsWith("# ") -> first.removePrefix("# ").trim()
            name != null -> name
            else -> first.take(40)
        }
        val body = if (first.startsWith("# ")) text.substringAfter('\n', "").trimStart('\n') else text
        val path = store.unique(NoteStore.fileName(title))
        store.write(path, body)
        NotesSync.maybeSync(context, force = true)
        return context.getString(R.string.nt_imported_one, path.removeSuffix(".md"))
    }
}
