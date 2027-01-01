// The scan outcome owns the ingest's worker thread: complete releases it on success, and close releases it when the
// load fails or is cancelled after the hand-over.

package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.AppendedPathsAndAddresses
import dev.monochromatic.musicplayer.core.FinalLibrary
import dev.monochromatic.musicplayer.core.LibraryFeed
import dev.monochromatic.musicplayer.core.LibraryIngest
import dev.monochromatic.musicplayer.core.PathsAndAddresses
import dev.monochromatic.musicplayer.core.SearchService
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Songs of the list the completion case puts in place. */
private const val MILLION_ROWS: Int = 1_000_000

// A library of rows that counts each path read and on which thread it ran.
private class CountedPaths(private val rows: Int, private val caller: Thread) : PathsAndAddresses {
    /** Paths read on the thread that asked for the completion. */
    val readOnCaller: AtomicInteger = AtomicInteger(0)

    /** Paths read on every thread. */
    val readEverywhere: AtomicInteger = AtomicInteger(0)

    override val size: Int get() = rows

    override fun pathAt(position: Int): String {
        readEverywhere.incrementAndGet()
        if (Thread.currentThread() === caller) {
            readOnCaller.incrementAndGet()
        }
        return "Music/Rock/song.flac"
    }

    override fun uriAt(position: Int): String = "content://media/external/audio/media/$position"
}

/** Guards the shutdown of a scan outcome's ingest worker thread. */
class LibraryScannerOutcomeTest {
    /** Reads one Kotlin source file of the app, wherever Gradle starts the test JVM. */
    private fun source(relative: String): String {
        /** The source path below the Android app module. */
        val tail = "src/main/kotlin/dev/monochromatic/musicplayer/" + relative
        /** Candidate roots, from the app module down to the repository root. */
        val roots = listOf("", "app/", "package/music-player/android-app/", "package/music-player/android-app/app/")
        /** The first directory that holds the source file. */
        var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
        while (dir != null) {
            for (root in roots) {
                /** The source file under this candidate root. */
                val file = File(dir, root + tail)
                if (file.isFile) {
                    return file.readText()
                }
            }
            dir = dir.parentFile
        }
        error("the source file $tail was not found above ${System.getProperty("user.dir")}")
    }

    /** One finished ingest with the worker it owns. */
    private class Fixture {
        /** Search service the feed fills. */
        val service = SearchService(deliver = {})

        /** Single worker thread of the ingest. */
        val executor: ScheduledExecutorService = Executors.newSingleThreadScheduledExecutor()

        /** Ingest under test. */
        val ingest: LibraryIngest = LibraryIngest(
            feed = LibraryFeed(service, service.replaceLibrary(AppendedPathsAndAddresses())),
            install = { true },
            executor = executor,
        )

        /** Complete library the scan built. */
        val final: FinalLibrary = ingest.finish()

        /** Stops the Search service when the test ends. */
        fun close() {
            service.close()
            executor.shutdownNow()
        }
    }

    /** Closing an outcome whose complete never ran cancels the ingest executor. */
    @Test
    fun closingAnUncompletedOutcomeStopsTheIngestExecutor() {
        val fixture = Fixture()
        try {
            /** Outcome handed to a load that then failed before installing the library. */
            val outcome = ScanOutcome(fixture.ingest, fixture.final, emptyList())
            outcome.close()
            assertTrue("closing the outcome stops its ingest", fixture.executor.isShutdown)
        } finally {
            fixture.close()
        }
    }

    /** Completing the outcome shuts its executor down, and a later close is harmless. */
    @Test
    fun completingAnOutcomeStopsTheIngestExecutorAndCloseAfterIsHarmless() {
        val fixture = Fixture()
        try {
            /** Outcome whose library gets installed. */
            val outcome = ScanOutcome(fixture.ingest, fixture.final, emptyList())
            runBlocking { outcome.complete() }
            outcome.close()
            assertTrue("completing the outcome stops its ingest", fixture.executor.isShutdown)
        } finally {
            fixture.close()
        }
    }

    /** Putting a million-row list in place reads no row on the thread that installs it. */
    @Test
    fun puttingAMillionRowListInPlaceReadsNoRowOnTheCallingThread() {
        val fixture = Fixture()
        try {
            /** Paths of the list the scan puts in place. */
            val rows = CountedPaths(MILLION_ROWS, Thread.currentThread())
            // Replacing the library lets the feed stop at its first append while the shared-prefix pass still reads
            // every path, so the case counts the main thread's reads without building an index of a million paths.
            fixture.service.replaceLibrary(AppendedPathsAndAddresses())
            /** Outcome whose library gets installed. */
            val outcome = ScanOutcome(
                ingest = fixture.ingest,
                final = FinalLibrary(fixture.final.built, unfed = rows, inFoundOrder = rows),
                returned = emptyList(),
            )
            runBlocking { outcome.complete() }
            outcome.close()
            assertEquals("rows read on the calling thread", 0, rows.readOnCaller.get())
            assertTrue("rows read off it: ${rows.readEverywhere.get()}", rows.readEverywhere.get() >= MILLION_ROWS)
        } finally {
            fixture.close()
        }
    }

    /** Both load paths in PlaybackService release the outcome in a finally block. */
    @Test
    fun playbackServiceReleasesTheOutcomeInFinally() {
        /** PlaybackService source text. */
        val service: String = source("PlaybackService.kt")
        /** Number of finally blocks that close the scan outcome. */
        val releases: Int = Regex("""finally \{\s*outcome\.close\(\)""").findAll(service).count()
        assertEquals("each load path releases its scan outcome", 2, releases)
        assertFalse(
            "no caller reaches into the ingest to complete it directly",
            service.contains("outcome.ingest.complete"),
        )
        assertEquals("each load path calls complete on the outcome", 2, Regex("""outcome\.complete\(\)""").findAll(service).count())
        assertEquals(
            "each load path completes after the watcher installed the list",
            2,
            Regex("""val installed: Boolean = installs\.whole\(tracks\)""").findAll(service).count(),
        )
        assertFalse(
            "complete runs inside the install lambda on the main thread",
            service.contains(".also { outcome.complete() }"),
        )
    }
}
