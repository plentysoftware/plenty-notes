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
        var total = 0L
        ZipInputStream(bytes.inputStream()).use { zip ->
            while (true) {
                val entry = zip.nextEntry ?: break
                if (entry.isDirectory) continue
                // only notes, and only inside the notes folder (no "..", nothing hidden like the recycle bin)
                val path = NotesSync.safePath(entry.name.replace('\\', '/'), note = true) ?: continue
                // a broken or booby-trapped file can't fill the phone: a note is at most 5 MB, all of them 500 MB
                val text = readUpTo(zip, MAX_NOTE) ?: continue
                total += text.size
                if (total > MAX_ALL || added >= MAX_NOTES) break
                store.write(store.unique(path), text.toString(Charsets.UTF_8))
                added++
            }
        }
        NotesSync.maybeSync(context, force = true)
        return context.resources.getQuantityString(R.plurals.nt_imported, added, added)
    }

    private const val MAX_NOTE = 5 * 1024 * 1024
    private const val MAX_ALL = 500L * 1024 * 1024
    private const val MAX_NOTES = 50_000

    /** The entry's bytes, or null when it's bigger than [max]. */
    private fun readUpTo(zip: ZipInputStream, max: Int): ByteArray? {
        val out = java.io.ByteArrayOutputStream()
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
