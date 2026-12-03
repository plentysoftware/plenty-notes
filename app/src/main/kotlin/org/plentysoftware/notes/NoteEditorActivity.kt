package org.plentysoftware.notes

import android.content.Intent
import android.content.res.ColorStateList
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.Editable
import android.text.TextWatcher
import android.util.TypedValue
import android.view.Gravity
import android.widget.TextView
import org.plentysoftware.share.SendOnce
import io.noties.markwon.Markwon
import io.noties.markwon.ext.strikethrough.StrikethroughPlugin
import io.noties.markwon.ext.tables.TablePlugin
import io.noties.markwon.ext.tasklist.TaskListPlugin
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.dialogs.RadioGroupDialog
import org.fossify.commons.extensions.beGone
import org.fossify.commons.extensions.beVisible
import org.fossify.commons.extensions.getBottomNavigationBackgroundColor
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.getTextSize
import org.fossify.commons.extensions.hideKeyboard
import org.fossify.commons.extensions.toast
import org.fossify.commons.extensions.viewBinding
import org.fossify.commons.helpers.NavigationIcon
import org.fossify.commons.helpers.ensureBackgroundThread
import org.fossify.commons.models.RadioItem
import org.plentysoftware.notes.databinding.ActivityNoteEditorBinding

/**
 * Writing a note. The title is the file name; the text is plain Markdown with a row of buttons for the
 * common marks (heading, bold, italic, list, checkbox, link). Saves on its own a moment after you stop
 * typing and when you leave. The eye button shows the note formatted.
 */
class NoteEditorActivity : NotesBaseActivity() {
    private val binding by viewBinding(ActivityNoteEditorBinding::inflate)
    private val store by lazy { NoteStore(this) }
    private val handler = Handler(Looper.getMainLooper())
    private val markwon by lazy {
        Markwon.builder(this)
            .usePlugin(StrikethroughPlugin.create())
            .usePlugin(TablePlugin.create(this))
            .usePlugin(TaskListPlugin.create(this))
            .build()
    }

    /** The note's current file, or null until it's first saved. */
    @Volatile
    private var path: String? = null
    private var folder = ""
    @Volatile
    private var savedTitle = ""
    @Volatile
    private var savedText = ""
    private var previewing = false
    /** Deleted (or thrown away before its first save): nothing is saved after that. */
    @Volatile
    private var gone = false
    private val autosave = Runnable { save() }

