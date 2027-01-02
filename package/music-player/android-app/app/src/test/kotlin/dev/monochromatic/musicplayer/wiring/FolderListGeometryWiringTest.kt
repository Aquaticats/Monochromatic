//! The folder list's heading and name lines keep their Material line heights, its names stand after the rail
//! boundary in light, and its rail stands at the end edge in right-to-left reading.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.content.res.Configuration
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Surface
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.isSpecified
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import kotlin.math.abs
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Width and height of the picker in these cases, in dp. */
private const val PANE_WIDTH_DP: Int = 411
private const val PANE_HEIGHT_DP: Int = 891

/** Line height of the group heading letter at the default size: title large, 28 sp. */
private const val HEADING_LINE_DP: Float = 28f

/** Line height of a folder name at the default size: body large, 24 sp. */
private const val NAME_LINE_DP: Float = 24f

/** Whole-pixel rounding allowance in dp. */
private const val TOLERANCE_DP: Float = 0.75f

/** Longest wait, in milliseconds, for the picker to show the library's name. */
private const val SHOW_WAIT_MS: Long = 10_000

/** Draws the folder picker in the generated window and reads its drawn geometry from the rendered tree. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class FolderListGeometryWiringTest {
    /** Compose test rule that hosts the picker in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Real player controller whose library the window shows. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Puts the process's saved settings into the shape the window expects. */
    @Before
    fun resetProcessState() {
        /** Application context that holds the saved templates and flags. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Builds the density an Android window has at [scale] with the platform's own text curve. */
    private fun densityAt(scale: Float): Density {
        /** Application context whose configuration this case copies. */
        val base: Context = RuntimeEnvironment.getApplication()
        /** Configuration carrying the wanted system text scale. */
        val configuration = Configuration(base.resources.configuration).apply { fontScale = scale }
        /** Context whose resources carry that configuration, which is what the window's density reads. */
        val configured = base.createConfigurationContext(configuration)
        return Density(configured)
    }

    /** Matches a node inside either copy of the folder picker in the generated window. */
    private fun inPicker() = hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** The placed node matching [matcher], which must be one in the active picker. */
    private fun placedNode(matcher: SemanticsMatcher): SemanticsNode =
        composeTestRule.onAllNodes(matcher and inPicker(), useUnmergedTree = true).fetchSemanticsNodes()
            .single { node -> node.layoutInfo.isPlaced }

    /** Draws the window over [names] at [scale] percent text in right-to-left reading when [rtl]. */
    private fun showPicker(scale: Float, names: List<String> = listOf("Aster Vale"), rtl: Boolean = false) {
        controller.openLibrary(
            names.mapIndexed { at, name ->
                Track(
                    uri = "content://invented/tree/geometry/$at/document/0",
                    displayPath = "$name/${titleOf(0)}.mp3",
                )
            },
        )
        // The folder the trigger names, which is the first page the library shows.
        val current: String = controller.uiState.pageLabels.first()
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalDensity provides densityAt(scale),
                LocalLayoutDirection provides if (rtl) LayoutDirection.Rtl else LayoutDirection.Ltr,
            ) {
                playerTheme {
                    Surface {
                        Box(modifier = Modifier.size(PANE_WIDTH_DP.dp, PANE_HEIGHT_DP.dp)) {
                            playerHost(
                                controller = controller,
                                feedback = FeedbackHostState(),
                                onChooseFolder = { },
                            )
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(current)).performClick()
        composeTestRule.waitUntil(SHOW_WAIT_MS) {
            composeTestRule.onAllNodes(hasText(names.first()) and inPicker(), useUnmergedTree = true)
                .fetchSemanticsNodes().any { node -> node.layoutInfo.isPlaced }
        }
        composeTestRule.waitForIdle()
    }

    /** Drawn top in dp of the placed node matching [matcher]. */
    private fun drawnTopDp(matcher: SemanticsMatcher): Float {
        /** Drawn node the matcher finds. */
        val node: SemanticsNode = placedNode(matcher)
        return node.boundsInRoot.top / composeTestRule.density.density
    }

    /** Drawn left in dp of the placed node matching [matcher]. */
    private fun drawnLeftDp(matcher: SemanticsMatcher): Float {
        /** Drawn node the matcher finds. */
        val node: SemanticsNode = placedNode(matcher)
        return node.boundsInRoot.left / composeTestRule.density.density
    }

    /** Line height in dp the drawn style of the placed node matching [matcher] carries. */
    private fun drawnLineHeightDp(matcher: SemanticsMatcher): Float {
        /** Drawn node the matcher finds. */
        val node: SemanticsNode = placedNode(matcher)
        /** Layout results the node's semantics action returns. */
        val results = ArrayList<TextLayoutResult>()
        /** Action that reads the node's text layout, or none where the node speaks no text. */
        val action = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
            ?: error("the matched text has no text layout result")
        assertTrue("the matched text layout action ran", action.invoke(results))
        /** Drawn style and density of the single result. */
        val input = results.single().layoutInput
        assertTrue("the matched text carries a line height", input.style.lineHeight.isSpecified)
        return with(input.density) { input.style.lineHeight.toDp().value }
    }

    /** The heading letter and the folder name keep their Material line heights at 100 percent text. */
    @Test
    fun headingAndNameKeepTheirLineHeightsAt100() {
        showPicker(1f)
        /** Heading node of the letter above the invented folder. */
        val headingMatcher = hasText("A") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading)
        composeTestRule.onAllNodes(headingMatcher and inPicker(), useUnmergedTree = true)
            .fetchSemanticsNodes().single { node -> node.layoutInfo.isPlaced }
        composeTestRule.onAllNodes(hasText("Aster Vale") and inPicker(), useUnmergedTree = true)
            .fetchSemanticsNodes().single { node -> node.layoutInfo.isPlaced }.let { node ->
                assertTrue("the folder name is drawn", node.boundsInRoot.width > 0f)
            }
        /** Heading line height the drawn style carries, in dp. */
        val heading: Float = drawnLineHeightDp(headingMatcher)
        /** Folder name line height the drawn style carries, in dp. */
        val name: Float = drawnLineHeightDp(hasText("Aster Vale"))
        assertTrue("heading line is $heading dp, expected $HEADING_LINE_DP", abs(heading - HEADING_LINE_DP) <= TOLERANCE_DP)
        assertTrue("folder name line is $name dp, expected $NAME_LINE_DP", abs(name - NAME_LINE_DP) <= TOLERANCE_DP)
    }

    /** Two names that fit on one line at 200 percent text stay on one line, as the text measures. */
    @Test
    fun namesKeepTheirLineAt200() {
        showPicker(
            2f,
            listOf("Aster Vale", "Amber Hall", "Alder Garden", "Ash Grove", "Arcade Room"),
        )
        /** Top of the first name of the second line, in dp. */
        val alder: Float = drawnTopDp(hasText("Alder Garden"))
        /** Top of the second name of the second line, which shares that line when wrapping measures the drawn size. */
        val ash: Float = drawnTopDp(hasText("Ash Grove"))
        assertTrue("Alder Garden top $alder dp and Ash Grove top $ash dp differ", abs(alder - ash) <= TOLERANCE_DP)
    }

    /** In light mode the names stand after the rail boundary: rail, rule, then names. */
    @Test
    fun namesStandAfterTheRailBoundaryInLight() {
        showPicker(1f)
        /** Left edge of the first folder name's text, in dp: 48 rail, 1 boundary, 12 names start, 4 text padding. */
        val left: Float = drawnLeftDp(hasText("Aster Vale"))
        assertTrue("first name stands at $left dp, expected 65", abs(left - 65f) <= TOLERANCE_DP)
    }

    /** In right-to-left reading the letter rail stands at the end edge, on the right. */
    @Test
    fun theRailStandsAtTheEndEdgeInRightToLeft() {
        showPicker(1f, rtl = true)
        /** Rail cell of the first letter, whose radio button stands in the rail. */
        val railCell = hasText("A") and SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.RadioButton)
        composeTestRule.onAllNodes(railCell and inPicker(), useUnmergedTree = true)
            .fetchSemanticsNodes().single { node -> node.layoutInfo.isPlaced }.let { node ->
                assertTrue("the rail cell is drawn", node.boundsInRoot.width > 0f)
            }
        /** Left edge of the rail cell in dp, at the window's right edge less the 48 dp rail. */
        val left: Float = drawnLeftDp(railCell)
        assertTrue(
            "rail cell stands at $left dp, expected at the end edge near ${PANE_WIDTH_DP - 48}",
            left >= PANE_WIDTH_DP - 48 - TOLERANCE_DP,
        )
    }
}
