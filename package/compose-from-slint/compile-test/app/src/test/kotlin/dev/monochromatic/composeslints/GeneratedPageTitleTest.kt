// What: draws the generated Memory page title long and short in both reading directions and checks its drawn bounds.
// Why: a page title too long for its place must stay inside the page padding and end in dots instead of running off.
package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.layout.Box` and `requiredSize` hold the page at its written window size.
// Why: the title bounds must be checked in the same 411 by 891 window the player draws.
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` supplies the app's text defaults around the generated page.
// Why: generated screens draw inside the app's Material theme as on a phone.
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.CompositionLocalProvider` supplies the reading direction to one drawn page.
// Why: the title layout must stay inside the padding when the page mirrors right to left.
import androidx.compose.runtime.CompositionLocalProvider
// What: `androidx.compose.ui.Modifier`, `LocalLayoutDirection`, `testTag` and `unit.*` place and orient the page.
// Why: the page fills a 411 by 891 logical pixel window and the test reads its logical bounds.
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
// What: the generated player Memory page and its state.
// Why: the test draws the exact Kotlin the generator writes from the player's Slint files.
import dev.monochromatic.composeslints.player.MemoryPage
import dev.monochromatic.composeslints.player.MemoryPageState
// What: JUnit and Robolectric draw the generated page on the host JVM with real Compose graphics.
// Why: the checks read the drawn bounds and text layout a listener sees.
import kotlin.math.abs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `LONG_TITLE` is a title longer than the page header leaves beside its Back target.
// Why: the long case must elide inside the padding while the short case is drawn whole.
private const val LONG_TITLE: String = "Memory for every track level and its loudest peak"

// What: `FITTING_TITLE` is a short title that fits the page header's title cell.
// Why: a title that fits must be drawn whole with no ellipsis.
private const val FITTING_TITLE: String = "Memory"

// What: `WINDOW_WIDTH` and `WINDOW_HEIGHT` are the page window in logical pixels.
// Why: they match the player's 411 by 891 conformance window.
private const val WINDOW_WIDTH: Float = 411f
private const val WINDOW_HEIGHT: Float = 891f

// What: `WHOLE_PIXEL_TOLERANCE` absorbs whole-pixel rounding in the drawn bounds.
// Why: Compose places nodes at whole pixels while the layout solves logical lengths.
private const val WHOLE_PIXEL_TOLERANCE: Float = 1.5f

// What: `GeneratedPageTitleTest` checks the drawn page title's place and ellipsis left to right and right to left.
// Why: a title too long for its place must keep the page padding and end in dots as Slint draws it.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedPageTitleTest {
    // What: `rule` hosts the generated page in an empty activity.
    // Why: the test draws the real generated page and reads its tagged title node.
    @get:Rule
    val rule = createComposeRule()

    // What: `show(direction)` draws the Memory page with a long title in the given reading direction.
    // Why: both directions must keep the title inside the page's own padding.
    private fun show(direction: LayoutDirection): MemoryPageState {
        // The generated page state carrying the invented page content.
        val state = MemoryPageState().apply {
            label.set(LONG_TITLE)
            value.set(32)
            minimum.set(1)
            maximum.set(100)
            step.set(16)
            decreaseDescription.set("Decrease memory for track levels")
            increaseDescription.set("Increase memory for track levels")
            memoryChosen.set(true)
            resetLine.set("Reset to Automatic")
        }
        // Draw the generated page in a fixed-size window as the player draws it.
        rule.setContent {
            CompositionLocalProvider(LocalLayoutDirection provides direction) {
                MaterialTheme {
                    Box(Modifier.requiredSize(WINDOW_WIDTH.dp, WINDOW_HEIGHT.dp).testTag("bench-root")) {
                        Box(Modifier.requiredSize(WINDOW_WIDTH.dp, WINDOW_HEIGHT.dp)) {
                            MemoryPage(state)
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        return state
    }

    // What: `logicalBounds(node)` converts one drawn node's bounds to logical pixels.
    // Why: Slint's sizes and the page paddings are logical pixels.
    private fun logicalBounds(node: SemanticsNode): FloatArray {
        val density = rule.density.density
        val bounds = node.boundsInRoot
        return floatArrayOf(
            bounds.left / density,
            bounds.top / density,
            bounds.width / density,
            bounds.height / density,
        )
    }

    // What: `titleLayout()` reads the drawn title's text layout result.
    // Why: the layout result carries whether the drawn line ends in an ellipsis.
    private fun titleLayout(): TextLayoutResult {
        val results = ArrayList<TextLayoutResult>()
        rule.runOnIdle {
            rule.onNodeWithTag("title", useUnmergedTree = true)
                .fetchSemanticsNode()
                .config[SemanticsActions.GetTextLayoutResult]
                .action
                ?.invoke(results)
        }
        assertEquals("title layout results", 1, results.size)
        return results[0]
    }

    // What: `titleStaysInsidePaddingAndElides(direction)` checks the long title and then a fitting one.
    // Why: the long title must end in dots inside the padding, and the fitting title must draw whole.
    private fun titleStaysInsidePaddingAndElides(direction: LayoutDirection) {
        // Draw the page with the long title.
        val state = show(direction)
        // The header layout's own padding and the title node's drawn bounds.
        val paddingLeft = state.header.paddingLeft.value
        val paddingRight = state.header.paddingRight.value
        val title = logicalBounds(rule.onNodeWithTag("title", useUnmergedTree = true).fetchSemanticsNode())
        val titleLeft = title[0]
        val titleRight = title[0] + title[2]
        // The long title lies inside the page's own start and end padding.
        assertTrue(
            "$direction long title left $titleLeft was left of padding $paddingLeft",
            titleLeft >= paddingLeft - WHOLE_PIXEL_TOLERANCE,
        )
        assertTrue(
            "$direction long title right $titleRight was right of padding ${WINDOW_WIDTH - paddingRight}",
            titleRight <= WINDOW_WIDTH - paddingRight + WHOLE_PIXEL_TOLERANCE,
        )
        // The title fills the room left beside the Back target and ends at the padding's inner edge.
        if (direction == LayoutDirection.Ltr) {
            assertTrue(
                "long title right $titleRight did not reach ${WINDOW_WIDTH - paddingRight}",
                abs(titleRight - (WINDOW_WIDTH - paddingRight)) <= WHOLE_PIXEL_TOLERANCE,
            )
        } else {
            assertTrue(
                "long title left $titleLeft did not reach $paddingLeft",
                abs(titleLeft - paddingLeft) <= WHOLE_PIXEL_TOLERANCE,
            )
        }
        // The drawn line ends with dots instead of running off the page.
        assertTrue("long title was not ellipsized", titleLayout().isLineEllipsized(0))
        // Replace the title with one that fits its place.
        rule.runOnIdle { state.label.set(FITTING_TITLE) }
        rule.waitForIdle()
        // The fitting title is drawn whole with no dots.
        val fitting = logicalBounds(rule.onNodeWithTag("title", useUnmergedTree = true).fetchSemanticsNode())
        val fittingLeft = fitting[0]
        val fittingRight = fitting[0] + fitting[2]
        assertTrue(
            "$direction fitting title left $fittingLeft was left of padding $paddingLeft",
            fittingLeft >= paddingLeft - WHOLE_PIXEL_TOLERANCE,
        )
        assertTrue(
            "$direction fitting title right $fittingRight was right of padding ${WINDOW_WIDTH - paddingRight}",
            fittingRight <= WINDOW_WIDTH - paddingRight + WHOLE_PIXEL_TOLERANCE,
        )
        val fittingLayout = titleLayout()
        assertFalse("fitting title was ellipsized", fittingLayout.isLineEllipsized(0))
        assertEquals(FITTING_TITLE, fittingLayout.layoutInput.text.text)
    }

    // What: `longTitleStaysInsidePaddingLeftToRight` checks the title in a left-to-right page.
    // Why: the reported Memory page at 411 dp ran to the window edge without dots.
    @Test
    fun longTitleStaysInsidePaddingLeftToRight() {
        titleStaysInsidePaddingAndElides(LayoutDirection.Ltr)
    }

    // What: `longTitleStaysInsidePaddingRightToLeft` checks the title in a right-to-left page.
    // Why: the mirrored page must keep the title inside its padding and elide the same way.
    @Test
    fun longTitleStaysInsidePaddingRightToLeft() {
        titleStaysInsidePaddingAndElides(LayoutDirection.Rtl)
    }
}
