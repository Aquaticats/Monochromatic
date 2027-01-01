// Wiring case: a slow swipe over a song row of the app's own list scrolls the list and opens no menu, playing no song.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The case renders the app's real track list and drives its pointer input directly.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.down
import androidx.compose.ui.test.up
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.trackListPane
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** One slow one-second finger drag starts on a song row and checks what the list does. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class SlowSwipeOnSongRowWiringTest {
    /** Compose test rule that hosts the list in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** A slow swipe over a song row scrolls the list, opens no menu and plays nothing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSlowSwipeOverASongOpensNoMenuAndPlaysNothing() {
        /** Library indices the list reported as played. */
        val played: MutableList<Int> = mutableListOf()
        /** Library indices whose menu the list asked to open. */
        val opened: MutableList<Int> = mutableListOf()
        composeTestRule.setContent {
            MaterialTheme {
                trackListPane(
                    entries = flatPage(count = 30),
                    onPlay = { index -> played += index },
                    onOpenMenu = { index, _ -> opened += index },
                    modifier = Modifier.fillMaxSize(),
                )
            }
        }
        composeTestRule.waitForIdle()
        /** The list's scrollable viewport, which stays in place while its rows scroll. */
        val list = composeTestRule.onNodeWithTag(TRACK_LIST_TAG)
        /** Where the finger lands inside the viewport, on a song row. */
        val start = Offset(200f, 400f)
        composeTestRule.mainClock.autoAdvance = false
        list.performTouchInput { down(start) }
        composeTestRule.waitForIdle()
        // Move the finger slowly upward for one second, so the list scrolls under it.
        list.performTouchInput {
            for (step in 1..20) {
                advanceEventTime(50L)
                moveTo(Offset(start.x, start.y - step * 10f))
            }
        }
        composeTestRule.waitForIdle()
        /** Current vertical scroll position of the list, in pixels. */
        val scrollPosition: Float = list.fetchSemanticsNode()
            .config[SemanticsProperties.VerticalScrollAxisRange]
            .value()
        assertTrue("the slow swipe scrolled the list: $scrollPosition", scrollPosition > 0f)
        // Hold the finger down past the long-press time before lifting it.
        composeTestRule.mainClock.advanceTimeBy(700L, ignoreFrameDuration = true)
        composeTestRule.waitForIdle()
        list.performTouchInput {
            advanceEventTime(50L)
            up()
        }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.autoAdvance = true
        composeTestRule.waitForIdle()
        assertEquals("no row opened its menu, opened=$opened", emptyList<Int>(), opened)
        assertEquals("no row was played, played=$played", emptyList<Int>(), played)
    }
}
