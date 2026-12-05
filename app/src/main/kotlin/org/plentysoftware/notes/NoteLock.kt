package org.plentysoftware.notes

import java.nio.ByteBuffer
import java.security.SecureRandom
import java.util.Base64
import java.util.concurrent.ConcurrentHashMap
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.PBEKeySpec
import javax.crypto.spec.SecretKeySpec

/**
 * Locked notes: a note's text (and the photos and files in it) encrypted with a password of its own.
 *
 * The note stays a .md file with the same name, so it still shows in the list, syncs, backs up and can be shared,
 * but what's in it is only a few plain words saying it's locked, then the text sealed with AES-256-GCM. The key
 * comes from the password through PBKDF2-SHA256 (600,000 rounds, the same as every Plenty file lock), with a salt of
 * its own for each note. Nobody without the password can read it: not another app, not Plenty Connect (the server
 * only ever has the sealed text), not us. Someone you share it with needs the password too.
 *
 * Plain Kotlin and Java (no Android), so it's tested on its own.
 */
object NoteLock {
    const val ROUNDS = 600_000
    private const val MIN_ROUNDS = 100_000
    private const val MAX_ROUNDS = 5_000_000
    const val MIN_LENGTH = 6
    private const val AAD = "plenty-notes-lock-v1"
    private val FILE_MAGIC = "PNLOCK1".toByteArray(Charsets.US_ASCII)
    private val random = SecureRandom()
    private val b64 = Base64.getUrlEncoder().withoutPadding()
    private val unb64 = Base64.getUrlDecoder()

    /** The sealed part's line: rounds, salt, iv and sealed text (base64url). */
    private val SEALED = Regex("<!-- plenty-lock v1 (\\d{1,8}) ([A-Za-z0-9_-]{16,64}) ([A-Za-z0-9_-]{16}) ([A-Za-z0-9_-]+) -->")

    /** A key made from a note's password (and its salt). Kept while the note is open, so saving doesn't ask again. */
    class Key internal constructor(val salt: ByteArray, val rounds: Int, internal val spec: SecretKeySpec)

    class WrongPassword : Exception()

    /** Is this note's text locked? */
    fun isLocked(text: String): Boolean = SEALED.containsMatchIn(text)

    /** A new key for locking a note: a fresh salt. Slow on purpose (about a second): call off the main thread. */
    fun newKey(password: CharArray): Key {
        val salt = ByteArray(16).also { random.nextBytes(it) }
        return Key(salt, ROUNDS, derive(password, salt, ROUNDS))
    }

    /** The key that opens [locked], from its password. Throws [WrongPassword]. Slow on purpose: off the main thread. */
    fun keyFor(locked: String, password: CharArray): Key {
        val m = SEALED.find(locked) ?: throw IllegalArgumentException("Not a locked note")
        val rounds = m.groupValues[1].toInt()
        // a note from someone else can't make this phone work for ever
        if (rounds !in MIN_ROUNDS..MAX_ROUNDS) throw WrongPassword()
        val salt = unb64.decode(m.groupValues[2])
        val key = Key(salt, rounds, derive(password, salt, rounds))
        open(locked, key) // throws WrongPassword when it doesn't fit
        return key
    }

    /**
     * The note's text sealed with [key]: a few plain words for anyone opening the file elsewhere, then the sealed
     * text. [notice] is those words (from the app's strings).
     */
    fun seal(text: String, key: Key, notice: String): String {
        val iv = ByteArray(12).also { random.nextBytes(it) }
        val c = Cipher.getInstance("AES/GCM/NoPadding")
        c.init(Cipher.ENCRYPT_MODE, key.spec, GCMParameterSpec(128, iv))
        c.updateAAD(AAD.toByteArray())
        val sealed = c.doFinal(text.toByteArray(Charsets.UTF_8))
        return notice.trim() + "\n\n<!-- plenty-lock v1 ${key.rounds} ${b64.encodeToString(key.salt)} ${b64.encodeToString(iv)} ${b64.encodeToString(sealed)} -->\n"
    }

