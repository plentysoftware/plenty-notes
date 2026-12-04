package org.plentysoftware.notes

import android.app.Activity
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.ui.showPlenty

/**
 * The recycle bin (".trash" in the notes folder), shown over whichever screen opened it: the notes list, or
 * Settings (which stays where it was). Tap a note to put it back; Empty deletes them all for good.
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
                val builder = androidx.appcompat.app.AlertDialog.Builder(activity).setTitle(R.string.nt_bin)
                if (items.isEmpty()) {
                    // said in the dialog, so opening it always shows something
                    builder.setMessage(R.string.nt_bin_empty).setPositiveButton(org.fossify.commons.R.string.ok, null).showPlenty(activity)
                    return@runOnUiThread
                }
                val names = items.map { it.first.substringAfter(' ').removeSuffix(".md") + "  ·  " + org.plentysoftware.ui.PlentyUi.ago(activity, it.second) }.toTypedArray()
                builder
                    .setItems(names) { _, i ->
                        ensureBackgroundThread {
                            val problem = try {
                                store.restore(items[i].first)
                                null
                            } catch (e: Exception) {
                                e.message ?: activity.getString(R.string.notes_cant_save)
                            }
                            org.plentysoftware.connect.ConnectSync.soon(activity)
                            activity.runOnUiThread {
                                activity.toast(problem ?: activity.getString(R.string.nt_restored))
                                changed()
                            }
                        }
                    }
                    .setPositiveButton(R.string.nt_empty_bin) { _, _ ->
                        ConfirmationDialog(activity, activity.getString(R.string.nt_empty_bin_confirm, items.size), 0, R.string.nt_empty_bin, org.fossify.commons.R.string.cancel) {
                            ensureBackgroundThread {
                                store.emptyTrash()
                                activity.runOnUiThread { changed() }
                            }
                        }
                    }
                    .setNegativeButton(org.fossify.commons.R.string.cancel, null)
                    .showPlenty(activity)
            }
        }
    }
}
