// The position slider's TalkBack time while a song plays: nodes and accessibility events Android is given.

package dev.monochromatic.musicplayer.wiring

import android.accessibilityservice.AccessibilityServiceInfo
import android.content.Context
import android.view.View
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.v2.createComposeRule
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
import org.junit.Assert.assertTrue
import org.junit.Before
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

/** A controller over a fake engine with [title] playing at [positionSec] of [durationSec] seconds. */
private fun controllerFor(
    title: String,
    positionSec: Double,
    durationSec: Double,
): Pair<PlayerController, ReportingAudioEngine> {
    /** Engine double that reports the set place and length. */
    val engine = ReportingAudioEngine()
    /** Controller over that engine. */
    val controller = PlayerController(engine)
    controller.openLibrary(
        listOf(
            Track(uri = "content://invented/frozen/one", displayPath = "Folder/$FIRST_TRACK.mp3"),
            Track(uri = "content://invented/frozen/two", displayPath = "Folder/$SECOND_TRACK.mp3"),
        ),
    )
    /** Library index of the named track. */
    val index: Int = if (title == SECOND_TRACK) 1 else 0
    controller.playIndex(index)
    engine.durationSecValue = durationSec
    engine.positionSecValue = positionSec
    return controller to engine
}

/** The shown player window and the controller driving its panel. */
private class FrozenDeck(
    /** Test rule hosting the window. */
    val rule: androidx.compose.ui.test.junit4.ComposeContentTestRule,
    /** Current controller whose song the panel names. */
    val controllerState: MutableState<PlayerController>,
    /** Current engine that reports the song's place and length. */
    val engineState: MutableState<ReportingAudioEngine>,
    /** Compose view Android answers accessibility requests from. */
    val view: View,
) {
    /** Controller the panel reads now. */
    val controller: PlayerController
        get() = controllerState.value

    /** Engine the panel's seeks reach now. */
    val engine: ReportingAudioEngine
        get() = engineState.value

    /** Swaps in a fresh song snapshot named [title] at [positionSec] of [durationSec] seconds. */
    fun replace(title: String, positionSec: Double, durationSec: Double = SONG_SEC) {
        /** Controller and engine holding the new snapshot. */
        val fresh: Pair<PlayerController, ReportingAudioEngine> = controllerFor(title, positionSec, durationSec)
        rule.runOnIdle {
            engineState.value = fresh.second
            controllerState.value = fresh.first
        }
        rule.waitForIdle()
    }
}

