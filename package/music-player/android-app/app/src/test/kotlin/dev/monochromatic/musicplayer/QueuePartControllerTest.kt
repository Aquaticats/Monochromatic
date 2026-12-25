//! What an app that controls the player sees of a long queue, and where its presses land: a real media3
//! `MediaController` against a real `MediaSession` over `BrainPlayer`, under Robolectric.

// What:     `package` names this file's module.
// Why:      It reaches the app's classes without imports.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

/** `Application` is the app object Android hands around as a context. TS: built in, nothing to import. */
import android.app.Application

/** `Looper` is a thread's message loop; the main one runs the player. TS: the event loop, built in. */
import android.os.Looper

/** `C` holds media3's marker numbers. TS: `import { C } from 'media3/common';` */
import androidx.media3.common.C

/** `Player` holds the command numbers a controller may be allowed. TS: `import { Player } from 'media3/common';` */
import androidx.media3.common.Player

/** `MediaController` is what another app uses to see and drive the player. TS: `import { MediaController }`. */
import androidx.media3.session.MediaController

/** `MediaSession` publishes a player to controllers. TS: `import { MediaSession } from 'media3/session';` */
import androidx.media3.session.MediaSession

/** `ApplicationProvider` gives the test its app object. TS: a test fixture, `import { app } from './fixture';` */
import androidx.test.core.app.ApplicationProvider

/** `@After` marks cleanup run after each test. TS: `import { afterEach } from 'node:test';` */
import org.junit.After

/** `assertEquals(expected, actual)`: JUnit's comparison. TS: `import { strictEqual } from 'node:assert';` */
import org.junit.Assert.assertEquals

/** `assertFalse`: JUnit's check for false. TS: `import { ok } from 'node:assert';` */
import org.junit.Assert.assertFalse

/** `assertTrue`: JUnit's check for true. TS: `import { ok } from 'node:assert';` */
import org.junit.Assert.assertTrue

/** `@Test` marks a method JUnit runs. TS: `import { test } from 'node:test';` */
import org.junit.Test

/** `@RunWith` picks the runner of the class. TS: the test runner's configuration. */
import org.junit.runner.RunWith

/** `RobolectricTestRunner` runs Android classes on a computer. TS: `import 'jsdom-global/register';` */
import org.robolectric.RobolectricTestRunner

/** `shadowOf` reaches Robolectric's stand-in of a looper to run what is posted. TS: fake timers. */
import org.robolectric.Shadows.shadowOf

/** Songs of the queue: several parts long. */
private const val QUEUE: Int = 3_500

/** A song in the middle of the queue. */
private const val MIDDLE: Int = 1_750

@RunWith(RobolectricTestRunner::class)
class QueuePartControllerTest {
    private val engine = ReportingAudioEngine()

    private val brain = PlayerController(engine)

    private val player = BrainPlayer(brain, Looper.getMainLooper())

    private val tracks: List<Track> = List(QUEUE) { number ->
        Track(uri = "content://invented/big/$number", displayPath = "Big/song %04d.flac".format(number))
    }

    private var session: MediaSession? = null

    private var controller: MediaController? = null

    @After
    fun release() {
        controller?.release()
        session?.release()
    }

    private fun idle() {
        shadowOf(Looper.getMainLooper()).idle()
    }

    /** Plays `song` of the one-page library and connects a controller. */
    private fun connectedAt(song: Int): MediaController {
        brain.openLibrary(tracks)
        brain.playIndex(song)
        assertEquals("the queue is the whole page", song, brain.currentScopeIndex())
        val application: Application = ApplicationProvider.getApplicationContext()
        val built: MediaSession = MediaSession.Builder(application, player).build()
        session = built
        val connecting = MediaController.Builder(application, built.token).buildAsync()
        idle()
        assertTrue("the controller connected", connecting.isDone)
        val connected: MediaController = connecting.get()
        controller = connected
        return connected
    }

    /** The queue position of the song a controller sees in row `row`. */
    private fun MediaController.songAt(row: Int): Int = getMediaItemAt(row).mediaId.toInt()

