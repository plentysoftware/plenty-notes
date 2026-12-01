package family.plenty.notes

import android.annotation.SuppressLint
import android.content.Intent
import android.content.res.ColorStateList
import android.os.Bundle
import android.text.format.DateUtils
import android.util.TypedValue
import android.view.LayoutInflater
import android.view.ViewGroup
import android.widget.EditText
import androidx.recyclerview.widget.RecyclerView
import com.google.android.material.chip.Chip
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.beVisibleIf
import org.fossify.commons.extensions.getAlertDialogBuilder
import org.fossify.commons.extensions.getBottomNavigationBackgroundColor
import org.fossify.commons.extensions.getContrastColor
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.getTextSize
import org.fossify.commons.extensions.setupDialogStuff
import org.fossify.commons.extensions.toast
import org.fossify.commons.extensions.updateTextColors
import org.fossify.commons.extensions.viewBinding
import org.fossify.commons.helpers.ensureBackgroundThread
import family.plenty.notes.databinding.ActivityNotesBinding
import family.plenty.notes.databinding.ItemNoteBinding

/**
 * Plenty Notes' main screen: every note, newest first with pinned ones on top, folder chips to narrow it
 * down (All, Pinned, each folder), search through titles, text and #tags, and + for a new note.
 */
class NotesActivity : NotesBaseActivity() {
    override var isSearchBarEnabled = true
    private val binding by viewBinding(ActivityNotesBinding::inflate)
    private val store by lazy { NoteStore(this) }
    private var notes = listOf<Note>()
    private var folders = listOf<String>()
    private var filter: String = ALL
    private var query = ""
    private val adapter = NotesAdapter()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(binding.root)
        setupEdgeToEdge(padBottomImeAndSystem = listOf(binding.notesList))
        binding.notesList.adapter = adapter

