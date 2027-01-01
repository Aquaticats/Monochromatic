// What: Robolectric counts for the popup support: one changed menu row recomposes and measures only that row.
// Why: the brief asks nothing to recompose that did not change and nothing to be measured twice.
package screensonce.runtime

// What: `androidx.compose.foundation` supplies the background and fixed row box.
// Why: the counted rows are real drawn nodes inside a real popup.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3` hosts the popup in the Material environment.
// Why: the counts come from the app's rendered environment.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, Text } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
// What: `androidx.compose.runtime.mutableStateOf` holds the one changed row's text.
// Why: changing that state is what the test counts.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
// What: `androidx.compose.ui` supplies the modifier, test tag and layout counter seam.
// Why: the row composition and measure counts are attached to drawn nodes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// import { layout } from '@compose/ui/layout';
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test` draws the popup and changes the one row state.
// Why: the counts come from the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
// What: `androidx.compose.ui.unit.dp` sizes the fixture window and rows.
// Why: at mdpi one dp is one logical pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: JUnit and Robolectric annotations run the drawn case under native graphics.
// Why: the counts come from the renderer the app uses.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `Modifier.countPopupMeasures` counts every measure call on one row.
// Why: a child measured twice per frame would be counted here.
//
// In TS you'd write (pseudocode):
// ```ts
// function countPopupMeasures(measures: number[], index: number): Modifier { return Modifier.layout((m, c) => { measures[index]++; ... }); }
// ```
private fun Modifier.countPopupMeasures(
    measures: IntArray,
    index: Int,
): Modifier = this.then(
    Modifier.layout { measurable, constraints ->
        measures[index] += 1
        val placeable = measurable.measure(constraints)
        layout(placeable.width, placeable.height) { placeable.place(0, 0) }
    },
)


// What: `PerfPopupRow` is one menu row's own composable, so only a changed row's state invalidates that row.
// Why: a state read in the loop scope would recompose every row; the popup support must be shown not to.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function PerfPopupRow(index, text, compositions, measures) { compositions[index] += 1; Box { Text(text()); } }
// ```
@Composable
private fun PerfPopupRow(
    index: Int,
    text: () -> String,
    compositions: IntArray,
    measures: IntArray,
) {
    // Count this row's composition in its own scope.
    compositions[index] += 1
    Box(
        Modifier
            .fillMaxWidth()
            .height(32.dp)
            .testTag("row$index")
            .countPopupMeasures(measures, index),
    ) {
        Text(text = text())
    }
}

// What: `SlintPopupPerformanceTest` changes one row inside an open popup and counts composition and measures.
// Why: a changed menu row must not rebuild or remeasure the other rows.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class SlintPopupPerformanceTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintPopupPerformanceTest {
    // The Compose rule that draws the open popup.
    @get:Rule
    val rule = createComposeRule()

    // What: `oneChangedRowRecomposesAndMeasuresOnlyThatRow` changes row 2's text in an open six-row popup.
    // Why: the test shows the popup support keeps row changes local and measures each child once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('one changed row costs', () => { ... });
    // ```
    @Test
    fun oneChangedRowRecomposesAndMeasuresOnlyThatRow() {
        // One mutable text state per row.
        val texts = List(6) { index -> mutableStateOf("Action $index") }
        // How many times each row's content lambda composed.
        val compositions = IntArray(6)
        // How many times each row was measured.
        val measures = IntArray(6)
        // How many times the popup content lambda outside the rows composed.
        var contentCompositions = 0
        // The popup state opened before the first frame.
        val state = SlintPopupWindowState(initialOpen = true)
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(400.dp, 300.dp)
                        .background(androidx.compose.ui.graphics.Color.White)
                        .testTag("case-root"),
                ) {
                    SlintPopupWindow(
                        state = state,
                        x = 20f,
                        y = 20f,
                        windowWidth = 400f,
                        windowHeight = 300f,
                        width = 280f,
                        height = 240f,
                        modifier = Modifier.testTag("popup"),
                    ) {
                        contentCompositions += 1
                        Box(
                            Modifier
                                .fillMaxSize()
                                .background(androidx.compose.ui.graphics.Color.White)
                                .testTag("popup-content"),
                        ) {
                            androidx.compose.foundation.layout.Column(Modifier.fillMaxSize()) {
                                for (index in 0 until 6) {
                                    PerfPopupRow(
                                        index = index,
                                        text = { texts[index].value },
                                        compositions = compositions,
                                        measures = measures,
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        // Clear the initial draw's counts before changing one row.
        compositions.fill(0)
        measures.fill(0)
        contentCompositions = 0
        texts[2].value = "Changed action"
        rule.waitForIdle()
        if (compositions[2] != 1) {
            throw AssertionError("row 2 composed ${compositions[2]} times, expected 1")
        }
        for (index in 0 until 6) {
            if (index != 2 && compositions[index] != 0) {
                throw AssertionError("row $index recomposed ${compositions[index]} times")
            }
            if (measures[index] > 1) {
                throw AssertionError("row $index was measured ${measures[index]} times")
            }
        }
        if (measures[2] != 1) {
            throw AssertionError("the changed row was measured ${measures[2]} times, expected 1")
        }
        if (contentCompositions != 0) {
            throw AssertionError("the popup content recomposed $contentCompositions times")
        }
    }
}
