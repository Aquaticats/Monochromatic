// What:     `package dev.monochromatic.musicplayer.wiring` places this case beside the other cases that render the real
//           player host.
// Why:      Whether an empty area is a stop for a screen reader, Tab or a switch is decided by what the real host
//           composes.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import androidx.compose.ui.test.*` brings in the rule, the matchers that describe nodes, and the key press.
// Why:      The case counts the nodes inside the folder picker and walks the screen with Tab.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, hasAnyAncestor, hasTestTag, isFocused, pressKey } from "compose/ui/test";
// ```
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey

// What:     Imports that switch the composition to keyboard input and name the Tab key and the semantics keys.
// Why:      A button takes keyboard focus only in keyboard input, and the test rule starts in touch input.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent: a browser button takes focus however the person last used the page.
// ```
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull

// What:     `import androidx.compose.material3.MaterialTheme` provides the theme roles the host draws with.
// Why:      The host reads its colours from the theme, so the case renders it inside one as the activity does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import dev.monochromatic.musicplayer.*` brings in the host, the controller, a track and the picker's tag.
// Why:      The case drives the production host, so it names its own declarations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerHost, PlayerController, ReportingAudioEngine, FOLDER_PICKER_TAG } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FOLDER_PICKER_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.playerHost

// What:     `import org.junit.*` and the Robolectric imports bring in the assertion, the rule, the test annotations and
//           the runner that lets the case run on the computer.
// Why:      The case needs an Android framework without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule, RobolectricRunner } from "test";
// ```
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Renders [playerHost] unfolded and asserts that an area is a stop only while it holds something. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w852dp-h883dp-xhdpi")
class EmptyFolderAreasWiringTest {
    /** Compose test rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Controller over a test engine, which owns the library the host draws. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Input-mode manager of the rendered host, captured when it composes. */
    private lateinit var inputModes: InputModeManager

    // What:     `private fun inPicker(matcher)` counts the nodes inside the folder picker, its own node among them,
    //           that satisfy `matcher`. `and` and `or` join two matchers into one.
    // Why:      A stop can be the picker itself or anything it holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inPicker = (matcher) => screen.queryAll((n) => (isPicker(n) || insidePicker(n)) && matcher(n)).length;
    // ```
    /** Test tags of the folder picker row in the hand-written and generated windows. */
    private val pickerTags: List<String> = listOf(FOLDER_PICKER_TAG, "folder-picker-folded", "folder-picker-unfolded")

    /** Whether [node] or one of its ancestors is the folder picker row. */
    private fun insidePicker(node: androidx.compose.ui.semantics.SemanticsNode): Boolean {
        var current: androidx.compose.ui.semantics.SemanticsNode? = node
        while (current != null) {
            if (current.config.getOrNull(SemanticsProperties.TestTag) in pickerTags) return true
            current = current.parent
        }
        return false
    }

    /** Counts the nodes of the folder picker that satisfy [matcher]. */
    private fun inPicker(matcher: SemanticsMatcher) = composeTestRule.onAllNodes(
        SemanticsMatcher("inside folder picker") { node -> insidePicker(node) } and matcher,
        useUnmergedTree = true,
    )

    // What:     `SemanticsMatcher.keyIsDefined(key)` matches a node that carries that piece of accessibility data.
    // Why:      Focus is what Tab and a switch stop on, and a scroll range is what a screen reader can stop on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stops = [hasFocusState, canRequestFocus, canScroll];
    // ```
    /** What makes a node a place to stop on. */
    private val stopMarks: List<SemanticsMatcher> = listOf(
        SemanticsMatcher.keyIsDefined(SemanticsProperties.Focused),
        SemanticsMatcher.keyIsDefined(SemanticsActions.RequestFocus),
        SemanticsMatcher.keyIsDefined(SemanticsProperties.VerticalScrollAxisRange),
    )

    // What:     `SemanticsMatcher(description) { node -> ... }` makes a matcher from a test of one node.
    //           `getOrNull` reads a piece of accessibility data or nothing, and `?.all` asks every text of it.
    // Why:      No ready matcher says that a node's text holds nothing. TalkBack stops on such a heading, and not on a
    //           plain empty text such as the deck's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const emptyHeading = (n) => n.heading && n.text?.every((t) => t === "") === true;
    // ```
    /** Matches a heading whose text is there and holds no letter. */
    private val emptyHeading = SemanticsMatcher("is a heading of no letters") { node ->
        node.config.contains(SemanticsProperties.Heading) &&
            node.config.getOrNull(SemanticsProperties.Text)?.all { text -> text.text.isEmpty() } == true
    }

    /**
     * Confirms an empty library leaves nothing to stop on in the folder picker, the folders that arrive are there as
     * before, and an emptied library leaves nothing again.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFolderColumnIsAStopOnlyWhileItListsFolders() {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            MaterialTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        for (mark in stopMarks) {
            inPicker(mark).assertCountEquals(0)
        }
        // A heading of no letters is still an element a screen reader stops on, with nothing to say.
        composeTestRule.onAllNodes(emptyHeading, useUnmergedTree = true).assertCountEquals(0)
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
        composeTestRule.waitForIdle()
        /** The node the first Tab of a first start lands on. */
        val first = composeTestRule.onAllNodes(isFocused()).fetchSemanticsNodes().single()
        assertTrue(
            "the first stop says what it is: ${first.config}",
            first.config.contains(SemanticsProperties.Text) ||
                first.config.contains(SemanticsProperties.ContentDescription),
        )
        composeTestRule.runOnIdle {
            controller.openLibrary(listOf(Track(uri = "content://media/1", displayPath = "Alpha/Track 1.mp3")))
        }
        composeTestRule.waitForIdle()
        /** The rail and the names list, each one stop (D106). */
        val lists = 2
        inPicker(stopMarks[2]).assertCountEquals(lists)
        composeTestRule.runOnIdle { controller.openLibrary(emptyList()) }
        composeTestRule.waitForIdle()
        for (mark in stopMarks) {
            inPicker(mark).assertCountEquals(0)
        }
    }
}
