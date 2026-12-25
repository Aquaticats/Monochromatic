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
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.unit.Density
import dev.monochromatic.musicplayer.coverTopRow
import dev.monochromatic.musicplayer.unfoldedFoldersHeader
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

/**
 * Title that is cut beside the labelled Open action at the narrow width and shows whole once the action keeps only
 * its icon, which is the case D139 hides the label for. Chosen from the widths a render at this width and text scale
 * showed.
 */
private const val MIDDLING_TITLE = "Aster Vale Studio"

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

    /** Renders the cover header across the whole window, titled [folderTitle], at ordinary text size. */
    private fun renderHeader(folderTitle: String) {
        composeTestRule.setContent {
            MaterialTheme(colorScheme = darkColorScheme()) {
                CompositionLocalProvider(LocalDensity provides Density(density = 1f, fontScale = 1f)) {
                    coverTopRow(
                        folderTitle = folderTitle,
                        pickerOpen = false,
                        onToggleFolderPicker = { },
                        onOpen = { },
                        onSettings = { },
                        onSearch = { },
                    )
                }
            }
        }
    }

    /**
     * Returns how many placed nodes carry the word Open, which the labelled action does.
     *
     * The header measures a probe of the labelled action before it decides, and a probe's semantics stay in the tree
     * unplaced, so only placed nodes count.
     */
    private fun placedOpenLabelCount(): Int =
        composeTestRule.onAllNodes(hasText("Open", substring = false)).fetchSemanticsNodes()
            .count { node -> node.layoutInfo.isPlaced }

    /** Returns how many placed nodes speak Open, which the icon-only action does through its description. */
    private fun placedOpenDescriptionCount(): Int =
        composeTestRule.onAllNodesWithContentDescription("Open").fetchSemanticsNodes()
            .count { node -> node.layoutInfo.isPlaced }

    @Test
    fun aTitleThatFitsKeepsTheOpenLabel() {
        renderHeader(folderTitle = FITTING_TITLE)
        assertEquals("placed Open labels", 1, placedOpenLabelCount())
        assertEquals("placed Open descriptions", 0, placedOpenDescriptionCount())
    }

    @Test
    fun aTitleThatOnlyFitsWithoutTheLabelDropsIt() {
        renderHeader(folderTitle = MIDDLING_TITLE)
        assertEquals("placed Open descriptions", 1, placedOpenDescriptionCount())
        assertEquals("placed Open labels", 0, placedOpenLabelCount())
    }

    @Test
    fun aTitleTooLongForEitherStillDropsTheOpenLabel() {
        renderHeader(folderTitle = TOO_LONG_TITLE)
        assertEquals("placed Open descriptions", 1, placedOpenDescriptionCount())
        assertEquals("placed Open labels", 0, placedOpenLabelCount())
    }

    /** Renders the unfolded left pane header at the phone's width, titled [folderTitle]. */
    private fun renderFoldersHeader(folderTitle: String) {
        composeTestRule.setContent {
            MaterialTheme(colorScheme = darkColorScheme()) {
                CompositionLocalProvider(LocalDensity provides Density(density = 1f, fontScale = 1f)) {
                    unfoldedFoldersHeader(title = folderTitle, onOpen = { })
                }
            }
        }
    }

    @Test
    fun theFoldersHeaderKeepsTheOpenLabelBesideANameThatFits() {
        renderFoldersHeader(folderTitle = FITTING_TITLE)
        assertEquals("placed Open labels", 1, placedOpenLabelCount())
        assertEquals("placed Open descriptions", 0, placedOpenDescriptionCount())
    }

    @Test
    fun theFoldersHeaderDropsTheOpenLabelBesideACutName() {
        renderFoldersHeader(folderTitle = TOO_LONG_TITLE)
        assertEquals("placed Open descriptions", 1, placedOpenDescriptionCount())
        assertEquals("placed Open labels", 0, placedOpenLabelCount())
    }

    @Test
    fun theIconOnlyActionKeepsItsTargetAndSpokenName() {
        renderHeader(folderTitle = MIDDLING_TITLE)
        val iconOnly = composeTestRule
            .onAllNodesWithContentDescription("Open")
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

    /** Renders the cover header across the wide window, titled [MIDDLING_TITLE], at ordinary text size. */
    private fun renderHeader() {
        composeTestRule.setContent {
            MaterialTheme(colorScheme = darkColorScheme()) {
                CompositionLocalProvider(LocalDensity provides Density(density = 1f, fontScale = 1f)) {
                    coverTopRow(
                        folderTitle = MIDDLING_TITLE,
                        pickerOpen = false,
                        onToggleFolderPicker = { },
                        onOpen = { },
                        onSettings = { },
                        onSearch = { },
                    )
                }
            }
        }
    }

    @Test
    fun aWideHeaderKeepsTheOpenLabel() {
        renderHeader()
        val labels = composeTestRule.onAllNodes(hasText("Open", substring = false)).fetchSemanticsNodes()
            .count { node -> node.layoutInfo.isPlaced }
        val descriptions = composeTestRule.onAllNodesWithContentDescription("Open").fetchSemanticsNodes()
            .count { node -> node.layoutInfo.isPlaced }
        assertEquals("placed Open labels", 1, labels)
        assertEquals("placed Open descriptions", 0, descriptions)
    }
}
