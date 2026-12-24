// What opening a page of one folder allocates, keeps and takes on the calling thread, at four page lengths.
// It runs only when MUSIC_PLAYER_PAGE_PROBE names a results file.
package dev.monochromatic.musicplayer.millionlist

import dev.monochromatic.musicplayer.FakeAudioEngine
import dev.monochromatic.musicplayer.LibraryRows
import dev.monochromatic.musicplayer.PackedTracksBuilder
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.allocatedBytes
import dev.monochromatic.musicplayer.core.PageEntry
import dev.monochromatic.musicplayer.core.PageFollower
import dev.monochromatic.musicplayer.core.PageTracks
import dev.monochromatic.musicplayer.core.headingAtOrBefore
import dev.monochromatic.musicplayer.core.selectableRowsOf
import dev.monochromatic.musicplayer.core.PageEntries
import dev.monochromatic.musicplayer.core.PlayerHostModel
import dev.monochromatic.musicplayer.core.paginate
import dev.monochromatic.musicplayer.core.TrackRowLineSource
import dev.monochromatic.musicplayer.core.buildLibrary
import dev.monochromatic.musicplayer.core.currentPositionOf
import dev.monochromatic.musicplayer.core.pageIdentityOf
import dev.monochromatic.musicplayer.core.playingPlaceIn
import dev.monochromatic.musicplayer.core.playingRowOrderOf
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

private const val ROUNDS: Int = 3

@RunWith(RobolectricTestRunner::class)
class PageChangeProbeTest {
    private val report: String = System.getenv("MUSIC_PLAYER_PAGE_PROBE") ?: ""

    private fun say(line: String) {
        File(report).appendText(line + "\n")
    }

    private fun heapInUse(): Long {
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    private fun measure(count: Int, albums: Boolean) {
        val builder = PackedTracksBuilder()
        for (index in 0..count) {
            val album: String = if (albums) "Album %06d/".format(index / 12) else ""
            builder.add(
                uri = "content://music/%07d".format(index),
                displayPath = if (index == count) "Other/one.flac" else "Big/${album}song %07d.flac".format(index),
                sizeBytes = 1L,
                modifiedMs = 1L,
                unit = "unit",
            )
        }
        val built = buildLibrary(LibraryRows(builder.snapshot()))
        // What laying every page out adds to building the library, which its worker does.
        val laying: Long = System.nanoTime()
        for (page in paginate(built.displayPaths)) {
            (page.entries as PageEntries).layout
        }
        say("count=$count albums=$albums paginate and lay out ${(System.nanoTime() - laying) / 1_000_000} ms")
        val controller = PlayerController(FakeAudioEngine())
        controller.openBuilt(built, feedSearch = false)
        controller.playIndex(count - 1)
        repeat(ROUNDS) { round ->
            controller.selectPage(1)
            val kept: MutableList<Any> = ArrayList(8)
            val before: Long = heapInUse()
            val times = StringBuilder()
            var bytes = 0L
            fun step(name: String, block: () -> Unit) {
                val start: Long = System.nanoTime()
                val made: Long = allocatedBytes(block)
                times.append(" %s=%.2fms/%dB".format(name, (System.nanoTime() - start) / 1e6, made))
                bytes += made
            }
            step("select") { controller.selectPage(0) }
            val items: List<PageEntry> = controller.uiState.pageItems
            step("rows") {
                kept.add(PlayerHostModel.rowEntriesFor("Big", items, null, "{ext}", withSupportingLines = false))
            }
            @Suppress("UNCHECKED_CAST")
            val rows = kept.last() as List<dev.monochromatic.musicplayer.core.TrackListEntry>
            step("lines") { kept.add(TrackRowLineSource.forPage(items, "{ext}") { null }) }
            step("playing") {
                val order: List<Int> = playingRowOrderOf("Big", items)
                kept.add(order)
                kept.add(playingPlaceIn(items, order, count - 1))
            }
            step("pane") {
                val follower = PageFollower()
                kept.add(follower.numberOf(pageIdentityOf(rows)))
                follower.staysOnThePage()
                kept.add(follower)
                val position: Int = currentPositionOf(rows, count - 1)!!
                kept.add(headingAtOrBefore(rows, position))
                kept.add(selectableRowsOf(rows))
                // A screen of rows around the playing one, as the list lays them out.
                for (at in (position - 19).coerceAtLeast(0)..position) {
                    kept.add(rows[at])
                }
                kept.add(PageTracks(items, controller.urisSnapshot()))
            }
            val after: Long = heapInUse()
            say("count=$count albums=$albums round=$round allocated=$bytes kept=${after - before}$times")
        }
    }

    @Test
    fun whatAPageChangeCosts() {
        assumeTrue(report.isNotEmpty())
        for (count in listOf(100, 10_000, 100_000, 1_000_000)) {
            measure(count, albums = false)
            measure(count, albums = true)
        }
    }
}