    /**
     * Saving, moving, pinning and deleting happen one after another, never at once: two saves of a new note at the
     * same moment (the autosave, then leaving) would otherwise each make a file, and the note would be there twice.
     */
    private val saver = java.util.concurrent.Executors.newSingleThreadExecutor()
    private var pending: java.util.concurrent.Future<*>? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(binding.root)
        setupEdgeToEdge(padBottomImeAndSystem = listOf(binding.editorHolder))
        path = savedInstanceState?.getString(PATH) ?: intent.getStringExtra(PATH)
        folder = intent.getStringExtra(FOLDER).orEmpty()
        binding.editorToolbar.setOnMenuItemClickListener { item ->
            when (item.itemId) {
                R.id.editor_preview_toggle -> setPreview(!previewing)
                R.id.editor_pin -> togglePin()
                R.id.editor_send_once -> SendOnce(this, currentTitle(), currentText())
                R.id.editor_share -> share()
                R.id.editor_move -> move()
                R.id.editor_delete -> delete()
                else -> return@setOnMenuItemClickListener false
            }
            true
        }
        val watcher = object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: Editable?) {
                handler.removeCallbacks(autosave)
                handler.postDelayed(autosave, AUTOSAVE_AFTER)
            }
        }
        binding.editorTitle.addTextChangedListener(watcher)
        binding.editorText.addTextChangedListener(watcher)
        binding.editorFolder.setOnClickListener { move() }
        buildTools()
        load()
    }

    override fun onResume() {
        super.onResume()
        setupTopAppBar(binding.editorAppbar, NavigationIcon.Arrow)
        val text = getProperTextColor()
        val size = getTextSize()
        binding.root.setBackgroundColor(getProperBackgroundColor())
        listOf(binding.editorTitle, binding.editorText, binding.editorPreview, binding.editorFolder).forEach { it.setTextColor(text) }
        binding.editorTitle.setHintTextColor(text and 0x80FFFFFF.toInt())
        binding.editorText.setHintTextColor(text and 0x80FFFFFF.toInt())
        binding.editorText.setTextSize(TypedValue.COMPLEX_UNIT_PX, size)
        binding.editorPreview.setTextSize(TypedValue.COMPLEX_UNIT_PX, size)
        binding.editorTools.setBackgroundColor(getBottomNavigationBackgroundColor())
        updatePinIcon()
    }

    override fun onPause() {
        super.onPause()
        handler.removeCallbacks(autosave)
        save()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        // turned sideways just after typing: the save that's under way names the file, so the new screen uses it
        try {
            pending?.get(2, java.util.concurrent.TimeUnit.SECONDS)
        } catch (_: Exception) {
        }
        outState.putString(PATH, path)
    }

    override fun onDestroy() {
        super.onDestroy()
        saver.shutdown() // what's queued still finishes
    }

    private fun load() {
        val existing = path
        if (existing == null) {
            binding.editorTitle.setText(intent.getStringExtra(TITLE).orEmpty())
            binding.editorText.setText(intent.getStringExtra(TEXT).orEmpty())
            showFolder()
            binding.editorTitle.requestFocus()
            return
        }
        folder = existing.substringBeforeLast('/', "")
        ensureBackgroundThread {
            val text = try {
                store.read(existing)
            } catch (_: Exception) {
                ""
            }
            val viewOnly = NotesSync.viewOnly(this, existing)
            runOnUiThread {
                if (viewOnly) {
                    // shared with you view only (a household note): readable, not changeable
                    listOf(binding.editorTitle, binding.editorText).forEach { it.keyListener = null; it.isFocusable = false }
                    binding.editorFolder.isEnabled = false
                    toast(R.string.notes_view_only)
                }
                savedTitle = existing.substringAfterLast('/').removeSuffix(".md")
                savedText = text
                binding.editorTitle.setText(savedTitle)
                binding.editorText.setText(text)
                showFolder()
                handler.removeCallbacks(autosave)
            }
        }
    }

    private fun showFolder() {
        binding.editorFolder.text = getString(R.string.notes_in_folder, folder.ifEmpty { getString(R.string.notes_no_folder) })
        binding.editorFolder.contentDescription = getString(R.string.notes_move_from, binding.editorFolder.text)
    }

    private fun currentTitle() = binding.editorTitle.text.toString().trim().ifEmpty {
        currentText().lineSequence().map { it.trim().trimStart('#', ' ') }.firstOrNull { it.isNotEmpty() }?.take(60) ?: getString(R.string.notes_untitled)
    }

    private fun currentText() = binding.editorText.text.toString()

    /** Saves if anything changed. A new title renames the file. */
    private fun save() {
        if (gone || saver.isShutdown) return
        val text = currentText()
        val title = binding.editorTitle.text.toString().trim()
        val inFolder = folder
        val fallbackTitle = currentTitle()
        pending = saver.submit {
            if (gone) return@submit
            val current = path
            if (current == null && text.isBlank() && title.isEmpty()) return@submit
            if (current != null && text == savedText && title == savedTitle) return@submit
            // an existing note keeps its file unless its title is changed (an empty title doesn't rename it)
            val wanted = if (current != null && title.isEmpty()) current else (if (inFolder.isEmpty()) "" else "$inFolder/") + NoteStore.fileName(fallbackTitle)
            try {
                val target = if (current == wanted) current else store.unique(wanted)
                store.write(target, text)
                org.plentysoftware.connect.ConnectSync.soon(this)
                if (current != null && current != target) {
                    store.delete(current)
                    store.renamed(current, target)
                    if (current in store.pinned()) {
                        store.setPinned(current, false)
                        store.setPinned(target, true)
                    }
                }
                path = target
                savedText = text
                savedTitle = title
            } catch (e: Exception) {
                runOnUiThread { toast(e.message ?: getString(R.string.notes_cant_save)) }
            }
        }
    }

    // ------------------------------------------------------------------ Markdown buttons

    private fun buildTools() {
        val row = binding.editorToolsRow
        val tools = listOf(
            "H" to R.string.notes_tool_heading,
            "B" to R.string.notes_tool_bold,
            "I" to R.string.notes_tool_italic,
            "•" to R.string.notes_tool_list,
            "☐" to R.string.notes_tool_checkbox,
            "1." to R.string.notes_tool_numbered,
            "❝" to R.string.notes_tool_quote,
            "🔗" to R.string.notes_tool_link,
        )
        val pad = (14 * resources.displayMetrics.density).toInt()
        tools.forEach { (label, description) ->
            row.addView(TextView(this).apply {
                text = label
                gravity = Gravity.CENTER
                minWidth = (52 * resources.displayMetrics.density).toInt()
                setPadding(pad, 0, pad, 0)
                textSize = 18f
                setTextColor(getProperTextColor())
                contentDescription = getString(description)
                isClickable = true
                isFocusable = true
                val ripple = TypedValue()
                theme.resolveAttribute(android.R.attr.selectableItemBackground, ripple, true)
                setBackgroundResource(ripple.resourceId)
                setOnClickListener { applyTool(description) }
            }, android.widget.LinearLayout.LayoutParams(android.view.ViewGroup.LayoutParams.WRAP_CONTENT, android.view.ViewGroup.LayoutParams.MATCH_PARENT))
        }
    }

    private fun applyTool(tool: Int) {
        if (previewing) setPreview(false)
        val edit = binding.editorText
        val text = edit.text ?: return
        val start = edit.selectionStart.coerceAtLeast(0)
        val end = edit.selectionEnd.coerceAtLeast(start)
        fun wrap(mark: String) {
            text.insert(end, mark)
            text.insert(start, mark)
            edit.setSelection(if (start == end) start + mark.length else end + mark.length * 2)
        }
        fun linePrefix(prefix: String) {
            val lineStart = text.lastIndexOf('\n', (start - 1).coerceAtLeast(0)).let { if (it < 0 || start == 0) 0 else it + 1 }
            val line = text.substring(lineStart, text.indexOf('\n', lineStart).let { if (it < 0) text.length else it })
            if (line.startsWith(prefix)) {
                text.delete(lineStart, lineStart + prefix.length)
            } else {
                text.insert(lineStart, prefix)
            }
        }
        when (tool) {
            R.string.notes_tool_bold -> wrap("**")
            R.string.notes_tool_italic -> wrap("_")
            R.string.notes_tool_heading -> linePrefix("## ")
            R.string.notes_tool_list -> linePrefix("- ")
            R.string.notes_tool_checkbox -> linePrefix("- [ ] ")
            R.string.notes_tool_numbered -> linePrefix("1. ")
            R.string.notes_tool_quote -> linePrefix("> ")
            R.string.notes_tool_link -> {
                val label = if (start != end) text.substring(start, end) else getString(R.string.notes_link_text)
                text.replace(start, end, "[$label](https://)")
                edit.setSelection(start + label.length + 3, start + label.length + 11)
            }
        }
    }

    // ------------------------------------------------------------------ preview

    private fun setPreview(on: Boolean) {
        previewing = on
        if (on) {
            hideKeyboard()
            save()
            markwon.setMarkdown(binding.editorPreview, currentText())
            binding.editorPreview.setLinkTextColor(getProperPrimaryColor())
            binding.editorScroll.beGone()
            binding.editorPreviewScroll.beVisible()
            binding.editorPreview.setOnClickListener(null)
        } else {
            binding.editorPreviewScroll.beGone()
            binding.editorScroll.beVisible()
        }
        binding.editorToolbar.menu.findItem(R.id.editor_preview_toggle)?.apply {
            setIcon(if (on) org.fossify.commons.R.drawable.ic_edit_vector else R.drawable.ic_eye_vector)
            setTitle(if (on) R.string.notes_edit else R.string.notes_preview)
            icon?.setTint(PlentyColors.onBar(this@NoteEditorActivity))
        }
    }

    // ------------------------------------------------------------------ menu actions

    private fun togglePin() {
        save()
        saver.execute {
            val current = path ?: return@execute runOnUiThread { toast(R.string.notes_write_first) }
            val on = current !in store.pinned()
            store.setPinned(current, on)
            runOnUiThread {
                updatePinIcon()
                toast(if (on) R.string.notes_pinned_one else R.string.notes_unpinned)
            }
        }
    }

    private fun updatePinIcon() {
        val on = path?.let { it in store.pinned() } == true
        binding.editorToolbar.menu.findItem(R.id.editor_pin)?.apply {
            setIcon(if (on) org.fossify.commons.R.drawable.ic_pin_filled_vector else org.fossify.commons.R.drawable.ic_pin_vector)
            setTitle(if (on) R.string.notes_unpin else R.string.notes_pin)
            icon?.setTint(PlentyColors.onBar(this@NoteEditorActivity))
        }
    }

    private fun share() {
        startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_SUBJECT, currentTitle())
            putExtra(Intent.EXTRA_TEXT, currentText())
        }, currentTitle()))
    }

    private fun move() {
        save()
        ensureBackgroundThread {
            val folders = listOf("") + store.folders()
            runOnUiThread {
                val items = ArrayList(folders.mapIndexed { i, f -> RadioItem(i, f.ifEmpty { getString(R.string.notes_no_folder) }) })
                RadioGroupDialog(this, items, folders.indexOf(folder), R.string.notes_move) { picked ->
                    val newFolder = folders[picked as Int]
                    if (newFolder == folder) return@RadioGroupDialog
                    folder = newFolder
                    showFolder()
                    saver.execute {
                        val current = path ?: return@execute
                        val target = store.move(current, (if (newFolder.isEmpty()) "" else "$newFolder/") + current.substringAfterLast('/'))
                        if (current in store.pinned()) {
                            store.setPinned(current, false)
                            store.setPinned(target, true)
                        }
                        path = target
                    }
                }
            }
        }
    }

    private fun delete() {
        handler.removeCallbacks(autosave)
        if (path == null && pending?.isDone != false) {
            // never saved: nothing to delete, and nothing is saved on the way out
            gone = true
            finish()
            return
        }
        ConfirmationDialog(this, getString(R.string.notes_delete_confirm, currentTitle()), 0, R.string.notes_delete, org.fossify.commons.R.string.cancel) {
            handler.removeCallbacks(autosave)
            gone = true
            saver.execute {
                // the save under way (if any) has finished first, so this is the note's file
                val current = path
                if (current != null) {
                    store.trash(current)
                    store.setPinned(current, false)
                    org.plentysoftware.connect.ConnectSync.soon(this)
                }
                runOnUiThread { finish() }
            }
        }
    }

    companion object {
        const val PATH = "path"
        const val FOLDER = "folder"
        const val TEXT = "text"
        const val TITLE = "title"
        private const val AUTOSAVE_AFTER = 1500L
    }
}

/** Colours for things on the coloured top bar. */
object PlentyColors {
    fun onBar(context: android.content.Context) = org.plentysoftware.theme.PlentyTheme.onColor(org.plentysoftware.theme.PlentyTheme.barColor(context))
}
