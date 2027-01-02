package dev.monochromatic.composeslints

// What:     `import androidx.compose.foundation.*` and `import androidx.compose.ui.*` give the text a white cell of a fixed
//           size.
// Why:      The cell keeps its size while the words change, and the letters stand out from what is behind them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background, Box, size } from '@compose/foundation';
// import { Color, Modifier, dp } from '@compose/ui';
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp

// What:     `import dev.monochromatic.composeslints.screens.support.*` names the text element of the generated support code.
// Why:      The case changes the words of one element and looks at what it draws.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text, TextState, TextOverflow, rememberSlintTextMetrics } from './screens/support';
// ```
import dev.monochromatic.composeslints.screens.support.Text
import dev.monochromatic.composeslints.screens.support.TextOverflow
import dev.monochromatic.composeslints.screens.support.TextState
import dev.monochromatic.composeslints.screens.support.rememberSlintTextMetrics
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Test tag of the cell the words stand in. */
private const val CELL: String = "cell"

/** Two times whose figures are all equally wide, so the second is exactly as wide as the first. */
private const val FIRST_TIME: String = "1:38"
private const val SECOND_TIME: String = "4:56"

/** A text that is cut after a number of lines draws new words also when they take up exactly the old room. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w200dp-h200dp-mdpi")
class MaxLinesTextRedrawTest {
    /** Compose test rule that hosts the cell. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** ARGB values of every pixel the cell shows now. */
    private fun cellPixels(): List<Int> {
        /** Picture of the cell. */
        val picture = composeTestRule.onNodeWithTag(CELL).captureToImage().toPixelMap()
        return picture.buffer.toList()
    }

    /** The words change, their size does not, and the cell shows the new words. */
    @Test
    fun wordsOfTheSameSizeAreDrawnAnew() {
        /** The text element under test, as a song row's second line sets it. */
        val state = TextState().apply {
            text.set(FIRST_TIME)
            fontSize.init(16f)
            maxLines.init(2)
            overflow.init(TextOverflow.Elide)
            color.init(SolidColor(Color.Black))
        }
        composeTestRule.setContent {
            state.applyTextMetrics(rememberSlintTextMetrics())
            Box(modifier = Modifier.testTag(CELL).size(80.dp, 40.dp).background(Color.White)) {
                Text(state)
            }
        }
        composeTestRule.waitForIdle()
        /** Width of the first words, in logical pixels. */
        val firstWidth: Float = composeTestRule.runOnIdle { state.layoutInfoH().preferred }
        /** Pixels with the first words. */
        val first: List<Int> = cellPixels()
        assertTrue("the first words are drawn, or this shows nothing", first.toSet().size > 1)
        composeTestRule.runOnIdle { state.text.set(SECOND_TIME) }
        composeTestRule.waitForIdle()
        assertEquals(
            "both words are equally wide, or this shows nothing",
            firstWidth,
            composeTestRule.runOnIdle { state.layoutInfoH().preferred },
            0f,
        )
        assertFalse("the cell still shows the first words", first == cellPixels())
    }
}
