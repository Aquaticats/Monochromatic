// Wiring cases of the cover header's Open action at a narrow width: the action drops its label only when that is what
// makes the folder title fit, keeps the word as its spoken name, and keeps its 48 dp target (D139).

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases reach `coverTopRow` of the app module and read the semantics it publishes.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Imports from `androidx.compose.material3` and `androidx.compose.runtime` draw and host the row.
// Why:      Each case renders the real `coverTopRow` inside a Material theme at a chosen window width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, darkColorScheme } from "material3";
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.CompositionLocalProvider
// What:     `import androidx.compose.ui.geometry.Rect` holds the placed box of the Open action's parts.
// Why:      The case compares the room before the glyph and after the word from their placed boxes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Rect } from "compose/ui/geometry";
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.platform.LocalDensity
// What:     `import androidx.compose.ui.test.hasClickAction` finds the placed button node.
// Why:      The labelled action is the one placed clickable node that shows the word Open.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasClickAction } from "compose/ui/test";
// ```
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
// What:     `import androidx.compose.ui.test.onAllNodesWithTag` finds the tagged glyph and word in the unmerged tree.
// Why:      The button merges its children, so only the unmerged tree shows the separate glyph and word boxes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onAllNodesWithTag } from "compose/ui/test";
// ```
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
// What:     `import dev.monochromatic.musicplayer.OPEN_ACTION_SIDE_PADDING` is the expected room on each side.
// Why:      The owner's decision sets 16 dp on both sides, and the assertion derives its number from that constant.
//
// In TS you'd write (pseudocode):
// ```ts
// import { OPEN_ACTION_SIDE_PADDING } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.OPEN_ACTION_SIDE_PADDING
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.playerHost
import kotlin.math.abs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Qualifier of a 360 dp wide phone at one physical pixel per dp, so a pixel is a dp. */
private const val PHONE_QUALIFIER = "w360dp-h800dp-mdpi"

/** Qualifier of a wide window whose header holds every title of these cases beside the labelled action. */
private const val WIDE_QUALIFIER = "w900dp-h800dp-mdpi"

/** Slack in dp for sizes that must be equal; layout rounds each edge to a pixel, and a pixel is a dp here. */
private const val EDGE_SLACK_DP: Float = 0.6f

/** Smallest side in dp of the icon-only Open action's target. */
private const val MIN_TARGET_DP: Float = 48f

/** Title that fits beside the labelled Open action at the narrow width, so nothing is gained by hiding the label. */
private const val FITTING_TITLE = "Music"

/** Tag of the shared Open action's folder glyph, the `.slint` element id `open-glyph`. */
private const val OPEN_GLYPH_TAG = "open-glyph"

/** Tag of the shared Open action's drawn label, the `.slint` element id `open-label`. */
private const val OPEN_LABEL_TAG = "open-label"

/** Spoken name of the shared Open action, which both its forms keep. */
private const val OPEN_SPOKEN_NAME = "Open folder"

/**
 * Title that is cut beside the labelled Open action at the narrow width and shows whole once the action keeps only
 * its icon, which is the case D139 hides the label for. Chosen from the widths a render at this width and text scale
 * showed.
 */
private const val MIDDLING_TITLE = "Aster Vale Records"

/** Title too long for either form of the action, which still takes the label's room (D166). */
private const val TOO_LONG_TITLE = "Aster Vale with a very long invented folder name that cannot fit"

