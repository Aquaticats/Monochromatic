// What one step of one row of the song list reads from the chosen folder's levels: how many runs of measures start,
// how many songs are looked up by address, how many addresses are built and how many are decoded.

package dev.monochromatic.musicplayer

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.PageTracks
import dev.monochromatic.musicplayer.core.buildLibrary
import dev.monochromatic.musicplayer.core.pageScrollPasses
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs of the invented chosen folder, enough that one screen shows some rows. */
private const val SONGS: Int = 100

/** Rows the invented screen shows at once. */
private const val VISIBLE: Int = 10

/** Bytes each invented song has. */
private const val SONG_BYTES: Long = 1_000L

/** Time each invented song has, in milliseconds. */
private const val SONG_MODIFIED_MS: Long = 1_700_000_000_000L

/** Length each invented song has. */
private const val SONG_SECONDS: Double = 180.0

/** Linear peak that makes a known song level. */
private const val SONG_PEAK: Float = 0.25f

/** Gain that makes a known song level. */
private const val SONG_GAIN: Float = 0.5f

/** Kind of a whole measurement. */
private const val WHOLE_MEASUREMENT_KIND: Byte = 2

/** Longest wait for one scheduled window to finish. */
private const val WAIT_LIMIT_MS: Long = 10_000L

/** Folder that stays open without sending answers of its own, so the case controls the levels it knows. */
private class QuietFolder : MusicFolderFacade {
    private val answers: Channel<Any> = Channel(Channel.UNLIMITED)

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? = runBlocking { answers.receiveCatching().getOrNull() as? MusicFolderAnswer }

    override fun look(walk: FolderWalkResult) = Unit

    override fun trackUriOf(path: String): String = path

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun close() {
        answers.trySend(Unit)
        answers.close()
    }
}

/** Counts what one scroll step reads from the folder's levels while the packed rows hold them. */
@RunWith(RobolectricTestRunner::class)
class ScrollMeasureReadsTest {
    private val context: Context = ApplicationProvider.getApplicationContext()

    private val tree: Uri =
        DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    private val folder: String = tree.toString()

    private val displayed: List<String> = (0 until SONGS).map { song -> "Song %03d.flac".format(song) }

