// The Android accessibility nodes of the track list's current row: it says the song is the current track as its
// state, keeps the visible title and supporting line as descendants, and never says selected or checked.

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

/** Shift of a virtual-child id inside Android's packed child id. */
private const val VIRTUAL_CHILD_ID_SHIFT: Int = Long.SIZE_BITS - Int.SIZE_BITS

/** Hidden method that returns the packed child id of an Android accessibility node. */
private const val CHILD_ID_METHOD: String = "getChildId"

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
    "children=${node.info.childCount}"

/** Listing of every node Android gives TalkBack, for a failure message. */
private fun describeTree(tree: List<TalkBackNode>): String = tree.joinToString("\n  ", "\n  ") { describe(it) }

/** Virtual ids of the direct children of [info]. */
private fun childIds(info: AccessibilityNodeInfo): List<Int> =
    (0 until info.childCount).map { index ->
        val packed: Long = info.javaClass
            .getMethod(CHILD_ID_METHOD, Integer.TYPE)
            .invoke(info, index) as Long
        (packed ushr VIRTUAL_CHILD_ID_SHIFT).toInt()
    }

/** Visible text of [root] and every node Android gives TalkBack below it. */
private fun subtreeTexts(tree: List<TalkBackNode>, root: TalkBackNode): List<String> {
    val byId: Map<Int, TalkBackNode> = tree.associateBy { node -> node.id }
    val texts: MutableList<String> = mutableListOf()
    val pending: ArrayDeque<Int> = ArrayDeque(listOf(root.id))
    val seen: MutableSet<Int> = mutableSetOf()
    while (pending.isNotEmpty()) {
        val id: Int = pending.removeLast()
        if (!seen.add(id)) {
            continue
        }
        val node: TalkBackNode = byId[id] ?: continue
        node.info.text?.toString()?.let { text -> if (text.isNotEmpty()) texts += text }
        node.info.contentDescription?.toString()?.let { text -> if (text.isNotEmpty()) texts += text }
        pending.addAll(childIds(node.info))
    }
    return texts
}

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

    /** The current row says `Current track` as its state and keeps its title and supporting line as descendants. */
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
        val current: TalkBackNode = currentNodes.single()
        assertFalse(
            "the current row is not reported selected or checkable" + describe(current),
            current.info.isSelected || current.info.isCheckable,
        )
        assertNull("the row is not one hand-composed description" + describe(current), current.info.contentDescription)
        val texts: List<String> = subtreeTexts(tree, current)
        assertTrue("the current row keeps its title: $texts", texts.contains(titleOf(1)))
        assertTrue("the current row keeps its supporting line: $texts", texts.contains(SUPPORTING_LINE))
        assertTrue(
            "no other row says a state" + describeTree(tree),
            tree.none { node ->
                node.id != current.id &&
                    node.info.stateDescription != null &&
                    subtreeTexts(tree, node).any { text -> text == titleOf(0) || text == titleOf(2) }
            },
        )
        assertTrue(
            "no row is reported selected or checkable" + describeTree(tree),
            tree.none { node -> node.info.isSelected || node.info.isCheckable },
        )
    }

    /** While the current song is being opened, its row still says `Opening`. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theCurrentRowBeingOpenedStillSaysOpening() {
        val entries = listOf(speechRow(0), speechRow(1), speechRow(2))
        val tree = talkBackNodes(show(entries, playingIndex = libraryIndexOf(1), openingIndex = libraryIndexOf(1)))
        val openingNodes = tree.filter { node -> node.info.stateDescription?.toString() == OPENING_STATE }
        assertEquals(
            "one Android node says $OPENING_STATE" + describeTree(tree),
            1,
            openingNodes.size,
        )
        val opening: TalkBackNode = openingNodes.single()
        val texts: List<String> = subtreeTexts(tree, opening)
        assertTrue(
            "the opening row still carries its title: $texts" + describeTree(tree),
            texts.contains(titleOf(1)),
        )
    }
}
