// Wiring case of the feedback error message's warning glyph: the 24 dp glyph keeps its edge and the 12 dp gap sits
// outside it, so the icon's layout box is the glyph alone and the text starts a gap after it.

// What:     `package ...wiring` groups the Robolectric Compose cases, which share the fixtures of this package.
// Why:      The case renders the real `playerHost` with a production error message.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import androidx.compose.foundation.layout.Box` and `fillMaxSize` bound the overlay to the window.
// Why:      The message wraps its text inside the width the box gives it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.ui.Modifier` gives the enclosing box its fill modifier.
// Why:      The window must be the only bound on the message's width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.test.*` finds the tagged warning glyph and message text and reads their places.
// Why:      The modifier order decides whether the padding shrinks the glyph or surrounds it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag, getUnclippedBoundsInRoot } from "compose/ui/test";
// ```
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp

// What:     `import androidx.compose.ui.unit.DpRect` holds the glyph's placed box in dp.
// Why:      The case compares its width and height with the documented glyph size and gap.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { DpRect } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.DpRect

// What:     `import dev.monochromatic.musicplayer.*` brings in the overlay, its tag and the part tag.
// Why:      The case renders the production overlay and derives its expected size from the shared Slint file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { feedbackOverlay, feedbackFolderOpenFailed, FEEDBACK_ICON_TAG, feedbackPartTag } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FEEDBACK_ICON_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.feedbackFolderOpenFailed
import dev.monochromatic.musicplayer.feedbackPartTag
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

// What:     `import org.junit.Assert.assertEquals` compares the measured boxes with the expected size and gap.
// Why:      A glyph drawn in the padding leftover is half the documented edge.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Rule` and `org.junit.Test` bring in the Compose rule and the test marker.
// Why:      One case renders the overlay once and reads its glyph and text bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Rule, Test } from "junit";
// ```
import org.junit.Rule
import org.junit.Test

// What:     `import org.junit.runner.RunWith` and the Robolectric annotations run the Compose case on the host.
// Why:      The Compose layout and text measurement need the Android framework and native graphics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RunWith, RobolectricTestRunner, GraphicsMode, Config } from "robolectric";
// ```
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifier of a 411 dp wide phone at one physical pixel per dp, so a pixel is a dp. */
private const val PHONE_QUALIFIER: String = "w411dp-h891dp-mdpi"

/** Slack in dp for an edge rounded to a whole pixel; a pixel is a dp here. */
private const val EDGE_SLACK_DP: Float = 0.6f

/** Edge length of the warning glyph as `overlays.slint` writes it. */
private const val WARNING_GLYPH_DP: Float = 24f

/** Gap between the warning glyph and the message text as `overlays.slint` writes it. */
private const val WARNING_GLYPH_GAP_DP: Float = 12f

// What:     `class FeedbackWarningIconWiringTest` holds the warning glyph's size case.
// Why:      Modifier order is a drawing property, so only the composed overlay's placed bounds show it.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("feedback warning icon", () => { /* rendered case */ });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PHONE_QUALIFIER)
class FeedbackWarningIconWiringTest {
    /** Compose rule that hosts the case's overlay in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** The warning glyph keeps its 24 dp edge and its 12 dp gap sits outside it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theWarningGlyphKeepsItsDocumentedSizeWithTheGapOutsideIt() {
        /** Production error message shown by the overlay. */
        val message = feedbackFolderOpenFailed()
        /** Feedback queue the real player host draws. */
        val feedback = FeedbackHostState()
        /** Controller over a fake engine, so no audio device is involved. */
        val controller = PlayerController(ReportingAudioEngine())
        composeTestRule.setContent {
            playerTheme {
                Box(modifier = Modifier.fillMaxSize()) {
                    playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle { feedback.showFeedback(message) }
        composeTestRule.waitForIdle()
        /** Bounds of the tagged warning glyph, which is the glyph alone. */
        val glyphBounds: DpRect = composeTestRule
            .onNodeWithTag(FEEDBACK_ICON_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        assertEquals(
            "warning glyph width",
            WARNING_GLYPH_DP,
            (glyphBounds.right - glyphBounds.left).value,
            EDGE_SLACK_DP,
        )
        assertEquals(
            "warning glyph height",
            WARNING_GLYPH_DP,
            (glyphBounds.bottom - glyphBounds.top).value,
            EDGE_SLACK_DP,
        )
        /** Text node of the error message, found by the part tag its id makes. */
        val textNode = composeTestRule
            .onAllNodesWithTag(feedbackPartTag(message.id), useUnmergedTree = true)
            .fetchSemanticsNodes()
            .first { node ->
                node.config.contains(androidx.compose.ui.semantics.SemanticsProperties.Text)
            }
        /** Left edge of the message text in dp. */
        val textLeftDp: Float = textNode.boundsInRoot.left / composeTestRule.density.density
        assertEquals(
            "gap between the warning glyph and the message text",
            WARNING_GLYPH_GAP_DP,
            textLeftDp - glyphBounds.right.value,
            EDGE_SLACK_DP,
        )
    }
}
