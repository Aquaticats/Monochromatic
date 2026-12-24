// The app's own copy of each folder's track list with every track's address, so a folder that hangs still shows it.

// What:     `package` is the namespace of the app's own classes.
// Why:      the owner of the folder keeps and reads the lists.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Log` writes to the system log.
// Why:      a list that cannot be read or written must leave a trace.
//
// In TS you'd write (pseudocode):
// ```ts
// console.warn(tag, message);
// ```
import android.util.Log

// What:     `DataInputStream` reads numbers and texts back from bytes, in the order they were written.
// Why:      a track path may hold tabs and line breaks, so lines of text would not do.
//
// In TS you'd write (pseudocode):
// ```ts
// import { deserialize } from 'node:v8';
// ```
import java.io.DataInputStream

// What:     `DataOutputStream` writes numbers and texts as bytes, each text with its length before it.
// Why:      the writing half of the reader.
//
// In TS you'd write (pseudocode):
// ```ts
// import { serialize } from 'node:v8';
// ```
import java.io.DataOutputStream

// What:     `File` names a path on the device's disk.
// Why:      each folder's list is one file in the app's own storage.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as path from 'node:path';
// ```
import java.io.File

// What:     `IOException` is the error of a failed read or write.
// Why:      a failure is logged and the app goes on without the list.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Error.
// ```
import java.io.IOException

// What:     `MessageDigest` computes hashes, here SHA-256.
// Why:      a folder address holds characters a file name may not.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createHash } from 'node:crypto';
// ```
import java.security.MessageDigest

/** Log source of the held lists. */
private const val HELD_LOG_TAG: String = "MusicFolderHeldList"

/**
 * Keeps, for each chosen folder, the tracks of its last whole walk as pairs of track URI and path below the folder.
 *
 * The folder's own file names tracks by path only, and a provider other than the device's own storage hands out
 * addresses no path gives, so without this copy its list cannot come up before a walk answers. The owner writes it
 * only for a folder whose own file already holds the names in clear text.
 *
 * `interface` is TS's interface.
 */
internal interface MusicFolderHeldLists {
    /** The list held for [folder]; empty when there is none. Reads the app's own storage only. */
    fun read(folder: String): List<Pair<String, String>>

    /** Replaces the list held for [folder] whole. */
    fun write(folder: String, tracks: List<Pair<String, String>>)
}

/** Holds nothing, for an owner that is given no storage. `object` is a single instance. */
internal object NoHeldLists : MusicFolderHeldLists {
    /** Always empty. */
    override fun read(folder: String): List<Pair<String, String>> = emptyList()

    /** Keeps nothing. `Unit` is TS's `void`. */
    override fun write(folder: String, tracks: List<Pair<String, String>>) = Unit
}

/**
 * The lists as one file for each folder under [directory].
 *
 * No `fsync`: a list lost to a power loss is made again by the next walk.
 */
internal class MusicFolderHeldListFiles(
    /** Folder of the app's own storage that holds the files. */
    private val directory: File,
) : MusicFolderHeldLists {
    /** The list held for [folder]; empty when there is none or it cannot be read. */
    override fun read(folder: String): List<Pair<String, String>> {
        /** The folder's file. */
        val file: File = fileOf(folder)
        if (!file.isFile) {
            return emptyList()
        }
        return try {
            // `use` closes the stream however the block ends.
            DataInputStream(file.inputStream().buffered()).use { input ->
                /** Number of tracks written; `List(n) { }` calls the block n times. */
                val count: Int = input.readInt()
                // `to` makes a pair; the address was written first.
                List(count) { input.readUTF() to input.readUTF() }
            }
        } catch (failure: IOException) {
            Log.w(HELD_LOG_TAG, "a folder's held list could not be read", failure)
            emptyList()
        }
    }

    /** Writes the list beside the old one and renames it over, so a killed process leaves one whole list. */
    override fun write(folder: String, tracks: List<Pair<String, String>>) {
        /** The folder's file. */
        val file: File = fileOf(folder)
        /** Where the new list is written first. */
        val next = File(directory, file.name + ".next")
        try {
            directory.mkdirs()
            DataOutputStream(next.outputStream().buffered()).use { output ->
                output.writeInt(tracks.size)
                // `(uri, path)` takes each pair apart.
                for ((uri, path) in tracks) {
                    output.writeUTF(uri)
                    output.writeUTF(path)
                }
            }
            if (!next.renameTo(file)) {
                Log.w(HELD_LOG_TAG, "a folder's held list could not be replaced")
            }
        } catch (failure: IOException) {
            Log.w(HELD_LOG_TAG, "a folder's held list could not be written", failure)
        }
    }

    /** The file of [folder], named by the hash of its address. */
    private fun fileOf(folder: String): File =
        File(
            directory,
            MessageDigest.getInstance("SHA-256")
                .digest(folder.toByteArray(Charsets.UTF_8))
                // Each byte as two hex digits, glued together.
                .joinToString("") { byte -> "%02x".format(byte) },
        )
}
