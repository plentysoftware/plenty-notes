package org.plentysoftware.notes

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class NoteLockTest {
    private val notice = "🔒 Locked in Plenty Notes."

    @Test
    fun aLockedNoteOpensOnlyWithItsPassword() {
        val key = NoteLock.newKey("correct horse".toCharArray())
        val text = "# Bank\nThe PIN is not here.\n- [ ] ring them #money"
        val locked = NoteLock.seal(text, key, notice)
        assertTrue(NoteLock.isLocked(locked))
        assertTrue(locked.startsWith(notice))
        // nothing of what it says is in the file
        assertFalse(locked.contains("PIN"))
        assertFalse(locked.contains("#money"))
        assertEquals(emptyList<String>(), NoteStore.tags(locked))
        assertEquals(text, NoteLock.open(locked, key))
        // the same password, worked out again from the file (a new phone, or someone it's shared with)
        assertEquals(text, NoteLock.open(locked, NoteLock.keyFor(locked, "correct horse".toCharArray())))
        try {
            NoteLock.keyFor(locked, "wrong horse".toCharArray())
            fail("a wrong password opened it")
        } catch (_: NoteLock.WrongPassword) {
        }
    }

    @Test
    fun aChangedLockedNoteIsRefused() {
        val key = NoteLock.newKey("password1".toCharArray())
        val locked = NoteLock.seal("secret", key, notice)
        val sealed = Regex("([A-Za-z0-9_-]+) -->").find(locked)!!.groupValues[1]
        val flipped = sealed.substring(0, 10) + (if (sealed[10] == 'A') 'B' else 'A') + sealed.substring(11)
        try {
            NoteLock.open(locked.replace(sealed, flipped), key)
            fail("a changed note opened")
        } catch (_: NoteLock.WrongPassword) {
        }
    }

    @Test
    fun eachSaveLooksDifferentButOpensTheSame() {
        val key = NoteLock.newKey("password1".toCharArray())
        val a = NoteLock.seal("same", key, notice)
        val b = NoteLock.seal("same", key, notice)
        assertTrue(a != b)
        assertEquals("same", NoteLock.open(b, key))
    }

    @Test
    fun filesInALockedNoteAreLockedToo() {
        val key = NoteLock.newKey("password1".toCharArray())
        val photo = ByteArray(5000) { (it % 251).toByte() }
        val sealed = NoteLock.sealBytes(photo, key)
        assertTrue(NoteLock.isSealedBytes(sealed))
        assertFalse(NoteLock.isSealedBytes(photo))
        assertTrue(photo.contentEquals(NoteLock.openBytes(sealed, key)))
        // a file that isn't locked comes back as it is
        assertTrue(photo.contentEquals(NoteLock.openBytes(photo, key)))
    }

    @Test
    fun aNoteCantMakeThePhoneWorkForEver() {
        val key = NoteLock.newKey("password1".toCharArray())
        val locked = NoteLock.seal("x", key, notice).replace("plenty-lock v1 600000", "plenty-lock v1 99999999")
        try {
            NoteLock.keyFor(locked, "password1".toCharArray())
            fail("took a silly number of rounds")
        } catch (_: NoteLock.WrongPassword) {
        }
    }

    @Test
    fun openNotesAreForgottenAfterAWhile() {
        val key = NoteLock.newKey("password1".toCharArray())
        NoteLock.remember("a.md", key, now = 1000)
        assertTrue(NoteLock.remembered("a.md", now = 1000 + NoteLock.OPEN_FOR - 1) != null)
        NoteLock.moved("a.md", "b.md")
        assertTrue(NoteLock.remembered("a.md", now = 2000) == null)
        assertTrue(NoteLock.remembered("b.md", now = 2000) != null)
        assertTrue(NoteLock.remembered("b.md", now = 2000 + NoteLock.OPEN_FOR + 1) == null)
        NoteLock.remember("c.md", key)
        NoteLock.forgetAll()
        assertTrue(NoteLock.remembered("c.md") == null)
    }
}
