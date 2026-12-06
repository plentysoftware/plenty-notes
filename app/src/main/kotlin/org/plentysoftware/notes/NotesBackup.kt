package org.plentysoftware.notes

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.documentfile.provider.DocumentFile
import org.plentysoftware.connect.Connect
import org.fossify.commons.helpers.ensureBackgroundThread
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.atomic.AtomicBoolean
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

/**
 * Backups: every note (with its folders, photos and files) and your templates in one .zip, to a folder or cloud
 * folder you pick and to Plenty Connect (which keeps the last 10). Unzip one anywhere to get the notes back as .md
 * files, their photos next to them.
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

    /** What a backup holds: notes, their photos and files, and templates. */
    val PARTS = setOf(NotesData.Part.NOTES, NotesData.Part.FILES, NotesData.Part.TEMPLATES)

    /** The biggest backup sent to Plenty Connect (bigger ones go to the folder only). */
    private const val SERVER_MAX = 48L * 1024 * 1024

    fun backUp(context: Context, done: ((String?) -> Unit)?) {
        val app = context.applicationContext
        if (!running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val tmp = java.io.File(app.cacheDir, "backup.zip")
            val problem = try {
                tmp.outputStream().buffered().use { NotesData.zipTo(app, PARTS, it) }
                val name = "plenty-notes-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".zip"
                var saved = false
                val small = tmp.length() <= SERVER_MAX
                val folder = folder(app)
                val server = toServer(app) && Connect.client(app).isJoined && small
                // locked with the backup password, if one is set (Backups, Password for backups): in the folder and on
                // the server alike
                val (locked, lockedName) = if (folder != null || server) org.plentysoftware.share.PlentyBackupLock.apply(app, tmp.readBytes(), name) else (ByteArray(0) to name)
                folder?.let { tree ->
                    val dir = DocumentFile.fromTreeUri(app, tree) ?: throw IllegalStateException(app.getString(R.string.nb_folder_gone))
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
                if (server) {
                    Connect.client(app).upload("/api/v1/backups?app=notes&name=" + Uri.encode(lockedName), locked, if (lockedName != name) "application/octet-stream" else "application/zip")
                    saved = true
                } else if (toServer(app) && Connect.client(app).isJoined && !small && !saved) {
                    throw IllegalStateException(app.getString(R.string.nb_too_big_for_server))
                }
                if (!saved) app.getString(R.string.nb_nowhere) else null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } catch (e: OutOfMemoryError) {
                app.getString(R.string.nb_too_big_for_server)
            } finally {
                tmp.delete()
                running.set(false)
            }
            prefs(app).edit().putString("problem", problem).apply { if (problem == null) putLong("last", System.currentTimeMillis()) }.apply()
            done?.invoke(problem)
        }
    }
}
