package family.plenty.notes

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.text.format.DateUtils
import androidx.activity.result.contract.ActivityResultContracts
import family.plenty.connect.Connect
import family.plenty.settings.ConnectPage
import family.plenty.settings.PlentySettingsScreen
import family.plenty.settings.SettingsPage
import family.plenty.settings.SettingsRow
import family.plenty.settings.SettingsSection
import family.plenty.settings.SharedPages
import org.fossify.commons.extensions.toast

/** Plenty Notes' settings, Restock style. */
class NotesSettingsActivity : NotesBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val store by lazy { NoteStore(this) }

    private val pickNotesFolder = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri != null) {
            store.setFolder(uri)
            toast(R.string.ns_folder_set)
            screen.draw()
        }
    }

    private val pickBackupFolder = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri != null) {
            NotesBackup.setFolder(this, uri)
            screen.draw()
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        FOLDER -> folder()
        ACCOUNTS -> accounts()
        BACKUPS -> backups()
        ABOUT -> about()
        ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf(NotesSync.NOTES to s(R.string.ns_sync_notes)),
            syncNow = {
                toast(org.fossify.commons.R.string.plenty_connect_syncing)
                NotesSync.maybeSync(this, force = true) { problem ->
                    runOnUiThread {
                        toast(problem ?: s(org.fossify.commons.R.string.plenty_connect_sync_done))
                        if (!isDestroyed) screen.draw()
                    }
                }
            },
            redraw = { screen.draw() },
        )
        SharedPages.MAKE_IT_YOURS -> SharedPages.makeItYours(this)
        SharedPages.ACCESSIBILITY -> SharedPages.accessibility(this)
        SharedPages.PRIVACY -> SharedPages.privacy(this, redraw = { screen.draw() })
        SharedPages.ADVANCED -> SharedPages.advanced(this)
        else -> null
    }

    private fun main() = SettingsPage(
        PlentySettingsScreen.MAIN, s(org.fossify.commons.R.string.settings), org.fossify.commons.R.drawable.plenty_ic_home, s(R.string.ns_desc), listOf(
            SettingsSection(
                s(R.string.nsl_notes), listOf(
                    SettingsRow.Page(s(R.string.ns_folder), org.fossify.commons.R.drawable.plenty_ic_data, FOLDER, summary = { store.folderName() ?: s(R.string.ns_in_app) }),
                    SettingsRow.Page(s(R.string.ns_accounts), org.fossify.commons.R.drawable.plenty_ic_sync, ACCOUNTS),
                    SettingsRow.Page(s(R.string.nb_backups), org.fossify.commons.R.drawable.plenty_ic_backup, BACKUPS),
                    family.plenty.share.PlentyTransferActivity.row(this),
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_privacy), org.fossify.commons.R.drawable.plenty_ic_lock, SharedPages.PRIVACY),
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_advanced), org.fossify.commons.R.drawable.plenty_ic_key, SharedPages.ADVANCED),
                )
            ),
            SettingsSection(
                s(R.string.nsl_look), listOf(
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_make_it_yours), org.fossify.commons.R.drawable.plenty_ic_palette, SharedPages.MAKE_IT_YOURS),
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_accessibility), org.fossify.commons.R.drawable.plenty_ic_accessibility, SharedPages.ACCESSIBILITY),
                )
            ),
            SettingsSection(
                s(R.string.nsl_help), listOf(
                    SettingsRow.Action(s(R.string.ns_feedback), value = { s(R.string.ns_feedback_value) }) { open(it, "$REPO/issues") },
                    SettingsRow.Page(s(R.string.ns_about), org.fossify.commons.R.drawable.plenty_ic_about, ABOUT),
                )
            ),
        )
    )

    private fun folder() = SettingsPage(
        FOLDER, s(R.string.ns_folder), org.fossify.commons.R.drawable.plenty_ic_data, s(R.string.ns_folder_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.ns_folder_now), value = { store.folderName() ?: s(R.string.ns_in_app) }) {},
                    SettingsRow.Action(s(R.string.ns_pick_folder), s(R.string.ns_pick_folder_info)) {
                        try {
                            pickNotesFolder.launch(null)
                        } catch (_: Exception) {
                            toast(org.fossify.commons.R.string.system_service_disabled)
                        }
                    },
                    SettingsRow.Action(s(R.string.ns_use_app_folder), visible = { store.pickedFolder != null }) {
                        store.setFolder(null)
                        screen.draw()
                    },
                    SettingsRow.Note(s(R.string.ns_folder_note)),
                )
            ),
        )
    )

    private fun accounts(): SettingsPage {
        val client = Connect.client(this)
        return SettingsPage(
            ACCOUNTS, s(R.string.ns_accounts), org.fossify.commons.R.drawable.plenty_ic_sync, s(R.string.ns_accounts_desc), listOf(
                SettingsSection(
                    s(org.fossify.commons.R.string.plenty_connect_recommended), listOf(
                        SettingsRow.Page(s(org.fossify.commons.R.string.plenty_connect), org.fossify.commons.R.drawable.plenty_ic_sync, ConnectPage.ID, summary = {
                            if (client.isJoined) getString(org.fossify.commons.R.string.plenty_connect_connected, client.serverName ?: "") else s(org.fossify.commons.R.string.plenty_connect_not_set_up)
                        }),
                    )
                ),
                SettingsSection(
                    s(R.string.ns_other_ways), listOf(
                        SettingsRow.Note(s(R.string.ns_other_ways_note)),
                        SettingsRow.Page(s(R.string.ns_folder), org.fossify.commons.R.drawable.plenty_ic_data, FOLDER),
                    )
                ),
            )
        )
    }

    private fun backups() = SettingsPage(
        BACKUPS, s(R.string.nb_backups), org.fossify.commons.R.drawable.plenty_ic_backup, s(R.string.nb_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.nb_now), value = {
                        NotesBackup.lastProblem(this) ?: NotesBackup.last(this).let {
                            if (it == 0L) s(R.string.nb_never) else getString(R.string.nb_last, DateUtils.getRelativeTimeSpanString(it, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS))
                        }
                    }) {
                        toast(R.string.nb_backing_up)
                        NotesBackup.backUp(this) { problem ->
                            runOnUiThread {
                                toast(problem ?: s(R.string.nb_done))
                                if (!isDestroyed) screen.draw()
                            }
                        }
                    },
                    SettingsRow.Toggle(s(R.string.nb_daily), s(R.string.nb_daily_info), { NotesBackup.daily(this) }, { NotesBackup.setDaily(this, it) }),
                )
            ),
            SettingsSection(
                s(R.string.nb_where), listOf(
                    SettingsRow.Action(s(R.string.nb_folder), s(R.string.nb_folder_info), value = { NotesBackup.folderName(this) ?: s(R.string.nb_pick) }) {
                        try {
                            pickBackupFolder.launch(null)
                        } catch (_: Exception) {
                        }
                    },
                    SettingsRow.Toggle(
                        s(R.string.nb_server), s(R.string.nb_server_info), { NotesBackup.toServer(this) }, { NotesBackup.setToServer(this, it) },
                        visible = { Connect.client(this).isJoined },
                    ),
                )
            ),
        )
    )

    private fun about() = SettingsPage(
        ABOUT, s(R.string.ns_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.ns_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.ns_version), value = { BuildConfig.VERSION_NAME }) {},
                    SettingsRow.Action(s(R.string.ns_licence), value = { s(R.string.ns_licence_value) }) { open(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.ns_source), value = { REPO.removePrefix("https://") }) { open(it, REPO) },
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.ns_privacy)))),
        )
    )

    private fun open(activity: Activity, url: String) {
        try {
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
        }
    }

    companion object {
        const val FOLDER = "folder"
        const val ACCOUNTS = "accounts"
        const val BACKUPS = "backups"
        const val ABOUT = "about"
        private const val REPO = "https://github.com/d-plenty/plenty-notes"
    }
}
