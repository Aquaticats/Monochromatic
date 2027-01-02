// Android accessibility-node checks for the two slider stops: what TalkBack is given, not only Compose semantics.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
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
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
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
    filter { node -> node.info.className?.toString() == SEEK_BAR_CLASS && node.info.isVisibleToUser }

/** One shown player window and the controller driving its panel. */
private class ShownDeck(
    /** Test rule hosting the window. */
    val rule: androidx.compose.ui.test.junit4.ComposeContentTestRule,
    /** Controller whose song the panel names and seeks. */
    val controller: PlayerController,
    /** Engine that reports the song's place and length. */
    val engine: ReportingAudioEngine,
    /** Compose view Android answers accessibility requests from. */
    val view: View,
) {
    /** Moves the playhead to [seconds] and waits for the window's progress poll. */
    fun advancePosition(seconds: Double) {
        rule.runOnIdle { engine.positionSecValue = seconds }
        rule.mainClock.advanceTimeBy(250L)
        rule.waitForIdle()
    }

    /** Changes the song's length to [seconds] and waits for the window's progress poll. */
    fun setDuration(seconds: Double) {
        rule.runOnIdle { engine.durationSecValue = seconds }
        rule.mainClock.advanceTimeBy(250L)
        rule.waitForIdle()
    }
}

/** Shows the real player host over a song of [durationSec] seconds at [positionSec], or over no library while disabled. */
private fun showDeck(
    rule: androidx.compose.ui.test.junit4.ComposeContentTestRule,
    durationSec: Double = SONG_SEC,
    positionSec: Double = POSITION_SEC,
    enabled: Boolean = true,
    playing: Boolean = true,
): ShownDeck {
    /** Engine double that reports the set place and length. */
    val engine = ReportingAudioEngine()
    /** Controller over that engine. */
    val controller = PlayerController(engine)
    if (enabled) {
        controller.openLibrary(
            listOf(
                Track(uri = "content://invented/slider/title", displayPath = "Folder/Title.mp3"),
                Track(uri = "content://invented/slider/other", displayPath = "Folder/Other.mp3"),
            ),
        )
        if (playing) controller.playIndex(0) else controller.selectIndex(0)
    }
    engine.durationSecValue = durationSec
    engine.positionSecValue = positionSec
    rule.setContent {
        playerTheme {
            Box(modifier = Modifier.requiredSize(width = 411.dp, height = 891.dp)) {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                )
            }
        }
    }
    rule.waitForIdle()
    /** Root semantics node of the rendered window. */
    val root = rule.onRoot().fetchSemanticsNode()
    /** Compose view Android answers accessibility requests from. */
    val view = (root.root as ViewRootForTest).view
    return ShownDeck(rule = rule, controller = controller, engine = engine, view = view)
}

/** The wrapper test class for the position slider's Android accessibility nodes and input paths. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SliderSpeechWiringTest {
    /** Compose test rule that hosts each case's window. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Puts the process's saved settings into the shape every case expects. */
    @Before
    fun resetProcessState() {
        /** Application context whose saved template the host reads. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** TalkBack sees one slider stop, on the slider node itself, carrying its name and the deck's times. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePositionSliderIsOneStopWithItsNameAndTime() {
        /** The shown window and its controller. */
        val shown: ShownDeck = showDeck(composeTestRule)
        /** All nodes Android gives TalkBack. */
        val tree: List<TalkBackNode> = talkBackNodes(shown.view)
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
        /** The shown window and its controller. */
        val shown: ShownDeck = showDeck(
            rule = composeTestRule,
            durationSec = 0.0,
            positionSec = 0.0,
            enabled = false,
            playing = false,
        )
        /** All nodes Android gives TalkBack. */
        val tree: List<TalkBackNode> = talkBackNodes(shown.view)
        /** The position slider's Android node. */
        val slider: AccessibilityNodeInfo = tree.seekBars().single().info
        assertEquals(TRACK_POSITION, slider.contentDescription?.toString())
        assertEquals("0:00", slider.stateDescription?.toString())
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
        /** The shown window and its controller. */
        val shown: ShownDeck = showDeck(composeTestRule, durationSec = THREE_MINUTE_SONG_SEC, positionSec = 0.0)
        for (durationSec in listOf(THREE_MINUTE_SONG_SEC, ONE_HOUR_SONG_SEC)) {
            shown.setDuration(durationSec)
            shown.advancePosition(0.0)
            shown.engine.seeks.clear()
            /** The slider's node at the start of the song. */
            val slider: TalkBackNode = talkBackNodes(shown.view).seekBars().single()
            composeTestRule.runOnUiThread {
                assertTrue(
                    "the screen reader moves the position forward",
                    shown.view.accessibilityNodeProvider.performAction(
                        slider.id,
                        AccessibilityNodeInfo.ACTION_SCROLL_FORWARD,
                        null,
                    ),
                )
            }
            composeTestRule.waitForIdle()
            /** Expected step across this song. */
            val expectedStep: Double = durationSec / SCREEN_READER_STEPS_ACROSS_SONG
            assertEquals("forward step in a $durationSec second song", expectedStep, shown.engine.seeks.last(), 0.01)
            shown.advancePosition(durationSec)
            /** The slider's node at the end of the song. */
            val endSlider: TalkBackNode = talkBackNodes(shown.view).seekBars().single()
            composeTestRule.runOnUiThread {
                assertTrue(
                    "the screen reader moves the position back",
                    shown.view.accessibilityNodeProvider.performAction(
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
                shown.engine.seeks.last(),
                0.01,
            )
        }
    }

    /** Keyboard keys and a finger still move the position slider. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePositionSliderKeepsItsKeyboardAndFingerMoves() {
        /** The shown window and its controller. */
        val shown: ShownDeck = showDeck(composeTestRule)
        shown.engine.seeks.clear()
        /** The position slider found through what it says. */
        val slider = composeTestRule.onNodeWithContentDescription(TRACK_POSITION)
        slider.requestFocus()
        slider.assertIsFocused()
        slider.performKeyInput { pressKey(Key.DirectionRight) }
        composeTestRule.waitForIdle()
        assertTrue("the arrow key moved the position forward", shown.engine.seeks.last() > POSITION_SEC)
        slider.performKeyInput { pressKey(Key.MoveHome) }
        composeTestRule.waitForIdle()
        assertEquals("Home went to the song's start", 0.0, shown.engine.seeks.last(), 0.01)
        slider.performTouchInput { swipeRight() }
        composeTestRule.waitForIdle()
        assertTrue("a finger swipe moved the position", shown.engine.seeks.last() > 0.0)
        assertEquals("the slider stays one node", 1, talkBackNodes(shown.view).seekBars().size)
    }

    /** Without TalkBack's focus, a playing position slider follows the song and keeps its spoken name. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aPlayingPositionSliderKeepsItsSpokenNameWhileItsTimeAdvances() {
        /** The shown window and its controller. */
        val shown: ShownDeck = showDeck(composeTestRule, positionSec = 1.0)
        /** Slider node before the time advances. */
        val before: AccessibilityNodeInfo = talkBackNodes(shown.view).seekBars().single().info
        assertEquals(TRACK_POSITION, before.contentDescription?.toString())
        assertEquals("0:01 of 0:12", before.stateDescription?.toString())
        shown.advancePosition(2.0)
        /** Slider node after the time advances. */
        val after: AccessibilityNodeInfo = talkBackNodes(shown.view).seekBars().single().info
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
