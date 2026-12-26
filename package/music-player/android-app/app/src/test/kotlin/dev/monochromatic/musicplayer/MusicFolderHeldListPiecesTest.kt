// Cases of the kept list written and read in sealed pieces: equality at a million rows, bounded allocation per piece,
// every kind of damage noticed, a cut-off write leaving the list before usable, an old file made again, and speed.

// What:     `package dev.monochromatic.musicplayer` places the tests beside the list's file class.
// Why:      the list's file class and constants are internal to the app package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Uri` is a parsed folder address.
// Why:      the invented track addresses are document addresses under a tree.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri

// What:     `DocumentsContract` builds document addresses from a tree and document id.
// Why:      the rows use the same address shape the kept list stores.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: an Android API
// ```
import android.provider.DocumentsContract

// What:     `ByteArrayOutputStream` collects the mutated piece framing in memory.
// Why:      each damaged file is put back on disk as one byte array.
//
// In TS you'd write (pseudocode):
// ```ts
// const out = new Uint8Array(0);
// ```
import java.io.ByteArrayOutputStream

// What:     `DataOutputStream` writes the four-byte piece lengths in the framing.
// Why:      the damaged files are rebuilt with the same length prefix.
//
// In TS you'd write (pseudocode):
// ```ts
// // DataView.setInt32(offset, value, false)
// ```
import java.io.DataOutputStream

// What:     `File` names a path on disk.
// Why:      every case writes its list into a temporary folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as path from 'node:path';
// ```
import java.io.File

// What:     `IOException` is the failure a cut-off output stream raises.
// Why:      the writer catches it and leaves the old list in place.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Error.
// ```
import java.io.IOException

// What:     `InputStream` is the type of the input seam's stream.
// Why:      the failing stream test passes a stream that stops after a chosen byte count.
//
// In TS you'd write (pseudocode):
// ```ts
// interface Readable {}
// ```
import java.io.InputStream

// What:     `OutputStream` is the type of the output seam's stream.
// Why:      the cut-off test passes a stream that accepts a chosen number of bytes and then throws.
//
// In TS you'd write (pseudocode):
// ```ts
// interface Writable {}
// ```
import java.io.OutputStream

// What:     `assertEquals` compares expected with actual.
// Why:      each case states its exact result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

// What:     `assertTrue` checks that a condition holds.
// Why:      several cases assert a bound or a multi-piece layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ok } from "node:assert";
// ```
import org.junit.Assert.assertTrue

// What:     `assertFalse` checks that a condition does not hold.
// Why:      the cut-off write must answer false.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ok } from "node:assert";
// ```
import org.junit.Assert.assertFalse

// What:     `Rule` marks a helper run around each case.
// Why:      the temporary folder is one.
//
// In TS you'd write (pseudocode):
// ```ts
// // beforeEach / afterEach
// ```
import org.junit.Rule

// What:     `Test` marks a case.
// Why:      Gradle runs only marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "vitest";
// ```
import org.junit.Test

// What:     `TemporaryFolder` gives each case a folder removed afterwards.
// Why:      no case leaves files behind.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mkdtemp } from 'node:fs/promises';
// ```
import org.junit.rules.TemporaryFolder

// What:     `RunWith` picks the test runner.
// Why:      the track addresses need Android's classes under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment setting
// ```
import org.junit.runner.RunWith

// What:     `RobolectricTestRunner` runs Android classes on the JVM.
// Why:      `Uri` and `DocumentsContract` are Android classes.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom, for Android
// ```
import org.robolectric.RobolectricTestRunner

/** Bytes of the clear piece framing's big-endian length before each sealed piece. */
private const val PIECE_LENGTH_BYTES: Int = 4

/** Clear bytes one piece holds in the small piece cases. */
private const val SMALL_PIECE_BYTES: Int = 64

