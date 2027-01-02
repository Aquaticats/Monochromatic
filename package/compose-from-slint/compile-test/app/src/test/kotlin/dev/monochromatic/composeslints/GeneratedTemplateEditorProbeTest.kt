// Temporary probe to print which kept layout sizes go stale after the help appears.
package dev.monochromatic.composeslints

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import dev.monochromatic.composeslints.player.TemplateEditor
import dev.monochromatic.composeslints.player.TemplateEditorState
import dev.monochromatic.composeslints.player.support.SlintMeasurement
import dev.monochromatic.composeslints.player.support.SlintPropEvaluations
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Probe test. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w360dp-h1200dp-mdpi")
class GeneratedTemplateEditorProbeTest {
    /** Rule. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Prints kept sizes. */
    @Test
    fun probe() {
        val state = TemplateEditorState()
        state.title.set("Track rows")
        state.text.set("\$tf(mi(len), m:ss)\$")
        state.helpSignature.set("tf(seconds, [format])")
        state.helpDescription.set(
            "The format of the seconds field, such as m:ss or mm:ss, with enough words to wrap across several lines " +
                "at this width and make the help block taller than the reserved room under the field. It keeps going " +
                "so the help sentence's last line sits below the old height of the room under the field.",
        )
        state.hasHelp.set(false)
        composeTestRule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(360.dp, 800.dp)) {
                    TemplateEditor(state, Modifier.fillMaxSize())
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle {
            println("PROBE before: body infoV(360)=${state.body.intrinsicInfoV(360f).preferred} body kept infoV(360)=${state.body.infoV(360f).preferred} flick contentHeight=${state.flick.contentHeight.value} contentWidth=${state.flick.contentWidth.value}")
            SlintMeasurement.reset()
        }
        composeTestRule.runOnIdle { state.hasHelp.set(true) }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle {
            println("PROBE after kept: compositions=${SlintMeasurement.compositionCounts()} derived=${SlintMeasurement.derivedStates} reads=${SlintMeasurement.stateReads} late=${SlintMeasurement.lateWrites}")
            println("PROBE after kept: supportHeight read=${state.supportingHeight.value} body infoV(360)=${state.body.intrinsicInfoV(360f).preferred} flick contentHeight=${state.flick.contentHeight.value}")
            println("PROBE after kept: help bounds=${composeTestRule.onNodeWithTag("help-description", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot} heading bounds=${composeTestRule.onNodeWithText("Fields", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot}")
            println("PROBE after kept: support-area=${composeTestRule.onNodeWithTag("support-area", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot} field-fold=${composeTestRule.onNodeWithTag("field-fold", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot} body=${composeTestRule.onNodeWithTag("body", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot} help-block=${composeTestRule.onNodeWithTag("help-block", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot}")
            SlintMeasurement.stop()
        }
        composeTestRule.runOnIdle {
            SlintPropEvaluations.keepsLayoutInfo = false
            println("PROBE after fresh: body infoV(360)=${state.body.intrinsicInfoV(360f).preferred} flick contentHeight=${state.flick.contentHeight.value} helpBlock infoV(328)=${state.helpBlock.intrinsicInfoV(328f).preferred}")
            SlintPropEvaluations.keepsLayoutInfo = true
        }
    }
}
