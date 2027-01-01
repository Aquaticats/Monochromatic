// What: `GeneratedFeedbackOverlayTest` checks the generated player overlay comes to rest and reacts to a listener.
// Why: the overlay floats over the list, so its fade must finish and the screen must stop asking for frames.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated feedback overlay', () => { it('comes to rest', () => { ... }); });
// ```
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the colours the generated overlay reads.
// Why: the overlay is drawn inside the app's Material theme and the accent roles come from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.test` hosts the generated overlay and advances its frame clock.
// Why: the frame loop's being active or idle is what the bench's wait sees, and the clock shows the fade settling.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
// What: `dev.monochromatic.composeslints.player` imports the generated player overlay, its state and item struct.
// Why: the test draws the exact Kotlin the generator wrote from the player's `overlays.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackOverlay, FeedbackOverlayState, S_FeedbackItem } from './player';
// ```
import dev.monochromatic.composeslints.player.FeedbackOverlay
import dev.monochromatic.composeslints.player.FeedbackOverlayState
import dev.monochromatic.composeslints.player.S_FeedbackItem
// What: `SlintMotionRuntime` is the generated screen's frame clock, whose active flag keeps every wakeup going.
// Why: a listener's phone draws only while an animation needs frames, and the test checks that this stops.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SlintMotionRuntime } from './player/support';
// ```
import dev.monochromatic.composeslints.player.support.SlintMotionRuntime
// What: JUnit and Robolectric run the test on the host JVM.
// Why: the Compose test rule and the native graphics runtime draw the generated overlay.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Assert.assertFalse
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class GeneratedFeedbackOverlayTest` holds the drawn checks for the player's generated overlay.
// Why: the overlay must finish its fade and stop requesting frames, as the bench and a phone need.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class GeneratedFeedbackOverlayTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedFeedbackOverlayTest {
    // What: `rule` hosts one generated overlay with a manual frame clock.
    // Why: advancing the clock makes the fade settle without waiting for real time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `overlayState` creates the generated overlay state with one invented message.
    // Why: the test shows a listener's notice and drives its fade and controls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function overlayState(): FeedbackOverlayState { ... }
    // ```
    private fun overlayState(): FeedbackOverlayState {
        // The generated state carrying the invented message.
        val state = FeedbackOverlayState()
        // The overlay's available width in logical pixels.
        state.availableWidth.set(411f)
        // One notice pill with an action and a dismiss control.
        state.items.set(
            listOf(
                S_FeedbackItem(
                    id = "notice-1",
                    text = "Moved Silver Tide to trash",
                    kind = 1,
                    actionLabel = "Undo",
                    dismissible = true,
                ),
            ),
        )
        return state
    }

    // What: `feedbackOverlayWithItsEnterFadeIsIdleAfterTheMessageAppears` checks the fade finishes and frames stop.
    // Why: the bench's wait and a phone's battery both need the overlay to come to rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('the overlay is idle after its fade', () => { ... });
    // ```
    @Test
    fun feedbackOverlayWithItsEnterFadeIsIdleAfterTheMessageAppears() {
        // The generated state with the default enter fade on.
        val state = overlayState()
        // Drive frames by hand so a stuck loop does not hang the test rule's wait.
        rule.mainClock.autoAdvance = false
        // Draw the generated overlay inside the app's Material theme.
        rule.setContent {
            MaterialTheme {
                FeedbackOverlay(state)
            }
        }
        // Let the first composition and layout settle.
        rule.waitForIdle()
        // Advance past the overlay's 120 ms fade in small frames.
        var elapsedMs = 0
        while (elapsedMs < 200) {
            // One frame of the test clock.
            rule.mainClock.advanceTimeBy(16, ignoreFrameDuration = true)
            // Let composition react to the frame.
            rule.waitForIdle()
            // Count the advanced frame.
            elapsedMs += 16
        }
        // Once the fade is over, no animation is left to ask for frames.
        assertFalse("the overlay still asks for frames after its fade settles", SlintMotionRuntime.active)
    }
}
