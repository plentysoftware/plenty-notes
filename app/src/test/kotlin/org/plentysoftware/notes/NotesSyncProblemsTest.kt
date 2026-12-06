package org.plentysoftware.notes

import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.plentysoftware.connect.ConnectProblem
import org.plentysoftware.settings.PlentySettingsRules
import org.plentysoftware.sync.SyncWire

/** 0.20.1: the server's reasons said plainly, notes too big for the other phone, and which settings travel. */
class NotesSyncProblemsTest {
    private fun problem(code: String, message: String? = null) = ConnectProblem("notes", "abc.id", "id", code, message)

    private fun words(list: List<NotesSync.NotKept>) = NotesSync.notKeptWords(list,
        one = { name, why -> "Not synced: “$name”. $why" },
        more = { name, others, why -> "Not synced: “$name” and $others more. $why" },
    )

    @Test
    fun theServersReasonIsSaidInPlainWords() {
        assertNull(words(emptyList()))
        assertEquals(
            "Not synced: “Trip”. " + ConnectProblem.wordsFor(ConnectProblem.TOO_BIG),
            words(listOf(NotesSync.NotKept("Trip", problem(ConnectProblem.TOO_BIG)))),
        )
        // the server's own words win when it gave some
        assertEquals("Not synced: “Trip”. Over the limit.", words(listOf(NotesSync.NotKept("Trip", problem("too-big", "Over the limit.")))))
        // several: the reason most of them share, with one of their names
        assertEquals(
            "Not synced: “B” and 2 more. " + ConnectProblem.wordsFor(ConnectProblem.FULL),
            words(listOf(
                NotesSync.NotKept("A", problem(ConnectProblem.TOO_BIG)),
                NotesSync.NotKept("B", problem(ConnectProblem.FULL)),
                NotesSync.NotKept("C", problem(ConnectProblem.FULL)),
            )),
        )
    }

    @Test
    fun onlyNotesTooBigForOnePageStayOffTheOtherPhone() {
        val small = buildJsonObject { put("kind", "note"); put("path", "Shopping.md"); put("text", "milk") }
        assertFalse(NotesPhoneSync.tooBigToSend(small, 4))
        // 5 MB of plain text fits a page (8 MiB less room for the page itself)
        val fiveMb = "a".repeat(5 * 1024 * 1024)
        assertFalse(NotesPhoneSync.tooBigToSend(buildJsonObject { put("text", fiveMb) }, fiveMb.length))
        // the same size of text that doubles in JSON (new lines become \n) doesn't
        val lines = "\n".repeat(5 * 1024 * 1024)
        assertTrue(NotesPhoneSync.tooBigToSend(buildJsonObject { put("text", lines) }, lines.length))
        // right at the edge
        val edge = "a".repeat(SyncWire.PAGE_BYTES)
        assertTrue(NotesPhoneSync.tooBigToSend(buildJsonObject { put("text", edge) }, edge.length))
    }

    @Test
    fun notesSettingsTravelAndThisPhonesStayHere() {
        // Back up to Plenty Connect goes in settings files and Move now (before 0.20.1 its name, "server", read as a secret)
        assertTrue(PlentySettingsRules.isSecret("server"))
        assertFalse(PlentySettingsRules.isSecret(NotesBackup.TO_CONNECT))
        assertFalse(PlentySettingsRules.isThisPhoneOnly(NotesBackup.TO_CONNECT))
        listOf("sort", "view", "pinned", "daily").forEach {
            assertFalse(it, PlentySettingsRules.isSecret(it) || PlentySettingsRules.isThisPhoneOnly(it))
        }
        // this phone's folders and what happened last stay here by the shared rules; the rest Notes marks itself
        listOf("folder_tree_uri", "last_tidied", "last_backup", "last_problem").forEach {
            assertTrue(it, PlentySettingsRules.isThisPhoneOnly(it))
        }
        val mine = setOf("folder", "tidied", NoteTemplates.STARTED)
        mine.forEach { assertTrue(it, PlentySettingsRules.isThisPhoneOnly(it, mine)) }
    }
}
