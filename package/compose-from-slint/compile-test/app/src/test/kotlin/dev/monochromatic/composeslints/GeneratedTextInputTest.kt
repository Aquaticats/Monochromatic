package dev.monochromatic.composeslints

// What: `android.view.View`, `EditorInfo` and `InputConnection` are Android's text input connection API.
// Why: the fake input method composes Chinese and reports unfinished text through the same calls a keyboard uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { View } from 'android/view';
// import { EditorInfo, InputConnection } from 'android/view/inputmethod';
// ```
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection

// What: `androidx.compose.foundation.layout.Box`, `fillMaxSize` and `requiredSize` hold the generated window.
// Why: the generated example is a 420 by 420 window at mdpi in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize

// What: `androidx.compose.material3.MaterialTheme` supplies the app's Material defaults.
// Why: the generated text field reads Material 3 colors and text defaults inside a theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme

// What: `androidx.compose.runtime.remember` holds the fake input method session for the window.
// Why: the session must stay the same object across recompositions.
//
// In TS you'd write (pseudocode):
// ```ts
// import { remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.remember

// What: `androidx.compose.ui.Modifier` attaches the window size and the measure counter.
// Why: the performance test counts how many times the generated window is measured.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `androidx.compose.ui.input.key.Key` names the keys the keyboard test presses.
// Why: Escape reaches the generated key-pressed handler and Enter reaches the accepted callback.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key

// What: `androidx.compose.ui.layout.layout` wraps the generated window with a measure counter.
// Why: every pass through the window's measure policy is one count.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout

// What: `androidx.compose.ui.platform` supplies the host view, clipboard and text input method APIs.
// Why: the fake input method opens an InputConnection and copy and paste reach Android's clipboard.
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

// What: `androidx.compose.ui.text.AnnotatedString` puts text on Android's clipboard.
// Why: the paste test places invented words on the clipboard before a real paste-button click.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AnnotatedString } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.AnnotatedString

// What: `androidx.compose.ui.unit.dp` sizes the generated window.
// Why: Robolectric draws at mdpi here, so dp equals logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp

// What: `androidx.compose.ui.semantics.SemanticsProperties` reads the editable flag the screen reader receives.
// Why: a read-only field must tell TalkBack it is not editable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsProperties } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsProperties

// What: `androidx.compose.ui.test` drives real clicks, typing, keys and composition.
// Why: the tests act as a listener and read back what the generated screen reports.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, onNodeWithTag, performClick, performKeyInput, performTextInput, pressKey } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.PlatformTextInputMethodTestOverride
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey

// What: `dev.monochromatic.composeslints.screens.TextInputSample` is the generated example window and its state.
// Why: the tests render the exact Kotlin the generator wrote for the text field example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextInputSample, TextInputSampleState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.TextInputSample
import dev.monochromatic.composeslints.screens.TextInputSampleState

// What: `com.sun.management.ThreadMXBean` and `ManagementFactory` read bytes allocated by the test thread.
// Why: typing and caret moves report their allocation beside compositions and measures.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ThreadMXBean } from 'com.sun.management';
// import { ManagementFactory } from 'java/lang/management';
// ```
import com.sun.management.ThreadMXBean
import java.lang.management.ManagementFactory

// What: `kotlinx.coroutines.awaitCancellation` keeps the fake input method attached until focus leaves.
// Why: an input method stays suspended for the life of a text input session.
//
// In TS you'd write (pseudocode):
// ```ts
// await new Promise(() => {});
// ```
import kotlinx.coroutines.awaitCancellation

// What: `org.junit` gives the Compose rule, assertions and Robolectric runner.
// Why: each case draws the generated screen in the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `FakeInputMethodSession` records the InputConnection Compose opens when the field takes focus.
// Why: the tests compose Chinese and hold unfinished text through the calls a real keyboard makes.
//
// In TS you'd write (pseudocode):
// ```ts
// class FakeInputMethodSession implements PlatformTextInputSession {
//   connection?: InputConnection;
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

