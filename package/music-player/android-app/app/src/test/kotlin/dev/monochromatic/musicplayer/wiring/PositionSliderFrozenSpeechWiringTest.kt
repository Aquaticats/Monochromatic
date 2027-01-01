// The position slider's TalkBack time while a song plays: nodes and accessibility events Android is given.

package dev.monochromatic.musicplayer.wiring

import android.accessibilityservice.AccessibilityServiceInfo
import android.content.Context
import android.view.View
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.swipeRight
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.transportDeck
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Spoken name of the position slider. */
private const val TRACK_POSITION: String = "Track position"

/** Hidden method that returns Android's packed source node id of an event. */
private const val SOURCE_NODE_ID_METHOD: String = "getSourceNodeId"

/** Shift of the virtual view id inside Android's packed source node id. */
private const val VIRTUAL_NODE_SHIFT: Int = Long.SIZE_BITS - Int.SIZE_BITS

/** Length of the invented song used by these cases. */
private const val SONG_SEC: Double = 100.0

/** Time shown when the screen reader arrives on the position slider. */
private const val ARRIVAL_SEC: Double = 3.0

/** Actual time a playing song reaches while the screen reader rests on the slider. */
private const val LATER_SEC: Double = 5.0

/** A position after a media-control jump. */
private const val JUMPED_SEC: Double = 50.0

/** Title of the first invented track. */
private const val FIRST_TRACK: String = "One"

/** Title of the second invented track. */
private const val SECOND_TRACK: String = "Two"

/** Formats whole seconds as the deck's `m:ss` clock. */
private fun clockLabel(seconds: Double): String {
    /** Whole seconds with negatives clamped to zero. */
    val total: Long = seconds.toLong().coerceAtLeast(0L)
    return "${total / 60}:${(total % 60).toString().padStart(2, '0')}"
}

/** Words the slider's spoken position and total time, such as `0:03 of 0:12`. */
private fun seekStateDescription(positionSec: Double, durationSec: Double): String =
    "${clockLabel(positionSec)} of ${clockLabel(durationSec)}"

/** A deck snapshot of [durationSec] seconds at [positionSec] on the track [trackKey]. */
private fun song(
    positionSec: Double,
    durationSec: Double = SONG_SEC,
    trackKey: String = FIRST_TRACK,
    playing: Boolean = true,
): TransportDeckModel = TransportDeckModel(
    title = trackKey,
    subtitle = "1 of 2",
    positionSec = positionSec,
    durationSec = durationSec,
    playing = playing,
    mode = PlaybackMode.IN_ORDER,
    shuffleFolderLabel = "Folder",
    folderLabel = "Folder",
)

/** Deck actions that report each seek to [onSeek]. */
private fun deckActions(onSeek: (Double) -> Unit): TransportDeckActions = TransportDeckActions(
    onSeek = onSeek,
    onPrevious = {},
    onTogglePlay = {},
    onNext = {},
    onSelectMode = {},
    onRevealFolder = {},
    onRevealPlaying = {},
)

