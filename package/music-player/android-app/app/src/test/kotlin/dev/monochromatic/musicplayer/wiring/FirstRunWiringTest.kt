// Wiring cases of the first start, rendered through the real player host under Robolectric: the shared FirstRunPane
// draws the message and both buttons, a real click and the keyboard activate each, TalkBack meets the message before
// its buttons, and every state speaks its message once.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.TrackListMessage
import dev.monochromatic.musicplayer.core.ALLOW_ACCESS_LABEL
import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.OPEN_FOLDER_LABEL
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.spokenMessage
import dev.monochromatic.musicplayer.trackListMessage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Renders the real host and checks the shared first-start pane through what a listener meets. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class FirstRunWiringTest {
    /** Hosts the composition in a plain activity. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Controller over a fake engine with no tracks. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Message the host is handed, changed as the screen's owner changes it. */
    private var message: TrackListMessage? by mutableStateOf(null)

    /** Presses of each button, in order. */
    private val presses: MutableList<String> = mutableListOf()

    /** Input-mode manager of the rendered host. */
    private lateinit var inputModes: InputModeManager

    @Before
    fun saveTemplate() {
        NotificationQuestion.answered()
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
    }

    /** Builds the message of [state] with recording callbacks. */
    private fun messageOf(state: FirstRunState): TrackListMessage = trackListMessage(
        state = state,
        folderName = "Albums",
        onAllowAccess = { presses += ALLOW_ACCESS_LABEL },
        onOpenFolder = { presses += OPEN_FOLDER_LABEL },
    )

    /** Draws the real player host with the current message. */
    private fun show() {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = {},
                    firstRunMessage = message,
                    libraryName = libraryDisplayName(null),
                    folderOpen = false,
                )
            }
        }
        composeTestRule.runOnIdle { controller.openLibrary(emptyList()) }
        composeTestRule.waitForIdle()
    }

    /** Presses each button of the declined message by a real click and reads the recorded actions. */
    @Test
    fun aRealClickPressesEachButtonOfTheSharedPane() {
        show()
        val shown: TrackListMessage = messageOf(FirstRunState.DECLINED)
        composeTestRule.runOnIdle { message = shown }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("words", useUnmergedTree = true).assertIsDisplayed()
        composeTestRule.onNodeWithContentDescription(ALLOW_ACCESS_LABEL).performClick()
        composeTestRule.onNodeWithContentDescription(OPEN_FOLDER_LABEL).performClick()
        composeTestRule.waitForIdle()
        assertEquals(listOf(ALLOW_ACCESS_LABEL, OPEN_FOLDER_LABEL), presses)
    }

    /** Tab reaches each button and Enter presses it. */
    @Test
    fun theKeyboardReachesAndPressesEachButton() {
        show()
        composeTestRule.runOnIdle { message = messageOf(FirstRunState.DECLINED) }
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        for (label in listOf(ALLOW_ACCESS_LABEL, OPEN_FOLDER_LABEL)) {
            var reached = false
            for (press in 1..30) {
                composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
                composeTestRule.waitForIdle()
                val focused = composeTestRule.onAllNodes(isFocused()).fetchSemanticsNodes()
                val spoken = focused.flatMap { node ->
                    node.config.getOrElse(SemanticsProperties.Text) { emptyList() }.map { text -> text.text } +
                        node.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() }
                }
                if (label in spoken) {
                    reached = true
                    break
                }
            }
            assertTrue("Tab never reached $label", reached)
            composeTestRule.onRoot().performKeyInput { pressKey(Key.Enter) }
            composeTestRule.waitForIdle()
        }
        assertEquals(listOf(ALLOW_ACCESS_LABEL, OPEN_FOLDER_LABEL), presses)
    }

    /** TalkBack meets the message heading before the primary and secondary buttons. */
    @Test
    fun talkBackMeetsTheMessageBeforeItsButtons() {
        show()
        val shown: TrackListMessage = messageOf(FirstRunState.DECLINED)
        composeTestRule.runOnIdle { message = shown }
        composeTestRule.waitForIdle()
        val view = (composeTestRule.onRoot().fetchSemanticsNode().root as androidx.compose.ui.platform.ViewRootForTest).view
        val nodes = readingOrderTalkBackNodes(view)
        val spoken = spokenMessage(shown.copy)
        val messageIndex = nodes.indexOfFirst { node ->
            node.info.contentDescription?.toString() == spoken || node.info.text?.toString() == spoken
        }
        val primaryIndex = nodes.indexOfFirst { node ->
            node.info.text?.toString() == ALLOW_ACCESS_LABEL || node.info.contentDescription?.toString() == ALLOW_ACCESS_LABEL
        }
        val secondaryIndex = nodes.indexOfFirst { node ->
            node.info.text?.toString() == OPEN_FOLDER_LABEL || node.info.contentDescription?.toString() == OPEN_FOLDER_LABEL
        }
        assertTrue(
            "the message is in the TalkBack tree: " + nodes.joinToString(" | ") { node ->
                "text=" + node.info.text + " desc=" + node.info.contentDescription
            },
            messageIndex >= 0,
        )
        assertTrue("the primary button is in the TalkBack tree", primaryIndex >= 0)
        assertTrue("the secondary button is in the TalkBack tree", secondaryIndex >= 0)
        assertTrue(
            "TalkBack order message=$messageIndex primary=$primaryIndex secondary=$secondaryIndex",
            messageIndex < primaryIndex && primaryIndex < secondaryIndex,
        )
    }

    /** Returns the nodes Android gives TalkBack, in the order the provider lists them. */
    private fun readingOrderTalkBackNodes(view: View): List<TalkBackNode> {
        val provider = view.accessibilityNodeProvider ?: error("the Compose view has no accessibility node provider")
        val found: MutableList<TalkBackNode> = mutableListOf()
        val seen: MutableSet<Int> = mutableSetOf()
        val pending: ArrayDeque<Int> = ArrayDeque(listOf(-1))
        while (pending.isNotEmpty()) {
            val id: Int = pending.removeFirst()
            if (!seen.add(id)) {
                continue
            }
            val info: android.view.accessibility.AccessibilityNodeInfo =
                provider.createAccessibilityNodeInfo(id) ?: continue
            found += TalkBackNode(id, info)
            for (index in 0 until info.childCount) {
                val packed: Long = info.javaClass
                    .getMethod("getChildId", Integer.TYPE)
                    .invoke(info, index) as Long
                pending.addLast((packed ushr (Long.SIZE_BITS - Int.SIZE_BITS)).toInt())
            }
        }
        return found
    }

    /** Every state draws the same message once and its buttons. */
    @Test
    fun everyStateSaysOneMessageOnce() {
        show()
        for (state in FirstRunState.entries) {
            val shown = messageOf(state)
            composeTestRule.runOnIdle { message = shown }
            composeTestRule.waitForIdle()
            val spoken = spokenMessage(shown.copy)
            val matching = composeTestRule.onAllNodes(
                androidx.compose.ui.test.hasContentDescription(spoken) or
                    androidx.compose.ui.test.hasText(spoken),
            ).fetchSemanticsNodes()
            assertEquals("$state speaks its message once", 1, matching.size)
            val labels = listOfNotNull(shown.copy.primaryAction, shown.copy.secondaryAction)
            for (label in labels) {
                assertEquals(
                    "$state draws $label once",
                    1,
                    composeTestRule.onAllNodesWithContentDescription(label).fetchSemanticsNodes().size,
                )
            }
        }
    }
}
