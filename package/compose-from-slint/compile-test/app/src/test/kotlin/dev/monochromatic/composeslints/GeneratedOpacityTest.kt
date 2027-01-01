// What: draws the generated opacity example with real Compose and checks the pixels a listener sees.
// Why: Slint dims a rectangle's background, border, drop shadow and children as one picture, and Compose must draw the same.
package dev.monochromatic.composeslints

// What: `android.graphics.Bitmap` is the captured Compose picture's pixel grid.
// Why: every check reads the drawn colors, not a layout or property value behind them.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Bitmap } from 'android/graphics';
// ```
import android.graphics.Bitmap
// What: `androidx.compose.foundation.layout.Box` and `requiredSize` hold the generated window at its written size.
// Why: the captured picture must have the example's logical size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What: `MaterialTheme` gives the generated screen Material 3's default colors.
// Why: the generated window draws inside a Material theme as the app does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `Modifier` carries the fixed logical size around the generated window.
// Why: the captured picture must match the example's written size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `asAndroidBitmap` reads the captured Compose picture's pixel grid.
// Why: the checks sample each expected color from the drawn bitmap.
//
// In TS you'd write (pseudocode):
// ```ts
// import { asAndroidBitmap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.asAndroidBitmap
// What: `captureToImage`, `createComposeRule`, `onNodeWithTag` and `onRoot` draw and capture the generated screen.
// Why: the test draws the real generated window, clicks its touch area and reads its pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage, click, createComposeRule, onNodeWithTag, onRoot, performTouchInput } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.click
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
// What: `dp` converts the example's logical size to Compose's size modifier.
// Why: the test composes the generated window inside a box of its written logical size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: the generated example and its state class under test.
// Why: the test draws the exact Kotlin the generator wrote from `opacity.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Opacity, OpacityState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.Opacity
import dev.monochromatic.composeslints.screens.OpacityState
// What: JUnit and Robolectric draw the generated screen on the host JVM with real Compose graphics.
// Why: the checks judge drawn pixels and a real press from the generated screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertEquals, assertTrue, Rule, Test } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import kotlin.math.abs
import kotlin.math.roundToInt

// What: `blended(under, over, alpha)` computes the color of an opaque `over` at `alpha` on an opaque `under`.
// Why: Slint's half and quarter opacities blend the element's drawn colors with the white window behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// function blended(under: number, over: number, alpha: number): number {
//   return channelMix(under, over, alpha);
// }
// ```
private fun blended(
    under: Int,
    over: Int,
    alpha: Float,
): Int {
    // One color channel mixed by the opacity and rounded to a byte.
    fun mix(underChannel: Int, overChannel: Int): Int =
        (underChannel + (overChannel - underChannel) * alpha).roundToInt()
    // The three mixed channels as an opaque ARGB color.
    return android.graphics.Color.rgb(
        mix(android.graphics.Color.red(under), android.graphics.Color.red(over)),
        mix(android.graphics.Color.green(under), android.graphics.Color.green(over)),
        mix(android.graphics.Color.blue(under), android.graphics.Color.blue(over)),
    )
}

// What: `assertPixelNear(bitmap, x, y, expected, name)` checks one drawn pixel against Slint's color.
// Why: a small tolerance absorbs antialiasing while still catching an undimmed background or border.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertPixelNear(bitmap: Bitmap, x: number, y: number, expected: number, name: string): void { ... }
// ```
private fun assertPixelNear(
    bitmap: Bitmap,
    x: Int,
    y: Int,
    expected: Int,
    name: String,
) {
    // The pixel drawn at the given place.
    val pixel = bitmap.getPixel(x, y)
    // Total channel difference against the expected color.
    val difference = abs(android.graphics.Color.red(pixel) - android.graphics.Color.red(expected)) +
        abs(android.graphics.Color.green(pixel) - android.graphics.Color.green(expected)) +
        abs(android.graphics.Color.blue(pixel) - android.graphics.Color.blue(expected))
    // A tolerance of 12 still fails on an undimmed fill, border or shadow.
    assertTrue(
        "$name: pixel at ($x, $y) was #${Integer.toHexString(pixel)}, wanted #${Integer.toHexString(expected)}",
        difference <= 12,
    )
}

