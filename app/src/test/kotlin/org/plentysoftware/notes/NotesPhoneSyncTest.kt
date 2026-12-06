package org.plentysoftware.notes

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class NotesPhoneSyncTest {
    @Test
    fun theSameNoteIsOneNoteOnBothPhones() {
        // two phones name a note by its place in the notes folder: the same id on each, so it's one record
        val a = NotesPhoneSync.syncIdOf(NotesPhoneSync.noteId("Recipes/Pasta.md"))
        val b = NotesPhoneSync.syncIdOf(NotesPhoneSync.noteId("Recipes/Pasta.md"))
        assertEquals(a, b)
        assertNotEquals(a, NotesPhoneSync.syncIdOf(NotesPhoneSync.noteId("Recipes/Pancakes.md")))
        // a folder, a note and a template with the same name are different things
        val folder = NotesPhoneSync.syncIdOf(NotesPhoneSync.folderId("Recipes"))
        assertNotEquals(folder, NotesPhoneSync.syncIdOf(NotesPhoneSync.noteId("Recipes")))
        assertEquals(folder, NotesPhoneSync.syncIdOf(NotesPhoneSync.folderId("Recipes/")))
        assertTrue(NotesPhoneSync.syncIdOf(NotesPhoneSync.templateId(".templates/Journal.md"))!!.startsWith("template."))
        assertNull(NotesPhoneSync.syncIdOf("something else"))
        // ids stay short enough for the sync ledger
        assertTrue(a!!.length <= 40)
    }

    @Test
    fun onlyNamesTheOtherPhoneCanKeepAsTheyAreGo() {
        assertTrue(NotesPhoneSync.sendable(NotesPhoneSync.noteId("Shopping.md")))
        assertTrue(NotesPhoneSync.sendable(NotesPhoneSync.noteId("Work/Meeting notes.md")))
        assertTrue(NotesPhoneSync.sendable(NotesPhoneSync.folderId("Work/2026")))
        assertTrue(NotesPhoneSync.sendable(NotesPhoneSync.templateId(".templates/Journal {{date}}.md")))
        // a name a cloud folder kept but that the other phone would change ("?" becomes a space): left out
        assertFalse(NotesPhoneSync.sendable(NotesPhoneSync.noteId("What?.md")))
        // nothing hidden, nothing outside the notes folder
        assertFalse(NotesPhoneSync.sendable(NotesPhoneSync.noteId(".trash/1 Shopping.md")))
        assertFalse(NotesPhoneSync.sendable(NotesPhoneSync.noteId("../outside.md")))
        assertFalse(NotesPhoneSync.sendable(NotesPhoneSync.templateId("Journal.md")))
        assertFalse(NotesPhoneSync.sendable(NotesPhoneSync.templateId(".templates/a/b.md")))
        assertFalse(NotesPhoneSync.sendable("x/whatever"))
    }

    @Test
    fun aNoteInASharedFolderGoesWithItsFolderForPlentyConnect() {
        // the keys used to decide which phone sends what (no phone needed for the keys themselves)
        assertEquals("n:Shopping.md", NotesHome.noteKey("Shopping.md"))
        assertEquals("f:Recipes/", NotesHome.folderKey("Recipes"))
        assertEquals("f:Recipes/", NotesHome.folderKey("Recipes/"))
        assertEquals("t:.templates/Journal.md", NotesHome.templateKey(".templates/Journal.md"))
    }
}