/** Compose rule that hosts one case's deck and its Android accessibility tree. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PositionSliderFrozenSpeechWiringTest {
    /** Compose test rule that hosts each case's window. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Input-mode manager of the rendered host, captured by [showDeck]. */
    private lateinit var inputModes: InputModeManager

    /** The device accessibility manager whose sent events Robolectric records. */
    private val manager: AccessibilityManager
        get() = ApplicationProvider.getApplicationContext<Context>()
            .getSystemService(AccessibilityManager::class.java)

    /** Puts the process's saved settings into the shape every case expects. */
    @Before
    fun resetProcessState() {
        /** Application context whose saved template the host reads. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Switches Robolectric's accessibility service on with explore by touch, as a running TalkBack does. */
    private fun startScreenReader() {
        shadowOf(manager).setEnabled(true)
        shadowOf(manager).setTouchExplorationEnabled(true)
        shadowOf(manager).setEnabledAccessibilityServiceList(listOf(AccessibilityServiceInfo()))
    }

    /** Shows the real player host over a song at [positionSec] of [durationSec] seconds. */
    private fun showDeck(
        title: String = FIRST_TRACK,
        positionSec: Double = ARRIVAL_SEC,
        durationSec: Double = SONG_SEC,
    ): FrozenDeck {
        /** Controller and engine of the first frame. */
        val initial: Pair<PlayerController, ReportingAudioEngine> = controllerFor(title, positionSec, durationSec)
        /** Controller state the window reads. */
        val controllerState: MutableState<PlayerController> = mutableStateOf(initial.first)
        /** Engine state the window's seeks reach. */
        val engineState: MutableState<ReportingAudioEngine> = mutableStateOf(initial.second)
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                Box(modifier = Modifier.requiredSize(width = 411.dp, height = 891.dp)) {
                    playerHost(
                        controller = controllerState.value,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Root semantics node of the rendered window. */
        val root = composeTestRule.onRoot().fetchSemanticsNode()
        return FrozenDeck(
            rule = composeTestRule,
            controllerState = controllerState,
            engineState = engineState,
            view = (root.root as ViewRootForTest).view,
        )
    }

    /** The one position slider node in [deck]'s Android accessibility tree. */
    private fun slider(deck: FrozenDeck): TalkBackNode = talkBackNodes(deck.view).seekBars().single()

    /** What the position slider says as its state text now. */
    private fun spokenTime(deck: FrozenDeck): String? = slider(deck).info.stateDescription?.toString()

    /** Gives the position slider TalkBack's accessibility focus. */
    private fun focusSlider(deck: FrozenDeck, node: TalkBackNode) {
        composeTestRule.runOnUiThread {
            assertTrue(
                "the slider takes TalkBack's focus",
                deck.view.accessibilityNodeProvider.performAction(
                    node.id,
                    AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS,
                    null,
                ),
            )
        }
        composeTestRule.waitForIdle()
    }

    /** The placed Compose node of the position slider. */
    private fun placedSlider(deck: FrozenDeck): SemanticsNodeInteraction {
        /** All nodes speaking the slider's name. */
        val all = deck.rule.onAllNodes(hasContentDescription(TRACK_POSITION), useUnmergedTree = true)
        /** Nodes the layout placed. */
        val nodes = all.fetchSemanticsNodes()
        /** Index of the placed node, or -1. */
        val index: Int = nodes.indexOfFirst { node -> node.layoutInfo.isPlaced }
        assertTrue("the slider is placed", index >= 0)
        return all[index]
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
        /** The shown window and its controller. */
        val deck: FrozenDeck = showDeck()
        /** The slider node before focus arrives. */
        val node: TalkBackNode = slider(deck)
        assertEquals("0:03 of 1:40", node.info.stateDescription?.toString())
        /** Event mark before the focus move. */
        val mark: Int = eventMark()
        focusSlider(deck, node)
        /** Events after focus arrived. */
        val events: List<AccessibilityEvent> = sliderEvents(mark, node.id)
        assertTrue(
            "TalkBack's focus arrival is reported",
            events.any { event -> event.eventType == AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED },
        )
        assertEquals("0:03 of 1:40", spokenTime(deck))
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
        /** The shown window and its controller. */
        val deck: FrozenDeck = showDeck()
        /** The slider node that takes focus. */
        val node: TalkBackNode = slider(deck)
        focusSlider(deck, node)
        assertEquals("0:03 of 1:40", spokenTime(deck))
        /** Event mark after focus settled. */
        val mark: Int = eventMark()
        for (step in 1..6) {
            /** Played position after this poll of the 5 Hz progress reader. */
            val playedSec: Double = ARRIVAL_SEC + step * 0.2
            deck.replace(FIRST_TRACK, playedSec)
            assertEquals(
                "the spoken time stays at focus time after $playedSec seconds",
                "0:03 of 1:40",
                spokenTime(deck),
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
        /** The shown window and its controller. */
        val deck: FrozenDeck = showDeck()
        /** The slider node that takes focus. */
        val node: TalkBackNode = slider(deck)
        focusSlider(deck, node)
        for (step in 1..10) {
            deck.replace(FIRST_TRACK, ARRIVAL_SEC + step * 0.2)
        }
        assertEquals("the spoken time stays at focus time while the song plays", "0:03 of 1:40", spokenTime(deck))
        /** Event mark after the song moved on. */
        val mark: Int = eventMark()
        deck.engine.seeks.clear()
        composeTestRule.runOnUiThread {
            assertTrue(
                "the screen reader moves the position forward",
                deck.view.accessibilityNodeProvider.performAction(
                    node.id,
                    AccessibilityNodeInfo.ACTION_SCROLL_FORWARD,
                    null,
                ),
            )
        }
        composeTestRule.waitForIdle()
        /** One twentieth of the song after the actual 5 second place. */
        val expectedSec: Double = LATER_SEC + SONG_SEC / 20.0
        assertEquals("the step starts from the actual place", expectedSec, deck.engine.seeks.last(), 0.01)
        assertEquals("0:10 of 1:40", spokenTime(deck))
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
        /** The shown window and its controller. */
        val deck: FrozenDeck = showDeck(positionSec = 50.0)
        /** The slider node that takes TalkBack's focus. */
        val node: TalkBackNode = slider(deck)
        focusSlider(deck, node)
        composeTestRule.runOnIdle { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        /** The same slider found for keyboard input. */
        val keyboardSlider = placedSlider(deck)
        keyboardSlider.requestFocus()
        keyboardSlider.assertIsFocused()
        for (key in listOf(Key.DirectionRight, Key.MoveHome, Key.MoveEnd)) {
            /** Event mark before this key. */
            val mark: Int = eventMark()
            deck.engine.seeks.clear()
            keyboardSlider.performKeyInput { pressKey(key) }
            composeTestRule.waitForIdle()
            composeTestRule.mainClock.advanceTimeByFrame()
            composeTestRule.waitForIdle()
            assertEquals(
                "the state text follows the key to ${deck.engine.seeks.last()}",
                seekStateDescription(deck.engine.seeks.last(), SONG_SEC),
                spokenTime(deck),
            )
            /** Events after this key. */
            val events: List<AccessibilityEvent> = sliderEvents(mark, node.id)
            assertEquals(
                "the new time after $key is sent once",
                1,
                stateDescriptionChanges(events).size,
            )
        }
        assertEquals("End reaches the song's end", SONG_SEC, deck.engine.seeks.last(), 0.01)
    }

    /** A finger move updates the focused slider's time to the place it ends at. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFingerMoveUpdatesTheFocusedSliderTime() {
        startScreenReader()
        /** The shown window and its controller. */
        val deck: FrozenDeck = showDeck(positionSec = 20.0)
        /** The slider node that takes TalkBack's focus. */
        val node: TalkBackNode = slider(deck)
        focusSlider(deck, node)
        /** Event mark before the finger moves. */
        val mark: Int = eventMark()
        deck.engine.seeks.clear()
        placedSlider(deck).performTouchInput { swipeRight() }
        composeTestRule.waitForIdle()
        assertTrue("the finger moved the position forward", deck.engine.seeks.last() > 20.0)
        assertEquals(
            "the spoken time is the place the finger ended at",
            seekStateDescription(deck.engine.seeks.last(), SONG_SEC),
            spokenTime(deck),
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
        /** The shown window and its controller. */
        val deck: FrozenDeck = showDeck(positionSec = 50.0)
        /** The slider node that takes focus. */
        val node: TalkBackNode = slider(deck)
        focusSlider(deck, node)
        assertEquals("0:50 of 1:40", spokenTime(deck))
        /** Event mark before the track changes. */
        val mark: Int = eventMark()
        deck.replace(SECOND_TRACK, 10.0, 200.0)
        assertEquals("0:10 of 3:20", spokenTime(deck))
        /** Events after the track changed. */
        val events: List<AccessibilityEvent> = sliderEvents(mark, node.id)
        assertEquals("the new song's time is sent once", 1, stateDescriptionChanges(events).size)
        /** Event mark after the new song's time was shown. */
        val laterMark: Int = eventMark()
        deck.replace(SECOND_TRACK, 10.2, 200.0)
        assertEquals("the new song playing on keeps its time", "0:10 of 3:20", spokenTime(deck))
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
        /** The shown window and its controller. */
        val deck: FrozenDeck = showDeck(positionSec = 20.0)
        /** The slider node that takes focus. */
        val node: TalkBackNode = slider(deck)
        focusSlider(deck, node)
        assertEquals("0:20 of 1:40", spokenTime(deck))
        /** Event mark before the next song's name arrives. */
        val mark: Int = eventMark()
        deck.replace(SECOND_TRACK, 21.0)
        assertEquals(
            "the name alone sends no time",
            0,
            stateDescriptionChanges(sliderEvents(mark, node.id)).size,
        )
        deck.replace(SECOND_TRACK, 0.0, nextDurationSec)
        assertEquals(expected, spokenTime(deck))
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
        /** The shown window and its controller. */
        val deck: FrozenDeck = showDeck(positionSec = 20.0)
        /** The slider node that takes focus. */
        val node: TalkBackNode = slider(deck)
        focusSlider(deck, node)
        assertEquals("0:20 of 1:40", spokenTime(deck))
        /** Event mark before the jump. */
        val mark: Int = eventMark()
        deck.replace(FIRST_TRACK, JUMPED_SEC)
        assertEquals("0:50 of 1:40", spokenTime(deck))
        /** Events after the jump. */
        val events: List<AccessibilityEvent> = sliderEvents(mark, node.id)
        assertEquals("the jumped-to time is sent once", 1, stateDescriptionChanges(events).size)
        /** Event mark after the jump was shown. */
        val laterMark: Int = eventMark()
        deck.replace(FIRST_TRACK, JUMPED_SEC + 0.2)
        assertEquals("the song playing on after the jump keeps its time", "0:50 of 1:40", spokenTime(deck))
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
        /** The shown window and its controller. */
        val deck: FrozenDeck = showDeck()
        /** Event mark before the song moves on. */
        val mark: Int = eventMark()
        deck.replace(FIRST_TRACK, 4.0)
        assertEquals("the unfocused slider follows the song", "0:04 of 1:40", spokenTime(deck))
        /** The slider node's spoken name. */
        val node: TalkBackNode = slider(deck)
        assertEquals(TRACK_POSITION, node.info.contentDescription?.toString())
        assertTrue(
            "the unfocused slider still gets the state change Android sends",
            stateDescriptionChanges(sliderEvents(mark, node.id)).isNotEmpty(),
        )
    }
}
