// What: shows that a text field given its earlier typed text again from outside shows and speaks that text.
// Why: the template editor restores a template's draft by writing it back into the one field; a field that
// still shows the previous template's text loses the person's draft on screen and to TalkBack.
package screensonce.runtime

// What: `android.view.View` and `AccessibilityNodeInfo` are Android's accessibility API.
// Why: the test reads the same node TalkBack reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { View } from 'android/view';
// import type { AccessibilityNodeInfo } from 'android/accessibility';
// ```
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeProvider
// What: `Box`, `fillMaxSize` and `requiredSize` hold the field at a known size.
// Why: the field must be drawn in a real Compose activity to build its semantics and accessibility trees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `BasicTextField` with `TextFieldState` is Compose's state-based field and its buffer types.
// Why: the plain variants say whether the fault is ours or Compose's.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BasicTextField } from '@compose/foundation/text';
// import { InputTransformation, OutputTransformation, TextFieldBuffer, TextFieldState } from '@compose/foundation/text/input';
// ```
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.OutputTransformation
import androidx.compose.foundation.text.input.TextFieldBuffer
import androidx.compose.foundation.text.input.TextFieldState
// What: `MaterialTheme` supplies the app's Material defaults.
// Why: the field reads Material 3 colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `Modifier` attaches sizes and test tags; `Color` and `SolidColor` give a bare field its caret color.
// Why: the test finds the field by tag and the plain variants draw the same caret the support uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// import { Color, SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
// What: `ViewRootForTest` exposes the host view under the Compose test rule.
// Why: Android's accessibility node provider is read from that view.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ViewRootForTest } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.platform.testTag
// What: `SemanticsActions` and `SemanticsProperties` read the editable field's text and layout action.
// Why: `EditableText` is what a screen reader is given and the layout result is what is drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions, SemanticsProperties, getOrNull } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
// What: the Compose test rule finds nodes, clicks and types text through the real renderer.
// Why: the test acts as a person does, then writes text from outside as the host does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, hasSetTextAction, onNode, onNodeWithTag, onRoot, performClick, performTextInput } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.requestFocus
// What: `SpanStyle`, `TextLayoutResult`, `TextRange` and `TextStyle` type the plain field's style and selection.
// Why: the plain variants pass the same selection the support's whole-text replace passes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SpanStyle, TextRange, TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
// What: `dp` and `sp` size the field and its letters.
// Why: logical pixels match mdpi dp in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
// What: JUnit assertions and annotations run the test under Robolectric with native graphics.
// Why: pixel and accessibility trees need the native renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `WrapperWithOwnText` wraps one field with a separate text value, as the generated TextInput does.
// Why: the generated view keeps its own text property and pushes it into the field from a side effect.
//
// In TS you'd write (pseudocode):
// ```ts
// function WrapperWithOwnText({ state, wrapperText, tag }) { const text = wrapperText; useEffect(() => { if (state.text !== text) state.text = text; }); return <SlintTextInput state={state} />; }
// ```
@Composable
private fun WrapperWithOwnText(
    state: SlintTextInputState,
    wrapperText: String,
    tag: String,
) {
    val text = wrapperText
    SideEffect {
        if (state.text != text) {
            state.text = text
        }
    }
    SlintTextInput(state, Modifier.requiredSize(320.dp, 60.dp).testTag(tag))
}

// The text the person types first, shorter than the other text, as a typed template draft is.
// Why: writing it back from outside afterwards is the case under test.
private const val TYPED_TEXT = "mi-title"

// The other text written from outside in between.
// Why: the field must leave this text again when the first text comes back.
private const val OTHER_TEXT = "track-of-total-peak"

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w851dp-h700dp-xxhdpi")
class SlintTextInputExternalTextAgainTest {
    @get:Rule
    val rule = createComposeRule()

