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
 * folder's photos and files in its ".attachments", templates in ".templates"). Settings > Your data > Choose what to
 * export ticks the parts (notes, their files, templates, the recycle bin; the settings file and Plenty Connect details
 * are the family's own tick boxes). Bringing one in adds its notes next to yours (a note with the same name is kept
 * twice). A single .md or .txt file, or a note sent with Send once, comes in as a new note.
 */
object NotesData : PlentyDataSource {
    override val appName = "Plenty Notes"
    override val kind = "notes"
    const val SETTINGS_FILE = "plenty-notes-settings.json"

    /** What a file can hold. [SETTINGS]: only in files from before 0.20.0 (now the family's own settings file). */
    enum class Part(val id: String) { NOTES("notes"), FILES("files"), TEMPLATES("templates"), BIN("bin"), SETTINGS("settings") }

    private val CHOOSABLE = listOf(Part.NOTES, Part.FILES, Part.TEMPLATES, Part.BIN)

    override fun parts(context: Context): List<Pair<String, String>> = CHOOSABLE.map {
        it.id to context.getString(when (it) {
            Part.NOTES -> R.string.nd_part_notes
            Part.FILES -> R.string.nd_part_files
            Part.TEMPLATES -> R.string.nd_part_templates
            else -> R.string.nd_part_bin
        })
    }

    private fun partsOf(ids: Set<String>) = CHOOSABLE.filter { it.id in ids }.toSet()

    override fun partLine(context: Context, part: String): String? {
        val store = NoteStore(context)
        val r = context.resources
        return try {
            when (part) {
                Part.NOTES.id -> {
                    val n = store.all().size
                    val f = store.folders().size
                    listOf(r.getQuantityString(R.plurals.nd_notes_count, n, n), r.getQuantityString(R.plurals.nd_folders_count, f, f)).joinToString(", ")
                }
                Part.FILES.id -> context.getString(R.string.nd_part_files_info)
                Part.TEMPLATES.id -> NoteTemplates.list(store).size.let { r.getQuantityString(R.plurals.nd_templates_count, it, it) }
                Part.BIN.id -> store.trashed().size.let { r.getQuantityString(R.plurals.nd_notes_count, it, it) }
                else -> null
            }
        } catch (_: Exception) {
            null
        }
    }

    override fun partSize(context: Context, part: String): Long = try {
        val store = NoteStore(context)
        when (part) {
            Part.NOTES.id -> store.all().sumOf { maxOf(0L, store.size(it.path)) }
            Part.FILES.id -> (listOf("") + store.folders() + NoteTemplates.DIR).sumOf { f ->
                store.list(if (f.isEmpty()) NoteFiles.DIR else "$f/${NoteFiles.DIR}").sumOf { it.size }
            }
            Part.TEMPLATES.id -> NoteTemplates.list(store).sumOf { maxOf(0L, store.size(it.path)) }
            Part.BIN.id -> store.list(NoteStore.TRASH).sumOf { it.size }
            else -> -1
        }
    } catch (_: Exception) {
        -1
    }

    /** Everything (Move to a new phone): notes, their files, templates. Made in storage, never all in memory. */
    override fun export(context: Context): PlentyExport = exportParts(context, NotesBackup.PARTS)

    override fun export(context: Context, parts: Set<String>): PlentyExport = exportParts(context, partsOf(parts))

    private fun exportParts(context: Context, parts: Set<Part>): PlentyExport {
        val f = org.plentysoftware.share.PlentyFiles.temp(context, ".zip")
        f.outputStream().buffered().use { zipTo(context, parts, it) }
        return PlentyExport(fileName(), "application/zip", f)
    }

    fun fileName() = "plenty-notes-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".zip"

    /** The parts picked, written to [out] as they're made (a backup with many photos is never all in memory). */
    fun zipTo(context: Context, parts: Set<Part>, out: java.io.OutputStream) {
        val store = NoteStore(context)
        val files = Part.FILES in parts
        ZipOutputStream(out).use { zip ->
            fun put(name: String, write: (java.io.OutputStream) -> Unit) {
                zip.putNextEntry(ZipEntry(name))
                write(zip)
                zip.closeEntry()
            }
            fun withFiles(path: String, text: String) {
                put(path) { it.write(text.toByteArray()) }
                if (files) for (f in NoteFiles.linked(text)) {
                    val p = NoteFiles.pathOf(path, f)
                    store.open(p)?.use { input -> put(p) { input.copyTo(it, 64 * 1024) } }
                }
            }
            if (Part.NOTES in parts) {
                store.all().forEach { n -> withFiles(n.path, store.read(n.path)) }
                // empty folders too
                val used = store.all().map { it.folder }.toSet()
                store.folders().filter { f -> used.none { it == f || it.startsWith("$f/") } }.forEach { f ->
                    zip.putNextEntry(ZipEntry("$f/"))
                    zip.closeEntry()
                }
            }
            if (Part.TEMPLATES in parts) NoteTemplates.list(store).forEach { t -> withFiles(t.path, store.read(t.path)) }
            if (Part.BIN in parts) {
                store.list(NoteStore.TRASH).forEach { f ->
                    store.open("${NoteStore.TRASH}/${f.name}")?.use { input -> put("${NoteStore.TRASH}/${f.name}") { input.copyTo(it, 64 * 1024) } }
                }
            }
            if (Part.SETTINGS in parts) {
                put(SETTINGS_FILE) { it.write(org.plentysoftware.settings.PlentySettingsFile.toJson(context).toString(2).toByteArray()) }
            }
        }
    }

