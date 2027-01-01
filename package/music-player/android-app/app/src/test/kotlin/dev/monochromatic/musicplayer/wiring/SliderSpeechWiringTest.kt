// Android accessibility-node checks for the two slider stops: what TalkBack is given, not only Compose semantics.

package dev.monochromatic.musicplayer.wiring

import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.swipeRight
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.transportDeck
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The deck's spoken name of the position slider. */
private const val TRACK_POSITION: String = "Track position"

/** Class name Android gives a progress slider. */
private const val SEEK_BAR_CLASS: String = "android.widget.SeekBar"

/** A three-minute song, in seconds. */
private const val THREE_MINUTE_SONG_SEC: Double = 180.0

/** A one-hour song, in seconds. */
private const val ONE_HOUR_SONG_SEC: Double = 3_600.0

/** The position one screen-reader step moves: Compose UI's progress action divides a zero-step range into twenty. */
private const val SCREEN_READER_STEPS_ACROSS_SONG: Double = 20.0

/** Start and length of a twelve-second song whose position is three seconds in. */
private const val SONG_SEC: Double = 12.0

private const val POSITION_SEC: Double = 3.0

/** Shift of a virtual-child id inside Android's packed child id. */
private const val VIRTUAL_CHILD_ID_SHIFT: Int = Long.SIZE_BITS - Int.SIZE_BITS

/** Hidden method that returns the packed child id of an Android accessibility node. */
private const val CHILD_ID_METHOD: String = "getChildId"

/** One node of Android's accessibility tree, with the virtual id it answers to. */
internal data class TalkBackNode(val id: Int, val info: AccessibilityNodeInfo)

/** Returns the nodes Android gives TalkBack, walked from the host view down through every child. */
internal fun talkBackNodes(view: View): List<TalkBackNode> {
    /** Accessibility provider of the Compose view. */
    val provider = view.accessibilityNodeProvider ?: error("the Compose view has no accessibility node provider")
    /** Nodes found so far. */
    val found: MutableList<TalkBackNode> = mutableListOf()
    /** Ids already visited, so a malformed cycle cannot repeat. */
    val seen: MutableSet<Int> = mutableSetOf()
    /** Ids still to visit; the host view uses Android's -1. */
    val pending: ArrayDeque<Int> = ArrayDeque(listOf(-1))
    while (pending.isNotEmpty()) {
        /** Virtual id of the next node. */
        val id: Int = pending.removeLast()
        if (!seen.add(id)) {
            continue
        }
        /** Node Android returns for [id], or null when it has none. */
        val info: AccessibilityNodeInfo = provider.createAccessibilityNodeInfo(id) ?: continue
        found += TalkBackNode(id, info)
        for (index in 0 until info.childCount) {
            /** Packed child id Android keeps for this child. */
            val packed: Long = info.javaClass
                .getMethod(CHILD_ID_METHOD, Integer.TYPE)
                .invoke(info, index) as Long
            pending.addLast((packed ushr VIRTUAL_CHILD_ID_SHIFT).toInt())
        }
    }
    return found
}

/** The progress-slider nodes TalkBack can stop at among [this] accessibility nodes. */
internal fun List<TalkBackNode>.seekBars(): List<TalkBackNode> =
    filter { node -> node.info.className?.toString() == SEEK_BAR_CLASS }

/** A deck snapshot of [durationSec] seconds with its playhead at [positionSec]. */
private fun song(
    durationSec: Double = SONG_SEC,
    positionSec: Double = POSITION_SEC,
    enabled: Boolean = true,
    playing: Boolean = true,
): TransportDeckModel = TransportDeckModel(
    title = "Title",
    subtitle = "1 of 2",
    positionSec = positionSec,
    durationSec = durationSec,
    playing = playing,
    mode = PlaybackMode.IN_ORDER,
    shuffleFolderLabel = "Folder",
    folderLabel = "Folder",
    enabled = enabled,
)

