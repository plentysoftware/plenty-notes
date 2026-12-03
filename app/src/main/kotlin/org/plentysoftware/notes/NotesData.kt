package org.plentysoftware.notes

import android.content.Context
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.zip.ZipInputStream

/**
 * Move your data for Plenty Notes: every note in one .zip (the same as a backup, folders kept). Bringing one
 * in adds its notes next to yours (a note with the same name is kept twice). A single .md or .txt file, or a
 * note sent with Send once, comes in as a new note.
 */
object NotesData : PlentyDataSource {
    override val appName = "Plenty Notes"
    override val kind = "notes"

    override fun export(context: Context) = PlentyExport(
        "plenty-notes-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".zip",
        "application/zip",
        NotesBackup.zip(context),
    )

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        val store = NoteStore(context)
        val isZip = bytes.size > 4 && bytes[0] == 0x50.toByte() && bytes[1] == 0x4B.toByte()
        if (!isZip) {
            return importText(context, bytes.toString(Charsets.UTF_8), name?.substringBeforeLast('.'))
                ?: throw IllegalArgumentException(context.getString(R.string.nt_import_unknown))
        }
        var added = 0
        ZipInputStream(bytes.inputStream()).use { zip ->
            while (true) {
                val entry = zip.nextEntry ?: break
                val path = entry.name.trimStart('/')
                if (entry.isDirectory || path.split('/').any { it.startsWith(".") || it == ".." }) continue
                if (!path.endsWith(".md", true) && !path.endsWith(".txt", true)) continue
                store.write(store.unique(path), zip.readBytes().toString(Charsets.UTF_8))
                added++
            }
        }
        NotesSync.maybeSync(context, force = true)
        return context.resources.getQuantityString(R.plurals.nt_imported, added, added)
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