/** Rows in the small piece cases, enough to make several pieces at [SMALL_PIECE_BYTES]. */
private const val SMALL_ROWS: Int = 24

/** Rows in the million-row cases. */
private const val MILLION_ROWS: Int = 1_000_000

/** Folder address of the first invented list. */
private const val FOLDER_A: String = "content://dev.probe.files.docs/tree/first"

/** Folder address of the second invented list. */
private const val FOLDER_B: String = "content://dev.probe.files.docs/tree/second"

/**
 * Most bytes a thread may allocate between two piece marks while writing or reading a million rows.
 *
 * Measured on a rented Beam machine (4 vCPUs) on 2026-12-25 in `MusicFolderHeldListPiecesTest`: one write piece
 * allocated at most 45,628,576 bytes and one read piece at most 30,734,536 bytes, with the invented rows of that
 * test. 64 MiB leaves about 1.4 times the larger measurement; a copy of the whole list would pass it by far, as
 * the old writer's 148,897,808-byte allocation failed in the running app.
 */
private const val MOST_BYTES_PER_PIECE: Long = 64L * 1024L * 1024L

/** Rows the smaller timed list starts at, doubled until its work takes long enough. */
private const val FIRST_TIMED_ROWS: Int = 4_000

/** Most doublings of the smaller timed list before the work counts as never reaching the time wanted. */
private const val MOST_TIMED_DOUBLINGS: Int = 6

/** Least processor time the smaller timed list must take, in nanoseconds. */
private const val LEAST_TIMED_NANOS: Long = 250_000L

/** Runs whose quickest decides whether a timed list is large enough. */
private const val TIMED_SIZING_RUNS: Int = 3

/** How many times the larger timed list holds the smaller. */
private const val TIMED_SCALE: Int = 4

/** Runs at the larger timed size thrown away before the pairs. */
private const val TIMED_WARM_UPS: Int = 2

/** Pairs timed; the one that grew least and the one that grew most are dropped. */
private const val TIMED_PAIRS: Int = 9

/** Most times as long the larger list may take: one pass lands near four, work for every pair near sixteen. */
private const val MOST_TIMED_RATIO: Double = 8.0

/** Processor time the current thread has taken, in nanoseconds; reached by name, as [liveHeapBytes] is. */
private fun keptListThreadNanos(): Long {
    val threads: Any = Class.forName("java.lang.management.ManagementFactory")
        .getMethod("getThreadMXBean")
        .invoke(null)!!
    return Class.forName("java.lang.management.ThreadMXBean")
        .getMethod("getCurrentThreadCpuTime")
        .invoke(threads) as Long
}

/** A seal that shows in the file as something else than what went in, and opens again. */
private fun scramble(bytes: ByteArray): ByteArray = ByteArray(bytes.size) { index -> (bytes[index] + 1).toByte() }

/** Undoes [scramble]. */
private fun unscramble(bytes: ByteArray): ByteArray = ByteArray(bytes.size) { index -> (bytes[index] - 1).toByte() }

/** The invented rows of one folder, by document id and path. */
private fun rowsUnder(folder: String, count: Int): List<Pair<String, String>> {
    /** The folder parsed as a tree address. */
    val tree: Uri = Uri.parse(folder)
    return List(count) { song ->
        DocumentsContract.buildDocumentUriUsingTree(tree, "document-%08d".format(song)).toString() to
            "Artist %04d/Album %02d/Song %08d.flac".format(song / 120, song / 12 % 10, song)
    }
}

