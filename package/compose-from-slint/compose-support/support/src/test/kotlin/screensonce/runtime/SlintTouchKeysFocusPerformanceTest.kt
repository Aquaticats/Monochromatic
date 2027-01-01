// What: counts compositions and measures when a touch is held and when focus moves between two scopes.
// Why: a press must redraw only the pressed layer, a focus move only the two rings, and neither remeasures content.
package screensonce.runtime

// What: `androidx.compose.foundation.background` fills the touched area and layers so they are real drawn nodes.
// Why: the counters come from the same draw nodes the app composes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` and `requiredSize` place the test nodes at fixed logical sizes.
// Why: Slint logical pixels and mdpi dp agree in these tests.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.runtime.Composable` marks the small test composables that isolate a state read.
// Why: a state read in its own composable recomposes only that composable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.Modifier` attaches sizes, tags and the counting measure modifier.
// Why: each composition and measure is counted at the node it belongs to.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` distinguishes the pressed layer from the rest layer.
// Why: the pressed layer reads the touch state and changes colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.layout.layout` wraps a node to count its measures.
// Why: a state change that only redraws must not measure content again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout
// What: `androidx.compose.ui.platform.testTag` names the nodes the test clicks.
// Why: the test sends a real press and a real click on the drawn nodes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test` drives clicks and reads node bounds.
// Why: the counts follow from real user input.
//
// In TS you'd write (pseudocode):
// ```ts
// import { down, onNodeWithTag, performClick, performTouchInput } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.down
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
// What: `androidx.compose.ui.unit.dp` sizes the test nodes.
// Why: Slint logical pixels are dp at mdpi.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: JUnit and Robolectric run the Compose renderer on the JVM.
// Why: the counters come from the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `countingLayout(measures, index)` counts each measure of the node it wraps.
// Why: one press or focus move must measure no child again.
//
// In TS you'd write (pseudocode):
// ```ts
// function countingLayout(measures: number[], index: number): Modifier { return Modifier.layout((m, c) => { measures[index]++; ... }); }
// ```
private fun Modifier.countingLayout(
    measures: IntArray,
    index: Int,
) : Modifier = this.then(
    Modifier.layout { measurable, constraints ->
        measures[index] += 1
        // The measured child, kept so it can be placed at the origin.
        val placeable = measurable.measure(constraints)
        layout(placeable.width, placeable.height) { placeable.place(0, 0) }
    },
)

// What: `PressedLayer(state, compositions, measures)` reads one touch state and draws its pressed colour.
// Why: isolating the state read makes one press recompose this layer alone.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function PressedLayer(state, compositions, measures) { compositions[0]++; Box(Modifier.background(state.pressed ? Red : Blue)...)}
// ```
@Composable
private fun PressedLayer(
    state: SlintTouchAreaState,
    compositions: IntArray,
    measures: IntArray,
) {
    compositions[0] += 1
    Box(
        modifier = Modifier
            .requiredSize(40.dp, 40.dp)
            .background(if (state.pressed) Color.Red else Color.Blue)
            .countingLayout(measures, 0),
    )
}

// What: `UnchangedBox(compositions, measures, index)` reads no state and draws a plain box.
// Why: a sibling that reads no changed state must neither recompose nor remeasure.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function UnchangedBox(compositions, measures, index) { compositions[index]++; Box(Modifier.requiredSize(40.dp,40.dp).countingLayout(measures,index)) }
// ```
@Composable
private fun UnchangedBox(
    compositions: IntArray,
    measures: IntArray,
    index: Int,
) {
    compositions[index] += 1
    Box(
        modifier = Modifier
            .requiredSize(40.dp, 40.dp)
            .countingLayout(measures, index),
    )
}

// What: `FocusRingLayer(scope, compositions, measures, index)` draws a ring colour from the scope's focus state.
// Why: only the two rings that read hasFocus should recompose when focus moves.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FocusRingLayer(scope, compositions, measures, index) { compositions[index]++; Box(Modifier.background(scope.hasFocus ? Red : Blue)...) }
// ```
@Composable
private fun FocusRingLayer(
    scope: SlintFocusScopeState,
    compositions: IntArray,
    measures: IntArray,
    index: Int,
) {
    compositions[index] += 1
    Box(
        modifier = Modifier
            .requiredSize(40.dp, 40.dp)
            .background(if (scope.hasFocus) Color.Red else Color.Blue)
            .countingLayout(measures, 2 + index),
    )
}

