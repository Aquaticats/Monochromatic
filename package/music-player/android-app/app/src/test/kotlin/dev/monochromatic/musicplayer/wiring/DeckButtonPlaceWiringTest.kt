//! Placement cases of messages shown over the generated window's player panel and round button.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FEEDBACK_EDGE_INSET
import dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SearchHost
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.SEARCH_FIELD_LABEL
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrashRecord
import dev.monochromatic.musicplayer.core.TrashRoute
import dev.monochromatic.musicplayer.core.trashUndoMessage
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Longer than any part of the motion. */
private const val SETTLE_MS: Long = 1_000

/** A phone held upright, wide enough for two panes when it is unfolded by its width. */
private const val TWO_PANES: String = "w891dp-h891dp-mdpi"

/** Half of a split screen on a phone. */
private const val SPLIT_SCREEN: String = "w411dp-h430dp-mdpi"

/** An invented navigation bar, in pixels. */
private const val BAR_PX: Int = 48

/** Spoken label of the top bar's Search button. */
private const val SEARCH_BUTTON_LABEL: String = "Search music"

/** Names enough to make the result list longer than its room. */
private const val MANY: Int = 60

/** Bounds of the placed message card in root pixels. */
private fun messageBounds(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule): Rect =
    rule.onNode(hasTestTag(FEEDBACK_MESSAGE_TAG), useUnmergedTree = true).fetchSemanticsNode().boundsInRoot

