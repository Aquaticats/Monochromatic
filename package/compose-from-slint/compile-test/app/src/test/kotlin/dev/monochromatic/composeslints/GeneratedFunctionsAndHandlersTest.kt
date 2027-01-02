package dev.monochromatic.composeslints

// What: `androidx.compose.ui.test.*` brings the Compose test rule, finders and assertions.
// Why: the tests draw generated windows and click the real buttons a listener touches.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, performClick } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick

// What: `dev.monochromatic.composeslints.screens.*` imports the generated windows and their state classes.
// Why: each case renders the exact Kotlin the generator wrote from its `.slint` example.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as screens from './screens';
// ```
import dev.monochromatic.composeslints.screens.Functions
import dev.monochromatic.composeslints.screens.FunctionsState
import dev.monochromatic.composeslints.screens.GlobalCallbacks
import dev.monochromatic.composeslints.screens.GlobalCallbacksState
import dev.monochromatic.composeslints.screens.Handlers
import dev.monochromatic.composeslints.screens.HandlersState
import dev.monochromatic.composeslints.screens.InitAfterValues
import dev.monochromatic.composeslints.screens.InitAfterValuesState
import dev.monochromatic.composeslints.screens.InitCallbacks
import dev.monochromatic.composeslints.screens.InitCallbacksState

// What: `org.junit.*` brings assertions, the rule field and the test annotations.
// Why: each case runs the generated Compose tree on the host JVM under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class GeneratedFunctionsAndHandlersTest` checks functions, handlers, init callbacks and global callbacks.
// Why: a listener sees Slint's numbers and timing after a click, a changed property that runs later, and init order.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated functions and handlers', () => { it('...', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedFunctionsAndHandlersTest {
    // What: `composeTestRule` hosts one generated window per case in an empty activity.
    // Why: the rule draws it and lets the test click a real button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `functionsUseSlintNumbersAndCallTheGlobalAndCallback` drives a function-driven click.
    // Why: `7 / 2 * 2 + 2` is 9 in Slint (float division then truncation), not 8 from Kotlin's integer division.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('functions keep Slint numbers', () => { ... });
    // ```
    @Test
    fun functionsUseSlintNumbersAndCallTheGlobalAndCallback() {
        // The generated state whose properties hold the function results.
        val state = FunctionsState()
        // The values the function's callback receives on two clicks.
        val received = ArrayList<Int>()
        state.chosen.f = { value -> received.add(value) }
        // Draw the generated window.
        composeTestRule.setContent {
            Functions(state)
        }
        composeTestRule.waitForIdle()
        // Slint's float division and truncation give 9 for share(7, 2), 0.75 for half(1.5), and 15 for line(10px, 3).
        assertEquals(9, state.shared.value)
        assertEquals(0.75f, state.halved.value, 0.0001f)
        assertEquals(15f, state.measured.value, 0.0001f)
        // Slint's floor, round and ceil return ints, with round halfway away from zero.
        assertEquals(-2, state.cutOff.value)
        assertEquals(-3, state.halfRounded.value)
        assertEquals(2, state.risen.value)
        // The unwired pure callback returns its default empty string, so tag falls back to the value.
        assertEquals("leaf", state.tagLine.text.value)
        // A property binding block with a local and a return yields its value.
        assertEquals("oak!", state.labelled.value)
        // Two real clicks call the function, whose assignment is read at once before the callback is called.
        val button = composeTestRule.onNodeWithContentDescription("Run")
        button.performClick()
        composeTestRule.waitForIdle()
        button.performClick()
        composeTestRule.waitForIdle()
        assertEquals(listOf(2, 4), received)
        assertEquals(4, state.clicks.value)
    }

    // What: `handlersSeeOwnAssignmentsAndChangedRunsLater` drives two handler buttons.
    // Why: a handler sees its own assignment at once; a changed callback runs later, collapses and ignores a revert.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('handlers see own assignments and changed runs later', () => { ... });
    // ```
    @Test
    fun handlersSeeOwnAssignmentsAndChangedRunsLater() {
        // The generated state with the value, seen and later properties.
        val state = HandlersState()
        // Draw the generated window.
        composeTestRule.setContent {
            Handlers(state)
        }
        composeTestRule.waitForIdle()
        // Setting a property and reverting it in one handler produces no changed callback.
        composeTestRule.onNodeWithContentDescription("Blink").performClick()
        composeTestRule.waitForIdle()
        assertEquals(0, state.changes.value)
        assertEquals(0, state.later.value)
        // Run assigns value then reads it into seen in the same handler; changed runs after and sees seen's new value.
        composeTestRule.onNodeWithContentDescription("Run").performClick()
        composeTestRule.waitForIdle()
        assertEquals(4, state.value.value)
        assertEquals(4, state.seen.value)
        assertEquals(7, state.budget.value)
        assertTrue(state.allowed.value)
        assertEquals(1, state.changes.value)
        assertEquals(4, state.later.value)
    }

    // What: `initCallbacksRunInsideOut` draws the init example and reads the order string.
    // Why: Slint runs contained elements' init before the root's own init.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('init callbacks run inside out', () => { ... });
    // ```
    @Test
    fun initCallbacksRunInsideOut() {
        // The generated state whose order property collects the init order.
        val state = InitCallbacksState()
        // Draw the generated window, which creates the state and runs its init.
        composeTestRule.setContent {
            InitCallbacks(state)
        }
        composeTestRule.waitForIdle()
        // The two children ran in declaration order, then the root.
        assertEquals("abr", state.order.value)
        assertEquals(1, state.count.value)
    }

    // What: `initCallbacksSeeTheValuesFromAroundThem` opens a part behind an `if` beside a fixed part and three rows.
    // Why: Slint runs init once a part has its values and links. Run any earlier, the code saw only written defaults, and
    //      Settings did not put the keyboard on the row a listener came back from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('init callbacks see the values from around them', () => { ... });
    // ```
    @Test
    fun initCallbacksSeeTheValuesFromAroundThem() {
        // The generated state of the window, whose part behind the `if` is still closed.
        val state = InitAfterValuesState()
        composeTestRule.setContent {
            InitAfterValues(state)
        }
        composeTestRule.waitForIdle()
        assertEquals("the fixed part saw its value", 4, state.chosenInFixedPart.value)
        assertEquals("each row told its number to the window, in order", "123", state.rowsMade.value)
        assertEquals("the closed part ran nothing", -1, state.chosenBehindIf.value)
        // Open the part behind the `if`, which is linked to the window in both directions.
        composeTestRule.runOnIdle { state.open.set(true) }
        composeTestRule.waitForIdle()
        assertEquals("the opened part saw the linked value", 6, state.chosenBehindIf.value)
        assertFalse("and wrote its answer back through the link", state.start.value)
    }

    // What: `globalCallbacksAndChildFunctionsRun` draws the global callback example.
    // Why: the global callback's handler, a global function, a child component's public function and an unwired default all run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('global callbacks and child functions run', () => { ... });
    // ```
    @Test
    fun globalCallbacksAndChildFunctionsRun() {
        // The generated state whose summary property uses the global and child calls.
        val state = GlobalCallbacksState()
        // Draw the generated window.
        composeTestRule.setContent {
            GlobalCallbacks(state)
        }
        composeTestRule.waitForIdle()
        // The global callback handler returns "leaf!", doubled(3 + 2) is 10, and the unwired callback returns "".
        assertEquals("leaf! 10", state.summary.value)
        assertEquals("", state.missing.value)
        assertFalse(state.summary.value.isEmpty())
    }
}
