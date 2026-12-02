package family.plenty.notes

/** Plenty Notes' application (Fossify's, which sets up the shared code). */
class NotesApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // Notes keeps its recycle bin in the notes folder (".trash"), so the shared bin buttons use that one
        family.plenty.bin.PlentyBin.opener = { a ->
            a.startActivity(android.content.Intent(a, NotesActivity::class.java).putExtra(NotesActivity.EXTRA_OPEN_BIN, true))
        }
        family.plenty.bin.PlentyBin.emptier = { c -> NoteStore(c).emptyTrash() }
        // Settings > Move your data
        family.plenty.share.PlentyData.app = NotesData
    }
}
