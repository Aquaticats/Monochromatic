// Wiring case of the feedback error message's warning glyph: the 24 dp glyph keeps its edge and the 12 dp gap sits
// outside it, so the icon's layout box is the glyph plus its trailing gap.

// What:     `package ...wiring` groups the Robolectric Compose cases, which share the fixtures of this package.
// Why:      The case renders the real `feedbackOverlay` with a production error message.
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

// What:     `import androidx.compose.material3.MaterialTheme` supplies the theme roles the error message draws with.
// Why:      The overlay reads its colours and typography from the Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.ui.Modifier` gives the enclosing box its fill modifier.
// Why:      The window must be the only bound on the message's width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.test.*` finds the tagged warning glyph and reads its placed bounds.
// Why:      The modifier order decides whether the padding shrinks the glyph or surrounds it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag, getUnclippedBoundsInRoot } from "compose/ui/test";
// ```
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag

// What:     `import androidx.compose.ui.unit.DpRect` holds the glyph's placed box in dp.
// Why:      The case compares its width and height with the documented glyph size and gap.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { DpRect } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.DpRect

// What:     `import dev.monochromatic.musicplayer.*` brings in the overlay, its tag and the glyph constants.
// Why:      The case renders the production overlay and derives its expected size from the constants it reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { feedbackOverlay, feedbackFolderOpenFailed, FEEDBACK_ICON_TAG, FEEDBACK_ICON_SIZE, FEEDBACK_ICON_GAP } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FEEDBACK_ICON_GAP
import dev.monochromatic.musicplayer.FEEDBACK_ICON_SIZE
import dev.monochromatic.musicplayer.FEEDBACK_ICON_TAG
import dev.monochromatic.musicplayer.feedbackFolderOpenFailed
import dev.monochromatic.musicplayer.feedbackOverlay

// What:     `import org.junit.Assert.assertEquals` compares the measured glyph box with the expected box.
// Why:      A glyph drawn in the padding leftover is half the documented edge.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Rule` and `org.junit.Test` bring in the Compose rule and the test marker.
// Why:      One case renders the overlay once and reads its glyph bounds.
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

    /** The warning glyph keeps its 24 dp edge and its trailing 12 dp gap sits outside it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theWarningGlyphKeepsItsDocumentedSizeWithTheGapOutsideIt() {
        /** Production error message shown by the overlay. */
        val message = feedbackFolderOpenFailed()
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.fillMaxSize()) {
                    feedbackOverlay(
                        messages = listOf(message),
                        onDismiss = { },
                        onAction = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Bounds of the tagged warning glyph's layout box, which includes its trailing gap. */
        val glyphBounds: DpRect = composeTestRule
            .onNodeWithTag(FEEDBACK_ICON_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        /** Width the glyph plus its trailing gap must take. */
        val expectedWidth: Float = (FEEDBACK_ICON_SIZE + FEEDBACK_ICON_GAP).value
        /** Height the glyph must take, unchanged by its horizontal gap. */
        val expectedHeight: Float = FEEDBACK_ICON_SIZE.value
        assertEquals(
            "warning glyph box width (glyph plus trailing gap)",
            expectedWidth,
            (glyphBounds.right - glyphBounds.left).value,
            EDGE_SLACK_DP,
        )
        assertEquals(
            "warning glyph box height",
            expectedHeight,
            (glyphBounds.bottom - glyphBounds.top).value,
            EDGE_SLACK_DP,
        )
    }
}