/** Compose rule that hosts one case's deck and its Android accessibility tree. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PositionSliderFrozenSpeechWiringTest {
    /** Compose test rule that hosts each case's deck. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Input-mode manager of the rendered host, captured by [showDeck]. */
    private lateinit var inputModes: InputModeManager

    /** The device accessibility manager whose sent events Robolectric records. */
    private val manager: AccessibilityManager
        get() = ApplicationProvider.getApplicationContext<Context>()
            .getSystemService(AccessibilityManager::class.java)

    /** Switches Robolectric's accessibility service on with explore by touch, as a running TalkBack does. */
    private fun startScreenReader() {
        shadowOf(manager).setEnabled(true)
        shadowOf(manager).setTouchExplorationEnabled(true)
        shadowOf(manager).setEnabledAccessibilityServiceList(listOf(AccessibilityServiceInfo()))
    }

    /** Shows [model] in the app theme and returns the Compose view. */
    private fun showDeck(
        model: () -> TransportDeckModel,
        onSeek: (Double) -> Unit,
    ): View {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                transportDeck(
                    model = model(),
                    actions = deckActions(onSeek),
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
        composeTestRule.waitForIdle()
        /** Root semantics node of the rendered screen. */
        val root = composeTestRule.onRoot().fetchSemanticsNode()
        return (root.root as ViewRootForTest).view
    }

    /** The one position slider node in [view]'s Android accessibility tree. */
    private fun slider(view: View): TalkBackNode = talkBackNodes(view).seekBars().single()

    /** What the position slider says as its state text now. */
    private fun spokenTime(view: View): String? = slider(view).info.stateDescription?.toString()

    /** Gives the position slider TalkBack's accessibility focus. */
    private fun focusSlider(view: View, node: TalkBackNode) {
        composeTestRule.runOnUiThread {
            assertTrue(
                "the slider takes TalkBack's focus",
                view.accessibilityNodeProvider.performAction(
                    node.id,
                    AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS,
                    null,
                ),
            )
        }
        composeTestRule.waitForIdle()
    }

    /** Current count of accessibility events Robolectric recorded. */
    private fun eventMark(): Int = shadowOf(manager).sentAccessibilityEvents.size

    /** Packed source node id of one recorded event. */
    private fun sourceNodeIdOf(event: AccessibilityEvent): Long =
        event.javaClass.getMethod(SOURCE_NODE_ID_METHOD).invoke(event) as Long

    /** Events after [from] whose source is the virtual node [virtualId]. */
    private fun sliderEvents(from: Int, virtualId: Int): List<AccessibilityEvent> =
        shadowOf(manager).sentAccessibilityEvents
            .drop(from)
            .filter { event -> (sourceNodeIdOf(event) ushr VIRTUAL_NODE_SHIFT).toInt() == virtualId }

    /** Events in [this] list that tell TalkBack a state description changed. */
    private fun stateDescriptionChanges(events: List<AccessibilityEvent>): List<AccessibilityEvent> =
        events.filter { event ->
            event.eventType == AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED &&
                (event.contentChangeTypes and AccessibilityEvent.CONTENT_CHANGE_TYPE_STATE_DESCRIPTION) != 0
        }

    /** TalkBack arrives at the slider and hears the time of that moment. */
    @Test(timeout = CASE_LIMIT_MS)
    fun whenTalkBackComesToTheSliderItHearsTheTimeOfThatMoment() {
        startScreenReader()
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Deck snapshot of the playing song. */
        val model = mutableStateOf(song(ARRIVAL_SEC))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck({ model.value }, { seconds -> sought += seconds })
        /** The slider node before focus arrives. */
        val node: TalkBackNode = slider(view)
        assertEquals("0:03 of 1:40", node.info.stateDescription?.toString())
        /** Event mark before the focus move. */
        val mark: Int = eventMark()
        focusSlider(view, node)
        /** Events after focus arrived. */
        val events: List<AccessibilityEvent> = sliderEvents(mark, node.id)
        assertTrue(
            "TalkBack's focus arrival is reported",
            events.any { event -> event.eventType == AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED },
        )
        assertEquals("0:03 of 1:40", spokenTime(view))
        assertEquals(
            "arriving at the slider changes no state text",
            0,
            stateDescriptionChanges(events).size,
        )
    }

    /** While TalkBack rests on the slider the playing song does not change its state text or send it events. */
    @Test(timeout = CASE_LIMIT_MS)
    fun whileTalkBackRestsOnTheSliderAPlayingSongLeavesItsTimeAndEventsAlone() {
        startScreenReader()
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Deck snapshot whose playhead moves on while focused. */
        val model = mutableStateOf(song(ARRIVAL_SEC))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck({ model.value }, { seconds -> sought += seconds })
        /** The slider node that takes focus. */
        val node: TalkBackNode = slider(view)
        focusSlider(view, node)
        assertEquals("0:03 of 1:40", spokenTime(view))
        /** Event mark after focus settled. */
        val mark: Int = eventMark()
        for (step in 1..6) {
            /** Played position after this poll of the 5 Hz progress reader. */
            val playedSec: Double = ARRIVAL_SEC + step * 0.2
            model.value = song(playedSec)
            composeTestRule.waitForIdle()
            assertEquals(
                "the spoken time stays at focus time after $playedSec seconds",
                "0:03 of 1:40",
                spokenTime(view),
            )
        }
        /** Events after focus while the song played on. */
        val events: List<AccessibilityEvent> = sliderEvents(mark, node.id)
        assertEquals(
            "a playing song sends no state-description change event to the focused slider",
            0,
            stateDescriptionChanges(events).size,
        )
    }

    /** TalkBack's own step updates the focused slider's time once, from the actual place in the song. */
    @Test(timeout = CASE_LIMIT_MS)
    fun talkBacksOwnStepUpdatesTheFocusedSliderTimeOnce() {
        startScreenReader()
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Deck snapshot whose playhead moves with seeks. */
        val model = mutableStateOf(song(ARRIVAL_SEC))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck(
            { model.value },
            { seconds ->
                sought += seconds
                model.value = model.value.copy(positionSec = seconds)
            },
        )
        /** The slider node that takes focus. */
        val node: TalkBackNode = slider(view)
        focusSlider(view, node)
        for (step in 1..10) {
            model.value = song(ARRIVAL_SEC + step * 0.2)
            composeTestRule.waitForIdle()
        }
        assertEquals("the spoken time stays at focus time while the song plays", "0:03 of 1:40", spokenTime(view))
        /** Event mark after the song moved on. */
        val mark: Int = eventMark()
        composeTestRule.runOnUiThread {
            assertTrue(
                "the screen reader moves the position forward",
                view.accessibilityNodeProvider.performAction(
                    node.id,
                    AccessibilityNodeInfo.ACTION_SCROLL_FORWARD,
                    null,
                ),
            )
        }
        composeTestRule.waitForIdle()
        /** One twentieth of the song after the actual 5 second place. */
        val expectedSec: Double = LATER_SEC + SONG_SEC / 20.0
        assertEquals("the step starts from the actual place", expectedSec, sought.last(), 0.01)
        assertEquals("0:10 of 1:40", spokenTime(view))
        /** Events after the step. */
        val events: List<AccessibilityEvent> = sliderEvents(mark, node.id)
        assertEquals(
            "the new time is sent once",
            1,
            stateDescriptionChanges(events).size,
        )
    }

    /** Arrow keys, Home and End update the focused slider's time once each. */
    @Test(timeout = CASE_LIMIT_MS)
    fun arrowKeysHomeAndEndUpdateTheFocusedSliderTimeOnceEach() {
        startScreenReader()
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Deck snapshot whose playhead moves with seeks. */
        val model = mutableStateOf(song(50.0))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck(
            { model.value },
            { seconds ->
                sought += seconds
                model.value = model.value.copy(positionSec = seconds)
            },
        )
        /** The slider node that takes TalkBack's focus. */
        val node: TalkBackNode = slider(view)
        focusSlider(view, node)
        composeTestRule.runOnIdle { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        /** The same slider found for keyboard input. */
        val keyboardSlider = composeTestRule.onNodeWithContentDescription(TRACK_POSITION)
        keyboardSlider.requestFocus()
        keyboardSlider.assertIsFocused()
        for (key in listOf(Key.DirectionRight, Key.MoveHome, Key.MoveEnd)) {
            /** Event mark before this key. */
            val mark: Int = eventMark()
            keyboardSlider.performKeyInput { pressKey(key) }
            composeTestRule.waitForIdle()
            composeTestRule.mainClock.advanceTimeByFrame()
            composeTestRule.waitForIdle()
            assertEquals(
                "the state text follows the key to ${sought.last()}",
                seekStateDescription(sought.last(), SONG_SEC),
                spokenTime(view),
            )
            /** Events after this key. */
            val events: List<AccessibilityEvent> = sliderEvents(mark, node.id)
            assertEquals(
                "the new time after $key is sent once",
                1,
                stateDescriptionChanges(events).size,
            )
        }
        assertEquals("End reaches the song's end", SONG_SEC, sought.last(), 0.01)
    }

    /** A finger move updates the focused slider's time to the place it ends at. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFingerMoveUpdatesTheFocusedSliderTime() {
        startScreenReader()
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Deck snapshot whose playhead moves with seeks. */
        val model = mutableStateOf(song(20.0))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck(
            { model.value },
            { seconds ->
                sought += seconds
                model.value = model.value.copy(positionSec = seconds)
            },
        )
        /** The slider node that takes TalkBack's focus. */
        val node: TalkBackNode = slider(view)
        focusSlider(view, node)
        /** Event mark before the finger moves. */
        val mark: Int = eventMark()
        composeTestRule.onNodeWithContentDescription(TRACK_POSITION).performTouchInput { swipeRight() }
        composeTestRule.waitForIdle()
        assertTrue("the finger moved the position forward", sought.last() > 20.0)
        assertEquals(
            "the spoken time is the place the finger ended at",
            seekStateDescription(sought.last(), SONG_SEC),
            spokenTime(view),
        )
        assertEquals(
            "the finger's new time is sent once",
            1,
            stateDescriptionChanges(sliderEvents(mark, node.id)).size,
        )
    }

    /** Another song updates the focused slider's time once and then stays still as that song plays. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anotherSongUpdatesTheFocusedSliderTimeOnce() {
        startScreenReader()
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Deck snapshot that changes to another song. */
        val model = mutableStateOf(song(50.0, trackKey = FIRST_TRACK))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck({ model.value }, { seconds -> sought += seconds })
        /** The slider node that takes focus. */
        val node: TalkBackNode = slider(view)
        focusSlider(view, node)
        assertEquals("0:50 of 1:40", spokenTime(view))
        /** Event mark before the track changes. */
        val mark: Int = eventMark()
        model.value = song(10.0, durationSec = 200.0, trackKey = SECOND_TRACK)
        composeTestRule.waitForIdle()
        assertEquals("0:10 of 3:20", spokenTime(view))
        /** Events after the track changed. */
        val events: List<AccessibilityEvent> = sliderEvents(mark, node.id)
        assertEquals("the new song's time is sent once", 1, stateDescriptionChanges(events).size)
        /** Event mark after the new song's time was shown. */
        val laterMark: Int = eventMark()
        model.value = song(10.2, durationSec = 200.0, trackKey = SECOND_TRACK)
        composeTestRule.waitForIdle()
        assertEquals("the new song playing on keeps its time", "0:10 of 3:20", spokenTime(view))
        assertEquals(
            "the new song playing on sends no state change event",
            0,
            stateDescriptionChanges(sliderEvents(laterMark, node.id)).size,
        )
    }

    /**
     * Lets the next song of [nextDurationSec] seconds arrive as the app sends it, its name first and its time and
     * length after that, and checks that TalkBack is told [expected] once and nothing before.
     */
    private fun nextSongArrivesNameFirst(nextDurationSec: Double, expected: String) {
        startScreenReader()
        /** Deck snapshot that changes to the next song in two steps. */
        val model = mutableStateOf(song(20.0, trackKey = FIRST_TRACK))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck({ model.value }, {})
        /** The slider node that takes focus. */
        val node: TalkBackNode = slider(view)
        focusSlider(view, node)
        assertEquals("0:20 of 1:40", spokenTime(view))
        /** Event mark before the next song's name arrives. */
        val mark: Int = eventMark()
        model.value = song(21.0, trackKey = SECOND_TRACK)
        composeTestRule.waitForIdle()
        assertEquals(
            "the name alone sends no time",
            0,
            stateDescriptionChanges(sliderEvents(mark, node.id)).size,
        )
        model.value = song(0.0, durationSec = nextDurationSec, trackKey = SECOND_TRACK)
        composeTestRule.waitForIdle()
        assertEquals(expected, spokenTime(view))
        assertEquals(
            "the new song's time is sent once",
            1,
            stateDescriptionChanges(sliderEvents(mark, node.id)).size,
        )
    }

    /**
     * The name of the next song reaches the deck before its time and length do; the old song's time is not said again.
     *
     * Heard with TalkBack on 2026-12-28 after the media Next key: "1:05 of 1:15", then "0:00 of 1:35".
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun theNameOfALongerNextSongSaysNothingBeforeItsTime() {
        nextSongArrivesNameFirst(nextDurationSec = 200.0, expected = "0:00 of 3:20")
    }

    /** The same with a next song that is as long as the one before. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theNameOfANextSongOfTheSameLengthSaysNothingBeforeItsTime() {
        nextSongArrivesNameFirst(nextDurationSec = SONG_SEC, expected = "0:00 of 1:40")
    }

    /** A jump from the media controls updates the focused slider's time once. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aMediaControlJumpUpdatesTheFocusedSliderTimeOnce() {
        startScreenReader()
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Deck snapshot whose position jumps without a seek from the slider. */
        val model = mutableStateOf(song(20.0, trackKey = FIRST_TRACK))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck({ model.value }, { seconds -> sought += seconds })
        /** The slider node that takes focus. */
        val node: TalkBackNode = slider(view)
        focusSlider(view, node)
        assertEquals("0:20 of 1:40", spokenTime(view))
        /** Event mark before the jump. */
        val mark: Int = eventMark()
        model.value = song(JUMPED_SEC, trackKey = FIRST_TRACK)
        composeTestRule.waitForIdle()
        assertEquals("0:50 of 1:40", spokenTime(view))
        /** Events after the jump. */
        val events: List<AccessibilityEvent> = sliderEvents(mark, node.id)
        assertEquals("the jumped-to time is sent once", 1, stateDescriptionChanges(events).size)
        /** Event mark after the jump was shown. */
        val laterMark: Int = eventMark()
        model.value = song(JUMPED_SEC + 0.2, trackKey = FIRST_TRACK)
        composeTestRule.waitForIdle()
        assertEquals("the song playing on after the jump keeps its time", "0:50 of 1:40", spokenTime(view))
        assertEquals(
            "the song playing on after the jump sends no state change event",
            0,
            stateDescriptionChanges(sliderEvents(laterMark, node.id)).size,
        )
    }

    /** Without TalkBack's focus the slider's time follows the song. */
    @Test(timeout = CASE_LIMIT_MS)
    fun withoutTalkBacksFocusTheTimeFollowsTheSong() {
        startScreenReader()
        /** Seek requests made by the deck. */
        val sought: MutableList<Double> = mutableListOf()
        /** Deck snapshot whose playhead advances without focus. */
        val model = mutableStateOf(song(ARRIVAL_SEC))
        /** Compose view Android answers accessibility requests from. */
        val view: View = showDeck({ model.value }, { seconds -> sought += seconds })
        /** Event mark before the song moves on. */
        val mark: Int = eventMark()
        model.value = song(4.0)
        composeTestRule.waitForIdle()
        assertEquals("the unfocused slider follows the song", "0:04 of 1:40", spokenTime(view))
        /** The slider node's spoken name. */
        val node: TalkBackNode = slider(view)
        assertEquals(TRACK_POSITION, node.info.contentDescription?.toString())
        assertTrue(
            "the unfocused slider still gets the state change Android sends",
            stateDescriptionChanges(sliderEvents(mark, node.id)).isNotEmpty(),
        )
    }
}
