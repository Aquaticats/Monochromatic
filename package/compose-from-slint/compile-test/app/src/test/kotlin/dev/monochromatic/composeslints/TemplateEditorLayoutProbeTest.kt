// Temporary probe: draws the generated TemplateEditor and prints its layout-info values before and after help appears.
package dev.monochromatic.composeslints

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.layout.requiredSize
import dev.monochromatic.composeslints.player.TemplateEditor
import dev.monochromatic.composeslints.player.TemplateEditorState
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w360dp-h1200dp-mdpi")
class TemplateEditorLayoutProbeTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private fun sizes(state: TemplateEditorState): String {
        val body = state.body.infoV(360f)
        val row = state.rowClearOfLyingFold2.infoV(360f)
        val fieldFold = state.fieldFold.infoV(360f)
        val page = state.pageBodyPadding.infoV(360f)
        val support = state.supportArea.infoV(360f)
        val help = state.helpBlock.infoV(328f)
        val heading = state.rowClearOfLyingFold3.infoV(360f)
        return "supportingHeight=${state.supportingHeight.value} supportingText=${state.supportingTextHeight.value} " +
            "helpPreferred=${state.helpBlock.intrinsicInfoV(328f).preferred} " +
            "supportH=${state.supportArea.height.value} supportInfo=${support.preferred} " +
            "pageInfo=${page.preferred} fieldFoldInfo=${fieldFold.preferred} rowInfo=${row.preferred} " +
            "bodyInfo=${body.preferred} headingInfo=${heading.preferred} headingY=${state.rowClearOfLyingFold3.y.value}"
    }

    @Test
    fun printSizes() {
        val state = TemplateEditorState()
        state.title.set("Track rows")
        state.text.set("\$tf(mi(len), m:ss)\$")
        state.helpSignature.set("tf(seconds, [format])")
        state.helpDescription.set("The format of the seconds field, such as m:ss or mm:ss, with enough words to wrap across several lines at this width and make the help block taller than the reserved room under the field.")
        state.hasHelp.set(false)
        composeTestRule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(360.dp, 800.dp)) {
                    TemplateEditor(state, Modifier.fillMaxSize())
                }
            }
        }
        composeTestRule.waitForIdle()
        fun bound(tag: String) = composeTestRule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val before = sizes(state)
        val supportBefore = bound("support-area")
        val fieldFoldBefore = bound("field-fold")
        val bodyBefore = bound("body")
        val headingFoldBefore = bound("fields-heading-fold")
        val headingBefore = composeTestRule.onNodeWithText("Fields", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        composeTestRule.runOnIdle { state.hasHelp.set(true) }
        composeTestRule.waitForIdle()
        val after = sizes(state)
        val supportAfter = bound("support-area")
        val fieldFoldAfter = bound("field-fold")
        val bodyAfter = bound("body")
        val headingFoldAfter = bound("fields-heading-fold")
        val headingAfter = composeTestRule.onNodeWithText("Fields", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        throw AssertionError("BEFORE $before support=$supportBefore fieldFold=$fieldFoldBefore body=$bodyBefore headingFold=$headingFoldBefore heading=$headingBefore\nAFTER $after support=$supportAfter fieldFold=$fieldFoldAfter body=$bodyAfter headingFold=$headingFoldAfter heading=$headingAfter")
    }
}