// What:     `class OpenActionWiringTest` groups the D139 cases of the cover header.
// Why:      The pure rule is tested on the JVM; these cases pin that the header applies it and keeps the action's
//           target and spoken name.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("open action wiring", () => { /* cases rendered with a test renderer and read back as semantics */ });
// ```
/** Renders the cover header at chosen widths and reads the Open action's form and printed name. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PHONE_QUALIFIER)
class OpenActionWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Renders the folded cover through the real player host, titled [folderTitle], at ordinary text size. */
    private fun renderHeader(folderTitle: String) {
        /** Controller over a fake engine, with one invented track in the named folder. */
        val controller = PlayerController(ReportingAudioEngine())
        controller.openLibrary(
            listOf(Track(uri = "content://invented/tree/alpha/document/0", displayPath = "$folderTitle/${titleOf(0)}.mp3")),
        )
        composeTestRule.setContent {
            MaterialTheme(colorScheme = darkColorScheme()) {
                CompositionLocalProvider(LocalDensity provides Density(density = 1f, fontScale = 1f)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                        libraryName = folderTitle,
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Returns the drawn text of the placed Open action label. */
    private fun placedOpenLabelText(): String {
        /** The placed label node of the Open action. */
        val node = composeTestRule.onAllNodesWithTag(OPEN_LABEL_TAG, useUnmergedTree = true)
            .fetchSemanticsNodes().single { node -> node.layoutInfo.isPlaced }
        /** Results the drawn text layout action fills. */
        val results: MutableList<androidx.compose.ui.text.TextLayoutResult> = mutableListOf()
        composeTestRule.runOnIdle {
            node.config.getOrNull(androidx.compose.ui.semantics.SemanticsActions.GetTextLayoutResult)
                ?.action?.invoke(results)
        }
        return results.single().layoutInput.text.text
    }

    /**
     * Returns how many placed nodes carry the word Open, which the labelled action does.
     *
     * The header measures a probe of the labelled action before it decides, and a probe's semantics stay in the tree
     * unplaced, so only placed nodes count.
     */
    private fun placedOpenLabelCount(): Int =
        composeTestRule.onAllNodesWithTag(OPEN_LABEL_TAG, useUnmergedTree = true).fetchSemanticsNodes()
            .count { node -> node.layoutInfo.isPlaced }

    /** Returns how many placed nodes speak Open folder, which the shared action always does. */
    private fun placedOpenDescriptionCount(): Int =
        composeTestRule.onAllNodesWithContentDescription(OPEN_SPOKEN_NAME).fetchSemanticsNodes()
            .count { node -> node.layoutInfo.isPlaced }

    /** Returns the placed box of the one node with [tag], in pixels, which are dp at the test's density. */
    private fun placedBounds(tag: String): Rect =
        composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true)
            .fetchSemanticsNodes()
            .single { node -> node.layoutInfo.isPlaced }
            .boundsInRoot

    @Test
    fun theOpenActionLeavesSixteenDpOnBothSides() {
        renderHeader(folderTitle = FITTING_TITLE)
        val button: Rect = composeTestRule
            .onAllNodes(hasContentDescription(OPEN_SPOKEN_NAME) and hasClickAction())
            .fetchSemanticsNodes()
            .single { node -> node.layoutInfo.isPlaced }
            .boundsInRoot
        val glyph: Rect = placedBounds(OPEN_GLYPH_TAG)
        val label: Rect = placedBounds(OPEN_LABEL_TAG)
        val before: Float = glyph.left - button.left
        val after: Float = button.right - label.right
        assertEquals("room before the glyph in dp", OPEN_ACTION_SIDE_PADDING.value, before, EDGE_SLACK_DP)
        assertEquals("room after the word in dp", OPEN_ACTION_SIDE_PADDING.value, after, EDGE_SLACK_DP)
        assertEquals("the two rooms in dp", before, after, EDGE_SLACK_DP)
    }

    @Test
    fun aTitleThatFitsKeepsTheOpenLabel() {
        renderHeader(folderTitle = FITTING_TITLE)
        assertEquals("placed Open labels", 1, placedOpenLabelCount())
        assertEquals("placed Open spoken names", 1, placedOpenDescriptionCount())
    }

    /** D226: the middle form shows the short word Open beside a title that is cut beside Open folder. */
    @Test
    @Config(qualifiers = "w420dp-h800dp-mdpi")
    fun aTitleThatFitsBesideTheShortWordShowsOpen() {
        renderHeader(folderTitle = MIDDLING_TITLE)
        assertEquals("placed Open spoken names", 1, placedOpenDescriptionCount())
        assertEquals("placed Open labels", 1, placedOpenLabelCount())
        assertEquals("the short Open label", "Open", placedOpenLabelText())
    }

    @Test
    fun aTitleTooLongForEitherStillDropsTheOpenLabel() {
        renderHeader(folderTitle = TOO_LONG_TITLE)
        assertEquals("placed Open spoken names", 1, placedOpenDescriptionCount())
        assertEquals("placed Open labels", 0, placedOpenLabelCount())
    }

    /** Renders the unfolded window, whose left pane header is titled [folderTitle]. */
    private fun renderFoldersHeader(folderTitle: String) {
        /** Controller over a fake engine, with no library needed for the header. */
        val controller = PlayerController(ReportingAudioEngine())
        composeTestRule.setContent {
            MaterialTheme(colorScheme = darkColorScheme()) {
                CompositionLocalProvider(LocalDensity provides Density(density = 1f, fontScale = 1f)) {
                    Box(modifier = Modifier.requiredSize(width = 900.dp, height = 800.dp)) {
                        playerHost(
                            controller = controller,
                            feedback = FeedbackHostState(),
                            onChooseFolder = { },
                            libraryName = folderTitle,
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    @Test
    fun theFoldersHeaderKeepsTheOpenLabelBesideANameThatFits() {
        renderFoldersHeader(folderTitle = FITTING_TITLE)
        assertEquals("placed Open labels", 1, placedOpenLabelCount())
        assertEquals("placed Open spoken names", 1, placedOpenDescriptionCount())
    }

    @Test
    fun theFoldersHeaderDropsTheOpenLabelBesideACutName() {
        renderFoldersHeader(folderTitle = TOO_LONG_TITLE)
        assertEquals("placed Open spoken names", 1, placedOpenDescriptionCount())
        assertEquals("placed Open labels", 0, placedOpenLabelCount())
    }

    @Test
    fun theIconOnlyActionKeepsItsTargetAndSpokenName() {
        renderHeader(folderTitle = TOO_LONG_TITLE)
        val iconOnly = composeTestRule
            .onAllNodesWithContentDescription(OPEN_SPOKEN_NAME)
            .fetchSemanticsNodes()
            .single { node -> node.layoutInfo.isPlaced }
            .boundsInRoot
        assertTrue(
            "icon-only action is ${iconOnly.right - iconOnly.left} by ${iconOnly.bottom - iconOnly.top} dp",
            abs(iconOnly.right - iconOnly.left - MIN_TARGET_DP) <= EDGE_SLACK_DP,
        )
        assertTrue(
            "icon-only action is ${iconOnly.bottom - iconOnly.top} dp tall",
            abs(iconOnly.bottom - iconOnly.top - MIN_TARGET_DP) <= EDGE_SLACK_DP,
        )
    }
}

// What:     `class OpenActionWideHeaderWiringTest` checks the D139 rule at a width where the title already fits.
// Why:      A header wide enough for the whole title and the labelled action must not lose the word for nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("open action in a wide header", () => { ... });
// ```
/** Renders the cover header in a wide window and checks the Open action keeps its label. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = WIDE_QUALIFIER)
class OpenActionWideHeaderWiringTest {
    /** Compose test rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Renders the unfolded window wide enough for the whole title and the labelled action. */
    private fun renderHeader() {
        /** Controller over a fake engine, with no library needed for the header. */
        val controller = PlayerController(ReportingAudioEngine())
        composeTestRule.setContent {
            MaterialTheme(colorScheme = darkColorScheme()) {
                CompositionLocalProvider(LocalDensity provides Density(density = 1f, fontScale = 1f)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                        libraryName = MIDDLING_TITLE,
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    @Test
    fun aWideHeaderKeepsTheOpenLabel() {
        renderHeader()
        val labels = composeTestRule.onAllNodesWithTag(OPEN_LABEL_TAG, useUnmergedTree = true)
            .fetchSemanticsNodes().count { node -> node.layoutInfo.isPlaced }
        val descriptions = composeTestRule.onAllNodesWithContentDescription(OPEN_SPOKEN_NAME).fetchSemanticsNodes()
            .count { node -> node.layoutInfo.isPlaced }
        assertEquals("placed Open labels", 1, labels)
        assertEquals("placed Open spoken names", 1, descriptions)
    }
}
