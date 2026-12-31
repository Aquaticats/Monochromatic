// Wiring cases of the row that says a song cannot be played (D122): a walk past a damaged song shows the words in
// its second line, as on the desktop, and TalkBack hears them with the row.

package dev.monochromatic.musicplayer.wiring

import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.AnalysisFailures
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.trackUriAt
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Words a row says in its second line when its song cannot be played, copied from the desktop's D122 wording. */
private const val UNPLAYABLE_LINE: String = "Can't be played"

/** Template of the track rows that shows the file extension on every playable row. */
private const val EXTENSION_TEMPLATE: String = "\$mi(ext)\$"

/** Shift of a virtual-child id inside Android's packed child id. */
private const val VIRTUAL_CHILD_ID_SHIFT: Int = Long.SIZE_BITS - Int.SIZE_BITS

/** Hidden method that returns the packed child id of an Android accessibility node. */
private const val CHILD_ID_METHOD: String = "getChildId"

/** One accessibility node of the running composition, with its virtual id. */
private data class NodeUnderTest(val id: Int, val info: AccessibilityNodeInfo)

/** Returns the accessibility nodes Android gives TalkBack under [view]. */
private fun nodesOf(view: View): List<NodeUnderTest> {
    val provider = view.accessibilityNodeProvider ?: error("the Compose view has no accessibility node provider")
    val found: MutableList<NodeUnderTest> = mutableListOf()
    val seen: MutableSet<Int> = mutableSetOf()
    val pending: ArrayDeque<Int> = ArrayDeque(listOf(-1))
    while (pending.isNotEmpty()) {
        val id: Int = pending.removeLast()
        if (!seen.add(id)) {
            continue
        }
        val info: AccessibilityNodeInfo = provider.createAccessibilityNodeInfo(id) ?: continue
        found += NodeUnderTest(id, info)
        for (index in 0 until info.childCount) {
            val packed: Long = info.javaClass
                .getMethod(CHILD_ID_METHOD, Integer.TYPE)
                .invoke(info, index) as Long
            pending.addLast((packed ushr VIRTUAL_CHILD_ID_SHIFT).toInt())
        }
    }
    return found
}

/** Visible text of [root] and every accessibility node below it. */
private fun textsUnder(tree: List<NodeUnderTest>, root: NodeUnderTest): List<String> {
    val byId: Map<Int, NodeUnderTest> = tree.associateBy { node -> node.id }
    val texts: MutableList<String> = mutableListOf()
    val pending: ArrayDeque<Int> = ArrayDeque(listOf(root.id))
    val seen: MutableSet<Int> = mutableSetOf()
    while (pending.isNotEmpty()) {
        val id: Int = pending.removeLast()
        if (!seen.add(id)) {
            continue
        }
        val node: NodeUnderTest = byId[id] ?: continue
        node.info.text?.toString()?.let { text -> if (text.isNotEmpty()) texts += text }
        node.info.contentDescription?.toString()?.let { text -> if (text.isNotEmpty()) texts += text }
        for (index in 0 until node.info.childCount) {
            val packed: Long = node.info.javaClass
                .getMethod(CHILD_ID_METHOD, Integer.TYPE)
                .invoke(node.info, index) as Long
            pending.addLast((packed ushr VIRTUAL_CHILD_ID_SHIFT).toInt())
        }
    }
    return texts
}