        binding.notesMenu.apply {
            requireToolbar().inflateMenu(R.menu.menu_notes)
            toggleHideOnScroll(false)
            setupMenu()
            updateHintText(getString(R.string.notes_search))
            onSearchTextChangedListener = { text ->
                query = text
                show()
            }
            onSearchClosedListener = {
                query = ""
                show()
            }
            requireToolbar().setOnMenuItemClickListener { item ->
                when (item.itemId) {
                    R.id.notes_settings -> startActivity(Intent(this@NotesActivity, NotesSettingsActivity::class.java))
                    R.id.notes_new_folder -> newFolder()
                    else -> return@setOnMenuItemClickListener false
                }
                true
            }
        }
        binding.notesNew.setOnClickListener { newNote() }
        // a note shared to Plenty Notes from another app
        if (intent?.action == Intent.ACTION_SEND && intent.type?.startsWith("text/") == true) {
            val text = intent.getStringExtra(Intent.EXTRA_TEXT).orEmpty()
            val subject = intent.getStringExtra(Intent.EXTRA_SUBJECT)
            openEditor(null, initialText = text, initialTitle = subject)
        }
    }

    override fun onResume() {
        super.onResume()
        binding.notesMenu.updateColors()
        updateTextColors(binding.notesHolder)
        binding.root.setBackgroundColor(getProperBackgroundColor())
        binding.notesNew.setColors(getProperTextColor(), getProperPrimaryColor(), getProperBackgroundColor())
        load()
        NotesSync.maybeSync(this)
        NotesBackup.maybeDaily(this)
    }

    override fun onBackPressedCompat(): Boolean {
        return if (binding.notesMenu.isSearchOpen) {
            binding.notesMenu.closeSearch()
            true
        } else {
            false
        }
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
            runOnUiThread {
                notes = all
                folders = f
                if (filter != ALL && filter != PINNED && filter !in folders) filter = ALL
                drawFolders()
                show()
            }
        }
    }

    private fun drawFolders() {
        val group = binding.notesFolders
        group.removeAllViews()
        val accent = getProperPrimaryColor()
        (listOf(ALL, PINNED) + folders).forEach { key ->
            val chip = Chip(this).apply {
                text = when (key) {
                    ALL -> getString(R.string.notes_all)
                    PINNED -> getString(R.string.notes_pinned)
                    else -> key
                }
                isCheckable = true
                isChecked = key == filter
                chipBackgroundColor = ColorStateList(
                    arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()),
                    intArrayOf(accent, getBottomNavigationBackgroundColor())
                )
                setTextColor(if (key == filter) accent.getContrastColor() else getProperTextColor())
                setOnClickListener {
                    filter = key
                    drawFolders()
                    show()
                }
            }
            group.addView(chip)
        }
    }

    private fun show() {
        val pinned = store.pinned()
        val q = query.trim().lowercase()
        val shown = notes
            .filter {
                when (filter) {
                    ALL -> true
                    PINNED -> it.path in pinned
                    else -> it.folder == filter || it.folder.startsWith("$filter/")
                }
            }
            .filter {
                q.isEmpty() || it.title.lowercase().contains(q) || it.preview.lowercase().contains(q) ||
                    it.tags.any { tag -> "#$tag".contains(q.removePrefix("#")) } || it.folder.lowercase().contains(q)
            }
            .sortedWith(compareByDescending<Note> { it.path in pinned }.thenByDescending { it.modified })
        adapter.submit(shown, pinned)
        binding.notesEmpty.beVisibleIf(shown.isEmpty())
        binding.notesEmpty.setText(if (q.isEmpty()) R.string.notes_empty else R.string.notes_nothing_found)
    }

    private fun newNote() {
        val folder = if (filter != ALL && filter != PINNED) filter else ""
        openEditor(null, folder = folder)
    }

    private fun openEditor(path: String?, folder: String = "", initialText: String? = null, initialTitle: String? = null) {
        startActivity(Intent(this, NoteEditorActivity::class.java).apply {
            putExtra(NoteEditorActivity.PATH, path)
            putExtra(NoteEditorActivity.FOLDER, folder)
            putExtra(NoteEditorActivity.TEXT, initialText)
            putExtra(NoteEditorActivity.TITLE, initialTitle)
        })
    }

    private fun newFolder() {
        val field = EditText(this).apply {
            hint = getString(R.string.notes_folder_name)
            contentDescription = getString(R.string.notes_folder_name)
            setTextColor(getProperTextColor())
            isSingleLine = true
        }
        val pad = (20 * resources.displayMetrics.density).toInt()
        val box = android.widget.FrameLayout(this).apply {
            setPadding(pad, 0, pad, 0)
            addView(field)
        }
        getAlertDialogBuilder()
            .setPositiveButton(org.fossify.commons.R.string.ok) { _, _ ->
                val name = NoteStore.fileName(field.text.toString()).removeSuffix(".md")
                val parent = if (filter != ALL && filter != PINNED) "$filter/" else ""
                ensureBackgroundThread {
                    store.makeFolder(parent + name)
                    runOnUiThread {
                        filter = parent + name
                        load()
                    }
                }
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .apply { setupDialogStuff(box, this, titleText = getString(R.string.notes_new_folder)) }
    }

    private inner class NotesAdapter : RecyclerView.Adapter<NotesAdapter.Holder>() {
        private var items = listOf<Note>()
        private var pinned = setOf<String>()

        @SuppressLint("NotifyDataSetChanged")
        fun submit(list: List<Note>, pins: Set<String>) {
            items = list
            pinned = pins
            notifyDataSetChanged()
        }

        override fun getItemCount() = items.size

        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int) =
            Holder(ItemNoteBinding.inflate(LayoutInflater.from(parent.context), parent, false))

        override fun onBindViewHolder(holder: Holder, position: Int) = holder.bind(items[position])

        inner class Holder(val b: ItemNoteBinding) : RecyclerView.ViewHolder(b.root) {
            fun bind(note: Note) {
                val text = getProperTextColor()
                val size = getTextSize()
                b.noteItem.backgroundTintList = ColorStateList.valueOf(getBottomNavigationBackgroundColor())
                b.noteTitle.text = note.title
                b.noteTitle.setTextColor(text)
                b.noteTitle.setTextSize(TypedValue.COMPLEX_UNIT_PX, size)
                b.notePreview.text = note.preview
                b.notePreview.setTextColor(text)
                b.notePreview.setTextSize(TypedValue.COMPLEX_UNIT_PX, size * 0.85f)
                b.notePreview.beVisibleIf(note.preview.isNotEmpty())
                val when_ = DateUtils.getRelativeTimeSpanString(note.modified, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS)
                val meta = listOfNotNull(note.folder.ifEmpty { null }, when_.toString(), note.tags.take(3).joinToString(" ") { "#$it" }.ifEmpty { null })
                b.noteMeta.text = meta.joinToString(" · ")
                b.noteMeta.setTextColor(text)
                b.noteMeta.setTextSize(TypedValue.COMPLEX_UNIT_PX, size * 0.72f)
                val isPinned = note.path in pinned
                b.notePin.beVisibleIf(isPinned)
                b.notePin.imageTintList = ColorStateList.valueOf(getProperPrimaryColor())
                b.noteItem.contentDescription = listOfNotNull(
                    note.title,
                    if (isPinned) getString(R.string.notes_pinned_one) else null,
                    note.preview.ifEmpty { null },
                    meta.joinToString(", "),
                ).joinToString(". ")
                b.noteItem.setOnClickListener { openEditor(note.path) }
            }
        }
    }

    companion object {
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
