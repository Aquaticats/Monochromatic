// The seek row asks the engine for its position only while playback moves and the screen shows, and shows the right
// place at once after a pause, a seek, a song change and coming back to the screen.

// What:     `package dev.monochromatic.musicplayer` places these cases beside the progress composable they drive.
// Why:      The composable and its controller are module-internal to the app package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `LifecycleOwner` and `LifecycleRegistry` let a case take the screen out of view and bring it back.
// Why:      The polling loop must follow the lifecycle, and a test lifecycle has no activity behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LifecycleOwner, LifecycleRegistry } from "androidx/lifecycle";
// ```
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.compose.LocalLifecycleOwner

// What:     `CompositionLocalProvider` supplies that lifecycle owner to the composable under test.
// Why:      `rememberPlaybackProgress` reads the screen's lifecycle from the composition.
//
// In TS you'd write (pseudocode):
// ```ts
// <CompositionLocalProvider value={owner}>{children}</CompositionLocalProvider>
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `createComposeRule`, `RobolectricTestRunner` and `GraphicsMode` run the real composable with a clock the
//           case advances by exact intervals.
// Why:      A position poll is a delay of one interval, so the test must count questions at chosen times.
//
// In TS you'd write (pseudocode):
// ```ts
// import { render, act } from '@testing-library/react';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** One position poll interval of the player, in milliseconds. */
private const val POLL_INTERVAL_MS: Long = 200L

/** Longest run of one case in milliseconds. */
private const val CASE_LIMIT_MS: Long = 30_000L

/** A lifecycle owner a case moves between visible (started) and hidden (stopped). */
private class TestLifecycleOwner : LifecycleOwner {
    /** Registry whose state the case sets. */
    private val registry: LifecycleRegistry = LifecycleRegistry(this)

    /** Lifecycle the composition observes. */
    override val lifecycle: Lifecycle get() = registry

    /** Moves the screen to [state]. */
    fun moveTo(state: Lifecycle.State) {
        registry.currentState = state
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class PlaybackProgressWiringTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Engine whose position questions are counted. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine]. */
    private val controller = PlayerController(engine)

    /** Lifecycle owner supplied to the composition. */
    private val owner = TestLifecycleOwner()

    /** Latest progress value the composed screen drew. */
    private var shown: PlaybackProgress = PlaybackProgress(0.0, 0.0)

    /** Composes the progress reader over a screen started or stopped as asked. */
    private fun show(state: Lifecycle.State) {
        owner.moveTo(state)
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.setContent {
            CompositionLocalProvider(LocalLifecycleOwner provides owner) {
                shown = rememberPlaybackProgress(controller)
            }
        }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
    }

    /** Opens two invented tracks and starts the first at [position] seconds of [duration]. */
    private fun openAndPlay(position: Double, duration: Double) {
        composeTestRule.runOnIdle {
            engine.positionSecValue = position
            engine.durationSecValue = duration
            controller.openLibrary(
                listOf(
                    Track(uri = "content://invented/one", displayPath = "Alpha/One.mp3"),
                    Track(uri = "content://invented/two", displayPath = "Alpha/Two.mp3"),
                ),
            )
            controller.playIndex(0)
        }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
    }

    /** Advances the clock by whole poll intervals and lets the effects run. */
    private fun advanceIntervals(count: Int) {
        composeTestRule.mainClock.advanceTimeBy(POLL_INTERVAL_MS * count)
        composeTestRule.waitForIdle()
    }

    /** A playing, visible track is asked for its place at once and again every interval. */
    @Test(timeout = CASE_LIMIT_MS)
    fun playingAndVisibleAsksOncePerInterval() {
        show(Lifecycle.State.RESUMED)
        /** Questions asked before the track opens. */
        val before = engine.positionReads
        openAndPlay(position = 5.0, duration = 100.0)
        assertEquals("opening asks once", 1, engine.positionReads - before)
        assertEquals("the opened place shows at once", 5.0, shown.position, 0.0)
        /** Questions asked before the clock advances. */
        val beforePolling = engine.positionReads
        advanceIntervals(count = 4)
        assertEquals("four intervals ask four times", 4, engine.positionReads - beforePolling)
    }

    /** Pausing asks once for the stopped place and then asks nothing until play resumes. */
    @Test(timeout = CASE_LIMIT_MS)
    fun pausedPlaybackAsksNothingAndShowsThePausedPlaceAtOnce() {
        show(Lifecycle.State.RESUMED)
        openAndPlay(position = 10.0, duration = 100.0)
        /** Questions asked before the pause. */
        val beforePause = engine.positionReads
        composeTestRule.runOnIdle {
            engine.positionSecValue = 25.0
            controller.togglePlay()
        }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
        assertEquals("pausing asks once for the stopped place", 1, engine.positionReads - beforePause)
        assertEquals("the paused place shows at once", 25.0, shown.position, 0.0)
        /** Questions asked before the paused intervals. */
        val beforeIdle = engine.positionReads
        advanceIntervals(count = 5)
        assertEquals("paused playback asks nothing", 0, engine.positionReads - beforeIdle)
    }

    /** A hidden screen asks nothing, and coming back asks once for the place it missed. */
    @Test(timeout = CASE_LIMIT_MS)
    fun hiddenPlaybackAsksNothingAndShowsTheReturnedPlaceAtOnce() {
        show(Lifecycle.State.RESUMED)
        openAndPlay(position = 7.0, duration = 100.0)
        composeTestRule.runOnIdle { owner.moveTo(Lifecycle.State.CREATED) }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
        /** Questions asked before the hidden intervals. */
        val beforeHidden = engine.positionReads
        advanceIntervals(count = 5)
        assertEquals("nothing is asked while hidden", 0, engine.positionReads - beforeHidden)
        composeTestRule.runOnIdle {
            engine.positionSecValue = 33.0
            owner.moveTo(Lifecycle.State.RESUMED)
        }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
        assertEquals("coming back asks once", 1, engine.positionReads - beforeHidden)
        assertEquals("the returned place shows at once", 33.0, shown.position, 0.0)
        /** Questions asked before the resumed intervals. */
        val beforeResumed = engine.positionReads
        advanceIntervals(count = 2)
        assertEquals("polling resumes after coming back", 2, engine.positionReads - beforeResumed)
    }

    /** A seek and a change of song each show the new place at once, before the next interval passes. */
    @Test(timeout = CASE_LIMIT_MS)
    fun seekAndSongChangeShowTheNewPlaceAtOnce() {
        show(Lifecycle.State.RESUMED)
        openAndPlay(position = 3.0, duration = 100.0)
        /** Questions asked before the seek. */
        val beforeSeek = engine.positionReads
        composeTestRule.runOnIdle {
            engine.positionSecValue = 40.0
            controller.seek(40.0)
        }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
        assertEquals("the seek asks once", 1, engine.positionReads - beforeSeek)
        assertEquals("the sought place shows at once", 40.0, shown.position, 0.0)
        /** Questions asked before the song change. */
        val beforeChange = engine.positionReads
        composeTestRule.runOnIdle {
            engine.positionSecValue = 0.0
            engine.durationSecValue = 222.0
            controller.playIndex(1)
        }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
        assertEquals("the changed song asks once", 1, engine.positionReads - beforeChange)
        assertEquals("the new song's place shows at once", 0.0, shown.position, 0.0)
        assertEquals("the new song's length shows at once", 222.0, shown.duration, 0.0)
    }
}
