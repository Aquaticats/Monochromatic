// What: changes a cell's size after a first measurement in which a child wrote a state, and looks at the drawn width.
// Why: Compose 1.13.1 forgets a layout that reads a kept value while states are written in the same measurement, so the
// layout kept the old width for good: a song found by typing letter by letter was cut beside an empty half row.
package screensonce.runtime

// What: `Box`, `fillMaxSize` and `requiredSize` give the test a window and a child that fills its cell.
// Why: the width of the filling child is the width the layout gave the cell.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `Composable` marks a block that draws, `derivedStateOf` keeps a worked out value, `mutableStateOf` holds a value.
// Why: the cell's size is a kept value, as in every generated screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, derivedStateOf, mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.mutableStateOf
// What: `Modifier` configures a child, `Layout` is a child with its own measuring, `onSizeChanged` reports a new size.
// Why: one child writes a state while it is measured, and the next one reads a kept value while it is measured.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, Layout, onSizeChanged } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.testTag
// What: these find a child by its name and compare its width.
// Why: the test judges the drawn width and no inner state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertWidthIsEqualTo, createComposeRule, onNodeWithTag } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp
// What: JUnit runs the cases and Robolectric gives them Android without a device.
// Why: a real measurement needs Compose's Android window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from 'vitest';
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// Width of the words at first, in logical pixels.
private const val FIRST_WIDTH: Float = 40f

// Width of the longer words that come later.
private const val LATER_WIDTH: Float = 90f

// Checks both layouts that measure with kept sizes.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w600dp-h400dp-mdpi")
class SlintLayoutHearsOfLaterSizesTest {
    // Compose test rule that hosts the layout.
    @get:Rule
    val rule = createComposeRule()

    // What: draws `layout` with two cells and then makes the first one wider.
    // Why: the first child writes a state that the kept size reads too, without changing the size. The second child reads
    // another kept value, at which Compose tells every reader about the write, still inside the layout's measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function theWordsGetTheirLaterWidthIn(layout: (content: () => void) => void): void { ... }
    // ```
    private fun theWordsGetTheirLaterWidthIn(layout: @Composable (@Composable SlintBoxScope.() -> Unit) -> Unit) {
        // Width the words ask for.
        val words = mutableStateOf(FIRST_WIDTH)
        // How often the first child got a size.
        val written = mutableStateOf(0)
        // The kept size of the first cell. It reads `written`, which never changes its answer.
        val kept = derivedStateOf { LayoutInfo(preferred = if (written.value >= 0) words.value else 0f) }
        // A kept value that nobody has asked for before the second child is measured.
        val asked = derivedStateOf { written.value >= 0 }
        rule.setContent {
            Box(modifier = Modifier.requiredSize(400.dp, 48.dp)) {
                layout {
                    Cell(infoH = { kept.value }) {
                        Box(modifier = Modifier.testTag("words").fillMaxSize().onSizeChanged { written.value += 1 })
                    }
                    Cell(infoH = { LayoutInfo(preferred = FIRST_WIDTH) }) {
                        Layout(content = { }, modifier = Modifier.fillMaxSize()) { _, constraints ->
                            check(asked.value)
                            layout(constraints.maxWidth, constraints.maxHeight) { }
                        }
                    }
                }
            }
        }
        rule.onNodeWithTag("words").assertWidthIsEqualTo(FIRST_WIDTH.dp)
        rule.runOnIdle { words.value = LATER_WIDTH }
        rule.onNodeWithTag("words").assertWidthIsEqualTo(LATER_WIDTH.dp)
    }

    // What: draws `layout` with a first child that makes Compose move on, and a second one whose own measuring makes the
    // first cell wider.
    // Why: the layout was made with the old width, and reading the sizes again must not hide that. A heading that learned
    // only while it was measured that it needs two lines put the whole play bar too low (2027-01-02).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function theWordsGetTheWidthAChildFindsOutIn(layout: (content: () => void) => void): void { ... }
    // ```
    private fun theWordsGetTheWidthAChildFindsOutIn(layout: @Composable (@Composable SlintBoxScope.() -> Unit) -> Unit) {
        // Whether the second child has been measured.
        val found = mutableStateOf(false)
        // The kept size of the first cell, which the second child's measuring changes.
        val kept = derivedStateOf { LayoutInfo(preferred = if (found.value) LATER_WIDTH else FIRST_WIDTH) }
        // A kept value that nobody has asked for before the first child is measured.
        val asked = derivedStateOf { FIRST_WIDTH < LATER_WIDTH }
        rule.setContent {
            Box(modifier = Modifier.requiredSize(400.dp, 48.dp)) {
                layout {
                    Cell(infoH = { kept.value }) {
                        Layout(content = { }, modifier = Modifier.testTag("words").fillMaxSize()) { _, constraints ->
                            check(asked.value)
                            layout(constraints.maxWidth, constraints.maxHeight) { }
                        }
                    }
                    Cell(infoH = { LayoutInfo(preferred = FIRST_WIDTH) }) {
                        Box(modifier = Modifier.fillMaxSize().onSizeChanged { found.value = true })
                    }
                }
            }
        }
        rule.onNodeWithTag("words").assertWidthIsEqualTo(LATER_WIDTH.dp)
    }

    // A row gives its words the width they need after its first measurement too.
    @Test
    fun aRowGivesItsWordsTheWidthTheyNeedLater() {
        theWordsGetTheirLaterWidthIn { content ->
            SlintHorizontalLayout(alignment = BoxAlignment.Start, content = content)
        }
    }

    // A layout that wraps does the same.
    @Test
    fun aWrappingLayoutGivesItsWordsTheWidthTheyNeedLater() {
        theWordsGetTheirLaterWidthIn { content -> SlintFlexboxLayout(content = content) }
    }

    // A row notices a size that changed while it measured its children.
    @Test
    fun aRowGivesItsWordsTheWidthAChildFindsOut() {
        theWordsGetTheWidthAChildFindsOutIn { content ->
            SlintHorizontalLayout(alignment = BoxAlignment.Start, content = content)
        }
    }

    // A layout that wraps does the same.
    @Test
    fun aWrappingLayoutGivesItsWordsTheWidthAChildFindsOut() {
        theWordsGetTheWidthAChildFindsOutIn { content -> SlintFlexboxLayout(content = content) }
    }
}
