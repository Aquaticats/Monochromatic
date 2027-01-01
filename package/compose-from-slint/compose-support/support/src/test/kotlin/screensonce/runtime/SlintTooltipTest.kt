// What: Robolectric screens for the tooltip support: a hovering pointer gets a tip with its delay and offset,
// and a device without a hover pointer keeps the screen whole with no tip at all.
// Why: Android has no resting pointer most of the time, so the tip's part falls away without changing the screen.
package screensonce.runtime

// What: `androidx.compose.foundation` supplies backgrounds for the target and tip.
// Why: the nodes need real drawn bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3` supplies the Material environment and tip text.
// Why: the tip draws real text in the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, Text } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
// What: `androidx.compose.runtime.mutableStateOf` switches the drawn capability case.
// Why: one Compose rule draws both the hovering and the no-hover device answers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf
// What: `androidx.compose.ui` supplies the modifier, colors, offset and test tags.
// Why: the test finds the target and the tip by their tags and reads drawn bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// import { Color } from '@compose/ui/graphics';
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test` drives the pointer and reads the rendered tree.
// Why: the test moves a real mouse pointer over the target and checks the drawn tip.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertDoesNotExist, createComposeRule, onNodeWithTag, performMouseInput, waitUntil } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.assertDoesNotExist
import androidx.compose.ui.test.assertExists
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performMouseInput
// What: `androidx.compose.ui.unit.dp` sizes the target and tip.
// Why: at mdpi one dp equals one logical pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: JUnit and Robolectric annotations run the drawn cases under native graphics.
// Why: the tip must hold on the renderer the app uses.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `SlintTooltipTest` checks the tooltip support with and without a hovering pointer.
// Why: Slint's desktop shows a tip after hovering; Android without a pointer keeps the whole screen unchanged.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class SlintTooltipTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintTooltipTest {
    // The Compose rule that draws the tooltip cases.
    @get:Rule
    val rule = createComposeRule()

    // What: `drawTooltipScreen(hasHover)` draws a target wrapped in the tooltip support with one yellow tip.
    // Why: the two capability cases differ only in whether the device offers a hovering pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function drawTooltipScreen(hasHover: boolean) { ... }
    // ```
    private fun drawTooltipScreen(hasHover: Boolean) {
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(400.dp, 300.dp)
                        .background(Color.White)
                        .testTag("case-root"),
                ) {
                    SlintTooltip(
                        hasHover = hasHover,
                        windowWidth = 400f,
                        windowHeight = 300f,
                        modifier = Modifier.offset(40.dp, 40.dp),
                        tooltip = {
                            Box(
                                Modifier
                                    .requiredSize(140.dp, 30.dp)
                                    .background(Color(0xFFFFFF00))
                                    .testTag("tip"),
                            ) {
                                Text("Play the song")
                            }
                        },
                    ) {
                        Box(
                            Modifier
                                .requiredSize(120.dp, 48.dp)
                                .background(Color(0xFF0000FF))
                                .testTag("target"),
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
    }

    // What: `aDeviceWithoutHoverKeepsTheScreenWholeAndShowsNoTip` checks graceful degradation.
    // Why: on Android with no mouse pointer the tooltip's part disappears and the target keeps its place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('no hover shows no tip', () => { ... });
    // ```
    @Test
    fun aDeviceWithoutHoverKeepsTheScreenWholeAndShowsNoTip() {
        drawTooltipScreen(hasHover = false)
        val rootBefore = rule.onNodeWithTag("case-root", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        val targetBefore = rule.onNodeWithTag("target", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        // Say the device has a mouse pointer or touch that never rests; no tip may appear.
        rule.onNodeWithTag("target", useUnmergedTree = true).performMouseInput { moveTo(center) }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(700L)
        rule.waitForIdle()
        rule.onNodeWithTag("tip", useUnmergedTree = true).assertDoesNotExist()
        val rootAfter = rule.onNodeWithTag("case-root", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        val targetAfter = rule.onNodeWithTag("target", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        if (rootAfter != rootBefore || targetAfter != targetBefore) {
            throw AssertionError("the screen changed without a hover pointer: $rootBefore -> $rootAfter, $targetBefore -> $targetAfter")
        }
    }

    // What: `aHoveringPointerShowsTheTipAfterTheDelayAndHidesItOnExit` checks the desktop tooltip case.
    // Why: Slint's viewer showed its tooltip absent at 300 ms and present at 700 ms of hover, then gone on exit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('hover shows the tip after its delay', () => { ... });
    // ```
    @Test
    fun aHoveringPointerShowsTheTipAfterTheDelayAndHidesItOnExit() {
        drawTooltipScreen(hasHover = true)
        // Move the pointer onto the target.
        rule.onNodeWithTag("target", useUnmergedTree = true).performMouseInput { moveTo(center) }
        rule.waitForIdle()
        // At 300 ms the tip is not shown yet, as the Slint viewer measured.
        rule.mainClock.advanceTimeBy(300L)
        rule.waitForIdle()
        rule.onNodeWithTag("tip", useUnmergedTree = true).assertDoesNotExist()
        // After the 500 ms hover delay the tip appears near the pointer.
        rule.mainClock.advanceTimeBy(300L)
        rule.waitForIdle()
        rule.onNodeWithTag("tip", useUnmergedTree = true).assertExists()
        val tip = rule.onNodeWithTag("tip", useUnmergedTree = true).fetchSemanticsNode()
        if (tip.boundsInRoot.width <= 0f || tip.boundsInRoot.height <= 0f) {
            throw AssertionError("the tip drew no size: ${tip.boundsInRoot}")
        }
        // Leaving the target hides the tip again.
        rule.onNodeWithTag("target", useUnmergedTree = true).performMouseInput { exit(center) }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(100L)
        rule.waitForIdle()
        rule.onNodeWithTag("tip", useUnmergedTree = true).assertDoesNotExist()
    }
}
