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

    // this phone's own (never in settings files): the folder picked, and how the last backup went. Before 0.20.0 they
    // were "folder", "last" and "problem": moved once. "Back up to Plenty Connect" was "server" before 0.20.1, a name
    // the shared rules take for a secret (so it never went in settings files or Move): moved once too.
    private fun moved(c: Context) {
        val p = prefs(c)
        if (!p.contains("folder") && !p.contains("last") && !p.contains("problem") && !p.contains(OLD_TO_CONNECT)) return
        p.edit().apply {
            p.getString("folder", null)?.let { putString(FOLDER, it) }
            if (p.contains("last")) putLong(LAST, p.getLong("last", 0))
            p.getString("problem", null)?.let { putString(PROBLEM, it) }
            if (p.contains(OLD_TO_CONNECT) && !p.contains(TO_CONNECT)) putBoolean(TO_CONNECT, p.getBoolean(OLD_TO_CONNECT, true))
            remove("folder"); remove("last"); remove("problem"); remove(OLD_TO_CONNECT)
        }.commit()
    }
    /** "Back up to Plenty Connect" (a setting that goes in settings files and Move). */
    const val TO_CONNECT = "back_up_to_connect"
    private const val OLD_TO_CONNECT = "server"
    private const val FOLDER = "folder_tree_uri"
    private const val LAST = "last_backup"
    private const val PROBLEM = "last_problem"

    fun folder(c: Context): Uri? {
        moved(c)
        return prefs(c).getString(FOLDER, null)?.let(Uri::parse)
    }
    fun setFolder(c: Context, uri: Uri) {
        try {
            c.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        } catch (_: Exception) {
        }
        moved(c)
        prefs(c).edit().putString(FOLDER, uri.toString()).apply()
    }
    fun folderName(c: Context) = folder(c)?.let { DocumentFile.fromTreeUri(c, it)?.name }
    fun toServer(c: Context): Boolean {
        moved(c)
        return prefs(c).getBoolean(TO_CONNECT, true)
    }
    fun setToServer(c: Context, on: Boolean) {
        moved(c)
        prefs(c).edit().putBoolean(TO_CONNECT, on).apply()
    }
    fun daily(c: Context) = prefs(c).getBoolean("daily", false)
    fun setDaily(c: Context, on: Boolean) = prefs(c).edit().putBoolean("daily", on).apply()
    fun last(c: Context): Long {
        moved(c)
        return prefs(c).getLong(LAST, 0)
    }
    fun lastProblem(c: Context): String? {
        moved(c)
        return prefs(c).getString(PROBLEM, null)
    }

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
            moved(app)
            prefs(app).edit().putString(PROBLEM, problem).apply { if (problem == null) putLong(LAST, System.currentTimeMillis()) }.apply()
            done?.invoke(problem)
        }
    }
}
