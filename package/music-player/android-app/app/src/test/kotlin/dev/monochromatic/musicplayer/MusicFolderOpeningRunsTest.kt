// An opening of the folder's file that comes in several runs gives what one answer would have given.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs of a list that takes three runs. */
private const val SONGS: Int = RUST_ROWS_AT_ONCE * 2 + 1

/** Path of the song at [song] below the folder. */
private fun openedPathOf(song: Int): String = "%05d.flac".format(song)

/** Run [run] of an opening whose every song is measured, with the last one the last place. */
private fun openingRun(run: Int): MusicFolderEventResult =
    MusicFolderEventResult().also { event ->
        val from: Int = run * RUST_ROWS_AT_ONCE
        val rows: Int = minOf(RUST_ROWS_AT_ONCE, SONGS - from)
        event.kind = 1
        event.paths = Array(rows) { row -> openedPathOf(from + row) }
        event.sizes = LongArray(rows) { row -> 1L + from + row }
        event.timesNanos = LongArray(rows) { 1_000_000L }
        event.gains = FloatArray(rows) { 0.5f }
        event.durations = DoubleArray(rows) { 60.0 }
        event.kinds = ByteArray(rows) { 2 }
        event.peaks = FloatArray(rows) { Float.NaN }
        event.moreFollows = from + rows < SONGS
        event.lastPath = openedPathOf(SONGS - 1)
    }

private const val ANSWER_WAIT_SECONDS: Long = 60L

/** Rust's side that answers with one opening and then waits, as an open folder does, until released. */
private class OneOpening : MusicFolderNativeCalls {
    private val runs = ArrayDeque(List(keptListRunCount(SONGS), ::openingRun))
    private val applied = CountDownLatch(1)
    private val released = CountDownLatch(1)

    /** Waits until the owner asks for the answer after the opening, so the opening is applied. */
    fun awaitApplied() {
        assertTrue("the opening was not applied", applied.await(ANSWER_WAIT_SECONDS, TimeUnit.SECONDS))
    }

    override fun create(store: MusicFolderCache): Long = 1L

    override fun release(handle: Long) = released.countDown()

    override fun nextEvent(handle: Long): MusicFolderEventResult? {
        val next: MusicFolderEventResult? = runs.removeFirstOrNull()
        if (next != null) {
            return next
        }
        applied.countDown()
        released.await()
        return null
    }

    override fun newLookFiles(): Long = 1L

    override fun addLookFiles(files: Long, paths: Array<String>, sizes: LongArray, timesNanos: LongArray): Boolean = true

    override fun look(handle: Long, files: Long, ended: Boolean) = Unit

    override fun dropLookFiles(files: Long) = Unit

    override fun flush(handle: Long) = Unit

    override fun recordMeasured(handle: Long, level: MusicFolderMeasuredLevel) = Unit

    override fun writeListeningState(handle: Long, trackUri: String, positionSeconds: Double, writtenAtNanos: Long) = Unit
}

/** A long kept list is applied run by run and ends as one list, every level and the last place. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderOpeningRunsTest {
    private fun ownerOf(known: MusicFolderKnownLevels, native: OneOpening): MusicFolderOwner = MusicFolderOwner(
        facadeFor = { folder ->
            MusicFolderCacheFacade(ApplicationProvider.getApplicationContext(), Uri.parse(folder), native)
        },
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

    @Test
    fun everyRunOfAnOpeningStandsInTheListTheLevelsAndTheLastPlace() {
        val tree: Uri = listedTree()
        val known = MusicFolderKnownLevels(later = { action -> action() })
        val native = OneOpening()
        val owner: MusicFolderOwner = ownerOf(known, native)
        val place = owner.lastPlaceOf(tree.toString())
        val listed = owner.listOf(tree.toString())
        native.awaitApplied()
        val list: List<Pair<String, String>> = listed.getCompleted()
        assertEquals(SONGS, list.size)
        for ((uri, _) in list) {
            assertEquals(0.5f, known.trackOf(uri)?.gain)
        }
        assertEquals(list.last().first, place.getCompleted()?.trackUri)
        val facts: Map<String, FileFacts> = owner.takeFileFacts(tree.toString())
        assertEquals(SONGS, facts.size)
        assertEquals(SONGS.toLong(), facts.getValue(list.last().second).sizeBytes)
        owner.follow { null }
    }

    @Test
    fun aWalkNamesTheRunsOfAProviderWhoseAddressesNoPathGives() {
        val tree: Uri = DocumentsContract.buildTreeDocumentUri("invented.documents", "root")
        val known = MusicFolderKnownLevels(later = { action -> action() })
        val native = OneOpening()
        val owner: MusicFolderOwner = ownerOf(known, native)
        owner.follow { tree.toString() }
        native.awaitApplied()
        val found = PackedTracksBuilder()
        for (song in 0 until SONGS) {
            val address: String = DocumentsContract.buildDocumentUriUsingTree(tree, "opaque-$song").toString()
            found.add(uri = address, displayPath = "%05d.flac".format(song), sizeBytes = 1L + song, modifiedMs = 1L)
        }
        val rows: PackedTracks = found.snapshot()
        owner.offerWalk(tree.toString(), FolderWalkResult(LibraryRows(rows), emptyList(), true)) { tree.toString() }
        for (at in 0 until SONGS) {
            assertEquals(0.5f, known.trackOf(rows.uriAt(at))?.gain)
        }
        assertEquals(rows.uriAt(SONGS - 1), owner.lastPlaceOf(tree.toString()).getCompleted()?.trackUri)
        owner.follow { null }
    }
}
