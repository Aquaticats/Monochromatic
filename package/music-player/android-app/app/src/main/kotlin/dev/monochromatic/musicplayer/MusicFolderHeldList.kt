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

// What:     `ByteArrayOutputStream` collects one piece's clear bytes in memory.
// Why:      one piece is sealed whole before the next is built, so the list never stands in memory.
//
// In TS you'd write (pseudocode):
// ```ts
// const piece = new Uint8Array(0);
// ```
import java.io.ByteArrayOutputStream

// What:     `EOFException` is the error of a file that ends inside a length prefix or a sealed piece.
// Why:      a file cut short is noticed as a read failure rather than a shorter list.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Error.
// ```
import java.io.EOFException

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

// What:     `ByteBuffer` writes and reads numbers in an array of bytes one after another, highest byte first.
// Why:      a piece's header is filled in once its rows are known, and each piece's length stands before it.
//
// In TS you'd write (pseudocode):
// ```ts
// const view = new DataView(bytes.buffer);
// ```
import java.nio.ByteBuffer

// What:     `MessageDigest` computes hashes, here SHA-256.
// Why:      a folder address holds characters a file name may not.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createHash } from 'node:crypto';
// ```
import java.security.MessageDigest

// What:     `ThreadLocalRandom` draws a random number without sharing a generator across threads.
// Why:      each write gives every piece of its file one fresh id, so a piece from another write is noticed.
//
// In TS you'd write (pseudocode):
// ```ts
// // crypto.randomUUID()
// ```
import java.util.concurrent.ThreadLocalRandom

// What:     `HashMap` is the standard map from keys to values, with no order between its entries.
// Why:      one entry per folder remembers the shared read of that folder's kept list.
//
// In TS you'd write (pseudocode):
// ```ts
// const reads = new Map<string, SharedHeldRead>();
// ```
import java.util.HashMap

// What:     `CountDownLatch` lets threads wait until a number counted down reaches zero.
// Why:      a second asker of a list waits for the first asker's read to finish.
//
// In TS you'd write (pseudocode):
// ```ts
// const done = Promise.withResolvers<void>();
// ```
import java.util.concurrent.CountDownLatch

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
 * What:     bytes of the big-endian length prefix before each sealed piece in the file.
 * Why:      the reader finds each piece's end without unsealing a whole file first.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HELD_PIECE_LENGTH_BYTES = 4;
 * ```
 */
private const val HELD_PIECE_LENGTH_BYTES: Int = 4

/**
 * What:     first four clear bytes of every piece, spelling `MHL2` as a big-endian number.
 * Why:      an old whole-list file has no such header and is left to be made again.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HELD_LIST_MAGIC = 0x4d484c32;
 * ```
 */
private const val HELD_LIST_MAGIC: Int = 0x4D48_4C32

/**
 * What:     first four bytes of a clear held-list file, spelling `MHLU` as a big-endian number.
 * Why:      a folder that holds its own facts file keeps its list in clear without the private cache, and the marker
 *           tells the reader that its pieces need no seal.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HELD_CLEAR_FILE_MAGIC = 0x4d484c55;
 * ```
 */
private const val HELD_CLEAR_FILE_MAGIC: Int = 0x4D48_4C55

/**
 * What:     most bytes one `DataOutputStream.writeUTF` can encode, the format's own 65,535-byte limit.
 * Why:      one row's two texts are bounded by it, which bounds one piece's clear bytes.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HELD_MAX_UTF_BYTES = 65535;
 * ```
 */
private const val HELD_MAX_UTF_BYTES: Int = 65_535

/**
 * What:     most bytes one row takes in clear bytes: its document id and path, each with a two-byte length.
 * Why:      the write flushes after a row pushes the piece over its target, so a piece is at most the target plus
 *           this row; the read refuses a longer sealed piece as damaged before allocating it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HELD_MAX_ROW_BYTES = 2 * (2 + HELD_MAX_UTF_BYTES);
 * ```
 */
private const val HELD_MAX_ROW_BYTES: Int = 2 * (2 + HELD_MAX_UTF_BYTES)

/**
 * What:     clear bytes the piece header takes: magic, write tag, piece index, total rows, rows here and last flag.
 * Why:      the reader checks all six before it trusts any row of the piece.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HELD_PIECE_HEADER_BYTES = 4 + 8 + 4 + 4 + 4 + 1;
 * ```
 */
