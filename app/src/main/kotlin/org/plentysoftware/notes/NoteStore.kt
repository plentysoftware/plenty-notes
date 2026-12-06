package org.plentysoftware.notes

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.documentfile.provider.DocumentFile
import org.json.JSONObject
import java.io.File

/** A note: one Markdown (.md) file. [path] is relative to the notes folder, like "Recipes/Pasta.md". */
data class Note(
    val path: String,
    val modified: Long,
    val preview: String,
    val tags: List<String>,
    /** Checkboxes in the note: how many ticked, out of how many. */
    val ticked: Int = 0,
    val boxes: Int = 0,
    /** Locked with a password of its own ([NoteLock]): no preview, tags or search inside. */
    val locked: Boolean = false,
    /** Photos and files in it. */
    val files: Int = 0,
    /** When it was made (first seen here, for notes made before 0.9). */
    val created: Long = modified,
    /** Its whole text in lower case, for search (empty when locked). */
    val search: String = "",
) {
    val title: String get() = path.substringAfterLast('/').removeSuffix(".md").removeSuffix(".txt")
    val folder: String get() = if ('/' in path) path.substringBeforeLast('/') else ""
}

/**
 * Notes are plain Markdown files in a folder, so any other app (or a computer, through Nextcloud, Syncthing
 * or a USB cable) can open them. By default the folder is inside the app; in settings you can pick any
 * folder instead, including a cloud folder. Folders inside it are the note folders. Deleted notes go to a
 * ".trash" folder in it first. Photos and files in a note sit next to it, in ".attachments" in the same folder,
 * and templates in ".templates" at the top. Call from a background thread.
 */
class NoteStore(private val context: Context) {
    private val prefs = context.getSharedPreferences("plenty_notes", Context.MODE_PRIVATE)

    val pickedFolder: Uri? get() = (prefs.getString(FOLDER, null) ?: legacyFolder())?.let(Uri::parse)

    /** Before 0.20.0 the folder was kept as "folder": moved to a name settings files know is this phone's own. */
    private fun legacyFolder(): String? {
        val old = prefs.getString(OLD_FOLDER, null) ?: return null
        prefs.edit().putString(FOLDER, old).remove(OLD_FOLDER).apply()
        return old
    }

    fun setFolder(uri: Uri?) {
        if (uri != null) {
            try {
                context.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
            } catch (_: Exception) {
            }
        }
        prefs.edit().putString(FOLDER, uri?.toString()).remove(OLD_FOLDER).apply()
    }

    /** The notes folder's name, for showing in settings. */
    fun folderName(): String? = pickedFolder?.let { DocumentFile.fromTreeUri(context, it)?.name }

    fun root(): DocumentFile {
        pickedFolder?.let { uri ->
            DocumentFile.fromTreeUri(context, uri)?.takeIf { it.canWrite() }?.let { return it }
        }
        val dir = File(context.filesDir, "Notes").apply { mkdirs() }
        return DocumentFile.fromFile(dir)
    }

    // ------------------------------------------------------------------ reading

    fun all(): List<Note> {
        val out = ArrayList<Note>()
        val made = NoteTimes.all(context)
        walk(root(), "", out, made)
        NoteTimes.learn(context, out.map { it.path to it.modified })
        return out
    }

    fun folders(): List<String> {
        val out = ArrayList<String>()
        fun go(dir: DocumentFile, prefix: String) {
            dir.listFiles().filter { it.isDirectory && !it.name.orEmpty().startsWith(".") }.forEach {
                val path = prefix + it.name
                out.add(path)
                go(it, "$path/")
            }
        }
        go(root(), "")
        return out.sorted()
    }

    private fun walk(dir: DocumentFile, prefix: String, out: MutableList<Note>, made: Map<String, Long>) {
        dir.listFiles().forEach { file ->
            val name = file.name ?: return@forEach
            if (name.startsWith(".")) return@forEach
            if (file.isDirectory) {
                walk(file, "$prefix$name/", out, made)
            } else if (isNote(name)) {
                val text = try {
                    context.contentResolver.openInputStream(file.uri)?.use { it.bufferedReader().readText().take(SEARCH_READ) }.orEmpty()
                } catch (_: Exception) {
                    ""
                }
                out.add(noteOf(prefix + name, file.lastModified(), text, made[prefix + name]))
            }
        }
    }

