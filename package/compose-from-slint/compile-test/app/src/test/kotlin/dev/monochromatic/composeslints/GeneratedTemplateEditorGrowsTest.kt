// What: `GeneratedTemplateEditorGrowsTest` draws the generated template editor page and shows its help after open.
// Why: a listener sees the Fields heading stay below the help line when the help appears while the page is open.
package dev.monochromatic.composeslints

// What: `Box`, `requiredSize` and `fillMaxSize` give the page the width and height of a phone window.
// Why: the page's field and help wrap at the width they are drawn at.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp

// What: the generated editor page and its state class come from the desktop window's template editor.
// Why: the test draws the page the app draws and changes its help after the first frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TemplateEditor, TemplateEditorState } from './player';
// ```
import dev.monochromatic.composeslints.player.TemplateEditor
import dev.monochromatic.composeslints.player.TemplateEditorState
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Checks that the Fields heading moves down when the help line appears after the page is open. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w360dp-h1200dp-mdpi")
class GeneratedTemplateEditorGrowsTest {
    /** Rule that hosts the generated page in an empty Compose activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** The Fields heading stays below the help sentence once the help appears. */
    @Test
    fun theFieldsHeadingMovesDownWhenTheHelpAppearsAfterOpen() {
        /** State of the generated editor page. */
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
            state.hasHelp.set(true)
        }
        composeTestRule.waitForIdle()
        /** Drawn bounds of the help sentence. */
        val help = composeTestRule.onNodeWithTag("help-description", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        /** Drawn bounds of the Fields heading's text. */
        val heading = composeTestRule.onNodeWithText("Fields", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        assertTrue(
            "the Fields heading starts at ${heading.top}, above the help ending at ${help.bottom}",
            heading.top >= help.bottom - 0.5f,
        )
    }
}
