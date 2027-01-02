// Wiring cases of the Search page through the real player host: what a listener can see, press, hear and reach by
// keyboard, rendered under Robolectric over a controller with a fake engine and invented tracks.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Rect as AndroidRect
import android.provider.Settings
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.PlatformTextInputMethodRequest
import androidx.compose.ui.platform.PlatformTextInputSession
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.PlatformTextInputMethodTestOverride
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextInputSelection
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.Density
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.height
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.core.app.ApplicationProvider
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SearchHost
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.SEARCH_BACK_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_CLEAR_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_FIELD_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_NO_MATCH_DETAIL
import dev.monochromatic.musicplayer.core.SEARCH_NO_MATCH_PREFIX
import dev.monochromatic.musicplayer.core.SEARCH_NO_MATCH_SUFFIX
import dev.monochromatic.musicplayer.core.SEARCH_PROMPT_TITLE
import dev.monochromatic.musicplayer.core.SEARCH_SCANNING_DETAIL
import dev.monochromatic.musicplayer.core.SEARCH_SCANNING_TITLE
import dev.monochromatic.musicplayer.core.SEARCH_STATE_PLAYING
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.SEARCH_TRACK_PAUSE_ACTION
import dev.monochromatic.musicplayer.core.SEARCH_TRACK_SELECT_ACTION
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import kotlin.math.ceil
import kotlin.math.floor
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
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

/** Spoken label of the top bar's Search button. */
private const val SEARCH_BUTTON_LABEL: String = "Search music"

/** Template that shows only the file extension, so every track row has a supporting line. */
private const val EXTENSION_TEMPLATE: String = "\$mi(ext)\$"

/** An invented result name that needs more than two lines on the cover. */
private const val LONG_RESULT_NAME: String =
    "An invented song title that keeps going across the pane and needs more than two lines to show every word of it"

/** An invented parent folder that needs more than two lines on the cover. */
private const val LONG_RESULT_FOLDER: String =
    "An invented folder name that keeps going across the pane and needs more than two lines to show all of it"

/** Height of one title line at 100 percent text: the Material 3 body-large line. */
private const val TITLE_LINE_100_DP: Float = 24f

/** Height of one folder line at 100 percent text: the Material 3 body-medium line. */
private const val FOLDER_LINE_100_DP: Float = 20f

/** Height of one grown title line at 200 percent text. */
private const val TITLE_LINE_200_DP: Float = 42f

/** Height of one grown folder line at 200 percent text. */
private const val FOLDER_LINE_200_DP: Float = 37.5f

/** Height of a result row at 100 percent text when its name and folder each take two lines: two title lines and two folder lines. */
private const val LONG_ROW_HEIGHT_100_DP: Float = 2f * TITLE_LINE_100_DP + 2f * FOLDER_LINE_100_DP

/** Height of a one-line track row at 200 percent text: one grown title line over one grown folder line, no row padding. */
private const val TRACK_ROW_HEIGHT_200_DP: Float = TITLE_LINE_200_DP + FOLDER_LINE_200_DP

/** Height of a two-line-each result row at 200 percent text: twice each grown line of the one-line track row. */
private const val LONG_ROW_HEIGHT_200_DP: Float = 2f * TRACK_ROW_HEIGHT_200_DP

/** Tolerance in dp of a grown row height, for the text curve rounding of each line. */
private const val GROWN_ROW_SLACK_DP: Float = 1.5f

/** Fake input method session that opens the field's real Android InputConnection and holds it until focus leaves. */
@OptIn(ExperimentalTestApi::class)
private class SearchInputMethodSession(
    /** Compose host view the session serves. */
    override val view: View,
) : PlatformTextInputSession {
    /** The opened input connection, or null before the field takes focus. */
    var connection: InputConnection? = null

    /** Opens the connection and keeps the input method attached until focus leaves. */
    override suspend fun startInputMethod(request: PlatformTextInputMethodRequest): Nothing {
        val editorInfo = EditorInfo()
        connection = request.createInputConnection(editorInfo)
        return awaitCancellation()
    }
}

/** Finds a result row by its visible title or its spoken label, whichever the page carries. */
private fun resultRowMatcher(title: String): SemanticsMatcher =
    hasClickAction() and !hasSetTextAction() and
        (hasText(title, substring = true) or hasContentDescription(title, substring = true))

