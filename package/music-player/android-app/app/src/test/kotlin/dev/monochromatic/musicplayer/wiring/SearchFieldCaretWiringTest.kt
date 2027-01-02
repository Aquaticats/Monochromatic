// Wiring cases of the generated Search query field's caret, rendered for real under Robolectric in the generated
// window: the query is kept by the host across a fold change, so the field keeps the caret after the kept text and
// typing continues there; the Search shortcut must do the same in its own event, before any later character is read.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases drive the real player host and read its Search field.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     Android's key event and view types dispatch the shortcut and its same-event character.
// Why:      The race cases send the chord and the typed letter before any frame runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyEvent } from "android/view";
// import type { View } from "android/view";
// ```
import android.content.Context
import android.view.KeyEvent as AndroidKeyEvent
import android.view.View

// What:     Compose's test matchers and actions drive the real field through the activity.
// Why:      Every case acts as a listener does and reads the field text and selection back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertIsFocused, assertIsNotFocused, StateRestorationTester, createComposeRule,
//          onNodeWithContentDescription, onRoot, performClick, performKeyInput, performTextInput,
//          performTextInputSelection, pressKey, keyDown, keyUp, requestFocus } from "compose/ui/test";
// ```
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextInputSelection
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextRange

// What:     The app imports name the real host, engine and Search labels.
// Why:      The cases render the production window and find its controls by what TalkBack says.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackHostState, PlayerController, ReportingAudioEngine, SearchHost, SessionStore,
//          SweepProgress, playerHost, playerTheme } from "dev/monochromatic/musicplayer";
// ```
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SearchHost
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.SEARCH_BACK_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_CLEAR_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_FIELD_LABEL
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

// What:     JUnit imports register the rule, assertions, reset hooks and the Robolectric configuration.
// Why:      Each case runs the real Compose host on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { After, Before, Assert, Rule, Test, RunWith, Config } from "junit";
// ```
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Spoken label of the top bar's Search button. */
private const val SEARCH_BUTTON_LABEL: String = "Search music"

