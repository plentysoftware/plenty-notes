package org.plentysoftware.notes

import org.plentysoftware.ui.showPlenty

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
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.extensions.getAlertDialogBuilder
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.setupDialogStuff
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
        binding.notesNew.setOnClickListener { plus() }
        // a note shared to Plenty Notes from another app
        if (savedInstanceState == null && intent?.action == Intent.ACTION_SEND && intent.type?.startsWith("text/") == true) {
            openEditor(null, initialText = intent.getStringExtra(Intent.EXTRA_TEXT).orEmpty(), initialTitle = intent.getStringExtra(Intent.EXTRA_SUBJECT))
        }
        if (savedInstanceState == null && intent?.getBooleanExtra(EXTRA_OPEN_BIN, false) == true) {
            recycleBin()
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
        load()
        NotesSync.maybeSync(this) { runOnUiThread { load() } }
        NotesBackup.maybeDaily(this)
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

    private val sort get() = prefs.getString("sort", "recent") ?: "recent"

    /** Each folder's and note's sharing in words: folders in full ("Shared by Emily"), notes short ("Shared"). */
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
        if (tab == NOTES) top.addAction(org.fossify.commons.R.drawable.ic_sort_vector, getString(R.string.nt_sort)) { sortMenu(it) }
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
                q.isEmpty() || it.title.lowercase().contains(q) || it.preview.lowercase().contains(q) ||
                    it.tags.any { tag -> "#$tag".contains(q.removePrefix("#")) } || it.folder.lowercase().contains(q)
            }
            .let { list -> if (sort == "az") list.sortedBy { it.title.lowercase() } else list.sortedByDescending { it.modified } }
        val rows = ArrayList<Row>()
        val pins = shown.filter { it.path in pinned }
        val rest = shown.filter { it.path !in pinned }
        if (pins.isNotEmpty() && filter != PINNED) {
            rows.add(Row.Label(getString(R.string.nt_pinned_label)))
            pins.forEach { rows.add(Row.NoteRow(it, true)) }
            if (rest.isNotEmpty()) rows.add(Row.Label(getString(if (sort == "az") R.string.nt_others_label else R.string.nt_recent_label)))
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
        rows.add(Row.Info(getString(R.string.nt_folder_info, store.folderName() ?: getString(R.string.ns_in_app))))
        rows.add(Row.Label(getString(R.string.nt_folders_label)))
        rows.add(Row.Folder("", getString(R.string.nt_top_folder), notes.count { it.folder.isEmpty() }, 0))
        folders.forEach { f -> rows.add(Row.Folder(f, f.substringAfterLast('/'), notes.count { it.folder == f || it.folder.startsWith("$f/") }, f.count { it == '/' }, subs[NoteShares.folderKey(f)])) }
        rows.add(Row.Label(getString(R.string.nt_more_label)))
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

    private fun sortMenu(anchor: View) {
        val menu = androidx.appcompat.widget.PopupMenu(this, anchor)
        menu.menu.add(0, 1, 0, R.string.nt_sort_recent).isChecked = sort == "recent"
        menu.menu.add(0, 2, 1, R.string.nt_sort_az).isChecked = sort == "az"
        menu.menu.setGroupCheckable(0, true, true)
        menu.setOnMenuItemClickListener {
            prefs.edit().putString("sort", if (it.itemId == 2) "az" else "recent").apply()
            draw()
            true
        }
        menu.show()
    }

    // ------------------------------------------------------------------ actions

    private fun plus() {
        if (tab == FOLDERS) {
            val menu = androidx.appcompat.widget.PopupMenu(this, binding.notesNew)
            menu.menu.add(0, 1, 0, R.string.notes_new_folder)
            menu.menu.add(0, 2, 1, R.string.notes_new)
            menu.setOnMenuItemClickListener {
                if (it.itemId == 1) newFolder("") else openEditor(null)
                true
            }
            menu.show()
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
        val field = EditText(this).apply {
            hint = getString(R.string.notes_folder_name)
            contentDescription = getString(R.string.notes_folder_name)
            setTextColor(getProperTextColor())
            isSingleLine = true
            setText(start)
        }
        val pad = PlentyUi.dp(this, 20)
        val box = android.widget.FrameLayout(this).apply {
            setPadding(pad, 0, pad, 0)
            addView(field)
        }
        getAlertDialogBuilder()
            .setPositiveButton(org.fossify.commons.R.string.ok) { _, _ ->
                val name = NoteStore.fileName(field.text.toString()).removeSuffix(".md")
                done(name)
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .apply { setupDialogStuff(box, this, titleText = getString(title)) }
    }

    private fun newFolder(parent: String) {
        nameDialog(R.string.notes_new_folder, "") { name ->
            val path = if (parent.isEmpty()) name else "$parent/$name"
            ensureBackgroundThread {
                store.makeFolder(path)
                runOnUiThread { load() }
            }
        }
    }

    private fun folderMenu(folder: String, anchor: View) {
        val menu = androidx.appcompat.widget.PopupMenu(this, anchor)
        menu.menu.add(0, 1, 0, R.string.notes_new)
        menu.menu.add(0, 2, 1, R.string.nt_new_folder_inside)
        val theirs = folder.isNotEmpty() && NotesSync.isTheirs(this, folder)
        if (folder.isNotEmpty() && !theirs) {
            menu.menu.add(0, 5, 2, R.string.nt_share_menu)
            menu.menu.add(0, 3, 3, R.string.nt_rename_folder)
            menu.menu.add(0, 4, 4, R.string.nt_delete_folder)
        }
        menu.setOnMenuItemClickListener {
            when (it.itemId) {
                1 -> if (canAdd(folder)) openEditor(null, folder = folder)
                2 -> if (canAdd(folder)) newFolder(folder)
                5 -> share(folder, isFolder = true)
                3 -> nameDialog(R.string.nt_rename_folder, folder.substringAfterLast('/')) { name ->
                    val to = if ('/' in folder) folder.substringBeforeLast('/') + "/" + name else name
                    ensureBackgroundThread {
                        store.renameFolder(folder, to)
                        runOnUiThread { load() }
                    }
                }
                4 -> ensureBackgroundThread {
                    val gone = store.deleteFolderIfEmpty(folder)
                    runOnUiThread {
                        toast(if (gone) R.string.nt_folder_deleted else R.string.nt_folder_not_empty)
                        load()
                    }
                }
            }
            true
        }
        menu.show()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        if (intent.getBooleanExtra(EXTRA_OPEN_BIN, false)) recycleBin()
    }

    private fun recycleBin() {
        ensureBackgroundThread {
            val items = store.trashed()
            runOnUiThread {
                if (items.isEmpty()) {
                    toast(R.string.nt_bin_empty)
                    return@runOnUiThread
                }
                val names = items.map { it.first.substringAfter(' ').removeSuffix(".md") + "  ·  " + org.plentysoftware.ui.PlentyUi.ago(this@NotesActivity, it.second) }.toTypedArray()
                androidx.appcompat.app.AlertDialog.Builder(this)
                    .setTitle(R.string.nt_bin)
                    .setItems(names) { _, i ->
                        ensureBackgroundThread {
                            store.restore(items[i].first)
                            runOnUiThread {
                                toast(R.string.nt_restored)
                                load()
                            }
                        }
                    }
                    .setPositiveButton(R.string.nt_empty_bin) { _, _ ->
                        ConfirmationDialog(this, getString(R.string.nt_empty_bin_confirm, items.size), 0, R.string.nt_empty_bin, org.fossify.commons.R.string.cancel) {
                            ensureBackgroundThread {
                                store.emptyTrash()
                                runOnUiThread { load() }
                            }
                        }
                    }
                    .setNegativeButton(org.fossify.commons.R.string.cancel, null)
                    .showPlenty(this)
            }
        }
    }

    // ------------------------------------------------------------------ rows

    sealed class Row {
        data class Label(val text: String) : Row()
        data class NoteRow(val note: Note, val pinned: Boolean) : Row()
        data class Folder(val path: String, val name: String, val count: Int, val depth: Int, val sub: String? = null) : Row()
        data class Tag(val tag: String, val count: Int) : Row()
        data class Info(val text: String) : Row()
        data class Bin(val count: Int) : Row()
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
                layoutParams = RecyclerView.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            }
            return object : RecyclerView.ViewHolder(holder) {}
        }

        override fun onBindViewHolder(holder: RecyclerView.ViewHolder, position: Int) {
            val box = holder.itemView as LinearLayout
            box.removeAllViews()
            box.addView(view(rows[position]))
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
        if (pinned) head.addView(ImageView(context).apply {
            setImageResource(R.drawable.nt_ic_pin)
            imageTintList = ColorStateList.valueOf(getProperPrimaryColor())
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(PlentyUi.dp(context, 18), PlentyUi.dp(context, 18)).apply { marginStart = PlentyUi.dp(context, 8) })
        addView(head)
        if (note.preview.isNotEmpty()) addView(PlentyUi.text(context, note.preview, 0.88f).apply {
            alpha = 0.8f
            maxLines = 2
            ellipsize = android.text.TextUtils.TruncateAt.END
            setPadding(0, PlentyUi.dp(context, 4), 0, 0)
        })
        val meta = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL; setPadding(0, PlentyUi.dp(context, 8), 0, 0) }
        note.tags.take(3).forEach { tag ->
            meta.addView(PlentyUi.text(context, "#$tag", 0.72f, bold = true).apply {
                background = PlentyUi.rounded(context, PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.88f), 10)
                setPadding(PlentyUi.dp(context, 8), PlentyUi.dp(context, 2), PlentyUi.dp(context, 8), PlentyUi.dp(context, 2))
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = PlentyUi.dp(context, 6) })
        }
        val when_ = org.plentysoftware.ui.PlentyUi.ago(this@NotesActivity, note.modified).toString()
        val sub = subs[note.path]
        meta.addView(PlentyUi.text(context, listOfNotNull(note.folder.ifEmpty { null }, sub, when_).joinToString(" · "), 0.72f).apply { alpha = 0.65f })
        addView(meta)
        contentDescription = listOfNotNull(
            note.title,
            if (pinned) getString(R.string.notes_pinned_one) else null,
            if (note.boxes > 0) getString(R.string.nt_boxes, note.ticked, note.boxes) else null,
            note.preview.ifEmpty { null },
            note.tags.joinToString(" ") { "#$it" }.ifEmpty { null },
            note.folder.ifEmpty { null },
            sub,
            when_,
        ).joinToString(". ")
        setOnClickListener { openEditor(note.path) }
        setOnLongClickListener {
            val menu = androidx.appcompat.widget.PopupMenu(context, this)
            menu.menu.add(0, 1, 0, if (pinned) R.string.notes_unpin else R.string.notes_pin)
            menu.menu.add(0, 2, 1, R.string.notes_send_once_menu)
            menu.menu.add(0, 3, 2, R.string.notes_delete)
            if (!NotesSync.isTheirs(context, note.path)) menu.menu.add(0, 4, 3, R.string.nt_share_menu)
            menu.setOnMenuItemClickListener {
                when (it.itemId) {
                    1 -> {
                        store.setPinned(note.path, !pinned)
                        draw()
                    }
                    2 -> ensureBackgroundThread {
                        val text = store.read(note.path)
                        runOnUiThread { org.plentysoftware.share.SendOnce(this@NotesActivity, note.title, "# ${note.title}\n\n$text") }
                    }
                    4 -> share(note.path, isFolder = false)
                    3 -> ConfirmationDialog(this@NotesActivity, getString(R.string.notes_delete_confirm, note.title), 0, R.string.notes_delete, org.fossify.commons.R.string.cancel) {
                        ensureBackgroundThread {
                            store.trash(note.path)
                            store.setPinned(note.path, false)
                            runOnUiThread { load() }
                        }
                    }
                }
                true
            }
            menu.show()
            true
        }
    }

    companion object {
        const val EXTRA_OPEN_BIN = "plenty_open_bin"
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
