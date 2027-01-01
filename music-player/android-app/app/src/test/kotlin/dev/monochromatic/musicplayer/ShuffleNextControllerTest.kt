//! "Next" pressed outside the app (notification, lock screen, headphones, another app) does what the app's own Next
//! button does, in each playback mode: a real media3 `MediaController` against a real `MediaSession`.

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

/** `MediaController` is what another app uses to drive the player. TS: `import { MediaController }`. */
import androidx.media3.session.MediaController

/** `MediaSession` publishes a player to controllers. TS: `import { MediaSession } from 'media3/session';` */
import androidx.media3.session.MediaSession

/** `ApplicationProvider` gives the test its app object. TS: a test fixture, `import { app } from './fixture';` */
import androidx.test.core.app.ApplicationProvider

/** `PlaybackMode` is the app's in order, repeat and shuffle choice. TS: `import { PlaybackMode } from './core';` */
import dev.monochromatic.musicplayer.queue.PlaybackMode

/** `@After` marks cleanup run after each test. TS: `import { afterEach } from 'node:test';` */
import org.junit.After

/** `assertEquals(expected, actual)`: JUnit's comparison. TS: `import { strictEqual } from 'node:assert';` */
import org.junit.Assert.assertEquals

/** `assertFalse`: JUnit's check for false. TS: `import { ok } from 'node:assert';` */
import org.junit.Assert.assertFalse

/** `assertNotEquals`: JUnit's check for difference. TS: `import { notStrictEqual } from 'node:assert';` */
import org.junit.Assert.assertNotEquals

/** `@Test` marks a method JUnit runs. TS: `import { test } from 'node:test';` */
import org.junit.Test

/** `@RunWith` picks the runner of the class. TS: the test runner's configuration. */
import org.junit.runner.RunWith

/** `RobolectricTestRunner` runs Android classes on a computer. TS: `import 'jsdom-global/register';` */
import org.robolectric.RobolectricTestRunner

/** `shadowOf` reaches Robolectric's stand-in of a looper to run what is posted. TS: fake timers. */
import org.robolectric.Shadows.shadowOf

/** Songs of the one-folder library. */
private const val SONGS: Int = 8

/** Songs of a library small enough to play a whole shuffle round. */
private const val ROUND: Int = 4

/** A history long enough to go back in. */
private const val HISTORY: Int = 5

/** Songs gone back before pressing Next in the middle of the history. */
private const val BACK: Int = 2

/** The two shuffle modes. */
private val SHUFFLES: List<PlaybackMode> = listOf(PlaybackMode.SHUFFLE_PAGE, PlaybackMode.SHUFFLE_ALL)

/** Where "Next" is pressed: the app's own button, or one of the two commands a media controller sends. */
private enum class Press { IN_THE_APP, NEXT, NEXT_MEDIA_ITEM }

/** One player with its session and a connected controller. */
private class Rig(songs: Int) {
    val engine = ReportingAudioEngine()

    val brain = PlayerController(engine)

    val tracks: List<Track> = List(songs) { number ->
        Track(uri = "content://invented/big/$number", displayPath = "Big/song $number.flac")
    }

    private val session: MediaSession

    private val controller: MediaController

    init {
        brain.openLibrary(tracks)
        brain.playIndex(0)
        val application: Application = ApplicationProvider.getApplicationContext()
        session = MediaSession.Builder(application, BrainPlayer(brain, Looper.getMainLooper())).build()
        val connecting = MediaController.Builder(application, session.token).buildAsync()
        idle()
        controller = connecting.get()
    }

    fun idle() {
        shadowOf(Looper.getMainLooper()).idle()
    }

    /** Plays in `mode` until the history holds `length` songs, and returns them in the order they played. */
    fun history(mode: PlaybackMode, length: Int): List<String?> {
        brain.setPlaybackMode(mode)
        val played: MutableList<String?> = mutableListOf(engine.loadedUri)
        repeat(length - 1) {
            brain.next()
            played.add(engine.loadedUri)
        }
        idle()
        return played
    }

    fun press(way: Press) {
        when (way) {
            Press.IN_THE_APP -> brain.next()
            Press.NEXT -> controller.seekToNext()
            Press.NEXT_MEDIA_ITEM -> controller.seekToNextMediaItem()
        }
        idle()
    }

    fun release() {
        controller.release()
        session.release()
    }
}

@RunWith(RobolectricTestRunner::class)
class ShuffleNextControllerTest {
    private var rig: Rig? = null

    @After
    fun release() {
        rig?.release()
        rig = null
    }

    /** A new player for each way of pressing; the one before lets go of its session first. */
    private fun rigOf(songs: Int): Rig {
        release()
        return Rig(songs).also { made -> rig = made }
    }

    private fun assertDrawsANewSong(mode: PlaybackMode, historyLength: Int) {
        for (way in Press.entries) {
            val playing: Rig = rigOf(SONGS)
            val played: List<String?> = playing.history(mode, historyLength)
            playing.press(way)
            val said = "$way, $mode, after $historyLength"
            assertFalse("$said: ${playing.engine.loadedUri} of $played", playing.engine.loadedUri in played)
            assertEquals("$said: a new entry", historyLength, playing.brain.currentScopeIndex())
        }
    }

    @Test
    fun nextOnTheLastEntryOfTheHistoryDrawsANewSong() {
        for (mode in SHUFFLES) {
            assertDrawsANewSong(mode, HISTORY)
        }
    }

    @Test
    fun nextRightAfterShuffleIsChosenDrawsANewSong() {
        for (mode in SHUFFLES) {
            assertDrawsANewSong(mode, 1)
        }
    }

    @Test
    fun nextAfterGoingBackPlaysTheSongThatFollowedInTheHistory() {
        for (mode in SHUFFLES) {
            for (way in Press.entries) {
                val playing: Rig = rigOf(SONGS)
                val played: List<String?> = playing.history(mode, HISTORY)
                repeat(BACK) { playing.brain.prev() }
                playing.idle()
                playing.press(way)
                assertEquals("$way, $mode", played[HISTORY - BACK], playing.engine.loadedUri)
            }
        }
    }

    @Test
    fun nextWithOneSongLoadsItAgain() {
        for (mode in SHUFFLES) {
            for (way in Press.entries) {
                val playing: Rig = rigOf(1)
                playing.history(mode, 1)
                val loads: Int = playing.engine.loads.size
                playing.press(way)
                assertEquals("$way, $mode: loads", loads + 1, playing.engine.loads.size)
                assertEquals("$way, $mode", playing.tracks[0].uri, playing.engine.loadedUri)
            }
        }
    }

    @Test
    fun nextAtTheEndOfARoundOfShuffleAllStartsANewRound() {
        for (way in Press.entries) {
            val playing: Rig = rigOf(ROUND)
            val played: List<String?> = playing.history(PlaybackMode.SHUFFLE_ALL, ROUND)
            assertEquals("every song has played", ROUND, played.toSet().size)
            playing.press(way)
            assertNotEquals("$way: not the song that just played", played.last(), playing.engine.loadedUri)
            assertEquals("$way: a new entry", ROUND, playing.brain.currentScopeIndex())
        }
    }

    @Test
    fun nextInRepeatGoesToTheFollowingSongAndAfterTheLastToTheFirst() {
        for (way in Press.entries) {
            val playing: Rig = rigOf(SONGS)
            playing.brain.setPlaybackMode(PlaybackMode.REPEAT)
            playing.idle()
            for (song in 1..SONGS) {
                playing.press(way)
                assertEquals("$way, press $song", playing.tracks[song % SONGS].uri, playing.engine.loadedUri)
            }
        }
    }
}
