// App-private notes and the installation writer number kept in the music player's own files folder.

// What:     `package dev.monochromatic.musicplayer` places these app files beside the cache facade that delegates here.
// Why:      the notes and writer number stay outside the music folder and out of backup and device transfer.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import java.io.File` names an app-private file under the application's files directory.
// Why:      notes and the writer number are plain files behind one synchronized app-folder object.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "java/io";
// ```
import java.io.File

// What:     `import java.io.FileOutputStream` opens one temporary file for writing and syncing.
// Why:      notes and the writer number are replaced through a synced temporary file and atomic move.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FileOutputStream } from "java/io";
// ```
import java.io.FileOutputStream

// What:     `import java.io.IOException` is the ordinary failure of a private file read, write or move.
// Why:      every app-file failure maps to the unexpected-I/O code while still logging its class.
//
// In TS you'd write (pseudocode):
// ```ts
// import { IOException } from "java/io";
// ```
import java.io.IOException

// What:     `import java.nio.file.Files` performs the atomic move of a temporary file over its target.
// Why:      a crash never leaves a half-written note or writer number at the target name.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Files } from "java/nio/file";
// ```
import java.nio.file.Files

// What:     `import java.nio.file.InvalidPathException` signals a path the runtime rejects while building a move.
// Why:      the app-folder catch set includes it as the documented runtime path failure.
//
// In TS you'd write (pseudocode):
// ```ts
// import { InvalidPathException } from "java/nio/file";
// ```
import java.nio.file.InvalidPathException

// What:     `import java.nio.file.StandardCopyOption` selects replace-existing and atomic-move options.
// Why:      a note replacement must never expose an older or partial target.
//
// In TS you'd write (pseudocode):
// ```ts
// import { StandardCopyOption } from "java/nio/file";
// ```
import java.nio.file.StandardCopyOption

// What:     `import java.security.SecureRandom` draws unpredictable nonzero writer numbers.
// Why:      two installations must not pick the same file-name number.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SecureRandom } from "java/security";
// ```
import java.security.SecureRandom

// What:     `import java.util.Random` is the draw source type a test can replace deterministically.
// Why:      the guard that refuses a zero or repeated writer number needs a fake sequence in host tests.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Random } from "java/util";
// ```
import java.util.Random

/** Prefix of one note file name inside the app-private folder. */
private const val NOTE_FILE_PREFIX: String = "note-"

/** Suffix of the temporary note file replaced over the target by an atomic move. */
private const val TEMP_FILE_SUFFIX: String = ".tmp"

/** File name holding this installation's writer number. */
private const val WRITER_NUMBER_FILE_NAME: String = "writer-number"

/** Temporary file name for one writer number replacement. */
private const val WRITER_NUMBER_TEMP_FILE_NAME: String = "writer-number.tmp"

/** Exact character count of the stored hex writer number. */
private const val WRITER_NUMBER_HEX_LENGTH: Int = 16

/** Radix of the stored hex writer number. */
private const val WRITER_NUMBER_HEX_RADIX: Int = 16

/** Zero-based index used when formatting the hex writer number with leading zeroes. */
private const val WRITER_NUMBER_FORMAT_WIDTH: Int = 16

/**
 * App-private note and writer-number files behind one synchronized object.
 *
 * What:
 * `class MusicFolderAppFiles` reads, replaces and deletes notes and the installation writer number under one folder.
 * Why:
 * the cache facade delegates app-folders calls here so private file failures share one catch map and log.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MusicFolderAppFiles {
 *   constructor(private appFolder: File, private random: Random = new SecureRandom()) {}
 *   // methods below
 * }
 * ```
 *
 * @param appFolder app-private folder holding notes and the writer number
 * @param random draw source for writer numbers, replaceable by host tests
 */
