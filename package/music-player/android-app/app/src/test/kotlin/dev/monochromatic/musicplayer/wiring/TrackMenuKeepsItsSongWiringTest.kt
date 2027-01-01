// The track menu acts on the song it was opened on. Its row's number is another song's once a new list arrives while
// the menu is open: a song added, deleted or renamed, or the kept list taking the walk's place at a start.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      the cases reach `playerHost` and `PlayerController` of the app module.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.view.ViewConfiguration
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.TrackMenuAction
import dev.monochromatic.musicplayer.core.label
import dev.monochromatic.musicplayer.playerHost
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The menu is opened on one song, another list arrives, and an entry that plays is chosen. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class TrackMenuKeepsItsSongWiringTest {
    /** Renders the host. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Records every load the controller asks for. */
    private val engine = ReportingAudioEngine()

    /** The controller the host draws and drives. */
    private val controller = PlayerController(engine)

    /** A row tap only selects, and no sweep is reported. */
    @Before
    fun resetProcessState() {
        /** The application the settings are kept in. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** The song of one number, in the only folder. */
    private fun song(number: Int): Track =
        Track(uri = "content://invented/alpha/$number", displayPath = "Alpha/${titleOf(number)}.mp3")

    /** The songs the list starts with. */
    private val opened: List<Track> = (0 until SONG_COUNT).map { number -> song(number) }

    /** The same list with one song more in front, so every row number names the song before. */
    private val oneMoreInFront: List<Track> =
        listOf(Track(uri = "content://invented/alpha/intro", displayPath = "Alpha/Intro.mp3")) + opened

    /** Opens the menu on the chosen song, delivers [arrived] behind it, then chooses [action]. */
    private fun chooseAfterAnotherList(arrived: List<Track>, action: TrackMenuAction) {
        controller.openLibrary(opened)
        composeTestRule.setContent {
            MaterialTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        longPressRow(titleOf(CHOSEN))
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle { controller.reconcileLibrary(arrived) }
        composeTestRule.waitForIdle()
        composeTestRule.onNode(
            hasContentDescription(label(action)) and hasClickAction() and
                hasAnyAncestor(hasContentDescription(titleOf(CHOSEN) + ".mp3")),
        ).performClick()
        composeTestRule.waitForIdle()
    }

    /** Holds [title] for the platform long-press time, as a listener holds a row to open its menu. */
    private fun longPressRow(title: String) {
        /** Row node the finger rests on, found by the name TalkBack says for it. */
        val row = composeTestRule.onNode(
            hasContentDescription(title, substring = true) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG)),
        )
        row.performTouchInput { down(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(ViewConfiguration.getLongPressTimeout().toLong() + 100L)
        composeTestRule.waitForIdle()
        row.performTouchInput { up() }
        composeTestRule.waitForIdle()
    }

    /** Play starts the song the menu was opened on, not the one that took its row. */
    @Test(timeout = CASE_LIMIT_MS)
    fun playStartsTheSongTheMenuWasOpenedOn() {
        chooseAfterAnotherList(arrived = oneMoreInFront, action = TrackMenuAction.PLAY)
        assertEquals(song(CHOSEN).uri to true, engine.loads.lastOrNull())
    }

    /** Shuffle from here starts from the same song. */
    @Test(timeout = CASE_LIMIT_MS)
    fun shuffleFromHereStartsAtTheSongTheMenuWasOpenedOn() {
        chooseAfterAnotherList(arrived = oneMoreInFront, action = TrackMenuAction.SHUFFLE_FROM_HERE)
        assertEquals(song(CHOSEN).uri to true, engine.loads.lastOrNull())
        assertEquals(PlaybackMode.SHUFFLE_PAGE, controller.uiState.playbackMode)
    }

    /** A song that left the list is not played, and nothing else is in its place. */
    @Test(timeout = CASE_LIMIT_MS)
    fun playOfASongThatIsGoneStartsNothing() {
        chooseAfterAnotherList(arrived = oneMoreInFront - song(CHOSEN), action = TrackMenuAction.PLAY)
        assertEquals(emptyList<Pair<String, Boolean>>(), engine.loads)
    }

    /** Shuffle from a song that left the list changes neither the track nor the mode. */
    @Test(timeout = CASE_LIMIT_MS)
    fun shuffleFromASongThatIsGoneChangesNothing() {
        chooseAfterAnotherList(arrived = oneMoreInFront - song(CHOSEN), action = TrackMenuAction.SHUFFLE_FROM_HERE)
        assertEquals(emptyList<Pair<String, Boolean>>(), engine.loads)
        assertEquals(PlaybackMode.IN_ORDER, controller.uiState.playbackMode)
    }

    private companion object {
        /** How many songs the list starts with, few enough to be drawn whole. */
        const val SONG_COUNT: Int = 6

        /** The song the menu is opened on, one with a neighbour on each side. */
        const val CHOSEN: Int = SONG_COUNT / 2
    }
}
