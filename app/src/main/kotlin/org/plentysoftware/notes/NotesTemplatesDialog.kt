package org.plentysoftware.notes

import android.app.Activity
import android.content.Intent
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.ask
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.listRows

/**
 * Templates: the list, from the Folders tab, Settings, or Manage on a new note. Tap one to start a note from it,
 * change it, rename it or delete it; New template makes one from scratch (a note's menu has Save as template).
 */
object NotesTemplatesDialog {
    fun show(activity: Activity, changed: () -> Unit = {}) {
        val store = NoteStore(activity)
        ensureBackgroundThread {
            NoteTemplates.starters(activity, store)
            val list = try {
                NoteTemplates.list(store)
            } catch (_: Exception) {
                emptyList()
            }
            activity.runOnUiThread {
                if (activity.isFinishing || activity.isDestroyed) return@runOnUiThread
                var dialog: androidx.appcompat.app.AlertDialog? = null
                val builder = PlentyAlertBuilder(activity).setTitle(R.string.tpl_title)
                if (list.isEmpty()) builder.setMessage(R.string.tpl_none)
                else builder.setView(android.widget.ScrollView(activity).apply {
                    addView(PlentyDialogs.listRows(activity, list.map { t -> PlentyListItem(t.shown, icon = R.drawable.nt_ic_template) { one(activity, t, changed) } }) { item ->
                        dialog?.dismiss()
                        item.onPick()
                    }.apply { setPadding(0, org.plentysoftware.ui.PlentyUi.dp(activity, 4), 0, org.plentysoftware.ui.PlentyUi.dp(activity, 4)) })
                })
                dialog = builder.setPositiveButton(R.string.tpl_new) { _, _ ->
                    activity.startActivity(Intent(activity, NoteEditorActivity::class.java).putExtra(NoteEditorActivity.TEMPLATE, true))
                }
                    .setNegativeButton(R.string.tpl_close, null)
                    .show()
            }
        }
    }

    private fun one(activity: Activity, t: NoteTemplates.Template, changed: () -> Unit) {
        val store = NoteStore(activity)
        PlentyDialogs.choose(activity, t.shown, activity.getString(R.string.tpl_one_info), listOf(
            PlentyChoice(activity.getString(R.string.tpl_use)) {
                activity.startActivity(Intent(activity, NoteEditorActivity::class.java).putExtra(NoteEditorActivity.USE_TEMPLATE, t.path))
            },
            PlentyChoice(activity.getString(R.string.tpl_edit)) {
                activity.startActivity(Intent(activity, NoteEditorActivity::class.java).putExtra(NoteEditorActivity.PATH, t.path))
            },
            PlentyChoice(activity.getString(R.string.tpl_rename)) {
                PlentyDialogs.ask(activity, activity.getString(R.string.tpl_rename), activity.getString(R.string.tpl_name_hint), initial = t.name) { name ->
                    ensureBackgroundThread {
                        try {
                            store.move(t.path, "${NoteTemplates.DIR}/" + NoteStore.fileName(name))
                            NotesSync.soon(activity)
                        } catch (_: Exception) {
                        }
                        activity.runOnUiThread {
                            changed()
                            show(activity, changed)
                        }
                    }
                }
            },
            PlentyChoice(activity.getString(R.string.tpl_delete), danger = true) {
                PlentyDialogs.show(activity, activity.getString(R.string.tpl_delete), activity.getString(R.string.tpl_delete_confirm, t.name), activity.getString(R.string.tpl_delete), {
                    ensureBackgroundThread {
                        val text = store.read(t.path)
                        NoteFiles.linked(text).forEach { NoteFiles.remove(store, t.path, it) }
                        store.delete(t.path)
                        NotesSync.soon(activity)
                        activity.runOnUiThread {
                            activity.toast(R.string.tpl_deleted)
                            changed()
                            show(activity, changed)
                        }
                    }
                }, activity.getString(org.fossify.commons.R.string.cancel))
            },
        ))
    }
}
