// What: types one letter and moves the caret, counting screen compositions, field measures and allocation bytes.
// Why: typing must not recompose the screen around the field and nothing may be measured twice per frame.
package screensonce.runtime

// What: `androidx.compose.foundation.layout.Box`, `fillMaxSize` and `requiredSize` draw the test field.
// Why: a real Compose node is measured and drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` supplies the app's Material defaults.
// Why: the field reads Material 3 colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.Modifier` attaches size, tag and the measure counter.
// Why: the test counts how many times Compose measures the field node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.layout.layout` wraps the field with a measure counter.
// Why: every pass through the field's measure policy is one count.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout
// What: `androidx.compose.ui.platform.testTag` names the field for the test.
// Why: the test types into it by tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test` drives the field through the real renderer.
// Why: the counts come from a rendered screen, not a fake measure pass.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag, performClick, performTextInput } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
// What: `androidx.compose.ui.unit.dp` sizes the field.
// Why: logical pixels match mdpi dp in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `com.sun.management.ThreadMXBean` and `ManagementFactory` read bytes allocated by the test thread.
// Why: allocation cost per edit is one of the numbers the parts before this one report.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ThreadMXBean } from 'com.sun.management';
// import { ManagementFactory } from 'java/lang/management';
// ```
import com.sun.management.ThreadMXBean
import java.lang.management.ManagementFactory
// What: JUnit annotations run the test under Robolectric with native graphics.
// Why: the counts come from the Compose renderer used on Android.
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

private fun textInputAllocatedBytes(): Long {
    val bean = ManagementFactory.getThreadMXBean() as ThreadMXBean
    return bean.getThreadAllocatedBytes(Thread.currentThread().threadId())
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintTextInputPerformanceTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun typingAndSelectionDoNotRecomposeTheScreenOrMeasureTwice() {
        val state = SlintTextInputState("").apply {
            fontSize = 16f
            singleLine = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Perf"
        }
        val measures = intArrayOf(0)
        var screenCompositions = 0
        rule.setContent {
            MaterialTheme {
                screenCompositions += 1
                Box(Modifier.requiredSize(320.dp, 80.dp)) {
                    SlintTextInput(
                        state,
                        Modifier
                            .fillMaxSize()
                            .testTag("field")
                            .layout { measurable, constraints ->
                                measures[0] += 1
                                val placeable = measurable.measure(constraints)
                                layout(placeable.width, placeable.height) {
                                    placeable.place(0, 0)
                                }
                            },
                    )
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        screenCompositions = 0
        measures[0] = 0
        val beforeTyping = textInputAllocatedBytes()
        rule.onNodeWithTag("field").performTextInput("a")
        rule.waitForIdle()
        val afterTyping = textInputAllocatedBytes()
        val typedMeasures = measures[0]
        val typedCompositions = screenCompositions
        println(
            "PERF text-input typed screenCompositions=$typedCompositions fieldMeasures=$typedMeasures allocationsBytes=${afterTyping - beforeTyping}",
        )
        if (typedCompositions != 0) {
            throw AssertionError("typing recomposed the screen $typedCompositions times")
        }
        if (typedMeasures > 1) {
            throw AssertionError("typing measured the field $typedMeasures times")
        }
        screenCompositions = 0
        measures[0] = 0
        val beforeSelect = textInputAllocatedBytes()
        rule.runOnIdle { state.setSelectionOffsets(0, 0) }
        rule.waitForIdle()
        val afterSelect = textInputAllocatedBytes()
        val selectMeasures = measures[0]
        val selectCompositions = screenCompositions
        println(
            "PERF text-input selected screenCompositions=$selectCompositions fieldMeasures=$selectMeasures allocationsBytes=${afterSelect - beforeSelect}",
        )
        if (selectCompositions != 0) {
            throw AssertionError("moving the caret recomposed the screen $selectCompositions times")
        }
        if (selectMeasures > 1) {
            throw AssertionError("moving the caret measured the field $selectMeasures times")
        }
    }
}
