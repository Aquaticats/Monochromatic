// The numbers the player keeps of a million-song order on the Kotlin heap, and how much they cost per track.
// The queue itself lives in Rust; Kotlin keeps one cached copy of the play order for the media session's window.

package dev.monochromatic.musicplayer.core

import androidx.compose.runtime.snapshots.Snapshot
import dev.monochromatic.musicplayer.FakeAudioEngine
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.liveHeapBytes
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Tracks in the measured library: enough that the collector's noise vanishes in a per-track figure. */
private const val TRACKS: Int = 200_000

/** Bytes a track that the cached order may take at most on the Kotlin heap: four bytes an index plus slack. */
private const val ORDER_CEILING: Long = 8L

/** Bytes a track that a controller holding no order copy may take at most on the Kotlin heap. */
private const val NO_ORDER_CEILING: Long = 1L

/** What the shared queue's order cache holds on the Kotlin heap for a large library. */
class QueueNumbersTest {
    /** Returns the built library of one folder of [TRACKS] tracks. */
    private fun libraryOfOneFolder(): BuiltLibrary {
        /** The library's tracks. */
        val tracks: List<Track> = List(TRACKS) { index ->
            Track(uri = "u$index", displayPath = "Folder/%07d.flac".format(index))
        }
        return buildLibrary(tracks)
    }

    /** Measures the Kotlin heap a controller holds beyond [built] after [use], per track of the library. */
    private fun perTrackOf(built: BuiltLibrary, use: (PlayerController) -> Unit): Long {
        /** The controller under count. */
        var controller: PlayerController? = PlayerController(FakeAudioEngine())
        controller!!.openBuilt(built, feedSearch = false)
        use(controller!!)
        /** Heap with the controller and its numbers. */
        val held: Long = liveHeapBytes()
        assertEquals(TRACKS, controller!!.uiState.queueSize)
        controller?.release()
        controller = null
        Snapshot.sendApplyNotifications()
        /** Bytes a track that went away with the controller. */
        return (held - liveHeapBytes()) / TRACKS
    }

    /** A controller with no playback snapshot taken holds no per-track copy of the order on the Kotlin heap. */
    @Test
    fun noPublishedOrderHoldsNoKotlinNumbers() {
        /** The library, held by the test so that dropping the controller frees only what is the controller's own. */
        val built: BuiltLibrary = libraryOfOneFolder()
        /** Bytes a track the controller holds without reading the play order. */
        val perTrack: Long = perTrackOf(built) { controller -> controller.playIndex(0) }
        println("queue numbers without published order: $perTrack bytes a track")
        assertTrue("the controller holds $perTrack bytes a track", perTrack in 0..NO_ORDER_CEILING)
        assertEquals(TRACKS, built.uris.size)
    }

    /** Publishing the media session reads one compact order: at most eight bytes a track on the Kotlin heap. */
    @Test
    fun aPublishedOrderUnderOnePageHoldsAtMostEightBytesATrack() {
        /** The library, held by the test so that dropping the controller frees only what is the controller's own. */
        val built: BuiltLibrary = libraryOfOneFolder()
        /** Bytes a track the cached order costs. */
        val perTrack: Long = perTrackOf(built) { controller ->
            controller.playIndex(0)
            controller.snapshot()
        }
        println("queue numbers with published order: $perTrack bytes a track")
        assertTrue("the cached order holds $perTrack bytes a track", perTrack in 3L..ORDER_CEILING)
    }
}
