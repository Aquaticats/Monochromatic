package dev.monochromatic.composeslints

// What: `import androidx.compose.ui.test.*` brings the Compose test rule, finders and assertions.
// Why: the test draws the generated Flickable and reads what a person sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithText } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText

// What: `import dev.monochromatic.composeslints.screens.*` imports the generated Flickable window and state.
// Why: the test renders the exact Kotlin the generator wrote from the example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FlickablePane, FlickablePaneState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.FlickablePane
import dev.monochromatic.composeslints.screens.FlickablePaneState

// What: `import org.junit.*` brings assertions, the rule field and the test annotations.
// Why: one Robolectric case renders the generated Flickable once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class FlickableTest` holds the one Robolectric case that draws generated FlickablePane.
// Why: it shows the generated Flickable compiles, draws its text and follows a written content-y binding.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('FlickablePane', () => { it('draws and follows content-y', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class FlickableTest {
    // What: `composeTestRule` hosts the generated Flickable in an empty activity.
    // Why: the Compose test rule draws the composable and exposes its semantics tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `generatedFlickableDrawsAndFollowsContentY` changes the bound content-y and checks the live offset.
    // Why: a generated Flickable must read and follow content-y the way the Slint screen writes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('draws and follows content-y', () => { ... });
    // ```
    @Test
    fun generatedFlickableDrawsAndFollowsContentY() {
        // The generated state the test drives.
        val state = FlickablePaneState()
        // Start at the top so the first invented text is inside the viewport.
        state.scrollY.set(0f)
        // Draw the generated composable.
        composeTestRule.setContent {
            FlickablePane(state)
        }
        composeTestRule.waitForIdle()
        // The invented text inside the Flickable is drawn.
        composeTestRule.onNodeWithText("Shelf memory reserve").assertExists()
        // The Flickable records the size Compose assigned and keeps its written id as a test tag.
        assertEquals(200f, state.flick.assignedWidth, 1f)
        assertEquals(120f, state.flick.assignedHeight, 1f)
        composeTestRule.onNodeWithTag("flick", useUnmergedTree = true).assertExists()
        // A written scroll offset moves the live content-y.
        composeTestRule.runOnIdle { state.scrollY.set(-80f) }
        composeTestRule.waitForIdle()
        assertEquals(-80f, state.flick.contentY.value, 1f)
    }
}
