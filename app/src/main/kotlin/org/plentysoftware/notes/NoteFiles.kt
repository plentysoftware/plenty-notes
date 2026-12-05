package org.plentysoftware.notes

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.net.Uri
import java.io.ByteArrayOutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Photos and files in notes. Each sits next to its note, in a ".attachments" folder in the note's folder, and
 * the note links to it the ordinary Markdown way: ![photo](.attachments/photo-20261206-093000.jpg). So the note
 * still works in any Markdown app or on a computer, and a backup or a synced folder carries the files with it.
 *
 * Photos are made smaller on the way in (at most 2560 pixels across, which is still sharp on any screen) and
 * saved again as JPEG, which leaves out where and with what phone they were taken. Other files go in as they are.
 * In a locked note, its files are locked with the same password.
 */
object NoteFiles {
    const val DIR = ".attachments"
    /** The biggest file a note can hold. */
    const val MAX_FILE = 50L * 1024 * 1024
    /** The biggest file sent to Plenty Connect with its note (the server takes files up to 8 MB in one go). */
    const val MAX_SYNC = 8L * 1000 * 1000
    private const val MAX_SIDE = 2560
    /** Where the bin keeps the files of notes in it: ".trash/.files/<when it was deleted>". */
    private const val BIN_FILES = NoteStore.TRASH + "/.files"
    /** A link to one of the note's files: "(.attachments/name)", also written "(./.attachments/name)" or "<.attachments/name>". */
    private val LINK = Regex("""(?<=\(|\(\./|<)\.attachments/([^)\s"'<>/\\]+)""")
    private val IMAGE = setOf("jpg", "jpeg", "png", "gif", "webp", "bmp", "heic", "heif", "avif")

    /** The files a note links to (their names), in the order they're in the note. */
    fun linked(text: String): List<String> = LINK.findAll(text).map { decode(it.groupValues[1]) }.filter { it.isNotEmpty() && !it.startsWith(".") }.distinct().toList()

    private fun decode(name: String): String = try {
        java.net.URLDecoder.decode(name.replace("+", "%2B"), "UTF-8")
    } catch (_: Exception) {
        name
    }

    /** Where a note's file is, from the notes folder: "Recipes/.attachments/photo.jpg". */
    fun pathOf(notePath: String, name: String): String = folderOf(notePath).let { if (it.isEmpty()) "$DIR/$name" else "$it/$DIR/$name" }

    private fun folderOf(notePath: String) = notePath.substringBeforeLast('/', "")

    fun isImage(name: String) = name.substringAfterLast('.', "").lowercase() in IMAGE

