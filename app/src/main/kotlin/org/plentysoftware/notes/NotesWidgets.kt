package org.plentysoftware.notes

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.service.quicksettings.TileService
import android.widget.RemoteViews
import android.widget.RemoteViewsService
import org.fossify.commons.extensions.baseConfig
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.list

/**
 * Home screen widgets and the Quick Settings tile:
 *  - New note: one tap to a new note.
 *  - A note: one note you pick, its title and first lines; tap to open it.
 *  - Pinned notes: your pinned notes in a list, and + for a new one.
 *  - The New note tile in Quick Settings.
 *
 * With App lock on, widgets show titles only (never what's in a note), and a locked note only ever shows its title.
 */
object NotesWidgets {
    const val ACTION_NEW = "org.plentysoftware.notes.NEW_NOTE"
    const val EXTRA_OPEN = "plenty_open_note"
    private const val PREFS = "plenty_notes_widgets"

    private fun prefs(c: Context) = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
    fun noteOf(c: Context, id: Int): String? = prefs(c).getString("w$id", null)
    fun setNote(c: Context, id: Int, path: String) = prefs(c).edit().putString("w$id", path).apply()
    fun forget(c: Context, id: Int) = prefs(c).edit().remove("w$id").apply()

    /** Opens the notes list, then a new note (or [path]): Back goes to the list. */
    fun openIntent(c: Context, path: String?): PendingIntent {
        val i = Intent(c, NotesActivity::class.java).apply {
            if (path == null) action = ACTION_NEW else {
                action = Intent.ACTION_VIEW
                putExtra(EXTRA_OPEN, path)
                // a different PendingIntent for each note
                data = Uri.parse("plentynote://open/" + Uri.encode(path))
            }
            flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        return PendingIntent.getActivity(c, path?.hashCode() ?: 0, i, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
    }

    /** Every widget drawn again (a note changed, was pinned or deleted). Safe from any thread. */
    fun refresh(context: Context) {
        val c = context.applicationContext
        try {
            val m = AppWidgetManager.getInstance(c) ?: return
            val notes = m.getAppWidgetIds(ComponentName(c, NoteWidget::class.java))
            if (notes.isNotEmpty()) NoteWidget.draw(c, m, notes)
            val pinned = m.getAppWidgetIds(ComponentName(c, PinnedWidget::class.java))
            if (pinned.isNotEmpty()) {
                PinnedWidget.draw(c, m, pinned)
                @Suppress("DEPRECATION")
                m.notifyAppWidgetViewDataChanged(pinned, R.id.widget_list)
            }
            val news = m.getAppWidgetIds(ComponentName(c, NewNoteWidget::class.java))
            if (news.isNotEmpty()) NewNoteWidget.draw(c, m, news)
        } catch (_: Exception) {
        }
    }

    /** Titles only: App lock is on (a widget is on the home screen, where anyone can see it). */
    fun titlesOnly(c: Context) = try {
        c.baseConfig.isAppPasswordProtectionOn
    } catch (_: Exception) {
        false
    }

    fun bar(c: Context) = PlentyTheme.barColor(c)

    /**
     * Settings > Make it yours > Widgets: what each widget does, and a button to put it on the home screen (on
     * launchers that let an app do that; otherwise hold the home screen and pick Widgets).
     */
    fun settings(context: Context): List<org.plentysoftware.settings.SettingsSection> {
        val c = context.applicationContext
        fun canPin() = try {
            Build.VERSION.SDK_INT >= 26 && AppWidgetManager.getInstance(c).isRequestPinAppWidgetSupported
        } catch (_: Exception) {
            false
        }
        fun add(provider: Class<*>) = org.plentysoftware.settings.SettingsRow.Action(
            c.getString(when (provider) {
                NewNoteWidget::class.java -> R.string.wg_new_name
                NoteWidget::class.java -> R.string.wg_note_name
                else -> R.string.wg_pinned_name
            }),
            c.getString(when (provider) {
                NewNoteWidget::class.java -> R.string.wg_new_description
                NoteWidget::class.java -> R.string.wg_note_description
                else -> R.string.wg_pinned_description
            }),
            value = { c.getString(R.string.wg_add) },
            visible = { canPin() },
        ) {
            try {
                AppWidgetManager.getInstance(c).requestPinAppWidget(ComponentName(c, provider), null, null)
            } catch (_: Exception) {
            }
        }
        return listOf(
            org.plentysoftware.settings.SettingsSection(
                c.getString(R.string.wg_settings_label), listOf(
                    add(NewNoteWidget::class.java),
                    add(NoteWidget::class.java),
                    add(PinnedWidget::class.java),
                    org.plentysoftware.settings.SettingsRow.Note(c.getString(R.string.wg_settings_note)),
                )
            )
        )
    }
    fun onBar(c: Context) = PlentyTheme.onColor(bar(c))
    fun dark(c: Context) = try {
        PlentyTheme.isDark(c)
    } catch (_: Exception) {
        false
    }
    /** The app's colour for headings on a widget, when it's readable there; otherwise the text colour. */
    fun heading(c: Context): Int = PlentyTheme.readableAccent(bar(c), card(c), false)
    fun card(c: Context) = if (dark(c)) 0xFF1E1E22.toInt() else Color.WHITE
    fun text(c: Context) = if (dark(c)) Color.WHITE else 0xFF1B1B1F.toInt()
}

/** New note: one tap. */
class NewNoteWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) = draw(context, manager, ids)