    fun read(path: String): String {
        val file = find(path) ?: return ""
        return context.contentResolver.openInputStream(file.uri)?.use { it.bufferedReader().readText() }.orEmpty()
    }

    /** One note's details, read again (after it changed). Null when it's not there. */
    fun note(path: String): Note? {
        val file = find(path)?.takeIf { it.isFile } ?: return null
        return noteOf(path, file.lastModified(), read(path).take(SEARCH_READ), NoteTimes.all(context)[path])
    }

    fun exists(path: String) = find(path) != null

    private fun find(path: String): DocumentFile? {
        var dir = root()
        val parts = path.split('/')
        if (parts.any { it == ".." || it == "." || it.isEmpty() }) return null
        parts.dropLast(1).forEach { part -> dir = dir.findFile(part)?.takeIf { it.isDirectory } ?: return null }
        return dir.findFile(parts.last())
    }

    /** Any file's bytes (a photo in a note), or null when it isn't there. */
    fun readBytes(path: String): ByteArray? {
        val file = find(path)?.takeIf { it.isFile } ?: return null
        return context.contentResolver.openInputStream(file.uri)?.use { it.readBytes() }
    }

    /** Any file, to read a piece at a time (a big photo or file in a note), or null when it isn't there. */
    fun open(path: String): java.io.InputStream? {
        val file = find(path)?.takeIf { it.isFile } ?: return null
        return context.contentResolver.openInputStream(file.uri)
    }

    fun size(path: String): Long = find(path)?.length() ?: -1

    /** When a file last changed (0 when it isn't there). */
    fun modified(path: String): Long = find(path)?.lastModified() ?: 0

    /** A file in a folder: its name, size and when it last changed. */
    class FileInfo(val name: String, val size: Long, val modified: Long)

    private fun dirAt(dir: String): DocumentFile? {
        var d = root()
        if (dir.isEmpty()) return d
        val parts = dir.split('/')
        if (parts.any { it == ".." || it == "." || it.isEmpty() }) return null
        parts.forEach { part -> d = d.findFile(part)?.takeIf { it.isDirectory } ?: return null }
        return d
    }

    /** The files in a folder, like a note folder's ".attachments". */
    fun list(dir: String): List<FileInfo> =
        dirAt(dir)?.listFiles()?.filter { it.isFile }?.mapNotNull { f -> f.name?.let { FileInfo(it, f.length(), f.lastModified()) } }.orEmpty()

    /** Deletes a folder and everything in it (a note's files in the bin, once the note is gone for good). */
    fun deleteDir(dir: String) {
        if (dir.isEmpty()) return
        dirAt(dir)?.delete()
    }

    // ------------------------------------------------------------------ writing

    /** Saves [text] to [path], making folders as needed. */
    fun write(path: String, text: String) = writeBytes(path, text.toByteArray())

    /** Saves any file (a note, a photo in one) at [path], making folders as needed. */
    fun writeBytes(path: String, bytes: ByteArray) = writeFrom(path) { it.write(bytes) }

    /** The same, copied from [input] a piece at a time (a big file from your other phone). */
    fun writeStream(path: String, input: java.io.InputStream) = writeFrom(path) { input.copyTo(it, 256 * 1024) }

    private fun writeFrom(path: String, write: (java.io.OutputStream) -> Unit) {
        val dir = folder(path.substringBeforeLast('/', ""))
        val name = path.substringAfterLast('/')
        require(name.isNotEmpty() && name != "." && name != "..") { "Not a file name: $name" }
        val file = dir.findFile(name) ?: create(dir, name) ?: throw IllegalStateException("Couldn't make the file")
        // some file pickers add their own extension; make sure the name is the one asked for
        if (file.name != name) file.renameTo(name)
        context.contentResolver.openOutputStream(file.uri, "wt")!!.use { write(it) }
        if (isNote(name)) NoteTimes.made(context, path)
    }

