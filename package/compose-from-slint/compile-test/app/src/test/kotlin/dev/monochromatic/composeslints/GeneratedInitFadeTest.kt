// What: draws a generated screen whose `init` starts a fade and checks it reaches its end whatever the host order.
// Why: a listener's menu must appear, and a state made before or shown between hosts must still run its animation.
package dev.monochromatic.composeslints

// What: `android.graphics.Bitmap` is the captured Compose picture's pixel grid.
// Why: the checks read the drawn colour of the fading card as a real pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Bitmap } from 'android/graphics';
// ```
import android.graphics.Bitmap
// What: `Box`, `requiredSize` and `testTag` give the generated window its written logical size and a capture tag.
// Why: the captured picture must show the 40 by 40 logical pixel card, not the activity's whole window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// import { testTag } from '@compose/ui/platform';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
// What: `getValue`, `mutableStateOf` and `setValue` drive the test's shown switches.
// Why: the tests add and remove screens and hosts with Compose state while the clock stands still.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getValue, mutableStateOf, setValue } from '@compose/runtime';
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `Modifier` and `dp` size the captured window around the generated screen.
// Why: the test composes the generated window in a box of its written logical size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, dp } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp
// What: the generated fading screen, its state and the motion runtime.
// Why: the tests draw the exact Kotlin the generator wrote and check the shared clock's active flag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { InitFade, InitFadeState, SlintMotionHost, SlintMotionRuntime } from './screens';
// ```
import dev.monochromatic.composeslints.screens.InitFade
import dev.monochromatic.composeslints.screens.InitFadeState
import dev.monochromatic.composeslints.screens.support.SlintMotionHost
import dev.monochromatic.composeslints.screens.support.SlintMotionRuntime
// What: JUnit and Robolectric draw the generated screens on the host JVM with real Compose graphics.
// Why: the checks read the value and the drawn pixel a listener meets.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `windowPicture(rule)` captures the drawn logical window as a pixel bitmap.
// Why: the checks judge the picture a listener sees rather than only the state behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// function windowPicture(rule): Bitmap { return rule.onNodeWithTag('window', true).captureToImage().asAndroidBitmap(); }
// ```
private fun windowPicture(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule): Bitmap =
    rule.onNodeWithTag("window", useUnmergedTree = true).captureToImage().asAndroidBitmap()

// What: `assertWindowCenter(bitmap, expected, name)` compares the centre pixel with one drawn colour.
// Why: at opacity 0 the window's white shows, and at opacity 1 the card's red covers it.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertWindowCenter(bitmap, expected, name) { assertEquals(name, expected, bitmap.getPixel(bitmap.width / 2, bitmap.height / 2)); }
// ```
private fun assertWindowCenter(
    bitmap: Bitmap,
    expected: Int,
    name: String,
) {
    assertEquals(name, expected, bitmap.getPixel(bitmap.width / 2, bitmap.height / 2))
}