/** The placed panel with a real size, whichever place of the generated window drew it. */
private fun deckBounds(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule): Rect {
    val panels = rule.onAllNodes(hasOneTagOf(DECK_TAGS), useUnmergedTree = true).fetchSemanticsNodes()
        .filter { node -> node.layoutInfo.isPlaced && node.boundsInRoot.width > 0f && node.boundsInRoot.height > 0f }
    assertTrue("a player panel stands on the screen", panels.isNotEmpty())
    return panels.first().boundsInRoot
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = TWO_PANES)
class DeckButtonPlaceWiringTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    /** View the invented insets are dispatched to. */
    private lateinit var view: View

    /** The placed node saying [words], whichever frame drew it. */
    private fun placedSpeaking(words: String): SemanticsNodeInteraction {
        val all = rule.onAllNodes(hasContentDescription(words, substring = true), useUnmergedTree = true)
        val nodes = all.fetchSemanticsNodes()
        val index = nodes.indexOfFirst { node -> node.layoutInfo.isPlaced }
        assertTrue("a placed node says $words", index >= 0)
        return all[index]
    }

    /** Whether the round button stands on screen. */
    private fun roundButtonPlaced(): Boolean =
        rule.onAllNodes(hasContentDescription("Opens the playback controls"), useUnmergedTree = true)
            .fetchSemanticsNodes().any { node -> node.layoutInfo.isPlaced }

    /** Whether the opened deck stands on screen. */
    private fun deckOpened(): Boolean =
        rule.onAllNodes(hasContentDescription("Repeat track"), useUnmergedTree = true)
            .fetchSemanticsNodes().any { node -> node.layoutInfo.isPlaced }

    /** Opens the deck from the round button and waits out the travel. */
    private fun openDeck() {
        placedSpeaking("Opens the playback controls").performClick()
        rule.mainClock.advanceTimeBy(SETTLE_MS)
        rule.waitForIdle()
        assertTrue("the deck opened", deckOpened())
    }

    /** Waits out any closing travel and checks the button is back and the deck is gone. */
    private fun assertClosed() {
        rule.mainClock.advanceTimeBy(SETTLE_MS)
        rule.waitForIdle()
        assertTrue("the button is back", roundButtonPlaced())
        assertTrue("the deck is gone", !deckOpened())
    }

    private fun insets(bottomBarPx: Int, keyboardPx: Int, statusBarPx: Int = 0) {
        rule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                view,
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.statusBars(), Insets.of(0, statusBarPx, 0, 0))
                    .setInsets(WindowInsetsCompat.Type.navigationBars(), Insets.of(0, 0, 0, bottomBarPx))
                    .setInsets(WindowInsetsCompat.Type.ime(), Insets.of(0, 0, 0, keyboardPx))
                    .setVisible(WindowInsetsCompat.Type.ime(), keyboardPx > 0)
                    .build(),
            )
        }
        rule.mainClock.advanceTimeBy(SETTLE_MS)
        rule.waitForIdle()
    }

    /** Shows the real host with one Undo message, whose clock stands still so the message stays. */
    private fun showHostWithAMessage(): FeedbackHostState {
        val feedback = FeedbackHostState(clockMs = { 0L })
        val controller = PlayerController(ReportingAudioEngine())
        rule.setContent {
            view = LocalView.current
            MaterialTheme {
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        rule.runOnIdle {
            feedback.showFeedback(
                trashUndoMessage(
                    TrashRecord(
                        id = "invented-trash",
                        displayName = "Track 03.mp3",
                        route = TrashRoute.SAF_DELETE_WITH_COPY_BACK,
                        trackUri = "content://invented/alpha/3",
                        treeUri = null,
                        parentDocumentId = null,
                        mimeType = "audio/mpeg",
                        copyPath = null,
                        sizeBytes = 0L,
                    ),
                ),
            )
        }
        rule.waitForIdle()
        return feedback
    }

    @Test
    @Config(qualifiers = "w411dp-h240dp-mdpi")
    fun inOneColumnAMessageOverADeckThatTakesTheRestStaysUnderTheStatusBar() {
        showHostWithAMessage()
        insets(bottomBarPx = 0, keyboardPx = 0, statusBarPx = BAR_PX)
        openDeck()
        val message: Rect = messageBounds(rule)
        assertTrue("the message starts at ${message.top}", message.top >= BAR_PX)
    }

    @Test
    fun withTwoPanesTheMessageStandsInTheRightHalfWhetherTheDeckIsOpenOrNot() {
        showHostWithAMessage()
        val tall: Rect = messageBounds(rule)
        assertTrue("in the right half: $tall", tall.left >= rule.onRoot().fetchSemanticsNode().size.width / 2f)
    }

    @Test
    @Config(qualifiers = "w891dp-h411dp-mdpi")
    fun openingTheDeckLeavesTheMessageWhereItStandsAndDoesNotCoverIt() {
        showHostWithAMessage()
        val closed: Rect = messageBounds(rule)
        openDeck()
        val open: Rect = messageBounds(rule)
        assertEquals("the same place", closed, open)
        assertTrue("beside the deck, not over it", open.left >= deckBounds(rule).right)
        val window: Rect = rule.onRoot().fetchSemanticsNode().boundsInRoot
        assertEquals("at the bottom", window.bottom - FEEDBACK_EDGE_INSET.value, open.bottom, 1f)
    }

    @Test
    @Config(qualifiers = SPLIT_SCREEN)
    fun aPressOnAMessageClosesTheDeckAndTheMessageStands() {
        val feedback: FeedbackHostState = showHostWithAMessage()
        openDeck()
        val message: Rect = messageBounds(rule)
        assertTrue("the message stands above the open deck", message.bottom <= deckBounds(rule).top)
        rule.onNode(hasTestTag(FEEDBACK_MESSAGE_TAG), useUnmergedTree = true)
            .performTouchInput { down(Offset(2f, centerY)); up() }
        assertClosed()
        assertEquals("above the button", 1, feedback.queue.visible().size)
    }

    @Test
    fun theSearchResultsKeepNoRoomForTheButtonBesideThem() {
        /** Room the folder list beside the results would keep. */
        val clearance = 200
        /** Application context whose saved settings the host reads. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        /** Controller over a fake engine with a library of invented tracks. */
        val controller = PlayerController(ReportingAudioEngine())
        controller.searchHost = SearchHost()
        controller.openLibrary(
            (0 until MANY).map { index ->
                Track(
                    uri = "content://invented/alpha/$index",
                    displayPath = "Alpha/${titleOf(index)}.mp3",
                )
            },
        )
        try {
            rule.setContent {
                playerTheme {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
            rule.waitForIdle()
            rule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL, useUnmergedTree = true).performClick()
            rule.waitForIdle()
            rule.onNode(hasContentDescription(SEARCH_FIELD_LABEL) and hasSetTextAction())
                .performTextInput("track")
            rule.waitForIdle()
            rule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
                rule.onAllNodes(hasContentDescription(titleOf(0), substring = true))
                    .fetchSemanticsNodes().isNotEmpty()
            }
            repeat(20) {
                rule.onRoot().performTouchInput {
                    down(Offset(700f, 700f))
                    moveTo(Offset(700f, 100f))
                    up()
                }
            }
            rule.waitForIdle()
            /** Bounds of the last result row, below where the deck button would keep room. */
            val last: Rect = rule.onNodeWithContentDescription(titleOf(MANY - 1), substring = true)
                .fetchSemanticsNode().boundsInRoot
            assertTrue("the last result ends at ${last.bottom}", last.bottom > rule.onRoot()
                .fetchSemanticsNode().boundsInRoot.bottom - clearance)
        } finally {
            controller.searchHost?.close()
            controller.searchHost = null
        }
    }
}