// What:     `class SearchFieldCaretWiringTest` groups the cases of the Search field's caret.
// Why:      The field was fed a bare `String`, so its caret lived in state that the other panel's header dropped; the
//           query stayed (it is kept by the host) but typing after a fold change landed before it (D126). The Search
//           shortcut then moved the caret in an effect two frames later, so a character typed right after the chord
//           still landed before the query; the shortcut now acts in its own event.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("Search field caret", () => { /* type, rebuild the header, type again, read the text and the caret */ });
// ```
/** Renders the real host's Search page and asserts where typed text lands after a rebuild or a shortcut press. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = INNER_PANEL)
class SearchFieldCaretWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Application context whose saved settings the host reads. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Controller over a reporting stand-in engine, so no native audio library is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Starts each case with known saved settings, an invented library and a Search host. */
    @Before
    fun setUp() {
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        controller.searchHost = SearchHost()
        controller.openLibrary(alpha(count = 3))
    }

    /** Closes the Search service the test started. */
    @After
    fun closeSearch() {
        controller.searchHost?.close()
        controller.searchHost = null
    }

    /** The real host content the cases render. */
    private fun hostContent(): @androidx.compose.runtime.Composable () -> Unit = {
        playerTheme {
            playerHost(
                controller = controller,
                feedback = FeedbackHostState(),
                onChooseFolder = { },
            )
        }
    }

    /** Shows the real host and waits for its first frames. */
    private fun showHost() {
        composeTestRule.setContent(hostContent())
        composeTestRule.waitForIdle()
    }

    /** Waits until the query field stands in the composition. */
    private fun waitForField() {
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription(SEARCH_FIELD_LABEL) and hasSetTextAction())
                .fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitForIdle()
    }

    /** Opens Search through the top bar's Search button and waits for its field. */
    private fun openSearch() {
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL, useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        waitForField()
    }

    /** The query field node. */
    private fun field() = composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL)

    /** Types [text] into the field at its caret, as a keyboard does, and waits for the frames. */
    private fun type(text: String) {
        field().performTextInput(text)
        composeTestRule.waitForIdle()
    }

    /** Moves the field's caret to [offset], as a tap does, and waits for the frames. */
    private fun placeCaret(offset: Int) {
        field().performTextInputSelection(TextRange(offset))
        composeTestRule.waitForIdle()
    }

    /** The typed query as Android's edit box hands it to TalkBack. */
    private fun fieldText(): String {
        /** The one edit box Android gives TalkBack. */
        val box = talkBackNodes(rootView())
            .filter { node -> node.info.className?.toString() == "android.widget.EditText" }.single()
        return box.info.text?.toString().orEmpty()
    }

    /** Selection of the field as its semantics report it, or null when it reports none. */
    private fun selection(): TextRange? =
        field().fetchSemanticsNode().config.getOrNull(SemanticsProperties.TextSelectionRange)

    /** Root Compose view, which answers accessibility and key requests. */
    private fun rootView(): View {
        /** Root semantics node of the window. */
        val root = composeTestRule.onRoot().fetchSemanticsNode()
        return (root.root as ViewRootForTest).view
    }

    /** Presses Ctrl+F on the node that holds the keyboard. */
    private fun pressSearchShortcut() {
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).performKeyInput {
            keyDown(Key.CtrlLeft)
            pressKey(Key.F)
            keyUp(Key.CtrlLeft)
        }
        composeTestRule.waitForIdle()
    }

    // What:     `@Test fun typingAfterAFoldChangeContinuesAfterTheKeptQuery()` is the reported failure.
    // Why:      "lan" typed again after a fold change gave "lanlan" with the caret at the start (D126); the rebuilt
    //           header must start the field with the caret after the kept query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("caret after fold", () => { type("lan"); restore(); type("x"); expect(query).toBe("lanx"); });
    // ```
    /** After the window is rebuilt for the cover, the next typed character lands after "lan" and the caret follows. */
    @Test(timeout = CASE_LIMIT_MS)
    fun typingAfterAFoldChangeContinuesAfterTheKeptQuery() {
        /** Tester that saves and restores saved state like a fold change does. */
        val restoration = StateRestorationTester(composeTestRule)
        restoration.setContent(hostContent())
        composeTestRule.waitForIdle()
        openSearch()
        type("lan")
        assertEquals("lan", fieldText())
        restoration.emulateSavedInstanceStateRestore()
        composeTestRule.waitForIdle()
        waitForField()
        assertEquals("the fold change keeps the query", "lan", fieldText())
        assertEquals("the rebuilt field puts the caret at the end", TextRange(3), selection())
        type("x")
        assertEquals("lanx", fieldText())
        assertEquals(TextRange(4), selection())
    }

    // What:     `@Test fun aCharacterTypedInTheSameEventAsTheSearchShortcutLandsAfterTheQuery()` is the race case.
    // Why:      The shortcut used to move the caret in an effect two frames after the chord, so a character typed
    //           right after it (7 ms later on the emulator) landed before the query ("ylan"). Dispatching the chord and
    //           inserting the character in one main-thread block leaves no frame between them: only a caret placed
    //           synchronously by the shortcut passes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("chord then char, no frame between", () => {
    //   type("lan"); setCaret(0);
    //   inOneEvent(() => { pressSearchShortcut(); insertAtCursor("y"); });
    //   expect(query).toBe("lany");
    // });
    // ```
    /** With the caret at the start, a shortcut press and a character inserted in the same event give "lany". */
    @Test(timeout = CASE_LIMIT_MS)
    fun aCharacterTypedInTheSameEventAsTheSearchShortcutLandsAfterTheQuery() {
        showHost()
        openSearch()
        type("lan")
        placeCaret(0)
        // The lookup happens before the press: a semantics lookup inside the block can wait for a frame, which would
        // let a caret that is moved in a later frame arrive before the character.
        /** Action that inserts text at the field's caret, as the keyboard does. */
        val insert = field().fetchSemanticsNode().config.getOrNull(SemanticsActions.InsertTextAtCursor)?.action
        checkNotNull(insert) { "the field offers no insert-at-cursor action" }
        /** Root view that receives the keyboard chord. */
        val view = rootView()
        composeTestRule.runOnUiThread {
            /** Meta state of Ctrl held with F. */
            val meta = AndroidKeyEvent.META_CTRL_ON or AndroidKeyEvent.META_CTRL_LEFT_ON
            view.dispatchKeyEvent(
                AndroidKeyEvent(0L, 0L, AndroidKeyEvent.ACTION_DOWN, AndroidKeyEvent.KEYCODE_F, 0, meta),
            )
            view.dispatchKeyEvent(
                AndroidKeyEvent(0L, 0L, AndroidKeyEvent.ACTION_UP, AndroidKeyEvent.KEYCODE_F, 0, meta),
            )
            insert(AnnotatedString("y"))
        }
        composeTestRule.waitForIdle()
        assertEquals("lany", fieldText())
        assertEquals(TextRange(4), selection())
    }

    // What:     `@Test fun aCharacterTypedBeforeTheNextFrameFollowsTheSearchShortcut()` is the paused-clock case.
    // Why:      With the frame clock held, the shortcut press and the typing both happen before any composition; the
    //           typed character must still land after the query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("chord then char, clock held", () => {
    //   type("lan"); setCaret(0); holdFrames(); pressSearchShortcut(); type("y"); releaseFrames();
    //   expect(query).toBe("lany");
    // });
    // ```
    /** With the frame clock held, a shortcut press followed at once by typed text gives "lany". */
    @Test(timeout = CASE_LIMIT_MS)
    fun aCharacterTypedBeforeTheNextFrameFollowsTheSearchShortcut() {
        showHost()
        openSearch()
        type("lan")
        placeCaret(0)
        composeTestRule.mainClock.autoAdvance = false
        pressSearchShortcut()
        field().performTextInput("y")
        composeTestRule.mainClock.autoAdvance = true
        composeTestRule.waitForIdle()
        assertEquals("lany", fieldText())
    }

    // What:     `@Test fun theSearchShortcutRefocusesTheFieldThatLostFocus()` checks the refocus half of the shortcut.
    // Why:      The shortcut exists to bring the person back to the field; moving the caret alone would leave a
    //           field without focus that typing does not reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("ctrl+f refocuses", () => { focus(back); pressSearchShortcut(); expect(field).toBeFocused(); });
    // ```
    /** After focus leaves the field for the Back button, the shortcut puts it back on the field. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSearchShortcutRefocusesTheFieldThatLostFocus() {
        showHost()
        openSearch()
        field().assertIsFocused()
        /** The Search page Back target, which takes the keyboard instead. */
        val back = composeTestRule.onNodeWithContentDescription(SEARCH_BACK_LABEL)
        back.requestFocus()
        composeTestRule.waitForIdle()
        field().assertIsNotFocused()
        back.performKeyInput {
            keyDown(Key.CtrlLeft)
            pressKey(Key.F)
            keyUp(Key.CtrlLeft)
        }
        composeTestRule.waitForIdle()
        field().assertIsFocused()
    }

    // What:     `@Test fun theSearchShortcutDoesNothingOnceThePageIsClosed()` checks the end of the registration.
    // Why:      A closed page must leave no field behind, or the next shortcut would act on a field that is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("port empties on close", () => { close(); expect(field).toBeNull(); });
    // ```
    /** After Back closes Search the field is gone and the shortcut opens a fresh Search with an empty query. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theSearchShortcutDoesNothingOnceThePageIsClosed() {
        showHost()
        openSearch()
        type("lan")
        composeTestRule.onNodeWithContentDescription(SEARCH_BACK_LABEL).performClick()
        composeTestRule.waitForIdle()
        assertTrue(
            "the closed page left no field behind",
            composeTestRule.onAllNodes(hasContentDescription(SEARCH_FIELD_LABEL) and hasSetTextAction())
                .fetchSemanticsNodes().isEmpty(),
        )
        composeTestRule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL, useUnmergedTree = true).performKeyInput {
            keyDown(Key.CtrlLeft)
            pressKey(Key.F)
            keyUp(Key.CtrlLeft)
        }
        composeTestRule.waitForIdle()
        waitForField()
        assertEquals("the next visit starts empty", "", fieldText())
        field().assertIsFocused()
    }

    // What:     `@Test fun aCaretTheUserPlacedInTheMiddleIsKeptWhileTheQueryIsNotRebuilt()` is the control.
    // Why:      A field that put the caret at the end on every frame would pass the cases above and break editing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("caret stays", () => { type("lan"); setCaret(1); type("x"); expect(query).toBe("lxan"); });
    // ```
    /** With the caret moved to offset 1, a typed character lands there, not at the end. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aCaretTheUserPlacedInTheMiddleIsKeptWhileTheQueryIsNotRebuilt() {
        showHost()
        openSearch()
        type("lan")
        placeCaret(1)
        type("x")
        assertEquals("lxan", fieldText())
        assertEquals(TextRange(2), selection())
    }

    // What:     `@Test fun clearingTheQueryThenTypingStartsAFreshQuery()` checks the Clear control.
    // Why:      Clear empties the query (D66 keeps new visits empty the same way); the field must show the empty query
    //           and take the next characters from its start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("clear then type", () => { type("lan"); clear(); type("ab"); expect(query).toBe("ab"); });
    // ```
    /** After the Clear control is pressed, typing "ab" gives "ab" with the caret after it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun clearingTheQueryThenTypingStartsAFreshQuery() {
        showHost()
        openSearch()
        type("lan")
        composeTestRule.onNodeWithContentDescription(SEARCH_CLEAR_LABEL).performClick()
        composeTestRule.waitForIdle()
        assertEquals("", fieldText())
        type("ab")
        assertEquals("ab", fieldText())
        assertEquals(TextRange(2), selection())
    }

    // What:     `@Test fun aSavedFieldFromAnEarlierLayoutDoesNotOverwriteTheNewerKeptQuery()` is the unfold case.
    // Why:      Compose saves again a value that no composable consumed, so an older saved field state could write
    //           over a newer kept query after a recreation; the newer query must survive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("stale", () => { type("lan"); restore(); type("x"); restore(); expect(q).toBe("lanx"); });
    // ```
    /** After a recreation and typing "x", a second recreation keeps "lanx" and typing goes after it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSavedFieldFromAnEarlierLayoutDoesNotOverwriteTheNewerKeptQuery() {
        /** Tester that saves and restores saved state like a recreation does. */
        val restoration = StateRestorationTester(composeTestRule)
        restoration.setContent(hostContent())
        composeTestRule.waitForIdle()
        openSearch()
        type("lan")
        assertEquals("lan", fieldText())
        restoration.emulateSavedInstanceStateRestore()
        composeTestRule.waitForIdle()
        waitForField()
        type("x")
        assertEquals("lanx", fieldText())
        restoration.emulateSavedInstanceStateRestore()
        composeTestRule.waitForIdle()
        waitForField()
        assertEquals("the newer query survives the return to the first layout", "lanx", fieldText())
        assertEquals(TextRange(4), selection())
        type("v")
        assertEquals("lanxv", fieldText())
    }

    // What:     `@Test fun aRecreatedActivityKeepsTheCaretTheUserPlaced()` restores the saved field state.
    // Why:      The query survives a recreation in the host through saved state; the caret should come back with it
    //           instead of jumping to the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("recreation keeps the caret", () => {
    //   type("lan"); setCaret(1); recreate(); type("x");
    //   expect(query).toBe("lxan");
    // });
    // ```
    /** With the caret at offset 1 and the state saved and restored, the next typed character lands at offset 1. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRecreatedActivityKeepsTheCaretTheUserPlaced() {
        /** Tester that saves and restores saved state like a recreated activity does. */
        val restoration = StateRestorationTester(composeTestRule)
        restoration.setContent(hostContent())
        composeTestRule.waitForIdle()
        openSearch()
        type("lan")
        placeCaret(1)
        restoration.emulateSavedInstanceStateRestore()
        composeTestRule.waitForIdle()
        waitForField()
        assertEquals(TextRange(1), selection())
        type("x")
        assertEquals("lxan", fieldText())
    }
}
