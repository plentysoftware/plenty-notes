package org.plentysoftware.notes

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.documentfile.provider.DocumentFile
import org.plentysoftware.connect.Connect
import org.fossify.commons.helpers.ensureBackgroundThread
import java.io.ByteArrayOutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.atomic.AtomicBoolean
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

/**
 * Backups: every note (with its folders) in one .zip, to a folder or cloud folder you pick and to Plenty
 * Connect (which keeps the last 10). Unzip one anywhere to get the notes back as .md files.
 */
object NotesBackup {
    private const val KEEP = 10
    private const val DAY = 24 * 60 * 60 * 1000L
    private val running = AtomicBoolean(false)
    private fun prefs(c: Context) = c.getSharedPreferences("plenty_notes_backup", Context.MODE_PRIVATE)

    fun folder(c: Context): Uri? = prefs(c).getString("folder", null)?.let(Uri::parse)
    fun setFolder(c: Context, uri: Uri) {
        try {
            c.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        } catch (_: Exception) {
        }
        prefs(c).edit().putString("folder", uri.toString()).apply()
    }
    fun folderName(c: Context) = folder(c)?.let { DocumentFile.fromTreeUri(c, it)?.name }
    fun toServer(c: Context) = prefs(c).getBoolean("server", true)
    fun setToServer(c: Context, on: Boolean) = prefs(c).edit().putBoolean("server", on).apply()
    fun daily(c: Context) = prefs(c).getBoolean("daily", false)
    fun setDaily(c: Context, on: Boolean) = prefs(c).edit().putBoolean("daily", on).apply()
    fun last(c: Context) = prefs(c).getLong("last", 0)
    fun lastProblem(c: Context): String? = prefs(c).getString("problem", null)

    fun maybeDaily(c: Context) {
        if (daily(c) && System.currentTimeMillis() - last(c) > DAY) backUp(c, null)
    }

    /** Every note (with its folders) in one .zip. */
    fun zip(context: Context): ByteArray {
        val store = NoteStore(context)
        val out = ByteArrayOutputStream()
        ZipOutputStream(out).use { zip ->
            store.all().forEach { note ->
                zip.putNextEntry(ZipEntry(note.path))
                zip.write(store.read(note.path).toByteArray())
                zip.closeEntry()
            }
        }
        return out.toByteArray()
    }

    fun backUp(context: Context, done: ((String?) -> Unit)?) {
        val app = context.applicationContext
        if (!running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                val out = ByteArrayOutputStream().apply { write(zip(app)) }
                val bytes = out.toByteArray()
                val name = "plenty-notes-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".zip"
                var saved = false
                folder(app)?.let { tree ->
                    val dir = DocumentFile.fromTreeUri(app, tree) ?: throw IllegalStateException(app.getString(R.string.nb_folder_gone))
                    // locked with the backup password, if one is set (Backups, Password for backups)
                    val (locked, lockedName) = org.plentysoftware.share.PlentyBackupLock.apply(app, bytes, name)
                    val file = dir.createFile(if (lockedName != name) "application/octet-stream" else "application/zip", lockedName) ?: throw IllegalStateException(app.getString(R.string.nb_folder_gone))
                    app.contentResolver.openOutputStream(file.uri)!!.use { it.write(locked) }
                    dir.listFiles().filter { it.name?.startsWith("plenty-notes-") == true }.sortedByDescending { it.name }.drop(KEEP).forEach {
                        try {
                            DocumentsContract.deleteDocument(app.contentResolver, it.uri)
                        } catch (_: Exception) {
                        }
                    }
                    saved = true
                }
                if (toServer(app) && Connect.client(app).isJoined) {
                    Connect.client(app).upload("/api/v1/backups?app=notes&name=" + Uri.encode(name), bytes, "application/zip")
                    saved = true
                }
                if (!saved) app.getString(R.string.nb_nowhere) else null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            prefs(app).edit().putString("problem", problem).apply { if (problem == null) putLong("last", System.currentTimeMillis()) }.apply()
            done?.invoke(problem)
        }
    }
}
