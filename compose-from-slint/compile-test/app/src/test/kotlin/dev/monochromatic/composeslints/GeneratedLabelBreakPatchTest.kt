// What: draws a framed rectangle whose background-coloured patch breaks the top border behind a label and checks the drawn pixels.
// Why: a listener sees the border open behind the label as Slint draws it, while a border drawn over children runs through the word.
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` gives the generated window the app's theme.
// Why: generated screens draw inside the app's Material theme.
import androidx.compose.material3.MaterialTheme
// What: `asAndroidBitmap` lets the test read the drawn pixels of the result.
// Why: the border gap is measured from the picture a listener sees, not from a layout function behind it.
import androidx.compose.ui.graphics.asAndroidBitmap
// What: `captureToImage` captures the drawn Compose root as an image.
// Why: the test scans the frame's top border across and behind the patch.
import androidx.compose.ui.test.captureToImage
// What: `createComposeRule` draws the generated window in a Compose test activity.
// Why: the example must be drawn by the real Compose renderer.
import androidx.compose.ui.test.junit4.createComposeRule
// What: `onRoot` captures the whole drawn window.
// Why: the frame and patch are checked from one picture.
import androidx.compose.ui.test.onRoot
// What: `LabelBreakPatch` and its state are the generated example.
// Why: the test draws the exact Kotlin the generator wrote from `label_break_patch.slint`.
import dev.monochromatic.composeslints.screens.LabelBreakPatch
import dev.monochromatic.composeslints.screens.LabelBreakPatchState
// What: `assertTrue` reports the measured dark pixels when the border crosses the patch.
// Why: a failure names what was drawn.
import org.junit.Assert.assertTrue
// What: `Rule` and `Test` run the check under JUnit.
// Why: Robolectric draws the generated window on the host JVM.
import org.junit.Rule
import org.junit.Test
// What: `RunWith`, `RobolectricTestRunner`, `Config` and `GraphicsMode` supply Android and native graphics.
// Why: the drawn pixels come from Robolectric's native renderer.
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `GeneratedLabelBreakPatchTest` checks the drawn frame's top border behind its label patch.
// Why: Slint draws the border before its children, so the patch hides the border line across the label, while a border drawn over children crosses it.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w200dp-h96dp-mdpi")
class GeneratedLabelBreakPatchTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the test captures the drawn picture from the real renderer.
    @get:Rule
    val rule = createComposeRule()

    // What: `patchBreaksTheFrameBorderBehindTheLabel` counts dark pixels along the frame's top border.
    // Why: the border must be drawn away from the patch and hidden behind the patch's background strip.
    @Test
    fun patchBreaksTheFrameBorderBehindTheLabel() {
        // Draw the generated window.
        rule.setContent {
            MaterialTheme {
                LabelBreakPatch(LabelBreakPatchState())
            }
        }
        // Wait for the layout and draw pass to settle.
        rule.waitForIdle()
        // The captured picture, in device pixels at density 1.
        val bitmap = rule.onRoot().captureToImage().asAndroidBitmap()
        // Count dark pixels in a small block around the frame's top border.
        fun darkIn(xRange: IntRange, yRange: IntRange): Int {
            // Running dark pixel count.
            var dark = 0
            for (y in yRange) {
                for (x in xRange) {
                    val pixel = bitmap.getPixel(x, y)
                    val red = android.graphics.Color.red(pixel)
                    val green = android.graphics.Color.green(pixel)
                    val blue = android.graphics.Color.blue(pixel)
                    if (red < 80 && green < 80 && blue < 80) {
                        dark += 1
                    }
                }
            }
            return dark
        }
        // The frame's top border stands at y 32 from x 16 to x 184; the patch spans x 28 to x 88.
        val borderOutsidePatch = darkIn(140..142, 30..34)
        // The sample behind the patch sits before the label text, inside the patch's white background.
        val borderInsidePatch = darkIn(29..31, 30..34)
        assertTrue(
            "the frame's top border should be drawn away from the patch but found $borderOutsidePatch dark pixels",
            borderOutsidePatch > 0,
        )
        assertTrue(
            "the patch should hide the frame's top border behind the label but found $borderInsidePatch dark pixels",
            borderInsidePatch == 0,
        )
    }
}
