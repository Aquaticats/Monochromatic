// Wiring cases of the wide Settings page's Tab order: each generated page stands in the right pane beside the
// hand-written Settings list, so Tab must reach the list's last row, enter the page, and leave the page back into the
// list. The cases render the real host under Robolectric.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.Density
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.LICENSES_TITLE
import dev.monochromatic.musicplayer.core.PERMISSIONS_TITLE
import dev.monochromatic.musicplayer.core.TEXT_SIZE_TITLE
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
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

/** Pane title of the wide Settings list, set by settingsPaneRow. */
private const val SETTINGS_LIST_PANE: String = "Settings list"

/** Pane title of the wide Settings editor, set by settingsPaneRow. */
private const val SETTINGS_EDITOR_PANE: String = "Settings editor"

/** Bound on Tab presses from the first page stop until focus returns to the list. */
private const val MAX_TABS_OUT_OF_PAGE: Int = 40

/** Small invented notice text that the generated Licenses page can draw. */
private const val INVENTED_NOTICES: String = "Invented notice line for the invented player.\n"

/** Renders the real host and checks Tab crosses between the wide Settings list and its right-pane page. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = INNER_PANEL)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SettingsPaneTabWiringTest {
    // What: `composeTestRule` hosts the real player host in an activity.
    // Why: the wide Settings page and its generated pane are drawn by the production host.
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    // What: `engine` reports playing changes the way the real engine does.
    // Why: the controller needs an engine without touching audio hardware.
    private val engine = ReportingAudioEngine()

    // What: `controller` is the player controller over the fake engine.
    // Why: the host draws the real Settings list over this controller.
    private val controller = PlayerController(engine)

    // What: `context` is the application context whose preferences hold the settings.
    // Why: each case starts from the same fresh install settings.
    private val context: Context = ApplicationProvider.getApplicationContext()

    // What: `inputModes` switches the composition into keyboard input.
    // Why: the focus ring and Tab walk belong to keyboard input.
    private lateinit var inputModes: InputModeManager

    // What: `resetProcessState` prepares the app's process-wide settings before each case.
    // Why: a previous case must not leave a template, notification question or sweep running.
    @Before
    fun resetProcessState() {
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        NotificationQuestion.answered()
    }

    // What: `closeState` ends the notification question after each case.
    // Why: the Permissions page asks questions that later cases must not see.
    @After
    fun closeState() {
        NotificationQuestion.answered()
    }

    // What: `showHost()` draws the production player host at the wide window and waits for it.
    // Why: the test acts on the real Settings list and generated right pane.
    private fun showHost() {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            // The inherited density whose font scale stays at the test's ordinary text size.
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, 1f),
            ) {
                playerTheme {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                        readLicenseNotices = { _ -> INVENTED_NOTICES },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    // What: `hasAncestorPaneTitle(node, title)` checks whether a node or an ancestor carries a pane title.
    // Why: each wide Settings pane names itself so the test can tell the list from the page beside it.
    private fun hasAncestorPaneTitle(
        node: SemanticsNode,
        title: String,
    ): Boolean {
        // The node under test, moving up the semantics tree.
        var current: SemanticsNode? = node
        while (current != null) {
            if (current.config.getOrNull(SemanticsProperties.PaneTitle) == title) {
                return true
            }
            current = current.parent
        }
        return false
    }

    // What: `focusedNode()` returns the one semantics node that holds keyboard focus.
    // Why: every Tab press must leave the keyboard on one control the listener can see.
    private fun focusedNode(): SemanticsNode {
        // All nodes Compose reports as focused.
        val focused = composeTestRule.onAllNodes(isFocused()).fetchSemanticsNodes()
        assertEquals("one control holds focus", 1, focused.size)
        return focused.single()
    }

    // What: `pressTab()` presses and releases Tab at the window root.
    // Why: that is the real key a keyboard user presses to move on.
    private fun pressTab() {
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
    }

    // What: `dumpFocus(label)` writes the focused node and its ancestors plus the Settings nodes and pane titles.
    // Why: the failing case says the focused node is not in the Settings list; the dump says whether the list stands
    // and which pane titles the tree holds.
    private fun dumpFocus(label: String) {
        // What: `out` collects the focused node's ancestor chain and the list and pane-title nodes for one moment.
        // Why: a reader compares the moments before and after End to see whether the list left or was remade.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out: string[] = [`==== ${label} ====`];
        // ```
        val out = StringBuilder("==== $label ====\n")
        composeTestRule.onAllNodes(isFocused()).fetchSemanticsNodes().forEach { node ->
            var current: SemanticsNode? = node
            while (current != null) {
                out.append(
                    "focus id=${current.id} tag=${current.config.getOrNull(SemanticsProperties.TestTag)} " +
                        "desc=${current.config.getOrNull(SemanticsProperties.ContentDescription)} " +
                        "pane=${current.config.getOrNull(SemanticsProperties.PaneTitle)}\n",
                )
                current = current.parent
            }
        }
        val settingsNodes = composeTestRule.onAllNodes(hasContentDescription("Settings"), useUnmergedTree = true)
            .fetchSemanticsNodes()
        out.append("settings nodes=${settingsNodes.map { node -> node.id }}\n")
        fun visit(node: SemanticsNode, depth: Int) {
            val pane = node.config.getOrNull(SemanticsProperties.PaneTitle)
            if (pane != null) {
                out.append("pane id=${node.id} depth=$depth title=$pane\n")
            }
            node.children.forEach { child -> visit(child, depth + 1) }
        }
        visit(composeTestRule.onRoot(useUnmergedTree = true).fetchSemanticsNode(), 0)
        val path: String? = System.getenv("TREE_DUMP_PATH")
        if (path != null) {
            java.io.File(path).appendText(out.toString())
        } else {
            println(out.toString())
        }
    }

    // What: `assertTabEntersThePageAndLeavesIt(openPage)` walks from the list's last row into the page and out again.
    // Why: a generated pane embedded beside the list must not trap Tab, and Tab from the list must reach its stops.
    private fun assertTabEntersThePageAndLeavesIt(openPage: () -> Unit) {
        showHost()
        composeTestRule.openSettings()
        composeTestRule.useKeyboard(inputModes)
        openPage()
        composeTestRule.waitForIdle()
        dumpFocus("after open")
        // The generated Settings list is one keyboard stop; End puts its ring on the last row before the right pane.
        val settingsList = composeTestRule.onNode(hasContentDescription("Settings"))
        settingsList.requestFocus()
        composeTestRule.waitForIdle()
        settingsList.performKeyInput { pressKey(Key.MoveEnd) }
        composeTestRule.waitForIdle()
        dumpFocus("after End")
        assertTrue("the last row stands in the Settings list", hasAncestorPaneTitle(focusedNode(), SETTINGS_LIST_PANE))
        pressTab()
        composeTestRule.waitForIdle()
        assertTrue("Tab enters the page from the list", hasAncestorPaneTitle(focusedNode(), SETTINGS_EDITOR_PANE))
        // Number of Tab presses made while looking for the way back to the list.
        var tabs = 0
        // Whether a Tab press has left the Settings editor pane.
        var leftPage = false
        // Whether a Tab press has returned focus to the Settings list.
        var returnedToList = false
        while (tabs < MAX_TABS_OUT_OF_PAGE) {
            pressTab()
            composeTestRule.waitForIdle()
            tabs += 1
            // The focused control after this Tab press.
            val now = focusedNode()
            if (!hasAncestorPaneTitle(now, SETTINGS_EDITOR_PANE)) {
                leftPage = true
            }
            if (hasAncestorPaneTitle(now, SETTINGS_LIST_PANE)) {
                returnedToList = true
                break
            }
        }
        assertTrue("Tab leaves the page", leftPage)
        assertTrue("Tab leaves the page back into the Settings list", returnedToList)
    }

    // What: `tabEntersAndLeavesThePermissionsPage` checks the generated Permissions page in the right pane.
    // Why: its two permission rows must be reachable from the list and Tab must leave them again.
    @Test(timeout = CASE_LIMIT_MS)
    fun tabEntersAndLeavesThePermissionsPage() {
        assertTabEntersThePageAndLeavesIt {
            composeTestRule.onNode(
                hasContentDescription(PERMISSIONS_TITLE) and hasClickAction(),
            ).performScrollTo().performClick()
        }
    }

    // What: `tabEntersAndLeavesTheTextSizePage` checks the generated Text size page in the right pane.
    // Why: its steppers must be reachable from the list and Tab must leave them again.
    @Test(timeout = CASE_LIMIT_MS)
    fun tabEntersAndLeavesTheTextSizePage() {
        assertTabEntersThePageAndLeavesIt {
            composeTestRule.onNode(
                hasContentDescription(TEXT_SIZE_TITLE) and hasClickAction(),
            ).performScrollTo().performClick()
        }
    }

    // What: `tabEntersAndLeavesTheLicensesPage` checks the generated Licenses page in the right pane.
    // Why: its notice list must be reachable from the list and Tab must leave it again.
    @Test(timeout = CASE_LIMIT_MS)
    fun tabEntersAndLeavesTheLicensesPage() {
        assertTabEntersThePageAndLeavesIt {
            composeTestRule.onNode(
                hasContentDescription(LICENSES_TITLE) and hasClickAction(),
            ).performScrollTo().performClick()
            composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
                composeTestRule.onAllNodesWithTag("text-focus", useUnmergedTree = true)
                    .fetchSemanticsNodes().isNotEmpty()
            }
        }
    }
}
