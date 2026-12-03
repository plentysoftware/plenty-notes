package org.plentysoftware.notes

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.documentfile.provider.DocumentFile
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
) {
    val title: String get() = path.substringAfterLast('/').removeSuffix(".md")
    val folder: String get() = if ('/' in path) path.substringBeforeLast('/') else ""
}

/**
 * Notes are plain Markdown files in a folder, so any other app (or a computer, through Nextcloud, Syncthing
 * or a USB cable) can open them. By default the folder is inside the app; in settings you can pick any
 * folder instead, including a cloud folder. Folders inside it are the note folders. Deleted notes go to a
 * ".trash" folder in it first. Call from a background thread.
 */
class NoteStore(private val context: Context) {
    private val prefs = context.getSharedPreferences("plenty_notes", Context.MODE_PRIVATE)

    val pickedFolder: Uri? get() = prefs.getString(FOLDER, null)?.let(Uri::parse)

    fun setFolder(uri: Uri?) {
        if (uri != null) {
            try {
                context.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
            } catch (_: Exception) {
            }
        }
        prefs.edit().putString(FOLDER, uri?.toString()).apply()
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
        walk(root(), "", out)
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

    private fun walk(dir: DocumentFile, prefix: String, out: MutableList<Note>) {
        dir.listFiles().forEach { file ->
            val name = file.name ?: return@forEach
            if (name.startsWith(".")) return@forEach
            if (file.isDirectory) {
                walk(file, "$prefix$name/", out)
            } else if (name.endsWith(".md", true) || name.endsWith(".txt", true)) {
                val text = try {
                    context.contentResolver.openInputStream(file.uri)?.use { it.bufferedReader().readText().take(PREVIEW_READ) }.orEmpty()
                } catch (_: Exception) {
                    ""
                }
                val (ticked, boxes) = boxes(text)
                out.add(Note(prefix + name, file.lastModified(), preview(text), tags(text), ticked, boxes))
            }
        }
    }

    fun read(path: String): String {
        val file = find(path) ?: return ""
        return context.contentResolver.openInputStream(file.uri)?.use { it.bufferedReader().readText() }.orEmpty()
    }

    fun exists(path: String) = find(path) != null

    private fun find(path: String): DocumentFile? {
        var dir = root()
        val parts = path.split('/')
        if (parts.any { it == ".." || it == "." }) return null
        parts.dropLast(1).forEach { part -> dir = dir.findFile(part)?.takeIf { it.isDirectory } ?: return null }
        return dir.findFile(parts.last())
    }

    // ------------------------------------------------------------------ writing

    /** Saves [text] to [path], making folders as needed. */
    fun write(path: String, text: String) {
        val dir = folder(path.substringBeforeLast('/', ""))
        val name = path.substringAfterLast('/')
        require(name.isNotEmpty() && name != "." && name != "..") { "Not a note's name: $name" }
        val file = dir.findFile(name) ?: dir.createFile("text/markdown", name.removeSuffix(".md"))
            ?: throw IllegalStateException("Couldn't make the note's file")
        // some file pickers add their own extension; make sure it's .md
        if (file.name != name) file.renameTo(name)
        context.contentResolver.openOutputStream(file.uri, "wt")!!.use { it.write(text.toByteArray()) }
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

    /** Moves or renames a note. Returns its new path (made unique if the name is taken). */
    fun move(from: String, to: String): String {
        if (from == to) return from
        val target = unique(to)
        write(target, read(from))
        find(from)?.delete()
        renamed(from, target)
        return target
    }

    /** A note's file got a new name or folder: its sharing, and what it's in step with, go with it. */
    fun renamed(from: String, to: String) {
        NoteShares.moved(context, from, to)
        NotesSync.moved(context, from, to)
    }

    /** Deletes a note's file for good (used when a note is renamed: its text is already in the new file). */
    fun delete(path: String) {
        find(path)?.delete()
    }

    /** Moves a note to the trash folder (".trash" in the notes folder). */
    fun trash(path: String) {
        val text = read(path)
        val name = path.substringAfterLast('/')
        val trash = folder(TRASH)
        val trashed = trash.createFile("text/markdown", System.currentTimeMillis().toString() + " " + name.removeSuffix(".md"))
        if (trashed != null) {
            context.contentResolver.openOutputStream(trashed.uri, "wt")!!.use { it.write(text.toByteArray()) }
        }
        find(path)?.delete()
        org.plentysoftware.bin.PlentyBin.markDeleted(context)
    }

    /** Notes in the recycle bin: (file name, when it was deleted). Ones older than 30 days are deleted for good here. */
    fun trashed(): List<Pair<String, Long>> {
        val cutoff = System.currentTimeMillis() - org.plentysoftware.bin.PlentyBin.DAYS * 24 * 3600_000L
        val files = root().findFile(TRASH)?.takeIf { it.isDirectory }?.listFiles() ?: return emptyList()
        return files.mapNotNull { f ->
            val n = f.name ?: return@mapNotNull null
            val at = n.substringBefore(' ').toLongOrNull() ?: f.lastModified()
            if (at < cutoff) {
                f.delete()
                null
            } else n to at
        }.sortedByDescending { it.second }
    }

    /** Puts a note from the recycle bin back in the top folder. Returns its path. */
    fun restore(trashedName: String): String {
        val file = root().findFile(TRASH)?.findFile(trashedName) ?: throw IllegalStateException("Gone")
        val text = context.contentResolver.openInputStream(file.uri)?.use { it.bufferedReader().readText() }.orEmpty()
        val name = trashedName.substringAfter(' ').removeSuffix(".md") + ".md"
        val path = unique(name)
        write(path, text)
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
        val base = path.removeSuffix(".md")
        var n = 2
        while (exists("$base $n.md")) n++
        return "$base $n.md"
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
        private const val FOLDER = "folder"
        private const val PINNED = "pinned"
        const val TRASH = ".trash"
        private const val PREVIEW_READ = 4000

        /** A safe file name from a title: no slashes or characters file systems refuse. */
        fun fileName(title: String): String {
            val clean = title.replace(Regex("[\\\\/:*?\"<>|\\n\\r\\t]"), " ").trim().take(80)
            return (clean.ifEmpty { "Untitled" }) + ".md"
        }

        /** The first lines of a note, without Markdown marks, for the list. */
        fun preview(text: String): String = text.lineSequence()
            .map { it.trim().trimStart('#', '-', '*', '>', ' ').replace("[ ]", "☐").replace("[x]", "☑").replace("**", "").replace("__", "") }
            .filter { it.isNotEmpty() }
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
    }
}