// What: `SlintTouchKeysFocusPerformanceTest` counts touch and focus recompositions and measures.
// Why: the support must not recompose unchanged siblings or measure content twice.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class SlintTouchKeysFocusPerformanceTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w400dp-h300dp-mdpi")
class SlintTouchKeysFocusPerformanceTest {
    // What: `rule` starts the Compose test activity that draws each case.
    // Why: the counts come from the real renderer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `holdingATouchRecomposesOnlyThePressedLayer` presses one area and counts compositions and measures.
    // Why: a finger pressing a row must redraw only the state layer that reads pressed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('one press composes one layer and measures nothing', () => { ... });
    // ```
    @Test
    fun holdingATouchRecomposesOnlyThePressedLayer() {
        // The touch state whose pressed value the layer reads.
        val touch = SlintTouchAreaState()
        // How many times the pressed layer's body composed.
        val pressedCompositions = IntArray(1)
        // How many times the two sibling boxes' bodies composed.
        val siblingCompositions = IntArray(2)
        // How many times each box was measured.
        val measures = IntArray(2)
        rule.setContent {
            Box(modifier = Modifier.requiredSize(200.dp, 120.dp)) {
                SlintTouchArea(touch, modifier = Modifier.fillMaxSize().testTag("touch"))
                PressedLayer(touch, pressedCompositions, measures)
                UnchangedBox(siblingCompositions, measures, 1)
            }
        }
        rule.waitForIdle()
        // Clear the initial draw's counts before the press.
        pressedCompositions.fill(0)
        siblingCompositions.fill(0)
        measures.fill(0)
        rule.onNodeWithTag("touch", useUnmergedTree = true).performTouchInput {
            down(center)
        }
        rule.waitForIdle()
        println(
            "PERF touch-press pressedCompositions=${pressedCompositions[0]} siblingCompositions=${siblingCompositions.sum()} measures=${measures.contentToString()}",
        )
        if (pressedCompositions[0] != 1) {
            throw AssertionError("the pressed layer must compose once, composed ${pressedCompositions[0]}")
        }
        if (siblingCompositions.sum() != 0) {
            throw AssertionError("the unchanged siblings must not compose, composed ${siblingCompositions.sum()}")
        }
        if (measures.any { it != 0 }) {
            throw AssertionError("the press must measure nothing, measures were ${measures.contentToString()}")
        }
        rule.onNodeWithTag("touch", useUnmergedTree = true).performTouchInput {
            up()
        }
        rule.waitForIdle()
    }

    // What: `movingFocusRecomposesOnlyTheTwoRings` focuses a second scope and counts compositions and measures.
    // Why: moving focus must redraw the two rings only, not their siblings or the scope content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('one focus move composes two rings and measures nothing', () => { ... });
    // ```
    @Test
    fun movingFocusRecomposesOnlyTheTwoRings() {
        // The first focus scope.
        val first = SlintFocusScopeState()
        // The second focus scope.
        val second = SlintFocusScopeState()
        // How many times each ring body composed.
        val ringCompositions = IntArray(2)
        // How many times the sibling boxes composed.
        val siblingCompositions = IntArray(2)
        // How many times each box measured.
        val measures = IntArray(4)
        rule.setContent {
            SlintFocusHost {
                Box(modifier = Modifier.requiredSize(200.dp, 120.dp)) {
                    SlintFocusScope(
                        state = first,
                        modifier = Modifier.requiredSize(80.dp, 48.dp).testTag("first"),
                    ) {
                        FocusRingLayer(first, ringCompositions, measures, 0)
                        UnchangedBox(siblingCompositions, measures, 0)
                    }
                    SlintFocusScope(
                        state = second,
                        modifier = Modifier.requiredSize(80.dp, 48.dp).testTag("second"),
                    ) {
                        FocusRingLayer(second, ringCompositions, measures, 1)
                        UnchangedBox(siblingCompositions, measures, 1)
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("first", useUnmergedTree = true).performClick()
        rule.waitForIdle()
        // Clear the initial focus's counts before moving focus.
        ringCompositions.fill(0)
        siblingCompositions.fill(0)
        measures.fill(0)
        rule.onNodeWithTag("second", useUnmergedTree = true).performClick()
        rule.waitForIdle()
        println(
            "PERF focus-move ringCompositions=${ringCompositions.contentToString()} siblingCompositions=${siblingCompositions.sum()} measures=${measures.contentToString()}",
        )
        if (ringCompositions[0] != 1 || ringCompositions[1] != 1) {
            throw AssertionError("the two rings must compose once each, rings were ${ringCompositions.contentToString()}")
        }
        if (siblingCompositions.sum() != 0) {
            throw AssertionError("unchanged siblings must not compose, composed ${siblingCompositions.sum()}")
        }
        if (measures.any { it != 0 }) {
            throw AssertionError("the focus move must measure nothing, measures were ${measures.contentToString()}")
        }
    }
}
