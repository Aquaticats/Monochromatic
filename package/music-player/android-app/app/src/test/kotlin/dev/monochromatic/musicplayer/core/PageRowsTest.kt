// The rows made on demand are the rows the folder index gave when they were all made at once.
package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.random.Random

/** Folder and file names that sort apart from their bytes, and segments the folder index drops. */
private val SEGMENTS: List<String> = listOf(
    "a", "A", "b", "é", "E", "Disc 10", "Disc 2", "周", "😀", "a b", "a-b", ".hidden", "7", "#",
    ".", "..", "", "tab\there",
)

/** Names the folder index keeps, so that most libraries are laid out by the page's own walk. */
private val PLAIN: List<String> = SEGMENTS.filter { segment -> segment != "." && segment != ".." && segment != "" }

private const val TRACKS: Int = 300
private const val SEEDS: Int = 40

@RunWith(RobolectricTestRunner::class)
class PageRowsTest {
    private fun libraryOf(random: Random, segments: List<String>): List<String> = List(TRACKS) {
        List(random.nextInt(1, 4)) { segments.random(random) }.joinToString("/")
    }

    private fun madeAtOnce(label: String, entries: List<PageEntry>): List<TrackListEntry> = trackListEntries(
        folder = pageFolderFor(folderTitle = label, pageItems = entries),
        currentIndexInLibrary = null,
        withSupportingLines = false,
    )

    private fun check(names: List<String>) {
        for (page in paginate(names)) {
            val expected: List<TrackListEntry> = madeAtOnce(page.label, page.entries)
            val rows: List<TrackListEntry> = PlayerHostModel.rowEntriesFor(
                folderTitle = page.label,
                pageItems = page.entries,
                currentIndex = null,
                trackRowsTemplate = "",
                withSupportingLines = false,
            )
            val differs: Int = (0 until maxOf(expected.size, rows.size))
                .firstOrNull { expected.getOrNull(it) != rows.getOrNull(it) } ?: -1
            assertEquals(
                "page ${page.label} at $differs: ${expected.getOrNull(differs)} / ${rows.getOrNull(differs)} " +
                    page.entries.map { it.name }.take(30),
                expected,
                rows.toList(),
            )
            val order: List<Int> = expected.filterIsInstance<TrackListEntry.RowEntry>().map { it.row.indexInLibrary }
            val lazyOrder: List<Int> = playingRowOrderOf(page.label, page.entries)
            assertEquals(order, lazyOrder.toList())
            for (index in names.indices) {
                assertEquals(order.indexOf(index), lazyOrder.indexOf(index))
                assertEquals(currentPositionOf(expected, index), currentPositionOf(rows, index))
            }
            val selectable: List<Boolean> = selectableRowsOf(rows)
            for (position in expected.indices) {
                assertEquals(expected[position] is TrackListEntry.RowEntry, selectable[position])
                assertEquals(headingAtOrBefore(expected, position), headingAtOrBefore(rows, position))
            }
        }
    }

    @Test
    fun rowsAreThoseTheFolderIndexGives() {
        repeat(SEEDS) { seed ->
            check(libraryOf(Random(seed), PLAIN))
            check(libraryOf(Random(seed), SEGMENTS))
        }
    }

    @Test
    fun rowsOfTwoLibrariesAreNotEqualAndRowsOfOnePageAre() {
        val names: List<String> = listOf("Big/one.flac", "Big/two.flac")
        val page: PageEntries = paginate(names).single().entries as PageEntries
        assertEquals(PageRows(page), PageRows(page))
        assertNotEquals(PageRows(page), PageRows(paginate(names.toList()).single().entries as PageEntries))
    }

    @Test
    fun tracksWithoutAnAddressAreLeftOffTheEnd() {
        val page: List<PageEntry> = paginate(listOf("Big/one.flac", "Big/two.flac", "Big/three.flac")).single().entries
        val tracks = PageTracks(page, listOf("u0", "u1"))
        assertEquals(listOf("u0", "u1"), tracks.map { it.uri })
        assertEquals(1, tracks.positionOfTrack(1))
        assertEquals(-1, tracks.positionOfTrack(2))
    }

    @Test
    fun aFollowedPageKeepsItsNumberUntilAnotherPageShows() {
        fun tokensOf(vararg names: String): List<String> =
            pageIdentityOf(PageRows(paginate(names.toList()).single().entries as PageEntries))
        val follower = PageFollower()
        val first: Int = follower.numberOf(tokensOf("Big/one.flac"))
        assertEquals(false, follower.staysOnThePage())
        // The same page of a newer library keeps its number; a track added to it changes the number and stays.
        assertEquals(first, follower.numberOf(tokensOf("Big/one.flac")))
        assertNotEquals(first, follower.numberOf(tokensOf("Big/one.flac", "Big/two.flac")))
        assertEquals(true, follower.staysOnThePage())
        follower.numberOf(tokensOf("Other/one.flac"))
        assertEquals(false, follower.staysOnThePage())
    }
}
