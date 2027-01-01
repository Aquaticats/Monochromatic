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
import org.junit.Assert.assertTrue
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

    /** Returns the words of [root] and every node below it among [nodes]. */
    private fun wordsUnder(nodes: List<TalkBackNode>, root: TalkBackNode): List<String> {
        /** Nodes by their virtual id. */
        val byId: Map<Int, TalkBackNode> = nodes.associateBy { node -> node.id }
        /** Words found so far. */
        val words: MutableList<String> = mutableListOf()
        /** Ids still to visit. */
        val pending: ArrayDeque<Int> = ArrayDeque(listOf(root.id))
        /** Ids already visited. */
        val seen: MutableSet<Int> = mutableSetOf()
        while (pending.isNotEmpty()) {
            /** Virtual id of the next node. */
            val id: Int = pending.removeLast()
            if (!seen.add(id)) continue
            /** Node at this id, or absent when it left. */
            val node: TalkBackNode = byId[id] ?: continue
            node.info.text?.toString()?.let { text -> if (text.isNotEmpty()) words += text }
            node.info.contentDescription?.toString()?.let { text -> if (text.isNotEmpty()) words += text }
            for (index in 0 until node.info.childCount) {
                /** Packed child id Android keeps for this child. */
                val packed: Long = node.info.javaClass
                    .getMethod("getChildId", Integer.TYPE)
                    .invoke(node.info, index) as Long
                pending.addLast((packed ushr Int.SIZE_BITS).toInt())
            }
        }
        return words
    }

    /** Each track row tells TalkBack its place among the entries of the list. */
    @Test(timeout = CASE_LIMIT_MS)
    fun eachTrackRowTellsTalkBackItsPlaceInTheList() {
        /** Nodes Android gives TalkBack for the rendered page. */
        val nodes = talkBackNodes(showPage())
        /** Nodes carrying a list place, one per track row. */
        val placed = nodes.filter { node -> node.info.collectionItemInfo != null }
        assertEquals("one placed node per row", 4, placed.size)
        for (position in 0 until 4) {
            /** Placed node of the row at [position]. */
            val row = placed.single { node -> node.info.collectionItemInfo.rowIndex == position }
            /** Title of the invented track at [position]. */
            val title: String = titleOf(position)
            assertTrue(
                "row $position carries $title: ${wordsUnder(nodes, row)}",
                wordsUnder(nodes, row).any { word -> word.contains(title) },
            )
        }
    }
}