    fun mime(name: String): String {
        val ext = name.substringAfterLast('.', "").lowercase()
        return when (ext) {
            "md" -> "text/markdown"
            "jpg", "jpeg" -> "image/jpeg"
            else -> android.webkit.MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext) ?: "application/octet-stream"
        }
    }

    /** How a file is written into a note: a picture for a photo, a link for anything else. */
    fun markdown(name: String): String = if (isImage(name)) "![${name.substringBeforeLast('.')}]($DIR/$name)" else "[📎 $name]($DIR/$name)"

    /** A file name that's safe everywhere and fits a Markdown link: no spaces, slashes or brackets. */
    fun safeName(name: String): String {
        val clean = name.trim().replace(Regex("[\\s\\\\/:*?\"<>|()\\[\\]#%]+"), "-").replace(Regex("-+\\."), ".").trim('-', '.').take(80)
        return clean.ifEmpty { "file" }
    }

    class Added(val name: String, val markdown: String, val tooBigToSync: Boolean)

    /**
     * Adds a photo or file from [uri] (another app's, the camera's) to the note at [notePath] (its folder is where
     * the file goes, even before the note is first saved). Locked with [key] when the note is locked. Throws with
     * plain words when the file can't be read or is too big.
     */
    fun add(context: Context, store: NoteStore, notePath: String, uri: Uri, key: NoteLock.Key?): Added {
        val cr = context.contentResolver
        var shownName: String? = null
        var size = -1L
        try {
            cr.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME, android.provider.OpenableColumns.SIZE), null, null, null)?.use { c ->
                if (c.moveToFirst()) {
                    shownName = c.getString(0)
                    if (!c.isNull(1)) size = c.getLong(1)
                }
            }
        } catch (_: Exception) {
        }
        if (size > MAX_FILE) throw IllegalArgumentException(context.getString(R.string.nf_too_big, MAX_FILE / 1024 / 1024))
        val type = cr.getType(uri).orEmpty()
        val raw = cr.openInputStream(uri)?.use { readUpTo(it, MAX_FILE) } ?: throw IllegalArgumentException(context.getString(R.string.nf_cant_read))
        val original = shownName ?: uri.lastPathSegment?.substringAfterLast('/') ?: "file"
        val photo = type.startsWith("image/") || isImage(original)
        val (bytes, name) = if (photo) shrink(raw, type, original) else raw to safeName(original)
        return save(store, notePath, name, bytes, key)
    }

    /** Adds [bytes] as the file [wanted] (unique in the note's folder). */
    fun save(store: NoteStore, notePath: String, wanted: String, bytes: ByteArray, key: NoteLock.Key?): Added {
        val name = free(store, notePath, safeName(wanted))
        store.writeBytes(pathOf(notePath, name), if (key != null) NoteLock.sealBytes(bytes, key) else bytes)
        return Added(name, markdown(name), bytes.size > MAX_SYNC)
    }

    /** A name not taken in that folder's files: "photo.jpg", "photo-2.jpg"... */
    private fun free(store: NoteStore, notePath: String, name: String): String {
        val taken = store.list(folderOf(notePath).let { if (it.isEmpty()) DIR else "$it/$DIR" }).map { it.name.lowercase() }.toSet()
        if (name.lowercase() !in taken) return name
        val ext = name.substringAfterLast('.', "").let { if (it.isEmpty()) "" else ".$it" }
        val base = name.removeSuffix(ext)
        var n = 2
        while ("$base-$n$ext".lowercase() in taken) n++
        return "$base-$n$ext"
    }

    /** A file in a note, opened (with the note's key when it's locked). Null when it isn't there. */
    fun read(store: NoteStore, notePath: String, name: String, key: NoteLock.Key?): ByteArray? {
        val bytes = store.readBytes(pathOf(notePath, name)) ?: return null
        return if (key != null) NoteLock.openBytes(bytes, key) else bytes
    }

    /** Takes a file out of a note (the link is taken out of the text by the editor). */
    fun remove(store: NoteStore, notePath: String, name: String) = store.deleteFile(pathOf(notePath, name))

    /** Photos a phone camera takes are big and say where they were taken: smaller, and saved again without that. */
    private fun shrink(raw: ByteArray, type: String, original: String): Pair<ByteArray, String> {
        val ext = original.substringAfterLast('.', "").lowercase()
        val stamp = SimpleDateFormat("yyyyMMdd-HHmmss", Locale.US).format(Date())
        // moving pictures, and small pictures that may be see-through, stay exactly as they are
        if (type == "image/gif" || ext == "gif" || ((type == "image/webp" || ext == "webp") && raw.size < 4 * 1024 * 1024)) {
            return raw to safeName(original)
        }
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(raw, 0, raw.size, bounds)
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return raw to safeName(original) // not a picture Android can read
        if ((type == "image/png" || ext == "png") && raw.size < 3 * 1024 * 1024 && maxOf(bounds.outWidth, bounds.outHeight) <= MAX_SIDE) {
            return raw to safeName(original)
        }
        var sample = 1
        while (maxOf(bounds.outWidth, bounds.outHeight) / (sample * 2) >= MAX_SIDE) sample *= 2
        var bmp = BitmapFactory.decodeByteArray(raw, 0, raw.size, BitmapFactory.Options().apply { inSampleSize = sample }) ?: return raw to safeName(original)
        val scale = MAX_SIDE.toFloat() / maxOf(bmp.width, bmp.height)
        val m = Matrix()
        if (scale < 1f) m.postScale(scale, scale)
        val turn = rotation(raw)
        if (turn != 0) m.postRotate(turn.toFloat())
        if (!m.isIdentity) {
            val turned = Bitmap.createBitmap(bmp, 0, 0, bmp.width, bmp.height, m, true)
            if (turned != bmp) bmp.recycle()
            bmp = turned
        }
        val out = ByteArrayOutputStream()
        bmp.compress(Bitmap.CompressFormat.JPEG, 85, out)
        bmp.recycle()
        val base = if (original.startsWith("IMG", true) || original.startsWith("PXL", true) || original.startsWith("image", true) || original == "file" || original.matches(Regex("\\d+(\\.\\w+)?"))) "photo-$stamp" else safeName(original.substringBeforeLast('.'))
        return out.toByteArray() to "$base.jpg"
    }

    private fun rotation(raw: ByteArray): Int = try {
        when (android.media.ExifInterface(raw.inputStream()).getAttributeInt(android.media.ExifInterface.TAG_ORIENTATION, android.media.ExifInterface.ORIENTATION_NORMAL)) {
            android.media.ExifInterface.ORIENTATION_ROTATE_90 -> 90
            android.media.ExifInterface.ORIENTATION_ROTATE_180 -> 180
            android.media.ExifInterface.ORIENTATION_ROTATE_270 -> 270
            else -> 0
        }
    } catch (_: Exception) {
        0
    }

    fun readUpTo(input: java.io.InputStream, max: Long): ByteArray {
        val out = ByteArrayOutputStream()
        val buf = ByteArray(64 * 1024)
        while (true) {
            val n = input.read(buf)
            if (n < 0) return out.toByteArray()
            if (out.size() + n > max) throw IllegalArgumentException("Too big")
            out.write(buf, 0, n)
        }
    }

    // ------------------------------------------------------------------ going with the note

    /**
     * A note moved to another folder: its files go with it. Returns the note's text, with a link changed where a
     * file had to get a new name (one of the same name was already there).
     */
    fun moved(store: NoteStore, from: String, to: String, text: String): String {
        if (folderOf(from) == folderOf(to)) return text
        var out = text
        for (name in linked(text)) {
            val bytes = store.readBytes(pathOf(from, name)) ?: continue
            val newName = free(store, to, name)
            store.writeBytes(pathOf(to, newName), bytes)
            store.deleteFile(pathOf(from, name))
            if (newName != name) out = out.replace("$DIR/$name", "$DIR/$newName")
        }
        return out
    }

    /** A note went to the bin: its files go with it (unless another note in its folder uses the same file). */
    fun toBin(store: NoteStore, path: String, text: String, at: Long) {
        val names = linked(text)
        if (names.isEmpty()) return
        val others = store.all().filter { it.folder == folderOf(path) && it.path != path }.flatMap { linked(store.read(it.path)) }.toSet()
        for (name in names) {
            if (name in others) continue
            val bytes = store.readBytes(pathOf(path, name)) ?: continue
            store.writeBytes("$BIN_FILES/$at/$name", bytes)
            store.deleteFile(pathOf(path, name))
        }
    }

    /** A note came back from the bin to [path]: its files go back next to it. Returns its text (links fixed if renamed). */
    fun fromBin(store: NoteStore, at: Long, path: String, text: String): String {
        var out = text
        for (info in store.list("$BIN_FILES/$at")) {
            val bytes = store.readBytes("$BIN_FILES/$at/${info.name}") ?: continue
            val newName = free(store, path, info.name)
            store.writeBytes(pathOf(path, newName), bytes)
            if (newName != info.name) out = out.replace("$DIR/${info.name}", "$DIR/$newName")
        }
        store.deleteDir("$BIN_FILES/$at")
        return out
    }

    fun dropFromBin(store: NoteStore, at: Long) = store.deleteDir("$BIN_FILES/$at")

    /**
     * Files no note links to any more (the link was deleted from the text) are deleted once they're 30 days old,
     * like the bin. Ones that came from elsewhere (a synced folder) are left alone if anything might still use them.
     */
    fun tidy(store: NoteStore, now: Long = System.currentTimeMillis()) {
        val cutoff = now - org.plentysoftware.bin.PlentyBin.DAYS * 24 * 3600_000L
        val notes = store.all()
        val used = HashSet<String>()
        notes.forEach { n -> linked(store.read(n.path)).forEach { used.add(pathOf(n.path, it)) } }
        val folders = listOf("") + store.folders()
        for (f in folders) {
            val dir = if (f.isEmpty()) DIR else "$f/$DIR"
            for (info in store.list(dir)) {
                val p = "$dir/${info.name}"
                if (p !in used && info.modified in 1 until cutoff) store.deleteFile(p)
            }
        }
    }
}
