package org.plentysoftware.notes

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.ColorStateList
import android.graphics.BitmapFactory
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.Editable
import android.text.Spannable
import android.text.TextWatcher
import android.text.style.BackgroundColorSpan
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import io.noties.markwon.AbstractMarkwonPlugin
import io.noties.markwon.LinkResolverDef
import io.noties.markwon.Markwon
import io.noties.markwon.MarkwonConfiguration
import io.noties.markwon.ext.strikethrough.StrikethroughPlugin
import io.noties.markwon.ext.tables.TablePlugin
import io.noties.markwon.ext.tasklist.TaskListPlugin
import io.noties.markwon.image.ImageItem
import io.noties.markwon.image.ImagesPlugin
import io.noties.markwon.image.SchemeHandler
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.dialogs.RadioGroupDialog
import org.fossify.commons.extensions.beGone
import org.fossify.commons.extensions.beVisible
import org.fossify.commons.extensions.beVisibleIf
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
import org.plentysoftware.share.SendOnce
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.ask
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.showPlenty
import java.io.File

/**
 * Writing a note. The title is the file name; the text is plain Markdown with a row of buttons for the
 * common marks (heading, bold, lists, checkboxes, a table, a photo or file). Saves on its own a moment after
 * you stop typing and when you leave. The eye button shows the note formatted, photos and all.
 *
 * Also: notes locked with a password of their own, find in note, details (words, characters...), old versions,
 * export (Markdown, text, PDF) and printing, templates, and notes opened from other apps.
 */
class NoteEditorActivity : NotesBaseActivity() {
    private val binding by viewBinding(ActivityNoteEditorBinding::inflate)
    private val store by lazy { NoteStore(this) }
    private val handler = Handler(Looper.getMainLooper())

    /** The note's current file, or null until it's first saved. */
    @Volatile
    private var path: String? = null
    private var folder = ""
    @Volatile
    private var savedTitle = ""
    @Volatile
    private var savedText = ""
    /** What the file said last time it was read or written (the sealed text, when the note is locked). */
    @Volatile
    private var savedRaw = ""
    private var previewing = false
    /** Deleted (or thrown away before its first save): nothing is saved after that. */
    @Volatile
    private var gone = false
    /** Someone else's note shared with you view only, or a file from another app opened just to read. */
    private var readOnly = false
    /** A file from another app, opened to read (not in your notes until you add it). */
    private var outside = false
    /** The note is locked and its password hasn't been given yet: nothing to show or save. */
    private var waitingForPassword = false
    /** The key of a locked note, once its password was given (or the lock was just made). */
    @Volatile
    private var key: NoteLock.Key? = null
    private val autosave = Runnable { save() }
    private val filesLater = Runnable { showFiles() }

    /**
     * Saving, moving, pinning and deleting happen one after another, never at once: two saves of a new note at the
     * same moment (the autosave, then leaving) would otherwise each make a file, and the note would be there twice.
     */
    private val saver = java.util.concurrent.Executors.newSingleThreadExecutor()
    private var pending: java.util.concurrent.Future<*>? = null

    private var savedInstanceStateWasNull = true
    private val isTemplate get() = path?.let { NoteTemplates.isTemplate(it) } == true || intent.getBooleanExtra(TEMPLATE, false)
    private val isTheirs get() = path?.let { NotesSync.isTheirs(this, it) } == true

    // ------------------------------------------------------------------ pickers

    private var cameraFile: File? = null
    private var waitingExport: NoteExport.Out? = null

