// What: `GeneratedMiddleChildGrowsTest` checks columns whose middle row grows while the screen stays open.
// Why: a listener sees the last row move down when the row above it gets taller.
package dev.monochromatic.composeslints

// What: `MaterialTheme` gives the generated screens the theme they draw inside.
// Why: generated screens read Material defaults for colours and text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

// What: `createComposeRule` and `onNodeWithTag` draw a screen and read a drawn row.
// Why: the checks read what a listener meets, the last row's drawn top edge.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag

// What: `assertTrue`, `Rule` and `Test` run the checks under JUnit.
// Why: Robolectric draws the generated screens on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertTrue, Rule, Test } from '@junit';
// ```
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: the generated screens and state classes come from `middle_child_grows.slint`.
// Why: the test draws the exact Kotlin the generator wrote for those fixtures.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MiddleChildGrows, ... } from './screens';
// ```
import dev.monochromatic.composeslints.screens.MiddleChildGrows
import dev.monochromatic.composeslints.screens.MiddleChildGrowsFromHiddenHelp
import dev.monochromatic.composeslints.screens.MiddleChildGrowsFromHiddenHelpState
import dev.monochromatic.composeslints.screens.MiddleChildGrowsFromInnerPreferred
import dev.monochromatic.composeslints.screens.MiddleChildGrowsFromInnerPreferredState
import dev.monochromatic.composeslints.screens.MiddleChildGrowsInFlickable
import dev.monochromatic.composeslints.screens.MiddleChildGrowsInFlickableState
import dev.monochromatic.composeslints.screens.MiddleChildGrowsInSlots
import dev.monochromatic.composeslints.screens.MiddleChildGrowsInSlotsState
import dev.monochromatic.composeslints.screens.MiddleChildGrowsInTrackedRow
import dev.monochromatic.composeslints.screens.MiddleChildGrowsInTrackedRowState
import dev.monochromatic.composeslints.screens.MiddleChildGrowsState
import dev.monochromatic.composeslints.screens.MiddleLayoutGrows
import dev.monochromatic.composeslints.screens.MiddleLayoutGrowsState
import dev.monochromatic.composeslints.screens.PageShapeBody
import dev.monochromatic.composeslints.screens.PageShapeBodyState
import dev.monochromatic.composeslints.screens.PageShapeGrows
import dev.monochromatic.composeslints.screens.PageShapeGrowsState

/** Checks that the last row of a column moves down when its middle row grows after the first frame. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w300dp-h400dp-mdpi")
class GeneratedMiddleChildGrowsTest {
    /** Rule that hosts a generated screen in an empty Compose activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Draws [content], reads the last row before and after [grow], and checks the row moved down. */
    private fun assertLastRowMovesDown(label: String, content: @androidx.compose.runtime.Composable () -> Unit, grow: () -> Unit) {
        composeTestRule.setContent {
            MaterialTheme {
                content()
            }
        }
        composeTestRule.waitForIdle()
        /** Drawn top edge of the last row before growth, in pixels at the test density. */
        val before = composeTestRule.onNodeWithTag("after", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot.top
        composeTestRule.runOnIdle {
            grow()
        }
        composeTestRule.waitForIdle()
        /** Drawn top edge of the last row after growth, in pixels at the test density. */
        val after = composeTestRule.onNodeWithTag("after", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot.top
        assertTrue("$label: the last row stays at $after, not below its earlier $before", after > before + 1f)
    }

    /** The control: the last row moves down when the middle row's written height grows. */
    @Test
    fun theLastRowMovesDownWhenTheMiddleRowGrows() {
        /** State of the generated control screen. */
        val state = MiddleChildGrowsState()
        assertLastRowMovesDown("plain column", { MiddleChildGrows(state) }) { state.grown.set(true) }
    }

    /** The last row moves down when the middle row grows inside child-slot components. */
    @Test
    fun theLastRowMovesDownWhenTheMiddleRowGrowsInSlots() {
        /** State of the generated slot component screen. */
        val state = MiddleChildGrowsInSlotsState()
        assertLastRowMovesDown("slot components", { MiddleChildGrowsInSlots(state) }) { state.grown.set(true) }
    }

    /** The last row moves down when a layout inside the middle row wraps more text. */
    @Test
    fun theLastRowMovesDownWhenTheMiddleRowFollowsInnerWrappedText() {
        /** State of the generated inner-preferred-height screen. */
        val state = MiddleChildGrowsFromInnerPreferredState()
        assertLastRowMovesDown("inner preferred height", { MiddleChildGrowsFromInnerPreferred(state) }) { state.grown.set(true) }
    }

    /** The last row moves down when a hidden layout inside the middle row appears with wrapped text. */
    @Test
    fun theLastRowMovesDownWhenTheMiddleRowFollowsHiddenHelp() {
        /** State of the generated hidden-help screen. */
        val state = MiddleChildGrowsFromHiddenHelpState()
        assertLastRowMovesDown("hidden help", { MiddleChildGrowsFromHiddenHelp(state) }) { state.grown.set(true) }
    }

    /** The last row moves down when a layout in the middle grows from its wrapped text. */
    @Test
    fun theLastRowMovesDownWhenTheMiddleLayoutGrowsFromItsText() {
        /** State of the generated middle-layout screen. */
        val state = MiddleLayoutGrowsState()
        assertLastRowMovesDown("middle layout", { MiddleLayoutGrows(state) }) { state.grown.set(true) }
    }

    /** The last row moves down when the page-shaped field block's support area grows. */
    @Test
    fun theLastRowMovesDownWhenThePageShapedSupportAreaGrows() {
        /** State of the generated page-shaped screen. */
        val state = PageShapeGrowsState()
        assertLastRowMovesDown("page shape", { PageShapeGrows(state) }) { state.grown.set(true) }
    }

    /** The last row moves down when the page-shaped body is the drawn root given its size by the test. */
    @Test
    fun theLastRowMovesDownWhenThePageShapedBodyIsDrawnDirectly() {
        /** State of the generated page-shaped body. */
        val state = PageShapeBodyState()
        assertLastRowMovesDown("direct page body", {
            Box(Modifier.requiredSize(360.dp, 400.dp)) {
                PageShapeBody(state, Modifier.fillMaxSize())
            }
        }) { state.grown.set(true) }
    }

    /** The last row moves down when the growing column sits in a Flickable. */
    @Test
    fun theLastRowMovesDownWhenTheGrowingColumnSitsInAFlickable() {
        /** State of the generated Flickable screen. */
        val state = MiddleChildGrowsInFlickableState()
        assertLastRowMovesDown("in flickable", { MiddleChildGrowsInFlickable(state) }) { state.grown.set(true) }
    }

    /** The last row moves down when the growing column sits inside a fold row that records its place. */
    @Test
    fun theLastRowMovesDownWhenTheGrowingColumnSitsInATrackedRow() {
        /** State of the generated tracked-row screen. */
        val state = MiddleChildGrowsInTrackedRowState()
        assertLastRowMovesDown("in tracked row", { MiddleChildGrowsInTrackedRow(state) }) { state.grown.set(true) }
    }
}