    /** One folder's notes (and the folders in it) with their photos and files, for sending a copy to someone. */
    fun folderZip(context: Context, folder: String, out: java.io.OutputStream) {
        val store = NoteStore(context)
        val top = folder.substringBeforeLast('/', "").let { if (it.isEmpty()) "" else "$it/" }
        ZipOutputStream(out).use { zip ->
            fun put(name: String, write: (java.io.OutputStream) -> Unit) {
                zip.putNextEntry(ZipEntry(name.removePrefix(top)))
                write(zip)
                zip.closeEntry()
            }
            store.all().filter { it.folder == folder || it.folder.startsWith("$folder/") }.forEach { n ->
                val text = store.read(n.path)
                put(n.path) { it.write(text.toByteArray()) }
                for (f in NoteFiles.linked(text)) {
                    val p = NoteFiles.pathOf(n.path, f)
                    store.open(p)?.use { input -> put(p) { input.copyTo(it, 64 * 1024) } }
                }
            }
        }
    }

    /** A file from Export notes, a backup or a single note, from storage: read a piece at a time. */
    override fun importFile(context: Context, file: java.io.File, name: String?): String? = importFile(context, file, name, emptySet())

    override fun importFile(context: Context, file: java.io.File, name: String?, parts: Set<String>): String? {
        val head = org.plentysoftware.share.PlentyFiles.head(file, 4)
        val isZip = head.size >= 2 && head[0] == 0x50.toByte() && head[1] == 0x4B.toByte()
        if (!isZip) return import(context, file.inputStream().use { NoteFiles.readUpTo(it, MAX_NOTE.toLong()) }, name)
        return file.inputStream().buffered().use { importZip(context, it, if (parts.isEmpty()) null else partsOf(parts)) }
    }

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        val isZip = bytes.size > 4 && bytes[0] == 0x50.toByte() && bytes[1] == 0x4B.toByte()
        if (!isZip) {
            return importText(context, bytes.toString(Charsets.UTF_8), name?.substringBeforeLast('.'))
                ?: throw IllegalArgumentException(context.getString(R.string.nt_import_unknown))
        }
        return importZip(context, bytes.inputStream(), null)
    }

    /** A .zip of notes: only [only] of it (null: all of it). */
    private fun importZip(context: Context, input: java.io.InputStream, only: Set<Part>?): String {
        val store = NoteStore(context)
        fun wants(p: Part) = only == null || p in only
        var added = 0
        var templates = 0
        var settings = false
        var total = 0L
        // a note that had to get a new name ("Shopping 2"): its files go next to it, under the names it uses
        val renamed = HashMap<String, String>()
        ZipInputStream(input).use { zip ->
            while (true) {
                val entry = zip.nextEntry ?: break
                if (entry.isDirectory) continue
                val raw = entry.name.replace('\\', '/')
                // a broken or booby-trapped file can't fill the phone: a note is at most 5 MB, a file 50 MB, all 500 MB
                val data = readUpTo(zip, if (NoteStore.isNote(raw)) MAX_NOTE else NoteFiles.MAX_FILE.toInt()) ?: continue
                total += data.size
                if (total > MAX_ALL || added >= MAX_NOTES) break
                when {
                    raw == SETTINGS_FILE && only == null -> {
                        try {
                            org.plentysoftware.settings.PlentySettingsFile.fromJson(context, org.json.JSONObject(data.toString(Charsets.UTF_8)))
                            settings = true
                        } catch (_: Exception) {
                        }
                    }
                    raw == SETTINGS_FILE -> {}
                    raw.startsWith(NoteStore.TRASH + "/") -> {
                        if (!wants(Part.BIN)) continue
                        // the recycle bin: just its notes (named when and where they were)
                        val n = raw.removePrefix(NoteStore.TRASH + "/")
                        if ('/' !in n && NoteStore.isNote(n) && !n.startsWith(".")) store.writeBytes(store.unique("${NoteStore.TRASH}/$n"), data)
                    }
                    raw.startsWith(NoteTemplates.DIR + "/") && NoteStore.isNote(raw) -> {
                        if (!wants(Part.TEMPLATES)) continue
                        val n = NotesSync.safePath(raw.removePrefix(NoteTemplates.DIR + "/"), note = true)?.takeIf { '/' !in it } ?: continue
                        val path = store.unique("${NoteTemplates.DIR}/$n")
                        store.write(path, data.toString(Charsets.UTF_8))
                        renamed["${NoteTemplates.DIR}/$n"] = path
                        templates++
                    }
                    fileEntry(raw) != null -> if (wants(Part.FILES)) {
                        // into the folder its note went to (a .zip has each note before its files)
                        val path = fileEntry(raw)!!
                        val folder = if (path.startsWith(NoteFiles.DIR + "/")) "" else path.substringBeforeLast("/${NoteFiles.DIR}/", "")
                        val dest = (if (folder.isEmpty()) "" else "$folder/") + "${NoteFiles.DIR}/${path.substringAfterLast('/')}"
                        if (!store.exists(dest)) store.writeBytes(dest, data)
                    }
                    else -> {
                        if (!wants(Part.NOTES)) continue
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
        NotesSync.maybeSync(context, force = true)
        NotesSync.soon(context)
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
        NotesSync.soon(context)
        return context.getString(R.string.nt_imported_one, path.removeSuffix(".md"))
    }
}
