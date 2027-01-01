// The media key and the notification's Previous do what the app's button does: the track before, however far in the
// playing one is.
package dev.monochromatic.musicplayer

import android.os.Looper
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Second the playing track stands at: past the few seconds after which media3 restarts instead. */
private const val DEEP_IN_SEC: Double = 30.0

@RunWith(RobolectricTestRunner::class)
class BrainPlayerPreviousTest {
    private val engine = ReportingAudioEngine()

    private val controller = PlayerController(engine)

    private val player = BrainPlayer(controller, Looper.getMainLooper())

    private val tracks: List<Track> = (0 until 3).map { number ->
        Track(uri = "content://invented/alpha/$number", displayPath = "Alpha/Track $number.mp3")
    }

    private fun playSecond() {
        controller.openLibrary(tracks)
        controller.playIndex(1)
        engine.positionSecValue = DEEP_IN_SEC
        shadowOf(Looper.getMainLooper()).idle()
    }

    @Test
    fun previousGoesToTheTrackBefore() {
        playSecond()
        player.seekToPrevious()
        assertEquals(tracks[0].uri, engine.loadedUri)
    }

    @Test
    fun previousItemGoesToTheTrackBefore() {
        playSecond()
        player.seekToPreviousMediaItem()
        assertEquals(tracks[0].uri, engine.loadedUri)
    }
}
