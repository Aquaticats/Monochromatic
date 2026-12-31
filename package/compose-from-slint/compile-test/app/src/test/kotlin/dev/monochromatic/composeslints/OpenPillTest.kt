package dev.monochromatic.composeslints

// What: `import androidx.compose.ui.semantics.Role` and `SemanticsProperties` read the role TalkBack receives.
// Why: the test asserts OpenPill is one button, not an untyped box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Role, SemanticsProperties } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties

// What: `import androidx.compose.ui.test.*` brings the Compose test rule, finders and assertions.
// Why: the test draws the generated OpenPill, clicks its TalkBack button and reads its semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, hasClickAction } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertExists
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodes
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick

// What: `import dev.monochromatic.composeslints.screens.*` imports the generated OpenPill composable and state.
// Why: the test renders the exact Kotlin the generator wrote.
//
// In TS you'd write (pseudocode):
// ```ts
// import { OpenPill, OpenPillState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.OpenPill
import dev.monochromatic.composeslints.screens.OpenPillState

// What: `import org.junit.*` brings the assertion, the rule field and the test annotations.
// Why: one Robolectric case renders OpenPill once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class OpenPillTest` holds the one Robolectric case that draws generated OpenPill.
// Why: it proves TalkBack gets one button named "Open folder", a click reaches the callback and changing
// `icon-only` updates the drawn state.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('OpenPill', () => { it('is one button that clicks and changes icon-only', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class OpenPillTest {
    // What: `composeTestRule` hosts the generated OpenPill in an empty activity.
    // Why: the Compose test rule draws the composable and exposes its semantics tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `openPillIsOneButtonThatClicksAndChangesIconOnly` drives the drawn OpenPill as a listener would.
    // Why: a real click, the TalkBack tree and an `icon-only` change show the generated code compiles and works.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('is one button that clicks and changes icon-only', () => { ... });
    // ```
    @Test
    fun openPillIsOneButtonThatClicksAndChangesIconOnly() {
        // The generated state the test drives.
        val state = OpenPillState()
        // Counts clicks through the generated public callback.
        var clicks = 0
        state.clicked.f = { clicks += 1 }
        // Draw the generated composable.
        composeTestRule.setContent {
            OpenPill(state)
        }
        composeTestRule.waitForIdle()
        // TalkBack finds one button named "Open folder".
        val button = composeTestRule.onNodeWithContentDescription("Open folder")
        button.assertExists()
        button.assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        composeTestRule.onAllNodes(hasClickAction()).assertCountEquals(1)
        // Clicking it fires the generated callback.
        button.performClick()
        composeTestRule.waitForIdle()
        assertEquals(1, clicks)
        // Changing icon-only hides the written label and shrinks the pill to a circle.
        state.iconOnly.set(true)
        composeTestRule.waitForIdle()
        assertFalse(state.openLabel.visible.value)
        assertEquals(4f, state.pill.x.value)
        assertEquals(40f, state.pill.width.value)
        assertEquals(48f, state.width.value)
        // The same one button still carries the spoken name.
        button.assertExists()
        composeTestRule.onAllNodes(hasClickAction()).assertCountEquals(1)
    }
}
