package org.plentysoftware.notes

import android.net.Uri
import android.os.Bundle
import androidx.activity.result.contract.ActivityResultContracts
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.connect.Connect
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.share.PlentyProtect
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi

/**
 * Plenty Notes' settings: the family's pages in the family's order (SharedPages.main), with Notes' own section third
 * (the notes folder and templates), Notes' rows on Backups, Your data (bringing in .md files, old versions kept on
 * this phone) and Privacy and security (locked notes).
 */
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

    private val bringIn = registerForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { uris ->
        if (uris.isNotEmpty()) importFiles(uris)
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
        // Your data: the family's page with Notes' own sections ("notes_data" was its id before 0.20.0)
        SharedPages.YOUR_DATA, DATA -> yourData()
        SharedPages.PRIVACY -> privacy()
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
        // Sync with your other phone: the family's page, with a word about notes too big to go (they stay here)
        PHONE_SYNC -> SharedPages.shared(this, id) { screen.draw() }?.let { p ->
            val big = NotesPhoneSync.tooBigWords(this) ?: return@let p
            SettingsPage(p.id, p.title, p.icon, p.description, listOf(SettingsSection(null, listOf(SettingsRow.Note(big)))) + p.sections, p.shape)
        }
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
                        SettingsRow.Page(s(R.string.ns_folder), org.fossify.commons.R.drawable.plenty_ic_data, FOLDER),
                        SettingsRow.Action(s(R.string.tpl_title), icon = R.drawable.nt_ic_template) { a -> NotesTemplatesDialog.show(a) },
                    )
                ),
            ),
            // Notes has no notifications of its own
            notifications = false,
            backupRows = backupRows(),
            helpUrl = "$REPO#help",
            // Notes keeps its recycle bin in the notes folder
            openBin = { a -> NotesBin.show(a) },
            about = SharedPages.AboutInfo(
                sourceUrl = REPO,
                // named, not linked (their pages are in the README's credits)
                credits = listOf(s(R.string.ns_credit_markwon) to null, s(R.string.ns_credit_commonmark) to null),
            ),
        )
    }

    /** The notes folder: inside the app, or one you pick (a cloud or Syncthing folder keeps it in step elsewhere). */
    private fun folder() = SettingsPage(
        FOLDER, s(R.string.ns_folder), org.fossify.commons.R.drawable.plenty_ic_data, s(R.string.ns_folder_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Note(getString(R.string.ns_folder_now_is, store.folderName() ?: s(R.string.ns_in_app))),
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

    /** Backups (its own row on the main page): every note, its files and templates, to a folder and Plenty Connect. */
    private fun backupRows(): List<SettingsRow> = listOf(
        SettingsRow.Action(s(R.string.nb_now), s(R.string.nb_desc), value = {
            NotesBackup.lastProblem(this) ?: NotesBackup.last(this).let {
                if (it == 0L) s(R.string.nb_never) else getString(R.string.nb_last, PlentyUi.ago(this@NotesSettingsActivity, it))
            }
        }, icon = org.fossify.commons.R.drawable.plenty_ic_backup) { a ->
            a.toast(R.string.nb_backing_up)
            NotesBackup.backUp(a) { problem ->
                a.runOnUiThread {
                    a.toast(problem ?: a.getString(R.string.nb_done))
                    if (!isDestroyed) screen.draw()
                }
            }
        },
        SettingsRow.Toggle(s(R.string.nb_daily), s(R.string.nb_daily_info), { NotesBackup.daily(this) }, { NotesBackup.setDaily(this, it) }),
        org.plentysoftware.share.PlentyBackupLock.row(this) { screen.draw() },
        SettingsRow.Action(s(R.string.nb_folder), s(R.string.nb_folder_info), value = { NotesBackup.folderName(this) ?: s(R.string.nb_pick) }) {
            try {
                pickBackupFolder.launch(null)
            } catch (_: Exception) {
                toast(org.fossify.commons.R.string.system_service_disabled)
            }
        },
        SettingsRow.Toggle(
            s(R.string.nb_server), s(R.string.nb_server_info), { NotesBackup.toServer(this) }, { NotesBackup.setToServer(this, it) },
            visible = { Connect.client(this).isJoined },
        ),
    )

    /**
     * Your data: the family's page (Choose what to export with Notes' parts, Choose what to import, Move to a new
     * phone, On this phone), with Notes' own: bringing in .md and .txt files, and the old versions kept here.
     */
    private fun yourData(): SettingsPage = SharedPages.yourData(
        context = this,
        appSections = listOf(
            SettingsSection(
                s(R.string.nd_from_other_apps), listOf(
                    SettingsRow.Action(s(R.string.nd_bring_in), s(R.string.nd_bring_in_info), icon = org.fossify.commons.R.drawable.plenty_ic_import) {
                        try {
                            bringIn.launch(arrayOf("*/*"))
                        } catch (_: Exception) {
                            toast(org.fossify.commons.R.string.system_service_disabled)
                        }
                    },
                )
            ),
            SettingsSection(
                s(R.string.nh_title), listOf(
                    SettingsRow.Note(s(R.string.nh_on_phone_info)),
                    // what they take up, on the row that deletes them
                    SettingsRow.Action(s(R.string.nh_clear), s(R.string.nh_clear_info), value = {
                        android.text.format.Formatter.formatShortFileSize(this, NoteHistory.size(this))
                    }, danger = true) { a ->
                        PlentyDialogs.show(a, s(R.string.nh_clear), s(R.string.nh_clear_confirm), s(R.string.nh_clear), {
                            ensureBackgroundThread {
                                NoteHistory.clear(this)
                                runOnUiThread { if (!isDestroyed) screen.draw() }
                            }
                        }, s(org.fossify.commons.R.string.cancel))
                    },
                )
            ),
        ),
        id = SharedPages.YOUR_DATA,
    )

    /** Bring in notes: .md and .txt files, and .zip files from Export notes or a backup (a locked one asks its password). */
    private fun importFiles(uris: List<Uri>) {
        val messages = ArrayList<String>()
        fun next(i: Int) {
            if (i >= uris.size) {
                if (messages.isNotEmpty()) PlentyDialogs.show(this, s(R.string.nd_bring_in), messages.joinToString("\n"), s(org.fossify.commons.R.string.ok), {})
                return
            }
            val uri = uris[i]
            ensureBackgroundThread {
                val name = try {
                    contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
                } catch (_: Exception) {
                    null
                }
                // copied in a piece at a time (a backup with many photos can be big)
                val file = try {
                    org.plentysoftware.share.PlentyFiles.copyIn(this, uri)
                } catch (_: Exception) {
                    null
                }
                runOnUiThread {
                    if (isDestroyed) {
                        file?.delete()
                        return@runOnUiThread
                    }
                    if (file == null) {
                        messages.add((name ?: "?") + ": " + s(R.string.nf_cant_read))
                        return@runOnUiThread next(i + 1)
                    }
                    PlentyProtect.openImportFile(this, file, name) { plain, plainName ->
                        if (plain != file) file.delete()
                        ensureBackgroundThread {
                            val said = try {
                                NotesData.importFile(this, plain, plainName) ?: ""
                            } catch (e: Exception) {
                                e.message ?: s(R.string.nt_import_unknown)
                            } finally {
                                plain.delete()
                            }
                            messages.add((plainName ?: "?") + ": " + said)
                            runOnUiThread { next(i + 1) }
                        }
                    }
                }
            }
        }
        next(0)
    }

    /** Privacy and security: the family's rows, then locked notes. */
    private fun privacy(): SettingsPage = SharedPages.privacy(this, { screen.draw() }, more = listOf(
        SettingsSection(s(R.string.nl_section), listOf(
            SettingsRow.Note(s(R.string.nl_section_note)),
            SettingsRow.Action(s(R.string.nl_close_all), s(R.string.nl_close_all_info)) { a ->
                NoteLock.forgetAll()
                PlentyDialogs.show(a, s(R.string.nl_close_all), s(R.string.nl_closed_all), s(org.fossify.commons.R.string.plenty_got_it), {})
            },
        )),
        SettingsSection(s(R.string.ns_privacy_files), listOf(SettingsRow.Note(s(R.string.ns_privacy_files_note)))),
    ))

    companion object {
        const val FOLDER = "folder"
        /** Your data's id before 0.20.0 (it's the family's page now). */
        const val DATA = "notes_data"
        /** The shared Sync with your other phone page's id (the shared sync pages' PHONE). */
        private const val PHONE_SYNC = "plenty_other_sync_phone"
        private const val REPO = "https://github.com/plentysoftware/plenty-notes"
    }
}
