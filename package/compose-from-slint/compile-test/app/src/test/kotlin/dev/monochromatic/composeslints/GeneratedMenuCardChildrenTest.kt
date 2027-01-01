// What: draws the generated menu card from `menu_card_children.slint` and reads its size, its rows, its shortcuts
// and what a screen reader meets.
// Why: a listener sees a card as wide as its rows ask for and no taller than the window, each entry on one line with
// its shortcut at the end, also in a low window and at 200 percent text.
package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.layout.Box` and `requiredSize` hold the generated window at its written size.
// Why: the fixture is a Window whose own width and height follow its card, so the test gives it a window rectangle.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` supplies the app's text defaults around the generated window.
// Why: generated screens draw inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.CompositionLocalProvider`, `getValue`, `mutableStateOf` and `setValue` drive the
// 200 percent text pass.
// Why: the test changes the density's font scale while the window stays open, as a device text-size change does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider, signal } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.platform.LocalDensity` and `androidx.compose.ui.unit.Density` carry the text scale.
// Why: generated text sizes convert to sp, so the density's font scale is the device text size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, Density } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
// What: `androidx.compose.ui.test.*` draws the generated screen and finds drawn nodes by tag, spoken name and a click.
// Why: the check reads what a listener meets in the drawn and spoken tree, not a function behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, onNodeWithTag, onAllNodesWithTag, performClick } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
// What: `dev.monochromatic.composeslints.screens.*` imports the generated window and its state.
// Why: the test draws the exact Kotlin the generator wrote from the fixture.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MenuCardChildren, MenuCardChildrenState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.MenuCardChildren
import dev.monochromatic.composeslints.screens.MenuCardChildrenState
// What: `org.junit.Assert.assertTrue` and `assertEquals` check the drawn bounds and the pressed row.
// Why: the bounds and the pressed index are the listener's result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
// What: `org.junit.Rule`, `Test`, `RunWith`, `RobolectricTestRunner`, `Config` and `GraphicsMode` run the drawn test.
// Why: the Compose tree runs on the host JVM with Robolectric's real graphics and text measurer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Rule, test, runWith } from 'test';
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `ROW_HEIGHT_DP` is the fixture's `max(48px, row.preferred-height)` touch target.
// Why: every entry stays the 48 dp touch target when its text fits on one line.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_HEIGHT_DP = 48;
// ```
private const val ROW_HEIGHT_DP: Float = 48f

// What: `LEAST_CARD_WIDTH_DP` is the fixture's `least-card-width`.
// Why: the card never grows narrower than the 280 px least width the fixture writes.
//
// In TS you'd write (pseudocode):
// ```ts
// const LEAST_CARD_WIDTH_DP = 280;
// ```
private const val LEAST_CARD_WIDTH_DP: Float = 280f

// What: `CARD_MAX_WIDTH_DP` is the fixture's `card-max-width`.
// Why: a row whose natural width passes this width puts its shortcut under its label and caps the card.
//
// In TS you'd write (pseudocode):
// ```ts
// const CARD_MAX_WIDTH_DP = 360;
// ```
private const val CARD_MAX_WIDTH_DP: Float = 360f

// What: `LOW_WINDOW_HEIGHT_DP` is a window shorter than the card's natural height.
// Why: the card must stop inside the window less the 16 dp above and below margins, while its rows stay 48 dp high.
//
// In TS you'd write (pseudocode):
// ```ts
// const LOW_WINDOW_HEIGHT_DP = 160;
// ```
private const val LOW_WINDOW_HEIGHT_DP: Float = 160f

// What: `CARD_WINDOW_MARGIN_DP` is the 8 dp the fixture keeps above and below its card.
// Why: a low window's card height is the window height less twice this margin.
//
// In TS you'd write (pseudocode):
// ```ts
// const CARD_WINDOW_MARGIN_DP = 8;
// ```
private const val CARD_WINDOW_MARGIN_DP: Float = 8f