    /** Presses row `row` and returns the queue position of the song the engine then loads. */
    private fun MediaController.press(row: Int): Int {
        seekTo(row, C.TIME_UNSET)
        idle()
        return tracks.indexOfFirst { track -> track.uri == engine.loadedUri }
    }

    @Test
    fun aControllerIsGivenOneThousandSongsAroundTheCurrentOne() {
        val seen: MediaController = connectedAt(MIDDLE)
        assertEquals(1_000, seen.mediaItemCount)
        assertEquals(MIDDLE, seen.songAt(seen.currentMediaItemIndex))
        assertEquals(MIDDLE - 500, seen.songAt(0))
    }

    @Test
    fun aJumpToEitherEndOfThePartPlaysTheSongShownThereAndMovesThePart() {
        val seen: MediaController = connectedAt(MIDDLE)
        val lastShown: Int = seen.songAt(999)
        assertEquals(lastShown, seen.press(999))
        assertEquals("the part moved with it", lastShown, seen.songAt(seen.currentMediaItemIndex))
        assertEquals(lastShown - 500, seen.songAt(0))
        val firstShown: Int = seen.songAt(0)
        assertEquals(firstShown, seen.press(0))
        assertEquals(firstShown, seen.songAt(seen.currentMediaItemIndex))
        assertEquals(firstShown - 500, seen.songAt(0))
    }

    @Test
    fun aPressThatArrivesBeforeTheMovedPartIsPublishedMeansThePublishedRow() {
        val seen: MediaController = connectedAt(MIDDLE)
        val shown: Int = seen.songAt(10)
        brain.playIndex(QUEUE - 1)
        // No idle: the brain moved and the session has not pulled the new part yet.
        player.seekTo(10, C.TIME_UNSET)
        idle()
        assertEquals(tracks[shown].uri, engine.loadedUri)
    }

    @Test
    fun aSeekInTheCurrentRowDoesNotLoadTheSongAgain() {
        val seen: MediaController = connectedAt(MIDDLE)
        val loads: Int = engine.loads.size
        seen.seekTo(seen.currentMediaItemIndex, 5_000L)
        idle()
        assertEquals(loads, engine.loads.size)
        assertEquals(5.0, engine.positionSecValue, 0.001)
    }

    @Test
    fun nextAndPreviousCrossWhereThePartMovesAndTheCurrentSongStaysTheSameItem() {
        val seen: MediaController = connectedAt(MIDDLE)
        var moves = 0
        var firstShown: Int = seen.songAt(0)
        for (song in MIDDLE + 1..MIDDLE + 900) {
            seen.seekToNext()
            idle()
            assertEquals(tracks[song].uri, engine.loadedUri)
            assertEquals(song, seen.songAt(seen.currentMediaItemIndex))
            if (seen.songAt(0) != firstShown) {
                moves += 1
                firstShown = seen.songAt(0)
            }
        }
        assertTrue("$moves moves in 900 songs", moves in 1..3)
        seen.seekToPrevious()
        idle()
        assertEquals(tracks[MIDDLE + 899].uri, engine.loadedUri)
    }

    @Test
    fun nextAfterTheLastSongOfTheQueueGoesToItsFirstAndNotToTheFirstOfThePart() {
        val seen: MediaController = connectedAt(QUEUE - 1)
        assertEquals(1_000, seen.mediaItemCount)
        seen.seekToNext()
        idle()
        assertEquals(tracks[0].uri, engine.loadedUri)
    }

    @Test
    fun nextAsAMediaItemAfterTheLastSongGoesToTheFirstToo() {
        val seen: MediaController = connectedAt(QUEUE - 1)
        seen.seekToNextMediaItem()
        idle()
        assertEquals(tracks[0].uri, engine.loadedUri)
    }

    @Test
    fun aControllerStillCannotAddRemoveOrReorder() {
        val seen: MediaController = connectedAt(MIDDLE)
        assertFalse(seen.isCommandAvailable(Player.COMMAND_CHANGE_MEDIA_ITEMS))
    }
}