    /** A new file: the type picked from its name, so a cloud folder doesn't add a second extension. */
    private fun create(dir: DocumentFile, name: String): DocumentFile? {
        val ext = name.substringAfterLast('.', "").lowercase()
        val type = when (ext) {
            "md" -> "text/markdown"
            "txt" -> "text/plain"
            else -> android.webkit.MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext) ?: "application/octet-stream"
        }
        // with a known type the folder adds the extension itself; with an unknown one it's kept in the name
        return dir.createFile(type, if (type == "application/octet-stream") name else name.substringBeforeLast('.'))
    }

    /** Sets when a note was last changed (notes in the app's own folder only: a picked folder keeps the time it was written). */
    fun setModified(path: String, time: Long) {
        if (pickedFolder != null || time <= 0) return
        val parts = path.split('/')
        if (parts.any { it.isEmpty() || it == "." || it == ".." }) return
        try {
            File(File(context.filesDir, "Notes"), path).takeIf { it.isFile }?.setLastModified(time)
        } catch (_: Exception) {
        }
    }

    /** Moves or renames a note (with its photos and files). Returns its new path (made unique if the name is taken). */
    fun move(from: String, to: String): String {
        if (from == to) return from
        val target = unique(to)
        val text = NoteFiles.moved(this, from, target, read(from))
        write(target, text)
        find(from)?.delete()
        renamed(from, target)
        return target
    }

    /** A note's file got a new name or folder: its pin, sharing, lock and what it's in step with go with it. */
    fun renamed(from: String, to: String) {
        if (from == to) return
        NoteShares.moved(context, from, to)
        NotesSync.moved(context, from, to)
        NoteLock.moved(from, to)
        NoteTimes.moved(context, from, to)
        NoteHistory.moved(context, from, to)
        if (from in pinned()) {
            setPinned(from, false)
            setPinned(to, true)
        }
    }

    /** Deletes a note's file for good (used when a note is renamed: its text is already in the new file). */
    fun delete(path: String) {
        find(path)?.delete()
    }

    /** Deletes any file (a photo taken out of a note). */
    fun deleteFile(path: String) {
        find(path)?.takeIf { it.isFile }?.delete()
    }

    /**
     * Moves a note to the recycle bin (".trash" in the notes folder). Its file there is named after when it was
     * deleted and where it was, so it goes back to the same folder. Its photos and files go to the bin with it
     * (".trash/.files/<when>"), and come back with it.
     */
    fun trash(path: String) {
        val text = read(path)
        val at = System.currentTimeMillis()
        val trash = folder(TRASH)
        val name = trashName(at, path)
        val trashed = create(trash, name)
        if (trashed != null) {
            if (trashed.name != name) trashed.renameTo(name)
            context.contentResolver.openOutputStream(trashed.uri, "wt")!!.use { it.write(text.toByteArray()) }
        }
        NoteFiles.toBin(this, path, text, at)
        find(path)?.delete()
        if (path in pinned()) setPinned(path, false)
        NoteLock.forget(path)
        org.plentysoftware.bin.PlentyBin.markDeleted(context)
    }

    /** Notes in the recycle bin: (file name, when it was deleted). Ones older than 30 days are deleted for good here. */
    fun trashed(): List<Pair<String, Long>> {
        val cutoff = System.currentTimeMillis() - org.plentysoftware.bin.PlentyBin.DAYS * 24 * 3600_000L
        val files = root().findFile(TRASH)?.takeIf { it.isDirectory }?.listFiles() ?: return emptyList()
        return files.filter { it.isFile }.mapNotNull { f ->
            val n = f.name ?: return@mapNotNull null
            val at = n.substringBefore(' ').toLongOrNull() ?: f.lastModified()
            if (at < cutoff) {
                f.delete()
                NoteFiles.dropFromBin(this, at)
                null
            } else n to at
        }.sortedByDescending { it.second }
    }

    /** The text of a note in the recycle bin (to look at it before putting it back). */
    fun readTrashed(trashedName: String): String {
        val file = root().findFile(TRASH)?.findFile(trashedName) ?: return ""
        return context.contentResolver.openInputStream(file.uri)?.use { it.bufferedReader().readText() }.orEmpty()
    }

    /** Puts a note from the recycle bin back where it was (its folder is made again if it's gone). Returns its path. */
    fun restore(trashedName: String): String {
        val file = root().findFile(TRASH)?.findFile(trashedName) ?: throw IllegalStateException("Gone")
        val text = context.contentResolver.openInputStream(file.uri)?.use { it.bufferedReader().readText() }.orEmpty()
        val was = trashedPath(trashedName)
        // a folder that's someone else's view only one now: back at the top instead
        val path = unique(if (was.contains('/') && !NotesSync.canAddTo(context, was.substringBeforeLast('/'))) was.substringAfterLast('/') else was)
        val at = trashedName.substringBefore(' ').toLongOrNull()
        val back = if (at != null) NoteFiles.fromBin(this, at, path, text) else text
        write(path, back)
        file.delete()
        return path
    }

    fun emptyTrash() {
        root().findFile(TRASH)?.listFiles()?.forEach { it.delete() }
    }

    /** Renames or moves a folder (and everything in it). */
    fun renameFolder(from: String, to: String) {
        if (from == to) return
        all().filter { it.folder == from || it.folder.startsWith("$from/") }.forEach { note ->
            move(note.path, to + note.path.removePrefix(from))
        }
        // empty folders inside it too
        folders().filter { it == from || it.startsWith("$from/") }.forEach { makeFolder(to + it.removePrefix(from)) }
        deleteFolderIfEmpty(from)
        NoteShares.folderMoved(context, from, to)
        NotesSync.folderMoved(context, from, to)
    }

    /** Deletes a folder if nothing (no notes, at any depth) is left in it. Returns whether it went. */
    fun deleteFolderIfEmpty(path: String): Boolean {
        if (all().any { it.folder == path || it.folder.startsWith("$path/") }) return false
        var dir = root()
        path.split('/').forEach { part -> dir = dir.findFile(part)?.takeIf { it.isDirectory } ?: return true }
        return dir.delete()
    }

    fun makeFolder(path: String) {
        folder(path)
    }

    /** A free name like "Shopping.md", "Shopping 2.md"... in that folder. */
    fun unique(path: String): String {
        if (!exists(path)) return path
        val ext = "." + path.substringAfterLast('.', "md")
        val base = path.removeSuffix(ext)
        var n = 2
        while (exists("$base $n$ext")) n++
        return "$base $n$ext"
    }

    private fun folder(path: String): DocumentFile {
        var dir = root()
        if (path.isEmpty()) return dir
        // ".." and "." never: a folder name from someone else's shared note can't reach outside the notes folder
        path.split('/').filter { it.isNotEmpty() && it != "." && it != ".." }.forEach { part ->
            dir = dir.findFile(part)?.takeIf { it.isDirectory } ?: dir.createDirectory(part) ?: throw IllegalStateException("Couldn't make the folder $part")
        }
        return dir
    }

    // ------------------------------------------------------------------ pins

    fun pinned(): Set<String> = prefs.getStringSet(PINNED, emptySet())!!
    fun setPinned(path: String, on: Boolean) {
        val now = pinned().toMutableSet()
        if (on) now.add(path) else now.remove(path)
        prefs.edit().putStringSet(PINNED, now).apply()
    }

    companion object {
        /** The notes folder picked (a tree uri: this phone's own, never in a settings file). */
        private const val FOLDER = "folder_tree_uri"
        private const val OLD_FOLDER = "folder"
        private const val PINNED = "pinned"
        const val TRASH = ".trash"
        /** How much of each note is read for the list and search: all of nearly every note. */
        private const val SEARCH_READ = 200_000
        /** In a bin file's name, between the folders of where it was (a "/" can't be in a file name). */
        private const val TRASH_SLASH = " ⁄ "

        fun isNote(name: String) = name.endsWith(".md", true) || name.endsWith(".txt", true)

        fun noteOf(path: String, modified: Long, text: String, made: Long?): Note {
            val locked = NoteLock.isLocked(text)
            if (locked) return Note(path, modified, "", emptyList(), locked = true, created = made ?: modified)
            val (ticked, boxes) = boxes(text)
            return Note(
                path, modified, preview(text), tags(text), ticked, boxes,
                files = NoteFiles.linked(text).size, created = made ?: modified, search = text.lowercase(),
            )
        }

        /** A safe file name from a title: no slashes or characters file systems refuse. */
        fun fileName(title: String): String {
            val clean = title.replace(Regex("[\\\\/:*?\"<>|\\n\\r\\t]"), " ").trim().take(80)
            return (clean.ifEmpty { "Untitled" }) + ".md"
        }

        /** A bin file's name: when it was deleted, then where it was ("1700000000000 Recipes ⁄ Pasta.md"). */
        fun trashName(at: Long, path: String): String {
            val full = "$at " + path.replace("/", TRASH_SLASH)
            // a folder can only take names so long: then just the note's own name (it goes back to the top)
            return if (full.length <= 200) full else "$at " + path.substringAfterLast('/').take(150)
        }

        /** Where a note in the bin was (bins from before 0.9 knew only the name: those go back to the top). */
        fun trashedPath(trashedName: String): String {
            val p = trashedName.substringAfter(' ').split(TRASH_SLASH).map { it.trim() }.filter { it.isNotEmpty() && it != "." && it != ".." && !it.startsWith(".") }
            val joined = p.joinToString("/").ifEmpty { "Untitled.md" }
            return if (isNote(joined)) joined else "$joined.md"
        }

        /** The first lines of a note, without Markdown marks, for the list. */
        fun preview(text: String): String = text.lineSequence()
            .filter { !it.trimStart().startsWith("![") }
            .map { it.trim().trimStart('#', '-', '*', '>', ' ').replace("[ ]", "☐").replace("[x]", "☑").replace("**", "").replace("__", "") }
            .filter { it.isNotEmpty() && !it.startsWith("|---") && it.any { c -> c.isLetterOrDigit() } }
            .take(3)
            .joinToString(" · ")
            .take(160)

        /** Ticked and all checkboxes ("- [x]" and "- [ ]") in a note. */
        fun boxes(text: String): Pair<Int, Int> {
            var ticked = 0
            var all = 0
            text.lineSequence().map { it.trimStart() }.forEach { l ->
                if (l.startsWith("- [ ]") || l.startsWith("* [ ]")) all++
                if (l.startsWith("- [x]", true) || l.startsWith("* [x]", true)) { all++; ticked++ }
            }
            return ticked to all
        }

        /** #tags in a note's text (not headings: "# Title" has a space after the #). */
        fun tags(text: String): List<String> = Regex("(?:^|\\s)#([\\p{L}\\p{N}_-]{1,40})").findAll(text).map { it.groupValues[1].lowercase() }.distinct().toList()

        /** Words in a note (for its details). */
        fun words(text: String): Int = Regex("[\\p{L}\\p{N}][\\p{L}\\p{N}'’_-]*").findAll(text).count()
    }
}