// What: `ROW_PADDING_DP` is the row's `padding-right` where the shortcut ends.
// Why: a row's shortcut stands at the row's end inset by the row's paddings.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_PADDING_DP = 16;
// ```
private const val ROW_PADDING_DP: Float = 16f

// What: `TEXT_SCALES` are the system text sizes the drawn menu words are checked at: 100, 130 and 200 percent.
// Why: a listener can set any of them, and each must keep every word in the middle of its row.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEXT_SCALES = [1, 1.3, 2];
// ```
private val TEXT_SCALES: List<Float> = listOf(1f, 1.3f, 2f)

// What: `WORD_CENTRE_TOLERANCE_DP` is the one dp the words may stand from the middle of their row.
// Why: text metrics round to whole pixels, while a word in the row middle is a visible fact.
//
// In TS you'd write (pseudocode):
// ```ts
// const WORD_CENTRE_TOLERANCE_DP = 1;
// ```
private const val WORD_CENTRE_TOLERANCE_DP: Float = 1f

// What: `WORD_INSIDE_TOLERANCE_DP` is the half dp a word may pass its row edge before it counts as outside.
// Why: whole-pixel rounding of cells must not hide a word that leaves its row.
//
// In TS you'd write (pseudocode):
// ```ts
// const WORD_INSIDE_TOLERANCE_DP = 0.5;
// ```
private const val WORD_INSIDE_TOLERANCE_DP: Float = 0.5f

// What: `class DrawnBounds` holds one drawn node's bounds in logical pixels.
// Why: the test compares row, label, shortcut and card edges in dp rather than device pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// type DrawnBounds = { left: number; top: number; right: number; bottom: number; width: number; height: number };
// ```
private data class DrawnBounds(
    val left: Float,
    val top: Float,
    val right: Float,
    val bottom: Float,
    val width: Float,
    val height: Float,
)