internal class MusicFolderAppFiles(
    /** App-private folder holding notes and the writer number. */
    private val appFolder: File,
    /** Draw source for fresh writer numbers. */
    private val random: Random = SecureRandom(),
    /** Where a caught exception is kept for Rust. */
    private val failures: MusicFolderCaughtFailure = MusicFolderCaughtFailure(),
) {
    /**
     * Reads one note from the app's own folder.
     *
     * What:
     * `readNote` refuses an unsafe key, answers empty when the note is absent and returns its bytes otherwise.
     * Why:
     * Rust reads its saved notes by key without treating a missing note as an error.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * readNote(key: string): MusicFolderBytesResult { ... }
     * ```
     *
     * @param key note key using only the safe alphabet
     */
    @Synchronized
    fun readNote(key: String): MusicFolderBytesResult {
        /** Answer carrying either the note bytes or an error code. */
        val result = MusicFolderBytesResult()
        if (!isSafeKey(key)) {
            result.errorCode = MUSIC_FOLDER_ERROR_INVALID_KEY
            return result
        }
        /** Private file holding the requested note. */
        val file = File(appFolder, NOTE_FILE_PREFIX + key)
        if (!file.isFile) {
            return result
        }
        return try {
            result.bytes = file.readBytes()
            result
        } catch (failure: IOException) {
            failures.record(failure)
            logMusicFolderFailure("readNote", MUSIC_FOLDER_ERROR_IO, failure)
            result.errorCode = MUSIC_FOLDER_ERROR_IO
            result
        } catch (failure: SecurityException) {
            failures.record(failure)
            logMusicFolderFailure("readNote", MUSIC_FOLDER_ERROR_IO, failure)
            result.errorCode = MUSIC_FOLDER_ERROR_IO
            result
        }
    }

    /**
     * Replaces one note whole through a temporary file and an atomic move.
     *
     * What:
     * `writeNote` writes a temporary file, then atomically moves it over the note. Nothing is forced to the disk.
     * Why:
     * a reader sees the old note or the complete new one. A power loss can leave it old or empty, which the
     * reader of notes treats as another writer's file or an unread one: a new writer number or a file read
     * again, and nothing measured is lost. The desktop writes its notes the same way.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * writeNote(key: string, bytes: Uint8Array): number { ... }
     * ```
     *
     * @param key note key using only the safe alphabet
     * @param bytes complete note bytes to store
     */
    @Synchronized
    fun writeNote(key: String, bytes: ByteArray): Int {
        if (!isSafeKey(key)) {
            return MUSIC_FOLDER_ERROR_INVALID_KEY
        }
        if (!appFolder.isDirectory && !appFolder.mkdirs()) {
            return MUSIC_FOLDER_ERROR_IO
        }
        /** Final note path inside the app-private folder. */
        val target = File(appFolder, NOTE_FILE_PREFIX + key)
        /** Temporary note path replaced over the final note by one move. */
        val temp = File(appFolder, NOTE_FILE_PREFIX + key + TEMP_FILE_SUFFIX)
        return try {
            FileOutputStream(temp).use { stream ->
                stream.write(bytes)
            }
            Files.move(
                temp.toPath(),
                target.toPath(),
                StandardCopyOption.REPLACE_EXISTING,
                StandardCopyOption.ATOMIC_MOVE,
            )
            MUSIC_FOLDER_ERROR_NONE
        } catch (failure: IOException) {
            failures.record(failure)
            logMusicFolderFailure("writeNote", MUSIC_FOLDER_ERROR_IO, failure)
            temp.delete()
            MUSIC_FOLDER_ERROR_IO
        } catch (failure: SecurityException) {
            failures.record(failure)
            logMusicFolderFailure("writeNote", MUSIC_FOLDER_ERROR_IO, failure)
            temp.delete()
            MUSIC_FOLDER_ERROR_IO
        } catch (failure: InvalidPathException) {
            failures.record(failure)
            logMusicFolderFailure("writeNote", MUSIC_FOLDER_ERROR_IO, failure)
            temp.delete()
            MUSIC_FOLDER_ERROR_IO
        }
    }

    /**
     * Deletes one note, accepting an already absent note.
     *
     * What:
     * `deleteNote` deletes the note file and answers success when it was already absent.
     * Why:
     * Rust deletes notes idempotently after it has taken over their contents.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * deleteNote(key: string): number { ... }
     * ```
     *
     * @param key note key using only the safe alphabet
     */
    @Synchronized
    fun deleteNote(key: String): Int {
        if (!isSafeKey(key)) {
            return MUSIC_FOLDER_ERROR_INVALID_KEY
        }
        /** Private file holding the note to delete. */
        val file = File(appFolder, NOTE_FILE_PREFIX + key)
        return try {
            if (!file.exists()) {
                MUSIC_FOLDER_ERROR_NONE
            } else if (file.delete()) {
                MUSIC_FOLDER_ERROR_NONE
            } else {
                MUSIC_FOLDER_ERROR_IO
            }
        } catch (failure: SecurityException) {
            failures.record(failure)
            logMusicFolderFailure("deleteNote", MUSIC_FOLDER_ERROR_IO, failure)
            MUSIC_FOLDER_ERROR_IO
        }
    }

    /**
     * Returns the writer number this installation holds, making and persisting one when absent.
     *
     * What:
     * `writerNumber` reads the stored number or draws and persists a fresh one.
     * Why:
     * every cache file of this installation carries one stable number in its name.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * writerNumber(): MusicFolderLongResult { ... }
     * ```
     */
    @Synchronized
    fun writerNumber(): MusicFolderLongResult {
        /** Answer carrying the writer number or an error code. */
        val result = MusicFolderLongResult()
        /** Stored writer number, or null when none was written yet. */
        val existing: Long? = readWriterNumberFile()
        if (existing != null) {
            result.value = existing
            return result
        }
        /** Fresh writer number different from the absent previous value. */
        val made: Long = makeWriterNumber(previous = null)
        result.errorCode = persistWriterNumber(made)
        if (result.errorCode == MUSIC_FOLDER_ERROR_NONE) {
            result.value = made
        }
        return result
    }

    /**
     * Makes and persists a new writer number different from the one held now.
     *
     * What:
     * `takeNewWriterNumber` reads the old number, draws a different one and persists it.
     * Why:
     * a changed or damaged own file starts a new numbered file instead of mixing writers.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * takeNewWriterNumber(): MusicFolderLongResult { ... }
     * ```
     */
    @Synchronized
    fun takeNewWriterNumber(): MusicFolderLongResult {
        /** Answer carrying the new writer number or an error code. */
        val result = MusicFolderLongResult()
        /** Previously stored writer number, or null when absent or damaged. */
        val previous: Long? = readWriterNumberFile()
        /** Fresh writer number different from the previous one. */
        val made: Long = makeWriterNumber(previous = previous)
        result.errorCode = persistWriterNumber(made)
        if (result.errorCode == MUSIC_FOLDER_ERROR_NONE) {
            result.value = made
        }
        return result
    }

    /**
     * Reads the persisted writer number, or null when absent or damaged.
     *
     * What:
     * `readWriterNumberFile` requires one exact-length hex number and rejects zero and malformed text.
     * Why:
     * a corrupt or truncated file starts a new number instead of using a damaged value.
     */
    private fun readWriterNumberFile(): Long? {
        /** File holding the persisted writer number. */
        val file = File(appFolder, WRITER_NUMBER_FILE_NAME)
        if (!file.isFile) {
            return null
        }
        return try {
            /** Trimmed text stored in the writer-number file. */
            val text: String = file.readText().trim()
            if (text.length != WRITER_NUMBER_HEX_LENGTH) {
                return null
            }
            /** Parsed hex writer number. */
            val value: Long = text.toLong(WRITER_NUMBER_HEX_RADIX)
            if (value == 0L) null else value
        } catch (failure: IOException) {
            logMusicFolderFailure("readWriterNumberFile", MUSIC_FOLDER_ERROR_IO, failure)
            null
        } catch (failure: SecurityException) {
            logMusicFolderFailure("readWriterNumberFile", MUSIC_FOLDER_ERROR_IO, failure)
            null
        } catch (failure: NumberFormatException) {
            logMusicFolderFailure("readWriterNumberFile", MUSIC_FOLDER_ERROR_IO, failure)
            null
        }
    }

    /**
     * Draws a fresh nonzero positive writer number different from [previous].
     *
     * What:
     * `makeWriterNumber` clears the sign bit and redraws until the number is nonzero and not [previous].
     * Why:
     * zero is the absent sentinel and a repeated number would add to another file's records.
     *
     * @param previous writer number that must not be drawn again, or null when none was held
     */
    private fun makeWriterNumber(previous: Long?): Long {
        while (true) {
            /** Candidate positive number drawn from the random source. */
            val value: Long = random.nextLong() and Long.MAX_VALUE
            if (value != 0L && value != previous) {
                return value
            }
        }
    }

    /**
     * Persists one writer number atomically in the app's own folder.
     *
     * What:
     * `persistWriterNumber` writes the hex text to a temp file and moves it over the target.
     * Nothing is forced to the disk.
     * Why:
     * a crash leaves the old number or the complete new one. A power loss can leave the file empty, which
     * [readWriterNumberFile] rejects: a new number is drawn and the old files are taken over as another
     * device's, so nothing measured is lost.
     */
    private fun persistWriterNumber(number: Long): Int {
        if (!appFolder.isDirectory && !appFolder.mkdirs()) {
            return MUSIC_FOLDER_ERROR_IO
        }
        /** Temporary path replaced over the writer-number file by one move. */
        val temp = File(appFolder, WRITER_NUMBER_TEMP_FILE_NAME)
        /** Final path of the persisted writer number. */
        val target = File(appFolder, WRITER_NUMBER_FILE_NAME)
        return try {
            FileOutputStream(temp).use { stream ->
                stream.write(
                    String.format(
                        "%0${WRITER_NUMBER_FORMAT_WIDTH}x",
                        number,
                    ).toByteArray(Charsets.US_ASCII),
                )
            }
            Files.move(
                temp.toPath(),
                target.toPath(),
                StandardCopyOption.REPLACE_EXISTING,
                StandardCopyOption.ATOMIC_MOVE,
            )
            MUSIC_FOLDER_ERROR_NONE
        } catch (failure: IOException) {
            failures.record(failure)
            logMusicFolderFailure("persistWriterNumber", MUSIC_FOLDER_ERROR_IO, failure)
            temp.delete()
            MUSIC_FOLDER_ERROR_IO
        } catch (failure: SecurityException) {
            failures.record(failure)
            logMusicFolderFailure("persistWriterNumber", MUSIC_FOLDER_ERROR_IO, failure)
            temp.delete()
            MUSIC_FOLDER_ERROR_IO
        } catch (failure: InvalidPathException) {
            failures.record(failure)
            logMusicFolderFailure("persistWriterNumber", MUSIC_FOLDER_ERROR_IO, failure)
            temp.delete()
            MUSIC_FOLDER_ERROR_IO
        }
    }

    /**
     * Whether a note key uses only the alphabet the shared logic writes.
     *
     * What:
     * `isSafeKey` accepts nonempty text made of ASCII letters, digits and hyphens only.
     * Why:
     * a key becomes a file name, so path separators and dots must never reach the private folder.
     */
    private fun isSafeKey(key: String): Boolean {
        return key.isNotEmpty() && key.all { character ->
            character in 'a'..'z' || character in 'A'..'Z' || character in '0'..'9' || character == '-'
        }
    }
}
