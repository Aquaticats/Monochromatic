package dev.monochromatic.composeslints

// What: `import androidx.compose.ui.semantics.SemanticsActions` reaches a drawn text's layout result.
// Why: the test reads the span that underlines the access letter from the real Compose text layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsActions

// What: `import androidx.compose.ui.test.*` brings the Compose test rule and text finders.
// Why: the test draws the generated label and finds it by the plain words a screen reader hears.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithText } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText

// What: `import androidx.compose.ui.text.TextLayoutResult` is the measured layout carrying the styled text.
// Why: the underlined span lives on the layout's AnnotatedString input.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextLayoutResult } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextLayoutResult

// What: `import androidx.compose.ui.text.style.TextDecoration` names the underline style.
// Why: the access letter is underlined, never shown with literal markup characters.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextDecoration } from '@compose/ui/text/style';
// ```
import androidx.compose.ui.text.style.TextDecoration

// What: `import dev.monochromatic.composeslints.screens.*` imports the generated styled label and struct.
// Why: the test renders the exact Kotlin the generator wrote from the action menu's row label.
//
// In TS you'd write (pseudocode):
// ```ts
// import { S_MenuRowItem, StyledLabel, StyledLabelState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.S_MenuRowItem
import dev.monochromatic.composeslints.screens.StyledLabel
import dev.monochromatic.composeslints.screens.StyledLabelState

// What: `import org.junit.*` brings assertions, the rule field and the test annotations.
// Why: one Robolectric case draws the label and checks its words and underline.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class GeneratedStyledTextTest` holds the drawn check for `StyledText` and `@markdown`.
// Why: a listener hears the plain sentence while the drawn access letter is underlined, and a new item updates both.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated styled text', () => { it('speaks plain words and underlines the access letter', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedStyledTextTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the Compose test rule draws it and exposes each text's words and layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `markedUpLabelSpeaksPlainWordsUnderlinesTheAccessLetterAndFollowsItsItem` drives the label.
    // Why: Slint's `@markdown` draws `<u>` as an underline and removes the tags from what TalkBack hears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('speaks plain words and underlines the access letter', () => { ... });
    // ```
    @Test
    fun markedUpLabelSpeaksPlainWordsUnderlinesTheAccessLetterAndFollowsItsItem() {
        // The generated state whose item the label reads.
        val state = StyledLabelState()
        // Draw the generated window.
        composeTestRule.setContent {
            StyledLabel(state)
        }
        composeTestRule.waitForIdle()
        // The screen reader meets the plain sentence, never the markdown tags.
        composeTestRule.onNodeWithText("Open folder").assertExists()
        // The access letter at the start is underlined in the drawn text.
        assertUnderlined("Open folder", 0, 1)
        // A new item changes both the spoken words and the underlined letter.
        composeTestRule.runOnIdle {
            state.item.set(S_MenuRowItem(labelBefore = "Close", access = "C", labelAfter = " window"))
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Close window").assertExists()
        // The access letter now sits after "Close ".
        assertUnderlined("Close window", 6, 7)
    }

    // What: `assertUnderlined(fullText, start, end)` checks the span style Compose draws over one range.
    // Why: the underline is what a listener sees on the access letter of every menu row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function assertUnderlined(fullText: string, start: number, end: number): void { ... }
    // ```
    private fun assertUnderlined(
        fullText: String,
        start: Int,
        end: Int,
    ) {
        // The text node found by the words a screen reader hears.
        val node = composeTestRule.onNodeWithText(fullText)
        // The text layout result the node reports to accessibility services.
        val results = ArrayList<TextLayoutResult>()
        composeTestRule.runOnIdle {
            node.fetchSemanticsNode().config[SemanticsActions.GetTextLayoutResult].action?.invoke(results)
        }
        // Exactly one layout result belongs to the one label.
        assertEquals(1, results.size)
        // The styled text Compose laid out.
        val styledText = results[0].layoutInput.text
        // The plain characters carry no markup leftovers.
        assertEquals(fullText, styledText.text)
        // Whether one span underlines exactly the access letter.
        val underlinedAccessLetter = styledText.spanStyles.any { range ->
            range.start == start && range.end == end &&
                range.item.textDecoration == TextDecoration.Underline
        }
        // The underline covers the access letter and nothing else.
        assertTrue(underlinedAccessLetter)
    }
}