    private val uris: List<String> =
        displayed.map { path -> DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$path").toString() }

    /** Counts rows compared, songs looked up, addresses built and decoded, and runs read. */
    private val counts: RowCompareCounter = RowCompareCounter()

    /** The levels of the folder, with the app's list installed. */
    private val known: MusicFolderKnownLevels = MusicFolderKnownLevels { action -> action() }.also { made ->
        made.changed = { changed -> MeasureInvalidation.report(changed) }
    }

    private var owner: MusicFolderOwner? = null

    /** Builds the packed list with all levels known and opens the folder as the process owner. */
    private fun openTheFolder(): PackedTracks {
        LibraryRoot.save(context, tree)
        context.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        /** The folder owner the process's readers find. */
        val made = MusicFolderOwner(
            facadeFor = { _ -> QuietFolder() },
            gains = object : MusicFolderGains {
                override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

                override fun forget(uris: List<String>) = Unit
            },
            writes = object : MusicFolderWrites {
                override fun switched(folder: String?) = Unit

                override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

                override fun worked(folder: String) = Unit
            },
            control = { task -> task.run() },
            known = known,
        )
        owner = made
        MusicFolderProcessOwner.replaceForTests(made)
        made.follow(chosen = { folder })
        /** Builder of the packed rows the app's page shows. */
        val builder = PackedTracksBuilder()
        for (song in 0 until SONGS) {
            builder.add(
                uri = uris[song],
                displayPath = displayed[song],
                sizeBytes = SONG_BYTES,
                modifiedMs = SONG_MODIFIED_MS,
                unit = folder,
            )
        }
        /** The packed list whose rows hold the levels. */
        val packed: PackedTracks = builder.snapshot(counts)
        known.adopt(packed)
        known.opened(
            folder,
            uris.associateWith { uri ->
                KnownTrack(gain = SONG_GAIN, kind = WHOLE_MEASUREMENT_KIND, peak = SONG_PEAK, seconds = SONG_SECONDS)
            },
            failed = false,
        )
        return packed
    }

    @After
    fun putBack() {
        owner?.follow(chosen = { null })
        MusicFolderProcessOwner.replaceForTests(null)
        LibraryRoot.clear(context)
        MeasureInvalidation.take()
    }

    /** Runs the scroll scheduler with real measure reads and returns the measures it published. */
    private fun readThroughScrolls(
        page: PageTracks,
        onEach: suspend (sendWindow: suspend (Pair<Int, Int>) -> Unit) -> Unit,
    ) {
        runBlocking {
            withTimeout(WAIT_LIMIT_MS) {
                /** Windows the test sends, one scroll step at a time. */
                val windows: Channel<Pair<Int, Int>> = Channel(Channel.UNLIMITED)
                /** Measures published so far, which the next window reads as known. */
                val published: MutableMap<String, dev.monochromatic.musicplayer.core.TrackMeasure> = LinkedHashMap()
                /** Counts how many window steps have finished their screen read and read-ahead scheduling. */
                val aheadCalls = AtomicInteger(0)
                /** Reads the scheduler asks for. */
                val runs = CopyOnWriteArrayList<String>()
                /** Scheduler under test. */
                val scheduler = launch {
                    pageScrollPasses(
                        windows = windows.receiveAsFlow(),
                        tracks = page,
                        known = { published },
                        read = { tracks, start, count ->
                            runs += "read start=$start count=$count"
                            TrackMeasures.readMeasures(context, tracks, start, count)
                        },
                        readAhead = { _, _, _ ->
                            aheadCalls.incrementAndGet()
                            emptyMap()
                        },
                        publish = { updates -> published.putAll(updates) },
                        log = {},
                    )
                }
                /** Waits until the scheduler has handled a window and launched its read ahead. */
                suspend fun waitForAhead(target: Int) {
                    val deadline = System.nanoTime() + WAIT_LIMIT_MS * 1_000_000L
                    while (aheadCalls.get() < target) {
                        check(System.nanoTime() < deadline) { "the scroll scheduler did not reach window $target; reads=$runs" }
                        kotlinx.coroutines.yield()
                    }
                }
                onEach { window ->
                    val target = aheadCalls.get() + 1
                    windows.send(window)
                    waitForAhead(target)
                }
                windows.close()
                scheduler.join()
            }
        }
    }

    /** Prints the counts of one measured scroll step under a stable label. */
    private fun printCounts(label: String) {
        println(
            "PERF scroll-read-counts $label runsRead=${counts.runsRead} songsLookedUp=${counts.songsLookedUp} " +
                "addressesBuilt=${counts.addressesBuilt} addressesDecoded=${counts.addressesDecoded} " +
                "rowsCompared=${counts.count}",
        )
    }

    /** A step of one row reads only the row that came into view, and scrolling back reads nothing again. */
    @Test(timeout = 60_000L)
    fun oneRowStepReadsOnlyTheNewRowAndNeverAgainAReadOne() {
        /** The packed list whose rows hold the levels. */
        val packed: PackedTracks = openTheFolder()
        /** The library built over the packed rows. */
        val built = buildLibrary(LibraryRows(packed))
        /** The page's tracks over the library's addresses. */
        val page = PageTracks(items = built.pages.first().entries, uris = built.uris)
        readThroughScrolls(page) { sendWindow ->
            sendWindow(0 to VISIBLE)
            counts.clear()
            sendWindow(1 to VISIBLE)
            printCounts("one-row-down")
            assertEquals("one new row starts one run", 1, counts.runsRead)
            assertEquals("no song is looked up by address", 0, counts.songsLookedUp)
            assertEquals("no address is decoded", 0, counts.addressesDecoded)
            assertTrue("only the new row's address is built, was ${counts.addressesBuilt}", counts.addressesBuilt <= 2)

            counts.clear()
            sendWindow(2 to VISIBLE)
            printCounts("second-row-down")
            assertEquals("one new row starts one run", 1, counts.runsRead)
            assertEquals("no song is looked up by address", 0, counts.songsLookedUp)
            assertEquals("no address is decoded", 0, counts.addressesDecoded)
            assertTrue("only the new row's address is built, was ${counts.addressesBuilt}", counts.addressesBuilt <= 2)

            counts.clear()
            sendWindow(1 to VISIBLE)
            printCounts("one-row-back")
            assertEquals("a row already read starts no run", 0, counts.runsRead)
            assertEquals("no song is looked up by address", 0, counts.songsLookedUp)
            assertEquals("no address is decoded", 0, counts.addressesDecoded)
        }
    }
}
