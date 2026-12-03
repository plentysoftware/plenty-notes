package org.plentysoftware.notes

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.text.format.DateUtils
import androidx.activity.result.contract.ActivityResultContracts
import org.plentysoftware.connect.Connect
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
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
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        return SharedPages.main(
            context = this,
            icon = org.fossify.commons.R.drawable.plenty_ic_home,
            description = s(R.string.ns_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.nsl_notes), listOf(
                        SettingsRow.Page(s(R.string.ns_folder), org.fossify.commons.R.drawable.plenty_ic_data, FOLDER, summary = { store.folderName() ?: s(R.string.ns_in_app) }),
                    )
                ),
            ),
            syncRows = listOf(
                SettingsRow.Page(s(R.string.ns_accounts), org.fossify.commons.R.drawable.plenty_ic_person, ACCOUNTS),
                SettingsRow.Page(s(R.string.nb_backups), org.fossify.commons.R.drawable.plenty_ic_backup, BACKUPS),
            ),
            helpUrl = "$REPO#readme",
            aboutPage = ABOUT,
            openBin = { a -> a.startActivity(android.content.Intent(a, NotesActivity::class.java).putExtra(NotesActivity.EXTRA_OPEN_BIN, true)) },
        )
    }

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
            ACCOUNTS, s(R.string.ns_accounts), org.fossify.commons.R.drawable.plenty_ic_person, s(R.string.ns_accounts_desc), listOf(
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
                            if (it == 0L) s(R.string.nb_never) else getString(R.string.nb_last, org.plentysoftware.ui.PlentyUi.ago(this@NotesSettingsActivity, it))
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
                    org.plentysoftware.share.PlentyBackupLock.row(this) { screen.draw() },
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
        private const val REPO = "https://github.com/plentysoftware/plenty-notes"
    }
}