    // What: `editableText(tag)` reads the `EditableText` semantics property of the field with that tag.
    // Why: that property is the text a screen reader is given for the field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // editableText(tag) { return rule.onNodeWithTag(tag, true).fetchSemanticsNode().config[EditableText]?.text; }
    // ```
    private fun editableText(tag: String = "field"): String {
        val node = rule.onNodeWithTag(tag).fetchSemanticsNode()
        return node.config.getOrNull(SemanticsProperties.EditableText)?.text ?: "<none>"
    }

    // What: `layoutText(tag)` reads the text of the layout the field's semantics hand out.
    // Why: that layout is what is drawn, so it says whether the letters or only the spoken text are stale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // layoutText(tag) { const results = []; node.config[GetTextLayoutResult].action(results); return results[0].layoutInput.text.text; }
    // ```
    private fun layoutText(tag: String = "field"): String {
        val node = rule.onNodeWithTag(tag).fetchSemanticsNode()
        val results = mutableListOf<TextLayoutResult>()
        node.config[SemanticsActions.GetTextLayoutResult].action?.invoke(results)
        return results.single().layoutInput.text.text
    }

    // What: `talkBackText(label)` reads the text of the editable Android accessibility node speaking for that label.
    // Why: that node is exactly what TalkBack is given for the field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // talkBackText(label) { const view = (rule.onRoot().fetchSemanticsNode().root).view; return walkNodes(view).find(n => n.className === 'android.widget.EditText' && n.label === label)?.text; }
    // ```
    private fun talkBackText(label: String?): String {
        val root = rule.onRoot().fetchSemanticsNode()
        val view = (root.root as ViewRootForTest).view
        val provider: AccessibilityNodeProvider =
            view.accessibilityNodeProvider ?: error("no accessibility node provider")
        val found = mutableMapOf<Int, AccessibilityNodeInfo>()
        val seen = mutableSetOf<Int>()
        val pending = ArrayDeque(listOf(-1))
        while (pending.isNotEmpty()) {
            val id: Int = pending.removeLast()
            if (!seen.add(id)) continue
            val info: AccessibilityNodeInfo = provider.createAccessibilityNodeInfo(id) ?: continue
            found[id] = info
            for (index in 0 until info.childCount) {
                val packed: Long = info.javaClass
                    .getMethod("getChildId", Integer.TYPE)
                    .invoke(info, index) as Long
                pending.addLast((packed ushr (Long.SIZE_BITS - Int.SIZE_BITS)).toInt())
            }
        }
        val fields = found.values.filter { it.className?.toString() == "android.widget.EditText" && it.isEditable }
        if (label == null) return fields.single().text?.toString() ?: "<none>"
        val matching = fields.filter { field ->
            (0 until field.childCount).any { index ->
                val packed: Long = field.javaClass
                    .getMethod("getChildId", Integer.TYPE)
                    .invoke(field, index) as Long
                val childId = (packed ushr (Long.SIZE_BITS - Int.SIZE_BITS)).toInt()
                found[childId]?.contentDescription?.toString() == label
            }
        }
        return matching.single().text?.toString() ?: "<none>"
    }

    // What: `assertShown(expected, step, tag, label)` checks the spoken text, the layout text and the TalkBack node.
    // Why: the three can disagree, and which one is stale decides where the mend belongs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertShown(expected, step, tag, label) { assertEquals(step + ' spoken', expected, editableText(tag)); assertEquals(step + ' drawn', expected, layoutText(tag)); assertEquals(step + ' TalkBack', expected, talkBackText(label)); }
    // ```
    private fun assertShown(
        expected: String,
        step: String,
        tag: String = "field",
        label: String? = "Template",
    ) {
        assertEquals("$step: what a screen reader is given", expected, editableText(tag))
        assertEquals("$step: what is laid out to be drawn", expected, layoutText(tag))
        assertEquals("$step: what TalkBack is given", expected, talkBackText(label))
    }

