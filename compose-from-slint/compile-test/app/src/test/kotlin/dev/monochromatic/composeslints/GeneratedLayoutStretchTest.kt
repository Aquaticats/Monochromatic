// What: `GeneratedLayoutStretchTest` checks a layout whose stretch asks its own preferred width draws.
// Why: a binding cycle in the generated layout info overflows the stack before any pixel is drawn.
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the app's text defaults around the generated window.
// Why: generated screens draw inside the app's Material theme.
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.test` draws the generated window and reads its drawn nodes.
// Why: the check reads what a listener meets, the drawn word and the row's bounds, not a function behind it.
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
// What: `org.junit.Assert.assertTrue` checks the row has a drawn height.
// Why: the row must occupy room on screen, not collapse to zero.
import org.junit.Assert.assertTrue
// What: `org.junit.Rule` and `org.junit.Test` run the check under JUnit.
// Why: Robolectric draws the generated window on the host JVM.
import org.junit.Rule
import org.junit.Test
// What: `org.junit.runner.RunWith`, `RobolectricTestRunner`, `Config` and `GraphicsMode` supply Android and native graphics.
// Why: the generated screen is compiled Compose UI and needs the Android runtime on the host.
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
// What: `dev.monochromatic.composeslints.screens.*` imports the generated window and its state.
// Why: the test draws the exact Kotlin the generator wrote from `layout_stretch_from_preferred.slint`.
import dev.monochromatic.composeslints.screens.StretchFromPreferred
import dev.monochromatic.composeslints.screens.StretchFromPreferredState

// What: `GeneratedLayoutStretchTest` checks that a stretch binding reading its own preferred width draws.
// Why: a binding cycle in the generated layout info overflows the stack before any pixel is drawn.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w300dp-h400dp-mdpi")
class GeneratedLayoutStretchTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the test reads the drawn bounds and text of the row and its word.
    @get:Rule
    val rule = createComposeRule()

    // What: `aStretchThatAsksItsOwnPreferredWidthDraws` draws the fixture and reads its row and word.
    // Why: a listener meets the word and a row with positive height instead of a stack overflow.
    @Test
    fun aStretchThatAsksItsOwnPreferredWidthDraws() {
        // Draw the generated window.
        rule.setContent {
            MaterialTheme {
                StretchFromPreferred(StretchFromPreferredState())
            }
        }
        // Wait for the first layout and draw pass to finish.
        rule.waitForIdle()
        // The word is drawn with the text the fixture wrote.
        rule.onNodeWithTag("label", useUnmergedTree = true).assertTextEquals("Lantern Harbour")
        // The row has a positive drawn height.
        val row = rule.onNodeWithTag("row", useUnmergedTree = true).fetchSemanticsNode()
        assertTrue("row height was ${row.boundsInRoot.height}", row.boundsInRoot.height > 0f)
    }
}
