// What: draws a repeated row whose hairline is written width: parent.width and checks the drawn line reaches the page edge.
// Why: a listener sees the two lines span the whole page as Slint draws them, while a line capped at its row's content width stops early.
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` gives the generated window the app's theme.
// Why: generated screens draw inside the app's Material theme.
import androidx.compose.material3.MaterialTheme
// What: `asAndroidBitmap` lets the test read the drawn pixels of the result.
// Why: the line's reach is measured from the picture a listener sees, not from a layout function behind it.
import androidx.compose.ui.graphics.asAndroidBitmap
// What: `captureToImage` captures the drawn Compose root as an image.
// Why: the test scans drawn pixels for the hairline.
import androidx.compose.ui.test.captureToImage
// What: `createComposeRule` draws the generated window in a Compose test activity.
// Why: the layout must be measured and drawn by the real Compose renderer.
import androidx.compose.ui.test.junit4.createComposeRule
// What: `onRoot` captures the whole drawn window.
// Why: the hairline's far end is checked against the page's full width.
import androidx.compose.ui.test.onRoot
// What: `CrossFillLine` and its state are the generated example.
// Why: the test draws the exact Kotlin the generator wrote from `cross_fill_line.slint`.
import dev.monochromatic.composeslints.screens.CrossFillLine
import dev.monochromatic.composeslints.screens.CrossFillLineState
// What: `assertTrue` reports the measured dark rows when the line is cut short.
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

// What: `GeneratedCrossFillLineTest` checks the drawn hairline of a repeated row inside a nested vertical layout.
// Why: a row written width: parent.width must draw across the whole 411 dp page instead of stopping at its content width.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h160dp-mdpi")
class GeneratedCrossFillLineTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the test captures the drawn picture from the real renderer.
    @get:Rule
    val rule = createComposeRule()

    // What: `fullWidthHairlinesReachThePageEdge` scans the drawn picture for the three black hairlines.
    // Why: Slint draws each rule 411 dp wide, so a rule ending at its content width leaves the page's right edge white,
    // and the one in the layout that places its children at the start has no width but its parent's.
    @Test
    fun fullWidthHairlinesReachThePageEdge() {
        // Draw the generated window.
        rule.setContent {
            MaterialTheme {
                CrossFillLine(CrossFillLineState())
            }
        }
        // Wait for the layout and draw pass to settle.
        rule.waitForIdle()
        // The captured picture, in device pixels at density 1.
        val bitmap = rule.onRoot().captureToImage().asAndroidBitmap()
        // The rows that draw a near-full-width black horizontal line.
        val fullRows = ArrayList<String>()
        for (y in 0 until bitmap.height) {
            // Count black pixels along this row.
            var dark = 0
            for (x in 0 until bitmap.width) {
                val pixel = bitmap.getPixel(x, y)
                val red = android.graphics.Color.red(pixel)
                val green = android.graphics.Color.green(pixel)
                val blue = android.graphics.Color.blue(pixel)
                if (red < 80 && green < 80 && blue < 80) {
                    dark += 1
                }
            }
            if (dark >= bitmap.width - 8) {
                fullRows.add("y=$y dark=$dark")
            }
        }
        assertTrue(
            "three hairline rows should span the ${bitmap.width} dp page but found $fullRows",
            fullRows.size == 3,
        )
    }
}
