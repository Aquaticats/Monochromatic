package dev.monochromatic.composeslints

// What: `import androidx.compose.ui.graphics.Color` is the color whose channels the test flips.
// Why: a changed tint must change the four numbers a listener reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.test.*` brings the Compose test rule and text finders.
// Why: the test draws the generated window and reads the channel text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithText } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText

// What: `import dev.monochromatic.composeslints.screens.*` imports the generated color-channel window.
// Why: the test renders the exact Kotlin the generator wrote from the color-channels example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ColorChannels, ColorChannelsState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.ColorChannels
import dev.monochromatic.composeslints.screens.ColorChannelsState

// What: `import org.junit.*` brings the assertion, the rule field and the test annotations.
// Why: one Robolectric case draws the window and checks its channel text.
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

// What: `class GeneratedColorChannelsTest` holds the drawn check for color channel reads.
// Why: a listener sees each channel number and its change with the color.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated color channels', () => { it('shows the four channel numbers', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedColorChannelsTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the Compose test rule draws it and exposes each text's words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `colorChannelsShowTheFourBytesAndFollowANewTint` draws and retints the channel text.
    // Why: Slint's channel reads are bytes from 0 to 255, and a new color changes them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('shows the four bytes and follows a new tint', () => { ... });
    // ```
    @Test
    fun colorChannelsShowTheFourBytesAndFollowANewTint() {
        // The generated state whose tint the channel text reads.
        val state = ColorChannelsState()
        // Draw the generated window.
        composeTestRule.setContent {
            ColorChannels(state)
        }
        composeTestRule.waitForIdle()
        // The text prints red, green, blue and alpha, each a byte.
        composeTestRule.onNodeWithText("channels: 128,64,32,192").assertExists()
        // A new tint changes all four numbers.
        composeTestRule.runOnIdle {
            state.tint.set(Color(0xFF123456))
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("channels: 18,52,86,255").assertExists()
    }
}
