// Wiring cases of the Search page through the real player host: what a listener can see, press, hear and reach by
// keyboard, rendered under Robolectric over a controller with a fake engine and invented tracks.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.SemanticsMatcher
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodes
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SearchHost
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.SEARCH_FIELD_LABEL
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.After
import org.junit.Assert.assertEquals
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

    /** Closes the Search service the test started. */
    @After
    fun closeSearch() {
        controller.searchHost?.close()
        controller.searchHost = null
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

    /** Row label from the words TalkBack receives for [node]. */
    private fun spokenWordsOf(node: SemanticsNode): String {
        val texts = node.config.getOrNull(SemanticsProperties.Text)?.joinToString(separator = " ").orEmpty()
        val descriptions = node.config.getOrNull(SemanticsProperties.ContentDescription)
            ?.joinToString(separator = " ").orEmpty()
        return "$texts $descriptions"
    }

    /** Arrow keys move the highlight through the results while the field keeps typing, and Enter opens the ringed row. */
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
