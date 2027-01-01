package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the app's text defaults around the generated window.
// Why: generated screens draw inside the app's Material theme, so their text measures as on a phone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.test.*` draws the generated window and reads drawn bounds and screen-reader nodes.
// Why: the test checks what a listener sees: the card's height and the width of the line and list row inside it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
// What: `dev.monochromatic.composeslints.screens.FlickableSizedRow` and its state are the generated example.
// Why: the test renders the exact Kotlin the generator wrote from `flickable_sized_row.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FlickableSizedRow, FlickableSizedRowState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.FlickableSizedRow
import dev.monochromatic.composeslints.screens.FlickableSizedRowState
// What: `org.junit.*` brings assertions, the rule field and the Robolectric runner.
// Why: the generated window is drawn and measured under Robolectric's Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertTrue, Rule, Test, runWith } from 'test';
// ```
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `CARD_WIDTH` is the `200px` width the example writes on the card and its row content.
// Why: the line and list row must fill that width when the layout assigns it to the Flickable and list.
//
// In TS you'd write (pseudocode):
// ```ts
// const CARD_WIDTH = 200;
// ```
private const val CARD_WIDTH: Float = 200f

// What: `CARD_MAX_HEIGHT` is the `100px` upper bound the example writes on the card's height.
// Why: a Flickable measured at zero width wraps its sentence into many lines and hits this bound instead of its
// natural one-line or two-line height.
//
// In TS you'd write (pseudocode):
// ```ts
// const CARD_MAX_HEIGHT = 100;
// ```
private const val CARD_MAX_HEIGHT: Float = 100f

// What: `class GeneratedFlickableSizedRowTest` checks the drawn sizes of mapped scrollable elements in a layout.
// Why: a Flickable or ListView laid out by a layout must record its assigned width so its content and rows wrap,
// measure and fill that width instead of collapsing to zero.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated sized Flickable and ListView', () => { it('fills the assigned width', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedFlickableSizedRowTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the test reads real drawn bounds of the card, line and list row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `sizedRowFillsItsAssignedWidthAndKeepsTheCardShort` draws the generated example.
    // Why: before the layout recorded the Flickable and list widths, the line and list row were zero wide and the
    // card hit its maximum height; after the fix the line and row fill the 200 dp column and the card stays short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('sized row fills its assigned width', () => { ... });
    // ```
    @Test
    fun sizedRowFillsItsAssignedWidthAndKeepsTheCardShort() {
        // The generated state of the sized-row example.
        val state = FlickableSizedRowState()
        // Draw the generated window.
        rule.setContent {
            MaterialTheme {
                FlickableSizedRow(state)
            }
        }
        // Wait for the first layout and draw pass.
        rule.waitForIdle()
        // Device pixels per dp at the test's mdpi density.
        val density = rule.density.density
        // The card follows the Flickable's measured height instead of reaching its 100 dp maximum.
        val card = rule.onNodeWithContentDescription("Measured card").fetchSemanticsNode().boundsInRoot
        val cardHeight = card.height / density
        assertTrue("card height was $cardHeight, expected below $CARD_MAX_HEIGHT", cardHeight < CARD_MAX_HEIGHT)
        assertTrue("card height was $cardHeight, expected more than zero", cardHeight > 0f)
        // The content inside the Flickable fills the width the layout assigned to it.
        val fill = rule.onNodeWithTag("fill", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val fillWidth = fill.width / density
        assertTrue(
            "fill width was $fillWidth (assigned ${state.body.assignedWidth}, card $cardHeight), expected over half of $CARD_WIDTH",
            fillWidth > CARD_WIDTH / 2f,
        )
        // The wrapped line is drawn and speaks its written label.
        rule.onNodeWithContentDescription("Measured line").assertExists()
        // The list row fills the width the layout assigned to the list.
        val row = rule.onNodeWithContentDescription("Measured list row").fetchSemanticsNode().boundsInRoot
        val rowWidth = row.width / density
        assertTrue(
            "list row width was $rowWidth (assigned ${state.list.assignedWidth}), expected over half of $CARD_WIDTH",
            rowWidth > CARD_WIDTH / 2f,
        )
    }
}
