package family.plenty.notes

/** Plenty Notes' application (Fossify's, which sets up the shared code). */
class NotesApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // Settings > Move your data
        family.plenty.share.PlentyData.app = NotesData
    }
}
