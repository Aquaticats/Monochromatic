// What: draws a generated row whose height follows its content while the content fills the row's height.
// Why: a listener must see the row and its word, not a crash when Compose asks the row for its size.
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the app's text defaults around the generated window.
// Why: generated screens draw inside the app's Material theme.
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.test.assertTextEquals`, `onNodeWithTag` and `createComposeRule` read drawn nodes.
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
// Why: the test draws the exact Kotlin the generator wrote from `preferred_height_row.slint`.
import dev.monochromatic.composeslints.screens.PreferredHeightRow
import dev.monochromatic.composeslints.screens.PreferredHeightRowState

// What: `GeneratedPreferredHeightTest` checks that a content-sized row draws when its content fills the row.
// Why: a binding cycle in the generated layout info overflows the stack before any pixel is drawn.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w300dp-h400dp-mdpi")
class GeneratedPreferredHeightTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the test reads the drawn bounds and text of the row and its word.
    @get:Rule
    val rule = createComposeRule()

    // What: `rowWhoseHeightFollowsItsContentDrawsTheWord` draws the generated fixture and reads its row and word.
    // Why: a listener meets the word and a row with positive height instead of a stack overflow.
    @Test
    fun rowWhoseHeightFollowsItsContentDrawsTheWord() {
        // Draw the generated window.
        rule.setContent {
            MaterialTheme {
                PreferredHeightRow(PreferredHeightRowState())
            }
        }
        // Wait for the first layout and draw pass to finish.
        rule.waitForIdle()
        // The word is drawn with the text the fixture wrote.
        rule.onNodeWithTag("word", useUnmergedTree = true).assertTextEquals("Lantern")
        // The row has a positive drawn height.
        val row = rule.onNodeWithTag("row", useUnmergedTree = true).fetchSemanticsNode()
        assertTrue("row height was ${row.boundsInRoot.height}", row.boundsInRoot.height > 0f)
    }
}
