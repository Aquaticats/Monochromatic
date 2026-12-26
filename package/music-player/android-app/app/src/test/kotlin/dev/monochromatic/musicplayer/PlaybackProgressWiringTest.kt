// The seek row asks the engine for its position only while the screen is visible, shows the first composition at
// once, and keeps polling a visible paused screen so a late length or a seek that lands on a later frame appears
// within one interval.

// What:     `package dev.monochromatic.musicplayer` places these cases beside the progress composable they drive.
// Why:      The composable and its controller are module-internal to the app package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `LifecycleOwner` and `LifecycleRegistry` let a case take the screen out of view and bring it back.
// Why:      The polling loop follows the lifecycle, and a test lifecycle has no activity behind it.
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

// What:     `createComposeRule` and `RobolectricTestRunner` run the real composable with a clock the case advances by
//           exact intervals.
// Why:      A position poll is a delay of one interval, so the test must count questions at chosen times.
//
// In TS you'd write (pseudocode):
// ```ts
// import { render, act } from '@testing-library/react';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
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

    /** Every progress value a composition drew, in order. */
    private val recorded: MutableList<PlaybackProgress> = mutableListOf()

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

    /** Opens two invented tracks, pauses the first, and lets the engine hold [position] seconds of [duration]. */
    private fun openPaused(position: Double, duration: Double) {
        controller.openLibrary(
            listOf(
                Track(uri = "content://invented/one", displayPath = "Alpha/One.mp3"),
                Track(uri = "content://invented/two", displayPath = "Alpha/Two.mp3"),
            ),
        )
        controller.playIndex(0)
        controller.togglePlay()
        engine.positionSecValue = position
        engine.durationSecValue = duration
    }

    /** Composes the progress reader over a screen started or stopped as asked. */
    private fun show(state: Lifecycle.State) {
        owner.moveTo(state)
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.setContent {
            CompositionLocalProvider(LocalLifecycleOwner provides owner) {
                /** Progress value this composition draws. */
                val progress = rememberPlaybackProgress(controller)
                shown = progress
                recorded.add(progress)
            }
        }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
    }

    /** Advances the clock by whole poll intervals and lets the effects run. */
    private fun advanceIntervals(count: Int) {
        composeTestRule.mainClock.advanceTimeBy(POLL_INTERVAL_MS * count)
        composeTestRule.waitForIdle()
    }

    /** A playing, visible track asks once per interval. */
    @Test(timeout = CASE_LIMIT_MS)
    fun playingAndVisibleAsksOncePerInterval() {
        show(Lifecycle.State.RESUMED)
        openAndPlay(position = 5.0, duration = 100.0)
        /** Questions asked before the clock advances. */
        val beforePolling = engine.positionReads
        advanceIntervals(count = 4)
        assertEquals("four intervals ask four times", 4, engine.positionReads - beforePolling)
    }

    /** A hidden screen asks nothing, and coming back asks for the place it missed at once. */
    @Test(timeout = CASE_LIMIT_MS)
    fun hiddenPlaybackAsksNothingAndShowsTheReturnedPlaceAtOnce() {
        show(Lifecycle.State.RESUMED)
        openAndPlay(position = 7.0, duration = 100.0)
        /** Questions asked before the screen hides. */
        val beforeHidden = engine.positionReads
        composeTestRule.runOnIdle { owner.moveTo(Lifecycle.State.CREATED) }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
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

    /** The very first composition with a song already shows its place and length, with no zero frame before it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun firstCompositionWithATrackShowsItsPlaceAndLength() {
        openPaused(position = 12.0, duration = 180.0)
        show(Lifecycle.State.RESUMED)
        assertEquals("first composition shows the place", 12.0, recorded.first().position, 0.0)
        assertEquals("first composition shows the length", 180.0, recorded.first().duration, 0.0)
        assertTrue(
            "no composition showed zeros first",
            recorded.none { progress -> progress.position == 0.0 || progress.duration == 0.0 },
        )
    }

    /** A length that becomes known while the song is paused appears within one interval. */
    @Test(timeout = CASE_LIMIT_MS)
    fun lengthKnownWhilePausedAppearsWithinOneInterval() {
        openPaused(position = 5.0, duration = 0.0)
        show(Lifecycle.State.RESUMED)
        assertEquals("the paused song starts with no length", 0.0, shown.duration, 0.0)
        /** Questions asked before the length becomes known. */
        val before = engine.positionReads
        engine.durationSecValue = 150.0
        advanceIntervals(count = 1)
        assertTrue("the visible paused song is asked", engine.positionReads > before)
        assertEquals("the new length shows within one interval", 150.0, shown.duration, 0.0)
    }

    /** A paused seek whose new place the engine tells only on a later frame appears within one interval. */
    @Test(timeout = CASE_LIMIT_MS)
    fun pausedSeekAppearsWithinOneInterval() {
        openPaused(position = 10.0, duration = 100.0)
        show(Lifecycle.State.RESUMED)
        assertEquals("the paused song starts at its saved place", 10.0, shown.position, 0.0)
        /** Questions asked before the seek. */
        val before = engine.positionReads
        engine.seekDeferred = true
        composeTestRule.runOnIdle { controller.seek(40.0) }
        advanceIntervals(count = 1)
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
        engine.positionSecValue = 40.0
        engine.seekDeferred = false
        advanceIntervals(count = 1)
        assertTrue("the visible paused song is asked after the seek", engine.positionReads > before)
        assertEquals("the sought place shows within one interval", 40.0, shown.position, 0.0)
    }
}
