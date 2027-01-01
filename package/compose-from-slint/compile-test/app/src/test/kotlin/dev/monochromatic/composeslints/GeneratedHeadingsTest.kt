// What: `GeneratedHeadingsTest` checks the headings of the generated `headings.slint` example in TalkBack's tree.
// Why: a heading is a title a listener jumps to with TalkBack's heading navigation, in an `if`, in a `for` and
// inside a component of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated headings', () => { it('marks every element of the heading component', () => { ... }); });
// ```
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` gives the generated screen its default colours.
// Why: the drawn example runs inside the same Material theme the other generated screens use.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme

// What: `androidx.compose.ui.semantics.SemanticsProperties` names the heading key and the text key read from a node.
// Why: the test asks what TalkBack is given for each title, not what the generator wrote.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsProperties } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsProperties

// What: `androidx.compose.ui.test` draws the generated screen and finds and asserts on its nodes.
// Why: the checks click and change the screen's state as a listener's device does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithText, onNodeWithContentDescription, assert } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText

// What: `dev.monochromatic.composeslints.screens.HeadingsSample` imports the generated example and its state.
// Why: the test draws the exact Kotlin the generator wrote from `headings.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { HeadingsSample, HeadingsSampleState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.HeadingsSample
import dev.monochromatic.composeslints.screens.HeadingsSampleState

// What: `org.junit` brings the test annotation, rule field and assertions.
// Why: each check runs as a host JVM test under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test, expect } from 'test';
// ```
import org.junit.Assert.assertFalse
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `GeneratedHeadingsTest` holds the drawn heading checks for the small heading example.
// Why: TalkBack must get the heading role on each element of the heading component in every placement.
//
// In TS you'd write (pseudocode):
// ```ts
// class GeneratedHeadingsTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedHeadingsTest {
    // What: `composeTestRule` hosts the generated screen in an empty activity.
    // Why: the Compose test rule draws the screen and exposes every node's semantics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    /** The matcher for a node TalkBack announces as a heading. */
    private val heading: SemanticsMatcher = SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading)

    /** Draws the generated heading example and returns its state. */
    private fun show(): HeadingsSampleState {
        // The generated state whose properties drive the conditional and repeated headings.
        val state = HeadingsSampleState()
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                HeadingsSample(state)
            }
        }
        // Wait for the first composition and layout to settle.
        composeTestRule.waitForIdle()
        // Hand the state to the test.
        return state
    }

    /** An `if` heading is a heading while shown and gone after its condition turns false. */
    @Test
    fun aHeadingInAnIfIsAHeading() {
        // The generated state drives the conditional heading.
        val state = show()
        // The conditional heading speaks its words as a heading.
        composeTestRule.onNodeWithText("Conditional").assert(heading)
        // Switch the condition off.
        composeTestRule.runOnIdle {
            state.showExtra.set(false)
        }
        composeTestRule.waitForIdle()
        // The conditional heading is gone.
        composeTestRule.onNodeWithText("Conditional").assertDoesNotExist()
        // Switch it back on.
        composeTestRule.runOnIdle {
            state.showExtra.set(true)
        }
        composeTestRule.waitForIdle()
        // The heading is back with its heading role.
        composeTestRule.onNodeWithText("Conditional").assert(heading)
    }

    /** A `for` heading is a heading in each row and follows its model. */
    @Test
    fun aHeadingInAForIsAHeading() {
        // The generated state drives the repeated headings.
        val state = show()
        // Each row's heading speaks its label as a heading.
        composeTestRule.onNodeWithText("Alpha").assert(heading)
        composeTestRule.onNodeWithText("Beta").assert(heading)
        // Replace the model with one different row.
        composeTestRule.runOnIdle {
            state.labels.set(listOf("Gamma"))
        }
        composeTestRule.waitForIdle()
        // The old rows are gone and the new row is a heading.
        composeTestRule.onNodeWithText("Alpha").assertDoesNotExist()
        composeTestRule.onNodeWithText("Beta").assertDoesNotExist()
        composeTestRule.onNodeWithText("Gamma").assert(heading)
    }

    /** A heading inside a component of its own is a heading, including a limited text and a labelled one. */
    @Test
    fun aHeadingInsideAComponentOfItsOwnIsAHeading() {
        // Draw the generated example with its component heading.
        show()
        // The component's limited text heading speaks its words as a heading.
        composeTestRule.onNodeWithText("In a component").assert(heading)
        // The component's labelled heading speaks its label as a heading.
        composeTestRule.onNodeWithContentDescription("Spoken heading").assert(heading)
    }

    /** Text that is not an element of the heading component is not a heading. */
    @Test
    fun plainTextIsNotAHeading() {
        // Draw the generated example.
        show()
        // The plain text node keeps its words without the heading role.
        val plain = composeTestRule.onNodeWithText("Plain text").fetchSemanticsNode()
        assertFalse(plain.config.contains(SemanticsProperties.Heading))
    }
}