/** Renders the real host and checks the Search page through what the screen and Android show. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SearchPageInTheAppWiringTest {
    /** Hosts the content in an activity. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Application context that the saved templates belong to. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Test engine, so no native audio device is involved. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine]. */
    private val controller = PlayerController(engine)

    /** Input mode switch of the composition. */
    private lateinit var inputModes: InputModeManager

    /** A fresh install with the extension template and no Auto-play on select. */
    @Before
    fun resetProcessState() {
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, EXTENSION_TEMPLATE)
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Closes the Search service the test started and resets the device settings a case changed. */
    @After
    fun closeSearch() {
        controller.searchHost?.close()
        controller.searchHost = null
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        WindowInfoTracker.reset()
    }

    /** Shows the real host and waits for its first frames. */
    private fun showHost(fontScale: Float = 1f, direction: LayoutDirection = LayoutDirection.Ltr) {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, fontScale),
                LocalLayoutDirection provides direction,
            ) {
                playerTheme {
                    playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Shows the real host with an input method session and returns the session the query field attaches to. */
    @OptIn(ExperimentalTestApi::class)
    private fun showHostWithInputMethod(): SearchInputMethodSession {
        /** Session created during composition. */
        lateinit var session: SearchInputMethodSession
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            /** Composition host view served by the input method. */
            val view: View = LocalView.current
            /** The session remembered across recompositions. */
            val remembered: SearchInputMethodSession = remember(view) { SearchInputMethodSession(view) }
            session = remembered
            /** Density inherited from the activity. */
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, 1f),
                LocalLayoutDirection provides LayoutDirection.Ltr,
            ) {
                playerTheme {
                    PlatformTextInputMethodTestOverride(remembered) {
                        playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        return session
    }

    /** Makes the window report [reports] from the platform layout tracker. */
    private fun reportFolds(reports: MutableStateFlow<WindowLayoutInfo>) {
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = reports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = reports
            }
        })
    }

    /** Opens Search through the top bar's Search button. */
    private fun openSearch() {
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasSetTextAction() and hasContentDescription(SEARCH_FIELD_LABEL))
                .fetchSemanticsNodes().isNotEmpty()
        }
    }

    /** Types [text] into the query field and waits for the frames the edit causes. */
    private fun typeQuery(text: String) {
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).performTextInput(text)
        composeTestRule.waitForIdle()
    }

    /** Waits until a result row whose title or spoken label holds [title] exists. */
    private fun awaitResultRow(title: String): SemanticsNodeInteraction {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(resultRowMatcher(title)).fetchSemanticsNodes().isNotEmpty()
        }
        return composeTestRule.onAllNodes(resultRowMatcher(title))[0]
    }

    /** Waits until no result row's title or spoken label holds [title] any more. */
    private fun awaitNoResultRow(title: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(resultRowMatcher(title)).fetchSemanticsNodes().isEmpty()
        }
        composeTestRule.waitForIdle()
    }

    /** Row label from the words TalkBack receives for [node]. */
    private fun spokenWordsOf(node: SemanticsNode): String {
        val texts = node.config.getOrNull(SemanticsProperties.Text)?.joinToString(separator = " ").orEmpty()
        val descriptions = node.config.getOrNull(SemanticsProperties.ContentDescription)
            ?.joinToString(separator = " ").orEmpty()
        return "$texts $descriptions"
    }

    /** Root Android view of the composition, which answers accessibility node requests. */
    private fun rootView(): View = (composeTestRule.onRoot().fetchSemanticsNode().root as ViewRootForTest).view

    /** Counts occurrences of [label] in the node text and content description Android gives TalkBack. */
    private fun labelOccurrences(nodes: List<TalkBackNode>, label: String): Int =
        nodes.sumOf { node ->
            val spoken = listOfNotNull(
                node.info.text?.toString(),
                node.info.contentDescription?.toString(),
            )
            spoken.sumOf { text -> text.split(label).size - 1 }
        }

    /** Waits until a node with exact [text] exists. */
    private fun awaitText(text: String) {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodesWithText(text).fetchSemanticsNodes().isNotEmpty()
        }
    }

    /** The lowered click label of a result row, which names the action the row performs. */
    private fun actionOf(interaction: SemanticsNodeInteraction): String =
        interaction.fetchSemanticsNode().config[SemanticsActions.OnClick].label.orEmpty()

    /** The field is one editable Android node named Search music once, focused as the page opens. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFieldIsOneTypeableNodeNamedOnceAndFocusedOnOpen() {
        controller.openLibrary(alpha(count = 3))
        showHost()
        openSearch()
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).assertIsFocused()
        val emptyTree = talkBackNodes(rootView())
        val emptyBoxes = emptyTree.filter { node -> node.info.className?.toString() == "android.widget.EditText" }
        assertEquals("one typeable edit box", 1, emptyBoxes.size)
        assertEquals("the empty field has no typed word", "", emptyBoxes.single().info.text?.toString().orEmpty())
        assertEquals("TalkBack hears Search music once when empty", 1, labelOccurrences(emptyTree, SEARCH_FIELD_LABEL))
        typeQuery("Aurora")
        val tree = talkBackNodes(rootView())
        val boxes = tree.filter { node -> node.info.className?.toString() == "android.widget.EditText" }
        assertEquals("one typeable edit box", 1, boxes.size)
        val field = boxes.single()
        assertTrue("the field is editable", field.info.isEditable)
        assertTrue("the field is enabled", field.info.isEnabled)
        assertEquals("the field carries the typed word", "Aurora", field.info.text?.toString())
        assertEquals("TalkBack hears Search music once", 1, labelOccurrences(tree, SEARCH_FIELD_LABEL))
    }

    /** A result row is one list stop carrying its title, kind, folder and action word once, with no text stops. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aResultRowIsOneStopWithItsWordsOnce() {
        controller.searchHost = SearchHost()
        /** A second folder keeps the library root from stripping Alpha from the shown paths. */
        val otherFolderTrack = Track(uri = "content://invented/beta/0", displayPath = "Beta/Other invented.mp3")
        controller.openLibrary(alpha(count = 3) + otherFolderTrack)
        showHost()
        openSearch()
        typeQuery("Track")
        val row = awaitResultRow("Track 02")
        val config = row.fetchSemanticsNode().config
        val spoken = "Track 02, Track, Alpha, $SEARCH_TRACK_SELECT_ACTION"
        assertEquals(listOf(spoken), config.getOrNull(SemanticsProperties.ContentDescription))
        assertTrue(
            "the row is an item of the result list",
            config.getOrNull(SemanticsProperties.CollectionItemInfo) != null,
        )
        assertTrue(
            "the row offers its action word: ${actionOf(row)}",
            actionOf(row).endsWith(SEARCH_TRACK_SELECT_ACTION),
        )
        assertEquals(
            "TalkBack hears the row's title once",
            1,
            labelOccurrences(talkBackNodes(rootView()), "Track 02"),
        )
        assertTrue(
            "the title pieces add no text stop of their own",
            composeTestRule.onAllNodesWithText("Track 02", substring = true, useUnmergedTree = true)
                .fetchSemanticsNodes().isEmpty(),
        )
    }

    /** A long result name and folder wrap onto two lines each and still reach TalkBack whole once. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLongResultNameAndFolderWrapAndReachTalkBackWhole() {
        controller.searchHost = SearchHost()
        /** One invented track whose display path holds the long title and parent folder. */
        val longTrack = Track(
            uri = "content://invented/alpha/0",
            displayPath = "$LONG_RESULT_FOLDER/$LONG_RESULT_NAME.mp3",
        )
        /** A second folder keeps the library root from stripping the long parent folder from the path. */
        val otherFolderTrack = Track(uri = "content://invented/beta/0", displayPath = "Other folder/Other song.mp3")
        controller.openLibrary(listOf(longTrack, otherFolderTrack))
        showHost()
        openSearch()
        typeQuery("song title")
        val row = awaitResultRow(LONG_RESULT_NAME)
        assertTrue(
            "the result name takes a second line",
            composeTestRule.onAllNodesWithTag("title-second-text", useUnmergedTree = true)
                .fetchSemanticsNodes().isNotEmpty(),
        )
        assertTrue(
            "the parent folder takes a second line",
            composeTestRule.onAllNodesWithTag("parent-second-text", useUnmergedTree = true)
                .fetchSemanticsNodes().isNotEmpty(),
        )
        assertTrue("the row grows past one line", row.getUnclippedBoundsInRoot().height.value > 72f)
        val tree = talkBackNodes(rootView())
        assertEquals("TalkBack hears the long result name once", 1, labelOccurrences(tree, LONG_RESULT_NAME))
        assertEquals(
            "TalkBack hears the long result folder once",
            1,
            labelOccurrences(tree, LONG_RESULT_FOLDER),
        )
    }

    /** The Search shortcut keeps the query, puts the caret at its end and still reaches typing in a real event. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSearchShortcutPutsTheCaretAtTheEndAndKeepsTheQuery() {
        controller.searchHost = SearchHost()
        controller.openLibrary(alpha(count = 4))
        showHost()
        openSearch()
        typeQuery("lan")
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL)
            .performTextInputSelection(TextRange(0))
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).performKeyInput {
            keyDown(Key.CtrlLeft)
            pressKey(Key.F)
            keyUp(Key.CtrlLeft)
        }
        composeTestRule.waitForIdle()
        assertEquals(
            "the shortcut puts the caret at the end and selects nothing",
            TextRange(3),
            composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).fetchSemanticsNode().config
                .getOrNull(SemanticsProperties.TextSelectionRange),
        )
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).performTextInput("x")
        composeTestRule.waitForIdle()
        val box = talkBackNodes(rootView())
            .filter { node -> node.info.className?.toString() == "android.widget.EditText" }.single()
        assertEquals("typing continues after the kept query", "lanx", box.info.text?.toString())
    }

    /** Typing shows the results, and Clear empties the query while the field keeps typing focus. */
    @Test(timeout = CASE_LIMIT_MS)
    fun clearEmptiesTheQueryAndKeepsFocusInTheField() {
        controller.searchHost = SearchHost()
        controller.openLibrary(alpha(count = 4))
        showHost()
        openSearch()
        typeQuery("Track 02")
        awaitResultRow("Track 02")
        composeTestRule.onNodeWithContentDescription(SEARCH_CLEAR_LABEL).assertExists()
        composeTestRule.onNodeWithContentDescription(SEARCH_CLEAR_LABEL).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(SEARCH_CLEAR_LABEL).assertDoesNotExist()
        awaitText(SEARCH_PROMPT_TITLE)
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).assertIsFocused()
    }

    /** A finished no-match names the query, and an unfinished scan says it is still looking. */
    @Test(timeout = CASE_LIMIT_MS)
    fun wordsWhileNothingIsFoundAndWhileItSearches() {
        controller.searchHost = SearchHost()
        controller.openLibrary(alpha(count = 4))
        showHost()
        openSearch()
        typeQuery("Track 02")
        awaitResultRow("Track 02")
        composeTestRule.onNodeWithContentDescription(SEARCH_CLEAR_LABEL).performClick()
        composeTestRule.waitForIdle()
        typeQuery("zzq")
        awaitText(SEARCH_NO_MATCH_PREFIX + "zzq" + SEARCH_NO_MATCH_SUFFIX)
        composeTestRule.onNodeWithText(SEARCH_NO_MATCH_DETAIL).assertExists()
        composeTestRule.runOnIdle { controller.searchHost?.service?.setComplete(false) }
        composeTestRule.onNodeWithContentDescription(SEARCH_CLEAR_LABEL).performClick()
        composeTestRule.waitForIdle()
        typeQuery("zzx")
        awaitText(SEARCH_SCANNING_TITLE)
        composeTestRule.onNodeWithText(SEARCH_SCANNING_DETAIL).assertExists()
    }

    /** The playing track's result says its state and action words and pauses the song when activated. */
    @Test(timeout = CASE_LIMIT_MS)
    fun thePlayingResultSaysItsStateAndPauses() {
        controller.searchHost = SearchHost()
        controller.openLibrary(alpha(count = 5))
        controller.playIndex(1)
        showHost()
        openSearch()
        typeQuery("Track 01")
        val row = awaitResultRow("Track 01")
        row.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, SEARCH_STATE_PLAYING))
        assertTrue("the row offers Pause track: ${actionOf(row)}", actionOf(row).endsWith(SEARCH_TRACK_PAUSE_ACTION))
        row.performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasSetTextAction() and hasContentDescription(SEARCH_FIELD_LABEL))
            .assertDoesNotExist()
        assertEquals(1, controller.uiState.currentIndex)
        assertEquals(false, controller.uiState.playing)
    }

    /** The visible Back arrow leaves Search for the player, with the keyboard's way in and back out. */
    @Test(timeout = CASE_LIMIT_MS)
    fun visibleBackLeavesSearchAndReturnsFocusToTheSearchButton() {
        controller.openLibrary(alpha(count = 3))
        showHost()
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL).requestFocus()
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL).performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).assertIsFocused()
        composeTestRule.onNodeWithContentDescription(SEARCH_BACK_LABEL).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasSetTextAction() and hasContentDescription(SEARCH_FIELD_LABEL))
            .assertDoesNotExist()
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL).assertIsFocused()
    }

    /** On the wide screen the visible Back arrow also returns focus to the right pane header's Search button. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun wideVisibleBackLeavesSearchAndReturnsFocusToTheSearchButton() {
        controller.openLibrary(alpha(count = 3))
        showHost()
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG, useUnmergedTree = true).assertExists()
        assertEquals("the song's row before Search opens", 1, composeTestRule.rowsTitled(titleOf(1)))
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL).requestFocus()
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL).performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).assertIsFocused()
        composeTestRule.onNodeWithContentDescription(SEARCH_BACK_LABEL).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasSetTextAction() and hasContentDescription(SEARCH_FIELD_LABEL))
            .assertDoesNotExist()
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG, useUnmergedTree = true).assertExists()
        assertEquals("the song's row is back in the list", 1, composeTestRule.rowsTitled(titleOf(1)))
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL).assertExists()
        composeTestRule.onNodeWithContentDescription(SETTINGS_BUTTON_LABEL).assertExists()
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL).assertIsFocused()
    }

    /** Pixels of every result row on the screen whose title holds [title], from the first row down. */
    private fun picturesOfResults(title: String): List<IntArray> {
        /** The rows with that title, as far as they are laid out. */
        val rows = composeTestRule.onAllNodes(resultRowMatcher(title))
        return rows.fetchSemanticsNodes().indices.map { at ->
            /** The picture of one row. */
            val picture = rows[at].captureToImage()
            IntArray(picture.width * picture.height).also { pixels -> picture.readPixels(pixels) }
        }
    }

    /**
     * Results look the same whether the query came letter by letter or at once.
     *
     * While somebody types, a row that is already drawn gets another song. Its title pieces have to take the widths of
     * the new words: pieces that kept the old widths cut "Juniper Tide" to "Juniper Ti…" beside an empty half row, and
     * squeezed the marked match to two dots (2027-01-02, on a tablet).
     */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun resultsTypedLetterByLetterLookLikeResultsTypedAtOnce() {
        controller.searchHost = SearchHost()
        /**
         * Invented songs of which each further letter of the query leaves other ones over.
         *
         * Search puts short titles first, so the ones that drop out are the shorter ones: they fill the screen at first.
         */
        val names = listOf("010 Jade Ash", "020 Jubilee", "070 Juniper River", "090 Juniper Tide")
        /** The songs, each in several invented folders, so more rows match than one. */
        val songs = listOf("Amber Umbrella", "Birch Tide", "Copper Snowfall", "Dune River").flatMap { folder ->
            names.map { name -> Track(uri = "content://invented/$folder/$name", displayPath = "$folder/$name.mp3") }
        }
        controller.openLibrary(songs)
        showHost()
        openSearch()
        typeQuery("j")
        awaitResultRow("Jade")
        typeQuery("u")
        awaitNoResultRow("Jade")
        typeQuery("n")
        awaitNoResultRow("Jubilee")
        awaitResultRow("Juniper")
        composeTestRule.waitForIdle()
        /** The rows after three single letters. */
        val letterByLetter = picturesOfResults("Juniper")
        composeTestRule.onNodeWithContentDescription(SEARCH_BACK_LABEL).performClick()
        composeTestRule.waitForIdle()
        openSearch()
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).performTextClearance()
        composeTestRule.waitForIdle()
        typeQuery("jun")
        awaitResultRow("Juniper")
        composeTestRule.waitForIdle()
        /** The rows after the whole query at once. */
        val atOnce = picturesOfResults("Juniper")
        assertTrue("several songs match", atOnce.size > 1)
        assertEquals("rows on the screen", atOnce.size, letterByLetter.size)
        /** Rows whose pictures differ, counted from the top. */
        val different = atOnce.indices.filter { at -> !atOnce[at].contentEquals(letterByLetter[at]) }
        assertEquals("rows that look different when typed letter by letter", emptyList<Int>(), different)
    }

    /** On the wide screen Search fills the right pane while the folder browser stays on the left. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun wideSearchFillsTheRightPaneBesideTheFolderBrowser() {
        controller.openLibrary(alpha(count = 4))
        showHost()
        openSearch()
        val root = composeTestRule.onRoot().fetchSemanticsNode().boundsInRoot
        composeTestRule.onNode(hasOneTagOf(FOLDER_PICKER_TAGS), useUnmergedTree = true).assertExists()
        val field = composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL)
            .fetchSemanticsNode().boundsInRoot
        assertTrue("the query field stands in the right half: ${field.left}", field.left >= root.width / 2f)
        val browser = composeTestRule.onNode(hasOneTagOf(FOLDER_PICKER_TAGS), useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        assertTrue(
            "the folder browser stays in the left half: ${browser.right}",
            // An odd number of pixels gives one half the pixel the other lacks.
            browser.right <= root.width / 2f + 1f,
        )
    }

    /** At 200 percent text the result rows grow with their text so two lines and the folder stay visible. */
    @Test(timeout = CASE_LIMIT_MS)
    fun resultRowsGrowAtTwoHundredPercentText() {
        controller.searchHost = SearchHost()
        /** A second folder keeps the library root from stripping Alpha from the shown paths. */
        val otherFolderTrack = Track(uri = "content://invented/beta/0", displayPath = "Beta/Other invented.mp3")
        controller.openLibrary(alpha(count = 4) + otherFolderTrack)
        showHost(fontScale = 2f)
        openSearch()
        typeQuery("Track 02")
        val row = awaitResultRow("Track 02")
        val height = row.getUnclippedBoundsInRoot().height.value
        assertTrue("row height $height grows past the 72 dp floor at 200 percent text", height > 72f)
        assertEquals(
            "the one-line track row keeps the old grown height at 200 percent text",
            TRACK_ROW_HEIGHT_200_DP,
            height,
            GROWN_ROW_SLACK_DP,
        )
        /** Drawn text layout results the field's text action fills. */
        val layoutResults: MutableList<androidx.compose.ui.text.TextLayoutResult> = mutableListOf()
        val layoutAction = composeTestRule
            .onNode(hasSetTextAction() and hasContentDescription(SEARCH_FIELD_LABEL))
            .fetchSemanticsNode().config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
        assertTrue("the query field reports its drawn text", layoutAction != null && layoutAction.invoke(layoutResults))
        /** The field's drawn line height in dp at 200 percent text: the grown body-large line. */
        val drawnLineDp: Float = layoutResults.single().size.height.toFloat() / composeTestRule.density.density
        assertEquals(
            "the drawn query line at 200 percent text",
            TITLE_LINE_200_DP,
            drawnLineDp,
            GROWN_ROW_SLACK_DP,
        )
    }

    /** A result whose name and folder each take two lines keeps the old row height at 100 and 200 percent text. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTwoLineResultRowKeepsItsOldHeightAtBothTextSizes() {
        controller.searchHost = SearchHost()
        /** One invented track whose display path holds the long title and parent folder. */
        val longTrack = Track(
            uri = "content://invented/alpha/0",
            displayPath = "$LONG_RESULT_FOLDER/$LONG_RESULT_NAME.mp3",
        )
        /** A second folder keeps the library root from stripping the long parent folder from the path. */
        val otherFolderTrack = Track(uri = "content://invented/beta/0", displayPath = "Other folder/Other song.mp3")
        controller.openLibrary(listOf(longTrack, otherFolderTrack))
        showHost()
        openSearch()
        typeQuery("song title")
        val rowAt100 = awaitResultRow(LONG_RESULT_NAME)
        assertEquals(
            "the two-line row at 100 percent text",
            LONG_ROW_HEIGHT_100_DP,
            rowAt100.getUnclippedBoundsInRoot().height.value,
            GROWN_ROW_SLACK_DP,
        )
    }

    /** A result whose name and folder each take two lines keeps the old row height at 200 percent text. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTwoLineResultRowKeepsItsOldHeightAtTwoHundredPercentText() {
        controller.searchHost = SearchHost()
        /** One invented track whose display path holds the long title and parent folder. */
        val longTrack = Track(
            uri = "content://invented/alpha/0",
            displayPath = "$LONG_RESULT_FOLDER/$LONG_RESULT_NAME.mp3",
        )
        /** A second folder keeps the library root from stripping the long parent folder from the path. */
        val otherFolderTrack = Track(uri = "content://invented/beta/0", displayPath = "Other folder/Other song.mp3")
        controller.openLibrary(listOf(longTrack, otherFolderTrack))
        showHost(fontScale = 2f)
        openSearch()
        typeQuery("song title")
        val row = awaitResultRow(LONG_RESULT_NAME)
        assertEquals(
            "the two-line row at 200 percent text",
            LONG_ROW_HEIGHT_200_DP,
            row.getUnclippedBoundsInRoot().height.value,
            GROWN_ROW_SLACK_DP,
        )
    }

    /** In right-to-left reading a highlighted title piece keeps its place in the name and the playing bar stands at the start edge. */
    @Test(timeout = CASE_LIMIT_MS)
    fun rightToLeftKeepsTheHighlightInItsPlaceAndTheBarAtTheStartEdge() {
        controller.searchHost = SearchHost()
        controller.openLibrary(alpha(count = 4))
        controller.playIndex(0)
        showHost(direction = LayoutDirection.Rtl)
        openSearch()
        typeQuery("Tra")
        awaitResultRow("Track 00")
        /** Every title piece node, in the order the page lays the rows and their pieces out. */
        val pieces = composeTestRule.onAllNodesWithTag("title-text", useUnmergedTree = true)
            .fetchSemanticsNodes()
        /** Pixels per logical pixel of this window. */
        val density = composeTestRule.density.density
        // The pieces carry no text semantics of their own, so TalkBack hears the row once (D77). The first row's
        // title line is the topmost one, and its highlighted piece is the narrower of its two pieces: the query
        // "Tra" against the rest of the invented name "Track 00".
        /** Top edge in window pixels of the topmost title line. */
        val firstTitleTop: Float = pieces.minOf { node -> node.boundsInRoot.top }
        /** The first row's two title pieces, highlighted and plain in no stated order. */
        val firstTitlePieces = pieces.filter { node -> node.boundsInRoot.top == firstTitleTop }
        assertTrue("the highlighted piece is drawn: $pieces", firstTitlePieces.size >= 2)
        /** The highlighted piece: the narrower of the first row's title pieces. */
        val highlighted = firstTitlePieces.minBy { node -> node.boundsInRoot.width }
        /** The plain piece after the highlight. */
        val plain = firstTitlePieces.maxBy { node -> node.boundsInRoot.width }
        /** Left edge in dp of the highlighted piece. */
        val highlightedLeft: Float = highlighted.boundsInRoot.left / density
        /** Left edge in dp of the plain piece after the highlight. */
        val plainLeft: Float = plain.boundsInRoot.left / density
        assertTrue(
            "the highlighted piece stands before the plain piece in right-to-left reading",
            highlightedLeft < plainLeft,
        )
        /** The playing bar of the current track's row, empty while the page draws none. */
        val bars = composeTestRule.onAllNodesWithTag("current-bar", useUnmergedTree = true).fetchSemanticsNodes()
        assertTrue("the playing bar is drawn", bars.isNotEmpty())
        /** Width of the window in dp, which the bar's right edge must sit inside. */
        val rootWidth = composeTestRule.onRoot().fetchSemanticsNode().boundsInRoot.width / density
        assertTrue(
            "the playing bar stands at the start edge in right-to-left reading",
            bars.any { node -> node.boundsInRoot.right / density > rootWidth - 16f },
        )
    }

    /** In right-to-left reading Back moves to the end edge of the header. */
    @Test(timeout = CASE_LIMIT_MS)
    fun rightToLeftMirrorsTheHeader() {
        controller.openLibrary(alpha(count = 3))
        showHost(direction = LayoutDirection.Rtl)
        openSearch()
        val rootWidth = composeTestRule.onRoot().fetchSemanticsNode().boundsInRoot.width
        val back = composeTestRule.onNodeWithContentDescription(SEARCH_BACK_LABEL).fetchSemanticsNode().boundsInRoot
        assertTrue("Back stands on the end side: ${back.left}", back.left > rootWidth / 2f)
    }

    /** A recreation keeps the query and the caret the person placed in the middle of it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRecreatedActivityKeepsTheQueryAndCaretInTheField() {
        controller.searchHost = SearchHost()
        controller.openLibrary(alpha(count = 4))
        /** Restores Compose state the way a recreated activity does. */
        val restoration = StateRestorationTester(composeTestRule)
        restoration.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        openSearch()
        typeQuery("lan")
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL)
            .performTextInputSelection(TextRange(0))
        composeTestRule.waitForIdle()
        restoration.emulateSavedInstanceStateRestore()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).performTextInput("x")
        composeTestRule.waitForIdle()
        /** Edit box Android gives TalkBack after the recreation and one typed letter. */
        val box = talkBackNodes(rootView())
            .filter { node -> node.info.className?.toString() == "android.widget.EditText" }.single()
        assertEquals("the caret stayed at the start of the kept query", "xlan", box.info.text?.toString())
    }

    /** Unfinished input-method letters show in the field and wait until the keyboard commits them. */
    @Test(timeout = CASE_LIMIT_MS)
    fun composingTextShowsUntilTheInputMethodCommitsIt() {
        controller.openLibrary(alpha(count = 3))
        /** Input method session attached to the query field. */
        val session: SearchInputMethodSession = showHostWithInputMethod()
        openSearch()
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) { session.connection != null }
        /** Connection the query field opened. */
        val connection = checkNotNull(session.connection)
        composeTestRule.runOnUiThread { connection.setComposingText("ni", 1) }
        composeTestRule.waitForIdle()
        /** Edit box Android gives TalkBack. */
        val composingBox = talkBackNodes(rootView())
            .filter { node -> node.info.className?.toString() == "android.widget.EditText" }.single()
        assertEquals("unfinished letters show in the field", "ni", composingBox.info.text?.toString())
        composeTestRule.runOnUiThread { connection.commitText("你", 1) }
        composeTestRule.waitForIdle()
        /** Edit box after the commit. */
        val committedBox = talkBackNodes(rootView())
            .filter { node -> node.info.className?.toString() == "android.widget.EditText" }.single()
        assertEquals("the committed letter grows the field", "你", committedBox.info.text?.toString())
    }

    /** At 200 percent text the empty prompt still ends above a 300 dp keyboard. */
    @Test(timeout = CASE_LIMIT_MS)
    fun emptyStateStaysAboveTheKeyboardAtTwoHundredPercentText() {
        showHost(fontScale = 2f)
        openSearch()
        /** Pixels per logical pixel of this window. */
        val density = composeTestRule.density.density
        /** Height in pixels of the invented 300 dp keyboard. */
        val keyboardPx = (300f * density).toInt()
        composeTestRule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                rootView(),
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.ime(), Insets.of(0, 0, 0, keyboardPx))
                    .setVisible(WindowInsetsCompat.Type.ime(), true)
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
        /** Height of the root in logical pixels. */
        val rootHeight = composeTestRule.onRoot().getUnclippedBoundsInRoot().height.value
        /** Bounds of the prompt's support line. */
        val detail = composeTestRule.onAllNodesWithTag("status-detail-text", useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot()
        assertTrue(
            "the prompt ends above the keyboard: ${detail.bottom.value} against ${rootHeight - 300f}",
            detail.bottom.value <= rootHeight - 300f + 0.5f,
        )
    }

    /** A lying fold moves the status block's lines out of its band on the real host. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLyingFoldMovesTheStatusTextOffItsBand() {
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        reportFolds(reports)
        controller.openLibrary(alpha(count = 3))
        showHost()
        openSearch()
        /** First status line box before any fold. */
        val placed = composeTestRule.onAllNodesWithTag("status-title-text", useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot()
        /** Pixels per logical pixel of this window. */
        val density = composeTestRule.density.density
        /** Middle of the drawn status title in root pixels, where the reported fold crosses it. */
        val middlePx = ((placed.top + placed.bottom) / 2f).value * density
        /** Top edge in root pixels of the horizontal fold across the middle of the title. */
        val foldTopPx = (middlePx - 12f).toInt()
        /** Bottom edge in root pixels of that horizontal fold. */
        val foldBottomPx = (middlePx + 12f).toInt()
        /** The horizontal fold the platform reports across the title. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, foldTopPx, 2000, foldBottomPx)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(fold))
        composeTestRule.waitForIdle()
        /** Middle of the reported fold in logical pixels. */
        val centreDp = (foldTopPx + foldBottomPx) / 2f / density
        /** The physical crease floor in logical pixels. */
        val floorDp = CREASE_FLOOR_WIDTH_PX / density
        /** Half of the taller of the physical floor and the reported fold band in logical pixels. */
        val halfDp = maxOf(floorDp, (foldBottomPx - foldTopPx) / density) / 2f
        /** Top of the widened band in logical pixels, rounded as the Fold global rounds it. */
        val topDp = floor(centreDp - halfDp)
        /** Bottom of the widened band in logical pixels, rounded as the Fold global rounds it. */
        val bottomDp = ceil(centreDp + halfDp)
        for (tag in listOf("status-title-text", "status-detail-text")) {
            for (node in composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true).fetchSemanticsNodes()) {
                /** Bounds in logical pixels of one drawn line after the fold arrived. */
                val bounds = node.boundsInRoot
                /** Top edge in logical pixels. */
                val top = bounds.top / density
                /** Bottom edge in logical pixels. */
                val bottom = bounds.bottom / density
                assertTrue(
                    "$tag at $top..$bottom lies on the fold band $topDp..$bottomDp",
                    bottom <= topDp + 0.5f || top >= bottomDp - 0.5f,
                )
            }
        }
    }

    /** A lying fold moves the result lines out of its band on the real host. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLyingFoldMovesResultTextOffItsBand() {
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        reportFolds(reports)
        controller.searchHost = SearchHost()
        controller.openLibrary(alpha(count = 4))
        showHost()
        openSearch()
        typeQuery("Track 02")
        awaitResultRow("Track 02")
        /** First title line box before any fold. */
        val placed = composeTestRule.onAllNodesWithTag("title-text", useUnmergedTree = true)[0]
            .getUnclippedBoundsInRoot()
        /** Pixels per logical pixel of this window. */
        val density = composeTestRule.density.density
        /** Middle of the drawn title in root pixels, where the reported fold crosses it. */
        val middlePx = ((placed.top + placed.bottom) / 2f).value * density
        /** Top edge in root pixels of the horizontal fold across the middle of the title. */
        val foldTopPx = (middlePx - 12f).toInt()
        /** Bottom edge in root pixels of that horizontal fold. */
        val foldBottomPx = (middlePx + 12f).toInt()
        /** The horizontal fold the platform reports across the title. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, foldTopPx, 2000, foldBottomPx)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(fold))
        composeTestRule.waitForIdle()
        /** Middle of the reported fold in logical pixels. */
        val centreDp = (foldTopPx + foldBottomPx) / 2f / density
        /** The physical crease floor in logical pixels. */
        val floorDp = CREASE_FLOOR_WIDTH_PX / density
        /** Half of the taller of the physical floor and the reported fold band in logical pixels. */
        val halfDp = maxOf(floorDp, (foldBottomPx - foldTopPx) / density) / 2f
        /** Top of the widened band in logical pixels, rounded as the Fold global rounds it. */
        val topDp = floor(centreDp - halfDp)
        /** Bottom of the widened band in logical pixels, rounded as the Fold global rounds it. */
        val bottomDp = ceil(centreDp + halfDp)
        for (tag in listOf("title-text", "parent-text")) {
            for (node in composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true).fetchSemanticsNodes()) {
                /** Bounds in logical pixels of one drawn line after the fold arrived. */
                val bounds = node.boundsInRoot
                /** Top edge in logical pixels. */
                val top = bounds.top / density
                /** Bottom edge in logical pixels. */
                val bottom = bounds.bottom / density
                assertTrue(
                    "$tag at $top..$bottom lies on the fold band $topDp..$bottomDp",
                    bottom <= topDp + 0.5f || top >= bottomDp - 0.5f,
                )
            }
        }
    }

    /** An upright fold keeps Search text clear of the crease on the wide screen. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun anUprightFoldKeepsSearchTextClearOfTheCrease() {
        /** Width of the unfolded inner display in pixels. */
        val widthPx = (851 * PIXELS_PER_DP).toInt()
        /** Middle of the unfolded inner display in pixels. */
        val centrePx = widthPx / 2
        /** Width of one reported vertical crease in pixels. */
        val creasePx = 12
        /** The vertical fold the platform reports at the middle of the window. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect =
                AndroidRect(centrePx - creasePx / 2, 0, centrePx + creasePx / 2, 2100)
            override val isSeparating: Boolean = false
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.NONE
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.VERTICAL
            override val state: FoldingFeature.State = FoldingFeature.State.FLAT
        }
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(listOf(fold)))
        reportFolds(reports)
        controller.openLibrary(alpha(count = 3))
        showHost()
        openSearch()
        /** Half the total clearance the crease keeps between the panes' text, in pixels. */
        val clearancePx = maxOf(CREASE_FLOOR_WIDTH_PX, creasePx.toFloat()) / 2f
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).fetchSemanticsNode().let { field ->
            assertTrue(
                "query field starts at ${field.boundsInRoot.left}, inside the crease clearance " +
                    "${centrePx + clearancePx}",
                field.boundsInRoot.left >= centrePx + clearancePx - 1f,
            )
        }
    }

    /** With animator animations off, Search still opens, finds a result and leaves by Back. */
    @Test(timeout = CASE_LIMIT_MS)
    fun reducedMotionSearchesAndReturnsToThePlayer() {
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        controller.searchHost = SearchHost()
        controller.openLibrary(alpha(count = 4))
        showHost()
        openSearch()
        typeQuery("Track 02")
        awaitResultRow("Track 02")
        composeTestRule.onNodeWithContentDescription(SEARCH_BACK_LABEL).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasSetTextAction() and hasContentDescription(SEARCH_FIELD_LABEL))
            .assertDoesNotExist()
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL).assertExists()
    }

    /** Arrow keys move the highlight through the results while the field keeps typing and Enter opens the ring. */
    @Test(timeout = CASE_LIMIT_MS)
    fun arrowKeysMoveThroughTheResultsAndEnterOpensTheRingedOne() {
        controller.searchHost = SearchHost()
        controller.openLibrary(alpha(count = 8))
        showHost()
        openSearch()
        typeQuery("Track 0")
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(resultRowMatcher("Track 0")).fetchSemanticsNodes().size >= 2
        }
        val rows: List<SemanticsNode> = composeTestRule.onAllNodes(resultRowMatcher("Track 0"))
            .fetchSemanticsNodes().sortedBy { node -> node.boundsInRoot.top }
        val secondWords: String = spokenWordsOf(rows[1])
        val secondNumber: Int = Regex("Track (\\d+)").find(secondWords)?.groupValues?.get(1)?.toInt()
            ?: error("second row names no track: $secondWords")
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).performKeyInput {
            pressKey(Key.DirectionDown)
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).performKeyInput {
            pressKey(Key.Enter)
        }
        composeTestRule.waitForIdle()
        assertEquals("Enter opened the ringed result", secondNumber, controller.uiState.currentIndex)
    }
}