// What: `class GeneratedInitFadeTest` checks the generated init animation under every host order.
// Why: a screen's state may be made before or after its host, beside a second host, or shown again after leaving.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class GeneratedInitFadeTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedInitFadeTest {
    // What: `rule` hosts one generated screen per test with a manual Compose clock.
    // Why: the animation is sampled and drawn at exact frames.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `stateMadeBeforeHostFadesInToItsEnd` makes the state first, then composes its host.
    // Why: the Android app and the conformance examples both make a screen's state before SlintMotionHost runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('state made before host fades in', () => { ... });
    // ```
    @Test
    fun stateMadeBeforeHostFadesInToItsEnd() {
        // The generated state whose init starts the fade.
        val state = InitFadeState()
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(40.dp, 40.dp).testTag("window")) {
                    InitFade(state)
                }
            }
        }
        rule.waitForIdle()
        // The first frame before any time passes is transparent.
        assertEquals("enter before frames", 0f, rule.runOnIdle { state.enter.value }, 0.01f)
        assertWindowCenter(windowPicture(rule), android.graphics.Color.WHITE, "first frame is transparent")
        // After the enter fade's duration the card is fully drawn.
        rule.mainClock.advanceTimeBy(128)
        rule.waitForIdle()
        assertEquals("enter after the fade", 1f, rule.runOnIdle { state.enter.value }, 0.01f)
        assertWindowCenter(windowPicture(rule), android.graphics.Color.RED, "settled card is drawn")
    }

    // What: `stateMadeAfterHostFadesInToItsEnd` composes the host first and makes the state later.
    // Why: a host that already ran must not clear an animation a later state starts either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('state made after host fades in', () => { ... });
    // ```
    @Test
    fun stateMadeAfterHostFadesInToItsEnd() {
        // The state created after the host has already composed.
        var state by mutableStateOf<InitFadeState?>(null)
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(40.dp, 40.dp).testTag("window")) {
                    SlintMotionHost {
                        // The generated screen once its state exists; the generated screen then reuses this host.
                        val current = state
                        if (current != null) {
                            InitFade(current)
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        // Make the state only after the host has composed once.
        rule.runOnIdle { state = InitFadeState() }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(128)
        rule.waitForIdle()
        val current = rule.runOnIdle { return@runOnIdle state!!.enter.value }
        assertEquals("enter after the fade", 1f, current, 0.01f)
        assertWindowCenter(windowPicture(rule), android.graphics.Color.RED, "settled card is drawn")
    }

    // What: `secondHostComingAndGoingLeavesTheFirstAnimationRunning` composes and removes another host mid-fade.
    // Why: two screens at once must not clear each other's animations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('second host does not clear the first animation', () => { ... });
    // ```
    @Test
    fun secondHostComingAndGoingLeavesTheFirstAnimationRunning() {
        // The first screen's state before its host.
        val state = InitFadeState()
        // Whether the second top-level host is composed beside the first.
        var secondShown by mutableStateOf(false)
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(40.dp, 40.dp).testTag("window")) {
                    InitFade(state)
                    // A second host beside the first, like a page over a list.
                    if (secondShown) {
                        SlintMotionHost {
                            Box(Modifier.requiredSize(1.dp))
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(48)
        rule.waitForIdle()
        // Bring the second host in while the first is still fading.
        rule.runOnIdle { secondShown = true }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(16)
        rule.waitForIdle()
        // Take it away again while the first still has time left to run.
        rule.runOnIdle { secondShown = false }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(128)
        rule.waitForIdle()
        val value = rule.runOnIdle { return@runOnIdle state.enter.value }
        assertEquals("enter after the second host left", 1f, value, 0.01f)
        assertWindowCenter(windowPicture(rule), android.graphics.Color.RED, "settled card is drawn")
    }

    // What: `screenRemovedAndShownAgainRunsToItsEnd` removes the screen and composes it again with the same state.
    // Why: leaving composition must stop the clock without losing a retained state's unfinished animation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('screen removed and shown again fades in', () => { ... });
    // ```
    @Test
    fun screenRemovedAndShownAgainRunsToItsEnd() {
        // The retained state whose init started the fade before the first showing.
        val state = InitFadeState()
        // Whether the screen is currently composed.
        var shown by mutableStateOf(true)
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(40.dp, 40.dp).testTag("window")) {
                    if (shown) {
                        InitFade(state)
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(64)
        rule.waitForIdle()
        // Remove the screen and let its host leave composition.
        rule.runOnIdle { shown = false }
        rule.waitForIdle()
        assertFalse("a removed screen asks for no frames", SlintMotionRuntime.active)
        // Show the same screen again and let the fade finish.
        rule.runOnIdle { shown = true }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(128)
        rule.waitForIdle()
        val value = rule.runOnIdle { return@runOnIdle state.enter.value }
        assertEquals("enter after the screen returns", 1f, value, 0.01f)
        assertWindowCenter(windowPicture(rule), android.graphics.Color.RED, "settled card is drawn")
        // The finished fade leaves the shared clock idle.
        assertFalse("a settled screen asks for no frames", SlintMotionRuntime.active)
    }
}
