// The app's own sealed copy of the track list of a folder whose addresses no path gives, so that it comes up
// while the folder does not answer.

// What:     `package` is the namespace of the app's own classes.
// Why:      the owner of the folder keeps and reads the lists.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` gives the app's files and the cache service.
// Why:      the lists lie in the app's own storage and are sealed by that service.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `Uri` is a parsed address.
// Why:      the folder's provider is read from it, and track addresses are built from it.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri

// What:     `DocumentsContract` builds and takes apart the addresses of a document provider.
// Why:      only the id of each document is kept, which is much shorter than its whole address.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: an Android API
// ```
import android.provider.DocumentsContract

// What:     `Log` writes to the system log.
// Why:      a list that cannot be read or written must leave a trace.
//
// In TS you'd write (pseudocode):
// ```ts
// console.warn(tag, message);
// ```
import android.util.Log

// What:     the name of the system's own storage provider.
// Why:      its addresses follow from paths, so it needs no held list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

// What:     `ByteArrayOutputStream` collects written bytes in memory.
// Why:      the whole list is sealed at once.
//
// In TS you'd write (pseudocode):
// ```ts
// const chunks: Uint8Array[] = [];
// ```
import java.io.ByteArrayOutputStream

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

// What:     `FileInputStream` reads bytes from the file the app keeps the list in.
// Why:      the list is read in pieces through one open stream, so its bytes are not copied whole.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createReadStream } from 'node:fs';
// ```
import java.io.FileInputStream

// What:     `FileOutputStream` writes bytes into the temporary file beside the old list.
// Why:      each sealed piece goes straight out, so the whole list is never held in memory.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createWriteStream } from 'node:fs';
// ```
import java.io.FileOutputStream

// What:     `IOException` is the error of a failed read or write.
// Why:      a failure is logged and the app goes on without the list.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Error.
// ```
import java.io.IOException

// What:     `InputStream` is a source of bytes, here either a held list file or a test's counting wrapper.
// Why:      the reader takes any stream, so a test can count the file operations without a real disk.
//
// In TS you'd write (pseudocode):
// ```ts
// interface Readable {}
// ```
import java.io.InputStream

