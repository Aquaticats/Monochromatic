// How long building a packed track list takes beside what the app does today for the same rows: the two take turns in
// one program, and the best round of each is compared.

package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.TrackSignatures
import dev.monochromatic.musicplayer.core.buildLibrary
import dev.monochromatic.musicplayer.core.compareByCodePoint
import dev.monochromatic.musicplayer.core.mergeSortedTracks
import dev.monochromatic.musicplayer.core.paginate
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.random.Random

/** The plan's small library. */
private const val SMALL: Int = 10_000

/** Enough rows out of order for a sort to show. */
private const val MANY: Int = 200_000

/**
 * By how much the best round of the packed side may stand over today's at the small library, in percent. Measured on
 * 2026-12-24 in runs of this test alone, today's best round moved between 2.8 and 3.7 ms and the packed one between
 * 3.4 and 3.8 ms; before the list was made faster the packed one took 17 ms, seven times today's. With this much
 * room the test catches the list becoming several times slower again; it does not show that it is no slower, which
 * the gated probe's figures do.
 */
private const val SMALL_NOISE_PERCENT: Int = 50

/** A hundred percent. */
private const val WHOLE_PERCENT: Int = 100

/** Turns each side takes at the small library; the best counts, so a pause in one round decides nothing. */
private const val SMALL_ROUNDS: Int = 100

/**
 * Turns each side takes at the sort; the quickest counts.
 *
 * The first turn runs before Java has compiled the sorting and shows nearly no advantage (1.10 to 1.28 times as fast).
 * In five runs of this test alone on a rented machine with 8 processors on 2027-01-01 the advantage stood at 3.0 to
 * 3.2 from the third turn on. Beside the other tests of the suite compiling takes longer: three turns were too few
 * there, and the test failed once without any change to the sorting.
 */
private const val MANY_ROUNDS: Int = 12

/** How many times faster than today's sort the packed one must at least be. */
private const val SORT_ADVANTAGE: Int = 2

/** Time of building the packed list beside today's. */
@RunWith(RobolectricTestRunner::class)
class PackedTracksBuildSpeedTest {
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    /** Twelve tracks to an album and ten albums to an artist. */
    private fun pathOf(index: Int): String =
        "Artist %04d/Album %02d/%02d - A Track Titlé %07d.flac".format(index / 120, index / 12 % 10, index % 12, index)

    /** The address the folder walk gives the file at [path]. */
    private fun addressOf(path: String): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$path").toString()

    private fun timed(block: () -> Unit): Long {
        val start: Long = System.nanoTime()
        block()
        return System.nanoTime() - start
    }

    /** The levels measured for one track. */
    private val levels: KnownTrack = KnownTrack(gain = 0.5f, kind = 2, peak = 0.9f, seconds = 200.5)

    /**
     * What the app does today with rows whose addresses are made: the folder walk's two maps and a [Track] for each
     * row, the library's lists and pages, and the measured levels of a library that was measured.
     */
    private fun today(paths: Array<String>, addresses: Array<String>): Int {
        val tracks: List<Track> = List(paths.size) { index ->
            val address: String = addresses[index]
            Track(uri = address, displayPath = paths[index])
        }
        /** The library's lists and pages. */
        val pages: Int = buildLibrary(mergeSortedTracks(emptyList(), tracks)).pages.size
        val known = MusicFolderKnownLevels { action -> action() }
        known.switched("folder")
        known.opened("folder", tracks.associate { it.uri to levels }, failed = false)
        return pages
    }

    /** The same rows into the packed list, its measured levels and its pages. */
    private fun packed(paths: Array<String>, addresses: Array<String>): Int {
        val builder = PackedTracksBuilder()
        for (index in paths.indices) {
            // The folder walk hands the file's own name over, so it is cut here as today's side cuts it.
            builder.add(uri = addresses[index], displayPath = paths[index], sizeBytes = index.toLong(),
                modifiedMs = index.toLong(), name = paths[index].substringAfterLast('/'), unit = "tree")
        }
        val list: PackedTracks = builder.snapshot()
        for (position in list.indices) {
            list.setKnown(position, levels)
        }
        val shown: List<String> = object : AbstractList<String>() {
            override val size: Int get() = list.size

            override fun get(index: Int): String = list.pathAt(index)
        }
        return paginate(shown).size
    }

    /**
     * Making the addresses is the same work on both sides. It is several times the rest and its time wanders, so it
     * is done once before and left out of both: the side that is slower with it is the side that is slower without.
     */
    @Test
    fun tenThousandTracksAreBuiltAboutAsFastAsToday() {
        val paths: Array<String> = Array(SMALL) { pathOf(it) }
        val addresses: Array<String> = Array(SMALL) { addressOf(paths[it]) }
        var before = Long.MAX_VALUE
        var here = Long.MAX_VALUE
        var pagesBefore = 0
        var pagesHere = 0
        repeat(SMALL_ROUNDS) {
            TrackSignatures.clear()
            TrackCacheMetadata.clear()
            before = minOf(before, timed { pagesBefore = today(paths, addresses) })
            here = minOf(here, timed { pagesHere = packed(paths, addresses) })
        }
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        println("build $SMALL: today $before ns, packed $here ns")
        assertEquals(pagesBefore, pagesHere)
        assertTrue("today $before ns, packed $here ns", here * WHOLE_PERCENT <= before * (WHOLE_PERCENT + SMALL_NOISE_PERCENT))
    }

    /** Rows that arrive in no order are put in path order in much less time than today's sort of the same paths. */
    @Test
    fun rowsOutOfOrderAreSortedFasterThanToday() {
        val paths: Array<String> = Array(MANY) { pathOf(it) }
        paths.shuffle(Random(7))
        val addresses: Array<String> = Array(MANY) { addressOf(paths[it]) }
        var before = Long.MAX_VALUE
        var here = Long.MAX_VALUE
        repeat(MANY_ROUNDS) {
            var sorted: List<String> = emptyList()
            before = minOf(before, timed {
                sorted = paths.asList().sortedWith { left, right -> compareByCodePoint(left, right) }
            })
            val builder = PackedTracksBuilder()
            for (index in paths.indices) {
                builder.add(uri = addresses[index], displayPath = paths[index], sizeBytes = 1L, modifiedMs = 1L)
            }
            var list: PackedTracks? = null
            here = minOf(here, timed { list = builder.snapshot() })
            println("sort $MANY shuffled, quickest so far: today $before ns, packed $here ns")
            assertEquals(sorted.first(), list!!.pathAt(0))
            assertEquals(sorted.last(), list!!.pathAt(MANY - 1))
        }
        println("sort $MANY shuffled: today $before ns, packed $here ns")
        assertTrue("today $before ns, packed $here ns", here * SORT_ADVANTAGE < before)
    }
}
