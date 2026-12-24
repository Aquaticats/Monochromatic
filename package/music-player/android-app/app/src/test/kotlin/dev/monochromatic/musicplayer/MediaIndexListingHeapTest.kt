// Holds the heap the app keeps for one song after a listing of the media index to a ceiling: the library the
// controller shows, what Search keeps to answer with, the source's own answer and the two process-wide maps. A second
// list of the songs, the source's or the scan's, goes over it. The counts are taken on the host's JVM, not on ART.

package dev.monochromatic.musicplayer

import android.os.Looper
import dev.monochromatic.musicplayer.core.TrackSignatures
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Songs in the invented listing. */
private const val SONGS: Int = 100_000

/**
 * The most heap one song may take after a device listing, taken from runs of this test with room for the
 * collector's own noise and for a machine that counts a few per cent higher. While the listing and the scan each
 * held a list of their own it took more.
 */
private const val DEVICE_BYTES_PER_SONG_CEILING: Long = 445L

/**
 * The same for a folder listed from the media index. Its addresses are longer, and the two process-wide maps hold
 * each as a string. While the listing held its own list, or the scan copied it into a second one, it took more.
 */
private const val FOLDER_BYTES_PER_SONG_CEILING: Long = 545L

/** The heap a listing of the media index leaves held. */
@RunWith(RobolectricTestRunner::class)
class MediaIndexListingHeapTest {
    /** Empties the process-wide maps, so no earlier test's entries are counted or shared. */
    @Before
    fun forget() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
    }

    /** Returns the bytes of heap in use after full collections. */
    private fun heapInUse(): Long {
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    // Built in its own function, so no local of the test's frame goes on holding a part of it.
    /** Scans and returns everything that holds the songs. */
    private fun held(scan: () -> ListedScan): Array<ListedScan?> {
        val scanned: ListedScan = scan()
        assertEquals(SONGS, scanned.answer!!.size)
        assertEquals(SONGS, scanned.controller.urisSnapshot().size)
        return arrayOf(scanned)
    }

    // As in TrackHeapTest, the count is what letting the songs go frees.
    /** Counts the bytes a song that [scan] leaves held. */
    private fun bytesPerSong(scan: () -> ListedScan): Long {
        installListing(0 until SONGS)
        val songs: Array<ListedScan?> = held(scan)
        val with: Long = heapInUse()
        songs[0]!!.search.close()
        songs[0] = null
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        shadowOf(Looper.getMainLooper()).idle()
        return (with - heapInUse()) / SONGS
    }

    /** The whole-device listing keeps no second list. */
    @Test
    fun aListingOfTheDeviceHoldsAHundredThousandSongsOnce() {
        val perSong: Long = bytesPerSong(::scanTheDevice)
        println("heap a device listing holds per song: $perSong bytes")
        assertTrue("a device listing holds $perSong bytes a song", perSong <= DEVICE_BYTES_PER_SONG_CEILING)
    }

    /** The chosen folder's listing from the media index keeps no second list. */
    @Test
    fun aListingOfAFolderHoldsAHundredThousandSongsOnce() {
        val perSong: Long = bytesPerSong(::scanTheIndexedFolder)
        println("heap an index listing holds per song: $perSong bytes")
        assertTrue("an index listing holds $perSong bytes a song", perSong <= FOLDER_BYTES_PER_SONG_CEILING)
    }
}