// What:     `OutputStream` is a sink for bytes, here a held list temporary file or a test's counting wrapper.
// Why:      the writer takes any stream, so a test can count and cut its writes.
//
// In TS you'd write (pseudocode):
// ```ts
// interface Writable {}
// ```
import java.io.OutputStream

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
 * What:     clear bytes one sealed piece holds before the writer starts the next piece.
 * Why:      one piece must stay small beside a list of any length; one MiB keeps both the memory a write needs and
 *           the number of writes at a million songs low. The JVM test beside this file states the bar measured for
 *           one piece.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HELD_PIECE_TARGET_BYTES = 1024 * 1024;
 * ```
 */
internal const val HELD_PIECE_TARGET_BYTES: Int = 1024 * 1024

/**
 * Keeps, for a chosen folder of another provider, the tracks of its last whole walk as pairs of track URI and path
 * below the folder.
 *
 * The folder's own file names tracks by path only, and such a provider hands out addresses no path gives. Every call
 * reads the disk or asks the cache service, so none is made on the main thread.
 *
 * `interface` is TS's interface.
 */
internal interface MusicFolderHeldLists {
    /** Whether a list is kept for [folder] at all. */
    fun keeps(folder: String): Boolean

    /** The list held for [folder]; empty when there is none or it cannot be unsealed. May wait for the key store. */
    fun read(folder: String): List<Pair<String, String>>

    /** Replaces the list held for [folder] whole; false when it could not be written. */
    fun write(folder: String, tracks: List<Pair<String, String>>): Boolean

    /** Removes every held list but the one of [folder]; null removes all. */
    fun keepOnly(folder: String?)
}

/** Holds nothing, for an owner that is given no storage. `object` is a single instance. */
internal object NoHeldLists : MusicFolderHeldLists {
    /** For no folder. */
    override fun keeps(folder: String): Boolean = false

    /** Always empty. */
    override fun read(folder: String): List<Pair<String, String>> = emptyList()

    /** Keeps nothing. */
    override fun write(folder: String, tracks: List<Pair<String, String>>): Boolean = false

    /** Nothing to remove. `Unit` is TS's `void`. */
    override fun keepOnly(folder: String?) = Unit
}

/**
 * The lists as one sealed file for each folder under [directory].
 *
 * No `fsync`: a list lost to a power loss is made again by the next walk.
 */
internal class MusicFolderHeldListFiles(
    /** Folder of the app's own storage that holds the files. */
    private val directory: File,
    /**
     * Seals bytes under the private cache's secret, or null when that is not at hand. A `(x) -> y` type is a
     * function.
     */
    private val seal: (ByteArray) -> ByteArray?,
    /** Opens sealed bytes, or null when the key store does not answer or they are not ours. */
    private val unseal: (ByteArray) -> ByteArray?,
    /** Opens the file the old list is read from; a test passes a stream that counts its reads. */
    private val openInput: (File) -> InputStream = { file -> FileInputStream(file) },
    /** Opens the temporary file a new list is written to; a test passes a stream that counts and can cut writes. */
    private val openOutput: (File) -> OutputStream = { file -> FileOutputStream(file) },
    /** Clear bytes one piece holds before the writer seals it; a test passes a small target to make several pieces. */
    private val pieceBytes: Int = HELD_PIECE_TARGET_BYTES,
) : MusicFolderHeldLists {
    /** Only for a provider whose addresses no path gives. */
    override fun keeps(folder: String): Boolean =
        Uri.parse(folder).authority != EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

    /** The list held for [folder]. */
    override fun read(folder: String): List<Pair<String, String>> {
        /** The folder's file. */
        val file: File = fileOf(folder)
        if (!file.isFile) {
            return emptyList()
        }
        /** The folder's address, parsed to build the tracks' addresses. */
        val tree: Uri = Uri.parse(folder)
        return try {
            /** The sealed file's bytes, read through the seam so tests can count its opening. */
            val sealed: ByteArray = openInput(file).use { input -> input.readBytes() }
            /** The list in clear bytes; `?:` answers its right side when the left is null. */
            val clear: ByteArray = unseal(sealed) ?: return emptyList()
            // `use` closes the stream however the block ends.
            DataInputStream(clear.inputStream()).use { input ->
                /** Number of tracks written; `List(n) { }` calls the block n times. */
                val count: Int = input.readInt()
                /** The pairs as packed rows, so that no string of one outlives its read. */
                val rows = PackedTracksBuilder()
                // The walk files its rows under the folder's address; knowing it, the rows take them in place.
                rows.knowsUnit(folder)
                repeat(count) {
                    /** Document id, written first. */
                    val id: String = input.readUTF()
                    rows.add(
                        uri = DocumentsContract.buildDocumentUriUsingTree(tree, id).toString(),
                        displayPath = input.readUTF(),
                        sizeBytes = 0L,
                        modifiedMs = 0L,
                    )
                }
                PackedFileList(rows.snapshot(), factsInRows = false)
            }
        } catch (failure: IOException) {
            Log.w(HELD_LOG_TAG, "a folder's held list could not be read", failure)
            emptyList()
        }
    }

    /** Seals the list, writes it beside the old one and renames it over, so a killed process leaves one whole. */
    override fun write(folder: String, tracks: List<Pair<String, String>>): Boolean {
        /** The folder's file. */
        val file: File = fileOf(folder)
        /** Where the new list is written first. */
        val next = File(directory, file.name + ".next")
        return try {
            /** The list in clear bytes, which never reach the disk. */
            val clear = ByteArrayOutputStream()
            DataOutputStream(clear).use { output ->
                output.writeInt(tracks.size)
                // `(uri, path)` takes each pair apart.
                for ((uri, path) in tracks) {
                    output.writeUTF(DocumentsContract.getDocumentId(Uri.parse(uri)))
                    output.writeUTF(path)
                }
            }
            /** The list as it goes to the disk. */
            val sealed: ByteArray = seal(clear.toByteArray()) ?: return false
            directory.mkdirs()
            // `use` closes the temporary file however the block ends.
            openOutput(next).use { output -> output.write(sealed) }
            next.renameTo(file)
        } catch (failure: IOException) {
            Log.w(HELD_LOG_TAG, "a folder's held list could not be written", failure)
            false
        }
    }

    /** Removes the files of other folders. */
    override fun keepOnly(folder: String?) {
        /** Name of the file that stays, or null for none. */
        val kept: String? = folder?.let { address -> fileOf(address).name }
        // `listFiles` is null when the directory does not exist; `orEmpty` then gives an empty array.
        for (file in directory.listFiles().orEmpty()) {
            if (file.name != kept && !file.delete()) {
                Log.w(HELD_LOG_TAG, "a given-up folder's held list could not be removed")
            }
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

/**
 * Opens a held list with the private cache's secret, as the sweep ledger is opened: an unlock that is still under way
 * is waited for, which the native service ends after its retry window. Never call this on the main thread.
 */
internal fun unsealHeldList(context: Context, sealed: ByteArray): ByteArray? {
    /** Answer as things stand now. `when` below is TS's `switch`. */
    val first: SelectionOpen = openSelectionNow(context = context, sealed = sealed)
    /** Answer after the possible wait. */
    val open: SelectionOpen = if (first is SelectionOpen.Locked) {
        openSelectionAwaitingUnlockBlocking(context = context, sealed = sealed)
    } else {
        first
    }
    // `is` checks the kind and narrows the type, as a TS type guard does.
    return if (open is SelectionOpen.Opened) open.plaintext else null
}