    @Test
    fun slintTextInputShowsTypedTextGivenAgainFromOutside() {
        val state = SlintTextInputState("").apply {
            fontSize = 16f
            singleLine = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Template"
        }
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(320.dp, 60.dp)) {
                    SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("field").performTextInput(TYPED_TEXT)
        rule.waitForIdle()
        assertEquals("the state holds the typed text", TYPED_TEXT, state.text)
        assertShown(TYPED_TEXT, "after typing")
        rule.runOnIdle { state.text = OTHER_TEXT }
        rule.waitForIdle()
        assertEquals("the state holds the other text", OTHER_TEXT, state.text)
        assertShown(OTHER_TEXT, "after the other text is given from outside")
        rule.runOnIdle { state.text = TYPED_TEXT }
        rule.waitForIdle()
        assertEquals("the state holds the typed text again", TYPED_TEXT, state.text)
        assertShown(TYPED_TEXT, "after the typed text is given again from outside")
    }

    // What: `runPlainScenario(withOutputTransformation, withInputTransformation)` replays the same writes
    // on a bare `BasicTextField(state)`.
    // Why: the plain field carries none of the support's wrappers, so its result separates our fault from Compose's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runPlain({ withOutputTransformation, withInputTransformation }) { const state = new TextFieldState(''); ... type A; editReplace(B); editReplace(A); }
    // ```
    private fun runPlainScenario(
        withOutputTransformation: Boolean,
        withInputTransformation: Boolean,
    ) {
        val fieldState = TextFieldState(initialText = "", initialSelection = TextRange(0))
        // What: `outputTransformation` copies the support's: style the selected range in the selection foreground color.
        // Why: the support passes exactly this object shape to every non-password field.
        val outputTransformation = object : OutputTransformation {
            override fun TextFieldBuffer.transformOutput() {
                val selection = fieldState.selection
                if (selection.min < selection.max) {
                    val start = selection.min.coerceIn(0, length)
                    val end = selection.max.coerceIn(start, length)
                    if (start < end) {
                        addStyle(SpanStyle(color = Color.Red), start, end)
                    }
                }
            }
        }
        // What: `inputTransformation` is a pass-through, as the support's is for plain text input.
        // Why: for input type text the support's validity check never reverts, so this is its behavior.
        val inputTransformation = object : InputTransformation {
            override fun TextFieldBuffer.transformInput() = Unit
        }
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(320.dp, 60.dp)) {
                    BasicTextField(
                        state = fieldState,
                        modifier = Modifier.fillMaxSize().testTag("field"),
                        inputTransformation = if (withInputTransformation) inputTransformation else null,
                        textStyle = TextStyle(color = Color.Black, fontSize = 16.sp),
                        cursorBrush = SolidColor(Color.Black),
                        outputTransformation = if (withOutputTransformation) outputTransformation else null,
                    )
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("field").performTextInput(TYPED_TEXT)
        rule.waitForIdle()
        assertEquals("the state holds the typed text", TYPED_TEXT, fieldState.text.toString())
        assertShown(TYPED_TEXT, "plain field after typing", label = null)
        // What: `setFromOutside(newText)` replaces the whole text and clamps the caret into it.
        // Why: that mirrors the support's whole-text replace, selection included.
        fun setFromOutside(newText: String) {
            rule.runOnIdle {
                val caret = fieldState.selection.max.coerceIn(0, newText.length)
                fieldState.edit {
                    replace(0, length, newText)
                    selection = TextRange(caret)
                }
            }
            rule.waitForIdle()
        }
        setFromOutside(OTHER_TEXT)
        assertEquals("the state holds the other text", OTHER_TEXT, fieldState.text.toString())
        assertShown(OTHER_TEXT, "plain field after the other text is given from outside", label = null)
        setFromOutside(TYPED_TEXT)
        assertEquals("the state holds the typed text again", TYPED_TEXT, fieldState.text.toString())
        assertShown(TYPED_TEXT, "plain field after the typed text is given again from outside", label = null)
    }