/** Renders the real host and reads what the track rows show and what TalkBack receives. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
class UnplayableRowWiringTest {
    /** Compose test rule that hosts the player host in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Engine double that fails the loads of the URIs in its unreadable set. */
    private val engine = ReportingAudioEngine()

    /** Controller under test, over [engine]. */
    private val controller = PlayerController(engine)

    /** Saves the extension template and clears sweep state earlier cases may have left. */
    @Before
    fun resetProcessState() {
        SessionStore.saveTemplate(ApplicationProvider.getApplicationContext(), TemplateKind.TRACK_ROWS, EXTENSION_TEMPLATE)
        SessionStore.saveAutoPlayOnSelect(ApplicationProvider.getApplicationContext(), enabled = false)
        SweepProgress.reset()
    }

    /** Runs [change] on the UI thread and waits for the frames it causes. */
    private fun change(change: () -> Unit) {
        composeTestRule.runOnIdle(change)
        composeTestRule.waitForIdle()
    }

    /** Count of nodes whose text list holds exactly [text]. */
    private fun countNodesWithText(text: String): Int =
        composeTestRule.onAllNodes(hasText(text)).fetchSemanticsNodes().size

    /** Shows the real host over [controller]. */
    private fun showHost() {
        composeTestRule.setContent {
            MaterialTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
    }

    /** The Compose view the accessibility tree is read from. */
    private fun rootView(): View {
        val root = composeTestRule.onRoot().fetchSemanticsNode()
        return (root.root as ViewRootForTest).view
    }

    /** A natural end onto a damaged song marks its row `Can't be played`, and TalkBack hears it with the title. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aWalkPastADamagedSongMarksItsRowAndTalkBackHearsIt() {
        controller.openLibrary(alpha(count = 4))
        engine.unreadable += controller.trackUriAt(1)
        controller.playIndex(0)
        showHost()
        change { controller.handleNaturalEnd() }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            countNodesWithText(UNPLAYABLE_LINE) == 1
        }
        composeTestRule.onAllNodes(
            hasText(titleOf(1)) and hasText(UNPLAYABLE_LINE) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG)),
        ).assertCountEquals(1)
        assertEquals("only the damaged row loses its old line", 3, countNodesWithText("mp3"))
        val tree = nodesOf(rootView())
        val rowWithMark = tree.filter { node -> node.info.isClickable && textsUnder(tree, node).contains(titleOf(1)) }
        assertEquals("one clickable row carries the damaged title", 1, rowWithMark.size)
        assertTrue(
            "the mark reaches TalkBack with the row's title: ${textsUnder(tree, rowWithMark.single())}",
            textsUnder(tree, rowWithMark.single()).contains(UNPLAYABLE_LINE),
        )
    }

    /** A measurement that now carries a peak clears the mark, as a successful measurement does on desktop. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSuccessfulMeasurementClearsTheRowMark() {
        controller.openLibrary(alpha(count = 4))
        engine.unreadable += controller.trackUriAt(1)
        controller.playIndex(0)
        showHost()
        change { controller.handleNaturalEnd() }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            countNodesWithText(UNPLAYABLE_LINE) == 1
        }
        change {
            controller.mergeMeasures(
                mapOf(
                    controller.trackUriAt(1) to
                        TrackMeasure(durationSec = 12.0, peakDbtp = -1.5, peakExact = true),
                ),
            )
        }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { countNodesWithText(UNPLAYABLE_LINE) == 0 }
        assertEquals("every row shows its own line again", 4, countNodesWithText("mp3"))
    }

    /** A tapped song that cannot be played keeps its in-app answer and also marks its row. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTappedDamagedSongMarksItsRow() {
        controller.openLibrary(alpha(count = 4))
        engine.unreadable += controller.trackUriAt(1)
        showHost()
        change { controller.activateRow(1, autoPlayOnSelect = false) }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            countNodesWithText(UNPLAYABLE_LINE) == 1
        }
        composeTestRule.onAllNodes(
            hasText(titleOf(1)) and hasText(UNPLAYABLE_LINE) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG)),
        ).assertCountEquals(1)
    }

    /** A file whose analysis failed marks its row, and a measurement with a peak clears that mark too. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anAnalysisFailureMarksItsRowUntilAMeasurementHasAPeak() {
        controller.openLibrary(alpha(count = 4))
        showHost()
        val damagedUri: String = controller.trackUriAt(1)
        change { AnalysisFailures.rememberFailedUris(listOf(damagedUri)) }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            countNodesWithText(UNPLAYABLE_LINE) == 1
        }
        composeTestRule.onAllNodes(
            hasText(titleOf(1)) and hasText(UNPLAYABLE_LINE) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG)),
        ).assertCountEquals(1)
        change {
            controller.mergeMeasures(
                mapOf(damagedUri to TrackMeasure(durationSec = 12.0, peakDbtp = -1.5, peakExact = true)),
            )
        }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { countNodesWithText(UNPLAYABLE_LINE) == 0 }
    }

    /** Another whole library forgets the old marks, as a newly opened list does on desktop. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aNewLibraryForgetsTheRowMark() {
        controller.openLibrary(alpha(count = 4))
        engine.unreadable += controller.trackUriAt(1)
        controller.playIndex(0)
        showHost()
        change { controller.handleNaturalEnd() }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            countNodesWithText(UNPLAYABLE_LINE) == 1
        }
        change { controller.openLibrary(alpha(count = 4)) }
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { countNodesWithText(UNPLAYABLE_LINE) == 0 }
        assertEquals("every row shows its own line in the new list", 4, countNodesWithText("mp3"))
    }
}
