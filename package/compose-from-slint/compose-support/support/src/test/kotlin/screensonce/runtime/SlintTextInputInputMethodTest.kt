// What: drives SlintTextInput through a real IME composition, copied and pasted text, byte offsets and keys.
// Why: Android's keyboard composes suggestions and Chinese, Slint counts UTF-8 bytes while Compose counts
// UTF-16 units, and these behaviors must hold at the same letter for é, 花 and 👋.
package screensonce.runtime

// What: `android.view.View` and `EditorInfo` and `InputConnection` are Android's text input connection API.
// Why: the fake input method creates the same input connection a real keyboard uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { View } from 'android/view';
// import { EditorInfo, InputConnection } from 'android/view/inputmethod';
// ```
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
// What: `androidx.compose.foundation.layout.Box` and `fillMaxSize` hold the field at a fixed size.
// Why: the field must be drawn in a real Compose activity.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` provides the app's Material defaults.
// Why: the support code reads Material 3 colors and text defaults inside a theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime` holds the composition locals.
// Why: the test provides the fake input method session and captures the clipboard manager.
//
// In TS you'd write (pseudocode):
// ```ts
// import { remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.remember
// What: `androidx.compose.ui.Modifier` attaches size and test tags.
// Why: the tests find the field by its tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.input.key.Key` names hardware keys.
// Why: the tests press arrows, Escape, Enter and Backspace.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `androidx.compose.ui.platform` supplies the host view, clipboard manager and text input method API.
// Why: the fake request creates an InputConnection and copy/paste reaches the Android clipboard.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ClipboardManager, LocalClipboardManager, LocalView, PlatformTextInputMethodRequest, PlatformTextInputSession } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.ClipboardManager
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.PlatformTextInputMethodRequest
import androidx.compose.ui.platform.PlatformTextInputSession
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.semantics` reads the field's selection and text.
// Why: the tests check the selection Compose holds at each letter.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsProperties, getOrNull } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
// What: `androidx.compose.ui.test` drives clicks, IME text input, hardware keys and IME actions.
// Why: the tests act as a person does through the real renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag, performClick, performImeAction, performKeyInput, performTextInput, pressKey } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.PlatformTextInputMethodTestOverride
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
// What: `androidx.compose.ui.text.TextRange` is Compose's UTF-16 selection range.
// Why: the test checks that Slint byte offsets land on the same letters in Compose.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextRange } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextRange
// What: `androidx.compose.ui.unit.dp` sizes the field.
// Why: logical pixels match mdpi dp in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `kotlinx.coroutines.awaitCancellation` keeps the fake input method running until the field stops it.
// Why: startInputMethod stays suspended for the life of the text input session.
//
// In TS you'd write (pseudocode):
// ```ts
// await new Promise(() => {});
// ```
import kotlinx.coroutines.awaitCancellation
// What: JUnit annotations run the test under Robolectric with native graphics.
// Why: the tests draw real Compose and drive a real Android InputConnection.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `FakeInputMethodSession` records the InputConnection Compose opens when the field takes focus.
// Why: the test then composes Chinese or a suggestion through the same calls a soft keyboard makes.
//
// In TS you'd write (pseudocode):
// ```ts
// class FakeInputMethodSession implements PlatformTextInputSession {
//   view: View; connection?: InputConnection;
//   async startInputMethod(request) { this.connection = request.createInputConnection(new EditorInfo()); await never(); }
// }
// ```
private class FakeInputMethodSession(
    // The Compose host view the session serves.
    override val view: View,
) : PlatformTextInputSession {
    // The open InputConnection, or null before the field takes focus.
    var connection: InputConnection? = null

    // What: `startInputMethod(request)` opens and holds the text input connection.
    // Why: an input method stays attached until the field leaves focus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async startInputMethod(request) { this.connection = request.createInputConnection(new EditorInfo()); await new Promise(() => {}); }
    // ```
    override suspend fun startInputMethod(request: PlatformTextInputMethodRequest): Nothing {
        val editorInfo = EditorInfo()
        connection = request.createInputConnection(editorInfo)
        return awaitCancellation()
    }
}

