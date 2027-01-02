// Temporary probe to print which kept layout sizes go stale after the help appears.
package dev.monochromatic.composeslints

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.unit.dp
import dev.monochromatic.composeslints.player.TemplateEditor
import dev.monochromatic.composeslints.player.TemplateEditorState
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
            println("PROBE before: root assignedWidth=${state.assignedWidth} assignedHeight=${state.assignedHeight} bodyWidth=${state.body.assignedWidth} supportAreaWidth=${state.supportArea.assignedWidth} helpBlockWidth=${state.helpBlock.assignedWidth}")
            println("PROBE before: supportingHeight=${state.supportingHeight.value} supportingTextHeight=${state.supportingTextHeight.value} fieldTextHeight=${state.fieldTextHeight.value} helpBlock infoV(328)=${state.helpBlock.intrinsicInfoV(328f).preferred} helpBlock infoV(NaN)=${state.helpBlock.intrinsicInfoV(Float.NaN).preferred}")
            println("PROBE before: body infoV(360)=${state.body.intrinsicInfoV(360f).preferred} fieldFold infoV(328)=${state.fieldFold.intrinsicInfoV(328f).preferred} pageBodyPadding infoV(328)=${state.pageBodyPadding.intrinsicInfoV(328f).preferred} supportArea infoV(328)=${state.supportArea.intrinsicInfoV(328f).preferred}")
            println("PROBE before: helpDesc infoV(312)=${state.helpDescription1.intrinsicInfoV(312f).preferred} helpDesc infoV(328)=${state.helpDescription1.intrinsicInfoV(328f).preferred} helpSig1 infoV(312)=${state.helpSignature1.intrinsicInfoV(312f).preferred}")
        }
        composeTestRule.runOnIdle { state.hasHelp.set(true) }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle {
            println("PROBE after kept: root assignedWidth=${state.assignedWidth} bodyWidth=${state.body.assignedWidth} supportAreaWidth=${state.supportArea.assignedWidth} helpBlockWidth=${state.helpBlock.assignedWidth}")
            println("PROBE after kept: supportingHeight=${state.supportingHeight.value} supportingTextHeight=${state.supportingTextHeight.value} fieldTextHeight=${state.fieldTextHeight.value}")
            println("PROBE after kept: body infoV(360)=${state.body.intrinsicInfoV(360f).preferred} row2 infoV(328)=${state.rowClearOfLyingFold2.intrinsicInfoV(328f).preferred} fieldFold infoV(328)=${state.fieldFold.intrinsicInfoV(328f).preferred} pageBodyPadding infoV(328)=${state.pageBodyPadding.intrinsicInfoV(328f).preferred} supportArea infoV(328)=${state.supportArea.intrinsicInfoV(328f).preferred}")
            println("PROBE after kept: helpBlock infoV(328)=${state.helpBlock.intrinsicInfoV(328f).preferred} helpBlock infoV(312)=${state.helpBlock.intrinsicInfoV(312f).preferred}")
            println("PROBE after kept: helpDesc infoV(312)=${state.helpDescription1.intrinsicInfoV(312f).preferred} helpDesc infoV(328)=${state.helpDescription1.intrinsicInfoV(328f).preferred} helpSig1 infoV(312)=${state.helpSignature1.intrinsicInfoV(312f).preferred}")
            println("PROBE after kept: fieldsHeadingFold infoV(328)=${state.fieldsHeadingFold.intrinsicInfoV(328f).preferred}")
        }
        composeTestRule.runOnIdle {
            SlintPropEvaluations.keepsLayoutInfo = false
            println("PROBE after fresh: supportingHeight=${state.supportingHeight.value} supportingTextHeight=${state.supportingTextHeight.value} fieldTextHeight=${state.fieldTextHeight.value}")
            println("PROBE after fresh: body infoV(360)=${state.body.intrinsicInfoV(360f).preferred} row2 infoV(328)=${state.rowClearOfLyingFold2.intrinsicInfoV(328f).preferred} fieldFold infoV(328)=${state.fieldFold.intrinsicInfoV(328f).preferred} pageBodyPadding infoV(328)=${state.pageBodyPadding.intrinsicInfoV(328f).preferred} supportArea infoV(328)=${state.supportArea.intrinsicInfoV(328f).preferred}")
            println("PROBE after fresh: helpBlock infoV(328)=${state.helpBlock.intrinsicInfoV(328f).preferred} helpDesc infoV(312)=${state.helpDescription1.intrinsicInfoV(312f).preferred} helpSig1 infoV(312)=${state.helpSignature1.intrinsicInfoV(312f).preferred}")
            SlintPropEvaluations.keepsLayoutInfo = true
        }
    }
}
