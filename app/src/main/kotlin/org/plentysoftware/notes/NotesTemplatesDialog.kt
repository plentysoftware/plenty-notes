package org.plentysoftware.notes

import android.app.Activity
import android.content.Intent
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.ask
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.showPlenty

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
                val builder = androidx.appcompat.app.AlertDialog.Builder(activity).setTitle(R.string.tpl_title)
                if (list.isEmpty()) builder.setMessage(R.string.tpl_none)
                else builder.setItems(list.map { it.shown }.toTypedArray()) { _, i -> one(activity, list[i], changed) }
                builder.setPositiveButton(R.string.tpl_new) { _, _ ->
                    activity.startActivity(Intent(activity, NoteEditorActivity::class.java).putExtra(NoteEditorActivity.TEMPLATE, true))
                }
                    .setNegativeButton(R.string.tpl_close, null)
                    .showPlenty(activity)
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
                            org.plentysoftware.connect.ConnectSync.soon(activity)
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
                ConfirmationDialog(activity, activity.getString(R.string.tpl_delete_confirm, t.name), 0, R.string.tpl_delete, org.fossify.commons.R.string.cancel) {
                    ensureBackgroundThread {
                        val text = store.read(t.path)
                        NoteFiles.linked(text).forEach { NoteFiles.remove(store, t.path, it) }
                        store.delete(t.path)
                        org.plentysoftware.connect.ConnectSync.soon(activity)
                        activity.runOnUiThread {
                            activity.toast(R.string.tpl_deleted)
                            changed()
                            show(activity, changed)
                        }
                    }
                }
            },
        ))
    }
}
