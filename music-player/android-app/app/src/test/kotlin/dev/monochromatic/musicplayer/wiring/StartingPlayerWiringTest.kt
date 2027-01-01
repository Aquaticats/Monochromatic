// What:     `StartingPlayerWiringTest` checks the frame the activity draws before the playback service binds.
// Why:      The first frame must show the player's own chrome, not the old "Starting Music Player..." gate.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithText
import dev.monochromatic.musicplayer.startingPlayerContent
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What:     `@RunWith(RobolectricTestRunner::class)` renders the Compose frame on the host JVM.
// Why:      The frame is a Compose composable, which plain JUnit cannot compose.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest with a rendered React test context
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w485dp-h1080dp-mdpi")
class StartingPlayerWiringTest {
    /** Compose test rule that hosts the starting frame. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** The starting frame draws the player's transport controls and the old starting gate is gone. */
    @Test(timeout = 10_000L)
    fun theStartingFrameDrawsThePlayerChromeNotTheGate() {
        composeTestRule.setContent {
            MaterialTheme {
                startingPlayerContent()
            }
        }
        composeTestRule.onAllNodesWithContentDescription("Previous track").onFirst().assertExists()
        composeTestRule.onAllNodesWithContentDescription("Play").onFirst().assertExists()
        composeTestRule.onAllNodesWithContentDescription("Next track").onFirst().assertExists()
        composeTestRule.onNodeWithText("Starting Music Player...").assertDoesNotExist()
    }
}
