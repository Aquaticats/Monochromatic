// What a listing of the media index puts into the columns of the packed list, which later steps read the signatures
// and the scan metadata from, and that volumes holding the same paths stay apart.

package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.TrackSignatures
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs in the invented listing: more than two batches, over two folders. */
private const val SONGS: Int = 1_300

/** Milliseconds in a second. */
private const val MILLIS: Long = 1_000L

/** The columns of a listing. */
@RunWith(RobolectricTestRunner::class)
class MediaIndexListingColumnsTest {
    /** Empties the process-wide maps. */
    @Before
    fun forget() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
    }

    /** Checks every row of [tracks] against the invented song its name says it is. */
    private fun assertColumns(tracks: List<Track>, unitOf: (Int) -> String) {
        val packed: PackedTracks = (tracks as PackedBacked).packed
        assertEquals(SONGS, packed.size)
        for (position in 0 until packed.size) {
            val name: String = packed.nameAt(position)
            val song: Int = name.removeSuffix(".flac").substringAfterLast(' ').toInt()
            assertEquals(listedNameOf(song), name)
            assertEquals(listedSizeOf(song), packed.sizeBytesAt(position))
            assertEquals((LISTED_FIRST_SECOND + song) * MILLIS, packed.modifiedMsAt(position))
            assertEquals(unitOf(song), packed.unitAt(position))
        }
    }

    /** The finished library of a device listing holds each row's size, time, volume and name. */
    @Test
    fun aDeviceListingFillsTheColumns() {
        val volumeOf: (Int) -> String = { song -> if (song % 2 == 0) "external_primary" else "1234-5678" }
        installListing(0 until SONGS, volumeOf)
        val scanned: ListedScan = scanTheDevice()
        assertColumns(scanned.library!!, volumeOf)
        assertColumns(scanned.answer!!, volumeOf)
    }

    /** The finished library of an index listing holds each row's size, time, tree and name. */
    @Test
    fun anIndexListingFillsTheColumns() {
        installListing(0 until SONGS)
        val scanned: ListedScan = scanTheIndexedFolder()
        assertColumns(scanned.library!!) { listedTree().toString() }
        assertColumns(scanned.answer!!) { listedTree().toString() }
    }

    /** Two volumes holding the same paths keep a row each, under its own address, in the order they were listed. */
    @Test
    fun twoVolumesWithTheSamePathsStayApart() {
        // Each song number is listed twice, so each path is on both volumes.
        val songs: List<Int> = listOf(0, 1, 2, 0, 1, 2)
        installListing(songs) { row -> if (row < 3) "external_primary" else "1234-5678" }
        val packed: PackedTracks = (scanTheDevice().library!! as PackedBacked).packed
        assertEquals(
            listOf(0, 3, 1, 4, 2, 5).map { row -> "content://media/external/audio/media/$row" },
            (0 until packed.size).map { position -> packed.uriAt(position) },
        )
        assertEquals(
            listOf("external_primary", "1234-5678", "external_primary", "1234-5678", "external_primary", "1234-5678"),
            (0 until packed.size).map { position -> packed.unitAt(position) },
        )
    }
}