private const val HELD_PIECE_HEADER_BYTES: Int = 4 + 8 + 4 + 4 + 4 + 1

/**
 * What:     bytes AES-256-GCM adds to one sealed piece: a 12-byte nonce before the clear bytes and a 16-byte tag
 *           after them.
 * Why:      the read's bound includes this overhead, so a valid piece's sealed length is allowed.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HELD_SEAL_BYTES = 12 + 16;
 * ```
 */
private const val HELD_SEAL_BYTES: Int = 12 + 16

/**
 * What:     the digest and sealing of a kept list file as it stands.
 * Why:      a walk is compared with the old list by this stamp without reading the list into memory.
 *
 * @property digest SHA-256 over the file's addresses and paths in their order
 * @property sealed whether the file holds its pieces sealed
 */
internal data class HeldListStamp(val digest: String, val sealed: Boolean)

/**
 * One folder's held list and whether its file is sealed with the private cache key.
 *
 * @property tracks pairs of track URI and path below the folder
 * @property sealed whether the file holds the pieces sealed
 * @property stamp digest and sealing of the file it was read from, or null for a stand-in
 */
internal data class HeldList(
    val tracks: List<Pair<String, String>>,
    val sealed: Boolean,
    val stamp: HeldListStamp? = null,
)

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

    /** The list held for [folder], empty when there is none; may wait for the key store. */
    fun read(folder: String): HeldList

    /**
     * Replaces the list held for [folder] whole; false when it could not be written.
     * [sealed] keeps the names out of clear text in the app's own storage when the folder holds no facts file.
     */
    fun write(folder: String, tracks: List<Pair<String, String>>, sealed: Boolean): Boolean

    /**
     * Replaces the list held for [folder] whole and answers the stamp of what now stands there, or null when it could
     * not be written. When [before] names the same rows with the same sealing, the old list stays and [before] is
     * answered.
     * [sealed] keeps the names out of clear text in the app's own storage when the folder holds no facts file.
     */
    fun writeIfChanged(
        folder: String,
        tracks: List<Pair<String, String>>,
        sealed: Boolean,
        before: HeldListStamp?,
    ): HeldListStamp? {
        /** The digest of the rows written. */
        val after: String = digestOf(tracks)
        if (before != null && before.digest == after && before.sealed == sealed) {
            return before
        }
        return if (write(folder, tracks, sealed)) HeldListStamp(digest = after, sealed = sealed) else null
    }

    /**
     * Deletes the list held for [folder] when it stands in clear text, and says whether it did. A sealed list stays: a
     * folder that cannot be written is found out again at every start, and its list is what that start shows.
     */
    fun deleteClear(folder: String): Boolean

    /** Removes every held list but the one of [folder]; null removes all. */
    fun keepOnly(folder: String?)

    /**
     * What:     the digest and sealing of the file held for [folder], read piece by piece.
     * Why:      a new walk is compared with the old list without building a second list in memory.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * stamp(folder: string): HeldListStamp | undefined
     * ```
     */
    fun stamp(folder: String): HeldListStamp? = null
}

/** Holds nothing, for an owner that is given no storage. `object` is a single instance. */
internal object NoHeldLists : MusicFolderHeldLists {
    /** For no folder. */
    override fun keeps(folder: String): Boolean = false

    /** Always empty. */
    override fun read(folder: String): HeldList = HeldList(emptyList(), sealed = false)

    /** Keeps nothing. */
    override fun write(folder: String, tracks: List<Pair<String, String>>, sealed: Boolean): Boolean = false

    /** Nothing to delete. */
    override fun deleteClear(folder: String): Boolean = false

    /** Nothing to remove. `Unit` is TS's `void`. */
    override fun keepOnly(folder: String?) = Unit
}

/**
 * What:     one kept list being read, which other askers wait for.
 * Why:      a start reads a folder's kept list once and everyone gets that same list.
 */
private class SharedHeldRead {
    /** Released when the read ended, so a waiting asker goes on. */
    val done: CountDownLatch = CountDownLatch(1)

    /** The list read, or null while the read runs or after a failure. */
    @Volatile
    var list: HeldList? = null
}

/**
 * What:     one piece's clear bytes, keeping the buffer it filled so the writer can put the header in it and write
 *           the clear piece without copying it.
 * Why:      a copy of every megabyte piece cost time and heap the piece format does not need.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PieceBuffer extends Uint8Array { get bytes() { return this.buffer; } }
 * ```
 */
