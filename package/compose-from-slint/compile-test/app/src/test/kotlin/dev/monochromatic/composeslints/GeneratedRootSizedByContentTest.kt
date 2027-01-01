// What: `GeneratedRootSizedByContentTest` checks a generated component root sizes from its content in a lazy list.
// Why: a root given no size of its own must not lock its child to zero height before its first measure.
package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.layout.fillMaxWidth` and `requiredSize` place the generated root in a window.
// Why: the lazy list leaves the item's height unbounded, as the song list does for each row.
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.foundation.lazy.LazyColumn` measures each item with an unbounded height.
// Why: an unbounded parent is where a root reading its own assigned height must still size from its content.
import androidx.compose.foundation.lazy.LazyColumn
// What: `androidx.compose.material3.MaterialTheme` supplies the app's text defaults around the generated component.
// Why: the generated row draws inside the app's Material theme.
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.Modifier` and `dp` configure the test list's size and the row's width.
// Why: the root must fill the list's width while the list leaves its height to the content.
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
// What: `androidx.compose.ui.test` draws the generated row and reads its drawn bounds.
// Why: the check reads what a listener meets, a row and a word that occupy room on screen.
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
// What: `org.junit.Assert.assertTrue` checks the drawn boxes have positive height and width.
// Why: a collapsed root leaves no room for its word.
import org.junit.Assert.assertTrue
// What: `org.junit.Rule` and `org.junit.Test` run the check under JUnit.
// Why: Robolectric draws the generated component on the host JVM.
import org.junit.Rule
import org.junit.Test
// What: `org.junit.runner.RunWith`, `RobolectricTestRunner`, `Config` and `GraphicsMode` supply Android and native graphics.
// Why: the generated component is compiled Compose UI and needs the Android runtime and a font renderer on the host.
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
// What: `dev.monochromatic.composeslints.screens.*` imports the generated component and its state.
// Why: the test draws the exact Kotlin the generator wrote from `root_sized_by_content.slint`.
import dev.monochromatic.composeslints.screens.RootSizedByContent
import dev.monochromatic.composeslints.screens.RootSizedByContentState

// What: `GeneratedRootSizedByContentTest` checks a component root whose content fills its size inside a lazy list.
// Why: the root's first measure must follow its content instead of starting at zero height.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w300dp-h400dp-mdpi")
class GeneratedRootSizedByContentTest {
    // What: `rule` hosts the generated component in an empty Compose activity.
    // Why: the test reads the drawn bounds of the generated boxes and their word.
    @get:Rule
    val rule = createComposeRule()

    // What: `aRootInALazyListSizesFromItsContent` draws the component as a lazy-list item and reads its boxes.
    // Why: before the root's assigned size started unset, its child was required to zero height and the row vanished.
    @Test
    fun aRootInALazyListSizesFromItsContent() {
        // Draw the generated component as the only item of a lazy list.
        rule.setContent {
            MaterialTheme {
                LazyColumn(modifier = Modifier.requiredSize(300.dp, 400.dp)) {
                    item {
                        RootSizedByContent(RootSizedByContentState(), modifier = Modifier.fillMaxWidth())
                    }
                }
            }
        }
        // Wait for the first layout and draw pass to finish.
        rule.waitForIdle()
        // The content box's drawn bounds.
        val content = rule.onNodeWithTag("content", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        // The word's drawn bounds.
        val word = rule.onNodeWithContentDescription("Sized word").fetchSemanticsNode().boundsInRoot
        // The content box has room for the word inside it.
        assertTrue("content height was ${content.height}, expected more than zero", content.height > 0f)
        // The content box spans the list's width.
        assertTrue("content width was ${content.width}, expected more than zero", content.width > 0f)
        // The word is drawn with a positive height.
        assertTrue("word height was ${word.height}, expected more than zero", word.height > 0f)
    }
}