/**
 * When each note was made. A file only knows when it was last changed, so the first time a note is seen (or
 * written) is kept here, by path, and goes with it when it's renamed. In the app's files, never in the notes folder.
 */
object NoteTimes {
    private const val FILE = "notes_made.json"
    @Volatile
    private var cache: MutableMap<String, Long>? = null
    private val lock = Any()

    private fun file(c: Context) = File(c.filesDir, FILE)

    fun all(c: Context): Map<String, Long> = synchronized(lock) { load(c).toMap() }

    private fun load(c: Context): MutableMap<String, Long> {
        cache?.let { return it }
        val m = HashMap<String, Long>()
        try {
            val f = file(c)
            if (f.exists()) {
                val o = JSONObject(f.readText())
                o.keys().forEach { k -> m[k] = o.optLong(k) }
            }
        } catch (_: Exception) {
        }
        cache = m
        return m
    }

    private fun save(c: Context, m: Map<String, Long>) {
        try {
            val f = file(c)
            val tmp = File(f.parentFile, f.name + ".tmp")
            tmp.writeText(JSONObject(m as Map<*, *>).toString())
            tmp.renameTo(f)
        } catch (_: Exception) {
        }
    }

    /** Notes seen in the list: the ones new here get the time they were last changed; gone ones are forgotten. */
    fun learn(c: Context, seen: List<Pair<String, Long>>) = synchronized(lock) {
        val m = load(c)
        var changed = false
        val here = HashSet<String>()
        for ((p, t) in seen) {
            here.add(p)
            if (p !in m) {
                m[p] = t
                changed = true
            }
        }
        // keep the list small: only notes that are here
        if (m.keys.retainAll(here)) changed = true
        if (changed) save(c, m)
    }

    fun made(c: Context, path: String) = synchronized(lock) {
        val m = load(c)
        if (path !in m) {
            m[path] = System.currentTimeMillis()
            save(c, m)
        }
    }

    fun moved(c: Context, from: String, to: String) = synchronized(lock) {
        val m = load(c)
        val t = m.remove(from) ?: return@synchronized
        m[to] = t
        save(c, m)
    }
}
