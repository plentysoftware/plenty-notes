package org.plentysoftware.notes

/** Plenty Notes' application (Fossify's, which sets up the shared code). */
class NotesApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // Notes keeps its recycle bin in the notes folder (".trash"), so the shared bin buttons use that one
        org.plentysoftware.bin.PlentyBin.opener = { a -> NotesBin.show(a) { (a as? NotesActivity)?.reload() } }
        org.plentysoftware.bin.PlentyBin.emptier = { c -> NoteStore(c).emptyTrash() }
        // Notes' own settings files (sort and view, pins; backups' schedule) go in settings files, Choose what to export
        // and Move with the shared ones. This phone's own (the folders picked, widgets, sharing, sync state) don't.
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_notes", defaults = mapOf(
            "sort" to "recent", "view" to "list", "pinned" to emptySet<String>(),
        ))
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_notes_backup", defaults = mapOf(
            "daily" to false, NotesBackup.TO_CONNECT to true,
        ))
        // in the same files, but about this phone: the notes folder it used before 0.20.0, when it last tidied, and
        // whether its starter templates were made (folder_tree_uri and last_... stay here by the shared rules)
        org.plentysoftware.settings.PlentySettingsFile.phoneOnly("plenty_notes", "folder", "tidied", NoteTemplates.STARTED)
        // only the sorts and views Notes has come in from a file
        org.plentysoftware.settings.PlentySettingsRules.appTextRules = org.plentysoftware.settings.PlentySettingsRules.appTextRules + mapOf(
            "sort" to { v: String -> v in setOf("recent", "oldest", "made", "az", "za") },
            "view" to { v: String -> v in setOf("list", "compact", "grid") },
        )
        // Settings > Your data
        org.plentysoftware.share.PlentyData.app = NotesData
        // Plenty Connect: background sync at the phone's interval (the same for every Plenty app), soon after changes
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done -> NotesSync.maybeSync(c, force, done) }
        org.plentysoftware.connect.Connect.onLeft = { c -> NotesSync.forget(c) }
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(NotesSync.NOTES to getString(R.string.ns_sync_notes))
        // Settings > Plenty Connect > Other ways to sync: your other phone, or a folder (notes, folders, templates,
        // with their photos and files; locked notes stay sealed)
        org.plentysoftware.sync.PlentySync.register(this, NotesPhoneSync)
        // Settings > Make it yours: the widgets
        org.plentysoftware.settings.SharedPages.makeItYoursExtras = { c -> NotesWidgets.settings(c) }
        // long-press the app's icon: New note, Search notes
        try {
            androidx.core.content.pm.ShortcutManagerCompat.setDynamicShortcuts(this, listOf(
                shortcut("new", R.string.notes_new, NotesWidgets.ACTION_NEW, R.drawable.nt_ic_shortcut_new),
                shortcut("search", R.string.nt_search_short, NotesActivity.ACTION_SEARCH, R.drawable.nt_ic_shortcut_search),
            ))
        } catch (_: Exception) {
        }
        // notes left open (unlocked) are closed when the phone is locked
        try {
            val off = android.content.IntentFilter(android.content.Intent.ACTION_SCREEN_OFF)
            androidx.core.content.ContextCompat.registerReceiver(this, object : android.content.BroadcastReceiver() {
                override fun onReceive(c: android.content.Context, i: android.content.Intent) = NoteLock.forgetAll()
            }, off, androidx.core.content.ContextCompat.RECEIVER_NOT_EXPORTED)
        } catch (_: Exception) {
        }
        // copies of files made for other apps to open, from last time
        try {
            java.io.File(cacheDir, "open").deleteRecursively()
        } catch (_: Exception) {
        }
    }

    private fun shortcut(id: String, label: Int, action: String, icon: Int) =
        androidx.core.content.pm.ShortcutInfoCompat.Builder(this, id)
            .setShortLabel(getString(label))
            .setIcon(androidx.core.graphics.drawable.IconCompat.createWithResource(this, icon))
            .setIntent(android.content.Intent(this, NotesActivity::class.java).setAction(action))
            .build()
}
