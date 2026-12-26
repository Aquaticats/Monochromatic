// The heap a kept list of a million songs holds while it is written and read back, beside the bars of
// RestartFromKeptListHeapTest and MillionSongsHeapTest.

// What:     `package dev.monochromatic.musicplayer` places this case beside the kept list writer and reader.
// Why:      the list's file class and the heap helpers are internal to the app package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `File` names a path on disk.
// Why:      the case writes its kept list into a folder of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as path from 'node:path';
// ```
import java.io.File

// What:     `assertEquals` compares the row count written with the row count read.
// Why:      a short list would not measure the million rows claimed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

// What:     `assertTrue` checks the heap ceilings.
// Why:      each case states its bound.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ok } from "node:assert";
// ```
import org.junit.Assert.assertTrue

// What:     `Rule` marks a helper set up around each case.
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

// What:     `TemporaryFolder` makes a folder that is removed after the case.
// Why:      no case leaves files behind.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mkdtemp } from 'node:fs/promises';
// ```
import org.junit.rules.TemporaryFolder

// What:     `RunWith` picks what runs the class.
// Why:      Android classes need Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment setting
// ```
import org.junit.runner.RunWith

// What:     `RobolectricTestRunner` runs cases on Android classes without a device.
// Why:      `Uri` and `DocumentsContract` are Android classes.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom, for Android
// ```
import org.robolectric.RobolectricTestRunner

/** Songs of the library: the number the player promises. */
private const val SONGS: Int = 1_000_000

/** Bytes a song that writing a million-row list may leave behind. */
private const val WRITE_CEILING: Long = 8L

/** Bytes a song the kept list may rest in; the provider ceiling of `RestartFromKeptListHeapTest`. */
private const val RESTING_CEILING: Long = 165L

/** Bytes a song the kept list may hold at once; the provider ceiling of `RestartFromKeptListHeapTest`. */
private const val PEAK_CEILING: Long = 170L

/** Folder address the invented rows belong to. */
private const val FOLDER: String = "content://dev.probe.files.docs/tree/heap"

/** Builds the packed rows of [count] invented songs as a walk hands them to the folder's owner. */
private fun packedRows(count: Int): PackedTracks {
    /** The rows with each pair made only when it is read. */
    val source = SyntheticRows(count, FOLDER)
    /** The builder collecting them. */
    val builder = PackedTracksBuilder()
    for (song in 0 until count) {
        val (uri, path) = source[song]
        builder.add(
            uri = uri,
            displayPath = path,
            sizeBytes = 1_000L + song,
            modifiedMs = 1_700_000_000_000L + song,
            name = path.substringAfterLast('/'),
            unit = FOLDER,
        )
    }
    return builder.snapshot()
}

/** Cases of the heap a million-row kept list is written and read within. */
@RunWith(RobolectricTestRunner::class)
class KeptListHeapTest {
    /** Temporary folder for the kept list file. */
    @get:Rule
    val scratch: TemporaryFolder = TemporaryFolder()

    /** Writing adds no list, and reading fills one packed list inside the neighbour bars. */
    @Test(timeout = 300_000L)
    fun aMillionRowListIsWrittenAndReadWithinTheHeapBar() {
        /** Directory holding the kept list file. */
        val directory: File = scratch.newFolder()
        /** The file class with a stand-in seal of the same size change as AES-GCM. */
        val files = MusicFolderHeldListFiles(directory = directory, seal = ::standInSeal, unseal = ::standInUnseal)
        /** Heap counted from here over the empty test process. */
        val states = States("kept list heap", SONGS)
        /** The walk's packed rows, let go before the list is read back. */
        var rows: PackedTracks? = packedRows(SONGS)
        val built: Long = states.settled("packed rows built")
        /** Live heap before writing. */
        val beforeWrite: Long = liveHeapBytes()
        run {
            /** The rows being written, scoped so they are let go before the read. */
            val writing: PackedTracks = rows ?: error("the rows were built")
            assertTrue("the kept list was written", files.write(FOLDER, PackedFileList(writing), sealed = true))
        }
        /** Bytes a song writing left behind. */
        val added: Long = (liveHeapBytes() - beforeWrite) / SONGS
        val written: Long = states.settled("kept list written")
        println("kept list heap: built $built, written $written, write added $added bytes a song")
        assertTrue("writing added $added bytes a song", added <= WRITE_CEILING)
        // The input rows go, so the read's own list is counted alone.
        rows = null
        System.gc()
        /** The list read back from the kept file. */
        val held: HeldList = files.read(FOLDER)
        val readResting: Long = states.settled("kept list read")
        val peak: Long = states.peak
        println("kept list heap: read rests in $readResting bytes a song, peak $peak")
        assertEquals(SONGS, held.tracks.size)
        assertTrue("the built rows held $built bytes a song", built <= RESTING_CEILING)
        assertTrue("the read list rested in $readResting bytes a song", readResting <= RESTING_CEILING)
        assertTrue("the kept list held $peak bytes a song at once", peak <= PEAK_CEILING)
    }
}
