package org.plentysoftware.notes

import android.content.Context
import org.plentysoftware.share.ShareSheet
import org.plentysoftware.share.Sharing
import org.json.JSONObject

/**
 * Where each of your notes and folders is kept, and who it's shared with.
 *
 * Every note is on your account unless you say otherwise. A folder or a single note can be shared with the
 * household or some people (each can edit or only view), or kept on this phone only (not backed up). A folder's
 * sharing covers everything in it, folders inside it included. Folders are written with a "/" on the end.
 */
object NoteShares {
    private const val PREFS = "plenty_note_shares"
    private const val SHARES = "shares"
    private const val LOCAL = "local"

    private fun prefs(c: Context) = c.applicationContext.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun folderKey(folder: String) = folder.trimEnd('/') + "/"

    private fun shares(c: Context): MutableMap<String, String> = read(c).toMutableMap()

    // the last sharing read, kept while it's unchanged (the notes list asks about every note)
    @Volatile
    private var last: Pair<String, Map<String, String>>? = null

    private fun read(c: Context): Map<String, String> {
        val raw = prefs(c).getString(SHARES, "{}")!!
        last?.let { (r, m) -> if (r == raw) return m }
        val o = try {
            JSONObject(raw)
        } catch (_: Exception) {
            JSONObject()
        }
        val m = o.keys().asSequence().associateWith { o.getString(it) }
        last = raw to m
        return m
    }

    private fun local(c: Context): MutableSet<String> = prefs(c).getStringSet(LOCAL, emptySet())!!.toMutableSet()

    private fun save(c: Context, shares: Map<String, String>, local: Set<String>) {
        prefs(c).edit().putString(SHARES, JSONObject(shares.filterValues { it != Sharing.PRIVATE }).toString()).putStringSet(LOCAL, local).apply()
    }

    /** A note's or folder's own sharing ("private" when it has none). */
    fun shareOf(c: Context, key: String): String = read(c)[key] ?: Sharing.PRIVATE

    /** The folders (no "/" on the end) shared with someone. */
    fun sharedFolders(c: Context): List<String> = read(c).filter { it.key.endsWith("/") && Sharing.isShared(it.value) }.keys.map { it.trimEnd('/') }

    /** The nearest folder around [path] (a note's path, or a folder) that's shared, or null. */
    fun sharedFolderOf(c: Context, path: String): String? {
        val all = read(c)
        var dir = path.substringBeforeLast('/', "")
        while (dir.isNotEmpty()) {
            if (Sharing.isShared(all[folderKey(dir)])) return dir
            dir = dir.substringBeforeLast('/', "")
        }
        return null
    }

    /** The sharing a note really has: its folder's when it's in a shared folder, otherwise its own. */
    fun effectiveShare(c: Context, notePath: String): String = sharedFolderOf(c, notePath)?.let { shareOf(c, folderKey(it)) } ?: shareOf(c, notePath)

    /** Kept on this phone only: the note or folder itself, or a folder it's in. */
    fun isLocal(c: Context, path: String): Boolean {
        val l = local(c)
        if (l.isEmpty()) return false
        if (path in l || folderKey(path) in l) return true
        var dir = path.substringBeforeLast('/', "")
        while (dir.isNotEmpty()) {
            if (folderKey(dir) in l) return true
            dir = dir.substringBeforeLast('/', "")
        }
        return false
    }

    fun place(c: Context, key: String): ShareSheet.Place = when {
        isLocal(c, key.trimEnd('/')) -> ShareSheet.Place.DEVICE
        Sharing.isShared(shareOf(c, key)) -> ShareSheet.Place.FAMILY
        else -> ShareSheet.Place.ACCOUNT
    }

    fun set(c: Context, key: String, share: String, place: ShareSheet.Place) {
        val s = shares(c)
        val l = local(c)
        if (place == ShareSheet.Place.DEVICE) {
            l.add(key)
            s.remove(key)
        } else {
            l.remove(key)
            if (Sharing.isShared(share)) s[key] = share else s.remove(key)
        }
        save(c, s, l)
    }

    /** A note was renamed or moved: its sharing goes with it. */
    fun moved(c: Context, from: String, to: String) {
        if (from == to) return
        val s = shares(c)
        val l = local(c)
        var changed = false
        s.remove(from)?.let { s[to] = it; changed = true }
        if (l.remove(from)) { l.add(to); changed = true }
        if (changed) save(c, s, l)
    }

    /** A folder was renamed or moved: its sharing, and that of everything in it, goes with it. */
    fun folderMoved(c: Context, from: String, to: String) {
        val f = folderKey(from)
        val t = folderKey(to)
        if (f == t) return
        val s = shares(c).mapKeys { (k, _) -> if (k.startsWith(f)) t + k.removePrefix(f) else k }
        val l = local(c).map { k -> if (k.startsWith(f)) t + k.removePrefix(f) else k }.toSet()
        save(c, s, l)
    }

    /** Left the server: everything stays on this phone and on your account, shared with nobody. */
    fun forgetShares(c: Context) {
        save(c, emptyMap(), local(c))
    }
}
