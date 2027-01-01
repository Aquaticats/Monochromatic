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
// What: `androidx.compose.ui.geometry.Offset` names a pointer position in the test window.
// Why: moving the pointer off the pill clears its hover and releases the message's time.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Offset } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.Offset
// What: `androidx.compose.ui.semantics` names the focus and click actions a listener's device sends.
// Why: the test focuses and presses the overlay's controls as TalkBack and a keyboard do.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsActions
// What: `androidx.compose.ui.test` hosts the generated overlay and drives its input and clock.
// Why: the test waits for idle, moves a pointer, focuses controls and presses them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, onNodeWithTag, onNodeWithText, onRoot, performClick, performMouseInput, performSemanticsAction } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.assertDoesNotExist
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.performSemanticsAction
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
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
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
    // What: `rule` hosts one generated overlay with its frame clock and input.
    // Why: advancing the clock makes the fade settle and real input drives the controls.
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

    // What: `showOverlay` draws the generated overlay and waits for its first composition.
    // Why: each listener step starts from a settled drawn overlay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function showOverlay(rule, state) { rule.setContent(() => <MaterialTheme><FeedbackOverlay state={state} /></MaterialTheme>); rule.waitForIdle(); }
    // ```
    private fun showOverlay(
        // The generated state with the invented message.
        state: FeedbackOverlayState,
        // Whether the test drives the frame clock by hand.
        manualClock: Boolean = false,
    ) {
        // Turn automatic frames off when the test advances the fade itself.
        if (manualClock) {
            rule.mainClock.autoAdvance = false
        }
        // Draw the generated overlay inside the app's Material theme.
        rule.setContent {
            MaterialTheme {
                FeedbackOverlay(state)
            }
        }
        // Let the first composition and layout settle.
        rule.waitForIdle()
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
        // Draw the overlay and wait for its first composition.
        showOverlay(state, manualClock = true)
        // The fade in needs frames while it runs.
        assertTrue("the overlay did not start its fade", SlintMotionRuntime.active)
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
        // The message is drawn with the words the caller gave it.
        rule.onNodeWithTag("message-text", useUnmergedTree = true)
            .assertTextEquals("Moved Silver Tide to trash")
        // Once the fade is over, no animation is left to ask for frames.
        assertFalse("the overlay still asks for frames after its fade settles", SlintMotionRuntime.active)
    }

    // What: `hoveringThePillReportsItsTimeHeldAndReleased` checks the pointer holds and releases a pill's time.
    // Why: the host stops the countdown while the pointer rests on the pill and resumes it after.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('hover reports the pill in use and free', () => { ... });
    // ```
    @Test
    fun hoveringThePillReportsItsTimeHeldAndReleased() {
        // The generated state with the invented message.
        val state = overlayState()
        // Whether the pill is reported held (true) or free (false) for its id.
        val reports = ArrayList<Pair<String, Boolean>>()
        // The host's in-use callback, which pauses and resumes the message's countdown.
        state.pillInUse.f = { id, inUse -> reports.add(id to inUse) }
        // Draw the overlay.
        showOverlay(state)
        // Move the pointer onto the pill's action button.
        rule.onNodeWithTag("action-touch", useUnmergedTree = true)
            .performMouseInput { moveTo(center) }
        // Let the queued changed callbacks run.
        rule.waitForIdle()
        // The pill is held while the pointer rests on it.
        assertEquals("notice-1" to true, reports.last())
        // Move the pointer off the card to the empty space below.
        rule.onRoot().performMouseInput { moveTo(Offset(10f, 500f)) }
        // Let the queued changed callbacks run.
        rule.waitForIdle()
        // Leaving the pill releases its time.
        assertEquals("notice-1" to false, reports.last())
    }

    // What: `focusingHoldsTheMessageAndItsControlsRunAndItGoes` checks focus, both controls and removal.
    // Why: the host keeps a focused message, runs its action or dismiss, and drops it from the screen when gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('focus holds and the controls run', () => { ... });
    // ```
    @Test
    fun focusingHoldsTheMessageAndItsControlsRunAndItGoes() {
        // The generated state with the invented message.
        val state = overlayState()
        // Whether the pill is reported held (true) or free (false) for its id.
        val reports = ArrayList<Pair<String, Boolean>>()
        // The host's in-use callback.
        state.pillInUse.f = { id, inUse -> reports.add(id to inUse) }
        // The ids whose action ran.
        val actions = ArrayList<String>()
        // The host's action callback.
        state.action.f = { id -> actions.add(id) }
        // The ids dismissed.
        val dismissed = ArrayList<String>()
        // The host's dismiss callback.
        state.dismiss.f = { id -> dismissed.add(id) }
        // Draw the overlay.
        showOverlay(state)
        // Give the dismiss control keyboard focus.
        rule.onNodeWithContentDescription("Dismiss", useUnmergedTree = true)
            .performSemanticsAction(SemanticsActions.RequestFocus)
        // Let the queued changed callbacks run.
        rule.waitForIdle()
        // Keyboard focus inside the message holds its time.
        assertEquals("notice-1" to true, reports.last())
        // A real click on the Undo control runs the message's action.
        rule.onNodeWithContentDescription("Undo", useUnmergedTree = true).performClick()
        // Let the action settle.
        rule.waitForIdle()
        // The action carried the message's id.
        assertEquals(listOf("notice-1"), actions)
        // A real click on Dismiss runs the message's dismiss.
        rule.onNodeWithContentDescription("Dismiss", useUnmergedTree = true).performClick()
        // Let the dismiss settle.
        rule.waitForIdle()
        // The dismiss carried the message's id.
        assertEquals(listOf("notice-1"), dismissed)
        // The host drops the dismissed message from the overlay.
        rule.runOnIdle { state.items.set(emptyList()) }
        // Let the overlay redraw without the message.
        rule.waitForIdle()
        // The message is gone from the screen.
        rule.onNodeWithContentDescription("Undo", useUnmergedTree = true).assertDoesNotExist()
        // With no message and no running animation, the screen is idle again.
        assertFalse("the overlay asks for frames after the message goes", SlintMotionRuntime.active)
    }
}
