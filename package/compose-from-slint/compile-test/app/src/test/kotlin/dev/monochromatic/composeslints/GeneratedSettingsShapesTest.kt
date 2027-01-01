// What: draws small generated examples and checks the pixels a listener sees for the Settings page's shape faults.
// Why: a rounded track end, a centered icon letter and a scroll bar that appears once its caller gives it room
// must be shown drawn by Compose, not only by the generator's text.
package dev.monochromatic.composeslints

// What: `android.graphics.Bitmap` is the captured Compose picture's pixel grid.
// Why: the checks read the actual drawn colors and the ink box of the drawn letters.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Bitmap } from 'android/graphics';
// ```
import android.graphics.Bitmap
// What: `androidx.compose.foundation.layout.Box` and `requiredSize` hold the generated window at its written size.
// Why: the generated window fills the test host and the capture must have its own logical size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What: `MaterialTheme` gives the generated screen Material 3's default colors.
// Why: the generated window draws inside a Material theme as the app gives it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `Modifier` carries the fixed logical size around a generated window.
// Why: the captured picture must have the window's written logical size, not the activity's size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `asAndroidBitmap` reads the captured Compose picture's pixel grid.
// Why: the checks sample pixels and scan dark ink from the captured bitmap.
//
// In TS you'd write (pseudocode):
// ```ts
// import { asAndroidBitmap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.asAndroidBitmap
// What: `captureToImage`, `createComposeRule` and `onNodeWithTag` draw and capture the generated screen.
// Why: the tests draw the real generated window and read what a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage, createComposeRule, onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
// What: `dp` converts the window's logical size to Compose's size modifier.
// Why: the test composes the generated window inside a box of its written logical size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: the generated examples and their state classes under test.
// Why: the test draws the exact Kotlin the generator wrote from the small `.slint` files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CenteredText, CenteredTextState, RoundedCorners, RoundedCornersState, ScrollbarVisibility, ScrollbarVisibilityState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.CenteredText
import dev.monochromatic.composeslints.screens.CenteredTextState
import dev.monochromatic.composeslints.screens.RoundedCorners
import dev.monochromatic.composeslints.screens.RoundedCornersState
import dev.monochromatic.composeslints.screens.ScrollbarVisibility
import dev.monochromatic.composeslints.screens.ScrollbarVisibilityState
// What: JUnit and Robolectric draw the generated screens on the host JVM with real Compose graphics.
// Why: the checks read real drawn pixels from the generated screens.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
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

// What: `capturedPixels(tag)` captures the drawn node with the written test id as a pixel bitmap.
// Why: the tests judge the picture a listener sees rather than the state behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// function capturedPixels(rule, tag): Bitmap { return rule.onNodeWithTag(tag, true).captureToImage().asAndroidBitmap(); }
// ```
private fun capturedPixels(
    rule: androidx.compose.ui.test.junit4.ComposeContentTestRule,
    tag: String,
): Bitmap = rule.onNodeWithTag(tag, useUnmergedTree = true).captureToImage().asAndroidBitmap()

// What: `assertPixelNear(bitmap, density, x, y, expected, name)` checks one logical point's drawn color.
// Why: a small tolerance absorbs antialiasing while still catching a square corner where a round one belongs.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertPixelNear(bitmap, density, x, y, expected, name) { const p = bitmap.getPixel(Math.round(x * density), Math.round(y * density)); ... }
// ```
private fun assertPixelNear(
    bitmap: Bitmap,
    density: Float,
    x: Float,
    y: Float,
    expected: Int,
    name: String,
) {
    // The captured pixel at the logical point.
    val pixel = bitmap.getPixel((x * density).roundToInt(), (y * density).roundToInt())
    // The channel differences against the expected color.
    val difference = abs(android.graphics.Color.red(pixel) - android.graphics.Color.red(expected)) +
        abs(android.graphics.Color.green(pixel) - android.graphics.Color.green(expected)) +
        abs(android.graphics.Color.blue(pixel) - android.graphics.Color.blue(expected))
    // A generous tolerance still fails on a white pixel where a colored corner belongs and the reverse.
    assertTrue("$name: pixel was #${Integer.toHexString(pixel)}, wanted #${Integer.toHexString(expected)}", difference <= 12)
}

