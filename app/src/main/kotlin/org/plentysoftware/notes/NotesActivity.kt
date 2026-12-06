package org.plentysoftware.notes

import org.plentysoftware.ui.ask
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.listRows
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.PlentyMenu

import android.annotation.SuppressLint
import android.content.Intent
import android.content.res.ColorStateList
import android.os.Bundle
import android.text.format.DateUtils
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.ImageView
import android.widget.LinearLayout
import androidx.core.view.ViewCompat
import androidx.recyclerview.widget.RecyclerView
import org.plentysoftware.connect.Connect
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyBottomBar
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.fossify.commons.extensions.viewBinding
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.notes.databinding.ActivityNotesBinding

/**
 * Plenty Notes' main screen, as designed: Notes, Folders and Tags along the bottom. The top bar holds the
 * title, search, sort and settings, and on Notes the All / Pinned / folder chips. Notes shows pinned ones
 * first, then recent ones, each with its tags and checkbox progress. The + is New note on Notes and Tags,
 * and New folder or New note on Folders.
 */
class NotesActivity : NotesBaseActivity() {
    private val binding by viewBinding(ActivityNotesBinding::inflate)
    private val store by lazy { NoteStore(this) }
    private val prefs by lazy { getSharedPreferences("plenty_notes", MODE_PRIVATE) }
    private lateinit var top: PlentyTopBar
    private lateinit var bottom: PlentyBottomBar
    private var notes = listOf<Note>()
    private var folders = listOf<String>()
    private var trashed = 0
    private var tab = NOTES
    private var filter: String = ALL
    private var query = ""
    private val adapter = RowsAdapter()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(binding.root)
        // first open: welcome, privacy, bring in a backup, join the household server
        org.plentysoftware.welcome.PlentyWelcome.maybeShow(this)
        binding.notesList.adapter = adapter
        top = PlentyTopBar(this)
        binding.notesTop.addView(top)
        top.enableSearch(getString(R.string.notes_search)) {
            query = it
            if (it.isNotEmpty() && tab != NOTES) switchTo(NOTES) else draw()
        }
        bottom = PlentyBottomBar(this)
        binding.notesBottom.addView(bottom)
        bottom.setTabs(listOf(
            PlentyBottomBar.Tab(NOTES, R.drawable.nt_ic_notes, getString(R.string.nt_tab_notes)),
            PlentyBottomBar.Tab(FOLDERS, R.drawable.nt_ic_folders, getString(R.string.nt_tab_folders)),
            PlentyBottomBar.Tab(TAGS, R.drawable.nt_ic_tags, getString(R.string.nt_tab_tags)),
        ), NOTES)
        bottom.onSelect = { switchTo(it) }
        bottom.onReselect = { binding.notesList.smoothScrollToPosition(0) }
        PlentyUi.placeFab(binding.notesNew, bottom)
        // the last notes clear of the bottom bar and the + (and of the phone's own bar)
        PlentyUi.padForBottomBar(binding.notesList, binding.notesBottom, extraDp = 72)
        binding.notesNew.setOnClickListener { plus() }
        binding.notesNew.setOnLongClickListener {
            NotesTemplatesDialog.show(this)
            true
        }
        binding.notesNew.tooltipText = getString(R.string.nt_new_tooltip)
        setLayout()
        if (savedInstanceState == null) handle(intent)
    }

    /**
     * What opened the app: a widget, a shortcut or the tile (a new note, a note), text or files shared from another
     * app, a .md or .txt file opened from a file app, or the recycle bin.
     */
    private fun handle(intent: Intent?) {
        intent ?: return
        // a note to open (from a widget): only one of your notes, by a path that stays in the notes folder
        val open = try {
            intent.getStringExtra(NotesWidgets.EXTRA_OPEN)?.takeIf { NotesSync.safePath(it, note = true) == it }
        } catch (_: Exception) {
            null
        }
        when {
            open != null -> openEditor(open)
            intent.action == NotesWidgets.ACTION_NEW -> openEditor(null)
            intent.action == ACTION_SEARCH -> top.searchField?.let {
                it.requestFocus()
                (getSystemService(INPUT_METHOD_SERVICE) as? android.view.inputmethod.InputMethodManager)?.showSoftInput(it, 0)
            }
            intent.getBooleanExtra(EXTRA_OPEN_BIN, false) -> recycleBin()
            intent.action == Intent.ACTION_VIEW && intent.data != null -> openOutside(intent.data!!)
            intent.action == Intent.ACTION_SEND || intent.action == Intent.ACTION_SEND_MULTIPLE -> shared(intent)
        }
    }

    /**
     * A file from another app is only ever another app's: never one of Plenty Notes' own (its provider, or a file:
     * path into its private folder), so no app can trick it into putting its own private files in a note.
     */
    private fun fromOutside(uri: android.net.Uri) = uri.scheme == "content" && uri.authority?.startsWith(packageName) != true

    /** Something shared to Plenty Notes: text becomes a new note; photos and files go into a new note; a .md file can be read or added. */
    private fun shared(intent: Intent) {
        @Suppress("DEPRECATION")
        val streams: List<android.net.Uri> = (if (intent.action == Intent.ACTION_SEND_MULTIPLE) {
            intent.getParcelableArrayListExtra<android.net.Uri>(Intent.EXTRA_STREAM).orEmpty()
        } else listOfNotNull(intent.getParcelableExtra<android.net.Uri>(Intent.EXTRA_STREAM))).filter { fromOutside(it) }.take(20)
        val text = intent.getStringExtra(Intent.EXTRA_TEXT)
        when {
            streams.size == 1 && isTextFile(streams[0], intent.type) && text.isNullOrBlank() -> openOutside(streams[0])
            streams.isNotEmpty() -> startActivity(Intent(this, NoteEditorActivity::class.java).apply {
                putExtra(NoteEditorActivity.TEXT, text.orEmpty())
                putExtra(NoteEditorActivity.TITLE, intent.getStringExtra(Intent.EXTRA_SUBJECT))
                putParcelableArrayListExtra(NoteEditorActivity.FILES, ArrayList(streams))
                // the other app let Plenty Notes read these: the note screen may read them too
                clipData = android.content.ClipData.newRawUri("", streams[0]).apply { streams.drop(1).forEach { addItem(android.content.ClipData.Item(it)) } }
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            })
            !text.isNullOrEmpty() -> openEditor(null, initialText = text, initialTitle = intent.getStringExtra(Intent.EXTRA_SUBJECT))
        }
    }

    private fun isTextFile(uri: android.net.Uri, type: String?): Boolean {
        val name = displayName(uri).orEmpty().lowercase()
        return type?.startsWith("text/") == true || name.endsWith(".md") || name.endsWith(".markdown") || name.endsWith(".txt")
    }

    private fun displayName(uri: android.net.Uri): String? = try {
        contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
    } catch (_: Exception) {
        null
    } ?: uri.lastPathSegment?.substringAfterLast('/')

    /** A .md or .txt file from a file app (or shared): read it here first, or add it to your notes. */
    private fun openOutside(uri: android.net.Uri) {
        if (!fromOutside(uri)) return toast(R.string.ne_not_text)
        ensureBackgroundThread {
            val name = displayName(uri) ?: getString(R.string.notes_untitled)
            val text = try {
                contentResolver.openInputStream(uri)?.use { NoteFiles.readUpTo(it, 5L * 1024 * 1024) }?.let { b ->
                    // a text file, not a picture or a program
                    if (b.take(4096).count { it == 0.toByte() } > 0) null else String(b, Charsets.UTF_8)
                }
            } catch (_: Exception) {
                null
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (text == null) return@runOnUiThread toast(R.string.ne_not_text)
                val title = name.substringBeforeLast('.').ifEmpty { name }
                org.plentysoftware.ui.PlentyDialogs.choose(this, name, getString(R.string.ne_outside_body), listOf(
                    org.plentysoftware.ui.PlentyChoice(getString(R.string.ne_add_to_notes), getString(R.string.ne_add_info)) {
                        openEditor(null, initialText = text, initialTitle = title)
                    },
                    org.plentysoftware.ui.PlentyChoice(getString(R.string.ne_just_read), getString(R.string.ne_just_read_info)) {
                        startActivity(Intent(this, NoteEditorActivity::class.java).apply {
                            putExtra(NoteEditorActivity.TEXT, text)
                            putExtra(NoteEditorActivity.TITLE, title)
                            putExtra(NoteEditorActivity.READ_ONLY, true)
                        })
                    },
                ))
            }
        }
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        bottom.colour()
        binding.root.setBackgroundColor(getProperBackgroundColor())
        val bar = PlentyTheme.shownBarColor(this)
        window.setStatusBarAppearance(bar)
        window.setNavigationBarAppearance(bar)
        binding.notesNew.backgroundTintList = ColorStateList.valueOf(org.plentysoftware.theme.PlentyTheme.buttonColor(this))
        binding.notesNew.imageTintList = ColorStateList.valueOf(org.plentysoftware.theme.PlentyTheme.onColor(org.plentysoftware.theme.PlentyTheme.buttonColor(this)))
        setLayout()
        load()
        NotesSync.maybeSync(this) { runOnUiThread { load() } }
        NotesBackup.maybeDaily(this)
        tidyNow()
    }

    /** Once a day: photos no note uses any more, after 30 days (see [NoteFiles.tidy]). */
    private fun tidyNow() {
        val last = prefs.getLong("last_tidied", 0)
        if (System.currentTimeMillis() - last < 24 * 3600_000L) return
        prefs.edit().putLong("last_tidied", System.currentTimeMillis()).remove("tidied").apply()
        ensureBackgroundThread {
            try {
                NoteFiles.tidy(store)
            } catch (_: Exception) {
            }
        }
    }

    override fun onBackPressedCompat(): Boolean = when {
        top.isSearching -> {
            top.clearSearch()
            true
        }
        filter != ALL -> {
            filter = ALL
            draw()
            true
        }
        tab != NOTES -> {
            switchTo(NOTES)
            true
        }
        else -> false
    }

    private fun switchTo(t: String) {
        tab = t
        if (bottom.selected != t) bottom.select(t)
        draw()
        binding.notesList.scrollToPosition(0)
    }

    private fun load() {
        ensureBackgroundThread {
            val all = try {
                store.all()
            } catch (e: Exception) {
                runOnUiThread { toast(e.message ?: getString(R.string.notes_cant_read)) }
                emptyList()
            }
            val f = try {
                store.folders()
            } catch (_: Exception) {
                emptyList()
            }
            val bin = try {
                store.trashed().size
            } catch (_: Exception) {
                0
            }
            val words = try {
                shareWords(all, f)
            } catch (_: Exception) {
                emptyMap()
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                notes = all
                folders = f
                trashed = bin
                subs = words
                if (filter != ALL && filter != PINNED && !filter.startsWith("#") && filter !in folders) filter = ALL
                draw()
            }
        }
    }

    private val sort get() = prefs.getString("sort", SORT_CHANGED) ?: SORT_CHANGED
    private val viewStyle get() = prefs.getString("view", VIEW_LIST) ?: VIEW_LIST
    private var shownView = ""

    /** The list as a list, a compact list or a grid of cards (Sort and view). */
    private fun setLayout() {
        if (shownView == viewStyle) return
        shownView = viewStyle
        binding.notesList.layoutManager = if (viewStyle == VIEW_GRID) {
            androidx.recyclerview.widget.StaggeredGridLayoutManager(if (resources.configuration.screenWidthDp >= 600) 3 else 2, androidx.recyclerview.widget.StaggeredGridLayoutManager.VERTICAL)
        } else androidx.recyclerview.widget.LinearLayoutManager(this)
        if (::top.isInitialized) draw()
    }

    /** Each folder's and note's sharing in words: folders in full ("Shared by Sarah"), notes short ("Shared"). */
    private var subs: Map<String, String> = emptyMap()

    private fun shareWords(all: List<Note>, folders: List<String>): Map<String, String> {
        val out = HashMap<String, String>()
        val joined = Connect.client(this).isJoined
        for (f in folders) {
            val owner = NotesSync.ownerOf(this, f)
            out[NoteShares.folderKey(f)] = when {
                owner != null && owner != NotesSync.HOUSEHOLD -> getString(if (NotesSync.canAddTo(this, f)) R.string.nt_shared_by else R.string.nt_shared_by_view, owner)
                owner != null -> continue
                NoteShares.isLocal(this, f) -> getString(R.string.nt_phone_only)
                joined && org.plentysoftware.share.Sharing.isShared(NoteShares.shareOf(this, NoteShares.folderKey(f))) ->
                    org.plentysoftware.share.Sharing.label(this, NoteShares.shareOf(this, NoteShares.folderKey(f)))
                else -> continue
            }
        }
        for (n in all) {
            val owner = NotesSync.ownerOf(this, n.path)
            out[n.path] = when {
                // in their "From Sam" folder already: saying "Sam's" again under it says nothing new
                owner != null && owner != NotesSync.HOUSEHOLD && n.path.startsWith(getString(R.string.nt_from_person, owner) + "/") -> continue
                owner != null && owner != NotesSync.HOUSEHOLD -> getString(R.string.nt_theirs_short, owner)
                owner != null -> continue
                NoteShares.isLocal(this, n.path) -> getString(R.string.nt_phone_only)
                joined && org.plentysoftware.share.Sharing.isShared(NoteShares.effectiveShare(this, n.path)) -> getString(R.string.nt_shared_short)
                else -> continue
            }
        }
        return out
    }

    /** Where a note or folder of yours is kept, and who it's shared with. A note in a shared folder goes with its folder. */
    private fun share(path: String, isFolder: Boolean) {
        ensureBackgroundThread {
            val inFolder = if (isFolder) null else NoteShares.sharedFolderOf(this, path)
            val key = if (isFolder) NoteShares.folderKey(path) else if (inFolder != null) NoteShares.folderKey(inFolder) else path
            val share = NoteShares.shareOf(this, key)
            val place = NoteShares.place(this, key)
            val title = key.trimEnd('/').substringAfterLast('/').removeSuffix(".md")
            runOnUiThread {
                if (inFolder != null) toast(getString(R.string.nt_in_shared_folder, inFolder.substringAfterLast('/')))
                org.plentysoftware.share.ShareSheet.show(this, title, share, place) { newShare, newPlace ->
                    ensureBackgroundThread {
                        NoteShares.set(this, key, newShare, newPlace)
                        NotesSync.maybeSync(this, force = true) { runOnUiThread { load() } }
                        runOnUiThread { load() }
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------ drawing

    private fun draw() {
        top.clearActions()
        top.setTitle(getString(when (tab) {
            FOLDERS -> R.string.nt_tab_folders
            TAGS -> R.string.nt_tab_tags
            else -> R.string.nt_tab_notes
        }))
        if (tab == NOTES) top.addAction(org.fossify.commons.R.drawable.plenty_ic_sort, getString(R.string.nt_sort)) { sortMenu() }
        top.addAction(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.notes_settings)) {
            startActivity(Intent(this, NotesSettingsActivity::class.java))
        }
        if (tab == NOTES && !top.isSearching) {
            val chips = listOf(ALL to getString(R.string.notes_all), PINNED to getString(R.string.notes_pinned)) +
                (if (filter.startsWith("#")) listOf(filter to filter) else emptyList()) +
                folders.filter { '/' !in it }.map { it to it } +
                (if (filter != ALL && filter != PINNED && !filter.startsWith("#") && '/' in filter) listOf(filter to filter.substringAfterLast('/')) else emptyList())
            top.setChips(chips, filter) {
                filter = it
                draw()
            }
        } else {
            top.slot.removeAllViews()
        }
        top.colour()
        binding.notesNew.contentDescription = getString(if (tab == FOLDERS) R.string.nt_new_folder_or_note else R.string.notes_new)
        binding.notesNew.setImageResource(if (tab == FOLDERS) R.drawable.nt_ic_new_folder else org.fossify.commons.R.drawable.ic_plus_vector)
        adapter.submit(when (tab) {
            FOLDERS -> folderRows()
            TAGS -> tagRows()
            else -> noteRows()
        })
    }

    private fun noteRows(): List<Row> {
        val pinned = store.pinned()
        val q = query.trim().lowercase()
        val shown = notes
            .filter {
                when {
                    filter == ALL -> true
                    filter == PINNED -> it.path in pinned
                    filter.startsWith("#") -> filter.removePrefix("#") in it.tags
                    else -> it.folder == filter || it.folder.startsWith("$filter/")
                }
            }
            .filter {
                // the whole note is searched (a locked one by its title only)
                q.isEmpty() || it.title.lowercase().contains(q) || it.search.contains(q) ||
                    (q.startsWith("#") && it.tags.any { tag -> tag.startsWith(q.removePrefix("#")) }) || it.folder.lowercase().contains(q)
            }
            .let { list ->
                when (sort) {
                    SORT_AZ -> list.sortedBy { it.title.lowercase() }
                    SORT_ZA -> list.sortedByDescending { it.title.lowercase() }
                    SORT_OLDEST -> list.sortedBy { it.modified }
                    SORT_MADE -> list.sortedByDescending { it.created }
                    else -> list.sortedByDescending { it.modified }
                }
            }
        val rows = ArrayList<Row>()
        val pins = shown.filter { it.path in pinned }
        val rest = shown.filter { it.path !in pinned }
        if (pins.isNotEmpty() && filter != PINNED) {
            rows.add(Row.Label(getString(R.string.nt_pinned_label)))
            pins.forEach { rows.add(Row.NoteRow(it, true)) }
            if (rest.isNotEmpty()) rows.add(Row.Label(getString(if (sort == SORT_CHANGED) R.string.nt_recent_label else R.string.nt_others_label)))
        }
        (if (filter == PINNED) pins else rest).forEach { rows.add(Row.NoteRow(it, it.path in pinned)) }
        // empty because of the chip picked (Pinned, a folder, a #tag), not because there are no notes: say that
        if (shown.isEmpty()) rows.add(Row.Empty(when {
            q.isNotEmpty() -> getString(R.string.notes_nothing_found)
            filter == PINNED -> getString(R.string.nt_no_pinned)
            filter != ALL && notes.isNotEmpty() -> getString(R.string.nt_none_here)
            else -> getString(R.string.notes_empty)
        }))
        return rows
    }

    private fun folderRows(): List<Row> {
        val rows = ArrayList<Row>()
        rows.add(Row.Info(store.folderName()?.let { getString(R.string.nt_folder_info, it) } ?: getString(R.string.nt_folder_info_app)))
        rows.add(Row.Label(getString(R.string.nt_folders_label)))
        rows.add(Row.Folder("", getString(R.string.nt_top_folder), notes.count { it.folder.isEmpty() }, 0))
        folders.forEach { f -> rows.add(Row.Folder(f, f.substringAfterLast('/'), notes.count { it.folder == f || it.folder.startsWith("$f/") }, f.count { it == '/' }, subs[NoteShares.folderKey(f)])) }
        rows.add(Row.Label(getString(R.string.nt_more_label)))
        rows.add(Row.Templates)
        rows.add(Row.Bin(trashed))
        val client = Connect.client(this)
        rows.add(Row.Sync(if (client.isJoined) {
            val at = Connect.lastSync(this)
            getString(R.string.nt_synced, if (at == 0L) getString(org.fossify.commons.R.string.plenty_connect_never) else org.plentysoftware.ui.PlentyUi.ago(this@NotesActivity, at).toString())
        } else getString(org.fossify.commons.R.string.plenty_connect_not_set_up)))
        return rows
    }

    private fun tagRows(): List<Row> {
        val counts = notes.flatMap { it.tags }.groupingBy { it }.eachCount().toList().sortedWith(compareByDescending<Pair<String, Int>> { it.second }.thenBy { it.first })
        val rows = ArrayList<Row>()
        if (counts.isEmpty()) rows.add(Row.Empty(getString(R.string.nt_no_tags)))
        else counts.forEach { (tag, n) -> rows.add(Row.Tag(tag, n)) }
        return rows
    }

    /**
     * Sort and view, together: how the notes are ordered, and how they're shown, as the family's picker rows (a tick
     * on the one that's set). Picking one changes it straight away.
     */
    private fun sortMenu() {
        val dp = { v: Int -> PlentyUi.dp(this, v) }
        var dialog: androidx.appcompat.app.AlertDialog? = null
        fun rows(options: List<Pair<String, Int>>, now: String, set: (String) -> Unit) =
            PlentyDialogs.listRows(this, options.map { (key, words) -> PlentyListItem(getString(words), picked = key == now) { set(key) } }) { item ->
                dialog?.dismiss()
                item.onPick()
            }
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, dp(4), 0, dp(4))
        }
        box.addView(label(getString(R.string.nt_sort_label)).apply { setPadding(dp(24), dp(8), dp(24), dp(4)) })
        box.addView(rows(listOf(
            SORT_CHANGED to R.string.nt_sort_recent,
            SORT_OLDEST to R.string.nt_sort_oldest,
            SORT_MADE to R.string.nt_sort_made,
            SORT_AZ to R.string.nt_sort_az,
            SORT_ZA to R.string.nt_sort_za,
        ), sort) { prefs.edit().putString("sort", it).apply(); draw() })
        box.addView(label(getString(R.string.nt_view_label)).apply { setPadding(dp(24), dp(16), dp(24), dp(4)) })
        box.addView(rows(listOf(
            VIEW_LIST to R.string.nt_view_list,
            VIEW_COMPACT to R.string.nt_view_compact,
            VIEW_GRID to R.string.nt_view_grid,
        ), viewStyle) { prefs.edit().putString("view", it).apply(); setLayout(); draw() })
        dialog = PlentyAlertBuilder(this).setTitle(R.string.nt_sort)
            .setView(android.widget.ScrollView(this).apply { addView(box) })
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .show()
    }

    // ------------------------------------------------------------------ actions

    private fun plus() {
        if (tab == FOLDERS) {
            PlentyMenu.show(binding.notesNew, listOf(
                PlentyListItem(getString(R.string.notes_new_folder), icon = R.drawable.nt_ic_new_folder) { newFolder("") },
                PlentyListItem(getString(R.string.notes_new), icon = R.drawable.nt_ic_new_note) { openEditor(null) },
            ))
        } else {
            val folder = if (filter != ALL && filter != PINNED && !filter.startsWith("#")) filter else ""
            if (!canAdd(folder)) return
            val tagText = if (filter.startsWith("#")) "\n\n$filter" else null
            openEditor(null, folder = folder, initialText = tagText)
        }
    }

    /** Not in someone's folder you can only view (says so). */
    private fun canAdd(folder: String): Boolean {
        if (folder.isEmpty() || NotesSync.canAddTo(this, folder)) return true
        toast(getString(R.string.nt_cant_add_view_only, NotesSync.ownerOf(this, folder) ?: getString(R.string.nt_someone)))
        return false
    }

    private fun openEditor(path: String?, folder: String = "", initialText: String? = null, initialTitle: String? = null) {
        startActivity(Intent(this, NoteEditorActivity::class.java).apply {
            putExtra(NoteEditorActivity.PATH, path)
            putExtra(NoteEditorActivity.FOLDER, folder)
            putExtra(NoteEditorActivity.TEXT, initialText)
            putExtra(NoteEditorActivity.TITLE, initialTitle)
        })
    }

    private fun nameDialog(title: Int, start: String, done: (String) -> Unit) {
        PlentyDialogs.ask(this, getString(title), getString(R.string.notes_folder_name), initial = start) { typed ->
            done(NoteStore.fileName(typed).removeSuffix(".md"))
        }
    }

    private fun newFolder(parent: String) {
        nameDialog(R.string.notes_new_folder, "") { name ->
            val path = if (parent.isEmpty()) name else "$parent/$name"
            ensureBackgroundThread {
                store.makeFolder(path)
                NotesSync.soon(this)
                runOnUiThread { load() }
            }
        }
    }

    private fun folderMenu(folder: String, anchor: View) {
        val theirs = folder.isNotEmpty() && NotesSync.isTheirs(this, folder)
        val mine = folder.isNotEmpty() && !theirs
        PlentyMenu.show(anchor, listOfNotNull(
            PlentyListItem(getString(R.string.notes_new), icon = R.drawable.nt_ic_new_note) { if (canAdd(folder)) openEditor(null, folder = folder) },
            PlentyListItem(getString(R.string.nt_new_folder_inside), icon = R.drawable.nt_ic_new_folder) { if (canAdd(folder)) newFolder(folder) },
            if (mine) PlentyListItem(getString(R.string.nt_share_menu), icon = org.fossify.commons.R.drawable.plenty_ic_person) { share(folder, isFolder = true) } else null,
            if (folder.isNotEmpty()) PlentyListItem(getString(R.string.nt_send_folder), icon = org.fossify.commons.R.drawable.plenty_ic_send) { sendFolder(folder) } else null,
            if (mine) PlentyListItem(getString(R.string.nt_rename_folder)) {
                nameDialog(R.string.nt_rename_folder, folder.substringAfterLast('/')) { name ->
                    val to = if ('/' in folder) folder.substringBeforeLast('/') + "/" + name else name
                    ensureBackgroundThread {
                        store.renameFolder(folder, to)
                        NotesSync.soon(this)
                        runOnUiThread { load() }
                    }
                }
            } else null,
            if (mine) PlentyListItem(getString(R.string.nt_delete_folder), danger = true) {
                ensureBackgroundThread {
                    val gone = store.deleteFolderIfEmpty(folder)
                    if (gone) NotesSync.soon(this)
                    runOnUiThread {
                        toast(if (gone) R.string.nt_folder_deleted else R.string.nt_folder_not_empty)
                        load()
                    }
                }
            } else null,
        ))
    }

    /**
     * A copy of a folder for someone (once): its notes with their photos and files, in a .zip, to any app (a message,
     * an email, Nearby Share). Locked notes stay locked.
     */
    private fun sendFolder(folder: String) {
        toast(R.string.nx_preparing)
        ensureBackgroundThread {
            val f = try {
                val dir = java.io.File(cacheDir, "open").apply { mkdirs() }
                java.io.File(dir, NoteStore.fileName(folder.substringAfterLast('/')).removeSuffix(".md") + ".zip").also { out ->
                    out.outputStream().buffered().use { NotesData.folderZip(this, folder, it) }
                }
            } catch (_: Exception) {
                null
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (f == null) return@runOnUiThread toast(R.string.nx_cant_make)
                try {
                    val uri = androidx.core.content.FileProvider.getUriForFile(this, "$packageName.provider", f)
                    startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("application/zip").putExtra(Intent.EXTRA_STREAM, uri)
                        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION), f.name))
                } catch (_: Exception) {
                    toast(R.string.nf_no_app)
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handle(intent)
    }

    private fun recycleBin() = NotesBin.show(this) { load() }

    /** The list read again (a note came back from the recycle bin). */
    fun reload() = load()

    // ------------------------------------------------------------------ rows

    sealed class Row {
        data class Label(val text: String) : Row()
        data class NoteRow(val note: Note, val pinned: Boolean) : Row()
        data class Folder(val path: String, val name: String, val count: Int, val depth: Int, val sub: String? = null) : Row()
        data class Tag(val tag: String, val count: Int) : Row()
        data class Info(val text: String) : Row()
        data class Bin(val count: Int) : Row()
        object Templates : Row()
        data class Sync(val text: String) : Row()
        data class Empty(val text: String) : Row()
    }

    private inner class RowsAdapter : RecyclerView.Adapter<RecyclerView.ViewHolder>() {
        private var rows = listOf<Row>()

        @SuppressLint("NotifyDataSetChanged")
        fun submit(list: List<Row>) {
            rows = list
            notifyDataSetChanged()
        }

        override fun getItemCount() = rows.size
        override fun getItemViewType(position: Int) = position
        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): RecyclerView.ViewHolder {
            val holder = LinearLayout(parent.context).apply {
                orientation = LinearLayout.VERTICAL
                layoutParams = androidx.recyclerview.widget.StaggeredGridLayoutManager.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            }
            return object : RecyclerView.ViewHolder(holder) {}
        }

        override fun onBindViewHolder(holder: RecyclerView.ViewHolder, position: Int) {
            val box = holder.itemView as LinearLayout
            box.removeAllViews()
            val row = rows[position]
            // in the grid, only notes sit side by side: labels and the rest go across
            (box.layoutParams as? androidx.recyclerview.widget.StaggeredGridLayoutManager.LayoutParams)?.isFullSpan = row !is Row.NoteRow
            box.setPadding(if (shownView == VIEW_GRID && row is Row.NoteRow) PlentyUi.dp(box.context, 3) else 0, 0, if (shownView == VIEW_GRID && row is Row.NoteRow) PlentyUi.dp(box.context, 3) else 0, 0)
            box.addView(view(row))
        }
    }

    private fun label(text: String) = PlentyUi.text(this, text.uppercase(), 0.72f, bold = true).apply {
        alpha = 0.75f
        letterSpacing = 0.06f
        setPadding(PlentyUi.dp(context, 6), PlentyUi.dp(context, 14), 0, PlentyUi.dp(context, 6))
        contentDescription = text
        ViewCompat.setAccessibilityHeading(this, true)
    }

    private fun card(build: LinearLayout.() -> Unit) = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = PlentyUi.dp(context, if (PlentyTheme.bigTouch(context)) 64 else 56)
        setPadding(PlentyUi.dp(context, 14), PlentyUi.dp(context, 10), PlentyUi.dp(context, 14), PlentyUi.dp(context, 10))
        PlentyUi.card(this)
        isClickable = true
        isFocusable = true
        foreground = getDrawable(android.util.TypedValue().also { theme.resolveAttribute(android.R.attr.selectableItemBackground, it, true) }.resourceId)
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { setMargins(0, PlentyUi.dp(context, 4), 0, PlentyUi.dp(context, 4)) }
        build()
    }

    private fun icon(res: Int) = ImageView(this).apply {
        setImageResource(res)
        imageTintList = ColorStateList.valueOf(getProperPrimaryColor())
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        layoutParams = LinearLayout.LayoutParams(PlentyUi.dp(context, 24), PlentyUi.dp(context, 24)).apply { marginEnd = PlentyUi.dp(context, 14) }
    }

    private fun count(n: Int) = PlentyUi.text(this, n.toString(), 0.9f).apply { alpha = 0.7f }

    private fun view(row: Row): View = when (row) {
        is Row.Label -> label(row.text)
        is Row.Empty -> PlentyUi.text(this, row.text, 1f).apply {
            alpha = 0.7f
            gravity = Gravity.CENTER
            setPadding(PlentyUi.dp(context, 16), PlentyUi.dp(context, 48), PlentyUi.dp(context, 16), 0)
        }
        is Row.Info -> card {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.START
            addView(PlentyUi.text(context, row.text, 0.9f))
            addView(PlentyUi.text(context, getString(R.string.nt_change_folder), 0.9f, color = getProperPrimaryColor(), bold = true).apply { setPadding(0, PlentyUi.dp(context, 8), 0, 0) })
            contentDescription = row.text + ". " + getString(R.string.nt_change_folder)
            setOnClickListener { org.plentysoftware.settings.PlentySettingsScreen.open(this@NotesActivity, NotesSettingsActivity::class.java, NotesSettingsActivity.FOLDER) }
        }
        is Row.NoteRow -> noteCard(row.note, row.pinned)
        is Row.Folder -> card {
            setPadding(PlentyUi.dp(context, 14 + row.depth * 20), paddingTop, paddingRight, paddingBottom)
            addView(icon(R.drawable.nt_ic_folders))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                addView(PlentyUi.text(context, row.name, 1f, bold = row.depth == 0))
                if (row.sub != null) addView(PlentyUi.text(context, row.sub, 0.78f).apply { alpha = 0.7f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(count(row.count))
            contentDescription = getString(R.string.nt_folder_description, row.name, row.count) + (row.sub?.let { ". $it" } ?: "")
            setOnClickListener {
                filter = if (row.path.isEmpty()) ALL else row.path
                switchTo(NOTES)
            }
            setOnLongClickListener {
                folderMenu(row.path, this)
                true
            }
            ViewCompat.replaceAccessibilityAction(this, androidx.core.view.accessibility.AccessibilityNodeInfoCompat.AccessibilityActionCompat.ACTION_LONG_CLICK, getString(R.string.nt_folder_options), null)
        }
        is Row.Tag -> card {
            addView(icon(R.drawable.nt_ic_tags))
            addView(PlentyUi.text(context, "#" + row.tag, 1f, bold = true), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(count(row.count))
            contentDescription = getString(R.string.nt_tag_description, row.tag, row.count)
            setOnClickListener {
                filter = "#" + row.tag
                switchTo(NOTES)
            }
        }
        is Row.Templates -> card {
            addView(icon(R.drawable.nt_ic_template))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                addView(PlentyUi.text(context, getString(R.string.tpl_title), 1f))
                addView(PlentyUi.text(context, getString(R.string.tpl_row_info), 0.82f).apply { alpha = 0.75f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            contentDescription = getString(R.string.tpl_title) + ". " + getString(R.string.tpl_row_info)
            setOnClickListener { NotesTemplatesDialog.show(this@NotesActivity) }
        }
        is Row.Bin -> card {
            addView(icon(R.drawable.nt_ic_bin))
            addView(PlentyUi.text(context, getString(R.string.nt_bin), 1f), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(count(row.count))
            contentDescription = getString(R.string.nt_bin) + ", " + row.count
            setOnClickListener { recycleBin() }
        }
        is Row.Sync -> card {
            addView(icon(org.fossify.commons.R.drawable.plenty_ic_sync))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                addView(PlentyUi.text(context, getString(org.fossify.commons.R.string.plenty_connect), 1f))
                addView(PlentyUi.text(context, row.text, 0.82f).apply { alpha = 0.75f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            contentDescription = getString(org.fossify.commons.R.string.plenty_connect) + ", " + row.text
            setOnClickListener { org.plentysoftware.settings.PlentySettingsScreen.open(this@NotesActivity, NotesSettingsActivity::class.java, org.plentysoftware.settings.ConnectPage.ID) }
        }
    }

    private fun noteCard(note: Note, pinned: Boolean) = card {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.START
        val head = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        head.addView(PlentyUi.text(context, note.title, 1.05f, bold = true).apply { maxLines = 1; ellipsize = android.text.TextUtils.TruncateAt.END }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        if (note.boxes > 0) head.addView(PlentyUi.text(context, "${note.ticked}/${note.boxes}", 0.75f, color = PlentyTheme.onColor(getProperPrimaryColor()), bold = true).apply {
            background = PlentyUi.rounded(context, getProperPrimaryColor(), 10)
            setPadding(PlentyUi.dp(context, 8), PlentyUi.dp(context, 2), PlentyUi.dp(context, 8), PlentyUi.dp(context, 2))
        })
        if (note.locked) head.addView(ImageView(context).apply {
            setImageResource(org.fossify.commons.R.drawable.plenty_ic_lock)
            imageTintList = ColorStateList.valueOf(getProperPrimaryColor())
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(PlentyUi.dp(context, 18), PlentyUi.dp(context, 18)).apply { marginStart = PlentyUi.dp(context, 8) })
        if (pinned) head.addView(ImageView(context).apply {
            setImageResource(R.drawable.nt_ic_pin)
            imageTintList = ColorStateList.valueOf(getProperPrimaryColor())
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(PlentyUi.dp(context, 18), PlentyUi.dp(context, 18)).apply { marginStart = PlentyUi.dp(context, 8) })
        addView(head)
        val compact = shownView == VIEW_COMPACT
        val words = if (note.locked) getString(R.string.nl_locked_short) else note.preview
        if (!compact && words.isNotEmpty()) addView(PlentyUi.text(context, words, 0.88f).apply {
            alpha = 0.8f
            maxLines = if (shownView == VIEW_GRID) 8 else 2
            ellipsize = android.text.TextUtils.TruncateAt.END
            setPadding(0, PlentyUi.dp(context, 4), 0, 0)
        })
        val meta = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL; setPadding(0, PlentyUi.dp(context, if (compact) 2 else 8), 0, 0) }
        if (!compact) note.tags.take(if (shownView == VIEW_GRID) 2 else 3).forEach { tag ->
            meta.addView(PlentyUi.text(context, "#$tag", 0.72f, bold = true).apply {
                background = PlentyUi.rounded(context, PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.88f), 10)
                setPadding(PlentyUi.dp(context, 8), PlentyUi.dp(context, 2), PlentyUi.dp(context, 8), PlentyUi.dp(context, 2))
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = PlentyUi.dp(context, 6) })
        }
        val when_ = org.plentysoftware.ui.PlentyUi.ago(this@NotesActivity, note.modified).toString()
        val sub = subs[note.path]
        val files = if (note.files > 0) "📎 ${note.files}" else null
        meta.addView(PlentyUi.text(context, listOfNotNull(files, note.folder.ifEmpty { null }, sub, when_).joinToString(" · "), 0.72f).apply {
            alpha = 0.75f
            maxLines = if (shownView == VIEW_GRID) 2 else 1
            ellipsize = android.text.TextUtils.TruncateAt.END
        })
        addView(meta)
        if (compact) minimumHeight = PlentyUi.dp(context, if (PlentyTheme.bigTouch(context)) 56 else 48)
        contentDescription = listOfNotNull(
            note.title,
            if (note.locked) getString(R.string.nl_locked_short) else null,
            if (pinned) getString(R.string.notes_pinned_one) else null,
            if (note.files > 0) resources.getQuantityString(R.plurals.nf_count, note.files, note.files) else null,
            if (note.boxes > 0) getString(R.string.nt_boxes, note.ticked, note.boxes) else null,
            note.preview.ifEmpty { null }.takeIf { !compact },
            note.tags.joinToString(" ") { "#$it" }.ifEmpty { null },
            note.folder.ifEmpty { null },
            sub,
            when_,
        ).joinToString(". ")
        setOnClickListener { openEditor(note.path) }
        setOnLongClickListener {
            noteMenu(note, pinned, this)
            true
        }
        ViewCompat.replaceAccessibilityAction(this, androidx.core.view.accessibility.AccessibilityNodeInfoCompat.AccessibilityActionCompat.ACTION_LONG_CLICK, getString(R.string.nt_note_options), null)
    }

    /** A note's menu (hold it): pin, send once, share, delete. */
    private fun noteMenu(note: Note, pinned: Boolean, anchor: View) {
        PlentyMenu.show(anchor, listOfNotNull(
            PlentyListItem(getString(if (pinned) R.string.notes_unpin else R.string.notes_pin), icon = R.drawable.nt_ic_pin) {
                ensureBackgroundThread {
                    store.setPinned(note.path, !pinned)
                    NotesSync.soon(this)
                    NotesWidgets.refresh(this)
                    runOnUiThread { draw() }
                }
            },
            if (!note.locked) PlentyListItem(getString(R.string.notes_send_once_menu), icon = org.fossify.commons.R.drawable.plenty_ic_send) {
                ensureBackgroundThread {
                    val text = store.read(note.path)
                    runOnUiThread { org.plentysoftware.share.SendOnce(this, note.title, "# ${note.title}\n\n$text") }
                }
            } else null,
            if (!NotesSync.isTheirs(this, note.path)) PlentyListItem(getString(R.string.nt_share_menu), icon = org.fossify.commons.R.drawable.plenty_ic_person) { share(note.path, isFolder = false) } else null,
            if (!NotesSync.viewOnly(this, note.path)) PlentyListItem(getString(R.string.notes_delete), icon = R.drawable.nt_ic_bin, danger = true) {
                PlentyDialogs.show(this, getString(R.string.notes_delete), getString(R.string.notes_delete_confirm, note.title), getString(R.string.notes_delete), {
                    ensureBackgroundThread {
                        store.trash(note.path)
                        NotesSync.soon(this)
                        NotesWidgets.refresh(this)
                        runOnUiThread {
                            load()
                            // the first time: where it went (the recycle bin, 30 days)
                            org.plentysoftware.bin.PlentyBin.tellIfPending(this)
                        }
                    }
                }, getString(org.fossify.commons.R.string.cancel))
            } else null,
        ))
    }

    companion object {
        const val EXTRA_OPEN_BIN = "plenty_open_bin"
        const val ACTION_SEARCH = "org.plentysoftware.notes.SEARCH"
        private const val SORT_CHANGED = "recent"
        private const val SORT_OLDEST = "oldest"
        private const val SORT_MADE = "made"
        private const val SORT_AZ = "az"
        private const val SORT_ZA = "za"
        private const val VIEW_LIST = "list"
        private const val VIEW_COMPACT = "compact"
        private const val VIEW_GRID = "grid"
        private const val NOTES = "notes"
        private const val FOLDERS = "folders"
        private const val TAGS = "tags"
        private const val ALL = "\u0000all"
        private const val PINNED = "\u0000pinned"
    }
}

/** Every Plenty Notes screen: Fossify's base screen with Plenty Notes' name and icon. */
abstract class NotesBaseActivity : BaseSimpleActivity() {
    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null
}
