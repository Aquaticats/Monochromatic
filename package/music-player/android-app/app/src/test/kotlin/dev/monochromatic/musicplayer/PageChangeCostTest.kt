// Changing pages must cost the same with a short page and a long one: a folder of a million songs is one page.
package dev.monochromatic.musicplayer

import androidx.compose.runtime.snapshots.Snapshot
import dev.monochromatic.musicplayer.core.BuiltLibrary
import dev.monochromatic.musicplayer.core.PageEntry
import dev.monochromatic.musicplayer.core.PlayerHostModel
import dev.monochromatic.musicplayer.core.PlayingPlace
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackRowLineSource
import dev.monochromatic.musicplayer.core.buildLibrary
import dev.monochromatic.musicplayer.core.currentPositionOf
import dev.monochromatic.musicplayer.core.pageIdentityOf
import dev.monochromatic.musicplayer.core.playingPlaceIn
import dev.monochromatic.musicplayer.core.playingRowOrderOf
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

private const val SHORT_PAGE: Int = 1_000
private const val LONG_PAGE: Int = 20_000

/** Tracks of one album folder, so that the long page has headings too. */
private const val ALBUM: Int = 10

/** What a page change may allocate more on the long page than on the short one. */
private const val MARGIN_BYTES: Long = 64L * 1024L

// A plain JVM test: it needs no Android, and so loads nothing into the sandbox where other tests weigh the heap.
class PageChangeCostTest {
    private fun libraryOf(count: Int, albums: Boolean, packed: Boolean): BuiltLibrary {
        val tracks: List<Track> = List(count) { index ->
            val album: String = if (albums && index >= ALBUM) "Album %05d/".format(index / ALBUM) else ""
            Track("u%07d".format(index), "Big/${album}song %07d.flac".format(index))
        } + Track("u-other", "Other/one.flac")
        if (!packed) {
            return buildLibrary(tracks)
        }
        // As the app holds it: one packed list, whose paths and addresses are made when asked.
        val builder = PackedTracksBuilder()
        for (track in tracks) {
            builder.add(
                uri = track.uri,
                displayPath = track.displayPath,
                sizeBytes = 1L,
                modifiedMs = 1L,
                unit = "unit",
            )
        }
        return buildLibrary(LibraryRows(builder.snapshot()))
    }

    /** What the host and the pane do when the long page is opened, and a screen of its rows. */
    private fun openPage(controller: PlayerController, playing: Int) {
        controller.selectPage(1)
        controller.selectPage(0)
        val items: List<PageEntry> = controller.uiState.pageItems
        val rows: List<TrackListEntry> = PlayerHostModel.rowEntriesFor(
            folderTitle = "Big",
            pageItems = items,
            currentIndex = null,
            trackRowsTemplate = "{ext}",
            withSupportingLines = false,
        )
        val lines: TrackRowLineSource = TrackRowLineSource.forPage(items, "{ext}") { null }
        val order: List<Int> = playingRowOrderOf("Big", items)
        val place: PlayingPlace = playingPlaceIn(items, order, playing)
        assertEquals(playing, place.entry?.index)
        val position: Int = currentPositionOf(rows, playing)!!
        assertEquals(playing, (rows[position] as TrackListEntry.RowEntry).row.indexInLibrary)
        val identity: List<String> = pageIdentityOf(rows)
        assertEquals("row:song 0000000", identity[0])
        assertEquals("{ext}", lines.lineOf(playing))
    }

    private fun costOf(count: Int, albums: Boolean, packed: Boolean): Long {
        val controller = PlayerController(FakeAudioEngine())
        controller.openBuilt(libraryOf(count, albums, packed), feedSearch = false)
        controller.playIndex(count - 1)
        // Once unmeasured, so that classes and caches are loaded.
        openPage(controller, count - 1)
        val made: Long = allocatedBytes { openPage(controller, count - 1) }
        // Compose holds every state written outside a composition until the writes are announced, and with it this
        // controller and its library, which a later test that weighs the heap would see go.
        Snapshot.sendApplyNotifications()
        return made
    }

    @Test
    fun openingALongPageAllocatesAsLittleAsAShortOne() {
        for (packed in listOf(false, true)) {
            for (albums in listOf(false, true)) {
                val short: Long = costOf(SHORT_PAGE, albums, packed)
                val long: Long = costOf(LONG_PAGE, albums, packed)
                println("page change bytes packed=$packed albums=$albums short=$short long=$long")
                assertTrue(
                    "packed=$packed albums=$albums: $short bytes at $SHORT_PAGE tracks, $long at $LONG_PAGE",
                    long < short + MARGIN_BYTES,
                )
            }
        }
    }
}
