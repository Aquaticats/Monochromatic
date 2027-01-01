// Wiring case of the unfolded left pane header: the Open action ends at the larger of the ordinary bar end padding
// and the pane's end clearance, as every other left-pane text row does.

// What:     `package ...wiring` groups the Robolectric Compose cases, which share the fixtures of this package.
// Why:      The case renders the real `unfoldedFoldersHeader` under the left pane's clearance provider.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import androidx.compose.foundation.layout.Box` and `fillMaxSize` give the header the pane's width.
// Why:      The header fills the pane it is drawn in, which is half the folded window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.material3.MaterialTheme` gives the header the app theme it reads its text style
//           from.
// Why:      The measured button width depends on the Material typography.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.ui.Modifier` gives the enclosing box its fill modifier.
// Why:      The box must span the whole pane width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.test.*` finds the Open action and reads its placed bounds.
// Why:      The case compares the button's right edge with the pane width less its end clearance.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, hasClickAction, hasText, getUnclippedBoundsInRoot } from "compose/ui/test";
// ```
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `import androidx.compose.ui.unit.DpRect` holds one node's placed box in dp.
// Why:      The case reads the Open action's right edge from that box.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { DpRect } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.DpRect

// What:     `import dev.monochromatic.musicplayer.*` brings in the header and its clearance provider.
// Why:      The case renders the production header inside the production provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import { unfoldedFoldersHeader, paneClearanceProvider, leftPaneClearance } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.core.PaneClearance
import dev.monochromatic.musicplayer.core.leftPaneClearance
import dev.monochromatic.musicplayer.paneClearanceProvider
import dev.monochromatic.musicplayer.unfoldedFoldersHeader

// What:     `import org.junit.Assert.assertEquals` compares the measured edge with the expected edge.
// Why:      A header that ignores the clearance puts its button too far right.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Rule` and `org.junit.Test` bring in the Compose rule and the test marker.
// Why:      One case renders the header once and reads its bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Rule, Test } from "junit";
// ```
import org.junit.Rule
import org.junit.Test

// What:     `import org.junit.runner.RunWith` and Robolectric runners/native graphics draw the real header.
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

/** Qualifier of a 400 dp wide pane at one physical pixel per dp, so a pixel is a dp. */
private const val PANE_QUALIFIER: String = "w400dp-h800dp-mdpi"

/** Width of the pane in dp, from the qualifier above. */
private const val PANE_WIDTH_DP: Float = 400f

/** Density of the Fold inner display at 390 dpi, which gives the 22.64 dp clearance floor. */
private const val INNER_DENSITY: Float = 2.4375f

/** Slack in dp for an edge rounded to a whole pixel; a pixel is a dp here. */
private const val EDGE_SLACK_DP: Float = 0.6f

/** Title of the invented library shown in the left pane header. */
private const val HEADER_TITLE: String = "Aster Vale"

// What:     `class UnfoldedFoldersHeaderClearanceWiringTest` holds the left pane header's end-clearance case.
// Why:      The clearance comes from a composition local, so only the real composed header shows whether it reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("unfolded folders header clearance", () => { /* rendered case */ });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PANE_QUALIFIER)
class UnfoldedFoldersHeaderClearanceWiringTest {
    /** Compose rule that hosts the case's header in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** On the left pane of a creased inner display the Open action ends before the crease clearance. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theOpenActionEndsBeforeThePaneEndClearance() {
        /** Clearance of the left pane beside a crease that reports no width. */
        val clearance: PaneClearance = leftPaneClearance(creaseWidthPx = 0f, density = INNER_DENSITY)
        composeTestRule.setContent {
            MaterialTheme {
                paneClearanceProvider(clearance = clearance) {
                    Box(modifier = Modifier.fillMaxSize()) {
                        unfoldedFoldersHeader(title = HEADER_TITLE, onOpen = { })
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Bounds of the placed Open action, the header's trailing control. */
        val openBounds: DpRect = composeTestRule
            .onNode(hasClickAction().and(hasContentDescription("Open folder")))
            .getUnclippedBoundsInRoot()
        /** Right edge the pane end clearance leaves for the header's trailing control. */
        val expectedRight: Float = PANE_WIDTH_DP - clearance.endDp
        assertEquals(
            "Open action right edge with pane end clearance ${clearance.endDp} dp",
            expectedRight,
            openBounds.right.value,
            EDGE_SLACK_DP,
        )
    }
}
