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
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs of a list that takes three runs. */
private const val SONGS: Int = OPENED_ROWS_AT_ONCE * 2 + 1

/** The opening of [SONGS] songs, each measured, with the last one the last played. */
private fun opening(): MusicFolderEventResult =
    MusicFolderEventResult().also { event ->
        event.kind = 1
        event.paths = Array(SONGS) { song -> "%05d.flac".format(song) }
        event.sizes = LongArray(SONGS) { song -> 1L + song }
        event.timesNanos = LongArray(SONGS) { 1_000_000L }
        event.gains = FloatArray(SONGS) { 0.5f }
        event.durations = DoubleArray(SONGS) { 60.0 }
        event.kinds = ByteArray(SONGS) { 2 }
        event.peaks = FloatArray(SONGS) { Float.NaN }
        event.lastPath = event.paths.last()
    }

/** Rust's side that answers with one opening and then ends. */
private class OneOpening : MusicFolderNativeCalls {
    private var event: MusicFolderEventResult? = opening()

    override fun create(store: MusicFolderCache): Long = 1L

    override fun release(handle: Long) = Unit

    override fun nextEvent(handle: Long): MusicFolderEventResult? = event.also { event = null }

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
    private fun ownerOf(known: MusicFolderKnownLevels): MusicFolderOwner = MusicFolderOwner(
        facadeFor = { folder ->
            MusicFolderCacheFacade(ApplicationProvider.getApplicationContext(), Uri.parse(folder), OneOpening())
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
        startAnswerThread = { task -> task.run() },
    )

    @Test
    fun everyRunOfAnOpeningStandsInTheListTheLevelsAndTheLastPlace() {
        val tree: Uri = listedTree()
        val known = MusicFolderKnownLevels(later = { action -> action() })
        val owner: MusicFolderOwner = ownerOf(known)
        val place = owner.lastPlaceOf(tree.toString())
        val list: List<Pair<String, String>> = owner.listOf(tree.toString()).getCompleted()
        assertEquals(SONGS, list.size)
        for ((uri, _) in list) {
            assertEquals(0.5f, known.trackOf(uri)?.gain)
        }
        assertEquals(list.last().first, place.getCompleted()?.trackUri)
        val facts: Map<String, FileFacts> = owner.takeFileFacts(tree.toString())
        assertEquals(SONGS, facts.size)
        assertEquals(SONGS.toLong(), facts.getValue(list.last().second).sizeBytes)
    }

    @Test
    fun aWalkNamesTheRunsOfAProviderWhoseAddressesNoPathGives() {
        val tree: Uri = DocumentsContract.buildTreeDocumentUri("invented.documents", "root")
        val known = MusicFolderKnownLevels(later = { action -> action() })
        val owner: MusicFolderOwner = ownerOf(known)
        owner.follow { tree.toString() }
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
    }
}