// What: `class GeneratedOpacityTest` checks opacity over backgrounds, borders, shadows, groups and a press at zero.
// Why: a listener sees the same fade as on the desktop, including halfway through it.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated opacity', () => { it('dims the whole element as one picture', () => {}); });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w420dp-h360dp-mdpi")
class GeneratedOpacityTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the rule draws the screen, clicks its touch area and captures its pixels.
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `opacityDimsBackgroundBorderShadowAndGroup` checks every drawn color of the settled example.
    // Why: background, border, shadow and children must all dim together with one opacity, as Slint draws them.
    @Test
    fun opacityDimsBackgroundBorderShadowAndGroup() {
        // The generated state for the opacity example.
        val state = OpacityState()
        // Counts how many times the generated screen composes while its opacity changes.
        var screenCompositions = 0
        // Draw the generated window at its written logical size.
        composeTestRule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(420.dp, 360.dp)) {
                    screenCompositions += 1
                    Opacity(state)
                }
            }
        }
        composeTestRule.waitForIdle()
        // The drawn picture at density 1, in device pixels.
        val bitmap = composeTestRule.onRoot().captureToImage().asAndroidBitmap()
        // The example's colors.
        val white = android.graphics.Color.WHITE
        val red = android.graphics.Color.rgb(255, 0, 0)
        val blue = android.graphics.Color.rgb(0, 0, 255)
        val green = android.graphics.Color.rgb(0, 255, 0)
        // The expected color of a full red, blue or green element at half opacity over the white window.
        val halfRed = blended(white, red, 0.5f)
        val halfBlue = blended(white, blue, 0.5f)
        val halfGreen = blended(white, green, 0.5f)
        // Plain background at 0, 0.5 and 1 dims exactly its own fill.
        assertPixelNear(bitmap, 40, 40, white, "opacity 0 draws no fill")
        assertPixelNear(bitmap, 100, 40, halfRed, "opacity 0.5 dims the fill")
        assertPixelNear(bitmap, 160, 40, red, "opacity 1 keeps the fill")
        // Border and fill at half opacity both dim together.
        assertPixelNear(bitmap, 201, 40, halfBlue, "opacity 0.5 dims the border")
        assertPixelNear(bitmap, 220, 40, halfRed, "opacity 0.5 dims the fill inside a border")
        assertPixelNear(bitmap, 261, 40, blue, "opacity 1 keeps the border")
        assertPixelNear(bitmap, 280, 40, red, "opacity 1 keeps the fill inside a border")
        // The drop shadow reaching outside the element dims by the same opacity and is not cut off.
        val fullShadowDarkness = 255 - android.graphics.Color.red(bitmap.getPixel(160, 107))
        val halfShadowDarkness = 255 - android.graphics.Color.red(bitmap.getPixel(60, 107))
        assertTrue("the half-opacity shadow should still be drawn outside its element", halfShadowDarkness > 0)
        assertTrue(
            "the half-opacity shadow should be half as dark as the opaque one, full=$fullShadowDarkness half=$halfShadowDarkness",
            abs(halfShadowDarkness * 2 - fullShadowDarkness) <= 4,
        )
        // Overlapping children dim as one group, so the blue child covers the red child before the group fades.
        assertPixelNear(bitmap, 30, 200, halfRed, "overlap parent fades the red-only child")
        assertPixelNear(bitmap, 55, 225, halfBlue, "overlap parent fades the two children as one picture")
        assertPixelNear(bitmap, 80, 235, halfBlue, "overlap parent fades the blue-only child")
        // A child's own opacity multiplies its parent's opacity.
        assertPixelNear(bitmap, 135, 205, blended(white, red, 0.25f), "nested opacity multiplies")
        // Clipping cuts the overflowing child and still fades the whole group.
        assertPixelNear(bitmap, 220, 200, halfGreen, "clipped background fades")
        assertPixelNear(bitmap, 245, 225, halfRed, "clipped child fades inside the clip")
        assertPixelNear(bitmap, 270, 240, white, "clipped child draws nothing outside the clip")
        // A Path fades as one shape.
        assertPixelNear(bitmap, 310, 210, halfRed, "a Path fades")
        // The darkest ink of the Text fades from black to half gray.
        var darkest = 255
        for (y in 190 until 240) {
            for (x in 345 until 410) {
                val redChannel = android.graphics.Color.red(bitmap.getPixel(x, y))
                if (redChannel < darkest) darkest = redChannel
            }
        }
        assertEquals("a Text at half opacity draws half-gray ink", 127f, darkest.toFloat(), 20f)
        // A layout, a Flickable and a ListView at half opacity fade their cells too.
        assertPixelNear(bitmap, 165, 315, halfRed, "a layout at half opacity fades its cell")
        assertPixelNear(bitmap, 225, 315, halfRed, "a Flickable at half opacity fades its content")
        assertPixelNear(bitmap, 285, 315, halfRed, "a ListView at half opacity fades its rows")
        // Changing opacity halfway through a fade redraws the fill without composing the screen again.
        screenCompositions = 0
        composeTestRule.runOnIdle { state.fillHalf.opacity.set(0.25f) }
        composeTestRule.waitForIdle()
        // The picture after the fade moved.
        val faded = composeTestRule.onRoot().captureToImage().asAndroidBitmap()
        assertPixelNear(faded, 100, 40, blended(white, red, 0.25f), "a fade to a quarter dims the fill")
        assertEquals("an opacity change should not compose the screen again", 0, screenCompositions)
        // An element at opacity 0 still takes a real press; the square beside it turns green.
        assertPixelNear(bitmap, 100, 310, red, "the click square starts red")
        composeTestRule.onNodeWithTag("zero-touch", useUnmergedTree = true).performTouchInput { click() }
        composeTestRule.waitForIdle()
        // The picture after the press.
        val afterClick = composeTestRule.onRoot().captureToImage().asAndroidBitmap()
        assertPixelNear(afterClick, 100, 310, green, "a press on a fully transparent TouchArea changes its clicked state")
    }
}