/** Splits one written file into its sealed pieces, asserting the framing fits. */
private fun piecesOf(file: File): List<ByteArray> {
    /** Every byte written. */
    val bytes: ByteArray = file.readBytes()
    /** Pieces taken so far. */
    val pieces: MutableList<ByteArray> = mutableListOf()
    /** Where the next piece's length prefix starts. */
    var at: Int = 0
    while (at < bytes.size) {
        assertTrue("a length prefix starts at $at of ${bytes.size}", bytes.size - at >= PIECE_LENGTH_BYTES)
        /** Big-endian length of the sealed piece that follows. */
        var length: Int = 0
        for (byte in 0 until PIECE_LENGTH_BYTES) {
            length = (length shl 8) or (bytes[at + byte].toInt() and 0xff)
        }
        at += PIECE_LENGTH_BYTES
        assertTrue("sealed length $length fits at $at of ${bytes.size}", length > 0 && length <= bytes.size - at)
        pieces.add(bytes.copyOfRange(at, at + length))
        at += length
    }
    return pieces
}

/** Joins sealed pieces back into one file's bytes. */
private fun joinPieces(pieces: List<ByteArray>): ByteArray {
    /** Collects the joined framing. */
    val out = ByteArrayOutputStream()
    DataOutputStream(out).use { data ->
        for (piece in pieces) {
            data.writeInt(piece.size)
            data.write(piece)
        }
    }
    return out.toByteArray()
}

/** Records how many bytes the current thread allocated between each mark. */
private class PieceAllocations {
    /** Bytes allocated when the last mark or reset ran. */
    private var last: Long = allocatedSoFar()

    /** Bytes allocated since the mark before, one entry for each mark. */
    val costs: MutableList<Long> = mutableListOf()

    /** Starts a fresh measurement, dropping earlier entries. */
    fun reset() {
        last = allocatedSoFar()
        costs.clear()
    }

    /** Records the allocation since the last mark or reset. */
    fun mark() {
        /** The counter's value now. */
        val now: Long = allocatedSoFar()
        costs.add(now - last)
        last = now
    }

    /** The largest allocation between two marks. */
    fun largest(): Long = costs.maxOrNull() ?: 0L
}

/** Output stream that accepts [limit] bytes and then throws, as a write cut off at that byte. */
private class CutAfter(
    /** Stream that really writes the file. */
    private val inner: OutputStream,
    /** Bytes this stream lets through before throwing. */
    private val limit: Int,
) : OutputStream() {
    /** Bytes passed on so far. */
    private var done: Int = 0

    override fun write(byte: Int) {
        if (done >= limit) {
            throw IOException("the write was cut off")
        }
        inner.write(byte)
        done += 1
    }

    override fun write(buffer: ByteArray, offset: Int, length: Int) {
        if (done >= limit) {
            throw IOException("the write was cut off")
        }
        /** Bytes this call may pass on before the cut. */
        val allowed: Int = minOf(length, limit - done)
        if (allowed > 0) {
            inner.write(buffer, offset, allowed)
            done += allowed
        }
        if (allowed < length) {
            throw IOException("the write was cut off")
        }
    }

    override fun close() = inner.close()
}

