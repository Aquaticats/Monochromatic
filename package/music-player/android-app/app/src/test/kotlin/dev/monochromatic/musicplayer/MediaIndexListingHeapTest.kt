// Holds the heap the app keeps for one song after a listing of the media index to a ceiling: the library the
// controller shows, what Search keeps to answer with, the source's own answer and the two held lists. A second
// list of the songs, the source's or the scan's, goes over it. The counts are taken on the host's JVM, not on ART.

package dev.monochromatic.musicplayer

import android.app.Application
import android.os.Looper
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TrackSignatures
import java.lang.ref.WeakReference
import kotlinx.coroutines.delay
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Songs in the invented listing. */
private const val SONGS: Int = 100_000

/** Milliseconds between two looks at what the controller shows. */
private const val BETWEEN_LOOKS_MS: Long = 5L

/**
 * The most live heap one song may take after a device listing: 100 bytes were counted, and the rest is room for a
 * computer that counts higher. With a map keyed by address holding an entry for every song it took more.
 * One more number a song finds its address without going through the list (`LevelsOfPackedList`); the levels of the
 * music folder ask for the same one, so it is not held twice.
 */
private const val DEVICE_BYTES_PER_SONG_CEILING: Long = 115L + Long.SIZE_BYTES

/**
 * The same for a folder listed from the media index: 99 bytes were counted. Its addresses are longer, and none is
 * held as a string.
 */
private const val FOLDER_BYTES_PER_SONG_CEILING: Long = 115L

/** The heap a listing of the media index leaves held. */
@RunWith(RobolectricTestRunner::class)
class MediaIndexListingHeapTest {
    /** Empties the held lists, so no earlier test's entries are counted or shared. */
    @Before
    fun forget() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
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
        val with: Long = liveHeapBytes()
        songs[0]!!.search.close()
        songs[0] = null
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        shadowOf(Looper.getMainLooper()).idle()
        return (with - liveHeapBytes()) / SONGS
    }

    /** The whole-device listing keeps no second list. */
    @Test
    fun aListingOfTheDeviceHoldsAHundredThousandSongsOnce() {
        val perSong: Long = bytesPerSong(::scanTheDevice)
        println("heap a device listing holds per song: $perSong bytes")
        assertTrue("a device listing holds $perSong bytes a song", perSong <= DEVICE_BYTES_PER_SONG_CEILING)
    }

    // What:     `WeakReference(list)` points at a list without keeping it: once nothing else holds the list, a
    //           collection takes it and `.get()` answers `null`.
    // Why:      on a slow computer the app shows a part of the songs while the rest still come, and how large that part
    //           is depends on the clock. The scan held the last such part until its answer went, which made the count of
    //           bytes above swing between 99 and 125 a song. This asks for the part itself, so no clock decides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = new WeakRef(listShownHalfWay); await scan(); await gc(); expect(shown.deref()).toBeUndefined();
    // ```
    /** A list shown while the songs still came is let go once the whole one stands. */
    @Test
    fun aListShownWhileTheSongsStillCameIsNotHeldBesideTheWholeOne() {
        installListing(0 until SONGS)
        /** The controller and Search the listing goes to. */
        val into = ListedScan(PlayerController(FakeAudioEngine()), SearchHost(), answer = null, library = null)
        /** The part of the songs that was shown last, pointed at and not kept. */
        var shown: WeakReference<PackedTracks>? = null
        /** Songs handed on so far. */
        var handed = 0
        /** What the finished listing leaves, the source's own answer among it. */
        val whole: ListedScan = scanListing(into) { onBatch ->
            MediaStoreSource.query(ApplicationProvider.getApplicationContext<Application>().contentResolver) { batch ->
                onBatch(batch)
                handed += batch.size
                // Half way the listing stands still until every song so far is shown.
                while (shown == null && handed >= SONGS / 2) {
                    /** The list the controller shows now. */
                    val now: PackedTracks? = (into.controller.urisSnapshot() as? PackedUris)?.packed
                    if (now != null && now.size == handed) {
                        shown = WeakReference(now)
                    } else {
                        delay(BETWEEN_LOOKS_MS)
                    }
                }
            }
        }
        assertEquals(SONGS, whole.controller.urisSnapshot().size)
        // Counting collects first.
        liveHeapBytes()
        assertNull("the part of the list that was shown on the way is still held", shown!!.get())
        assertEquals(SONGS, whole.answer!!.size)
        whole.search.close()
    }

    /** The chosen folder's listing from the media index keeps no second list. */
    @Test
    fun aListingOfAFolderHoldsAHundredThousandSongsOnce() {
        val perSong: Long = bytesPerSong(::scanTheIndexedFolder)
        println("heap an index listing holds per song: $perSong bytes")
        assertTrue("an index listing holds $perSong bytes a song", perSong <= FOLDER_BYTES_PER_SONG_CEILING)
    }
}
