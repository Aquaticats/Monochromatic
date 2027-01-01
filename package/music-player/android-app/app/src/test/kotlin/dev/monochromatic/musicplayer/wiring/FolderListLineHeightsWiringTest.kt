//! The folder list's heading and name lines keep the Material line heights the hand-written picker gave them.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.content.res.Configuration
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Surface
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import dev.monochromatic.musicplayer.playerTheme
import kotlin.math.abs
import org.junit.Assert.assertTrue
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

/** Draws the folder picker and reads the heading and name line heights from the drawn tree. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class FolderListLineHeightsWiringTest {
    /** Compose test rule that hosts the picker in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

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

    /** Draws the picker at [scale] percent text with [names] as its invented folders. */
    private fun showPicker(scale: Float, names: List<String> = listOf("Aster Vale")) {
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides densityAt(scale)) {
                playerTheme {
                    Surface {
                        Box(modifier = Modifier.size(PANE_WIDTH_DP.dp, PANE_HEIGHT_DP.dp)) {
                            folderPickerPane(
                                sections = railFor(names),
                                currentFolder = null,
                                onSelectFolder = { },
                            )
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Drawn height in dp of the first node matching [matcher]. */
    private fun drawnHeightDp(matcher: SemanticsMatcher): Float {
        /** Drawn node the matcher finds. */
        val node = composeTestRule.onNode(matcher, useUnmergedTree = true).fetchSemanticsNode()
        return node.boundsInRoot.height / composeTestRule.density.density
    }

    /** Drawn top in dp of the first node matching [matcher]. */
    private fun drawnTopDp(matcher: SemanticsMatcher): Float {
        /** Drawn node the matcher finds. */
        val node = composeTestRule.onNode(matcher, useUnmergedTree = true).fetchSemanticsNode()
        return node.boundsInRoot.top / composeTestRule.density.density
    }

    /** Drawn left in dp of the first node matching [matcher]. */
    private fun drawnLeftDp(matcher: SemanticsMatcher): Float {
        /** Drawn node the matcher finds. */
        val node = composeTestRule.onNode(matcher, useUnmergedTree = true).fetchSemanticsNode()
        return node.boundsInRoot.left / composeTestRule.density.density
    }

    /** The heading letter and the folder name keep their Material line heights at 100 percent text. */
    @Test
    fun headingAndNameKeepTheirLineHeightsAt100() {
        showPicker(1f)
        /** Heading node of the letter above the invented folder. */
        val headingMatcher = hasText("A") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading)
        composeTestRule.onNode(headingMatcher, useUnmergedTree = true).assertIsDisplayed()
        composeTestRule.onNodeWithText("Aster Vale").assertIsDisplayed()
        /** Heading line height drawn, in dp. */
        val heading: Float = drawnHeightDp(headingMatcher)
        /** Folder name line height drawn, in dp. */
        val name: Float = drawnHeightDp(hasText("Aster Vale"))
        assertTrue("heading line is $heading dp, expected $HEADING_LINE_DP", abs(heading - HEADING_LINE_DP) <= TOLERANCE_DP)
        assertTrue("folder name line is $name dp, expected $NAME_LINE_DP", abs(name - NAME_LINE_DP) <= TOLERANCE_DP)
    }

    /** Two names the hand-written picker put on one line at 200 percent text stay on one line, as the text measures. */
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

    /** In light mode the names stand after the rail boundary, as the hand-written picker placed them: rail, rule, then names. */
    @Test
    fun namesStandAfterTheRailBoundaryInLight() {
        showPicker(1f)
        /** Left edge of the first folder name's text, in dp: 48 rail, 1 boundary, 12 names start, 4 text padding. */
        val left: Float = drawnLeftDp(hasText("Aster Vale"))
        assertTrue("first name stands at $left dp, expected 65", abs(left - 65f) <= TOLERANCE_DP)
    }
}
