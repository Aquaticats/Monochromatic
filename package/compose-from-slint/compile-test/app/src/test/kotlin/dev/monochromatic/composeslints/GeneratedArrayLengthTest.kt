package dev.monochromatic.composeslints

// What: `import androidx.compose.ui.test.*` brings the Compose test rule, finders and assertions.
// Why: the test draws the generated window and reads what a listener sees after the model changes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithText } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText

// What: `import dev.monochromatic.composeslints.screens.*` imports the generated counted-names window.
// Why: the test renders the exact Kotlin the generator wrote from the array-length example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CountedNames, CountedNamesState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.CountedNames
import dev.monochromatic.composeslints.screens.CountedNamesState

// What: `import org.junit.*` brings the assertion, the rule field and the test annotations.
// Why: one Robolectric case draws the window and checks its count text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class GeneratedArrayLengthTest` holds the drawn check for an array's length.
// Why: a listener reads the count of the names, and it follows a shorter model without a new screen.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated array length', () => { it('shows the count of the names', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedArrayLengthTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the Compose test rule draws it and exposes each text's words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `arrayLengthShowsTheModelSizeAndFollowsAShorterModel` draws and updates the count text.
    // Why: Slint's array `.length` counts the model's rows, and a changed model changes what is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('shows the model size and follows a shorter model', () => { ... });
    // ```
    @Test
    fun arrayLengthShowsTheModelSizeAndFollowsAShorterModel() {
        // The generated state whose names model the count reads.
        val state = CountedNamesState()
        // Draw the generated window.
        composeTestRule.setContent {
            CountedNames(state)
        }
        composeTestRule.waitForIdle()
        // The three names of the initial model are counted.
        composeTestRule.onNodeWithText("count: 3").assertExists()
        // A shorter model changes the count a listener hears.
        composeTestRule.runOnIdle {
            state.names.set(listOf("Alder", "Birch"))
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("count: 9").assertExists()
        composeTestRule.onNodeWithText("count: 3").assertDoesNotExist()
    }
}
