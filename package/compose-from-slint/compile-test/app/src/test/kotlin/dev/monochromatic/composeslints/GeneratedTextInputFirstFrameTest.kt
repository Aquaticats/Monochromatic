package dev.monochromatic.composeslints

// What: `Box` and `requiredSize` give the generated window its size.
// Why: the example is a window of a fixed size, whatever room the test's own window has.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize

// What: `MaterialTheme` carries the colours the field support falls back to.
// Why: a generated screen is always drawn inside a theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme

// What: `Modifier` starts a chain of layout changes.
// Why: the window's box takes its size through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `SemanticsActions` names the questions a test or a screen reader can ask a drawn node.
// Why: `GetTextLayoutResult` answers with the text as it was really laid out.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsActions

// What: `createComposeRule` draws a screen in a test, and `onNodeWithContentDescription` finds a part by its spoken name.
// Why: the test stops the rule's clock, so the first frame stays on the screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription

// What: `TextLayoutResult` and `TextStyle` are the laid out text and the look it was laid out with.
// Why: a frame is compared by the look its text really has.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextLayoutResult, TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle

// What: `dp` turns a number into a length that does not depend on the screen's density.
// Why: the generated window's size is written in it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp

// What: `TextInputSample` is the screen written from `text_input.slint`, with its state class.
// Why: its number field has a size and a place other than the field support's own defaults.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextInputSample, TextInputSampleState } from './screens/TextInputSample';
// ```
import dev.monochromatic.composeslints.screens.TextInputSample
import dev.monochromatic.composeslints.screens.TextInputSampleState

// What: JUnit's checks and markers, and Robolectric, which draws Android's screens on this computer.
// Why: the first frame is read from a really laid out text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from 'vitest';
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The generated field has its written look in the first frame, not its support's defaults for one frame. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [36])
class GeneratedTextInputFirstFrameTest {
    /** Draws the screen and stops its clock. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Look the number field's text was laid out with in the frame on the screen. */
    private fun drawnStyle(): TextStyle {
        /** Laid out texts of the field, which answers with exactly one. */
        val layouts = mutableListOf<TextLayoutResult>()
        composeTestRule.onNodeWithContentDescription("Number field").fetchSemanticsNode()
            .config[SemanticsActions.GetTextLayoutResult].action!!.invoke(layouts)
        return layouts.single().layoutInput.style
    }

    /** With the clock stopped no second frame can mend the first. */
    @Test
    fun theFirstFrameHasTheWrittenTextSizeAndColour() {
        /** State of the generated screen, whose number field writes its own size. */
        val state = TextInputSampleState()
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(420.dp, 420.dp)) {
                    TextInputSample(state)
                }
            }
        }
        /** Look in the first frame. */
        val first = drawnStyle()
        composeTestRule.mainClock.autoAdvance = true
        composeTestRule.waitForIdle()
        /** Look once nothing moves any more. */
        val settled = drawnStyle()
        assertEquals("text size in the first frame", settled.fontSize, first.fontSize)
        assertEquals("text colour in the first frame", settled.color, first.color)
        assertEquals("line height in the first frame", settled.lineHeight, first.lineHeight)
    }
}
