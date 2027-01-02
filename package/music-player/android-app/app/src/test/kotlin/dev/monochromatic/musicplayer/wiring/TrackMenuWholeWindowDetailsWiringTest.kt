// Wiring cases of the song menu and File details in the generated whole window: a long press and the Menu key open
// the menu over the window, a row runs its action, Back closes it, and File details opens from the menu and closes.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.view.ViewConfiguration
import androidx.activity.ComponentActivity
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.down
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.up
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackMenuAction
import dev.monochromatic.musicplayer.core.label
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.wholeWindowFromSlintIsOn
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Song whose menu each case opens, one with a neighbour on each side. */
private const val CHOSEN: Int = 3

/** Number of songs in the invented library. */
private const val SONG_COUNT: Int = 6

/** File name the menu heading shows for [CHOSEN]. */
private val MENU_TITLE: String = titleOf(CHOSEN) + ".mp3"

/** File name the keyboard-opened menu shows for the first song. */
private val KEYBOARD_MENU_TITLE: String = titleOf(0) + ".mp3"

/** Drives the real host with the generated whole window switched on and reads what a listener meets. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TrackMenuWholeWindowDetailsWiringTest {
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    private val engine = ReportingAudioEngine()
    private val controller = PlayerController(engine)
    private val context: Context = ApplicationProvider.getApplicationContext()
    private lateinit var inputModes: InputModeManager

    @Before
    fun turnTheWindowOn() {
        wholeWindowFromSlintIsOn = true
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    @After
    fun turnTheWindowOffAgain() {
        wholeWindowFromSlintIsOn = false
    }

    private val songs: List<Track> = alpha(SONG_COUNT)

    private fun showHost() {
        controller.openLibrary(songs)
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Holds the row of song [track] to open its menu, as a listener does. */
    private fun openByLongPress(track: Int = CHOSEN) {
        /** Row node the finger rests on, found by the name TalkBack says for it. */
        val row = composeTestRule.onNode(
            hasContentDescription(titleOf(track), substring = true) and hasAnyAncestor(hasTestTag(TRACK_LIST_TAG)),
        )
        row.performTouchInput { down(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(ViewConfiguration.getLongPressTimeout().toLong() + 100L)
        composeTestRule.waitForIdle()
        row.performTouchInput { up() }
        composeTestRule.waitForIdle()
    }

    /** Focuses the song list by keyboard and presses the Menu key on its first row. */
    private fun openByKeyboardMenuKey() {
        composeTestRule.useKeyboard(inputModes)
        composeTestRule.onRoot().performKeyInput {
            keyDown(Key.AltLeft)
            pressKey(Key.Two)
            keyUp(Key.AltLeft)
        }
        composeTestRule.waitForIdle()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Menu) }
        composeTestRule.waitForIdle()
    }

    /** One menu row by its spoken label, inside the group named for the song the menu is open on. */
    private fun menuRow(action: TrackMenuAction, title: String = MENU_TITLE) = composeTestRule.onNode(
        hasContentDescription(label(action), substring = true) and hasClickAction() and
            hasAnyAncestor(hasContentDescription(title)),
    )

    private fun menuIsOpen(): Boolean =
        composeTestRule.onAllNodes(
            hasTestTag("row-touch") and
                hasAnyAncestor(hasContentDescription(MENU_TITLE) or hasContentDescription(KEYBOARD_MENU_TITLE)),
        ).fetchSemanticsNodes().isNotEmpty()

    /** A long press opens the menu over the generated window and Play runs the song it was opened on. */
    @Test(timeout = CASE_LIMIT_MS)
    fun longPressOpensTheMenuAndPlayRuns() {
        showHost()
        assertTrue("no menu stands before a long press", !menuIsOpen())
        openByLongPress()
        assertTrue("the menu opened over the generated window", menuIsOpen())
        menuRow(TrackMenuAction.PLAY).performClick()
        composeTestRule.waitForIdle()
        assertEquals(songs[CHOSEN].uri to true, engine.loads.lastOrNull())
        assertTrue("choosing a row closes the menu", !menuIsOpen())
    }

    /** The Menu key opens the menu of the ringed row in the generated window. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMenuKeyOpensTheMenu() {
        showHost()
        openByKeyboardMenuKey()
        assertTrue("the Menu key opened the menu", menuIsOpen())
        composeTestRule.onNodeWithContentDescription(KEYBOARD_MENU_TITLE).assertExists()
    }

    /** System Back closes the menu and leaves the generated window standing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun backClosesTheMenu() {
        showHost()
        openByLongPress()
        assertTrue("the menu opened", menuIsOpen())
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
        assertTrue("Back closed the menu", !menuIsOpen())
        assertTrue(
            "the songs still stand",
            composeTestRule.onAllNodes(hasContentDescription(titleOf(CHOSEN), substring = true))
                .fetchSemanticsNodes().isNotEmpty(),
        )
    }

    /** File details opens from the menu in the generated window and its Close button closes it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun fileDetailsOpensFromTheMenuAndCloses() {
        showHost()
        openByLongPress()
        menuRow(TrackMenuAction.DETAILS).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription("Close file details")).fetchSemanticsNodes().isNotEmpty()
        }
        assertTrue("the menu closed when details opened", !menuIsOpen())
        composeTestRule.onNodeWithContentDescription("Close file details", useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        assertTrue(
            "Close took the dialog away",
            composeTestRule.onAllNodes(hasContentDescription("Close file details")).fetchSemanticsNodes().isEmpty(),
        )
    }
}