    companion object {
        fun draw(c: Context, m: AppWidgetManager, ids: IntArray) {
            for (id in ids) {
                val v = RemoteViews(c.packageName, R.layout.widget_new_note)
                v.setInt(R.id.widget_bg, "setColorFilter", NotesWidgets.bar(c))
                v.setInt(R.id.widget_new_icon, "setColorFilter", NotesWidgets.onBar(c))
                v.setTextColor(R.id.widget_new_label, NotesWidgets.onBar(c))
                v.setOnClickPendingIntent(R.id.widget_root, NotesWidgets.openIntent(c, null))
                m.updateAppWidget(id, v)
            }
        }
    }
}

/** One note, picked when the widget is added (hold it to pick another). */
class NoteWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) = draw(context, manager, ids)

    override fun onDeleted(context: Context, ids: IntArray) {
        ids.forEach { NotesWidgets.forget(context, it) }
    }

    companion object {
        /** Reads the notes: call from a background thread when you can (a widget update reads only a few). */
        fun draw(c: Context, m: AppWidgetManager, ids: IntArray) {
            run {
                val store = NoteStore(c)
                for (id in ids) {
                    val path = NotesWidgets.noteOf(c, id)
                    val note = path?.let {
                        try {
                            store.note(it)
                        } catch (_: Exception) {
                            null
                        }
                    }
                    val v = RemoteViews(c.packageName, R.layout.widget_note)
                    v.setInt(R.id.widget_bg, "setColorFilter", NotesWidgets.card(c))
                    v.setTextColor(R.id.widget_title, NotesWidgets.heading(c))
                    v.setTextColor(R.id.widget_text, NotesWidgets.text(c))
                    when {
                        note == null -> {
                            v.setTextViewText(R.id.widget_title, c.getString(R.string.app_home_name))
                            v.setTextViewText(R.id.widget_text, c.getString(if (path == null) R.string.wg_pick else R.string.wg_gone))
                            v.setOnClickPendingIntent(R.id.widget_root, PendingIntent.getActivity(c, id, Intent(c, NoteWidgetConfigureActivity::class.java)
                                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id).setData(Uri.parse("plentynote://widget/$id")), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE))
                        }
                        else -> {
                            v.setTextViewText(R.id.widget_title, (if (note.locked) "🔒 " else "") + note.title)
                            v.setTextViewText(R.id.widget_text, when {
                                note.locked -> c.getString(R.string.wg_locked)
                                NotesWidgets.titlesOnly(c) -> c.getString(R.string.wg_private)
                                else -> body(store.read(note.path))
                            })
                            v.setOnClickPendingIntent(R.id.widget_root, NotesWidgets.openIntent(c, note.path))
                        }
                    }
                    m.updateAppWidget(id, v)
                }
            }
        }

        /** The note's text for a widget: marks taken out, the first 30 lines. */
        fun body(text: String): String = NoteExport.plain(text).lines().take(30).joinToString("\n").take(1500)
    }
}

/** Your pinned notes, and + for a new one. */
class PinnedWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        draw(context, manager, ids)
        @Suppress("DEPRECATION")
        manager.notifyAppWidgetViewDataChanged(ids, R.id.widget_list)
    }

    companion object {
        fun draw(c: Context, m: AppWidgetManager, ids: IntArray) {
            for (id in ids) {
                val v = RemoteViews(c.packageName, R.layout.widget_pinned)
                v.setInt(R.id.widget_bg, "setColorFilter", NotesWidgets.card(c))
                v.setTextColor(R.id.widget_title, NotesWidgets.heading(c))
                v.setInt(R.id.widget_add, "setColorFilter", NotesWidgets.heading(c))
                v.setTextColor(R.id.widget_empty, NotesWidgets.text(c))
                @Suppress("DEPRECATION")
                v.setRemoteAdapter(R.id.widget_list, Intent(c, PinnedWidgetService::class.java).apply {
                    putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id)
                    data = Uri.parse(toUri(Intent.URI_INTENT_SCHEME))
                })
                v.setEmptyView(R.id.widget_list, R.id.widget_empty)
                v.setOnClickPendingIntent(R.id.widget_add, NotesWidgets.openIntent(c, null))
                v.setOnClickPendingIntent(R.id.widget_title, PendingIntent.getActivity(c, 1, Intent(c, NotesActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE))
                // each row fills in which note (see the service): mutable, so the row's note can be added
                val open = Intent(c, NotesActivity::class.java).setAction(Intent.ACTION_VIEW).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
                v.setPendingIntentTemplate(R.id.widget_list, PendingIntent.getActivity(c, 2, open,
                    PendingIntent.FLAG_UPDATE_CURRENT or (if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0)))
                m.updateAppWidget(id, v)
            }
        }
    }
}

