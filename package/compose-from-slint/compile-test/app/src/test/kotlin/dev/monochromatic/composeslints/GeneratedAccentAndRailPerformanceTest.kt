// What: counts compositions, child measures and allocation for one host accent change and one rail animation frame.
// Why: a screen must not recompose or remeasure what did not change while an accent changes or the rail glides.
package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.layout.Box` wraps the measured window and counts its measures.
// Why: a change to the accent or the rail offset must not measure the window again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
// What: `androidx.compose.material3.MaterialTheme` supplies Material defaults.
// Why: the generated screens draw in the same theme as the app.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `Composable`, `CompositionLocalProvider` and `mutableStateOf` build the changing host answer.
// Why: the accent change comes from a host answer state and the rail animation from the frame clock.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, CompositionLocalProvider, mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
// What: `Modifier` carries the counting layout and test tag.
// Why: the counts come from the same layout pass the generated window goes through.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.layout
// What: `androidx.compose.ui.test` drives the real click, frame clock and semantics action.
// Why: the counts follow from what a listener does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, performSemanticsAction } from '@compose/ui/test';
// ```
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performSemanticsAction
// What: the generated states, windows and host-answer types.
// Why: the counts are taken on the exact Kotlin the generator wrote.
import dev.monochromatic.composeslints.screens.AccentColorProbe
import dev.monochromatic.composeslints.screens.AccentColorProbeState
import dev.monochromatic.composeslints.screens.AnimatedRailFlickable
import dev.monochromatic.composeslints.screens.AnimatedRailFlickableState
import dev.monochromatic.composeslints.screens.support.HostAnswers
import dev.monochromatic.composeslints.screens.support.LocalSlintContext
import dev.monochromatic.composeslints.screens.support.SlintContext
// What: JUnit assertions and Robolectric run the real Compose renderer.
// Why: the counts come from a real composition and layout pass.
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `Modifier.countingLayout(measures)` counts every measure pass through the node it wraps.
// Why: one user action must not measure the generated window twice.
private fun Modifier.countingLayout(measures: IntArray): Modifier = this.layout { measurable, constraints ->
    // Count this measure pass.
    measures[0] += 1
    // Measure the child once and place it at the origin.
    val placeable = measurable.measure(constraints)
    layout(placeable.width, placeable.height) { placeable.place(0, 0) }
}

// What: `StaticProbeReader` reads a property the accent change does not touch.
// Why: a sibling that reads no accent must stay uncomposed when the accent changes.
@Composable
private fun StaticProbeReader(
    state: AccentColorProbeState,
    onRead: () -> Unit,
) {
    // Count this composition.
    onRead()
    // Read a property that does not depend on the accent.
    state.width.value
}

// What: `AccentProbeReader` reads the accent source.
// Why: only the reader of the accent source composes when the accent changes.
@Composable
private fun AccentProbeReader(
    state: AccentColorProbeState,
    onRead: () -> Unit,
) {
    // Count this composition.
    onRead()
    // Read the accent source so this reader invalidates on a changed accent.
    state.accentSource.value
}

// What: `GeneratedAccentAndRailPerformanceTest` counts composition and measure work for our two pieces.
// Why: changing the host accent or stepping the rail animation must not recompose or measure unrelated screens.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w400dp-h400dp-mdpi")
class GeneratedAccentAndRailPerformanceTest {
    // What: `rule` hosts the generated screens in an empty activity.
    // Why: the real Compose renderer produces the counts.
    @get:Rule
    val rule = createComposeRule()

    // What: `accentChangeRecomposesOnlyItsReaders` changes the host accent while counting compositions and measures.
    // Why: only readers of the accent answer should compose, and the window is not measured twice.
    @Test
    fun accentChangeRecomposesOnlyItsReaders() {
        val hostAccent = mutableStateOf(Color.Transparent)
        val host = object : HostAnswers {
            override val accentColor: Color get() = hostAccent.value
        }
        val state = AccentColorProbeState()
        var screenCompositions = 0
        var accentReads = 0
        var staticReads = 0
        val measures = intArrayOf(0)
        rule.setContent {
            CompositionLocalProvider(LocalSlintContext provides SlintContext(host)) {
                MaterialTheme {
                    Box(modifier = Modifier.countingLayout(measures)) {
                        screenCompositions += 1
                        AccentColorProbe(state)
                    }
                    AccentProbeReader(state) { accentReads += 1 }
                    StaticProbeReader(state) { staticReads += 1 }
                }
            }
        }
        rule.waitForIdle()
        screenCompositions = 0
        accentReads = 0
        staticReads = 0
        measures[0] = 0
        rule.runOnIdle { hostAccent.value = Color(0xFF336699) }
        rule.waitForIdle()
        println(
            "PERF generated accent-change screenCompositions=$screenCompositions accentReads=$accentReads " +
                "staticReads=$staticReads windowMeasures=${measures[0]}",
        )
        assertEquals(0, screenCompositions)
        assertEquals(0, staticReads)
        assertEquals(0, measures[0])
        assertEquals(1, accentReads)
    }

    // What: `railAnimationRecomposesNothingAndMeasuresOnceAtMost` steps the animated offset on the frame clock.
    // Why: a glide moves existing content, so it recomposes no screen and measures no content twice.
    @Test
    fun railAnimationRecomposesNothingAndMeasuresOnceAtMost() {
        val state = AnimatedRailFlickableState()
        var screenCompositions = 0
        val measures = intArrayOf(0)
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.countingLayout(measures)) {
                    screenCompositions += 1
                    AnimatedRailFlickable(state)
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithContentDescription("Jump the rail").performSemanticsAction(SemanticsActions.OnClick)
        rule.waitForIdle()
        screenCompositions = 0
        measures[0] = 0
        rule.mainClock.advanceTimeBy(256, ignoreFrameDuration = true)
        rule.waitForIdle()
        val moved = state.offset.value
        rule.mainClock.advanceTimeBy(768, ignoreFrameDuration = true)
        rule.waitForIdle()
        println(
            "PERF generated rail-animation screenCompositions=$screenCompositions windowMeasures=${measures[0]} " +
                "offsetAt256=$moved offsetAt1024=${state.offset.value}",
        )
        assertEquals(0, screenCompositions)
        assertEquals(0, measures[0])
        assertEquals(-24f, state.offset.value, 0.75f)
    }
}