// What: `inkCenter(bitmap, density, left, top, right, bottom)` finds the center of dark ink inside one logical box.
// Why: a letter centered in a circle or cell has its drawn ink center at the box's center, not at its left edge.
//
// In TS you'd write (pseudocode):
// ```ts
// function inkCenter(bitmap, density, left, top, right, bottom): number[] { scan dark pixels; return [centerX, centerY]; }
// ```
private fun inkCenter(
    bitmap: Bitmap,
    density: Float,
    left: Float,
    top: Float,
    right: Float,
    bottom: Float,
): FloatArray {
    // Pixel bounds of the scanned logical box.
    val minX = (left * density).roundToInt()
    val maxX = (right * density).roundToInt()
    val minY = (top * density).roundToInt()
    val maxY = (bottom * density).roundToInt()
    // Running bounds of dark ink pixels.
    var inkMinX = Int.MAX_VALUE
    var inkMaxX = Int.MIN_VALUE
    var inkMinY = Int.MAX_VALUE
    var inkMaxY = Int.MIN_VALUE
    for (y in minY until maxY) {
        for (x in minX until maxX) {
            // The pixel's channels.
            val pixel = bitmap.getPixel(x, y)
            // Ink is dark in all three channels; the circle and cell backgrounds are much brighter.
            val dark = android.graphics.Color.red(pixel) < 80 &&
                android.graphics.Color.green(pixel) < 80 &&
                android.graphics.Color.blue(pixel) < 80
            if (!dark) continue
            if (x < inkMinX) inkMinX = x
            if (x > inkMaxX) inkMaxX = x
            if (y < inkMinY) inkMinY = y
            if (y > inkMaxY) inkMaxY = y
        }
    }
    // Fail plainly when the text was not drawn at all rather than reporting a nonsense center.
    assertTrue("no dark ink found in logical box $left,$top..$right,$bottom", inkMinX != Int.MAX_VALUE)
    // The ink box's center in logical pixels.
    return floatArrayOf(
        ((inkMinX + inkMaxX + 1) / 2f) / density,
        ((inkMinY + inkMaxY + 1) / 2f) / density,
    )
}

