// What: draws the TextInput numeric fixture and replays the Slint-measured behavior steps on Compose.
// Why: Slint's own viewer wrote the expected sizes, byte offsets, selection and callback counts, so a
// text field that puts a letter, caret or selection elsewhere fails this test.
package screensonce.runtime

// What: `androidx.compose.foundation.background` fills the case window white.
// Why: the fixture was drawn against a white window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box`, `fillMaxSize`, `offset` and `requiredSize` draw the case window.
// Why: the fixture's bounds are compared in logical pixels at mdpi.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, offset, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.LocalTextStyle` and `MaterialTheme` supply the app's Material defaults.
// Why: generated screens run inside the app's Material theme with the shared Inter font.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime` holds the composition locals around each screen.
// Why: the test sets the shared font, density and reading direction.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
// What: `androidx.compose.ui.Modifier` attaches the window size, background, offset and test tags.
// Why: bounds and semantics are found by tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` fills the case window white.
// Why: the Slint fixture's window is white.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.input.key.Key` names the keys a keyboard presses.
// Why: the behavior replay presses arrows, Enter, Backspace, Escape and a letter.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `androidx.compose.ui.platform.LocalDensity` and `LocalLayoutDirection` set the test density and direction.
// Why: the fixture numbers are at mdpi and left to right.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
// What: `androidx.compose.ui.platform.testTag` names each element in the semantics tree.
// Why: the test reads each named element's drawn bounds and drives it by tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.semantics.SemanticsProperties` and `getOrNull` read the screen-reader name.
// Why: the numeric fixture names its field "Hello field".
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsProperties, getOrNull } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
// What: `androidx.compose.ui.test` drives clicks, IME text input and hardware keys and inspects semantics.
// Why: the behavior replay acts as a user does, through the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag, performClick, performKeyInput, performTextInput, pressKey } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.pressKey
// What: `androidx.compose.ui.text.TextStyle` gives the test text its shared font settings.
// Why: Slint and Compose measure the same Inter font.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle
// What: `androidx.compose.ui.unit` builds the mdpi density and sp text size.
// Why: Slint logical pixels equal mdpi dp, and text sizes are in sp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection, TextUnit, dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
// What: `java.io.File` and `org.json.JSONObject` read the Slint measurement JSON.
// Why: every expected number and behavior string comes from Slint's own viewer run.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// import { JSONObject } from 'org.json';
// ```
import java.io.File
import org.json.JSONObject
// What: `java.util.Locale` formats failure numbers with a dot.
// Why: failure messages read the same in every locale.
//
// In TS you'd write (pseudocode):
// ```ts
// // Number formatting
// ```
import java.util.Locale
// What: `kotlin.math.abs` compares drawn numbers with a tolerance.
// Why: Compose rounds to whole pixels while Slint reports fractions.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.abs
// ```
import kotlin.math.abs
// What: JUnit annotations run the test under Robolectric with native graphics.
// Why: the test draws real Compose text and reads real bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private fun assertTextInputClose(
    label: String,
    actual: Float,
    expected: Float,
    tolerance: Float = 1.5f,
) {
    val difference = abs(actual - expected)
    if (difference > tolerance) {
        throw AssertionError(
            String.format(
                Locale.ROOT,
                "%s: expected %.3f, measured %.3f (difference %.3f)",
                label,
                expected,
                actual,
                difference,
            ),
        )
    }
}

private fun loadTextInputMeasurements(): JSONObject {
    val file = File(
        flexboxRepositoryRoot(),
        "package/compose-from-slint/compose-support/fixtures/slint_text_input_measurements.json",
    )
    return JSONObject(file.readText())
}

private fun elementBounds(elements: JSONObject, id: String): FloatArray {
    val item = elements.getJSONObject(id)
    return floatArrayOf(
        item.getDouble("x").toFloat(),
        item.getDouble("y").toFloat(),
        item.getDouble("width").toFloat(),
        item.getDouble("height").toFloat(),
    )
}

