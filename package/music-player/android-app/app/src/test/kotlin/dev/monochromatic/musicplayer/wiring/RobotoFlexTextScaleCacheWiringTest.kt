// Text drawn at one system text size and then at 100 percent in the same process keeps its own optical size and width.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.text.TextLayoutResult
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.FixMethodOrder
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.junit.runners.MethodSorters
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Invented body text whose Slint width at 14 px is 64 logical pixels. */
private const val BODY_SAMPLE_TEXT: String = "42% done"

/** Width Slint draws [BODY_SAMPLE_TEXT] at 14 px, the 100 percent row of the 2026-12-31 text-width report. */
private const val SLINT_BODY_MEDIUM_WIDTH_PX: Int = 64

/** Text scale Android's largest setting gives. */
private const val LARGEST_TEXT_SCALE: Float = 2f

/** Renders body text once at 200 percent text scale and once at 100 percent in the same process. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w800dp-h1600dp-mdpi")
@FixMethodOrder(MethodSorters.NAME_ASCENDING)
class RobotoFlexTextScaleCacheWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Draws the body sample in the app's theme and returns its drawn layout. */
    private fun drawBodySample(): TextLayoutResult {
        composeTestRule.setContent {
            playerTheme {
                Text(
                    text = BODY_SAMPLE_TEXT,
                    style = MaterialTheme.typography.bodyMedium,
                    modifier = Modifier.testTag("body-sample"),
                )
            }
        }
        composeTestRule.waitForIdle()
        /** The semantics node of the drawn body sample. */
        val node = composeTestRule.onNodeWithTag("body-sample", useUnmergedTree = true).fetchSemanticsNode()
        /** The layout results the semantics action fills. */
        val results: MutableList<TextLayoutResult> = mutableListOf()
        node.config[SemanticsActions.GetTextLayoutResult].action?.invoke(results)
        return results.single()
    }

    /** Draws body text at 200 percent text scale first, as a listener with the largest text size sees it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aDrawsBodyTextAtLargestTextScale() {
        RuntimeEnvironment.setFontScale(LARGEST_TEXT_SCALE)
        /** Layout of the body sample at 200 percent text size. */
        val layout = drawBodySample()
        assertTrue(
            "body text at 200 percent grows wider than 64: ${layout.size.width}",
            layout.size.width > SLINT_BODY_MEDIUM_WIDTH_PX,
        )
    }

    /** Draws body text at 100 percent text scale after the larger scale, keeping the Slint width. */
    @Test(timeout = CASE_LIMIT_MS)
    fun bDrawsBodyTextAtTheSlintWidthAfterTheLargestTextScale() {
        /** Layout of the body sample at 100 percent text size. */
        val layout = drawBodySample()
        assertEquals(
            "drawn body text width at 100 percent text size",
            SLINT_BODY_MEDIUM_WIDTH_PX,
            layout.size.width,
        )
    }
}