/** The rows of the Pinned notes widget. */
class PinnedWidgetService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory = Rows(applicationContext)

    private class Rows(private val c: Context) : RemoteViewsFactory {
        private var notes = listOf<Note>()

        override fun onCreate() {}
        override fun onDestroy() {}
        override fun getCount() = notes.size
        override fun getLoadingView(): RemoteViews? = null
        override fun getViewTypeCount() = 1
        override fun getItemId(position: Int) = notes.getOrNull(position)?.path?.hashCode()?.toLong() ?: position.toLong()
        override fun hasStableIds() = true

        override fun onDataSetChanged() {
            notes = try {
                val store = NoteStore(c)
                store.pinned().mapNotNull { store.note(it) }.sortedByDescending { it.modified }
            } catch (_: Exception) {
                emptyList()
            }
        }

        override fun getViewAt(position: Int): RemoteViews {
            val n = notes.getOrNull(position)
            val v = RemoteViews(c.packageName, R.layout.widget_pinned_row)
            if (n == null) return v
            v.setTextViewText(R.id.widget_row_title, (if (n.locked) "🔒 " else "") + n.title)
            v.setTextColor(R.id.widget_row_title, NotesWidgets.text(c))
            v.setTextColor(R.id.widget_row_text, NotesWidgets.text(c))
            val words = when {
                n.locked -> c.getString(R.string.wg_locked)
                NotesWidgets.titlesOnly(c) -> ""
                else -> n.preview
            }
            v.setTextViewText(R.id.widget_row_text, words)
            v.setViewVisibility(R.id.widget_row_text, if (words.isEmpty()) android.view.View.GONE else android.view.View.VISIBLE)
            v.setOnClickFillInIntent(R.id.widget_row, Intent().putExtra(NotesWidgets.EXTRA_OPEN, n.path).setData(Uri.parse("plentynote://open/" + Uri.encode(n.path))))
            return v
        }
    }
}

/** Picks the note for a "A note" widget. */
class NoteWidgetConfigureActivity : NotesBaseActivity() {
    private var id = AppWidgetManager.INVALID_APPWIDGET_ID

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setResult(RESULT_CANCELED)
        id = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        if (id == AppWidgetManager.INVALID_APPWIDGET_ID) return finish()
        val store = NoteStore(this)
        ensureBackgroundThread {
            val notes = try {
                val pinned = store.pinned()
                store.all().sortedWith(compareByDescending<Note> { it.path in pinned }.thenByDescending { it.modified })
            } catch (_: Exception) {
                emptyList()
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (notes.isEmpty()) {
                    PlentyDialogs.show(this, getString(R.string.wg_pick_title), getString(R.string.notes_empty), getString(org.fossify.commons.R.string.ok), { finish() })
                        ?.setOnDismissListener { finish() }
                    return@runOnUiThread
                }
                var picked = false
                PlentyDialogs.list(this, getString(R.string.wg_pick_title), null, notes.map { n ->
                    PlentyListItem(n.title, listOfNotNull(if (n.locked) getString(R.string.nl_locked_short) else null, n.folder.ifEmpty { null }).joinToString("  ·  ").ifEmpty { null },
                        icon = if (n.locked) org.fossify.commons.R.drawable.plenty_ic_lock else null) {
                        picked = true
                        NotesWidgets.setNote(this, id, n.path)
                        ensureBackgroundThread { NoteWidget.draw(applicationContext, AppWidgetManager.getInstance(applicationContext), intArrayOf(id)) }
                        setResult(RESULT_OK, Intent().putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id))
                        finish()
                    }
                })?.setOnDismissListener {
                    // a pick closes the list first, then runs: only a list closed without a pick ends here
                    android.os.Handler(android.os.Looper.getMainLooper()).post { if (!picked && !isFinishing) finish() }
                }
            }
        }
    }
}

/** New note, in Quick Settings. */
class NewNoteTile : TileService() {
    override fun onStartListening() {
        super.onStartListening()
        qsTile?.apply {
            label = getString(R.string.notes_new)
            state = android.service.quicksettings.Tile.STATE_INACTIVE
            updateTile()
        }
    }

    override fun onClick() {
        super.onClick()
        val go = {
            if (Build.VERSION.SDK_INT >= 34) {
                startActivityAndCollapse(NotesWidgets.openIntent(this, null))
            } else {
                @Suppress("DEPRECATION", "StartActivityAndCollapseDeprecated")
                startActivityAndCollapse(Intent(this, NotesActivity::class.java).setAction(NotesWidgets.ACTION_NEW).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            }
        }
        if (isLocked) unlockAndRun { go() } else go()
    }
}