private fun probeString(
    state: SlintTextInputState,
    edited: Int,
    accepted: Int,
): String {
    val focusMark = if (state.hasFocus) "F" else "-"
    val selectionMark = if (state.hasSelection) "S" else "-"
    return buildString {
        append(state.text)
        append('|').append(state.cursorPositionByteOffset)
        append('|').append(state.anchorPositionByteOffset)
        append('|').append(focusMark)
        append('|').append(state.preeditText)
        append('|').append(edited)
        append('|').append(accepted)
        append('|').append(selectionMark)
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintTextInputNumericTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun drawsTextInputSizesWithSlintsBounds() {
        val measurements = loadTextInputMeasurements()
        val elements = measurements.getJSONObject("text_input.slint").getJSONObject("elements")
        val fontFamily = flexboxSharedFontFamily()
        val hello = SlintTextInputState("Hello").apply {
            fontSize = 16f
            singleLine = true
            verticalAlignment = VerticalAlignment.Center
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Hello field"
        }
        val empty = SlintTextInputState("").apply {
            fontSize = 16f
            singleLine = true
        }
        val wrapped = SlintTextInputState("one two three four five six seven").apply {
            fontSize = 16f
            singleLine = false
            wrap = TextWrap.WordWrap
        }
        val multiline = SlintTextInputState("line one\nline two").apply {
            fontSize = 16f
            singleLine = false
            wrap = TextWrap.NoWrap
            horizontalAlignment = HorizontalAlignment.Left
            verticalAlignment = VerticalAlignment.Top
        }
        val centered = SlintTextInputState("X").apply {
            fontSize = 16f
            singleLine = true
            horizontalAlignment = HorizontalAlignment.Center
            verticalAlignment = VerticalAlignment.Center
        }
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = fontFamily,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                    ),
                ) {
                    val inherited = LocalDensity.current
                    CompositionLocalProvider(
                        LocalDensity provides Density(inherited.density, 1f),
                        LocalLayoutDirection provides LayoutDirection.Ltr,
                    ) {
                        val metrics = rememberSlintTextMetrics()
                        Box(
                            Modifier
                                .requiredSize(320.dp, 320.dp)
                                .background(Color.White)
                                .testTag("case-root"),
                        ) {
                            for ((tag, fieldState) in listOf(
                                "hello" to hello,
                                "empty" to empty,
                                "wrapped" to wrapped,
                                "multiline" to multiline,
                                "centered" to centered,
                            )) {
                                val bounds = elementBounds(elements, tag)
                                Box(
                                    Modifier
                                        .offset(bounds[0].dp, bounds[1].dp)
                                        .requiredSize(bounds[2].dp, bounds[3].dp),
                                ) {
                                    SlintTextInput(fieldState, Modifier.fillMaxSize().testTag(tag))
                                }
                            }
                            for ((tag, width) in listOf(
                                "hello-width" to hello.infoH(metrics).preferred,
                                "hello-height" to hello.infoV(metrics, 120f).preferred,
                                "empty-width" to empty.infoH(metrics).preferred,
                                "empty-height" to empty.infoV(metrics, 304f).preferred,
                                "wrapped-width" to wrapped.infoH(metrics).preferred,
                                "wrapped-height" to wrapped.infoV(metrics, 80f).preferred,
                                "multi-width" to multiline.infoH(metrics).preferred,
                                "multi-height" to multiline.infoV(metrics, 200f).preferred,
                            )) {
                                val bounds = elementBounds(elements, tag)
                                Box(
                                    Modifier
                                        .offset(bounds[0].dp, bounds[1].dp)
                                        .requiredSize(width.dp, 1.dp)
                                        .testTag(tag),
                                )
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("case-root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        for (tag in listOf(
            "hello", "empty", "wrapped", "multiline", "centered",
            "hello-width", "hello-height", "empty-width", "empty-height",
            "wrapped-width", "wrapped-height", "multi-width", "multi-height",
        )) {
            val expected = elementBounds(elements, tag)
            val bounds = rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            val tolerance = if (tag.contains("-")) 4.5f else 2.5f
            assertTextInputClose("$tag x", bounds.left - root.left, expected[0], tolerance = tolerance)
            assertTextInputClose("$tag y", bounds.top - root.top, expected[1], tolerance = tolerance)
            assertTextInputClose("$tag width", bounds.width, expected[2], tolerance = tolerance)
            assertTextInputClose("$tag height", bounds.height, expected[3], tolerance = tolerance)
        }
        val helloNode = rule.onNodeWithTag("hello", useUnmergedTree = true).fetchSemanticsNode()
        val label = helloNode.config.getOrNull(SemanticsProperties.ContentDescription)
        if (label != listOf("Hello field")) {
            throw AssertionError("hello's screen-reader name was $label")
        }
    }

    @Test
    fun replaysSlintMeasuredTextInputBehavior() {
        val measurements = loadTextInputMeasurements()
        val steps = measurements.getJSONObject("text_input_behavior.slint").getJSONObject("steps")
        val state = SlintTextInputState("aé花👋b").apply {
            fontSize = 16f
            singleLine = true
            verticalAlignment = VerticalAlignment.Center
            horizontalAlignment = HorizontalAlignment.Start
            selectionBackgroundColor = Color(0xFF336699)
            selectionForegroundColor = Color.White
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Probe field"
        }
        val viewed = SlintTextInputState("abc").apply {
            fontSize = 16f
            singleLine = true
            readOnly = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Read only"
        }
        val number = SlintTextInputState("").apply {
            fontSize = 16f
            singleLine = true
            inputType = InputType.Number
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Number"
        }
        val decimal = SlintTextInputState("").apply {
            fontSize = 16f
            singleLine = true
            inputType = InputType.Decimal
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Decimal"
        }
        val multi = SlintTextInputState("a").apply {
            fontSize = 16f
            singleLine = false
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Multi"
        }
        val editedCounts = IntArray(6)
        val acceptedCounts = IntArray(6)
        state.edited = { editedCounts[0] += 1 }
        state.accepted = { acceptedCounts[0] += 1 }
        viewed.edited = { editedCounts[1] += 1 }
        number.edited = { editedCounts[2] += 1 }
        decimal.edited = { editedCounts[3] += 1 }
        multi.accepted = { acceptedCounts[4] += 1 }
        state.keyPressed = { event ->
            if (event.text == "\u001b") EventResult.Accept else EventResult.Reject
        }
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(420.dp, 360.dp).background(Color.White)) {
                    Box(Modifier.offset(10.dp, 10.dp).requiredSize(300.dp, 40.dp)) {
                        SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                    }
                    Box(Modifier.offset(10.dp, 180.dp).requiredSize(120.dp, 30.dp)) {
                        SlintTextInput(viewed, Modifier.fillMaxSize().testTag("ro"))
                    }
                    Box(Modifier.offset(140.dp, 180.dp).requiredSize(120.dp, 30.dp)) {
                        SlintTextInput(number, Modifier.fillMaxSize().testTag("num"))
                    }
                    Box(Modifier.offset(270.dp, 180.dp).requiredSize(120.dp, 30.dp)) {
                        SlintTextInput(decimal, Modifier.fillMaxSize().testTag("dec"))
                    }
                    Box(Modifier.offset(10.dp, 220.dp).requiredSize(300.dp, 80.dp)) {
                        SlintTextInput(multi, Modifier.fillMaxSize().testTag("multi"))
                    }
                }
            }
        }
        rule.waitForIdle()
        fun assertStep(name: String) {
            val expected = steps.getJSONObject(name).getString("probe")
            val actual = probeString(state, editedCounts[0], acceptedCounts[0])
            if (actual != expected) {
                throw AssertionError("step $name: Slint=$expected Compose=$actual")
            }
        }
        assertStep("start")
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        assertStep("focus")
        rule.onNodeWithTag("field").performTextInput("a")
        rule.waitForIdle()
        assertStep("type-a")
        rule.onNodeWithTag("field").performKeyInput { pressKey(Key.DirectionLeft) }
        rule.waitForIdle()
        assertStep("left-one")
        rule.onNodeWithTag("field").performKeyInput { pressKey(Key.DirectionLeft) }
        rule.waitForIdle()
        assertStep("left-two")
        rule.onNodeWithTag("field").performKeyInput { pressKey(Key.Enter) }
        rule.waitForIdle()
        assertStep("return-accepted")
        rule.onNodeWithTag("field").performKeyInput { pressKey(Key.Backspace) }
        rule.waitForIdle()
        assertStep("backspace")
        state.setSelectionOffsets(1, 1)
        rule.waitForIdle()
        assertStep("set1")
        state.setSelectionOffsets(2, 2)
        rule.waitForIdle()
        assertStep("set2")
        state.setSelectionOffsets(4, 4)
        rule.waitForIdle()
        assertStep("set4")
        state.setSelectionOffsets(7, 7)
        rule.waitForIdle()
        assertStep("set7")
        state.setSelectionOffsets(10, 10)
        rule.waitForIdle()
        assertStep("set10")
        state.setSelectionOffsets(100, -5)
        rule.waitForIdle()
        assertStep("sethuge")
        state.selectAll()
        rule.waitForIdle()
        assertStep("select-all")
        state.clearSelection()
        rule.waitForIdle()
        assertStep("clear-selection")
        state.text = "Xé花"
        rule.waitForIdle()
        assertStep("external-text")
        rule.onNodeWithTag("field").performKeyInput { pressKey(Key.Escape) }
        rule.waitForIdle()
        assertStep("key-accepted")
        rule.onNodeWithTag("field").performTextInput("x")
        rule.waitForIdle()
        assertStep("key-rejected")
        fun expectedOther(name: String): String {
            val raw = steps.getJSONObject(name).getString("other")
            return raw.split('|').dropLast(1).joinToString("|")
        }
        fun actualOther(): String = listOf(
            viewed.text, viewed.cursorPositionByteOffset.toString(), editedCounts[1].toString(),
            number.text, number.cursorPositionByteOffset.toString(), editedCounts[2].toString(),
            decimal.text, decimal.cursorPositionByteOffset.toString(), editedCounts[3].toString(),
            multi.text, acceptedCounts[4].toString(), multi.cursorPositionByteOffset.toString(),
        ).joinToString("|")
        rule.onNodeWithTag("ro").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("ro").performKeyInput { pressKey(Key.Y) }
        rule.onNodeWithTag("ro").performKeyInput { pressKey(Key.Backspace) }
        rule.waitForIdle()
        if (actualOther() != expectedOther("read-only")) {
            throw AssertionError("step read-only: Slint=${expectedOther("read-only")} Compose=${actualOther()}")
        }
        rule.onNodeWithTag("num").performClick()
        rule.waitForIdle()
        for (character in listOf("x", "5", ".", "2", "-")) {
            rule.onNodeWithTag("num").performTextInput(character)
            rule.waitForIdle()
        }
        if (actualOther() != expectedOther("number")) {
            throw AssertionError("step number: Slint=${expectedOther("number")} Compose=${actualOther()}")
        }
        rule.onNodeWithTag("dec").performClick()
        rule.waitForIdle()
        for (character in listOf("x", "-", "5", ".", "2", ".")) {
            rule.onNodeWithTag("dec").performTextInput(character)
            rule.waitForIdle()
        }
        if (actualOther() != expectedOther("decimal")) {
            throw AssertionError("step decimal: Slint=${expectedOther("decimal")} Compose=${actualOther()}")
        }
        rule.onNodeWithTag("multi").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("multi").performKeyInput { pressKey(Key.Enter) }
        rule.waitForIdle()
        rule.onNodeWithTag("multi").performTextInput("b")
        rule.waitForIdle()
        if (actualOther() != expectedOther("multiline")) {
            throw AssertionError("step multiline: Slint=${expectedOther("multiline")} Compose=${actualOther()}")
        }
    }
}
