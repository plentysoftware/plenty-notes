package org.plentysoftware.notes

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class NotesSyncTest {
    @Test
    fun pathsFromTheServerStayInTheNotesFolder() {
        assertEquals("Recipes/Pasta.md", NotesSync.safePath("Recipes/Pasta.md", note = true))
        assertEquals("Recipes/Pasta.md", NotesSync.safePath("/Recipes//Pasta.md", note = true))
        assertEquals("This is a test.md", NotesSync.safePath("This is a test.md", note = true))
        assertNull(NotesSync.safePath("../outside.md", note = true))
        assertNull(NotesSync.safePath("Recipes/../../x.md", note = true))
        assertNull(NotesSync.safePath(".trash/1 x.md", note = true))
        assertEquals("a b.md", NotesSync.safePath("a\u0000b.md", note = true))
        assertEquals("Meeting 10 30.md", NotesSync.safePath("Meeting 10:30.md", note = true))
        assertNull(NotesSync.safePath("Recipes/Pasta", note = true))
        assertNull(NotesSync.safePath("", note = true))
        assertNull(NotesSync.safePath(null, note = false))
        assertEquals("Recipes/Italian", NotesSync.safePath("Recipes/Italian", note = false))
    }

    @Test
    fun idsFollowThePath() {
        assertEquals(32, NotesSync.idOf("This is a test.md").length)
        assertEquals(NotesSync.idOf("a.md"), NotesSync.idOf("a.md"))
        assertEquals(true, NotesSync.folderIdOf("Recipes").startsWith("f"))
        assertEquals(32, NotesSync.folderIdOf("Recipes").length)
    }
}
