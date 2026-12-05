package org.plentysoftware.notes

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class NoteFeaturesTest {
    @Test
    fun theBinRemembersWhereANoteWas() {
        val name = NoteStore.trashName(1700000000000, "Recipes/Italian/Pasta.md")
        assertEquals("1700000000000 Recipes ⁄ Italian ⁄ Pasta.md", name)
        assertEquals("Recipes/Italian/Pasta.md", NoteStore.trashedPath(name))
        // bins from before 0.9 knew only the name
        assertEquals("Pasta.md", NoteStore.trashedPath("1700000000000 Pasta.md"))
        assertEquals("List.txt", NoteStore.trashedPath(NoteStore.trashName(1, "List.txt")))
        // nothing hidden or outside the notes folder
        assertEquals("x.md", NoteStore.trashedPath("1 .. ⁄ .trash ⁄ x.md"))
        // a path too long for a file name: just the note's own name
        assertEquals("Pasta.md", NoteStore.trashedPath(NoteStore.trashName(1, "a".repeat(250) + "/Pasta.md")))
    }

    @Test
    fun aNotesFilesAreFoundInItsText() {
        val text = "Look ![photo](.attachments/photo-20261206.jpg) and [📎 plan.pdf](.attachments/plan.pdf)\n![again](.attachments/photo-20261206.jpg)\n[web](https://x.org/.attachments/no)"
        // a web address that happens to say .attachments isn't one of the note's files
        assertEquals(listOf("photo-20261206.jpg", "plan.pdf"), NoteFiles.linked(text))
        assertEquals(listOf("x.png"), NoteFiles.linked("![](./.attachments/x.png)"))
        assertEquals("Recipes/.attachments/a.jpg", NoteFiles.pathOf("Recipes/Pasta.md", "a.jpg"))
        assertEquals(".attachments/a.jpg", NoteFiles.pathOf("Pasta.md", "a.jpg"))
        assertEquals("My-holiday-plan.pdf", NoteFiles.safeName("My holiday (plan).pdf"))
        assertEquals("file", NoteFiles.safeName("  ../  "))
        assertEquals("![photo](.attachments/photo.jpg)", NoteFiles.markdown("photo.jpg"))
        assertEquals("[📎 plan.pdf](.attachments/plan.pdf)", NoteFiles.markdown("plan.pdf"))
    }

    @Test
    fun zipEntriesForFilesStayInTheNotesFolder() {
        assertEquals("Recipes/.attachments/a.jpg", NotesData.fileEntry("Recipes/.attachments/a.jpg"))
        assertEquals(".attachments/a.jpg", NotesData.fileEntry(".attachments/a.jpg"))
        assertEquals(".templates/.attachments/a.jpg", NotesData.fileEntry(".templates/.attachments/a.jpg"))
        assertNull(NotesData.fileEntry("../.attachments/a.jpg"))
        assertNull(NotesData.fileEntry(".trash/.attachments/a.jpg"))
        assertNull(NotesData.fileEntry("Recipes/Pasta.md"))
        assertNull(NotesData.fileEntry("Recipes/.attachments/deeper/sh"))
    }

    @Test
    fun plainTextTakesTheMarksOut() {
        val md = "# Shopping\n\n- [ ] **milk**\n- [x] _eggs_\n- bread\n> quoted\nSee [the shop](https://shop.example) and ![pic](.attachments/p.jpg)\n---\n| a | b |\n|---|---|"
        assertEquals("Shopping\n\n☐ milk\n☑ eggs\n• bread\nquoted\nSee the shop (https://shop.example) and [pic]\n———\n| a | b |", NoteExport.plain(md))
    }

    @Test
    fun templatesFillInTheDate() {
        assertEquals("Journal 6/12/2026, Sunday at 9:30", NoteTemplates.fillWith("Journal {{date}}, {{ weekday }} at {{TIME}}", "6/12/2026", "9:30", "Sunday"))
        assertEquals("No braces", NoteTemplates.fillWith("No braces", "d", "t", "w"))
        assertEquals("Journal (date)", NoteTemplates.Template("Journal {{ Date }}", ".templates/x.md").shown)
    }

    @Test
    fun wordsAreCounted() {
        assertEquals(6, NoteStore.words("# Title\nIt's a **bold** move, really."))
        assertEquals(0, NoteStore.words("  \n - "))
    }

    @Test
    fun aLockedNoteShowsNothingInTheList() {
        val key = NoteLock.newKey("password1".toCharArray())
        val n = NoteStore.noteOf("Bank.md", 5, NoteLock.seal("secret #money\n- [ ] x\n![p](.attachments/p.jpg)", key, "Locked"), null)
        assertEquals(true, n.locked)
        assertEquals("", n.preview)
        assertEquals("", n.search)
        assertEquals(emptyList<String>(), n.tags)
        assertEquals(0, n.files)
        val open = NoteStore.noteOf("Shop.md", 5, "Milk #food\n![p](.attachments/p.jpg)", 3)
        assertEquals(1, open.files)
        assertEquals(3, open.created)
        assertEquals(listOf("food"), open.tags)
    }
}