    // The two template texts and the typed draft, at the lengths the editor field meets them.
    // Why: the mirror case below replays the editor's own writes at its own lengths.
    @Test
    fun slintTextInputShowsTypedTextGivenAgainAfterSelectionWrites() {
        val trackRows = "\$tf(mi(len), m:ss)\$ \$mi(peak)\$"
        val playingTrack = "\$mi(track)\$ of \$mi(total)\$ \$mi(peak)\$"
        val state = SlintTextInputState(trackRows).apply {
            fontSize = 16f
            singleLine = false
            wrap = TextWrap.WordWrap
            verticalAlignment = VerticalAlignment.Center
            plainKeyboard = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Template"
        }
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(320.dp, 60.dp)) {
                    SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                }
            }
        }
        rule.waitForIdle()
        assertShown(trackRows, "mirror opens on Track rows")
        // What: `giveFromOutside(text)` writes the selection offsets first, then the text, in one idle turn.
        // Why: the host's side effect writes the caret offsets before the text, as the editor does on a switch.
        fun giveFromOutside(text: String) {
            rule.runOnIdle {
                state.setSelectionOffsets(text.length, text.length)
                state.text = text
            }
            rule.waitForIdle()
        }
        giveFromOutside(playingTrack)
        assertShown(playingTrack, "mirror after choosing Playing track")
        rule.onNodeWithTag("field").requestFocus()
        rule.waitForIdle()
        rule.onNodeWithTag("field").performTextReplacement(TYPED_TEXT)
        rule.waitForIdle()
        assertEquals("the state holds the typed text", TYPED_TEXT, state.text)
        assertShown(TYPED_TEXT, "mirror after typing")
        giveFromOutside(trackRows)
        assertShown(trackRows, "mirror after choosing Track rows")
        giveFromOutside(TYPED_TEXT)
        assertEquals("the state holds the typed text again", TYPED_TEXT, state.text)
        assertShown(TYPED_TEXT, "mirror after the typed text is given again")
    }

    // What: `slintTextInputShowsTypedTextGivenAgainAfterFocusLeaves()` replays the editor with the field unfocused
    // between the writes.
    // Why: clicking a Settings row may take focus off the field, and Compose's field may refresh its semantics only
    // while focused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // typeThenClearFocus(); setOther(); setTypedAgain(); expectShownAgain();
    // ```
    @Test
    fun slintTextInputShowsTypedTextGivenAgainAfterFocusLeaves() {
        val trackRows = "\$tf(mi(len), m:ss)\$ \$mi(peak)\$"
        val playingTrack = "\$mi(track)\$ of \$mi(total)\$ \$mi(peak)\$"
        val state = SlintTextInputState(trackRows).apply {
            fontSize = 16f
            singleLine = false
            wrap = TextWrap.WordWrap
            verticalAlignment = VerticalAlignment.Center
            plainKeyboard = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Template"
        }
        val otherState = SlintTextInputState("").apply {
            fontSize = 16f
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Other"
        }
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(420.dp, 60.dp)) {
                    SlintTextInput(state, Modifier.requiredSize(320.dp, 60.dp).testTag("field"))
                    SlintTextInput(otherState, Modifier.requiredSize(100.dp, 60.dp).testTag("other"))
                }
            }
        }
        rule.waitForIdle()
        // What: `giveFromOutside(text)` writes the text first and then the selection, as the editor does.
        // Why: the generated page writes text before it calls set-selection-offsets.
        fun giveFromOutside(text: String) {
            rule.runOnIdle {
                state.text = text
                state.setSelectionOffsets(text.length, text.length)
            }
            rule.waitForIdle()
        }
        giveFromOutside(playingTrack)
        assertShown(playingTrack, "focus case after choosing Playing track")
        rule.onNodeWithTag("field").requestFocus()
        rule.waitForIdle()
        rule.onNodeWithTag("field").performTextReplacement(TYPED_TEXT)
        rule.waitForIdle()
        assertShown(TYPED_TEXT, "focus case after typing")
        rule.onNodeWithTag("other").requestFocus()
        rule.waitForIdle()
        assertEquals("the other field took focus", true, otherState.hasFocus)
        assertEquals("the field gave up focus", false, state.hasFocus)
        giveFromOutside(trackRows)
        assertShown(trackRows, "focus case after choosing Track rows")
        giveFromOutside(TYPED_TEXT)
        assertEquals("the state holds the typed text again", TYPED_TEXT, state.text)
        assertShown(TYPED_TEXT, "focus case after the typed text is given again")
    }

    // What: `slintTextInputShowsTypedTextGivenAgainAfterWritesInsideASideEffect()` writes the external texts
    // in a composable's side effect, as the generated screen does.
    // Why: the generated page pushes a changed template text into the field from a side effect after composition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // requested state changes trigger a side effect that writes state.text then setSelectionOffsets
    // ```
    @Test
    fun slintTextInputShowsTypedTextGivenAgainAfterWritesInsideASideEffect() {
        val trackRows = "\$tf(mi(len), m:ss)\$ \$mi(peak)\$"
        val playingTrack = "\$mi(track)\$ of \$mi(total)\$ \$mi(peak)\$"
        val edited = "\$mi(title)\$"
        val state = SlintTextInputState("").apply {
            fontSize = 16f
            singleLine = false
            wrap = TextWrap.WordWrap
            verticalAlignment = VerticalAlignment.Center
            plainKeyboard = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Template"
        }
        state.text = trackRows
        state.setSelectionOffsets(trackRows.length, trackRows.length)
        val otherState = SlintTextInputState("").apply {
            fontSize = 16f
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Other"
        }
        var outerText by mutableStateOf(trackRows)
        var wrapperText by mutableStateOf(trackRows)
        rule.setContent {
            MaterialTheme {
                SlintFocusHostScope {
                    Box(Modifier.requiredSize(420.dp, 60.dp)) {
                        val target = outerText
                        SideEffect {
                            androidx.compose.runtime.snapshots.Snapshot.withoutReadObservation {
                                if (wrapperText != target) {
                                    wrapperText = target
                                    if (state.text != target) {
                                        state.text = target
                                        state.setSelectionOffsets(target.length, target.length)
                                    }
                                }
                            }
                        }
                        WrapperWithOwnText(state, wrapperText, "field")
                        SlintTextInput(otherState, Modifier.requiredSize(100.dp, 60.dp).testTag("other"))
                    }
                }
            }
        }
        rule.waitForIdle()
        fun giveFromOutside(text: String) {
            rule.runOnIdle { outerText = text }
            rule.waitForIdle()
        }
        giveFromOutside(playingTrack)
        assertShown(playingTrack, "side-effect case after choosing Playing track")
        rule.onNodeWithTag("field").requestFocus()
        rule.waitForIdle()
        rule.onNodeWithTag("field").performTextReplacement(edited)
        rule.waitForIdle()
        assertShown(edited, "side-effect case after typing")
        rule.runOnIdle {
            otherState.focus()
            outerText = trackRows
        }
        rule.waitForIdle()
        assertEquals("the other field took focus", true, otherState.hasFocus)
        assertEquals("the field gave up focus", false, state.hasFocus)
        assertShown(trackRows, "side-effect case after choosing Track rows")
        giveFromOutside(edited)
        assertEquals("the state holds the typed text again", edited, state.text)
        assertShown(edited, "side-effect case after the typed text is given again")
    }

    @Test
    fun plainBasicTextFieldShowsTypedTextGivenAgainWithoutOutputTransformation() {
        runPlainScenario(withOutputTransformation = false, withInputTransformation = false)
    }

    @Test
    fun plainBasicTextFieldShowsTypedTextGivenAgainWithTheSupportOutputTransformation() {
        runPlainScenario(withOutputTransformation = true, withInputTransformation = false)
    }

    @Test
    fun plainBasicTextFieldShowsTypedTextGivenAgainWithBothTransformations() {
        runPlainScenario(withOutputTransformation = true, withInputTransformation = true)
    }
}