private class PieceBuffer(initialBytes: Int) : ByteArrayOutputStream(initialBytes) {
    /** The bytes filled so far, in the buffer the collector grows and resets. */
    val filled: ByteArray get() = buf

    /** How many bytes are filled. */
    val length: Int get() = size()
}

/**
 * What:     one read of a kept list file, its pieces, and where a row goes.
 * Why:      reading the list and stamping the file share the format checks so their digests agree.
 */
private class ScannedList(
    /** Whether the file held a whole, valid list. */
    val valid: Boolean,
    /** Whether the file's pieces are sealed. */
    val sealed: Boolean,
)

/**
 * The lists as one file for each folder under [directory].
 *
 * A sealed file is a sequence of frames, each a four-byte length and one piece sealed with the private cache's key.
 * A clear file starts with the file marker `MHLU` and then the same frames whose pieces are not sealed, so a folder
 * that holds its own facts file writes and reads its list without waking the private cache. A piece's clear bytes
 * start with magic `MHL2`, the write's random 64-bit tag, the piece's own index, the list's total rows, this piece's
 * row count and a last flag. A piece moved or doubled breaks the index order, one left out leaves a gap, one taken
 * from another file has another write tag, a file cut short ends inside a length or a piece, and any changed sealed
 * byte fails the seal's own check; a last piece that comes early or late, rows that do not add up or bytes after the
 * last piece are refused too. The writer puts the pieces into `<name>.next` and renames that over the old file only
 * after the last piece, so a write cut off at any byte leaves the old list usable. An old whole-list file has no
 * magic and reads as empty, so the next walk makes it again.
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
    /** What was read for each folder this start, so a kept list is read once and shared. Guarded by itself. */
    private val reads: HashMap<String, SharedHeldRead> = HashMap()

    /** Only for a provider whose addresses no path gives. */
    override fun keeps(folder: String): Boolean =
        Uri.parse(folder).authority != EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

    /**
     * What:     the list held for [folder], read piece by piece into packed rows.
     * Why:      a start reads a kept list once; askers get the same list, and one that comes while it is read waits.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * read(folder: string): HeldList {
     *   let shared = reads.get(folder);
     *   if (!shared) {
     *     shared = new SharedHeldRead(); reads.set(folder, shared);
     *     shared.list = readFile(folder); shared.done.countDown();
     *   }
     *   else shared.done.await();
     *   return shared.list;
     * }
     * ```
     */
    override fun read(folder: String): HeldList {
        /** The read of this folder, made by the first asker. */
        val shared: SharedHeldRead
        /** Whether this asker is the one that reads the file. */
        var first: Boolean = false
        synchronized(reads) {
            /** The entry that already stands, or null. */
            val standing: SharedHeldRead? = reads[folder]
            if (standing == null) {
                /** New entry for this folder. */
                val made = SharedHeldRead()
                reads[folder] = made
                shared = made
                first = true
            } else {
                shared = standing
            }
        }
        if (first) {
            try {
                shared.list = readFile(folder)
            } finally {
                shared.done.countDown()
                // A read that gave no list is not kept: the key store may answer the next time it is asked.
                if (shared.list?.tracks.isNullOrEmpty()) {
                    synchronized(reads) { reads.remove(folder, shared) }
                }
            }
        } else {
            shared.done.await()
        }
        return shared.list ?: HeldList(emptyList(), sealed = false)
    }

    /** Reads the pieces of [folder]'s file into one held list, empty when there is none or a piece is damaged. */
    private fun readFile(folder: String): HeldList {
        /** The pairs as packed rows, so that no string of one outlives its read. */
        val rows = PackedTracksBuilder()
        // The walk files its rows under the folder's address; knowing it, the rows take them in place.
        rows.knowsUnit(folder)
        /** Text every track address of [folder] starts with, through its document segment. */
        val base: String = documentBaseOf(Uri.parse(folder))
        /** The hash of the rows as they are read, for the stamp of the list. */
        val digest: MessageDigest = MessageDigest.getInstance("SHA-256")
        /** What the scan found. */
        val scanned: ScannedList = scanRows(folder, digest) { id, path ->
            rows.addStored(base = base, documentId = id, displayPath = path)
        }
        if (!scanned.valid) {
            return HeldList(emptyList(), sealed = false)
        }
        return HeldList(
            tracks = PackedFileList(rows.snapshot(), factsInRows = false),
            sealed = scanned.sealed,
            stamp = HeldListStamp(digest = digestText(digest), sealed = scanned.sealed),
        )
    }

    /** Text every track address under [tree] starts with, through its document segment. */
    private fun documentBaseOf(tree: Uri): String {
        /** Marker whose encoded form ends the sample address. */
        val marker = "x"
        /** One full document address under [tree]. */
        val sample: String = DocumentsContract.buildDocumentUriUsingTree(tree, marker).toString()
        /** The marker as the address spells it. */
        val suffix: String = Uri.encode(marker)
        return sample.substring(0, sample.length - suffix.length)
    }

    /**
     * What:     the digest and sealing of [folder]'s kept list file, read piece by piece.
     * Why:      a new walk is compared with the old list without holding a second list in memory.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * stamp(folder: string): HeldListStamp | undefined {
     *   const d = sha256();
     *   return scan(folder, d, () => {}) ? { digest: hex(d), sealed } : undefined;
     * }
     * ```
     */
    override fun stamp(folder: String): HeldListStamp? {
        /** The hash fed with every row of the file. */
        val digest: MessageDigest = MessageDigest.getInstance("SHA-256")
        /** What the scan found, or null when the file holds no valid list. */
        val scanned: ScannedList = scanRows(folder, digest, visit = null)
        if (!scanned.valid) {
            return null
        }
        return HeldListStamp(digest = digestText(digest), sealed = scanned.sealed)
    }

    /**
     * What:     reads [folder]'s framed pieces and gives each row's address and path to [visit].
     * Why:      the list reader and the stamp walk the file the same way and check the same damage.
     */
    private fun scanRows(
        folder: String,
        digest: MessageDigest,
        visit: ((id: String, path: String) -> Unit)?,
    ): ScannedList {
        /** The folder's file. */
        val file: File = fileOf(folder)
        if (!file.isFile) {
            return ScannedList(valid = false, sealed = false)
        }
        return try {
            // `use` closes the stream however the block ends.
            openInput(file).use { input ->
                /** The file's first four bytes, or null when the file is empty. */
                val first: ByteArray = readOrEnd(input, HELD_PIECE_LENGTH_BYTES)
                    ?: return ScannedList(valid = false, sealed = false)
                /** First four bytes read as a big-endian number, either the clear marker or the first frame length. */
                val firstWord: Int = ByteBuffer.wrap(first).getInt()
                /** Whether the file starts with the clear marker, so its pieces are not sealed. */
                val clearFile: Boolean = firstWord == HELD_CLEAR_FILE_MAGIC
                /** Length prefix still to use for the next frame; the marker leaves none for the first frame. */
                var prefix: ByteArray? = if (clearFile) null else first
                /** Number of the piece the next frame must be; a gap or a repeat is damage. */
                var pieceIndex: Int = 0
                /** The first piece's random write tag, which every later piece must repeat. */
                var writeTag: Long = 0L
                /** Rows the first piece said the list has. */
                var totalRows: Int = 0
                /** Rows taken from every piece so far. */
                var rowsRead: Int = 0
                /** Whether a piece said no piece follows. */
                var finished: Boolean = false
                while (!finished) {
                    /** One piece's framed bytes, or the loop ends at a clean end of the file. */
                    val framed: ByteArray = readFramedPiece(
                        input = input,
                        prefix = prefix,
                        pieceBytes = pieceBytes,
                        sealOverhead = if (clearFile) 0 else HELD_SEAL_BYTES,
                    ) ?: break
                    prefix = null
                    /** The piece's clear bytes, or null when its seal does not open. */
                    val clear: ByteArray = if (clearFile) framed
                    else (unseal(framed) ?: return ScannedList(valid = false, sealed = false))
                    /** Whether this piece held up whole. */
                    var valid: Boolean = true
                    /** Rows this piece said it carries. */
                    var rowsHere: Int = 0
                    /** Whether this piece is the last one. */
                    var last: Int = 0
                    DataInputStream(clear.inputStream()).use { data ->
                        /** Magic that says this piece belongs to this format. */
                        val magic: Int = data.readInt()
                        /** The write tag all pieces of one write share. */
                        val tag: Long = data.readLong()
                        /** The piece's place in the file, from zero. */
                        val index: Int = data.readInt()
                        /** Rows the writer said the list has. */
                        val writtenRows: Int = data.readInt()
                        /** Rows this piece says it carries. */
                        val here: Int = data.readInt()
                        /** Whether this is the last piece: 1 yes, 0 no. */
                        val lastFlag: Int = data.readByte().toInt()
                        rowsHere = here
                        last = lastFlag
                        if (magic != HELD_LIST_MAGIC || lastFlag !in 0..1 || index != pieceIndex ||
                            writtenRows < 0 || here < 0 || here > writtenRows - rowsRead
                        ) {
                            valid = false
                        } else if (pieceIndex == 0) {
                            writeTag = tag
                            totalRows = writtenRows
                        } else if (tag != writeTag || writtenRows != totalRows) {
                            valid = false
                        }
                        if (valid) {
                            repeat(here) {
                                /** Document id, written first. */
                                val id: String = data.readUTF()
                                /** Path of the row below the folder. */
                                val path: String = data.readUTF()
                                feedDigest(digest, id, path)
                                visit?.invoke(id, path)
                            }
                            // The clear piece must end exactly at its row count.
                            if (data.read() != -1) {
                                valid = false
                            }
                        }
                    }
                    if (!valid) {
                        return ScannedList(valid = false, sealed = false)
                    }
                    rowsRead += rowsHere
                    if (last == 1 && rowsRead == totalRows) {
                        finished = true
                    } else if (last == 1 || rowsRead == totalRows) {
                        return ScannedList(valid = false, sealed = false)
                    }
                    pieceIndex += 1
                }
                if (!finished || rowsRead != totalRows || input.read() != -1) {
                    return ScannedList(valid = false, sealed = false)
                }
                ScannedList(valid = true, sealed = !clearFile)
            }
        } catch (failure: IOException) {
            Log.w(HELD_LOG_TAG, "a folder's held list could not be read", failure)
            ScannedList(valid = false, sealed = false)
        }
    }

    /**
     * Writes the list piece by piece, sealed or clear as [sealed] says, beside the old one and renames it over, so a
     * killed process leaves the old list whole and a process killed mid-write leaves it usable.
     */
    override fun write(folder: String, tracks: List<Pair<String, String>>, sealed: Boolean): Boolean =
        writeChanged(folder, tracks, sealed, before = null) != null

    /**
     * Writes the list piece by piece while hashing its rows, and keeps the new file only when [before] differs in
     * digest or sealing; the new file is thrown away when nothing changed.
     */
    override fun writeIfChanged(
        folder: String,
        tracks: List<Pair<String, String>>,
        sealed: Boolean,
        before: HeldListStamp?,
    ): HeldListStamp? = writeChanged(folder, tracks, sealed, before)

    /** Writes the list, hashing its rows on the way, and answers the stamp that now stands or null on failure. */
    private fun writeChanged(
        folder: String,
        tracks: List<Pair<String, String>>,
        sealed: Boolean,
        before: HeldListStamp?,
    ): HeldListStamp? {
        /** The folder's file. */
        val file: File = fileOf(folder)
        /** Where the new list is written first. */
        val next = File(directory, file.name + ".next")
        return try {
            /** Random id every piece of this write carries, so a piece from another write is noticed. */
            val writeTag: Long = ThreadLocalRandom.current().nextLong()
            /** Collects one piece's clear bytes in a buffer kept across pieces. */
            val clear = PieceBuffer(pieceBytes + HELD_MAX_ROW_BYTES + HELD_PIECE_HEADER_BYTES)
            /** Stream that writes rows into [clear]. */
            val data = DataOutputStream(clear)
            /** Running hash of the row ids and paths in their written order. */
            val digest: MessageDigest = MessageDigest.getInstance("SHA-256")
            /** Four bytes taking each piece's length. */
            val lengthPrefix = ByteArray(HELD_PIECE_LENGTH_BYTES)
            /** Four bytes marking a clear file, made only when the list is clear. */
            val clearMarker: ByteArray? =
                if (sealed) null else ByteBuffer.allocate(HELD_PIECE_LENGTH_BYTES).putInt(HELD_CLEAR_FILE_MAGIC).array()
            /** Zero bytes taking the header's place until the piece is sealed. */
            val headerRoom = ByteArray(HELD_PIECE_HEADER_BYTES)
            /** Rows of the list written so far. */
            var written: Int = 0
            /** Rows put in the piece being built. */
            var pieceRows: Int = 0
            /** Number of the piece being built. */
            var pieceIndex: Int = 0
            /** Temporary file stream, opened only after the first piece is ready. */
            var output: OutputStream? = null
            /** Writes the piece in [clear] as piece [pieceIndex], sealed or clear, and returns whether it was written. */
            fun finishPiece(last: Boolean): Boolean {
                data.flush()
                /** The row count of the whole list: packed rows know theirs without asking the list. */
                val totalRows: Int = if (tracks is PackedFileList) tracks.tracks.size else tracks.size
                /** Clear bytes of this piece, in the buffer they were written into. */
                val filled: ByteArray = clear.filled
                /** Length of the clear piece. */
                val length: Int = clear.length
                /** Whether no piece follows, as the header says it. */
                val lastFlag: Byte = if (last) 1 else 0
                ByteBuffer.wrap(filled)
                    .putInt(HELD_LIST_MAGIC)
                    .putLong(writeTag)
                    .putInt(pieceIndex)
                    .putInt(totalRows)
                    .putInt(pieceRows)
                    .put(lastFlag)
                /** The bytes written for this piece: sealed when asked, the clear bytes otherwise. */
                val piece: ByteArray = if (sealed) {
                    /** Sealed bytes, or null when the private cache has no key. */
                    val sealedPiece: ByteArray? = seal(filled.copyOf(length))
                    if (sealedPiece == null) {
                        Log.w(HELD_LOG_TAG, "a folder's held list could not be sealed: the private cache has no key")
                        return false
                    }
                    sealedPiece
                } else {
                    filled
                }
                /** Length of the piece's bytes on disk. */
                val pieceBytesOnDisk: Int = if (sealed) piece.size else length
                clear.reset()
                /** The stream receiving the piece; the first piece opens it, so a missing key creates no file. */
                val stream: OutputStream = output ?: run {
                    if (!directory.isDirectory && !directory.mkdirs()) {
                        Log.w(HELD_LOG_TAG, "a folder's held list folder could not be made")
                        return false
                    }
                    /** Newly opened temporary file stream. */
                    val opened: OutputStream = openOutput(next)
                    output = opened
                    opened
                }
                if (clearMarker != null && pieceIndex == 0) {
                    stream.write(clearMarker)
                }
                ByteBuffer.wrap(lengthPrefix).putInt(pieceBytesOnDisk)
                stream.write(lengthPrefix)
                if (sealed) {
                    stream.write(piece)
                } else {
                    stream.write(piece, 0, length)
                }
                return true
            }
            try {
                /** The packed rows behind [tracks], when it has them, so each id is built from its parts. */
                val packed: PackedTracks? = (tracks as? PackedFileList)?.tracks
                /** Number of rows to write. */
                val count: Int = packed?.size ?: tracks.size
                // One header placeholder is written at the start of every piece; the first one starts the buffer.
                clear.write(headerRoom)
                for (position in 0 until count) {
                    /** Provider's document id of this row. */
                    val id: String
                    /** Display path of this row. */
                    val path: String
                    if (packed != null) {
                        id = packed.documentIdAt(position)
                        path = packed.pathAt(position)
                    } else {
                        /** The row pair from a list that is not packed. */
                        val (uri, rowPath) = tracks[position]
                        id = DocumentsContract.getDocumentId(Uri.parse(uri))
                        path = rowPath
                    }
                    data.writeUTF(id)
                    data.writeUTF(path)
                    feedDigest(digest, id, path)
                    pieceRows += 1
                    written += 1
                    if (clear.length >= pieceBytes || written == count) {
                        if (!finishPiece(written == count)) {
                            next.delete()
                            return null
                        }
                        pieceIndex += 1
                        pieceRows = 0
                        clear.write(headerRoom)
                    }
                }
                // An empty list still has one piece, so its reader sees a complete file.
                if (count == 0) {
                    if (!finishPiece(true)) {
                        next.delete()
                        return null
                    }
                }
            } finally {
                output?.close()
            }
            /** The digest of the rows written. */
            val after: String = digestText(digest)
            if (before != null && before.digest == after && before.sealed == sealed) {
                // The list did not change, so the old file stays and the newly written one goes.
                if (!next.delete()) {
                    Log.w(HELD_LOG_TAG, "a folder's held list that did not change could not be removed")
                }
                return before
            }
            if (!next.renameTo(file)) {
                Log.w(HELD_LOG_TAG, "a folder's held list could not replace its old file")
                next.delete()
                return null
            }
            // The file now holds another list, so the next reader reads it again.
            synchronized(reads) { reads.remove(folder) }
            return HeldListStamp(digest = after, sealed = sealed)
        } catch (failure: IOException) {
            Log.w(HELD_LOG_TAG, "a folder's held list could not be written", failure)
            next.delete()
            null
        }
    }

    /** Deletes the file held for [folder] when it starts with the clear marker, or when it cannot be read at all. */
    override fun deleteClear(folder: String): Boolean {
        /** The folder's file. */
        val file: File = fileOf(folder)
        if (!file.isFile) {
            return false
        }
        /** Whether names may stand in it: a file nobody can read is not worth keeping either. */
        val clear: Boolean = try {
            openInput(file).use { input ->
                /** The file's first four bytes, or null when it is empty. */
                val first: ByteArray? = readOrEnd(input, HELD_PIECE_LENGTH_BYTES)
                first == null || ByteBuffer.wrap(first).getInt() == HELD_CLEAR_FILE_MAGIC
            }
        } catch (failure: IOException) {
            Log.w(HELD_LOG_TAG, "a folder's held list could not be looked at when its folder turned private", failure)
            true
        }
        if (clear && !file.delete()) {
            Log.w(HELD_LOG_TAG, "a folder's held list could not be removed when its folder turned private")
            return false
        }
        if (clear) {
            // The file is gone, so a reader that remembers it must read again.
            synchronized(reads) { reads.remove(folder) }
        }
        return clear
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
        // A folder that was given up has no kept list to remember.
        synchronized(reads) {
            if (folder == null) {
                reads.clear()
            } else {
                reads.keys.retainAll(setOf(folder))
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
 * Reads one framed piece from [input], refusing a length shorter than a header or longer than a valid piece.
 *
 * @param prefix length bytes already read, or null to read them from [input]
 * @param pieceBytes clear bytes one piece targets
 * @param sealOverhead bytes the seal adds to one piece, zero for a clear file
 * @return the framed bytes, or null at a clean end of the file
 */
private fun readFramedPiece(
    input: InputStream,
    prefix: ByteArray?,
    pieceBytes: Int,
    sealOverhead: Int,
): ByteArray? {
    /** The four length bytes, or null at a clean end. */
    val lengthBytes: ByteArray = prefix ?: readOrEnd(input, HELD_PIECE_LENGTH_BYTES) ?: return null
    /** Length of the piece. */
    val length: Int = ByteBuffer.wrap(lengthBytes).getInt()
    /** Most a valid piece can be: its target, one longest row, the header and the seal overhead. */
    val longest: Int = pieceBytes + HELD_MAX_ROW_BYTES + HELD_PIECE_HEADER_BYTES + sealOverhead
    // A stand-in seal adds no overhead in tests, so the shortest valid piece is only its clear header.
    if (length < HELD_PIECE_HEADER_BYTES || length > longest) {
        throw IOException("a held list piece has an impossible length")
    }
    return readOrEnd(input, length) ?: throw EOFException("a held list ended inside a piece")
}

/** Reads exactly [size] bytes, answering null only when the first read is the file's end. */
private fun readOrEnd(input: InputStream, size: Int): ByteArray? {
    /** Receives the bytes. */
    val buffer = ByteArray(size)
    /** Bytes read so far. */
    var read: Int = 0
    while (read < size) {
        /** Bytes this stream call returned. */
        val got: Int = input.read(buffer, read, size - read)
        if (got < 0) {
            if (read == 0) {
                return null
            }
            throw EOFException("a held list ended inside a length or a piece")
        }
        read += got
    }
    return buffer
}

/**
 * Seals a held list of a folder that does not hold its own facts file, waking the private cache and its held views
 * when that folder's file refused a write. Never call this on the main thread.
 */
internal fun sealHeldList(context: Context, clear: ByteArray): ByteArray? {
    /** Sealed bytes when the private cache already has its working key. */
    val opened: ByteArray? = TruePeakGain.sealSelected(context, clear)
    if (opened != null) {
        return opened
    }
    // A read-only folder's walk can end before its views unlock the cache; this waits for that unlock.
    MusicFolderPrivateViews.register(context)
    return TruePeakGain.sealSelectedAwaitingUnlock(context, clear)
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