// What: `class GeneratedMenuCardChildrenTest` holds the drawn checks for the menu card's new shape.
// Why: each check draws the generated window and reads the bounds and spoken tree a listener meets.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated menu card children', () => { ... });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedMenuCardChildrenTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the rule draws it and exposes every node's drawn bounds and semantics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `logicalBounds(node)` reads one semantics node's bounds in logical pixels.
    // Why: the fixture's written sizes are dp and the test runs at mdpi density.
    private fun logicalBounds(node: androidx.compose.ui.semantics.SemanticsNode): DrawnBounds {
        val density = composeTestRule.density.density
        val bounds = node.boundsInRoot
        return DrawnBounds(
            left = bounds.left / density,
            top = bounds.top / density,
            right = bounds.right / density,
            bottom = bounds.bottom / density,
            width = bounds.width / density,
            height = bounds.height / density,
        )
    }

    // What: `tagBounds(tag, index)` reads the bounds of one repeated or single node carrying a written id.
    // Why: the rows repeat the same ids, and the test reads the row at its index.
    private fun tagBounds(tag: String, index: Int = 0): DrawnBounds {
        val nodes = composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true)
        val count = nodes.fetchSemanticsNodes().size
        assertTrue("expected a node tagged $tag at index $index, found $count", count > index)
        return logicalBounds(nodes[index].fetchSemanticsNode())
    }

    // What: `placeReport(screenState)` names every place and layout size the row and card checks depend on.
    // Why: one failed assertion then shows which layer moved or grew instead of hiding the rest.
    private fun placeReport(screenState: MenuCardChildrenState): String {
        val card = tagBounds("card")
        val flick = tagBounds("rows-flick")
        val rows = tagBounds("rows")
        val row = tagBounds("row-card")
        val label = tagBounds("row-label")
        val probe = tagBounds("offset-probe-child")
        return "card=(${card.left},${card.width},${card.height}) flick=(${flick.left},${flick.top},${flick.width},${flick.height}) rows=(${rows.left},${rows.top},${rows.width},${rows.height}) row=(${row.left},${row.top},${row.width},${row.height}) label=(${label.left},${label.width},${label.height}) probe=${probe.left} rootAssigned=(${screenState.assignedWidth},${screenState.assignedHeight}) rootSize=(${screenState.width.value},${screenState.height.value}) rows.x=${screenState.rows.x.value} rowsFlick.x=${screenState.rowsFlick.x.value} rows.absoluteX=${screenState.rows.absoluteX.value} headingHeight=${screenState.heading.height.value} rowsPreferred=${screenState.rows.intrinsicInfoV(screenState.assignedWidth).preferred} naturalHeight=${screenState.naturalHeight.value}"
    }

    // What: `assertRowsOnOneLine(screenState, visibleRows)` checks each shown row is the 48 dp touch target at the
    // card's start and its shortcut sits at its end.
    // Why: a listener sees each entry on one line, aligned to the card with its shortcut at the end of the line.
    private fun assertRowsOnOneLine(screenState: MenuCardChildrenState, visibleRows: Int = 3) {
        val amount = 3
        val rows = composeTestRule.onAllNodesWithTag("row-card", useUnmergedTree = true)
        assertTrue("expected $amount row cards", rows.fetchSemanticsNodes().size == amount)
        val card = tagBounds("card")
        val report = placeReport(screenState)
        for (index in 0 until visibleRows) {
            val row = tagBounds("row-card", index)
            assertTrue(
                "row $index height was ${row.height}, expected $ROW_HEIGHT_DP; $report",
                row.height > ROW_HEIGHT_DP - 1f && row.height < ROW_HEIGHT_DP + 2f,
            )
            assertTrue(
                "row $index left ${row.left} was not at card left ${card.left}; $report",
                kotlin.math.abs(row.left - card.left) < 0.5f,
            )
            val label = tagBounds("row-label", index)
            assertTrue(
                "row $index label left ${label.left} was not at row left + 52 = ${row.left + 52f}; $report",
                kotlin.math.abs(label.left - (row.left + 52f)) < 0.5f,
            )
        }
        // Row 0 ("Play", "Enter") keeps its shortcut at the end of the same line.
        assertShortcutAtEnd(rowIndex = 0, shortcutIndex = 0)
        // Row 1 ("Show in file manager", "Ctrl+Shift+E") keeps its shortcut at the end of the same line when shown.
        if (visibleRows > 1) {
            assertShortcutAtEnd(rowIndex = 1, shortcutIndex = 1)
        }
    }

    // What: `assertShortcutAtEnd(rowIndex, shortcutIndex)` checks a shortcut shares its label's line at the row's end.
    // Why: the label and shortcut must sit on one line with the shortcut inset only by the row's padding.
    private fun assertShortcutAtEnd(rowIndex: Int, shortcutIndex: Int) {
        val row = tagBounds("row-card", rowIndex)
        val label = tagBounds("row-label", rowIndex)
        val shortcut = tagBounds("row-shortcut", shortcutIndex)
        val labelCenter = (label.top + label.bottom) / 2f
        val shortcutCenter = (shortcut.top + shortcut.bottom) / 2f
        assertTrue(
            "row $rowIndex label center $labelCenter and shortcut center $shortcutCenter were not on one line",
            kotlin.math.abs(labelCenter - shortcutCenter) < 2f,
        )
        assertTrue(
            "row $rowIndex shortcut left ${shortcut.left} was not after label right ${label.right}",
            shortcut.left > label.right - 1f,
        )
        val expectedRight = row.right - ROW_PADDING_DP
        assertTrue(
            "row $rowIndex shortcut right ${shortcut.right} was not at row end $expectedRight",
            kotlin.math.abs(shortcut.right - expectedRight) < 1.5f,
        )
    }

    // What: `assertWordsStandInTheirRows(scaleLabel)` checks every label, value and shortcut lies inside its row
    // and stands at the row's middle, or in the middle of the wrapped text group when a shortcut is under its label.
    // Why: a listener reads every word inside its own entry, and an upper or lower cell box of the wrong height
    // pushes the word off the row middle or out of the row altogether.
    private fun assertWordsStandInTheirRows(scaleLabel: String, screenState: MenuCardChildrenState) {
        val rowStates = screenState.scope_MenuCardChildren_verticalLayoutRows.instances()
        for (rowIndex in 0 until 3) {
            // The drawn row whose middle and edges all its words must respect.
            val row = tagBounds("row-card", rowIndex)
            // The words in this row, each with its tag name for the failure message.
            val words = ArrayList<Pair<String, DrawnBounds>>()
            words.add("label" to tagBounds("row-label", rowIndex))
            if (rowIndex == 2) {
                words.add("value" to tagBounds("row-value", 0))
            }
            if (rowIndex < 2) {
                words.add("shortcut" to tagBounds("row-shortcut", rowIndex))
            }
            val rowState = rowStates[rowIndex]
            val rowReport = "rowCardHeight=${rowState.rowCard.height.value} rowPref=${rowState.row.intrinsicInfoV(rowState.row.assignedWidth).preferred} " +
                "textColumnPref=${rowState.textColumn.intrinsicInfoV(rowState.textColumn.assignedWidth).preferred} labelHeight=${rowState.rowLabel.intrinsicInfoV(rowState.rowLabel.assignedWidth).preferred} " +
                "labelWidth=${rowState.rowLabel.intrinsicInfoH().preferred}"
            for ((name, word) in words) {
                assertTrue(
                    "$scaleLabel row $rowIndex $name top ${word.top} or bottom ${word.bottom} left row " +
                        "[${row.top}, ${row.bottom}] $rowReport",
                    word.top >= row.top - WORD_INSIDE_TOLERANCE_DP && word.bottom <= row.bottom + WORD_INSIDE_TOLERANCE_DP,
                )
                assertTrue(
                    "$scaleLabel row $rowIndex $name left ${word.left} or right ${word.right} left row " +
                        "[${row.left}, ${row.right}]",
                    word.left >= row.left - WORD_INSIDE_TOLERANCE_DP && word.right <= row.right + WORD_INSIDE_TOLERANCE_DP,
                )
            }
            // The vertical middle of every word's drawn box.
            val centers = words.map { pair -> (pair.second.top + pair.second.bottom) / 2f }
            // The vertical middle of the action row.
            val rowMiddle = (row.top + row.bottom) / 2f
            // The words share one line when all their vertical middles agree.
            val oneLine = centers.all { center -> kotlin.math.abs(center - centers.first()) <= WORD_CENTRE_TOLERANCE_DP }
            if (oneLine) {
                for ((index, pair) in words.withIndex()) {
                    assertTrue(
                        "$scaleLabel row $rowIndex ${pair.first} centre ${centers[index]} was not within one dp of " +
                            "row middle $rowMiddle",
                        kotlin.math.abs(centers[index] - rowMiddle) <= WORD_CENTRE_TOLERANCE_DP,
                    )
                }
            } else {
                // A wrapped shortcut puts the label and shortcut on two lines; their whole block stays centred.
                val top = words.minOf { pair -> pair.second.top }
                val bottom = words.maxOf { pair -> pair.second.bottom }
                assertTrue(
                    "$scaleLabel row $rowIndex wrapped words span [$top, $bottom] were not centred in row " +
                        "[${row.top}, ${row.bottom}]",
                    kotlin.math.abs((top + bottom) / 2f - rowMiddle) <= WORD_CENTRE_TOLERANCE_DP,
                )
            }
        }
    }

    // What: `wordsStandInTheirRowsAtEveryTextSize` draws the card at 100, 130 and 200 percent text and checks
    // every label, value and shortcut stands inside its row at the row's middle.
    // Why: the same row must keep its words centred as the system text size changes.
    @Test
    fun wordsStandInTheirRowsAtEveryTextSize() {
        // The generated state whose rows are measured at each text size.
        val screenState = MenuCardChildrenState()
        // The text scale the density carries, starting at 100 percent.
        val fontScale = mutableStateOf(1f)
        // Draw the generated window at the current text scale.
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, fontScale.value),
            ) {
                MaterialTheme {
                    Box(Modifier.requiredSize(411.dp, 891.dp)) {
                        MenuCardChildren(screenState)
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        for (scale in TEXT_SCALES) {
            composeTestRule.runOnIdle { fontScale.value = scale }
            composeTestRule.waitForIdle()
            assertWordsStandInTheirRows("${scale}x", screenState)
        }
    }

    // What: `cardGrowsToItsRowOnOneLine` draws the card at 100 percent and checks width, height, rows and click.
    // Why: a listener meets a card as wide as the row asks for, no taller than its content, and presses an entry.
    @Test
    fun cardGrowsToItsRowOnOneLine() {
        // The generated state whose card, rows and click result are measured.
        val screenState = MenuCardChildrenState()
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(411.dp, 891.dp)) {
                    MenuCardChildren(screenState)
                }
            }
        }
        // Wait for the layout and its size-dependent bindings to settle.
        composeTestRule.waitForIdle()
        // The drawn card bounds in logical pixels.
        val card = tagBounds("card")
        // The card is wider than the 280 dp least width because the row's label and shortcut ask for more.
        assertTrue("card width was ${card.width}", card.width > LEAST_CARD_WIDTH_DP + 10f)
        // The card is still below its 360 dp widest width, so the row's one-line preferred width set it.
        assertTrue("card width was ${card.width}", card.width < CARD_MAX_WIDTH_DP)
        // Every row sits on one line with its shortcut at the end.
        assertRowsOnOneLine(screenState)
        // The card is only as tall as its heading and three 48 dp rows, not a wrapping row's several lines.
        assertTrue("card height was ${card.height}; ${placeReport(screenState)}", card.height > ROW_HEIGHT_DP * 3f)
        assertTrue("card height was ${card.height}; ${placeReport(screenState)}", card.height < ROW_HEIGHT_DP * 3f + 60f)
        // The hidden copy of the unwrapped label measures its whole line, wider than a single word.
        assertTrue("label probe width was ${tagBounds("label-probe").width}", tagBounds("label-probe").width > 100f)
        // The hidden copy of the unwrapped value measures its whole line too.
        assertTrue("value probe width was ${tagBounds("value-probe").width}", tagBounds("value-probe").width > 70f)
        // The hidden copy of the shortcut measures its whole line.
        assertTrue("shortcut probe width was ${tagBounds("shortcut-probe").width}", tagBounds("shortcut-probe").width > 30f)
        // A real click on the second entry reaches the screen's click callback with its row index.
        composeTestRule.onNodeWithContentDescription("Show in file manager", useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        assertEquals("pressed row", 1, screenState.selected.value)
    }

    // What: `cardStaysInsideLowWindowWithOneLineRows` draws the card in a 120 dp window with a 104 dp height cap.
    // Why: a short window caps the card's height without wrapping its entries.
    @Test
    fun cardStaysInsideLowWindowWithOneLineRows() {
        // The generated state whose window height the test lowers.
        val screenState = MenuCardChildrenState()
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(411.dp, 891.dp)) {
                    MenuCardChildren(screenState)
                }
            }
        }
        // Lower the window bound while the screen is open.
        composeTestRule.runOnIdle { screenState.windowHeight.set(LOW_WINDOW_HEIGHT_DP) }
        composeTestRule.waitForIdle()
        // The drawn card bounds in logical pixels.
        val card = tagBounds("card")
        // The card stops the 8 dp above and below the window's height.
        val expectedHeight = LOW_WINDOW_HEIGHT_DP - 2f * CARD_WINDOW_MARGIN_DP
        assertTrue(
            "low-window card height was ${card.height}, expected $expectedHeight",
            kotlin.math.abs(card.height - expectedHeight) < 1.5f,
        )
        // Its width is unchanged because the window's height does not narrow it.
        assertTrue("low-window card width was ${card.width}", card.width > LEAST_CARD_WIDTH_DP + 10f)
        // The two rows inside the low window still sit on one line with their shortcuts at the end.
        assertRowsOnOneLine(screenState, visibleRows = 2)
    }

    // What: `rowsFollowTextAtTwoHundredPercent` draws the card at 200 percent text and checks wrap and cap.
    // Why: a listener at 200 percent text sees a short entry on one line, a long entry wrap its shortcut under its
    // label at the card's widest width, and the card still cap inside a low window.
    @Test
    fun rowsFollowTextAtTwoHundredPercent() {
        // The generated state whose window height the test can lower.
        val screenState = MenuCardChildrenState()
        // The text scale the density carries, starting at 100 percent.
        val fontScale = mutableStateOf(1f)
        // Draw the generated window at the current text scale.
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, fontScale.value),
            ) {
                MaterialTheme {
                    Box(Modifier.requiredSize(411.dp, 891.dp)) {
                        MenuCardChildren(screenState)
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // Raise the system text size to 200 percent.
        composeTestRule.runOnIdle { fontScale.value = 2f }
        composeTestRule.waitForIdle()
        // The card reaches its 360 dp widest width because the long row's one-line width passes it.
        val card = tagBounds("card")
        assertTrue(
            "200 percent card width was ${card.width}, expected $CARD_MAX_WIDTH_DP",
            kotlin.math.abs(card.width - CARD_MAX_WIDTH_DP) < 1.5f,
        )
        // The card is only as tall as its heading and three rows at their wrapped or one-line heights.
        assertTrue("200 percent card height was ${card.height}", card.height < 320f)
        // The long row puts its shortcut under its label, inside the capped card.
        val rowWithLongShortcut = tagBounds("row-card", 1)
        val longLabel = tagBounds("row-label", 1)
        val longShortcut = tagBounds("row-shortcut", 1)
        assertTrue(
            "200 percent shortcut top ${longShortcut.top} was not below label bottom ${longLabel.bottom}",
            longShortcut.top >= longLabel.bottom - 1f,
        )
        assertTrue(
            "200 percent long shortcut bottom ${longShortcut.bottom} left row bottom ${rowWithLongShortcut.bottom}",
            longShortcut.bottom <= rowWithLongShortcut.bottom + 0.5f,
        )
        // The short row keeps its shortcut on the label's line and stays one line high.
        val shortRow = tagBounds("row-card", 0)
        val shortLabel = tagBounds("row-label", 0)
        val shortShortcut = tagBounds("row-shortcut", 0)
        val labelCenter = (shortLabel.top + shortLabel.bottom) / 2f
        val shortcutCenter = (shortShortcut.top + shortShortcut.bottom) / 2f
        assertTrue(
            "200 percent short row label center $labelCenter and shortcut center $shortcutCenter were not on one line",
            kotlin.math.abs(labelCenter - shortcutCenter) < 2f,
        )
        assertTrue("200 percent short row height was ${shortRow.height}", shortRow.height < ROW_HEIGHT_DP + 12f)
        // Low window at 200 percent text still caps the card height and keeps the short row on one line.
        composeTestRule.runOnIdle { screenState.windowHeight.set(LOW_WINDOW_HEIGHT_DP) }
        composeTestRule.waitForIdle()
        val cappedCard = tagBounds("card")
        val expectedHeight = LOW_WINDOW_HEIGHT_DP - 2f * CARD_WINDOW_MARGIN_DP
        assertTrue(
            "200 percent low-window card height was ${cappedCard.height}, expected $expectedHeight",
            kotlin.math.abs(cappedCard.height - expectedHeight) < 1.5f,
        )
        assertTrue(
            "200 percent low-window short row height was ${tagBounds("row-card", 0).height}",
            tagBounds("row-card", 0).height < ROW_HEIGHT_DP + 12f,
        )
    }
}
