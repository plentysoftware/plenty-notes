package org.plentysoftware.notes

import android.content.Context
import java.text.DateFormat
import java.util.Date

/**
 * Templates for new notes: ordinary .md files in ".templates" in the notes folder, so they go wherever the notes
 * go (a synced folder, a backup, Plenty Connect). A template's name is the new note's title; {{date}}, {{time}}
 * and {{weekday}} in the name or the text are filled in when it's used. A template's photos and files are copied
 * into each note made from it.
 */
object NoteTemplates {
    const val DIR = ".templates"
    private const val STARTED = "templates_started"

    class Template(val name: String, val path: String) {
        /** The name as people read it: "Journal {{date}}" shows as "Journal (date)". */
        val shown: String get() = name.replace(Regex("\\{\\{\\s*(\\w+)\\s*\\}\\}")) { "(" + it.groupValues[1].lowercase() + ")" }
    }

    fun isTemplate(path: String) = path.startsWith("$DIR/")

    fun list(store: NoteStore): List<Template> =
        store.list(DIR).filter { NoteStore.isNote(it.name) }.map { Template(it.name.removeSuffix(".md").removeSuffix(".txt"), "$DIR/${it.name}") }
            .sortedBy { it.name.lowercase() }

    /** The first time templates are looked at: a few to start with (deleting them all doesn't bring them back). */
    fun starters(context: Context, store: NoteStore) {
        val prefs = context.getSharedPreferences("plenty_notes", Context.MODE_PRIVATE)
        if (prefs.getBoolean(STARTED, false)) return
        if (list(store).isEmpty()) {
            listOf(
                R.string.tpl_shopping_name to R.string.tpl_shopping,
                R.string.tpl_meeting_name to R.string.tpl_meeting,
                R.string.tpl_journal_name to R.string.tpl_journal,
                R.string.tpl_todo_name to R.string.tpl_todo,
                R.string.tpl_recipe_name to R.string.tpl_recipe,
            ).forEach { (name, text) ->
                try {
                    store.write("$DIR/" + NoteStore.fileName(context.getString(name)), context.getString(text))
                } catch (_: Exception) {
                }
            }
        }
        prefs.edit().putBoolean(STARTED, true).apply()
    }

    /** Saves [text] as the template [name] (a new name if it's taken). Returns its path. */
    fun save(store: NoteStore, name: String, text: String): String {
        val path = store.unique("$DIR/" + NoteStore.fileName(name))
        store.write(path, text)
        return path
    }

    /** {{date}}, {{time}}, {{weekday}} filled in. */
    fun fill(context: Context, text: String, now: Date = Date()): String {
        if (!text.contains("{{")) return text
        val region = org.plentysoftware.theme.PlentyRegion
        val date = try {
            java.text.SimpleDateFormat(region.dateChoice(context).ifEmpty { region.deviceDateFormat(context) }, java.util.Locale.getDefault()).format(now)
        } catch (_: Exception) {
            DateFormat.getDateInstance(DateFormat.MEDIUM).format(now)
        }
        val time = java.text.SimpleDateFormat(if (region.use24Hour(context)) "HH:mm" else "h:mm a", java.util.Locale.getDefault()).format(now)
        val weekday = java.text.SimpleDateFormat("EEEE", java.util.Locale.getDefault()).format(now)
        return fillWith(text, date, time, weekday)
    }

    fun fillWith(text: String, date: String, time: String, weekday: String): String = text
        .replace(Regex("\\{\\{\\s*date\\s*\\}\\}", RegexOption.IGNORE_CASE), date)
        .replace(Regex("\\{\\{\\s*time\\s*\\}\\}", RegexOption.IGNORE_CASE), time)
        .replace(Regex("\\{\\{\\s*weekday\\s*\\}\\}", RegexOption.IGNORE_CASE), weekday)

    /** The title a note made from [template] starts with: its name, filled in (dates in a file name use "-", not "/"). */
    fun title(context: Context, template: Template): String = fill(context, template.name).replace('/', '-')

    /** A note's text from a template, with the template's files copied into [notePath]'s folder. */
    fun use(context: Context, store: NoteStore, template: Template, notePath: String): String {
        var text = fill(context, store.read(template.path))
        for (name in NoteFiles.linked(text)) {
            val bytes = store.readBytes(NoteFiles.pathOf(template.path, name)) ?: continue
            val added = NoteFiles.save(store, notePath, name, bytes, null)
            if (added.name != name) text = text.replace("${NoteFiles.DIR}/$name", "${NoteFiles.DIR}/${added.name}")
        }
        return text
    }
}
