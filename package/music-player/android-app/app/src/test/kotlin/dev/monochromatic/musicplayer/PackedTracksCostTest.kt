// What a packed track list costs: heap bytes a track for each of the three kinds of addresses, and the time to
// build one and to find a track in it beside the list the app holds today.

package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.compareByCodePoint
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

private const val TRACKS: Int = 100_000

private const val BYTES_PER_TRACK_CEILING: Long = 100L

/** Characters of the invented opaque id. */
private const val OPAQUE_ID_LENGTH: Int = 44

/** How many times faster than today's a lookup by address must at least be. */
private const val FIND_ADVANTAGE: Int = 10

/** Heap a track, and time, of the packed list. */
@RunWith(RobolectricTestRunner::class)
class PackedTracksCostTest {
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    private fun pathOf(index: Int): String =
        "Artist %04d/Album %02d/%02d - A Track Titlé %07d.flac".format(index / 120, index / 12 % 10, index % 12, index)

    private fun storageUri(index: Int): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/" + pathOf(index)).toString()

    private fun mediaUri(index: Int): String = "content://media/external/audio/media/${1_000_000 + index}"

    /** An id as Android's own download provider gives it: a number behind a fixed beginning. */
    private fun numberedUri(index: Int): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "msf:${1_000_000_000 + index}").toString()

    /** An id that says nothing about the name and is no number, so its text has to be held. */
    private fun opaqueUri(index: Int): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "%0${OPAQUE_ID_LENGTH}x".format(index)).toString()

    private fun packed(uriOf: (Int) -> String): PackedTracks {
        val builder = PackedTracksBuilder()
        for (index in 0 until TRACKS) {
            builder.add(uri = uriOf(index), displayPath = pathOf(index), sizeBytes = index.toLong(), modifiedMs = 1L)
        }
        return builder.snapshot()
    }

    private fun heapInUse(): Long {
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    /** The whole list, every row's levels set, takes at most [BYTES_PER_TRACK_CEILING] a track. */
    private fun heapStaysUnderTheCeiling(kind: String, idText: Int = 0, uriOf: (Int) -> String) {
        /** An id that has to be held is held once, on top of everything else. */
        val ceiling: Long = BYTES_PER_TRACK_CEILING + idText
        // Once before counting, so classes and caches the first build loads are not counted.
        packed(uriOf)
        val before: Long = heapInUse()
        val list: PackedTracks = packed(uriOf)
        for (position in 0 until list.size) {
            list.setKnown(position, KnownTrack(gain = 0.5f, kind = 2, peak = 0.9f, seconds = 200.5))
        }
        val perTrack: Long = (heapInUse() - before) / TRACKS
        println("packed heap per track, $kind: $perTrack bytes")
        assertTrue("one track takes $perTrack bytes of heap ($kind)", perTrack <= ceiling)
        assertEquals(TRACKS, list.size)
    }

    @Test
    fun aPhoneStorageTrackTakesLittleHeap() = heapStaysUnderTheCeiling("phone storage") { storageUri(it) }

    @Test
    fun aMediaLibraryTrackTakesLittleHeap() = heapStaysUnderTheCeiling("media library") { mediaUri(it) }

    @Test
    fun aNumberedIdTrackTakesLittleHeap() = heapStaysUnderTheCeiling("numbered id") { numberedUri(it) }

    @Test
    fun anOpaqueIdTrackCostsItsIdOnTop() =
        heapStaysUnderTheCeiling("opaque id of $OPAQUE_ID_LENGTH", OPAQUE_ID_LENGTH) { opaqueUri(it) }

    private fun timed(block: () -> Unit): Long {
        val start: Long = System.nanoTime()
        block()
        return System.nanoTime() - start
    }

    /**
     * Today's way and the packed way take turns, and the best round of each is compared: finding a track by an
     * address made from its path reads about seventeen rows instead of all of them. The other figures are printed.
     */
    @Test
    fun findingATrackByItsAddressDoesNotReadTheList() {
        val list: PackedTracks = packed(::storageUri)
        val addresses: List<String> = List(TRACKS) { position -> list.uriAt(position) }
        val last: String = String(addresses.last().toCharArray())
        var today = Long.MAX_VALUE
        var here = Long.MAX_VALUE
        repeat(20) {
            today = minOf(today, timed { assertEquals(TRACKS - 1, addresses.indexOf(last)) })
            here = minOf(here, timed { assertEquals(TRACKS - 1, list.positionOfUri(last)) })
        }
        println("find the last of $TRACKS: today $today ns, packed $here ns")
        assertTrue("today $today ns, packed $here ns", here * FIND_ADVANTAGE < today)
    }

    @Test
    fun buildingSortingAndFindingAreTimed() {
        val tracks: List<Track> = List(TRACKS) { index -> Track(uri = mediaUri(index), displayPath = pathOf(index)) }
        val shuffled: List<Track> = tracks.shuffled(kotlin.random.Random(7))
        repeat(3) { round ->
            val sortToday: Long = timed {
                shuffled.sortedWith { left, right -> compareByCodePoint(left.displayPath, right.displayPath) }
            }
            var list: PackedTracks? = null
            val builder = PackedTracksBuilder()
            val addPacked: Long = timed {
                shuffled.forEach { track ->
                    builder.add(uri = track.uri, displayPath = track.displayPath, sizeBytes = 1L, modifiedMs = 1L)
                }
            }
            val sortPacked: Long = timed { list = builder.snapshot() }
            val findHeld: Long = timed { assertEquals(TRACKS - 1, list!!.positionOfUri(tracks.last().uri)) }
            println("round $round: today's sort $sortToday ns, packed add $addPacked ns, packed sort $sortPacked ns, " +
                "find a media row $findHeld ns")
            val sortArrivedInOrder: Long = timed {
                val ordered = PackedTracksBuilder()
                tracks.forEach { track ->
                    ordered.add(uri = track.uri, displayPath = track.displayPath, sizeBytes = 1L, modifiedMs = 1L)
                }
                ordered.snapshot()
            }
            println("round $round: add and sort of a listing already in path order $sortArrivedInOrder ns")
            assertEquals(tracks.first(), list!![0])
        }
    }
}