// What: `textInputAllocatedBytes()` reads the test thread's allocation counter.
// Why: allocation per edit is one of the numbers parts before this one report.
//
// In TS you'd write (pseudocode):
// ```ts
// function allocatedBytes(): number { return ManagementFactory.getThreadMXBean().getThreadAllocatedBytes(threadId); }
// ```
private fun textInputAllocatedBytes(): Long {
    val bean = ManagementFactory.getThreadMXBean() as ThreadMXBean
    return bean.getThreadAllocatedBytes(Thread.currentThread().threadId())
}

// What: `GeneratedTextInputTest` drives the generated text field example under Robolectric.
// Why: the writer's TextInput support is only proven when a listener types, selects, pastes and reads its
// screen-reader labels through the generated screen.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated text input', () => { it('...', () => { ... }); });
// ```
@OptIn(ExperimentalTestApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class GeneratedTextInputTest {
    // What: `composeTestRule` hosts the generated window for each case.
    // Why: the rule draws it and exposes its semantics tree and input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `typingLettersReadsSlintByteOffsetsThroughTheGeneratedScreen` types é, 花 and 👋 into the generated field.
    // Why: Slint counts UTF-8 bytes while Compose counts UTF-16 units, and the screen's own report-selection
    // must read back 2, 5 and 9 at the ends of those letters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('byte offsets come back through the generated screen', () => { ... });
    // ```
    @Test
    fun typingLettersReadsSlintByteOffsetsThroughTheGeneratedScreen() {
        // The generated state the test drives.
        val state = TextInputSampleState()
        // Start with an empty body field so the typed letters are the whole text.
        state.bodyText.set("")
        // The fake input method session the window attaches to.
        lateinit var session: FakeInputMethodSession
        // Draw the generated window with the fake input method.
        composeTestRule.setContent {
            MaterialTheme {
                val view = LocalView.current
                session = remember(view) { FakeInputMethodSession(view) }
                PlatformTextInputMethodTestOverride(session) {
                    Box(Modifier.requiredSize(420.dp, 420.dp)) {
                        TextInputSample(state)
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // The body field carries the screen-reader label the `.slint` file wrote.
        composeTestRule.onNodeWithContentDescription("Body field").assertExists()
        // Focus the body field and take the input connection a keyboard would open.
        composeTestRule.onNodeWithTag("body-field").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.waitUntil(5_000) { session.connection != null }
        // The open input connection.
        val connection = session.connection!!
        // Commit é: two UTF-8 bytes, read back through the generated screen's report-selection.
        composeTestRule.runOnUiThread { connection.commitText("é", 1) }
        composeTestRule.waitForIdle()
        assertEquals("the generated screen reports é's text", "é", state.reportedText.value)
        assertEquals("the caret after é is byte 2", 2, state.reportedStart.value)
        assertEquals("the selection end after é is byte 2", 2, state.reportedEnd.value)
        // Commit 花: three more UTF-8 bytes, ending at byte 5.
        composeTestRule.runOnUiThread { connection.commitText("花", 1) }
        composeTestRule.waitForIdle()
        assertEquals("the generated screen reports the joined text", "é花", state.reportedText.value)
        assertEquals("the caret after 花 is byte 5", 5, state.reportedStart.value)
        assertEquals("the selection end after 花 is byte 5", 5, state.reportedEnd.value)
        // Commit 👋: four more UTF-8 bytes, ending at byte 9.
        composeTestRule.runOnUiThread { connection.commitText("👋", 1) }
        composeTestRule.waitForIdle()
        assertEquals("the generated screen reports the joined text", "é花👋", state.reportedText.value)
        assertEquals("the caret after 👋 is byte 9", 9, state.reportedStart.value)
        assertEquals("the selection end after 👋 is byte 9", 9, state.reportedEnd.value)
        assertEquals("the body field holds the same letters", "é花👋", state.bodyField.text.value)
    }

    // What: `unfinishedInputMethodTextDrivesTheScreenAndSurvivesABesideChange` holds composition text and changes beside.
    // Why: preedit-text must change what depends on it while letters are unfinished, and a screen value change
    // beside the field must not drop the composing letters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('unfinished text drives the screen and survives a beside change', () => { ... });
    // ```
    @Test
    fun unfinishedInputMethodTextDrivesTheScreenAndSurvivesABesideChange() {
        // The generated state with an empty body field.
        val state = TextInputSampleState()
        // Clear the body text so the empty hint depends on both text and preedit-text.
        state.bodyText.set("")
        // The fake input method session the window attaches to.
        lateinit var session: FakeInputMethodSession
        // Draw the generated window with the fake input method.
        composeTestRule.setContent {
            MaterialTheme {
                val view = LocalView.current
                session = remember(view) { FakeInputMethodSession(view) }
                PlatformTextInputMethodTestOverride(session) {
                    Box(Modifier.requiredSize(420.dp, 420.dp)) {
                        TextInputSample(state)
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // With empty text and no preedit, the generated hint shows.
        composeTestRule.onNodeWithContentDescription("Nothing typed").assertExists()
        composeTestRule.onNodeWithContentDescription("pre|").assertExists()
        // Focus the body field and take the input connection.
        composeTestRule.onNodeWithTag("body-field").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.waitUntil(5_000) { session.connection != null }
        // The open input connection.
        val connection = session.connection!!
        // Start composing "ni"; no committed letter has arrived yet.
        composeTestRule.runOnUiThread { connection.setComposingText("ni", 1) }
        composeTestRule.waitForIdle()
        assertEquals("unfinished letters are preedit text", "ni", state.bodyField.preeditText.value)
        assertEquals("unfinished letters did not change the text", "", state.bodyField.text.value)
        // Both screens that read the property changed while the letters are unfinished.
        composeTestRule.onNodeWithContentDescription("Nothing typed").assertDoesNotExist()
        composeTestRule.onNodeWithContentDescription("pre|ni").assertExists()
        // Change a value beside the field while the composition is open.
        composeTestRule.runOnIdle { state.beside.set(true) }
        composeTestRule.waitForIdle()
        // The unfinished letters stay, and what reads them still shows them.
        assertEquals("a change beside the field keeps composing letters", "ni", state.bodyField.preeditText.value)
        assertEquals("a change beside the field keeps the committed text", "", state.bodyField.text.value)
        composeTestRule.onNodeWithContentDescription("pre|ni").assertExists()
        composeTestRule.onNodeWithContentDescription("beside on").assertExists()
        // A write of the same committed text through the generated field keeps the composition too.
        composeTestRule.runOnIdle { state.bodyField.text.set("") }
        composeTestRule.waitForIdle()
        assertEquals("a same-text write keeps composing letters", "ni", state.bodyField.preeditText.value)
        // Commit the letter: the preedit clears and the text grows.
        composeTestRule.runOnUiThread { connection.commitText("你", 1) }
        composeTestRule.waitForIdle()
        assertEquals("the committed letter joins the text", "你", state.bodyField.text.value)
        assertEquals("preedit text is empty after commit", "", state.bodyField.preeditText.value)
        composeTestRule.onNodeWithContentDescription("pre|").assertExists()
        composeTestRule.onNodeWithContentDescription("Nothing typed").assertDoesNotExist()
    }

    // What: `clicksAndKeysDriveSelectionFocusReadOnlyNumberAndTheCallbacks` drives the other generated handlers.
    // Why: a listener selects, copies, cuts and pastes, focuses the field, and types into read-only and number fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('clicks and keys reach focus, callbacks and field rules', () => { ... });
    // ```
    @Test
    fun clicksAndKeysDriveSelectionFocusReadOnlyNumberAndTheCallbacks() {
        // The generated state the test drives.
        val state = TextInputSampleState()
        // The focus changes the generated changed has-focus callbacks report.
        val focusChanges = ArrayList<Boolean>()
        state.changedFocus.f = { focused -> focusChanges.add(focused) }
        // The clipboard manager the window draws with.
        lateinit var clipboard: ClipboardManager
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                clipboard = LocalClipboardManager.current
                Box(Modifier.requiredSize(420.dp, 420.dp)) {
                    TextInputSample(state)
                }
            }
        }
        composeTestRule.waitForIdle()
        // Clicking the body field focuses it and fires changed has-focus with true.
        composeTestRule.onNodeWithTag("body-field").performClick()
        composeTestRule.waitForIdle()
        assertTrue("the clicked field holds focus", state.bodyField.hasFocus.value)
        assertEquals("changed has-focus reported focus", listOf(true), focusChanges)
        // The Escape key reaches the generated key-pressed handler and stores its text.
        composeTestRule.onNodeWithTag("body-field").performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        assertEquals("the key-pressed handler saw Escape", "\u001b", state.lastKey.value)
        // The generated clear-focus function removes focus and reports false.
        composeTestRule.runOnIdle { state.clearBodyFocus() }
        composeTestRule.waitForIdle()
        assertFalse("clear-focus removes focus", state.bodyField.hasFocus.value)
        assertEquals("changed has-focus reported loss of focus", listOf(true, false), focusChanges)
        // The Start typing button runs focus and select-all on the number field.
        composeTestRule.onNodeWithContentDescription("Start typing").performClick()
        composeTestRule.waitForIdle()
        assertTrue("the start-editing function focused the number field", state.numberField.hasFocus.value)
        assertEquals("the start-editing function set the number text", "42", state.numberField.text.value)
        assertTrue("select-all selected the number", state.numberField.hasSelection.value)
        assertEquals("select-all anchors at the start", 0, state.numberField.anchorPositionByteOffset.value)
        assertEquals("select-all puts the cursor at the end", 2, state.numberField.cursorPositionByteOffset.value)
        // The number-only field refuses a letter and accepts a digit, reporting one edit.
        composeTestRule.onNodeWithTag("digits-field").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("digits-field").performTextInput("x")
        composeTestRule.waitForIdle()
        assertEquals("a letter never enters the number field", "", state.digitsField.text.value)
        composeTestRule.onNodeWithTag("digits-field").performTextInput("7")
        composeTestRule.waitForIdle()
        assertEquals("a digit enters the number field", "7", state.digitsField.text.value)
        assertEquals("the accepted digit fired edited once", 1, state.editedCount.value)
        // Enter on the single-line number field calls accepted.
        composeTestRule.onNodeWithTag("digits-field").performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertEquals("Enter called accepted", 1, state.acceptedCount.value)
        // The read-only field tells the screen reader it is not editable and keeps its text.
        composeTestRule.onNodeWithTag("read-field").assert(
            SemanticsMatcher.expectValue(SemanticsProperties.IsEditable, false),
        )
        composeTestRule.onNodeWithTag("read-field").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("read-field").performKeyInput { pressKey(Key.X) }
        composeTestRule.waitForIdle()
        assertEquals("a read-only field keeps its text", "fixed", state.readField.text.value)
        // Select all, copy and clear drive the selection through the generated buttons.
        composeTestRule.onNodeWithContentDescription("Select body").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("selected").assertExists()
        composeTestRule.onNodeWithContentDescription("Copy body").performClick()
        composeTestRule.waitForIdle()
        assertEquals("copy puts the body text on the clipboard", "oak grove", clipboard.getText()?.text)
        composeTestRule.onNodeWithContentDescription("Clear selection").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("none").assertExists()
        // Paste puts clipboard text at the caret and fires edited.
        composeTestRule.runOnIdle { clipboard.setText(AnnotatedString("pine")) }
        composeTestRule.onNodeWithContentDescription("Paste body").performClick()
        composeTestRule.waitForIdle()
        assertEquals("paste inserts at the caret", "oak grovepine", state.bodyField.text.value)
        assertEquals("the generated screen reports the pasted text", "oak grovepine", state.reportedText.value)
        // Cut selects all and removes the text, then paste restores it from the clipboard.
        composeTestRule.onNodeWithContentDescription("Select body").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Cut body").performClick()
        composeTestRule.waitForIdle()
        assertEquals("cut removes the selected text", "", state.bodyField.text.value)
        assertEquals("cut puts the removed text on the clipboard", "oak grovepine", clipboard.getText()?.text)
        composeTestRule.onNodeWithContentDescription("Paste body").performClick()
        composeTestRule.waitForIdle()
        assertEquals("paste restores the cut text", "oak grovepine", state.bodyField.text.value)
    }

    // What: `typingAndSelectionDoNotRecomposeTheScreenOrMeasureTwice` counts a letter typed and a caret move.
    // Why: nothing may recompose that did not change and the generated window is not measured twice per edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('typing and selection do not recompose the screen or measure twice', () => { ... });
    // ```
    @Test
    fun typingAndSelectionDoNotRecomposeTheScreenOrMeasureTwice() {
        // The generated state the test drives.
        val state = TextInputSampleState()
        // Measures of the generated window, counted by a layout modifier around it.
        val measures = intArrayOf(0)
        // Compositions of the screen around the generated window.
        var screenCompositions = 0
        // Draw the generated window with the counters.
        composeTestRule.setContent {
            MaterialTheme {
                screenCompositions += 1
                Box(
                    Modifier.layout { measurable, constraints ->
                        measures[0] += 1
                        val placeable = measurable.measure(constraints)
                        layout(placeable.width, placeable.height) {
                            placeable.place(0, 0)
                        }
                    },
                ) {
                    TextInputSample(state)
                }
            }
        }
        composeTestRule.waitForIdle()
        // Focus the number-only field before measuring one typed letter.
        composeTestRule.onNodeWithTag("digits-field").performClick()
        composeTestRule.waitForIdle()
        screenCompositions = 0
        measures[0] = 0
        val beforeTyping = textInputAllocatedBytes()
        composeTestRule.onNodeWithTag("digits-field").performTextInput("7")
        composeTestRule.waitForIdle()
        val afterTyping = textInputAllocatedBytes()
        val typedMeasures = measures[0]
        val typedCompositions = screenCompositions
        println(
            "PERF generated text-input typed screenCompositions=$typedCompositions windowMeasures=$typedMeasures allocationsBytes=${afterTyping - beforeTyping}",
        )
        if (typedCompositions != 0) {
            throw AssertionError("typing recomposed the screen $typedCompositions times")
        }
        if (typedMeasures > 1) {
            throw AssertionError("typing measured the generated window $typedMeasures times")
        }
        // Moving the caret through the generated field must not recompose or remeasure either.
        screenCompositions = 0
        measures[0] = 0
        val beforeSelect = textInputAllocatedBytes()
        composeTestRule.runOnIdle { state.bodyField.setSelectionOffsets(0, 0) }
        composeTestRule.waitForIdle()
        val afterSelect = textInputAllocatedBytes()
        val selectedMeasures = measures[0]
        val selectedCompositions = screenCompositions
        println(
            "PERF generated text-input selected screenCompositions=$selectedCompositions windowMeasures=$selectedMeasures allocationsBytes=${afterSelect - beforeSelect}",
        )
        if (selectedCompositions != 0) {
            throw AssertionError("moving the caret recomposed the screen $selectedCompositions times")
        }
        if (selectedMeasures > 1) {
            throw AssertionError("moving the caret measured the generated window $selectedMeasures times")
        }
    }
}
