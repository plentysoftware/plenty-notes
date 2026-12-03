package org.plentysoftware.notes

/** Plenty Notes' application (Fossify's, which sets up the shared code). */
class NotesApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // Notes keeps its recycle bin in the notes folder (".trash"), so the shared bin buttons use that one
        org.plentysoftware.bin.PlentyBin.opener = { a ->
            a.startActivity(android.content.Intent(a, NotesActivity::class.java).putExtra(NotesActivity.EXTRA_OPEN_BIN, true))
        }
        org.plentysoftware.bin.PlentyBin.emptier = { c -> NoteStore(c).emptyTrash() }
        // Settings > Move your data
        org.plentysoftware.share.PlentyData.app = NotesData
        // Plenty Connect: background sync at the phone's interval (the same for every Plenty app), soon after changes
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done -> NotesSync.maybeSync(c, force, done) }
        org.plentysoftware.connect.Connect.onLeft = { c -> NotesSync.forget(c) }
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(NotesSync.NOTES to getString(R.string.ns_sync_notes))
    }
}
