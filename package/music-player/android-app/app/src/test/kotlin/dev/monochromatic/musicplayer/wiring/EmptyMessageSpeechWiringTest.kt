// The empty player's message in the accessibility nodes Android gives TalkBack: one reachable stop between the
// header and the buttons, for every state that draws it, not only in the merged Compose semantics tree.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Rect
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.TrackListMessage
import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.core.tieShortWords
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.spokenMessage
import dev.monochromatic.musicplayer.trackListMessage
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

/** Spoken name of the top bar's Settings button, whose bounds end the header above the message. */
private const val SETTINGS_BUTTON_NAME: String = "Settings"

/** Folder name given to the folder states' messages. */
private const val MESSAGE_FOLDER_NAME: String = "Albums"

/** Bounds of an Android accessibility node, in screen pixels. */
private fun boundsOf(info: AccessibilityNodeInfo): Rect {
    val bounds = Rect()
    info.getBoundsInScreen(bounds)
    return bounds
}

/** The Compose view whose accessibility node provider Android asks for the nodes TalkBack walks. */
private fun composeView(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule): View {
    val root = rule.onRoot().fetchSemanticsNode()
    return (root.root as ViewRootForTest).view
}

/** The nodes Android gives TalkBack for [view], including virtual children. */
private fun nodesOf(view: View): List<TalkBackNode> = talkBackNodes(view)

/** Checks that one drawn message stands as one reachable TalkBack stop between the header and its buttons. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class EmptyMessageSpeechWiringTest {
    /** Compose test rule that hosts the player host. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Controller over a test engine with no tracks, so the placeholder stands where the list would. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Message the host is handed, changed as the page's owner changes it. */
    private var message: TrackListMessage? by mutableStateOf(null)

    /** Saves the track-row template the host reads rows through before anything draws. */
    @Before
    fun saveTemplate() {
        NotificationQuestion.answered()
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
    }

    /** Draws the real player host over the controller, with no library loaded and no folder open. */
    private fun show() {
        composeTestRule.setContent {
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
        composeTestRule.waitForIdle()
        composeTestRule.runOnIdle { controller.openLibrary(emptyList()) }
        composeTestRule.waitForIdle()
    }

    /** Message of [state] with the invented folder and buttons that record nothing. */
    private fun messageOf(state: FirstRunState): TrackListMessage = trackListMessage(
        state = state,
        folderName = MESSAGE_FOLDER_NAME,
        onAllowAccess = {},
        onOpenFolder = {},
    )

    /**
     * Every message that uses the placeholder stands in Android's node tree as one screen-reader-focusable
     * heading and live region, carries no child stop, and lies between the header and its first button.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun everyMessageIsOneTalkBackStopBetweenTheTopBarAndItsButtons() {
        show()
        val view: View = composeView(composeTestRule)
        var messageId: Int? = null
        for (state in FirstRunState.entries) {
            val shown: TrackListMessage = messageOf(state)
            composeTestRule.runOnIdle { message = shown }
            composeTestRule.waitForIdle()
            val spoken: String = spokenMessage(shown.copy)
            val nodes: List<TalkBackNode> = nodesOf(view)
            val carrying: List<TalkBackNode> = nodes.filter { node ->
                node.info.contentDescription?.toString() == spoken ||
                    node.info.text?.toString() == spoken
            }
            assertEquals("$state carries the message on one node", 1, carrying.size)
            val node: TalkBackNode = carrying.single()
            val info: AccessibilityNodeInfo = node.info
            if (messageId == null) {
                messageId = node.id
            }
            assertEquals("$state keeps the live element's identity", messageId, node.id)
            assertEquals("$state gives the whole message as its name", spoken, info.contentDescription?.toString())
            assertTrue("$state is one screen-reader-focusable stop", info.isScreenReaderFocusable)
            assertTrue("$state is marked as a heading", info.isHeading)
            assertEquals(
                "$state stays a polite live region",
                View.ACCESSIBILITY_LIVE_REGION_POLITE,
                info.liveRegion,
            )
            assertEquals("$state has no child stop", 0, info.childCount)
            assertTrue("$state is visible to the user", info.isVisibleToUser)
            assertTrue("$state is important for accessibility", info.isImportantForAccessibility)
            val title: String = tieShortWords(shown.copy.title)
            val body: String = tieShortWords(shown.copy.body)
            assertFalse(
                "$state exposes no separate title stop",
                nodes.any { other -> other.info.text?.toString() == title },
            )
            assertFalse(
                "$state exposes no separate sentence stop",
                nodes.any { other -> other.info.text?.toString() == body },
            )
            val messageBounds: Rect = boundsOf(info)
            val header: List<TalkBackNode> = nodes.filter { other ->
                other.info.contentDescription?.toString() == SETTINGS_BUTTON_NAME
            }
            assertEquals("$state has one header Settings control", 1, header.size)
            val headerBounds: Rect = boundsOf(header.single().info)
            assertTrue(
                "$state message at $messageBounds starts below the header at $headerBounds",
                messageBounds.top >= headerBounds.bottom,
            )
            val primary: List<TalkBackNode> = nodes.filter { other ->
                other.info.text?.toString() == shown.copy.primaryAction ||
                    other.info.contentDescription?.toString() == shown.copy.primaryAction
            }
            assertEquals("$state has one primary button label", 1, primary.size)
            val primaryBounds: Rect = boundsOf(primary.single().info)
            assertTrue(
                "$state message at $messageBounds ends above its first button at $primaryBounds",
                messageBounds.bottom <= primaryBounds.top,
            )
        }
    }
}