// What: `SlintTextInputInputMethodTest` checks composition, clipboard, byte offsets and key callbacks.
// Why: these are the behaviors a listener meets when typing with a phone keyboard, selecting with a
// keyboard or pasting into a field.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintTextInputInputMethodTest { ... }
// ```
@OptIn(ExperimentalTestApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintTextInputInputMethodTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun composingTextIsPreeditAndExternalTextKeepsItsLetters() {
        val state = SlintTextInputState("ab").apply {
            fontSize = 16f
            singleLine = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Composer"
        }
        var edited = 0
        state.edited = { edited += 1 }
        lateinit var session: FakeInputMethodSession
        rule.setContent {
            MaterialTheme {
                val view = LocalView.current
                session = remember(view) { FakeInputMethodSession(view) }
                PlatformTextInputMethodTestOverride(session) {
                    Box(Modifier.requiredSize(300.dp, 60.dp)) {
                        SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        rule.waitUntil(5_000) { session.connection != null }
        val connection = session.connection!!
        rule.runOnUiThread { connection.setComposingText("ni", 1) }
        rule.waitForIdle()
        assertEquals("text still being composed is not yet text", "ab", state.text)
        assertEquals("composing characters are preedit text", "ni", state.preeditText)
        assertEquals("composition alone did not edit the text", 0, edited)
        rule.runOnIdle { state.text = "ab" }
        rule.waitForIdle()
        assertEquals("an external set of the same text keeps the preedit", "ni", state.preeditText)
        assertEquals("the composing letters are still shown", "ab", state.text)
        rule.runOnUiThread { connection.commitText("你", 1) }
        rule.waitForIdle()
        assertEquals("the committed character joins the text", "ab你", state.text)
        assertEquals("the preedit is empty after commit", "", state.preeditText)
        assertEquals("the commit edited the text once", 1, edited)
        // A different external text while composing must not lose the composing letters.
        rule.runOnUiThread { connection.setComposingText("hao", 1) }
        rule.waitForIdle()
        assertEquals("hao", state.preeditText)
        rule.runOnIdle { state.text = "XY" }
        rule.waitForIdle()
        assertEquals("the external text replaced the committed part", "XY", state.text.substring(0, 2))
        assertTrue(
            "the composing letters survive an external set: ${state.text}",
            state.text.contains("hao"),
        )
    }

    @Test
    fun byteOffsetsSelectTheSameLettersForEAcuteHanAndWave() {
        val state = SlintTextInputState("é花👋").apply {
            fontSize = 16f
            singleLine = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Letters"
        }
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(300.dp, 60.dp)) {
                    SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        state.setSelectionOffsets(2, 2)
        rule.waitForIdle()
        assertEquals("after é is byte 2", 2, state.cursorPositionByteOffset)
        assertEquals("after é is byte 2", 2, state.anchorPositionByteOffset)
        state.setSelectionOffsets(5, 5)
        rule.waitForIdle()
        assertEquals("after 花 is byte 5", 5, state.cursorPositionByteOffset)
        state.setSelectionOffsets(9, 9)
        rule.waitForIdle()
        assertEquals("after 👋 is byte 9", 9, state.cursorPositionByteOffset)
        state.setSelectionOffsets(1, 1)
        rule.waitForIdle()
        assertEquals("an offset inside é rounds forward to its end", 2, state.cursorPositionByteOffset)
        state.setSelectionOffsets(3, 3)
        rule.waitForIdle()
        assertEquals("an offset inside 花 rounds forward to its end", 5, state.cursorPositionByteOffset)
        state.setSelectionOffsets(6, 6)
        rule.waitForIdle()
        assertEquals("an offset inside 👋 rounds forward to its end", 9, state.cursorPositionByteOffset)
        state.setSelectionOffsets(9, 2)
        rule.waitForIdle()
        assertEquals("a backwards selection keeps its anchor", 9, state.anchorPositionByteOffset)
        assertEquals("a backwards selection keeps its cursor", 2, state.cursorPositionByteOffset)
        assertTrue("a backwards selection has a selection", state.hasSelection)
        val selection = rule.onNodeWithTag("field", useUnmergedTree = true).fetchSemanticsNode().config
            .getOrNull(SemanticsProperties.TextSelectionRange)
        assertEquals("the selection is at the same letters in Compose", TextRange(1, 4), selection)
        state.setSelectionOffsets(5, 5)
        rule.waitForIdle()
        rule.onNodeWithTag("field").performTextInput("x")
        rule.waitForIdle()
        assertEquals("typing lands between 花 and 👋", "é花x👋", state.text)
        assertEquals("the caret moves past the typed letter", 6, state.cursorPositionByteOffset)
    }

    @Test
    fun copyPasteAndSelectAllReachTheClipboardAndReportEdits() {
        val state = SlintTextInputState("aé花👋b").apply {
            fontSize = 16f
            singleLine = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Clip"
        }
        var edited = 0
        state.edited = { edited += 1 }
        lateinit var clipboardManager: ClipboardManager
        rule.setContent {
            MaterialTheme {
                clipboardManager = LocalClipboardManager.current
                Box(Modifier.requiredSize(300.dp, 60.dp)) {
                    SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        state.selectAll()
        rule.waitForIdle()
        assertEquals("select-all selects every byte", 0, state.anchorPositionByteOffset)
        assertEquals("select-all puts the cursor at the end", 11, state.cursorPositionByteOffset)
        state.copy()
        rule.waitForIdle()
        assertEquals("copy puts the selected letters on the clipboard", "aé花👋b", clipboardManager.getText()?.text)
        state.setSelectionOffsets(3, 3)
        rule.waitForIdle()
        state.paste()
        rule.waitForIdle()
        assertEquals("paste inserts the clipboard at the caret", "aéaé花👋b花👋b", state.text)
        assertEquals("paste leaves the caret after the inserted text", 14, state.cursorPositionByteOffset)
        assertEquals("paste reports one user edit", 1, edited)
    }

    @Test
    fun keysArriveBeforeTheFieldAndAcceptedFollowsTheEnterRule() {
        val state = SlintTextInputState("abc").apply {
            fontSize = 16f
            singleLine = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Keys"
        }
        val seen = ArrayList<String>()
        val released = ArrayList<String>()
        var accepted = 0
        var edited = 0
        state.keyPressed = { event ->
            seen.add(event.text)
            when (event.text) {
                "\u001b" -> EventResult.Accept
                "\u0008" -> EventResult.Accept
                else -> EventResult.Reject
            }
        }
        state.keyReleased = { event ->
            released.add(event.text)
            EventResult.Reject
        }
        state.accepted = { accepted += 1 }
        state.edited = { edited += 1 }
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(300.dp, 60.dp)) {
                    SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("field").performKeyInput { pressKey(Key.Escape) }
        rule.waitForIdle()
        assertEquals("key-pressed saw Escape", "\u001b", seen.last())
        rule.onNodeWithTag("field").performKeyInput { pressKey(Key.Backspace) }
        rule.waitForIdle()
        assertEquals("key-pressed saw Backspace", "\u0008", seen.last())
        assertEquals("an accepted Backspace leaves the text alone", "abc", state.text)
        assertEquals("an accepted key does not edit", 0, edited)
        rule.onNodeWithTag("field").performKeyInput { pressKey(Key.DirectionLeft) }
        rule.waitForIdle()
        assertEquals("a rejected LeftArrow reaches the field", "\uF702", seen.last())
        assertEquals("the rejected LeftArrow moves the caret", 2, state.cursorPositionByteOffset)
        assertTrue("a key release reaches the field too", released.isNotEmpty())
        rule.onNodeWithTag("field").performKeyInput { pressKey(Key.Enter) }
        rule.waitForIdle()
        assertEquals("Enter calls accepted on a single-line field", 1, accepted)
        assertEquals("accepted does not insert a newline", "abc", state.text)
        rule.onNodeWithTag("field").performImeAction()
        rule.waitForIdle()
        assertEquals("the keyboard action calls accepted too", 2, accepted)
    }

    @Test
    fun passwordFieldRefusesCopyAndKeepsItsText() {
        val state = SlintTextInputState("secret").apply {
            fontSize = 16f
            singleLine = true
            inputType = InputType.Password
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Password"
        }
        lateinit var clipboardManager: ClipboardManager
        rule.setContent {
            MaterialTheme {
                clipboardManager = LocalClipboardManager.current
                Box(Modifier.requiredSize(200.dp, 60.dp)) {
                    SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        val before = clipboardManager.getText()?.text
        state.selectAll()
        state.copy()
        rule.waitForIdle()
        assertEquals("a password field never copies its letters", before, clipboardManager.getText()?.text)
        assertEquals("the password text stays in the field", "secret", state.text)
    }

    @Test
    fun focusWorksBeforeCompositionAndAfterIt() {
        val state = SlintTextInputState("x").apply {
            fontSize = 16f
            singleLine = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Focus"
        }
        state.focus()
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(200.dp, 60.dp)) {
                    SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                }
            }
        }
        rule.waitForIdle()
        assertTrue("a focus request before composition lands on the field", state.hasFocus)
        rule.runOnIdle { state.clearFocus() }
        rule.waitForIdle()
        assertTrue("clear-focus removes focus", !state.hasFocus)
        rule.runOnIdle { state.focus() }
        rule.waitForIdle()
        assertTrue("a later focus request lands on the field", state.hasFocus)
    }
}
