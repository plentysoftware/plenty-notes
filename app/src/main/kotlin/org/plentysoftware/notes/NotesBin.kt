package org.plentysoftware.notes

import android.app.Activity
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.listRows

/**
 * The recycle bin (".trash" in the notes folder), shown over whichever screen opened it: the notes list, or
 * Settings (which stays where it was). Notes stay 30 days. Tap a note to put it back; Empty bin deletes them all
 * for good (after asking, the family's way).
 */
object NotesBin {
    fun show(activity: Activity, changed: () -> Unit = {}) {
        val store = NoteStore(activity)
        ensureBackgroundThread {
            val items = try {
                store.trashed()
            } catch (_: Exception) {
                emptyList()
            }
            activity.runOnUiThread {
                if (activity.isFinishing || activity.isDestroyed) return@runOnUiThread
                if (items.isEmpty()) {
                    // said in the dialog, so opening it always shows something
                    PlentyDialogs.show(activity, activity.getString(R.string.nt_bin), activity.getString(R.string.nt_bin_empty), activity.getString(org.fossify.commons.R.string.ok), {})
                    return@runOnUiThread
                }
                var dialog: androidx.appcompat.app.AlertDialog? = null
                // its name, then the folder it goes back to and when it was deleted
                val rows = PlentyDialogs.listRows(activity, items.map { (name, at) ->
                    val was = NoteStore.trashedPath(name)
                    PlentyListItem(
                        was.substringAfterLast('/').removeSuffix(".md").removeSuffix(".txt"),
                        listOfNotNull(was.substringBeforeLast('/', "").ifEmpty { null }, org.plentysoftware.ui.PlentyUi.ago(activity, at).toString()).joinToString("  ·  "),
                    ) { putBack(activity, store, name, changed) }
                }) { item ->
                    dialog?.dismiss()
                    item.onPick()
                }
                val dp = { v: Int -> org.plentysoftware.ui.PlentyUi.dp(activity, v) }
                val box = android.widget.LinearLayout(activity).apply {
                    orientation = android.widget.LinearLayout.VERTICAL
                    setPadding(0, dp(4), 0, dp(4))
                    addView(org.plentysoftware.ui.PlentyUi.text(activity, activity.getString(R.string.nt_bin_info, org.plentysoftware.bin.PlentyBin.DAYS), 0.95f).apply {
                        setPadding(dp(24), 0, dp(24), dp(10))
                    })
                    addView(rows)
                }
                dialog = PlentyAlertBuilder(activity).setTitle(R.string.nt_bin)
                    .setView(android.widget.ScrollView(activity).apply { addView(box) })
                    .setPositiveButton(R.string.nt_empty_bin) { _, _ ->
                        org.plentysoftware.bin.PlentyBin.askEmpty(activity) { changed() }
                    }
                    .setNegativeButton(org.fossify.commons.R.string.cancel, null)
                    .show()
            }
        }
    }

    private fun putBack(activity: Activity, store: NoteStore, name: String, changed: () -> Unit) {
        ensureBackgroundThread {
            var back: String? = null
            val problem = try {
                back = store.restore(name)
                null
            } catch (e: Exception) {
                e.message ?: activity.getString(R.string.notes_cant_save)
            }
            NotesSync.soon(activity)
            NotesWidgets.refresh(activity)
            activity.runOnUiThread {
                val folder = back?.substringBeforeLast('/', "").orEmpty()
                activity.toast(problem ?: if (folder.isEmpty()) activity.getString(R.string.nt_restored) else activity.getString(R.string.nt_restored_in, folder))
                changed()
            }
        }
    }
}
