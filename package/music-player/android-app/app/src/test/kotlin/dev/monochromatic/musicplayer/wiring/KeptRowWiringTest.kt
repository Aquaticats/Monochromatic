// The list keeps the looked-at row at its height when a longer list takes the shown one's place.

// What:     `package dev.monochromatic.musicplayer.wiring` holds the tests that draw real panes.
// Why:      they share the fixtures there.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import dev.monochromatic.musicplayer.KeptInView
import dev.monochromatic.musicplayer.LocalKeptInView
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.trackListPane
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Draws the real pane on a partial list and then on the whole one. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w400dp-h800dp-mdpi")
class KeptRowWiringTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Top of the row titled [title] on screen. */
    private fun topOf(title: String): Float =
        composeTestRule.onNodeWithText(title).fetchSemanticsNode().positionInRoot.y

    @Test(timeout = 60_000L)
    fun theLookedAtRowStaysAtItsHeightWhenRowsArriveBeforeIt() {
        /** The walk's rows: the second half of the library, numbered as the walk's own list numbers them. */
        val partial: List<TrackListEntry> = (0 until 300).map { position -> numbered(index = position, track = 300 + position) }
        /** The kept list: every row, so each of the walk's rows stands 300 places further down. */
        val whole: List<TrackListEntry> = (0 until 600).map { position -> numbered(index = position, track = position) }
        val entries: MutableState<List<TrackListEntry>> = mutableStateOf(partial)
        val kept: MutableState<KeptInView?> = mutableStateOf(null)
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalKeptInView provides kept.value) {
                    trackListPane(entries = entries.value, onPlay = { }, onOpenMenu = null, modifier = Modifier.fillMaxSize())
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Track number of the first row on screen. */
        val looked = 300
        /** Where it stands before. */
        val before: Float = topOf(titleOf(looked))
        composeTestRule.runOnIdle {
            entries.value = whole
            kept.value = KeptInView(row = looked, turn = 1)
        }
        composeTestRule.waitForIdle()
        assertEquals(1, composeTestRule.onAllNodes(hasText(titleOf(looked))).fetchSemanticsNodes().size)
        assertEquals(before, topOf(titleOf(looked)))
    }

    /** A row whose library index is [index] and whose title is that of [track]. */
    private fun numbered(index: Int, track: Int): TrackListEntry {
        /** The invented row of the track. */
        val entry: TrackListEntry.RowEntry = trackEntry(track) as TrackListEntry.RowEntry
        return TrackListEntry.RowEntry(entry.row.copy(indexInLibrary = index))
    }
}
