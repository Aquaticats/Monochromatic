// Counts what the kept list of a folder costs in file opens, write calls, bytes and time at three list sizes.
// It runs only when MUSIC_PLAYER_HELD_LIST_PROBE names a results file.

// What:     `package dev.monochromatic.musicplayer` places the probe beside the kept list it measures.
// Why:      the list's file class and its helpers are internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `File` names a path on disk.
// Why:      the probe writes its results line and temporary list files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from 'node:fs';
// ```
import java.io.File

// What:     `assertEquals` compares the row count written with the row count read.
// Why:      the probe must not report a list that came back short.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

// What:     `assumeTrue` skips the probe when no results file is named.
// Why:      the probe takes minutes and runs only when asked.
//
// In TS you'd write (pseudocode):
// ```ts
// test.skipIf(condition)
// ```
import org.junit.Assume.assumeTrue

// What:     `Test` marks the measured case.
// Why:      Gradle runs only marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "vitest";
// ```
import org.junit.Test

// What:     `RunWith` picks the test runner.
// Why:      document addresses need Android classes under Robolectric.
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

/** Bytes a bigger list is measured at. */
private const val MANY: Int = 100_000

/** Bytes an enormous list is measured at. */
private const val MILLION: Int = 1_000_000

/** Folder address the invented rows belong to. */
private const val PROBE_FOLDER: String = "content://dev.probe.files.docs/tree/probe"

/** Counts the kept list of [size] invented rows written and read back. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderHeldListProbeTest {
    /** Results file named by the environment, or empty when the probe is not asked for. */
    private val report: String = System.getenv("MUSIC_PLAYER_HELD_LIST_PROBE") ?: ""

    /** Appends one line to the results file. */
    private fun say(line: String) {
        File(report).appendText(line + "\n")
    }

    /** The `size` invented rows in the order the app writes them. */
    private fun rowsOf(size: Int): List<Pair<String, String>> {
        /** Tree address the rows are document addresses under. */
        val tree = android.net.Uri.parse(PROBE_FOLDER)
        return List(size) { song ->
            /** The document's own id, short like an opaque provider's. */
            val id: String = "document-%08d".format(song)
            android.provider.DocumentsContract.buildDocumentUriUsingTree(tree, id).toString() to
                "Artist %04d/Album %02d/Song %08d.flac".format(song / 120, song / 12 % 10, song)
        }
    }

    /** Measures one list size once, writing and reading it with the counting seams. */
    private fun measure(size: Int, round: Int) {
        /** Temporary folder for this measured list. */
        val directory = File(java.nio.file.Files.createTempDirectory("held-probe-$size").toFile().absolutePath)
        /** Written and read counts for this list. */
        val writeIo = CountedIo()
        /** Written and read counts for this list. */
        val readIo = CountedIo()
        /** The list class under the counting seams. */
        val files = MusicFolderHeldListFiles(
            directory = directory,
            seal = ::standInSeal,
            unseal = ::standInUnseal,
            openInput = { file -> readIo.opens += 1; CountingInput(file.inputStream(), readIo) },
            openOutput = { file -> writeIo.opens += 1; CountingOutput(file.outputStream(), writeIo) },
        )
        /** Rows to write; they are let go before the read is timed. */
        var rows: List<Pair<String, String>>? = rowsOf(size)
        /** Time the write took, in milliseconds. */
        val writeStarted: Long = System.nanoTime()
        /** Whether the list was written. */
        val written: Boolean = files.write(PROBE_FOLDER, rows!!, sealed = true)
        /** Time the write took, in milliseconds. */
        val writeMs: Long = (System.nanoTime() - writeStarted) / 1_000_000L
        assertEquals(true, written)
        rows = null
        System.gc()
        /** Time the read took, in milliseconds. */
        val readStarted: Long = System.nanoTime()
        /** The list read back. */
        val read: List<Pair<String, String>> = files.read(PROBE_FOLDER).tracks
        /** Time the read took, in milliseconds. */
        val readMs: Long = (System.nanoTime() - readStarted) / 1_000_000L
        assertEquals(size, read.size)
        say(
            "run=$round size=$size writeMs=$writeMs writeOpens=${writeIo.opens} writes=${writeIo.writes} " +
                "writeBytes=${writeIo.bytes} readMs=$readMs readOpens=${readIo.opens} readBytes=${readIo.bytes}",
        )
        directory.deleteRecursively()
    }

    /** Measures the three required list sizes, each once. */
    @Test
    fun whatKeptListsCost() {
        assumeTrue(report.isNotEmpty())
        // A prepared machine keeps an earlier run's results file; this run starts it fresh.
        File(report).writeText("")
        measure(size = 100, round = 1)
        measure(size = MANY, round = 1)
        measure(size = MILLION, round = 1)
    }
}
