package family.plenty.notes

import android.content.Context
import family.plenty.connect.Connect
import family.plenty.connect.ConnectProtocol
import family.plenty.connect.ConnectPush
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.fossify.commons.helpers.ensureBackgroundThread
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Sends your notes to Plenty Connect (only what changed), so the household server keeps a copy, with old
 * versions kept 30 days, and its web page shows them. Notes are private to you on the server.
 */
object NotesSync {
    const val NOTES = "notes"
    private const val EVERY = 10 * 60 * 1000L
    private val running = AtomicBoolean(false)

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY) || !running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                if (Connect.sends(app, NOTES)) {
                    val store = NoteStore(app)
                    val pinned = store.pinned()
                    val records = store.all().associate { note ->
                        // the server's ids can't hold every character a file name can, so name each note by its path's hash
                        ConnectProtocol.b64u(ConnectProtocol.sha256(note.path.toByteArray())).take(32) to buildJsonObject {
                            put("path", note.path)
                            put("text", store.read(note.path))
                            put("tags", buildJsonArray { note.tags.forEach { add(JsonPrimitive(it)) } })
                            put("pinned", note.path in pinned)
                            put("modified", note.modified)
                        }
                    }
                    ConnectPush(app, client).push(NOTES, records)
                }
                Connect.setLastSync(app, System.currentTimeMillis())
                null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
        }
    }
}