// What: `class GeneratedSettingsShapesTest` draws the small examples for the Settings page's shape faults.
// Why: each test fails on the generator before the mend and passes once the drawn result matches Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated Settings page shapes', () => {
//   it('draws the rounded ends of a bar', () => {});
//   it('centers a conditional text and a stretched text', () => {});
//   it('shows a scroll bar sized by its caller', () => {});
// });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedSettingsShapesTest {
    // What: `composeTestRule` hosts each generated window in an empty activity.
    // Why: the rule draws the generated screens and captures their pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `roundedCornerEndsFollowTheSlintRadii` checks that each corner uses its own written radius.
    // Why: the volume bar has round outer ends and square inner ends, and a common radius can be overridden per corner.
    @Test
    fun roundedCornerEndsFollowTheSlintRadii() {
        // The generated state for the small rounded-corners example.
        val state = RoundedCornersState()
        // Draw the generated window at its written logical size.
        composeTestRule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(160.dp, 80.dp)) {
                    RoundedCorners(state)
                }
            }
        }
        composeTestRule.waitForIdle()
        // The drawn picture and the test density.
        val pixels = capturedPixels(composeTestRule, "frame")
        val density = composeTestRule.density.density
        val white = android.graphics.Color.WHITE
        val red = android.graphics.Color.rgb(255, 0, 0)
        val blue = android.graphics.Color.rgb(0, 0, 255)
        val green = android.graphics.Color.rgb(0, 170, 0)
        val purple = android.graphics.Color.rgb(170, 0, 170)
        // Only the left corners of the red bar are round; its right corners stay square.
        assertPixelNear(pixels, density, 11f, 11f, white, "red bar top-left rounded away")
        assertPixelNear(pixels, density, 11f, 29f, white, "red bar bottom-left rounded away")
        assertPixelNear(pixels, density, 49f, 11f, red, "red bar top-right square")
        assertPixelNear(pixels, density, 49f, 29f, red, "red bar bottom-right square")
        assertPixelNear(pixels, density, 30f, 20f, red, "red bar interior")
        // Only the right corners of the blue bar are round; its left corners stay square.
        assertPixelNear(pixels, density, 61f, 11f, blue, "blue bar top-left square")
        assertPixelNear(pixels, density, 61f, 29f, blue, "blue bar bottom-left square")
        assertPixelNear(pixels, density, 99f, 11f, white, "blue bar top-right rounded away")
        assertPixelNear(pixels, density, 99f, 29f, white, "blue bar bottom-right rounded away")
        assertPixelNear(pixels, density, 80f, 20f, blue, "blue bar interior")
        // A common radius rounds all four corners of the green bar.
        assertPixelNear(pixels, density, 111f, 11f, white, "green bar top-left rounded away")
        assertPixelNear(pixels, density, 149f, 11f, white, "green bar top-right rounded away")
        assertPixelNear(pixels, density, 111f, 29f, white, "green bar bottom-left rounded away")
        assertPixelNear(pixels, density, 149f, 29f, white, "green bar bottom-right rounded away")
        assertPixelNear(pixels, density, 130f, 20f, green, "green bar interior")
        // The purple bar's written square top-left overrides the common radius; its other corners round.
        assertPixelNear(pixels, density, 11f, 41f, purple, "purple bar top-left square override")
        assertPixelNear(pixels, density, 49f, 41f, white, "purple bar top-right rounded away")
        assertPixelNear(pixels, density, 11f, 59f, white, "purple bar bottom-left rounded away")
        assertPixelNear(pixels, density, 49f, 59f, white, "purple bar bottom-right rounded away")
        assertPixelNear(pixels, density, 30f, 50f, purple, "purple bar interior")
    }

    // What: `centeredTextsSitAtTheirParentsCenter` checks the conditional icon letter and the stretched cell letter.
    // Why: "Aa" belongs in the middle of its circle and the rail letter in the middle of its cell.
    @Test
    fun centeredTextsSitAtTheirParentsCenter() {
        // The generated state for the small centered-text example.
        val state = CenteredTextState()
        // Draw the generated window at its written logical size.
        composeTestRule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(120.dp, 80.dp)) {
                    CenteredText(state)
                }
            }
        }
        composeTestRule.waitForIdle()
        // The drawn picture and the test density.
        val pixels = capturedPixels(composeTestRule, "frame")
        val density = composeTestRule.density.density
        // The conditional "Aa" ink centers in the 40 px circle from (10, 10) to (50, 50).
        val iconCenter = inkCenter(pixels, density, 10f, 10f, 50f, 50f)
        assertEquals("Aa horizontal center", 30f, iconCenter[0], 2f)
        assertEquals("Aa vertical center", 30f, iconCenter[1], 2f)
        // The stretched "L" ink centers in the row cell from (60, 10) to (110, 50).
        val rowCenter = inkCenter(pixels, density, 60f, 10f, 110f, 50f)
        assertEquals("row letter horizontal center", 85f, rowCenter[0], 2f)
        assertEquals("row letter vertical center", 30f, rowCenter[1], 2f)
    }

    // What: `scrollBarAppearsOnceTheBodyOverflows` checks a scroll bar that depends on its caller's height.
    // Why: SettingsPage's scroll bar is hidden in Compose because its visibility reads a height the hidden root never measured.
    @Test
    fun scrollBarAppearsOnceTheBodyOverflows() {
        // The generated state for the small scroll-bar example.
        val state = ScrollbarVisibilityState()
        // Draw the generated window at its written logical size.
        composeTestRule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(200.dp, 120.dp)) {
                    ScrollbarVisibility(state)
                }
            }
        }
        composeTestRule.waitForIdle()
        // The drawn picture and the test density.
        var pixels = capturedPixels(composeTestRule, "frame")
        val density = composeTestRule.density.density
        val body = android.graphics.Color.rgb(221, 221, 221)
        val thumb = android.graphics.Color.rgb(51, 51, 51)
        // The body is taller than its viewport, so the bar and its dark thumb are drawn at the right edge.
        assertPixelNear(pixels, density, 194f, 30f, thumb, "overflowing body's scroll bar thumb")
        composeTestRule.onNodeWithTag("bar", useUnmergedTree = true).assertExists()
        // When the content fits, the same bar disappears and the body shows through its old place.
        composeTestRule.runOnIdle { state.tall.set(false) }
        composeTestRule.waitForIdle()
        pixels = capturedPixels(composeTestRule, "frame")
        assertPixelNear(pixels, density, 194f, 30f, body, "fitting body hides the scroll bar")
        composeTestRule.onNodeWithTag("bar", useUnmergedTree = true).assertDoesNotExist()
    }
}