/** Cases of the kept list's piece format and its bounds. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderHeldListPiecesTest {
    @get:Rule
    val scratch: TemporaryFolder = TemporaryFolder()

    /** The list's file class over [directory] with the scramble stand-in seal. */
    private fun files(
        directory: File,
        pieceBytes: Int = HELD_PIECE_TARGET_BYTES,
        seal: (ByteArray) -> ByteArray? = ::scramble,
        unseal: (ByteArray) -> ByteArray? = ::unscramble,
        openInput: (File) -> InputStream = { file -> file.inputStream() },
        openOutput: (File) -> OutputStream = { file -> file.outputStream() },
    ): MusicFolderHeldListFiles = MusicFolderHeldListFiles(
        directory = directory,
        seal = seal,
        unseal = unseal,
        openInput = openInput,
        openOutput = openOutput,
        pieceBytes = pieceBytes,
    )

    /** A million invented rows are written and read back equal, and every piece stays within the measured bar. */
    @Test(timeout = 300_000L)
    fun aMillionRowsRoundTripWithinThePieceBar() {
        /** Temporary folder for the million-row list. */
        val directory: File = scratch.newFolder()
        /** Allocation between pieces while writing. */
        val writeCosts = PieceAllocations()
        /** Allocation between pieces while reading. */
        val readCosts = PieceAllocations()
        /** The file class with tracked stand-in sealing. */
        val listFiles = files(
            directory = directory,
            seal = { clear ->
                /** Sealed bytes as the real seal would size them. */
                val sealed = standInSeal(clear)
                writeCosts.mark()
                sealed
            },
            unseal = { sealed ->
                /** Clear bytes as the real open would give them. */
                val clear = standInUnseal(sealed)
                readCosts.mark()
                clear
            },
        )
        /** The million rows to write. */
        val rows = SyntheticRows(MILLION_ROWS, FOLDER_A)
        writeCosts.reset()
        assertTrue(listFiles.write(FOLDER_A, rows, sealed = true))
        writeCosts.mark()
        readCosts.reset()
        /** The million rows read back. */
        val read: List<Pair<String, String>> = listFiles.read(FOLDER_A).tracks
        println(
            "million rows: largest write piece ${writeCosts.largest()} bytes, " +
                "largest read piece ${readCosts.largest()} bytes",
        )
        assertTrue("write allocated ${writeCosts.largest()} between pieces", writeCosts.largest() <= MOST_BYTES_PER_PIECE)
        assertTrue("read allocated ${readCosts.largest()} between pieces", readCosts.largest() <= MOST_BYTES_PER_PIECE)
        assertEquals(MILLION_ROWS, read.size)
        for (song in 0 until MILLION_ROWS) {
            assertEquals(rows[song], read[song])
        }
    }

    /** Moving, leaving out, doubling, taking from another file and cutting short all make the list read as empty. */
    @Test(timeout = 30_000L)
    fun everyKindOfPieceDamageIsNoticed() {
        /** Temporary folder of the first folder's list. */
        val directory: File = scratch.newFolder()
        /** The file class using several small pieces. */
        val listFiles = files(directory = directory, pieceBytes = SMALL_PIECE_BYTES)
        /** The rows of the first list. */
        val rows: List<Pair<String, String>> = rowsUnder(FOLDER_A, SMALL_ROWS)
        assertTrue(listFiles.write(FOLDER_A, rows, sealed = true))
        /** The only file in the folder. */
        val file: File = directory.listFiles()!!.single()
        /** The undamaged piece framing. */
        val original: List<ByteArray> = piecesOf(file)
        assertTrue("the small case made several pieces, not ${original.size}", original.size >= 3)
        /** Writes [pieces] as the held file and asserts the read notices the damage. */
        fun damagedIsEmpty(pieces: List<ByteArray>) {
            file.writeBytes(joinPieces(pieces))
            assertEquals(emptyList<Pair<String, String>>(), listFiles.read(FOLDER_A).tracks)
        }
        /** Pieces of one moved and one left out of place. */
        val moved: MutableList<ByteArray> = original.toMutableList()
        /** The first piece held while the second replaces it. */
        val first: ByteArray = moved[0]
        moved[0] = moved[1]
        moved[1] = first
        damagedIsEmpty(moved)
        /** Pieces with one left out. */
        val leftOut: MutableList<ByteArray> = original.toMutableList()
        leftOut.removeAt(1)
        damagedIsEmpty(leftOut)
        /** Pieces with one doubled. */
        val doubled: MutableList<ByteArray> = original.toMutableList()
        doubled.add(1, original[1])
        damagedIsEmpty(doubled)
        /** The undamaged bytes put back before the cut-short case. */
        val undamaged: ByteArray = joinPieces(original)
        file.writeBytes(undamaged)
        file.writeBytes(undamaged.copyOfRange(0, undamaged.size / 2))
        assertEquals(emptyList<Pair<String, String>>(), listFiles.read(FOLDER_A).tracks)
        /** A second folder's pieces, to take one piece from. */
        val otherDirectory: File = scratch.newFolder()
        /** The file class of the second folder. */
        val otherFiles = files(directory = otherDirectory, pieceBytes = SMALL_PIECE_BYTES)
        assertTrue(otherFiles.write(FOLDER_B, rowsUnder(FOLDER_B, SMALL_ROWS), sealed = true))
        /** The second folder's pieces. */
        val otherPieces: List<ByteArray> = piecesOf(otherDirectory.listFiles()!!.single())
        /** Pieces with one taken from the second folder's file. */
        val fromOtherFolder: MutableList<ByteArray> = original.toMutableList()
        fromOtherFolder[1] = otherPieces[1]
        damagedIsEmpty(fromOtherFolder)
        /** A third dir holding an older write of the same folder's list. */
        val olderDirectory: File = scratch.newFolder()
        /** The file class of the older write. */
        val olderFiles = files(directory = olderDirectory, pieceBytes = SMALL_PIECE_BYTES)
        assertTrue(olderFiles.write(FOLDER_A, rowsUnder(FOLDER_A, SMALL_ROWS), sealed = true))
        /** The older write's pieces. */
        val olderPieces: List<ByteArray> = piecesOf(olderDirectory.listFiles()!!.single())
        /** Pieces with one taken from the older file of the same folder. */
        val fromAnotherFile: MutableList<ByteArray> = original.toMutableList()
        fromAnotherFile[1] = olderPieces[1]
        damagedIsEmpty(fromAnotherFile)
    }

    /** A write whose second piece is not sealed leaves the list from before readable. */
    @Test(timeout = 30_000L)
    fun aWriteCutOffBeforeTheEndLeavesTheListFromBefore() {
        /** Temporary folder of the list. */
        val directory: File = scratch.newFolder()
        /** The file class that writes the list from before. */
        val good = files(directory = directory, pieceBytes = SMALL_PIECE_BYTES)
        /** The list from before. */
        val before: List<Pair<String, String>> = rowsUnder(FOLDER_A, SMALL_ROWS)
        assertTrue(good.write(FOLDER_A, before, sealed = true))
        /** Seals seen by the cut-off write. */
        var seals: Int = 0
        /** The file class whose second seal returns nothing, as a key store that stops answering. */
        val cutOff = MusicFolderHeldListFiles(
            directory = directory,
            seal = { clear ->
                seals += 1
                if (seals >= 2) null else scramble(clear)
            },
            unseal = ::unscramble,
            pieceBytes = SMALL_PIECE_BYTES,
        )
        /** The list that would replace the list from before. */
        val after: List<Pair<String, String>> = rowsUnder(FOLDER_B, SMALL_ROWS)
        assertFalse(cutOff.write(FOLDER_A, after, sealed = true))
        assertEquals(before, good.read(FOLDER_A).tracks)
    }

    /** Cutting a write at any byte leaves the list from before readable. */
    @Test(timeout = 30_000L)
    fun aWriteCutOffAtEveryByteLeavesTheListFromBefore() {
        /** Temporary folder of the list. */
        val directory: File = scratch.newFolder()
        /** The file class that writes the list from before. */
        val good = files(directory = directory, pieceBytes = SMALL_PIECE_BYTES)
        /** The list from before. */
        val before: List<Pair<String, String>> = rowsUnder(FOLDER_A, SMALL_ROWS)
        assertTrue(good.write(FOLDER_A, before, sealed = true))
        /** Rows of the new list. */
        val after: List<Pair<String, String>> = rowsUnder(FOLDER_B, SMALL_ROWS)
        /** A separate dir where the new list is written whole to learn its bytes. */
        val wholeDirectory: File = scratch.newFolder()
        /** The file class of the whole new write. */
        val whole = files(directory = wholeDirectory, pieceBytes = SMALL_PIECE_BYTES)
        assertTrue(whole.write(FOLDER_A, after, sealed = true))
        /** The complete new file's bytes. */
        val newBytes: ByteArray = wholeDirectory.listFiles()!!.single().readBytes()
        assertTrue("the new list is more than one byte", newBytes.size > 1)
        for (cut in 0 until newBytes.size) {
            /** The file class whose stream stops after [cut] bytes. */
            val cutOff = files(
                directory = directory,
                pieceBytes = SMALL_PIECE_BYTES,
                openOutput = { file -> CutAfter(file.outputStream(), cut) },
            )
            assertFalse("write cut at $cut", cutOff.write(FOLDER_A, after, sealed = true))
            assertEquals("old list after a write cut at $cut", before, good.read(FOLDER_A).tracks)
        }
    }

    /** An old file's bytes are not read as a list, and the next write makes it again. */
    @Test(timeout = 30_000L)
    fun anOldFileIsMadeAgain() {
        /** Temporary folder of the list. */
        val directory: File = scratch.newFolder()
        /** The file class under test. */
        val listFiles = files(directory = directory)
        /** Rows of the old file. */
        val rows: List<Pair<String, String>> = rowsUnder(FOLDER_A, 3)
        assertTrue(listFiles.write(FOLDER_A, rows, sealed = true))
        /** The one file in the folder. */
        val file: File = directory.listFiles()!!.single()
        /** The old format's clear bytes: count, then each id and path. */
        val oldClear = ByteArrayOutputStream()
        DataOutputStream(oldClear).use { out ->
            out.writeInt(rows.size)
            for ((uri, path) in rows) {
                out.writeUTF(DocumentsContract.getDocumentId(Uri.parse(uri)))
                out.writeUTF(path)
            }
        }
        file.writeBytes(scramble(oldClear.toByteArray()))
        assertEquals(emptyList<Pair<String, String>>(), listFiles.read(FOLDER_A).tracks)
        assertTrue(listFiles.write(FOLDER_A, rows, sealed = true))
        assertEquals(rows, listFiles.read(FOLDER_A).tracks)
    }

    /** One file is opened each way, and the writer makes one write per piece rather than one for the whole list. */
    @Test(timeout = 30_000L)
    fun writingAndReadingOpenOneFileEachAndWriteEachPiece() {
        /** Temporary folder of the list. */
        val directory: File = scratch.newFolder()
        /** Opens, writes and bytes of the write side. */
        val writeIo = CountedIo()
        /** Opens, reads and bytes of the read side. */
        val readIo = CountedIo()
        /** The file class under counting seams. */
        val listFiles = files(
            directory = directory,
            pieceBytes = SMALL_PIECE_BYTES,
            seal = ::standInSeal,
            unseal = ::standInUnseal,
            openInput = { file -> readIo.opens += 1; CountingInput(file.inputStream(), readIo) },
            openOutput = { file -> writeIo.opens += 1; CountingOutput(file.outputStream(), writeIo) },
        )
        /** Rows written. */
        val rows: List<Pair<String, String>> = rowsUnder(FOLDER_A, SMALL_ROWS)
        assertTrue(listFiles.write(FOLDER_A, rows, sealed = true))
        assertEquals(rows, listFiles.read(FOLDER_A).tracks)
        assertTrue("writes ${writeIo.writes}", writeIo.writes > 1)
        assertTrue("reads ${readIo.reads}", readIo.reads > 1)
        assertEquals(1, writeIo.opens)
        assertEquals(1, readIo.opens)
    }

    /** An unchanged list leaves the old file as it was and keeps no temporary file. */
    @Test(timeout = 30_000L)
    fun anUnchangedListIsNotWrittenAgain() {
        /** Temporary folder of the list. */
        val directory: File = scratch.newFolder()
        /** The file class under test. */
        val listFiles = files(directory = directory, pieceBytes = SMALL_PIECE_BYTES)
        /** Rows written once. */
        val rows: List<Pair<String, String>> = rowsUnder(FOLDER_A, SMALL_ROWS)
        assertTrue(listFiles.write(FOLDER_A, rows, sealed = true))
        /** The only file in the folder. */
        val file: File = directory.listFiles()!!.single()
        /** The file's bytes before the unchanged walk. */
        val beforeBytes: List<Byte> = file.readBytes().toList()
        /** The file's last change before the unchanged walk. */
        val beforeModified: Long = file.lastModified()
        /** The file's stamp read from the file itself. */
        val before: HeldListStamp = listFiles.stamp(FOLDER_A)!!
        /** What the unchanged write answers. */
        val after: HeldListStamp? = listFiles.writeIfChanged(FOLDER_A, rows, sealed = true, before = before)
        assertEquals(before, after)
        assertEquals(beforeBytes, file.readBytes().toList())
        assertEquals(beforeModified, file.lastModified())
        assertFalse(File(directory, file.name + ".next").exists())
        assertEquals(1, directory.listFiles()!!.size)
    }

    /** A killed write that left its temporary file leaves the old list whole and the next write replaces it. */
    @Test(timeout = 30_000L)
    fun aKillInTheMiddleLeavesTheOldList() {
        /** Temporary folder of the list. */
        val directory: File = scratch.newFolder()
        /** The file class under test. */
        val listFiles = files(directory = directory, pieceBytes = SMALL_PIECE_BYTES)
        /** The list from before. */
        val before: List<Pair<String, String>> = rowsUnder(FOLDER_A, SMALL_ROWS)
        assertTrue(listFiles.write(FOLDER_A, before, sealed = true))
        /** The only file in the folder. */
        val file: File = directory.listFiles()!!.single()
        /** The old list's bytes. */
        val oldBytes: List<Byte> = file.readBytes().toList()
        /** The new list a killed write was part way through. */
        val after: List<Pair<String, String>> = rowsUnder(FOLDER_B, SMALL_ROWS)
        /** A whole write of the new list, to cut part way. */
        val wholeDirectory: File = scratch.newFolder()
        /** The file class of the whole new write. */
        val whole = files(directory = wholeDirectory, pieceBytes = SMALL_PIECE_BYTES)
        assertTrue(whole.write(FOLDER_A, after, sealed = true))
        /** The new file's complete bytes. */
        val newBytes: ByteArray = wholeDirectory.listFiles()!!.single().readBytes()
        // A killed process leaves its temporary file behind and never renames it over the old list.
        File(directory, file.name + ".next").writeBytes(newBytes.copyOfRange(0, newBytes.size / 2))
        assertEquals(oldBytes, file.readBytes().toList())
        assertEquals(before, listFiles.read(FOLDER_A).tracks)
        assertTrue(listFiles.write(FOLDER_A, after, sealed = true))
        assertFalse(File(directory, file.name + ".next").exists())
        assertEquals(after, listFiles.read(FOLDER_A).tracks)
    }

    /** Unusual document ids and names come back exactly the same in clear and sealed lists. */
    @Test(timeout = 60_000L)
    fun unusualNamesAreReadBackTheSame() {
        /** The folder parsed as a tree address. */
        val tree: Uri = Uri.parse(FOLDER_A)
        /** One row built as the provider builds an address. */
        fun row(id: String, path: String): Pair<String, String> =
            DocumentsContract.buildDocumentUriUsingTree(tree, id).toString() to path
        /** A very long ASCII name. */
        val longAscii = "a".repeat(20_000) + ".flac"
        /** A long name of characters that take several bytes each. */
        val longUnicode = "🎵é%".repeat(2_000) + ".opus"
        /** Rows with percent signs, emoji, quoting, newlines and long text. */
        val rows: List<Pair<String, String>> = listOf(
            row("primary:Music/Artist %20/🎵 #1 ?.flac", "Artist %20/🎵 #1 ?.flac"),
            row("percent%25%20name%2F", "100% done/50% off.flac"),
            row("emoji-🎵-é-😀", "Dossier 🎵/Été 😀.flac"),
            row("escaped \"quote\" \\ back\nline\ttab", "escaped \"quote\" \\ back\nline\ttab.flac"),
            row("document-00000000", "100% folded/very " + longAscii),
            row("unicode-long", "long/" + longUnicode),
            row("audio:123", "123.flac"),
        )
        /** The same rows in packed columns, which write their ids from parts. */
        val builder = PackedTracksBuilder()
        for ((uri, path) in rows) {
            builder.add(
                uri = uri,
                displayPath = path,
                sizeBytes = 1_000L,
                modifiedMs = 1_700_000_000_000L,
                name = path.substringAfterLast('/'),
                unit = FOLDER_A,
            )
        }
        /** The packed view of [rows]. */
        val packed = PackedFileList(builder.snapshot())
        /** The plain rows keep the order they were given. */
        val plainExpected: List<Pair<String, String>> = rows
        /** The packed rows are written in path order. */
        val packedExpected: List<Pair<String, String>> = packed.toList()
        for (sealed in listOf(false, true)) {
            for ((source, expected) in listOf(rows to plainExpected, packed to packedExpected)) {
                /** Temporary folder of this list. */
                val directory: File = scratch.newFolder()
                /** The file class under test. */
                val listFiles = files(directory = directory)
                assertTrue(listFiles.write(FOLDER_A, source, sealed = sealed))
                assertEquals(expected, listFiles.read(FOLDER_A).tracks)
            }
        }
    }

    /** Writing and reading time grows with the number of rows, not much faster than the rows do. */
    @Test(timeout = 120_000L)
    fun theTimeToWriteAndReadGrowsWithTheRows() {
        /** Temporary folder of the timed list. */
        val directory: File = scratch.newFolder()
        /** The file class under test. */
        val listFiles = files(directory = directory)
        /** One round trip over [count] rows, timed in nanoseconds. */
        fun timed(count: Int): Long {
            /** Rows of the timed round trip. */
            val rows = SyntheticRows(count, FOLDER_A)
            /** Processor time when the round trip began. */
            val began: Long = keptListThreadNanos()
            assertTrue(listFiles.write(FOLDER_A, rows, sealed = true))
            assertEquals(count, listFiles.read(FOLDER_A).tracks.size)
            return keptListThreadNanos() - began
        }
        /** Rows of the smaller timed list. */
        var count: Int = FIRST_TIMED_ROWS
        /** Doublings tried so far. */
        var doublings = 0
        while ((1..TIMED_SIZING_RUNS).minOf { timed(count) } < LEAST_TIMED_NANOS) {
            count += count
            doublings += 1
            check(doublings <= MOST_TIMED_DOUBLINGS) { "the work never took $LEAST_TIMED_NANOS ns: $count rows" }
        }
        repeat(TIMED_WARM_UPS) { timed(count * TIMED_SCALE) }
        /** Ratios of the larger round trip to the smaller, in interleaved pairs. */
        val ratios: List<Double> = List(TIMED_PAIRS) { pair ->
            /** Time of the size run first in this pair. */
            val first: Long = timed(if (pair % 2 == 0) count else count * TIMED_SCALE)
            /** Time of the size run second in this pair. */
            val second: Long = timed(if (pair % 2 == 0) count * TIMED_SCALE else count)
            if (pair % 2 == 0) second.toDouble() / first else first.toDouble() / second
        }
        /** Average of the middle pairs, dropping the smallest and largest. */
        val ratio: Double = ratios.sorted().subList(1, TIMED_PAIRS - 1).average()
        println("kept list write and read: $count rows to ${count * TIMED_SCALE} took $ratio times as long")
        assertTrue("$ratio times as long for $TIMED_SCALE times the rows", ratio <= MOST_TIMED_RATIO)
    }
}