    /** The note's text, opened with [key]. Throws [WrongPassword] if the key doesn't fit or the note was changed. */
    fun open(locked: String, key: Key): String {
        val m = SEALED.find(locked) ?: throw IllegalArgumentException("Not a locked note")
        if (!unb64.decode(m.groupValues[2]).contentEquals(key.salt)) throw WrongPassword()
        val iv = unb64.decode(m.groupValues[3])
        val sealed = unb64.decode(m.groupValues[4])
        val c = Cipher.getInstance("AES/GCM/NoPadding")
        c.init(Cipher.DECRYPT_MODE, key.spec, GCMParameterSpec(128, iv))
        c.updateAAD(AAD.toByteArray())
        return try {
            String(c.doFinal(sealed), Charsets.UTF_8)
        } catch (_: AEADBadTagException) {
            throw WrongPassword()
        }
    }

    /** A photo or file in a locked note, sealed with the note's key ("PNLOCK1", iv, sealed bytes). */
    fun sealBytes(bytes: ByteArray, key: Key): ByteArray {
        val iv = ByteArray(12).also { random.nextBytes(it) }
        val c = Cipher.getInstance("AES/GCM/NoPadding")
        c.init(Cipher.ENCRYPT_MODE, key.spec, GCMParameterSpec(128, iv))
        c.updateAAD(FILE_MAGIC)
        return ByteBuffer.allocate(FILE_MAGIC.size + 12).put(FILE_MAGIC).put(iv).array() + c.doFinal(bytes)
    }

    fun isSealedBytes(bytes: ByteArray) = bytes.size > FILE_MAGIC.size + 12 + 16 && bytes.copyOfRange(0, FILE_MAGIC.size).contentEquals(FILE_MAGIC)

    fun openBytes(bytes: ByteArray, key: Key): ByteArray {
        if (!isSealedBytes(bytes)) return bytes
        val iv = bytes.copyOfRange(FILE_MAGIC.size, FILE_MAGIC.size + 12)
        val c = Cipher.getInstance("AES/GCM/NoPadding")
        c.init(Cipher.DECRYPT_MODE, key.spec, GCMParameterSpec(128, iv))
        c.updateAAD(FILE_MAGIC)
        return try {
            c.doFinal(bytes, FILE_MAGIC.size + 12, bytes.size - FILE_MAGIC.size - 12)
        } catch (_: AEADBadTagException) {
            throw WrongPassword()
        }
    }

    private fun derive(password: CharArray, salt: ByteArray, rounds: Int): SecretKeySpec {
        val spec = PBEKeySpec(password, salt, rounds, 256)
        try {
            return SecretKeySpec(SecretKeyFactory.getInstance("PBKDF2WithHmacSHA256").generateSecret(spec).encoded, "AES")
        } finally {
            spec.clearPassword()
        }
    }

    // ------------------------------------------------------------------ open notes

    /**
     * Notes unlocked a moment ago, by path, so going from the note to its formatted view, a photo in it or back
     * doesn't ask again. Forgotten [OPEN_FOR] after the last use, when the phone's screen goes off, and when the
     * app's own lock locks. Only in memory: never written anywhere.
     */
    private val unlocked = ConcurrentHashMap<String, Pair<Key, Long>>()
    const val OPEN_FOR = 5 * 60 * 1000L

    fun remember(path: String, key: Key, now: Long = System.currentTimeMillis()) {
        unlocked[path] = key to now
    }

    fun remembered(path: String, now: Long = System.currentTimeMillis()): Key? {
        val (key, at) = unlocked[path] ?: return null
        if (now - at > OPEN_FOR) {
            unlocked.remove(path)
            return null
        }
        unlocked[path] = key to now
        return key
    }

    fun moved(from: String, to: String) {
        unlocked.remove(from)?.let { unlocked[to] = it }
    }

    fun forget(path: String) {
        unlocked.remove(path)
    }

    fun forgetAll() = unlocked.clear()
}
