// What a screen reader is given for the rows of the song list when they are drawn by the shared row files.
// Why the list's own rows are gone: each row must still tell TalkBack where it stands in the list.

// What: `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why: the cases reach the track list pane of the app module.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.view.View
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import dev.monochromatic.musicplayer.trackListPane
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** TalkBack's view of the shared song rows. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
class SharedRowWiringTest {
    /** Compose test rule that hosts each case's pane in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Renders a page of four invented rows and returns the Compose view Android answers accessibility reads from. */
    private fun showPage(): View {
        composeTestRule.setContent {
            MaterialTheme {
                trackListPane(
                    entries = flatPage(count = 4),
                    onPlay = { },
                    onOpenMenu = null,
                    modifier = Modifier.fillMaxSize(),
                )
            }
        }
        composeTestRule.waitForIdle()
        /** Root Compose view of the rendered pane. */
        val root = composeTestRule.onRoot().fetchSemanticsNode()
        return (root.root as ViewRootForTest).view
    }

    /** Each track row tells TalkBack its place among the entries of the list. */
    @Test(timeout = CASE_LIMIT_MS)
    fun eachTrackRowTellsTalkBackItsPlaceInTheList() {
        /** Nodes Android gives TalkBack for the rendered page. */
        val nodes = talkBackNodes(showPage())
        for (position in 0 until 4) {
            /** Title of the invented track at [position]. */
            val title: String = titleOf(position)
            /** Accessibility nodes whose words name this row. */
            val named = nodes.filter { node ->
                node.info.text?.toString()?.contains(title) == true ||
                    node.info.contentDescription?.toString()?.contains(title) == true
            }
            assertEquals("one node names $title", 1, named.size)
            /** Place of the row in the list, as TalkBack reads it. */
            val place = named.single().info.collectionItemInfo
            assertEquals("place of $title", position, place?.rowIndex)
        }
    }
}
