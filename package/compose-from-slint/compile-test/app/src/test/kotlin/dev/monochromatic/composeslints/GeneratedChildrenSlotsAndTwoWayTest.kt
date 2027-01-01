package dev.monochromatic.composeslints

// What: `androidx.compose.runtime.Composable` marks the small recomposition counters the test places beside
// the generated screen.
// Why: the counters show that changing one two-way property recomposes only the node reading it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.semantics.SemanticsNode` is a node whose bounds and semantics the test reads.
// Why: the tests assert what a listener sees and which places Slint drew.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SemanticsNode } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsNode
// What: `androidx.compose.ui.test.*` brings the Compose test rule, finders and click actions.
// Why: the tests draw the generated screens, click their real buttons and read their screen-reader tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, onNodeWithText, performClick } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
// What: `dev.monochromatic.composeslints.screens.*` imports the generated screens, states and global object.
// Why: each case draws the exact Kotlin the generator wrote from its `.slint` example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ChildrenSlots, ChildrenSlotsState, Meter, TwoWaySample, TwoWaySampleState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.ChildrenSlots
import dev.monochromatic.composeslints.screens.ChildrenSlotsState
import dev.monochromatic.composeslints.screens.Meter
import dev.monochromatic.composeslints.screens.TwoWaySample
import dev.monochromatic.composeslints.screens.TwoWaySampleState
// What: `org.junit.*` brings assertions, the rule field and the test annotations.
// Why: one Robolectric case runs each user action on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class GeneratedChildrenSlotsAndTwoWayTest` holds the drawn checks for slots and two-way bindings.
// Why: a listener sees children appear inside a nested stop and layout, see `if`/`for` cells move, and sees
// both sides of a two-way binding change together.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated children slots and two-way bindings', () => { it('...', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedChildrenSlotsAndTwoWayTest {
    // What: `composeTestRule` hosts one generated window per case in an empty activity.
    // Why: the Compose test rule draws it and exposes every node's place, text and screen-reader name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `resetMeter()` puts the shared global back at its written starting value before each case.
    // Why: a global is one singleton for the whole run, so a click in one case must not change the next case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // beforeEach(() => { Meter.level.set(40); });
    // ```
    @Before
    fun resetMeter() {
        Meter.level.set(40)
    }


    // What: `assertPlace` checks one node's logical place and size against Slint's numbers.
    // Why: Slint's layout solver owns the expected cells, so a wrong slot cell shows up in logical pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function assertPlace(node, x, y, width, height, name) { ... }
    // ```
    private fun assertPlace(node: SemanticsNode, x: Float, y: Float, width: Float, height: Float, name: String) {
        // Device density converts Compose pixel bounds to Slint logical pixels.
        val density = composeTestRule.density.density
        // The node's bounds in window pixels.
        val bounds = node.boundsInRoot
        // Pixel rounding tolerance in logical pixels.
        val tolerance = 0.75f
        assertEquals("$name x", x.toDouble(), (bounds.left / density).toDouble(), tolerance.toDouble())
        assertEquals("$name y", y.toDouble(), (bounds.top / density).toDouble(), tolerance.toDouble())
        assertEquals("$name width", width.toDouble(), (bounds.width / density).toDouble(), tolerance.toDouble())
        assertEquals("$name height", height.toDouble(), (bounds.height / density).toDouble(), tolerance.toDouble())
    }

    // What: `childrenSlotsShowNestedChildrenInLayoutCellsAndToggleAnIfRow` clicks a slot child.
    // Why: a slot's children must draw in the component's layout, keep their state across an `if` change,
    // and the caller's expressions must reach the supplied child's bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('children slots draw layout cells and toggle an if row', () => { ... });
    // ```
    @Test
    fun childrenSlotsShowNestedChildrenInLayoutCellsAndToggleAnIfRow() {
        // The generated window state whose properties and fields the test drives.
        val state = ChildrenSlotsState()
        // Counts each repeated slot child's state creation, which is one composition of that row.
        var rowsMade = 0
        // Install the generated callback before the window's repeated rows are composed.
        state.rowMade.f = { rowsMade += 1 }
        // Draw the generated window.
        composeTestRule.setContent {
            ChildrenSlots(state)
        }
        composeTestRule.waitForIdle()
        // The two repeated slot rows each made one state.
        assertEquals(2, rowsMade)
        // Slint 1.19.1 numbers for the Shelf layout: 4 px padding, 2 px spacing, 10 px heading,
        // 8 px direct child, 20 px if cell, two 12 px for rows and 6 px footer inside the 200 x 120 slot.
        assertPlace(composeTestRule.onNodeWithContentDescription("heading").fetchSemanticsNode(), 4f, 4f, 192f, 10f, "heading")
        assertPlace(composeTestRule.onNodeWithContentDescription("direct").fetchSemanticsNode(), 4f, 16f, 40f, 8f, "direct")
        assertPlace(composeTestRule.onNodeWithContentDescription("extra").fetchSemanticsNode(), 4f, 26f, 40f, 20f, "extra")
        assertPlace(composeTestRule.onNodeWithContentDescription("oak").fetchSemanticsNode(), 4f, 48f, 40f, 12f, "oak")
        assertPlace(composeTestRule.onNodeWithContentDescription("elm").fetchSemanticsNode(), 4f, 62f, 40f, 12f, "elm")
        assertPlace(composeTestRule.onNodeWithContentDescription("footer").fetchSemanticsNode(), 4f, 76f, 192f, 6f, "footer")
        // The inherited stop shows its caller's TouchArea inside its root at the written place.
        assertPlace(composeTestRule.onNodeWithContentDescription("tap child").fetchSemanticsNode(), 10f, 140f, 80f, 24f, "inside")
        // The caller's text reads the window property the slot child will toggle.
        composeTestRule.onNodeWithText("extra on").assertIsDisplayed()
        // Click the slot child's button inside the inherited stop.
        composeTestRule.onNodeWithContentDescription("tap child").performClick()
        composeTestRule.waitForIdle()
        // The window property changed and the drawn text followed it.
        assertFalse(state.extra.value)
        composeTestRule.onNodeWithText("extra off").assertIsDisplayed()
        // The absent if cell leaves no place or spacing: Slint moves oak to y 26, elm to 40, footer to 54.
        composeTestRule.onNodeWithContentDescription("extra").assertDoesNotExist()
        assertPlace(composeTestRule.onNodeWithContentDescription("oak").fetchSemanticsNode(), 4f, 26f, 40f, 12f, "oak hidden")
        assertPlace(composeTestRule.onNodeWithContentDescription("elm").fetchSemanticsNode(), 4f, 40f, 40f, 12f, "elm hidden")
        assertPlace(composeTestRule.onNodeWithContentDescription("footer").fetchSemanticsNode(), 4f, 54f, 192f, 6f, "footer hidden")
        // The unchanged repeated slot rows kept their state and were not made again.
        assertEquals(2, rowsMade)
        // Click again: the if cell returns and the rows still keep their state.
        composeTestRule.onNodeWithContentDescription("tap child").performClick()
        composeTestRule.waitForIdle()
        assertTrue(state.extra.value)
        composeTestRule.onNodeWithContentDescription("extra").assertIsDisplayed()
        assertEquals(2, rowsMade)
    }

    // What: `twoWayBindingsKeepOneValueAcrossChildrenAndAGlobal` clicks buttons on both sides of each link.
    // Why: a listener sees the window, the page, its panel and the dial change together, and the right-hand
    // side wins the starting value Slint takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('two-way bindings stay one across components and a global', () => { ... });
    // ```
    @Test
    fun twoWayBindingsKeepOneValueAcrossChildrenAndAGlobal() {
        // The generated window state whose linked properties the test reads.
        val state = TwoWaySampleState()
        // Draw the generated window.
        composeTestRule.setContent {
            TwoWaySample(state)
        }
        composeTestRule.waitForIdle()
        // Window page-scroll 33 wins over the panel's 7 and the default 0 through both links.
        assertEquals(33f, state.pageScroll.value, 0.001f)
        assertEquals(33f, state.page.scrollY.value, 0.001f)
        assertEquals(33f, state.page.panel.contentY.value, 0.001f)
        // The panel's drawn text reads that 33 logical pixel value.
        composeTestRule.onNodeWithText("middle").assertIsDisplayed()
        // The global Meter's 40 wins over the dial's local default 0.
        assertEquals(40, state.level.value)
        assertEquals(40, Meter.level.value)
        assertEquals(40, state.dial.level.value)
        // The dial's drawn text reads that 40.
        composeTestRule.onNodeWithText("forty").assertIsDisplayed()
        // Click the panel's own button, which writes the panel's content-y side of the chain.
        composeTestRule.onNodeWithContentDescription("nudge panel").performClick()
        composeTestRule.waitForIdle()
        // All three properties now hold 43 and the panel's drawn text says past.
        assertEquals(43f, state.page.panel.contentY.value, 0.001f)
        assertEquals(43f, state.page.scrollY.value, 0.001f)
        assertEquals(43f, state.pageScroll.value, 0.001f)
        composeTestRule.onNodeWithText("past").assertIsDisplayed()
        // Click the window's button, which writes the window's page-scroll side of the chain.
        composeTestRule.onNodeWithContentDescription("move page").performClick()
        composeTestRule.waitForIdle()
        // All three properties return to 33 and the panel's drawn text says middle.
        assertEquals(33f, state.pageScroll.value, 0.001f)
        assertEquals(33f, state.page.scrollY.value, 0.001f)
        assertEquals(33f, state.page.panel.contentY.value, 0.001f)
        composeTestRule.onNodeWithText("middle").assertIsDisplayed()
        // Click the dial's own button, which writes the dial's level side of the global link.
        composeTestRule.onNodeWithContentDescription("bump dial").performClick()
        composeTestRule.waitForIdle()
        // Both the dial and the global hold 41 and the dial's drawn text says raised.
        assertEquals(41, state.dial.level.value)
        assertEquals(41, Meter.level.value)
        composeTestRule.onNodeWithText("raised").assertIsDisplayed()
        // Click the window's button, which writes the global Meter's side of the link.
        composeTestRule.onNodeWithContentDescription("raise global").performClick()
        composeTestRule.waitForIdle()
        // Both sides hold 42 and the dial's drawn text says high.
        assertEquals(42, state.level.value)
        assertEquals(42, Meter.level.value)
        assertEquals(42, state.dial.level.value)
        composeTestRule.onNodeWithText("high").assertIsDisplayed()
    }

    // What: `oneTwoWayChangeRecomposesOnlyTheReaderOfThatProperty` counts the reads beside the screen.
    // Why: changing page-scroll must not recompose the dial's reader, and changing the dial's level must
    // not recompose the page's reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('one two-way change recomposes only its reader', () => { ... });
    // ```
    @Test
    fun oneTwoWayChangeRecomposesOnlyTheReaderOfThatProperty() {
        // The generated window state shared with the two counters.
        val state = TwoWaySampleState()
        // Counts how many times the page's scroll reader composed.
        var pageReads = 0
        // Counts how many times the dial's level reader composed.
        var dialReads = 0
        // Draw the generated window beside one small reader composable for each linked property.
        composeTestRule.setContent {
            TwoWaySample(state)
            PageScrollReader(state) { pageReads += 1 }
            DialLevelReader(state) { dialReads += 1 }
        }
        composeTestRule.waitForIdle()
        // Both readers composed once for the first draw.
        assertTrue(pageReads > 0)
        assertTrue(dialReads > 0)
        // Reset the counts before the page side changes.
        pageReads = 0
        dialReads = 0
        // A panel write changes the page chain.
        composeTestRule.onNodeWithContentDescription("nudge panel").performClick()
        composeTestRule.waitForIdle()
        // The page reader composed once more; the dial reader did not compose at all.
        assertEquals(1, pageReads)
        assertEquals(0, dialReads)
        // Reset the counts before the dial side changes.
        pageReads = 0
        dialReads = 0
        // A dial write changes the global level.
        composeTestRule.onNodeWithContentDescription("bump dial").performClick()
        composeTestRule.waitForIdle()
        // The dial reader composed once more; the page reader did not compose at all.
        assertEquals(0, pageReads)
        assertEquals(1, dialReads)
    }
}

// What: `PageScrollReader` reads the generated page's two-way scroll property in composition.
// Why: the count beside the screen shows whether a change to another property recomposed this reader.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function PageScrollReader(state: TwoWaySampleState, onRead: () => void) { onRead(); state.page.scrollY.value; }
// ```
@Composable
private fun PageScrollReader(state: TwoWaySampleState, onRead: () -> Unit) {
    // Count this composition.
    onRead()
    // Read the linked property so Compose invalidates this composable only when it changes.
    state.page.scrollY.value
}

// What: `DialLevelReader` reads the generated dial's two-way level property in composition.
// Why: the count beside the screen shows whether a change to another property recomposed this reader.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DialLevelReader(state: TwoWaySampleState, onRead: () => void) { onRead(); state.dial.level.value; }
// ```
@Composable
private fun DialLevelReader(state: TwoWaySampleState, onRead: () -> Unit) {
    // Count this composition.
    onRead()
    // Read the linked property so Compose invalidates this composable only when it changes.
    state.dial.level.value
}
