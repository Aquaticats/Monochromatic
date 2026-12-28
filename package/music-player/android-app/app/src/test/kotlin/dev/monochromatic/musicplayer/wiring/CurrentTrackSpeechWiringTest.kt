// The Android accessibility nodes of the track list's current row: it says the song is the current track as its
// state, keeps the visible title and supporting line, and never says selected or checked.

package dev.monochromatic.musicplayer.wiring

import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import dev.monochromatic.musicplayer.HostKeyLocalReveal
import dev.monochromatic.musicplayer.HostKeyLocalRevealFolder
import dev.monochromatic.musicplayer.LocalOpeningIndex
import dev.monochromatic.musicplayer.LocalPlayingIndex
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackRowModel
import dev.monochromatic.musicplayer.trackListPane
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The state TalkBack reads for the current song's row (D40). */
private const val CURRENT_TRACK_STATE: String = "Current track"

/** The words a row says while its song is being opened. */
private const val OPENING_STATE: String = "Opening"

/** The supporting line shown under the invented track's title. */
private const val SUPPORTING_LINE: String = "0:06 −18.0 dBTP"

/** One row of the invented page, with a title and an optional supporting line. */
private fun speechRow(track: Int, supportingLine: String? = SUPPORTING_LINE): TrackListEntry =
    TrackListEntry.RowEntry(
        TrackRowModel(
            indexInLibrary = libraryIndexOf(track),
            title = titleOf(track),
            supportingLine = supportingLine,
            isCurrent = false,
        ),
    )

/** Detailed listing of one Android accessibility node for a failure message. */
private fun describe(node: TalkBackNode): String = "id=${node.id} " +
    "state=${node.info.stateDescription} text=${node.info.text} description=${node.info.contentDescription} " +
    "class=${node.info.className} selected=${node.info.isSelected} checkable=${node.info.isCheckable} " +
    "checked=${node.info.isChecked} children=${node.info.childCount}"

/** Listing of every node Android gives TalkBack, for a failure message. */
private fun describeTree(tree: List<TalkBackNode>): String = tree.joinToString("\n  ", "\n  ") { describe(it) }

/** The Android node whose visible text holds [text], or null when no row carries it. */
private fun List<TalkBackNode>.rowSaying(text: String): AccessibilityNodeInfo? =
    firstOrNull { node -> node.info.text?.toString()?.contains(text) == true }?.info

/** Android accessibility-node cases of the track list's current row and opening row. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w400dp-h800dp-mdpi")
class CurrentTrackSpeechWiringTest {
    /** Compose test rule that hosts each case's pane in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Shows [entries] with [playingIndex] current and [openingIndex] being opened, and returns the Compose view. */
    private fun show(
        entries: List<TrackListEntry>,
        playingIndex: Int? = libraryIndexOf(1),
        openingIndex: Int? = null,
    ): View {
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalPlayingIndex provides playingIndex,
                    LocalOpeningIndex provides openingIndex,
                    HostKeyLocalReveal provides 0,
                    HostKeyLocalRevealFolder provides 0,
                ) {
                    trackListPane(
                        entries = entries,
                        onPlay = { },
                        onOpenMenu = null,
                        modifier = Modifier.fillMaxSize(),
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        val root = composeTestRule.onRoot().fetchSemanticsNode()
        return (root.root as ViewRootForTest).view
    }

    /** The current row says `Current track` as its state and keeps its title and supporting line. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theCurrentRowSaysItIsTheCurrentTrackAndKeepsItsVisibleText() {
        val entries = listOf(speechRow(0), speechRow(1), speechRow(2))
        val tree = talkBackNodes(show(entries))
        val currentNodes = tree.filter { node -> node.info.stateDescription?.toString() == CURRENT_TRACK_STATE }
        assertEquals(
            "one Android node says $CURRENT_TRACK_STATE" + describeTree(tree),
            1,
            currentNodes.size,
        )
        val current: AccessibilityNodeInfo = currentNodes.single().info
        assertFalse(
            "the current row is not reported selected or checked" + describe(currentNodes.single()),
            current.isSelected || current.isChecked || current.isCheckable,
        )
        assertNull(
            "the row is not one hand-composed description" + describe(currentNodes.single()),
            current.contentDescription,
        )
        val text: String = current.text?.toString().orEmpty()
        assertTrue("the current row keeps its title: $text", text.contains(titleOf(1)))
        assertTrue("the current row keeps its supporting line: $text", text.contains(SUPPORTING_LINE))
        assertTrue(
            "the other rows say no current state" + describeTree(tree),
            tree.none { node ->
                val rowText = node.info.text?.toString().orEmpty()
                (rowText.contains(titleOf(0)) || rowText.contains(titleOf(2))) &&
                    node.info.stateDescription != null
            },
        )
        assertTrue(
            "no row is reported selected or checked" + describeTree(tree),
            tree.none { node -> node.info.isSelected || node.info.isChecked || node.info.isCheckable },
        )
    }

    /** While the current song is being opened, its row still says `Opening`. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theCurrentRowBeingOpenedStillSaysOpening() {
        val entries = listOf(speechRow(0), speechRow(1), speechRow(2))
        val tree = talkBackNodes(show(entries, playingIndex = libraryIndexOf(1), openingIndex = libraryIndexOf(1)))
        val opening: AccessibilityNodeInfo = tree.rowSaying(titleOf(1))
            ?: error("the current row is present" + describeTree(tree))
        assertEquals(
            "the opening row still says it is opening" + describeTree(tree),
            OPENING_STATE,
            opening.stateDescription?.toString(),
        )
    }
}
