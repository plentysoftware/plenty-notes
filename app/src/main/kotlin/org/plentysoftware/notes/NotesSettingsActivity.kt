package org.plentysoftware.notes

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.view.ViewGroup
import android.widget.CheckBox
import android.widget.LinearLayout
import androidx.activity.result.contract.ActivityResultContracts
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.connect.Connect
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsFile
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.share.PlentyExport
import org.plentysoftware.share.PlentyProtect
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.showPlenty

/** Plenty Notes' settings, Restock style. */
class NotesSettingsActivity : NotesBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val store by lazy { NoteStore(this) }
    private var waitingExport: PlentyExport? = null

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

    private val saveExport = registerForActivityResult(ActivityResultContracts.CreateDocument("application/octet-stream")) { uri ->
        val out = waitingExport ?: return@registerForActivityResult
        waitingExport = null
        if (uri == null) return@registerForActivityResult
        ensureBackgroundThread {
            val ok = try {
                contentResolver.openOutputStream(uri, "wt")!!.use { it.write(out.bytes) }
                true
            } catch (_: Exception) {
                false
            }
            runOnUiThread { toast(if (ok) R.string.nx_saved else R.string.nx_cant_save) }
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
        ACCOUNTS -> accounts()
        DATA -> yourData()
        ABOUT -> about()
        // Notes' own: Advanced without the settings file (it's in Your data now), Privacy with locked notes
        SharedPages.ADVANCED -> advanced()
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
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        val page = SharedPages.main(
            context = this,
            icon = org.fossify.commons.R.drawable.plenty_ic_home,
            description = s(R.string.ns_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.nsl_notes), listOf(
                        SettingsRow.Page(s(R.string.ns_folder), org.fossify.commons.R.drawable.plenty_ic_data, FOLDER, summary = { store.folderName() ?: s(R.string.ns_in_app) }),
                        SettingsRow.Action(s(R.string.tpl_title), s(R.string.tpl_settings_info), icon = R.drawable.nt_ic_template) { a -> NotesTemplatesDialog.show(a) },
                    )
                ),
            ),
            // Notes has no notifications of its own
            notifications = false,
            // Nextcloud, Syncthing and the like keep the notes folder in step
            connectRows = listOf(
                SettingsRow.Page(s(R.string.ns_accounts), org.fossify.commons.R.drawable.plenty_ic_sync, ACCOUNTS),
            ),
            // backups, export and import, and the settings file are all in Your data
            dataPage = DATA,
            helpUrl = "$REPO#help",
            aboutPage = ABOUT,
            openBin = { a -> NotesBin.show(a) },
        )
        // Send feedback: email or GitHub (not everyone uses GitHub). Until the shared settings do this themselves.
        val feedback = s(org.fossify.commons.R.string.plenty_send_feedback)
        return SettingsPage(page.id, page.title, page.icon, page.description, page.sections.map { section ->
            SettingsSection(section.label, section.rows.map { row ->
                if (row is SettingsRow.Action && row.title == feedback) SettingsRow.Action(feedback, icon = org.fossify.commons.R.drawable.plenty_ic_feedback) { a -> feedback(a) } else row
            })
        }, page.shape)
    }

    /** Send feedback: an email to Plenty Software support, or a new issue on GitHub. */
    private fun feedback(a: Activity) {
        PlentyDialogs.choose(a, s(org.fossify.commons.R.string.plenty_send_feedback), s(R.string.fb_body), listOf(
            PlentyChoice(s(R.string.fb_email), SUPPORT) {
                val subject = "Plenty Notes ${BuildConfig.VERSION_NAME}: feedback"
                val body = "\n\n—\nPlenty Notes ${BuildConfig.VERSION_NAME}, Android ${android.os.Build.VERSION.RELEASE}, ${android.os.Build.MANUFACTURER} ${android.os.Build.MODEL}"
                val mail = Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:")).apply {
                    putExtra(Intent.EXTRA_EMAIL, arrayOf(SUPPORT))
                    putExtra(Intent.EXTRA_SUBJECT, subject)
                    putExtra(Intent.EXTRA_TEXT, body)
                }
                try {
                    a.startActivity(mail)
                } catch (_: Exception) {
                    // no email app: the address, to copy
                    (a.getSystemService(CLIPBOARD_SERVICE) as? android.content.ClipboardManager)?.setPrimaryClip(android.content.ClipData.newPlainText(SUPPORT, SUPPORT))
                    a.toast(getString(R.string.fb_no_email, SUPPORT))
                }
            },
            PlentyChoice(s(R.string.fb_github), s(R.string.fb_github_info)) { open(a, "$REPO/issues/new") },
        ))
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

    /** Other ways to keep notes in step (Plenty Connect has its own row above this one): a cloud or Syncthing folder. */
    private fun accounts() = SettingsPage(
        ACCOUNTS, s(R.string.ns_accounts), org.fossify.commons.R.drawable.plenty_ic_sync, s(R.string.ns_accounts_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Note(s(R.string.ns_other_ways_note)),
                    SettingsRow.Page(s(R.string.ns_folder), org.fossify.commons.R.drawable.plenty_ic_data, FOLDER, summary = { store.folderName() ?: s(R.string.ns_in_app) }),
                )
            ),
        )
    )

    /**
     * Your data, all in one place: moving everything (the family's rows, with Export some made a tick-box list of
     * Notes' own), backups, exporting and bringing in notes, and the settings file.
     */
    private fun yourData(): SettingsPage {
        val some = s(org.fossify.commons.R.string.plenty_everything_export_some)
        val move = SharedPages.moveSection(this)
        val moveRows = move.rows.map { row ->
            if (row is SettingsRow.Action && row.title == some) SettingsRow.Action(s(R.string.nd_export_some), s(R.string.nd_export_some_info), icon = org.fossify.commons.R.drawable.plenty_ic_checklist) { exportPicker() } else row
        }
        return SettingsPage(
            DATA, s(org.fossify.commons.R.string.plenty_your_data), org.fossify.commons.R.drawable.plenty_ic_data, s(R.string.nd_desc), listOf(
                SettingsSection(move.label, moveRows),
                SettingsSection(
                    s(R.string.nb_backups), listOf(
                        SettingsRow.Action(s(R.string.nb_now), s(R.string.nb_desc), value = {
                            NotesBackup.lastProblem(this) ?: NotesBackup.last(this).let {
                                if (it == 0L) s(R.string.nb_never) else getString(R.string.nb_last, PlentyUi.ago(this@NotesSettingsActivity, it))
                            }
                        }, icon = org.fossify.commons.R.drawable.plenty_ic_backup) {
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
                SettingsSection(
                    s(R.string.nd_in_out), listOf(
                        SettingsRow.Action(s(R.string.nd_export_notes), s(R.string.nd_export_notes_info), icon = org.fossify.commons.R.drawable.plenty_ic_send) { exportPicker() },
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
                    s(org.fossify.commons.R.string.plenty_settings_file_label), listOf(
                        SettingsRow.Action(s(org.fossify.commons.R.string.plenty_export_settings), s(org.fossify.commons.R.string.plenty_export_settings_info)) { a -> PlentySettingsFile.export(a) },
                        SettingsRow.Action(s(org.fossify.commons.R.string.plenty_import_settings), s(org.fossify.commons.R.string.plenty_import_settings_info)) { a -> PlentySettingsFile.import(a) },
                    )
                ),
            )
        )
    }

    /** Export notes: tick what goes in, then a password (or not), then where it goes. */
    private fun exportPicker() {
        val dp = { v: Int -> PlentyUi.dp(this, v) }
        val parts = listOf(
            NotesData.Part.NOTES to (R.string.nd_part_notes to R.string.nd_part_notes_info),
            NotesData.Part.FILES to (R.string.nd_part_files to R.string.nd_part_files_info),
            NotesData.Part.TEMPLATES to (R.string.nd_part_templates to R.string.nd_part_templates_info),
            NotesData.Part.BIN to (R.string.nd_part_bin to R.string.nd_part_bin_info),
            NotesData.Part.SETTINGS to (R.string.nd_part_settings to R.string.nd_part_settings_info),
        )
        val picked = mutableSetOf(NotesData.Part.NOTES, NotesData.Part.FILES, NotesData.Part.TEMPLATES)
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(4), dp(20), 0)
        }
        box.addView(PlentyUi.text(this, s(R.string.nd_pick_body), 0.9f).apply { setPadding(dp(8), 0, 0, dp(8)) })
        parts.forEach { (part, words) ->
            val check = CheckBox(this).apply {
                text = s(words.first)
                isChecked = part in picked
                setTextColor(getProperTextColor())
                buttonTintList = android.content.res.ColorStateList.valueOf(getProperPrimaryColor())
                minHeight = dp(48)
                setOnCheckedChangeListener { _, on -> if (on) picked.add(part) else picked.remove(part) }
            }
            box.addView(check, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            box.addView(PlentyUi.text(this, s(words.second), 0.8f).apply {
                alpha = 0.75f
                setPadding(dp(40), 0, 0, dp(8))
                importantForAccessibility = android.view.View.IMPORTANT_FOR_ACCESSIBILITY_NO
            })
            check.contentDescription = s(words.first) + ". " + s(words.second)
        }
        androidx.appcompat.app.AlertDialog.Builder(this).setTitle(R.string.nd_export_notes)
            .setView(android.widget.ScrollView(this).apply { addView(box) })
            .setPositiveButton(R.string.nd_export_go) { _, _ ->
                if (picked.isEmpty()) return@setPositiveButton toast(R.string.nd_pick_something)
                makeExport(picked.toSet())
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }

    private fun makeExport(parts: Set<NotesData.Part>) {
        toast(R.string.nx_preparing)
        ensureBackgroundThread {
            val out = try {
                PlentyExport(NotesData.fileName(), "application/zip", NotesData.zip(this, parts))
            } catch (_: Throwable) {
                null
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (out == null) return@runOnUiThread toast(R.string.nx_cant_make)
                // a password on the file, or not (the family's question)
                PlentyProtect.askExport(this, out) { file ->
                    PlentyDialogs.choose(this, file.fileName, null, listOf(
                        PlentyChoice(s(R.string.nx_save_to_folder)) {
                            waitingExport = file
                            try {
                                saveExport.launch(file.fileName)
                            } catch (_: Exception) {
                                toast(org.fossify.commons.R.string.system_service_disabled)
                            }
                        },
                        PlentyChoice(s(R.string.nx_send_to_app)) { send(file) },
                    ))
                }
            }
        }
    }

    private fun send(file: PlentyExport) {
        ensureBackgroundThread {
            val dir = java.io.File(cacheDir, "open").apply { mkdirs() }
            val f = java.io.File(dir, file.fileName).apply { writeBytes(file.bytes) }
            runOnUiThread {
                val uri = androidx.core.content.FileProvider.getUriForFile(this, "$packageName.provider", f)
                startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType(file.mimeType).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION), file.fileName))
            }
        }
    }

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
                val bytes = try {
                    contentResolver.openInputStream(uri)?.use { NoteFiles.readUpTo(it, 600L * 1024 * 1024) }
                } catch (_: Exception) {
                    null
                }
                runOnUiThread {
                    if (isDestroyed) return@runOnUiThread
                    if (bytes == null) {
                        messages.add((name ?: "?") + ": " + s(R.string.nf_cant_read))
                        return@runOnUiThread next(i + 1)
                    }
                    PlentyProtect.openImport(this, bytes, name) { plain, plainName ->
                        ensureBackgroundThread {
                            val said = try {
                                NotesData.import(this, plain, plainName)
                            } catch (e: Exception) {
                                e.message ?: s(R.string.nt_import_unknown)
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

    /** Advanced: what's stored and starting over (the settings file moved to Your data). */
    private fun advanced(): SettingsPage {
        val shared = SharedPages.advanced(this)
        val file = s(org.fossify.commons.R.string.plenty_settings_file_label)
        return SettingsPage(shared.id, shared.title, shared.icon, s(R.string.ns_advanced_desc), listOf(
            SettingsSection(s(R.string.nh_title), listOf(
                SettingsRow.Action(s(R.string.nh_on_phone), s(R.string.nh_on_phone_info), value = {
                    android.text.format.Formatter.formatShortFileSize(this, NoteHistory.size(this))
                }) {},
                SettingsRow.Action(s(R.string.nh_clear), s(R.string.nh_clear_info), danger = true) {
                    org.fossify.commons.dialogs.ConfirmationDialog(this, s(R.string.nh_clear_confirm), 0, R.string.nh_clear, org.fossify.commons.R.string.cancel) {
                        NoteHistory.clear(this)
                        screen.draw()
                    }
                },
            )),
        ) + shared.sections.filter { it.label != file })
    }

    /** Privacy and security: the family's rows, then locked notes. */
    private fun privacy(): SettingsPage = SharedPages.privacy(this, { screen.draw() }, more = listOf(
        SettingsSection(s(R.string.nl_section), listOf(
            SettingsRow.Note(s(R.string.nl_section_note)),
            SettingsRow.Action(s(R.string.nl_close_all), s(R.string.nl_close_all_info)) {
                NoteLock.forgetAll()
                toast(R.string.nl_closed_all)
            },
        )),
        SettingsSection(s(R.string.ns_privacy_files), listOf(SettingsRow.Note(s(R.string.ns_privacy_files_note)))),
    ))

    private fun about() = SettingsPage(
        ABOUT, s(R.string.ns_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.ns_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.ns_version), value = { BuildConfig.VERSION_NAME + if (BuildConfig.VERSION_NAME.startsWith("0.")) " " + s(R.string.ns_testing) else "" }) {},
                    SettingsRow.Action(s(R.string.ns_whats_new), value = { s(R.string.ns_whats_new_value) }) { open(it, "$REPO/releases") },
                    SettingsRow.Action(s(R.string.ns_made_by), value = { "Plenty Software" }) { open(it, "https://apps.plentysoftware.org") },
                    SettingsRow.Action(s(R.string.ns_support), value = { SUPPORT }) { a -> feedback(a) },
                    SettingsRow.Action(s(R.string.ns_licence), value = { s(R.string.ns_licence_value) }) { open(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.ns_source), value = { REPO.removePrefix("https://") }) { open(it, REPO) },
                    SettingsRow.Action(s(R.string.ns_security), value = { s(R.string.ns_security_value) }) { open(it, "$REPO/blob/main/SECURITY.md") },
                )
            ),
            SettingsSection(s(R.string.ns_credits), listOf(SettingsRow.Note(s(R.string.ns_credits_note)))),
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
        const val DATA = "notes_data"
        const val ABOUT = "about"
        private const val REPO = "https://github.com/plentysoftware/plenty-notes"
        private const val SUPPORT = "support@plentysoftware.org"
    }
}