    private val takePhoto = registerForActivityResult(ActivityResultContracts.TakePicture()) { ok ->
        val f = cameraFile ?: return@registerForActivityResult
        if (ok && f.length() > 0) addFiles(listOf(FileProvider.getUriForFile(this, "$packageName.provider", f))) { f.delete() } else f.delete()
    }
    private val askCamera = registerForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) startCamera() else toast(R.string.nf_no_camera)
    }
    private val pickPhotos = registerForActivityResult(ActivityResultContracts.PickMultipleVisualMedia(10)) { uris ->
        if (uris.isNotEmpty()) addFiles(uris)
    }
    private val pickFiles = registerForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { uris ->
        if (uris.isNotEmpty()) addFiles(uris)
    }
    private val saveExport = registerForActivityResult(ActivityResultContracts.CreateDocument("*/*")) { uri ->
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
    private val saveFileCopy = registerForActivityResult(ActivityResultContracts.CreateDocument("*/*")) { uri ->
        val out = waitingExport ?: return@registerForActivityResult
        waitingExport = null
        if (uri == null) return@registerForActivityResult
        ensureBackgroundThread {
            try {
                contentResolver.openOutputStream(uri, "wt")!!.use { it.write(out.bytes) }
            } catch (_: Exception) {
            }
        }
    }

    // ------------------------------------------------------------------ Markdown, formatted

    private val markwon by lazy {
        Markwon.builder(this)
            .usePlugin(StrikethroughPlugin.create())
            .usePlugin(TablePlugin.create(this))
            .usePlugin(TaskListPlugin.create(this))
            .usePlugin(ImagesPlugin.create {
                it.addSchemeHandler(NoteImages())
                // pictures from the internet are never fetched: a note (maybe someone else's) can't tell a website
                // when and where it was opened
                it.addSchemeHandler(NoInternetImages())
            })
            .usePlugin(object : AbstractMarkwonPlugin() {
                override fun configureConfiguration(builder: MarkwonConfiguration.Builder) {
                    // a link to one of the note's files opens it; any other link opens as usual
                    builder.linkResolver { view, link ->
                        if (link.startsWith(SCHEME)) openFile(Uri.parse(link).lastPathSegment.orEmpty())
                        else LinkResolverDef().resolve(view, link)
                    }
                }
            })
            .build()
    }

    /** The note's photos in the formatted view, read from its folder (and opened, if the note is locked). */
    private inner class NoteImages : SchemeHandler() {
        override fun handle(raw: String, uri: Uri): ImageItem {
            val name = uri.lastPathSegment.orEmpty()
            val bytes = NoteFiles.read(store, notePathForFiles(), name, key) ?: ByteArray(0)
            return ImageItem.withDecodingNeeded(NoteFiles.mime(name), bytes.inputStream())
        }

        override fun supportedSchemes(): Collection<String> = listOf(SCHEME_NAME)
    }

    /** Pictures from web addresses in a note: shown as nothing, never downloaded. */
    private class NoInternetImages : SchemeHandler() {
        override fun handle(raw: String, uri: Uri): ImageItem = ImageItem.withDecodingNeeded("image/png", ByteArray(0).inputStream())
        override fun supportedSchemes(): Collection<String> = listOf("http", "https")
    }

    // ------------------------------------------------------------------ start

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(binding.root)
        setupEdgeToEdge(padBottomImeAndSystem = listOf(binding.editorHolder))
        path = savedInstanceState?.getString(PATH) ?: intent.getStringExtra(PATH)
        savedInstanceStateWasNull = savedInstanceState == null
        folder = intent.getStringExtra(FOLDER).orEmpty()
        outside = intent.getBooleanExtra(READ_ONLY, false) && savedInstanceState?.getBoolean(ADDED) != true
        binding.editorToolbar.setOnMenuItemClickListener { item ->
            when (item.itemId) {
                R.id.editor_preview_toggle -> setPreview(!previewing)
                R.id.editor_pin -> togglePin()
                R.id.editor_add_to_notes -> addToNotes()
                R.id.editor_find -> showFind()
                R.id.editor_details -> details()
                R.id.editor_history -> history()
                R.id.editor_lock -> lockNote()
                R.id.editor_lock_options -> lockOptions()
                R.id.editor_export -> export()
                R.id.editor_print -> print()
                R.id.editor_send_once -> SendOnce(this, currentTitle(), "# ${currentTitle()}\n\n${currentText()}")
                R.id.editor_share -> share()
                R.id.editor_sharing -> sharing()
                R.id.editor_move -> move()
                R.id.editor_save_template -> saveAsTemplate()
                R.id.editor_delete -> delete()
                else -> return@setOnMenuItemClickListener false
            }
            true
        }
        val watcher = object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: Editable?) {
                if (readOnly || waitingForPassword) return
                handler.removeCallbacks(autosave)
                handler.postDelayed(autosave, AUTOSAVE_AFTER)
                handler.removeCallbacks(filesLater)
                handler.postDelayed(filesLater, 400)
                if (binding.editorTemplates.visibility == View.VISIBLE && (currentText().isNotBlank() || binding.editorTitle.text.isNotBlank())) binding.editorTemplates.beGone()
                if (binding.editorFindBar.visibility == View.VISIBLE) find(keepPlace = true)
            }
        }
        binding.editorTitle.addTextChangedListener(watcher)
        binding.editorText.addTextChangedListener(watcher)
        binding.editorFolder.setOnClickListener { if (!readOnly && !isTemplate) move() }
        buildTools()
        load()
        // photos and files shared from another app: into this new note
        if (savedInstanceState == null) {
            @Suppress("DEPRECATION")
            val shared = intent.getParcelableArrayListExtra<Uri>(FILES)
            if (!shared.isNullOrEmpty()) addFiles(shared)
        }
    }

    override fun onResume() {
        super.onResume()
        setupTopAppBar(binding.editorAppbar, NavigationIcon.Arrow)
        val text = getProperTextColor()
        val size = getTextSize()
        binding.root.setBackgroundColor(getProperBackgroundColor())
        listOf(binding.editorTitle, binding.editorText, binding.editorPreview, binding.editorFolder).forEach { it.setTextColor(text) }
        // hints readable on any background (65%: at least 4.5:1 on the family's light and dark pages)
        binding.editorTitle.setHintTextColor((text and 0x00FFFFFF) or 0xA6000000.toInt())
        binding.editorText.setHintTextColor((text and 0x00FFFFFF) or 0xA6000000.toInt())
        binding.editorText.setTextSize(TypedValue.COMPLEX_UNIT_PX, size)
        binding.editorPreview.setTextSize(TypedValue.COMPLEX_UNIT_PX, size)
        binding.editorTools.setBackgroundColor(getBottomNavigationBackgroundColor())
        // a locked note that was open a while ago (or the phone was locked): its password again
        if (key != null && path != null && NoteLock.remembered(path!!) == null && !waitingForPassword) {
            handler.removeCallbacks(autosave)
            save()
            key = null
            load()
        }
        updateMenu()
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
        outState.putBoolean(ADDED, !outside)
    }

    override fun onDestroy() {
        super.onDestroy()
        saver.shutdown() // what's queued still finishes
        handler.removeCallbacksAndMessages(null)
        // copies of the note's files made for another app to open (unlocked ones too)
        File(cacheDir, OPEN_DIR).deleteRecursively()
    }

    private fun load() {
        val existing = path
        if (existing == null) {
            val text = intent.getStringExtra(TEXT).orEmpty()
            binding.editorTitle.setText(intent.getStringExtra(TITLE).orEmpty())
            binding.editorText.setText(text)
            showFolder()
            if (outside) {
                readOnly = true
                binding.editorTitle.setText(intent.getStringExtra(TITLE).orEmpty())
                makeReadOnly()
                showBanner(getString(R.string.ne_outside_banner))
            } else {
                binding.editorTitle.requestFocus()
                val from = intent.getStringExtra(USE_TEMPLATE)
                when {
                    from != null && savedInstanceStateWasNull -> useTemplate(NoteTemplates.Template(from.substringAfterLast('/').removeSuffix(".md").removeSuffix(".txt"), from))
                    text.isEmpty() && intent.getStringExtra(TITLE).isNullOrEmpty() && !intent.getBooleanExtra(NO_TEMPLATES, false) -> showTemplates()
                }
            }
            handler.removeCallbacks(autosave)
            updateMenu()
            return
        }
        folder = if (NoteTemplates.isTemplate(existing)) "" else existing.substringBeforeLast('/', "")
        ensureBackgroundThread {
            val raw = try {
                store.read(existing)
            } catch (_: Exception) {
                ""
            }
            val viewOnly = NotesSync.viewOnly(this, existing)
            val remembered = NoteLock.remembered(existing)
            val opened = if (NoteLock.isLocked(raw) && remembered != null) {
                try {
                    NoteLock.open(raw, remembered)
                } catch (_: Exception) {
                    null
                }
            } else null
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                savedTitle = existing.substringAfterLast('/').removeSuffix(".md").removeSuffix(".txt")
                savedRaw = raw
                binding.editorTitle.setText(savedTitle)
                showFolder()
                if (viewOnly) {
                    // shared with you view only (a household note): readable, not changeable
                    readOnly = true
                    makeReadOnly()
                    toast(R.string.notes_view_only)
                }
                when {
                    NoteLock.isLocked(raw) && opened == null -> askPassword(raw)
                    else -> {
                        if (opened != null) key = remembered
                        savedText = opened ?: raw
                        showText(savedText)
                    }
                }
                handler.removeCallbacks(autosave)
                updateMenu()
            }
        }
    }

    private fun showText(text: String) {
        waitingForPassword = false
        binding.editorLocked.beGone()
        binding.editorScroll.beVisible()
        binding.editorTools.beVisibleIf(!readOnly)
        binding.editorText.setText(text)
        handler.removeCallbacks(autosave)
        showFiles()
    }

    private fun makeReadOnly() {
        listOf(binding.editorTitle, binding.editorText).forEach { it.keyListener = null; it.isFocusable = false; it.isFocusableInTouchMode = false }
        binding.editorFolder.isEnabled = false
        binding.editorTools.beGone()
    }

    private fun showBanner(words: String) {
        val banner = binding.editorBanner
        banner.removeAllViews()
        banner.addView(PlentyUi.text(this, words, 0.9f), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        banner.addView(button(getString(R.string.ne_add_to_notes)) { addToNotes() })
        banner.background = PlentyUi.rounded(this, PlentyUi.cardColor(this), 0)
        banner.beVisible()
    }

    private fun button(label: String, onClick: () -> Unit) = PlentyUi.text(this, label, 0.95f, color = PlentyTheme.onColor(PlentyTheme.buttonColor(this)), bold = true).apply {
        gravity = Gravity.CENTER
        minHeight = PlentyUi.dp(context, 44)
        setPadding(PlentyUi.dp(context, 16), 0, PlentyUi.dp(context, 16), 0)
        background = PlentyUi.rounded(context, PlentyTheme.buttonColor(context), 22)
        isClickable = true
        isFocusable = true
        setOnClickListener { onClick() }
    }

    private fun showFolder() {
        if (isTemplate) {
            binding.editorFolder.text = getString(R.string.tpl_editing)
            binding.editorFolder.contentDescription = binding.editorFolder.text
            return
        }
        binding.editorFolder.text = getString(R.string.notes_in_folder, folder.ifEmpty { getString(R.string.notes_no_folder) })
        binding.editorFolder.contentDescription = getString(R.string.notes_move_from, binding.editorFolder.text)
    }

    private fun updateMenu() {
        val menu = binding.editorToolbar.menu
        val known = path != null
        val mine = !isTheirs && !readOnly && !isTemplate && !outside
        val locked = key != null || waitingForPassword
        fun show(id: Int, on: Boolean) {
            menu.findItem(id)?.isVisible = on
        }
        show(R.id.editor_preview_toggle, !waitingForPassword)
        show(R.id.editor_pin, !isTemplate && !outside)
        show(R.id.editor_add_to_notes, outside)
        show(R.id.editor_find, !waitingForPassword)
        show(R.id.editor_details, !waitingForPassword)
        show(R.id.editor_history, known && !isTemplate && !outside)
        show(R.id.editor_lock, mine && !locked)
        show(R.id.editor_lock_options, mine && key != null)
        show(R.id.editor_export, !waitingForPassword)
        show(R.id.editor_print, !waitingForPassword)
        show(R.id.editor_send_once, !waitingForPassword && !locked)
        show(R.id.editor_share, !waitingForPassword)
        show(R.id.editor_sharing, mine && !NoteShares.isLocal(this, path ?: "") && org.plentysoftware.connect.Connect.client(this).isJoined)
        show(R.id.editor_move, !readOnly && !isTemplate && !outside)
        show(R.id.editor_save_template, !waitingForPassword && !isTemplate && !outside)
        show(R.id.editor_delete, !readOnly && !outside)
        updatePinIcon()
        menu.findItem(R.id.editor_preview_toggle)?.icon?.setTint(PlentyColors.onBar(this))
    }

    private fun currentTitle() = binding.editorTitle.text.toString().trim().ifEmpty {
        currentText().lineSequence().map { it.trim().trimStart('#', ' ') }.firstOrNull { it.isNotEmpty() && !it.startsWith("![") }?.take(60) ?: getString(R.string.notes_untitled)
    }

    private fun currentText() = binding.editorText.text.toString()

    /** Where the note's photos go: next to it (before its first save, in the folder it's going in). */
    private fun notePathForFiles(): String = path ?: (if (isTemplate) "${NoteTemplates.DIR}/" else if (folder.isEmpty()) "" else "$folder/") + NoteStore.fileName(currentTitle())

    // ------------------------------------------------------------------ saving

    /** Saves if anything changed. A new title renames the file. A locked note is sealed again first. */
    private fun save(force: Boolean = false) {
        if (gone || saver.isShutdown || readOnly || waitingForPassword) return
        val text = currentText()
        val title = binding.editorTitle.text.toString().trim()
        val inFolder = folder
        val fallbackTitle = currentTitle()
        val k = key
        val template = isTemplate
        pending = saver.submit {
            if (gone) return@submit
            val current = path
            if (current == null && text.isBlank() && title.isEmpty()) return@submit
            if (!force && current != null && text == savedText && title == savedTitle) return@submit
            // an existing note keeps its file unless its title is changed (an empty title doesn't rename it)
            val dir = if (template) NoteTemplates.DIR else inFolder
            val wanted = if (current != null && title.isEmpty()) current else (if (dir.isEmpty()) "" else "$dir/") + NoteStore.fileName(fallbackTitle)
            try {
                val target = if (current == wanted) current else store.unique(wanted)
                val raw = if (k != null) NoteLock.seal(text, k, getString(R.string.nl_notice)) else text
                if (current != null && text != savedText && !template) NoteHistory.keep(this, current, savedRaw)
                store.write(target, raw)
                if (current != null && current != target) {
                    store.delete(current)
                    store.renamed(current, target)
                }
                if (k != null) NoteLock.remember(target, k)
                org.plentysoftware.connect.ConnectSync.soon(this)
                path = target
                savedText = text
                savedTitle = title
                savedRaw = raw
                NotesWidgets.refresh(this)
                runOnUiThread { if (!isDestroyed) updateMenu() }
            } catch (e: Exception) {
                runOnUiThread { toast(e.message ?: getString(R.string.notes_cant_save)) }
            }
        }
    }

    // ------------------------------------------------------------------ Markdown buttons

    private fun buildTools() {
        val row = binding.editorToolsRow
        val tools = listOf(
            "📎" to R.string.nf_add,
            "H" to R.string.notes_tool_heading,
            "B" to R.string.notes_tool_bold,
            "I" to R.string.notes_tool_italic,
            "S̶" to R.string.notes_tool_strike,
            "•" to R.string.notes_tool_list,
            "☐" to R.string.notes_tool_checkbox,
            "1." to R.string.notes_tool_numbered,
            "▦" to R.string.notes_tool_table,
            "❝" to R.string.notes_tool_quote,
            "</>" to R.string.notes_tool_code,
            "—" to R.string.notes_tool_line,
            "🔗" to R.string.notes_tool_link,
        )
        val pad = PlentyUi.dp(this, 14)
        tools.forEach { (label, description) ->
            row.addView(TextView(this).apply {
                text = label
                gravity = Gravity.CENTER
                minWidth = PlentyUi.dp(context, 52)
                setPadding(pad, 0, pad, 0)
                textSize = 18f
                setTextColor(getProperTextColor())
                contentDescription = getString(description)
                tooltipText = getString(description)
                isClickable = true
                isFocusable = true
                val ripple = TypedValue()
                theme.resolveAttribute(android.R.attr.selectableItemBackground, ripple, true)
                setBackgroundResource(ripple.resourceId)
                setOnClickListener { applyTool(description) }
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.MATCH_PARENT))
        }
    }

    private fun applyTool(tool: Int) {
        if (readOnly || waitingForPassword) return
        if (previewing) setPreview(false)
        val edit = binding.editorText
        val text = edit.text ?: return
        val start = edit.selectionStart.coerceAtLeast(0)
        val end = edit.selectionEnd.coerceAtLeast(start)
        fun wrap(mark: String, endMark: String = mark) {
            text.insert(end, endMark)
            text.insert(start, mark)
            edit.setSelection(if (start == end) start + mark.length else end + mark.length + endMark.length)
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
            R.string.nf_add -> addMenu()
            R.string.notes_tool_bold -> wrap("**")
            R.string.notes_tool_italic -> wrap("_")
            R.string.notes_tool_strike -> wrap("~~")
            R.string.notes_tool_code -> if (text.substring(start, end).contains('\n')) wrap("```\n", "\n```") else wrap("`")
            R.string.notes_tool_heading -> linePrefix("## ")
            R.string.notes_tool_list -> linePrefix("- ")
            R.string.notes_tool_checkbox -> linePrefix("- [ ] ")
            R.string.notes_tool_numbered -> linePrefix("1. ")
            R.string.notes_tool_quote -> linePrefix("> ")
            R.string.notes_tool_line -> insertBlock("---")
            R.string.notes_tool_table -> tableDialog()
            R.string.notes_tool_link -> {
                val label = if (start != end) text.substring(start, end) else getString(R.string.notes_link_text)
                text.replace(start, end, "[$label](https://)")
                edit.setSelection(start + label.length + 3, start + label.length + 11)
            }
        }
    }

    /** [block] on lines of its own where the cursor is, with an empty line before and after. */
    private fun insertBlock(block: String) {
        val edit = binding.editorText
        val text = edit.text ?: return
        val at = edit.selectionEnd.coerceIn(0, text.length)
        val before = if (at == 0) "" else if (text[at - 1] == '\n') (if (at > 1 && text[at - 2] == '\n') "" else "\n") else "\n\n"
        val after = if (at < text.length && text[at] == '\n') "\n" else "\n\n"
        text.insert(at, before + block + after)
        edit.setSelection((at + before.length + block.length + after.length).coerceAtMost(text.length))
    }

    private fun tableDialog() {
        val dp = { v: Int -> PlentyUi.dp(this, v) }
        fun numberField(hint: Int, start: String) = EditText(this).apply {
            this.hint = getString(hint)
            contentDescription = this.hint
            setText(start)
            inputType = android.text.InputType.TYPE_CLASS_NUMBER
            setTextColor(getProperTextColor())
            minHeight = dp(52)
        }
        val cols = numberField(R.string.ne_table_columns, "3")
        val rows = numberField(R.string.ne_table_rows, "3")
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(24), dp(4), dp(24), 0)
            addView(PlentyUi.text(context, getString(R.string.ne_table_columns), 0.85f))
            addView(cols)
            addView(PlentyUi.text(context, getString(R.string.ne_table_rows), 0.85f))
            addView(rows)
        }
        androidx.appcompat.app.AlertDialog.Builder(this).setTitle(R.string.notes_tool_table).setView(box)
            .setPositiveButton(R.string.ne_table_add) { _, _ ->
                val c = cols.text.toString().toIntOrNull()?.coerceIn(1, 8) ?: 3
                val r = rows.text.toString().toIntOrNull()?.coerceIn(1, 30) ?: 3
                insertBlock(table(c, r, getString(R.string.ne_table_heading)))
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }

    // ------------------------------------------------------------------ preview

    private fun setPreview(on: Boolean) {
        if (waitingForPassword) return
        previewing = on
        if (on) {
            hideKeyboard()
            save()
            // the note's files are read from its folder ("plentynote://file/name")
            val shown = currentText().replace(Regex("\\]\\(\\.attachments/([^)\\s]+)\\)")) { m -> "](${SCHEME}${Uri.encode(m.groupValues[1])})" }
            markwon.setMarkdown(binding.editorPreview, shown)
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

    // ------------------------------------------------------------------ templates

    private fun showTemplates() {
        if (isTemplate) return
        ensureBackgroundThread {
            NoteTemplates.starters(this, store)
            val list = try {
                NoteTemplates.list(store)
            } catch (_: Exception) {
                emptyList()
            }
            runOnUiThread {
                if (isDestroyed || currentText().isNotBlank()) return@runOnUiThread
                val row = binding.editorTemplatesRow
                row.removeAllViews()
                row.addView(PlentyUi.text(this, getString(R.string.tpl_start_from), 0.85f).apply {
                    alpha = 0.8f
                    setPadding(0, 0, PlentyUi.dp(context, 8), 0)
                })
                list.forEach { t -> row.addView(chip(t.shown) { useTemplate(t) }) }
                row.addView(chip(getString(R.string.tpl_manage)) { NotesTemplatesDialog.show(this) { showTemplates() } })
                binding.editorTemplates.beVisible()
            }
        }
    }

    private fun chip(label: String, onClick: () -> Unit) = PlentyUi.text(this, label, 0.88f, bold = true).apply {
        gravity = Gravity.CENTER
        minHeight = PlentyUi.dp(context, if (PlentyTheme.bigTouch(context)) 48 else 40)
        setPadding(PlentyUi.dp(context, 14), 0, PlentyUi.dp(context, 14), 0)
        background = PlentyUi.rounded(context, PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.88f), 20)
        isClickable = true
        isFocusable = true
        contentDescription = label
        setOnClickListener { onClick() }
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = PlentyUi.dp(context, 8) }
    }

    private fun useTemplate(t: NoteTemplates.Template) {
        val title = NoteTemplates.title(this, t)
        val forFiles = (if (folder.isEmpty()) "" else "$folder/") + NoteStore.fileName(title)
        ensureBackgroundThread {
            val text = try {
                NoteTemplates.use(this, store, t, forFiles)
            } catch (_: Exception) {
                null
            }
            runOnUiThread {
                if (text == null || isDestroyed) return@runOnUiThread
                // a template named with a date ("Journal {{date}}") gives the title; others leave it for you
                binding.editorTitle.setText(if (t.name.contains("{{")) title else "")
                binding.editorText.setText(text)
                binding.editorText.requestFocus()
                binding.editorText.setSelection(text.length)
                binding.editorTemplates.beGone()
            }
        }
    }

    private fun saveAsTemplate() {
        PlentyDialogs.ask(this, getString(R.string.tpl_save_as), getString(R.string.tpl_name_hint), initial = binding.editorTitle.text.toString().trim(),
            note = getString(R.string.tpl_save_note)) { name ->
            val text = currentText()
            val from = notePathForFiles()
            val k = key
            ensureBackgroundThread {
                val problem = try {
                    val target = store.unique("${NoteTemplates.DIR}/" + NoteStore.fileName(name))
                    var out = text
                    // the note's files go with the template (unlocked: a template isn't locked)
                    for (f in NoteFiles.linked(text)) {
                        val bytes = NoteFiles.read(store, from, f, k) ?: continue
                        val added = NoteFiles.save(store, target, f, bytes, null)
                        if (added.name != f) out = out.replace("${NoteFiles.DIR}/$f", "${NoteFiles.DIR}/${added.name}")
                    }
                    store.write(target, out)
                    org.plentysoftware.connect.ConnectSync.soon(this)
                    null
                } catch (e: Exception) {
                    e.message ?: getString(R.string.notes_cant_save)
                }
                runOnUiThread { toast(problem ?: getString(R.string.tpl_saved, name)) }
            }
        }
    }

    // ------------------------------------------------------------------ photos and files

    private fun addMenu() {
        PlentyDialogs.choose(this, getString(R.string.nf_add), if (key != null) getString(R.string.nf_locked_too) else null, listOf(
            PlentyChoice(getString(R.string.nf_camera)) { camera() },
            PlentyChoice(getString(R.string.nf_photos)) {
                try {
                    pickPhotos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                } catch (_: Exception) {
                    toast(org.fossify.commons.R.string.system_service_disabled)
                }
            },
            PlentyChoice(getString(R.string.nf_file)) {
                try {
                    pickFiles.launch(arrayOf("*/*"))
                } catch (_: Exception) {
                    toast(org.fossify.commons.R.string.system_service_disabled)
                }
            },
        ))
    }

    private fun camera() {
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) startCamera()
        else askCamera.launch(Manifest.permission.CAMERA)
    }

    private fun startCamera() {
        val dir = File(cacheDir, "camera").apply { mkdirs() }
        val f = File(dir, "photo-${System.currentTimeMillis()}.jpg")
        cameraFile = f
        try {
            takePhoto.launch(FileProvider.getUriForFile(this, "$packageName.provider", f))
        } catch (_: Exception) {
            toast(R.string.nf_no_camera_app)
        }
    }

    /** Adds the files to the note, each on a line of its own where the cursor is. */
    private fun addFiles(uris: List<Uri>, done: () -> Unit = {}) {
        val target = notePathForFiles()
        val k = key
        toast(R.string.nf_adding)
        ensureBackgroundThread {
            val added = ArrayList<NoteFiles.Added>()
            var problem: String? = null
            for (u in uris) {
                try {
                    added.add(NoteFiles.add(this, store, target, u, k))
                } catch (e: Exception) {
                    problem = e.message ?: getString(R.string.nf_cant_read)
                }
            }
            done()
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (added.isNotEmpty() && waitingForPassword) {
                    // the note locked itself while the photo was being taken: it's in the note's folder, not the note
                    toast(R.string.nf_locked_meanwhile)
                    return@runOnUiThread
                }
                if (added.isNotEmpty()) {
                    if (previewing) setPreview(false)
                    insertBlock(added.joinToString("\n") { it.markdown })
                    save()
                    showFiles()
                }
                when {
                    problem != null -> toast(problem!!)
                    added.any { it.tooBigToSync } && org.plentysoftware.connect.Connect.client(this).isJoined -> toast(R.string.nf_too_big_to_sync)
                }
            }
        }
    }

    /** Small pictures of the note's photos, made once each. */
    private val thumbCache = java.util.concurrent.ConcurrentHashMap<String, android.graphics.Bitmap>()

    /** The note's photos and files in a row under its title: tap to open, hold for more. */
    private fun showFiles() {
        if (isDestroyed) return
        val names = if (waitingForPassword) emptyList() else NoteFiles.linked(currentText())
        val row = binding.editorFilesRow
        if (names.isEmpty()) {
            row.removeAllViews()
            binding.editorFiles.beGone()
            return
        }
        val target = notePathForFiles()
        val k = key
        ensureBackgroundThread {
            val thumbs = names.map { n ->
                n to if (NoteFiles.isImage(n)) thumbCache[n] ?: try {
                    NoteFiles.read(store, target, n, k)?.let { b ->
                        val o = BitmapFactory.Options().apply { inJustDecodeBounds = true }
                        BitmapFactory.decodeByteArray(b, 0, b.size, o)
                        var s = 1
                        while (o.outWidth / (s * 2) >= 160) s *= 2
                        BitmapFactory.decodeByteArray(b, 0, b.size, BitmapFactory.Options().apply { inSampleSize = s })
                    }?.also { thumbCache[n] = it }
                } catch (_: Exception) {
                    null
                } else null
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                row.removeAllViews()
                thumbs.forEach { (name, bmp) -> row.addView(fileTile(name, bmp)) }
                binding.editorFiles.beVisible()
            }
        }
    }

    private fun fileTile(name: String, bmp: android.graphics.Bitmap?): View {
        val size = PlentyUi.dp(this, 64)
        val tile: View = if (bmp != null) ImageView(this).apply {
            setImageBitmap(bmp)
            scaleType = ImageView.ScaleType.CENTER_CROP
            clipToOutline = true
            background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 12)
        } else PlentyUi.text(this, "📎\n" + name, 0.7f).apply {
            gravity = Gravity.CENTER
            maxLines = 3
            ellipsize = android.text.TextUtils.TruncateAt.END
            setPadding(PlentyUi.dp(context, 4), 0, PlentyUi.dp(context, 4), 0)
            background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 12)
        }
        tile.contentDescription = getString(R.string.nf_tile, name)
        tile.isClickable = true
        tile.isFocusable = true
        tile.setOnClickListener { openFile(name) }
        tile.setOnLongClickListener {
            fileMenu(name)
            true
        }
        tile.layoutParams = LinearLayout.LayoutParams(if (bmp != null) size else size * 3 / 2, size).apply { marginEnd = PlentyUi.dp(this@NoteEditorActivity, 8) }
        return tile
    }

    private fun fileMenu(name: String) {
        PlentyDialogs.choose(this, name, null, listOfNotNull(
            PlentyChoice(getString(R.string.nf_open)) { openFile(name) },
            PlentyChoice(getString(R.string.nf_send)) { sendFile(name) },
            PlentyChoice(getString(R.string.nf_save_copy)) { saveFileCopy(name) },
            if (!readOnly) PlentyChoice(getString(R.string.nf_remove), danger = true) { removeFile(name) } else null,
        ))
    }

    /** A copy of one of the note's files (unlocked) in the app's cache, for another app to open. */
    private fun openedCopy(name: String): File? {
        val bytes = NoteFiles.read(store, notePathForFiles(), name, key) ?: return null
        val dir = File(cacheDir, OPEN_DIR).apply { mkdirs() }
        return File(dir, NoteFiles.safeName(name)).apply { writeBytes(bytes) }
    }

    private fun openFile(name: String) {
        ensureBackgroundThread {
            val f = try {
                openedCopy(name)
            } catch (_: Exception) {
                null
            }
            runOnUiThread {
                if (f == null) return@runOnUiThread toast(R.string.nf_missing)
                val uri = FileProvider.getUriForFile(this, "$packageName.provider", f)
                try {
                    startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(uri, NoteFiles.mime(name)).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION))
                } catch (_: Exception) {
                    toast(R.string.nf_no_app)
                }
            }
        }
    }

    private fun sendFile(name: String) {
        ensureBackgroundThread {
            val f = try {
                openedCopy(name)
            } catch (_: Exception) {
                null
            }
            runOnUiThread {
                if (f == null) return@runOnUiThread toast(R.string.nf_missing)
                val uri = FileProvider.getUriForFile(this, "$packageName.provider", f)
                startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType(NoteFiles.mime(name)).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION), name))
            }
        }
    }

    private fun saveFileCopy(name: String) {
        ensureBackgroundThread {
            val bytes = try {
                NoteFiles.read(store, notePathForFiles(), name, key)
            } catch (_: Exception) {
                null
            }
            runOnUiThread {
                if (bytes == null) return@runOnUiThread toast(R.string.nf_missing)
                waitingExport = NoteExport.Out(name, NoteFiles.mime(name), bytes)
                try {
                    saveFileCopy.launch(name)
                } catch (_: Exception) {
                    toast(org.fossify.commons.R.string.system_service_disabled)
                }
            }
        }
    }

    private fun removeFile(name: String) {
        ConfirmationDialog(this, getString(R.string.nf_remove_confirm, name), 0, R.string.nf_remove, org.fossify.commons.R.string.cancel) {
            val text = binding.editorText.text ?: return@ConfirmationDialog
            // the line (or link) that shows it goes; the file goes too
            val cleaned = text.toString().lines().filterNot { line -> NoteFiles.linked(line) == listOf(name) && line.trim().let { it.startsWith("![") || it.startsWith("[") } && line.trim().endsWith(")") }
                .joinToString("\n").replace(Regex("!?\\[[^\\]]*]\\(\\.attachments/${Regex.escape(name)}\\)"), "")
            binding.editorText.setText(cleaned)
            val target = notePathForFiles()
            saver.execute { NoteFiles.remove(store, target, name) }
            save()
            showFiles()
        }
    }

    // ------------------------------------------------------------------ locked notes

    private fun askPassword(raw: String) {
        waitingForPassword = true
        key = null
        binding.editorScroll.beGone()
        binding.editorPreviewScroll.beGone()
        binding.editorTools.beGone()
        binding.editorFiles.beGone()
        binding.editorText.setText("")
        val box = binding.editorLockedBox
        box.removeAllViews()
        val dp = { v: Int -> PlentyUi.dp(this, v) }
        box.addView(ImageView(this).apply {
            setImageResource(org.fossify.commons.R.drawable.plenty_ic_lock)
            imageTintList = ColorStateList.valueOf(getProperPrimaryColor())
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(dp(56), dp(56)))
        box.addView(PlentyUi.text(this, getString(R.string.nl_locked_title), 1.2f, bold = true).apply {
            gravity = Gravity.CENTER
            setPadding(0, dp(12), 0, dp(4))
        })
        box.addView(PlentyUi.text(this, getString(R.string.nl_locked_body), 0.95f).apply {
            gravity = Gravity.CENTER
            alpha = 0.85f
            setPadding(0, 0, 0, dp(16))
        })
        val field = EditText(this).apply {
            hint = getString(R.string.nl_password)
            contentDescription = hint
            isSingleLine = true
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD
            imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_DONE
            setTextColor(getProperTextColor())
            setHintTextColor((getProperTextColor() and 0x00FFFFFF) or 0xA6000000.toInt())
            minHeight = dp(52)
        }
        box.addView(field, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        val unlock = button(getString(R.string.nl_unlock)) {}
        box.addView(unlock, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(12) })
        box.addView(PlentyUi.text(this, getString(R.string.nl_forgot), 0.8f).apply {
            gravity = Gravity.CENTER
            alpha = 0.75f
            setPadding(0, dp(16), 0, 0)
        })
        fun tryIt() {
            val chars = field.text.toString().toCharArray()
            if (chars.isEmpty()) return
            unlock.isEnabled = false
            unlock.text = getString(R.string.nl_opening)
            ensureBackgroundThread {
                val (k, text) = try {
                    val k = NoteLock.keyFor(raw, chars)
                    k to NoteLock.open(raw, k)
                } catch (_: Exception) {
                    null to null
                } finally {
                    chars.fill(' ')
                }
                runOnUiThread {
                    if (isDestroyed) return@runOnUiThread
                    unlock.isEnabled = true
                    unlock.text = getString(R.string.nl_unlock)
                    if (k == null || text == null) {
                        field.error = getString(R.string.nl_wrong)
                        return@runOnUiThread
                    }
                    field.text?.clear()
                    hideKeyboard()
                    key = k
                    path?.let { NoteLock.remember(it, k) }
                    savedText = text
                    showText(text)
                    updateMenu()
                }
            }
        }
        unlock.setOnClickListener { tryIt() }
        field.setOnEditorActionListener { _, _, _ ->
            tryIt()
            true
        }
        binding.editorLocked.beVisible()
        field.requestFocus()
        updateMenu()
    }

    /** Two password fields (and a warning), for locking a note or changing its password. */
    private fun newPassword(title: Int, then: (CharArray) -> Unit) {
        val dp = { v: Int -> PlentyUi.dp(this, v) }
        fun field(hint: Int) = EditText(this).apply {
            this.hint = getString(hint)
            contentDescription = this.hint
            isSingleLine = true
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD
            setTextColor(getProperTextColor())
            minHeight = dp(52)
        }
        val pass = field(R.string.nl_password)
        val again = field(R.string.nl_password_again)
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(24), dp(4), dp(24), 0)
            addView(PlentyUi.text(context, getString(R.string.nl_lock_body), 0.9f).apply { setPadding(0, 0, 0, dp(8)) })
            addView(pass)
            addView(again)
        }
        val dialog = androidx.appcompat.app.AlertDialog.Builder(this).setTitle(title).setView(box)
            .setPositiveButton(R.string.nl_lock_button, null)
            .setNegativeButton(org.fossify.commons.R.string.cancel) { _, _ -> pass.text?.clear(); again.text?.clear() }
            .showPlenty(this)
        dialog.getButton(androidx.appcompat.app.AlertDialog.BUTTON_POSITIVE)?.setOnClickListener {
            val p = pass.text.toString()
            when {
                p.length < NoteLock.MIN_LENGTH -> pass.error = getString(R.string.nl_too_short, NoteLock.MIN_LENGTH)
                p != again.text.toString() -> again.error = getString(R.string.nl_mismatch)
                else -> {
                    pass.text?.clear()
                    again.text?.clear()
                    dialog.dismiss()
                    then(p.toCharArray())
                }
            }
        }
    }

    private fun lockNote() {
        if (currentText().isBlank() && path == null) return toast(R.string.notes_write_first)
        newPassword(R.string.nl_lock) { chars ->
            toast(R.string.nl_locking)
            relock(chars, R.string.nl_locked_done)
        }
    }

    /** Locks the note with a new password (or locks it for the first time): its text and its files. */
    private fun relock(chars: CharArray, done: Int) {
        val old = key
        val target = notePathForFiles()
        val names = NoteFiles.linked(currentText())
        ensureBackgroundThread {
            val k = try {
                NoteLock.newKey(chars)
            } finally {
                chars.fill(' ')
            }
            // its files, locked with the new key (opened with the old one first, if it was locked)
            for (n in names) {
                try {
                    val bytes = NoteFiles.read(store, target, n, old) ?: continue
                    store.writeBytes(NoteFiles.pathOf(target, n), NoteLock.sealBytes(bytes, k))
                } catch (_: Exception) {
                }
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                key = k
                path?.let { NoteLock.remember(it, k) }
                save(force = true)
                toast(done)
                updateMenu()
            }
        }
    }

    private fun lockOptions() {
        PlentyDialogs.choose(this, getString(R.string.nl_options), getString(R.string.nl_options_body), listOf(
            PlentyChoice(getString(R.string.nl_lock_now)) { lockNow() },
            PlentyChoice(getString(R.string.nl_change)) { newPassword(R.string.nl_change) { relock(it, R.string.nl_changed) } },
            PlentyChoice(getString(R.string.nl_remove), getString(R.string.nl_remove_info), danger = true) { removeLock() },
        ))
    }

    /** Closes the note: its password is asked for again. */
    private fun lockNow() {
        handler.removeCallbacks(autosave)
        save()
        saver.execute {
            path?.let { NoteLock.forget(it) }
            runOnUiThread {
                key = null
                if (previewing) setPreview(false)
                load()
            }
        }
    }

    private fun removeLock() {
        val old = key ?: return
        val target = notePathForFiles()
        val names = NoteFiles.linked(currentText())
        ensureBackgroundThread {
            for (n in names) {
                try {
                    val bytes = NoteFiles.read(store, target, n, old) ?: continue
                    store.writeBytes(NoteFiles.pathOf(target, n), bytes)
                } catch (_: Exception) {
                }
            }
            runOnUiThread {
                key = null
                path?.let { NoteLock.forget(it) }
                save(force = true)
                toast(R.string.nl_removed)
                updateMenu()
            }
        }
    }

    // ------------------------------------------------------------------ find in note

    private var findField: EditText? = null
    private var findCount: TextView? = null
    private var matches = listOf<Int>()
    private var current = -1

    private fun showFind() {
        if (previewing) setPreview(false)
        val bar = binding.editorFindBar
        if (bar.childCount == 0) {
            val on = getProperTextColor()
            val field = EditText(this).apply {
                hint = getString(R.string.ne_find_hint)
                contentDescription = hint
                isSingleLine = true
                setTextColor(on)
                setHintTextColor((on and 0x00FFFFFF) or 0xA6000000.toInt())
                imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH
                addTextChangedListener(object : TextWatcher {
                    override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
                    override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
                    override fun afterTextChanged(s: Editable?) = find(keepPlace = false)
                })
                setOnEditorActionListener { _, _, _ ->
                    step(1)
                    true
                }
            }
            val count = PlentyUi.text(this, "", 0.85f).apply { alpha = 0.8f; setPadding(PlentyUi.dp(context, 8), 0, PlentyUi.dp(context, 4), 0) }
            bar.addView(field, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            bar.addView(count)
            bar.addView(PlentyUi.iconButton(this, org.fossify.commons.R.drawable.ic_chevron_up_vector, getString(R.string.ne_find_previous), on) { step(-1) })
            bar.addView(PlentyUi.iconButton(this, org.fossify.commons.R.drawable.ic_chevron_down_vector, getString(R.string.ne_find_next), on) { step(1) })
            bar.addView(PlentyUi.iconButton(this, org.fossify.commons.R.drawable.ic_cross_vector, getString(R.string.ne_find_close), on) { closeFind() })
            bar.background = PlentyUi.rounded(this, PlentyUi.cardColor(this), 0)
            findField = field
            findCount = count
        }
        bar.beVisible()
        findField?.requestFocus()
        (getSystemService(INPUT_METHOD_SERVICE) as? android.view.inputmethod.InputMethodManager)?.showSoftInput(findField, 0)
    }

    private fun closeFind() {
        binding.editorFindBar.beGone()
        clearHighlights()
        findField?.setText("")
        hideKeyboard()
    }

    private fun clearHighlights() {
        val text = binding.editorText.text ?: return
        text.getSpans(0, text.length, FindSpan::class.java).forEach { text.removeSpan(it) }
    }

    private class FindSpan(color: Int) : BackgroundColorSpan(color)

    private fun find(keepPlace: Boolean) {
        clearHighlights()
        val q = findField?.text?.toString().orEmpty()
        val text = binding.editorText.text ?: return
        if (q.isEmpty()) {
            matches = emptyList()
            findCount?.text = ""
            return
        }
        val lower = text.toString().lowercase()
        val ql = q.lowercase()
        val found = ArrayList<Int>()
        var i = lower.indexOf(ql)
        while (i >= 0 && found.size < 2000) {
            found.add(i)
            i = lower.indexOf(ql, i + ql.length)
        }
        matches = found
        val colour = (getProperPrimaryColor() and 0x00FFFFFF) or 0x66000000
        found.forEach { text.setSpan(FindSpan(colour), it, it + ql.length, Spannable.SPAN_EXCLUSIVE_EXCLUSIVE) }
        current = if (found.isEmpty()) -1 else if (keepPlace && current in found.indices) current else 0
        showMatch()
    }

    private fun step(by: Int) {
        if (matches.isEmpty()) return
        current = (current + by + matches.size) % matches.size
        showMatch()
    }

    private fun showMatch() {
        val q = findField?.text?.toString().orEmpty()
        findCount?.text = if (matches.isEmpty()) getString(R.string.ne_find_none) else getString(R.string.ne_find_count, current + 1, matches.size)
        findCount?.contentDescription = findCount?.text
        if (current < 0) return
        val at = matches[current]
        // the match picked, and scrolled to
        binding.editorText.setSelection(at, at + q.length)
        binding.editorText.post {
            val layout = binding.editorText.layout ?: return@post
            val y = layout.getLineTop(layout.getLineForOffset(at)) + binding.editorText.paddingTop
            binding.editorScroll.smoothScrollTo(0, (y - binding.editorScroll.height / 3).coerceAtLeast(0))
        }
    }

    // ------------------------------------------------------------------ details

    private fun details() {
        val text = currentText()
        val p = path
        ensureBackgroundThread {
            val note = p?.let { store.note(it) }
            val words = NoteStore.words(text)
            val chars = text.length
            val noSpaces = text.count { !it.isWhitespace() }
            val lines = if (text.isEmpty()) 0 else text.lines().size
            val minutes = maxOf(1, (words + 199) / 200)
            val files = NoteFiles.linked(text)
            val size = p?.let { store.size(it) } ?: text.toByteArray().size.toLong()
            val (ticked, boxes) = NoteStore.boxes(text)
            val fmt = java.text.DateFormat.getDateTimeInstance(java.text.DateFormat.MEDIUM, java.text.DateFormat.SHORT)
            val rows = listOfNotNull(
                getString(R.string.nd_words) to "%,d".format(words),
                getString(R.string.nd_characters) to "%,d".format(chars),
                getString(R.string.nd_no_spaces) to "%,d".format(noSpaces),
                getString(R.string.nd_lines) to "%,d".format(lines),
                getString(R.string.nd_reading) to resources.getQuantityString(R.plurals.nd_minutes, minutes, minutes),
                if (boxes > 0) getString(R.string.nd_boxes) to getString(R.string.nt_boxes, ticked, boxes) else null,
                if (files.isNotEmpty()) getString(R.string.nd_files) to files.size.toString() else null,
                getString(R.string.nd_size) to android.text.format.Formatter.formatShortFileSize(this, size),
                if (note != null) getString(R.string.nd_made) to fmt.format(java.util.Date(note.created)) else null,
                if (note != null) getString(R.string.nd_changed) to fmt.format(java.util.Date(note.modified)) else null,
                if (!isTemplate) getString(R.string.nd_folder) to folder.ifEmpty { getString(R.string.notes_no_folder) } else null,
                if (p != null && !isTemplate) getString(R.string.nd_kept) to kept(p) else null,
                if (key != null || waitingForPassword) getString(R.string.nd_lock) to getString(R.string.nd_locked) else null,
                if (p != null) getString(R.string.nd_file) to p else null,
            )
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                val dp = { v: Int -> PlentyUi.dp(this, v) }
                val list = LinearLayout(this).apply {
                    orientation = LinearLayout.VERTICAL
                    setPadding(dp(24), dp(4), dp(24), dp(4))
                }
                rows.forEach { (k, v) ->
                    list.addView(LinearLayout(this).apply {
                        orientation = LinearLayout.HORIZONTAL
                        setPadding(0, dp(6), 0, dp(6))
                        addView(PlentyUi.text(context, k, 0.9f).apply { alpha = 0.8f }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                        addView(PlentyUi.text(context, v, 0.9f, bold = true).apply { gravity = Gravity.END; textAlignment = View.TEXT_ALIGNMENT_VIEW_END },
                            LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.4f))
                        contentDescription = "$k: $v"
                        isFocusable = true
                    })
                }
                androidx.appcompat.app.AlertDialog.Builder(this).setTitle(R.string.ne_details)
                    .setView(android.widget.ScrollView(this).apply { addView(list) })
                    .setPositiveButton(org.fossify.commons.R.string.ok, null)
                    .showPlenty(this)
            }
        }
    }

    /** Where a note is kept, in words: this phone only, on your account, shared... */
    private fun kept(p: String): String = when {
        NotesSync.ownerOf(this, p) != null -> NotesSync.ownerOf(this, p)!!.let { if (it == NotesSync.HOUSEHOLD) it else getString(R.string.nt_shared_by, it) }
        NoteShares.isLocal(this, p) -> getString(R.string.nt_phone_only)
        !org.plentysoftware.connect.Connect.client(this).isJoined -> getString(R.string.nd_this_phone)
        org.plentysoftware.share.Sharing.isShared(NoteShares.effectiveShare(this, p)) -> org.plentysoftware.share.Sharing.label(this, NoteShares.effectiveShare(this, p))
        else -> getString(R.string.nd_account)
    }

    // ------------------------------------------------------------------ old versions

    private fun history() {
        val p = path ?: return
        save()
        toast(R.string.nh_looking)
        ensureBackgroundThread {
            val local = NoteHistory.onPhone(this, p)
            var problem: String? = null
            val server = try {
                NoteHistory.onServer(this, p)
            } catch (e: Exception) {
                problem = e.message
                emptyList()
            }
            val all = NoteHistory.all(local, server).filter { it.text != savedRaw }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (all.isEmpty()) {
                    PlentyDialogs.show(this, getString(R.string.nh_title), listOfNotNull(getString(R.string.nh_none), problem?.let { getString(R.string.nh_server_problem, it) }).joinToString("\n\n"), getString(org.fossify.commons.R.string.ok), {})
                    return@runOnUiThread
                }
                val fmt = java.text.DateFormat.getDateTimeInstance(java.text.DateFormat.MEDIUM, java.text.DateFormat.SHORT)
                val names = all.map { v ->
                    val who = when {
                        !v.fromServer -> getString(R.string.nh_this_phone)
                        v.by == null -> getString(R.string.nh_this_phone)
                        v.by == "web" -> getString(R.string.nh_web)
                        else -> getString(R.string.nh_other)
                    }
                    fmt.format(java.util.Date(v.at)) + "  ·  " + who
                }.toTypedArray()
                androidx.appcompat.app.AlertDialog.Builder(this).setTitle(R.string.nh_title)
                    .setItems(names) { _, i -> showVersion(all[i], names[i]) }
                    .setNegativeButton(org.fossify.commons.R.string.cancel, null)
                    .showPlenty(this)
            }
        }
    }

    private fun showVersion(v: NoteHistory.Version, label: String) {
        val text = if (NoteLock.isLocked(v.text)) {
            val k = key ?: return toast(R.string.nh_locked_other)
            try {
                NoteLock.open(v.text, k)
            } catch (_: Exception) {
                return toast(R.string.nh_locked_other)
            }
        } else v.text
        val view = TextView(this).apply {
            setPadding(PlentyUi.dp(context, 24), PlentyUi.dp(context, 8), PlentyUi.dp(context, 24), PlentyUi.dp(context, 8))
            setTextColor(getProperTextColor())
            setTextIsSelectable(true)
        }
        markwon.setMarkdown(view, text.replace(Regex("\\]\\(\\.attachments/([^)\\s]+)\\)")) { m -> "](${SCHEME}${Uri.encode(m.groupValues[1])})" })
        val b = androidx.appcompat.app.AlertDialog.Builder(this).setTitle(label)
            .setView(android.widget.ScrollView(this).apply { addView(view) })
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
        if (!readOnly) b.setPositiveButton(R.string.nh_put_back) { _, _ ->
            binding.editorText.setText(text)
            save()
            toast(R.string.nh_put_back_done)
        }
        b.showPlenty(this)
    }

    // ------------------------------------------------------------------ export and print

    private fun export() {
        val formats = listOf(
            NoteExport.Format.MARKDOWN to (R.string.nx_markdown to R.string.nx_markdown_info),
            NoteExport.Format.PDF to (R.string.nx_pdf to R.string.nx_pdf_info),
            NoteExport.Format.TEXT to (R.string.nx_text to R.string.nx_text_info),
        )
        PlentyDialogs.choose(this, getString(R.string.nx_export), if (key != null) getString(R.string.nx_unlocked_warning) else null,
            formats.map { (f, words) -> PlentyChoice(getString(words.first), getString(words.second)) { exportAs(f) } })
    }

    private fun exportAs(format: NoteExport.Format) {
        save()
        val title = currentTitle()
        val text = currentText()
        val from = notePathForFiles()
        val k = key
        ensureBackgroundThread {
            val out = try {
                NoteExport.make(this, format, title, text) { n -> NoteFiles.read(store, from, n, k) }
            } catch (_: Exception) {
                null
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (out == null) return@runOnUiThread toast(R.string.nx_cant_make)
                PlentyDialogs.choose(this, out.name, null, listOf(
                    PlentyChoice(getString(R.string.nx_save_to_folder)) {
                        waitingExport = out
                        try {
                            saveExport.launch(out.name)
                        } catch (_: Exception) {
                            toast(org.fossify.commons.R.string.system_service_disabled)
                        }
                    },
                    PlentyChoice(getString(R.string.nx_send_to_app)) { sendOut(out) },
                ))
            }
        }
    }

    private fun sendOut(out: NoteExport.Out) {
        ensureBackgroundThread {
            val dir = File(cacheDir, OPEN_DIR).apply { mkdirs() }
            val f = File(dir, out.name).apply { writeBytes(out.bytes) }
            runOnUiThread {
                val uri = FileProvider.getUriForFile(this, "$packageName.provider", f)
                startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType(out.mime).putExtra(Intent.EXTRA_STREAM, uri).putExtra(Intent.EXTRA_SUBJECT, currentTitle())
                    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION), out.name))
            }
        }
    }

    private fun print() {
        save()
        val title = currentTitle()
        val text = currentText()
        val from = notePathForFiles()
        val k = key
        toast(R.string.nx_preparing)
        ensureBackgroundThread {
            val f = File(cacheDir, "print-${System.currentTimeMillis()}.pdf")
            val ok = try {
                NoteExport.pdf(this, title, text, { n -> NoteFiles.read(store, from, n, k) }, f)
                true
            } catch (_: Exception) {
                false
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (!ok) return@runOnUiThread toast(R.string.nx_cant_make)
                try {
                    (getSystemService(PRINT_SERVICE) as android.print.PrintManager).print(title, NoteExport.PrintAdapter(title, f), null)
                } catch (_: Exception) {
                    toast(R.string.nx_no_print)
                }
            }
        }
    }

    // ------------------------------------------------------------------ menu actions

    private fun togglePin() {
        save()
        saver.execute {
            val current = path ?: return@execute runOnUiThread { toast(R.string.notes_write_first) }
            val on = current !in store.pinned()
            store.setPinned(current, on)
            NotesWidgets.refresh(this)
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

    /** The note's text to another app (a locked note's too, once it's open: the app says so). */
    private fun share() {
        val go = {
            startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).apply {
                type = "text/plain"
                putExtra(Intent.EXTRA_SUBJECT, currentTitle())
                putExtra(Intent.EXTRA_TEXT, currentText())
            }, currentTitle()))
        }
        if (key != null) PlentyDialogs.show(this, getString(R.string.notes_share_text), getString(R.string.nx_unlocked_warning), getString(R.string.nx_send_anyway), go, getString(org.fossify.commons.R.string.cancel))
        else go()
    }

    /** Where it's kept and who it's shared with (a note in a shared folder goes with its folder). */
    private fun sharing() {
        save()
        saver.execute {
            val p = path ?: return@execute runOnUiThread { toast(R.string.notes_write_first) }
            val inFolder = NoteShares.sharedFolderOf(this, p)
            val k = if (inFolder != null) NoteShares.folderKey(inFolder) else p
            val share = NoteShares.shareOf(this, k)
            val place = NoteShares.place(this, k)
            runOnUiThread {
                if (inFolder != null) toast(getString(R.string.nt_in_shared_folder, inFolder.substringAfterLast('/')))
                org.plentysoftware.share.ShareSheet.show(this, currentTitle(), share, place) { newShare, newPlace ->
                    ensureBackgroundThread {
                        NoteShares.set(this, k, newShare, newPlace)
                        NotesSync.maybeSync(this, force = true)
                        runOnUiThread { if (!isDestroyed) updateMenu() }
                    }
                }
            }
        }
    }

    private fun move() {
        save()
        ensureBackgroundThread {
            val folders = listOf("") + store.folders().filter { NotesSync.canAddTo(this, it) }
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
                        path = target
                        savedRaw = store.read(target)
                        runOnUiThread { if (!isDestroyed) showFiles() }
                    }
                }
            }
        }
    }

    /** A note from another app, read so far: it goes in your notes (top folder) and can be changed like any other. */
    private fun addToNotes() {
        if (!outside) return
        outside = false
        readOnly = false
        binding.editorBanner.beGone()
        listOf(binding.editorTitle, binding.editorText).forEach {
            it.isFocusable = true
            it.isFocusableInTouchMode = true
            it.keyListener = EditText(this).keyListener
        }
        binding.editorText.inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE or android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        binding.editorTitle.inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        binding.editorFolder.isEnabled = true
        binding.editorTools.beVisible()
        save(force = true)
        toast(R.string.ne_added)
        updateMenu()
    }

    private fun delete() {
        handler.removeCallbacks(autosave)
        if (path == null && pending?.isDone != false) {
            // never saved: nothing to delete, and nothing is saved on the way out
            gone = true
            finish()
            return
        }
        val words = if (isTemplate) getString(R.string.tpl_delete_confirm, currentTitle()) else getString(R.string.notes_delete_confirm, currentTitle())
        ConfirmationDialog(this, words, 0, R.string.notes_delete, org.fossify.commons.R.string.cancel) {
            handler.removeCallbacks(autosave)
            gone = true
            val template = isTemplate
            saver.execute {
                // the save under way (if any) has finished first, so this is the note's file
                val current = path
                if (current != null) {
                    if (template) {
                        // a template has no bin: its photos go with it
                        NoteFiles.linked(store.read(current)).forEach { NoteFiles.remove(store, current, it) }
                        store.delete(current)
                    } else store.trash(current)
                    org.plentysoftware.connect.ConnectSync.soon(this)
                    NotesWidgets.refresh(this)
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
        /** A file from another app, opened to read: Add to my notes puts it in. */
        const val READ_ONLY = "read_only"
        /** A new template (made from the templates list). */
        const val TEMPLATE = "template"
        /** Photos and files shared from another app, for a new note (a list of Uris). */
        const val FILES = "files"
        /** A new note from this template (its path). */
        const val USE_TEMPLATE = "use_template"
        /** A new note started where templates don't fit (a widget's quick note): no template row. */
        const val NO_TEMPLATES = "no_templates"
        private const val ADDED = "added"
        private const val AUTOSAVE_AFTER = 1500L
        private const val SCHEME_NAME = "plentynote"
        private const val SCHEME = "$SCHEME_NAME://file/"
        private const val OPEN_DIR = "open"

        /** A Markdown table: a heading row, the line under it, and empty rows. */
        fun table(columns: Int, rows: Int, heading: String): String {
            val head = (1..columns).joinToString(" | ", "| ", " |") { "$heading $it" }
            val line = (1..columns).joinToString(" | ", "| ", " |") { "---" }
            val row = (1..columns).joinToString(" | ", "| ", " |") { "   " }
            return (listOf(head, line) + List(rows) { row }).joinToString("\n")
        }
    }
}

/** Colours for things on the coloured top bar. */
object PlentyColors {
    fun onBar(context: android.content.Context) = org.plentysoftware.theme.PlentyTheme.onColor(org.plentysoftware.theme.PlentyTheme.barColor(context))
}
