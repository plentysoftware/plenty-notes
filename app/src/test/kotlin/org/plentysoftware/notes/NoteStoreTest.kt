package org.plentysoftware.notes

import org.junit.Assert.assertEquals
import org.junit.Test

class NoteStoreTest {
    @Test
    fun fileNamesAreSafe() {
        assertEquals("Shopping list.md", NoteStore.fileName("Shopping list"))
        assertEquals("a b c.md", NoteStore.fileName("a/b:c"))
        assertEquals("Untitled.md", NoteStore.fileName("   "))
        assertEquals(83, NoteStore.fileName("x".repeat(200)).length)
    }

    @Test
    fun tagsAreFoundButNotHeadings() {
        assertEquals(listOf("work", "ideas"), NoteStore.tags("# Heading\nSome #Work and #ideas here #work"))
        assertEquals(emptyList<String>(), NoteStore.tags("## Not a tag\ncolour#notatag"))
    }

    @Test
    fun previewDropsMarks() {
        assertEquals("Title · Buy milk · ☐ eggs", NoteStore.preview("# Title\n\n- **Buy** milk\n- [ ] eggs"))
    }
}