/** Deck actions that report each seek to [onSeek]. */
private fun recordingActions(onSeek: (Double) -> Unit): TransportDeckActions = TransportDeckActions(
    onSeek = onSeek,
    onPrevious = {},
    onTogglePlay = {},
    onNext = {},
    onSelectMode = {},
    onRevealFolder = {},
    onRevealPlaying = {},
)

/** Shows [model] in the app theme and returns the Compose view Android gives accessibility nodes for. */
private fun showDeck(
    rule: androidx.compose.ui.test.junit4.ComposeContentTestRule,
    model: () -> TransportDeckModel,
    onSeek: (Double) -> Unit,
): View {
    rule.setContent {
        playerTheme {
            transportDeck(
                model = model(),
                actions = recordingActions(onSeek),
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
    rule.waitForIdle()
    /** Root semantics node of the rendered screen. */
    val root = rule.onRoot().fetchSemanticsNode()
    return (root.root as ViewRootForTest).view
}

/** The wrapper test class for the position slider's Android accessibility nodes and input paths. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SliderSpeechWiringTest {
    /** Compose test rule that hosts each case's deck. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** TalkBack sees one slider stop, on the slider node itself, carrying its name and the deck's times. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePositionSliderIsOneStopWithItsNameAndTime() {
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck(composeTestRule, { song() }, { seconds -> sought += seconds })
        /** All nodes Android gives TalkBack. */
        val tree: List<TalkBackNode> = talkBackNodes(view)
        /** Progress-slider nodes in the tree. */
        val sliders: List<TalkBackNode> = tree.seekBars()
        assertEquals("the screen has one slider", 1, sliders.size)
        /** The position slider's Android node. */
        val slider: AccessibilityNodeInfo = sliders.single().info
        assertEquals(TRACK_POSITION, slider.contentDescription?.toString())
        assertEquals("0:03 of 0:12", slider.stateDescription?.toString())
        assertEquals("the slider node carries no child stop", 0, slider.childCount)
        assertEquals(
            "one node names the position slider",
            1,
            tree.count { node -> node.info.contentDescription?.toString() == TRACK_POSITION },
        )
        assertTrue(
            "the slider offers the screen reader its progress action",
            slider.actionList.any {
                it.id == AccessibilityNodeInfo.AccessibilityAction.ACTION_SET_PROGRESS.id
            },
        )
    }

    /** A switched-off position slider still reads as one stop with its name, time and disabled state. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aDisabledPositionSliderIsOneStopWithItsNameAndTime() {
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck(
            composeTestRule,
            { song(durationSec = 0.0, positionSec = 0.0, enabled = false, playing = false) },
            { seconds -> sought += seconds },
        )
        /** All nodes Android gives TalkBack. */
        val tree: List<TalkBackNode> = talkBackNodes(view)
        /** The position slider's Android node. */
        val slider: AccessibilityNodeInfo = tree.seekBars().single().info
        assertEquals(TRACK_POSITION, slider.contentDescription?.toString())
        assertEquals("0:00 of 0:00", slider.stateDescription?.toString())
        assertEquals("the switched-off slider has no child stop", 0, slider.childCount)
        assertFalse("the switched-off slider says disabled", slider.isEnabled)
        assertEquals(
            "one node names the position slider",
            1,
            tree.count { node -> node.info.contentDescription?.toString() == TRACK_POSITION },
        )
    }

    /** The screen reader's step moves the position by a useful part of both a three-minute and a one-hour song. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePositionSliderStepsThroughTheScreenReadersActionsInBothSongLengths() {
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Current deck snapshot, changed between the two song lengths. */
        val model = mutableStateOf(song(durationSec = THREE_MINUTE_SONG_SEC, positionSec = 0.0))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck(composeTestRule, { model.value }, { seconds -> sought += seconds })
        for (durationSec in listOf(THREE_MINUTE_SONG_SEC, ONE_HOUR_SONG_SEC)) {
            model.value = song(durationSec = durationSec, positionSec = 0.0)
            composeTestRule.waitForIdle()
            /** The slider's node at the start of the song. */
            val slider: TalkBackNode = talkBackNodes(view).seekBars().single()
            composeTestRule.runOnUiThread {
                assertTrue(
                    "the screen reader moves the position forward",
                    view.accessibilityNodeProvider.performAction(
                        slider.id,
                        AccessibilityNodeInfo.ACTION_SCROLL_FORWARD,
                        null,
                    ),
                )
            }
            composeTestRule.waitForIdle()
            /** Expected step across this song. */
            val expectedStep: Double = durationSec / SCREEN_READER_STEPS_ACROSS_SONG
            assertEquals("forward step in a $durationSec second song", expectedStep, sought.last(), 0.01)
            model.value = song(durationSec = durationSec, positionSec = durationSec)
            composeTestRule.waitForIdle()
            /** The slider's node at the end of the song. */
            val endSlider: TalkBackNode = talkBackNodes(view).seekBars().single()
            composeTestRule.runOnUiThread {
                assertTrue(
                    "the screen reader moves the position back",
                    view.accessibilityNodeProvider.performAction(
                        endSlider.id,
                        AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD,
                        null,
                    ),
                )
            }
            composeTestRule.waitForIdle()
            assertEquals(
                "backward step in a $durationSec second song",
                durationSec - expectedStep,
                sought.last(),
                0.01,
            )
        }
    }

    /** Keyboard keys and a finger still move the position slider. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePositionSliderKeepsItsKeyboardAndFingerMoves() {
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Deck snapshot whose playhead follows the last seek. */
        val model = mutableStateOf(song())
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck(
            composeTestRule,
            { model.value },
            { seconds ->
                sought += seconds
                model.value = model.value.copy(positionSec = seconds)
            },
        )
        /** The position slider found through what it says. */
        val slider = composeTestRule.onNodeWithContentDescription(TRACK_POSITION)
        slider.requestFocus()
        slider.assertIsFocused()
        slider.performKeyInput { pressKey(Key.DirectionRight) }
        composeTestRule.waitForIdle()
        assertTrue("the arrow key moved the position forward", sought.last() > POSITION_SEC)
        slider.performKeyInput { pressKey(Key.MoveHome) }
        composeTestRule.waitForIdle()
        assertEquals("Home went to the song's start", 0.0, sought.last(), 0.01)
        slider.performTouchInput { swipeRight() }
        composeTestRule.waitForIdle()
        assertTrue("a finger swipe moved the position", sought.last() > 0.0)
        assertEquals("the slider stays one node", 1, talkBackNodes(view).seekBars().size)
    }

    /** Without TalkBack's focus, a playing position slider follows the song and keeps its spoken name. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aPlayingPositionSliderKeepsItsSpokenNameWhileItsTimeAdvances() {
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Deck snapshot whose playhead advances between frames. */
        val model = mutableStateOf(song(positionSec = 1.0))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck(composeTestRule, { model.value }, { seconds -> sought += seconds })
        /** Slider node before the time advances. */
        val before: AccessibilityNodeInfo = talkBackNodes(view).seekBars().single().info
        assertEquals(TRACK_POSITION, before.contentDescription?.toString())
        assertEquals("0:01 of 0:12", before.stateDescription?.toString())
        model.value = song(positionSec = 2.0)
        composeTestRule.waitForIdle()
        /** Slider node after the time advances. */
        val after: AccessibilityNodeInfo = talkBackNodes(view).seekBars().single().info
        assertEquals("the name does not change with the playhead", TRACK_POSITION, after.contentDescription?.toString())
        assertEquals("0:02 of 0:12", after.stateDescription?.toString())
        /** Compose semantics of the slider, to check it is not a live region. */
        val semantics = composeTestRule.onNodeWithContentDescription(TRACK_POSITION).fetchSemanticsNode()
        assertFalse(
            "the slider is not a live region",
            semantics.config.contains(SemanticsProperties.LiveRegion),
        )
    }
}
